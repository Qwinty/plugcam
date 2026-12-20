//! Waits for a phone, starts one scrcpy session for the requested streams, and reconnects
//! when it ends. Video goes to the virtual camera and phone PCM goes to the audio bus.
//!
//! Over Wi-Fi the link is adb over TCP: a hiccup does not lose frames, it queues them, and the
//! picture falls further and further behind. So a Wi-Fi phone gets frequent key frames and a
//! lower bit rate, frames that arrive late are skipped up to the next key frame, and a phone
//! that dropped off the network is connected again while the camera keeps the last picture.

use std::collections::{HashSet, VecDeque};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::adb::{self, Adb, Device};
use crate::audio::AudioBus;
use crate::decode::VideoDecoder;
use crate::frame::{ColorAdjust, Crop, FrameConverter, FrameError, FrameShape, Nv12Frame, PixelFormat, Prescale};
use crate::preview::{PreviewSlot, preview_size};
use crate::scrcpy::protocol::{self, AudioHeader, Codec, ControlMessage, PacketHead};
use crate::scrcpy::server::{self, CameraParams, MicSource, ServerError, Session, SessionConfig};
use crate::vcam::VirtualCamera;
use crate::wifi;

/// Some cameras are listed but never deliver a frame (camera 4 on the OnePlus 11R).
const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(6);
/// Over Wi-Fi the first frame can also be late because the network is slow.
const FIRST_FRAME_TIMEOUT_WIFI: Duration = Duration::from_secs(10);
/// A camera streams continuously; this much silence means the link is gone.
const STALL_TIMEOUT: Duration = Duration::from_secs(3);
/// Wi-Fi goes quiet for a second or two now and then without being gone.
const STALL_TIMEOUT_WIFI: Duration = Duration::from_secs(5);
const RETRY_DELAY: Duration = Duration::from_secs(2);
const NO_PICTURE_RETRY_DELAY: Duration = Duration::from_secs(15);
const STATS_PERIOD: Duration = Duration::from_secs(5);

/// Seconds between key frames over Wi-Fi, so skipping ahead after a hiccup takes under a second.
const WIFI_KEY_FRAME_INTERVAL: u32 = 1;
/// Starting bit rate over Wi-Fi when the settings leave it automatic.
const WIFI_START_BITRATE: u32 = 6_000_000;
/// Each time the stream stalls or keeps falling behind, the next session gets this share of
/// the bit rate, down to the floor.
const WIFI_SLOWDOWN: f64 = 0.7;
const WIFI_MIN_BITRATE: u32 = 2_000_000;
/// After this much streaming without trouble, the next session gets one step of the bit rate
/// back, up to where it started.
const WIFI_SPEEDUP_AFTER: Duration = Duration::from_secs(300);
/// A Wi-Fi session shorter than this counts as failed; failures in a row wait longer and longer
/// before the next try, up to `NO_PICTURE_RETRY_DELAY`.
const SHORT_SESSION: Duration = Duration::from_secs(10);
/// Behind real time by more than this, frames are skipped up to the next key frame.
const MAX_LAG: Duration = Duration::from_millis(500);
/// Skip at most this long, even if key frames are late too (a PC too slow to decode in real
/// time); after that the delay is accepted as the new normal.
const MAX_SKIP: Duration = Duration::from_secs(3);
/// This many catch-ups within the window mean the network cannot carry the bit rate.
const CONGESTION_SKIPS: usize = 3;
const CONGESTION_WINDOW: Duration = Duration::from_secs(60);
/// Tries at bringing back a Wi-Fi phone that dropped off the network.
pub const RECONNECT_TRIES: u32 = 5;
const IDLE_VCAM_INTERVAL: Duration = Duration::from_millis(500);

/// Hardware-serial guard for unencrypted plain-TCP (`ip:5555`) transports, which another
/// handset can occupy after DHCP reassignment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ExpectedHw {
    /// No plain-TCP guard (USB, mDNS TLS, automatic mode, or CLI).
    #[default]
    Any,
    /// Plain-TCP must report this exact `ro.serialno` before streaming and on reconnect.
    Exact(String),
    /// Temporary plain-TCP pick when `ro.serialno` was unavailable: valid only for this exact
    /// live ADB `transport_id`, invalidated as soon as that transport ends or is replaced.
    Transport(String),
    /// Unverified plain-TCP pick (e.g. older save without `usb_serial` or ended `Transport`):
    /// wait until re-picked.
    Unverified,
}

pub struct PipelineMic {
    pub source: MicSource,
    pub bus: Arc<AudioBus>,
    pub on_audio: Arc<dyn Fn(AudioStatus) + Send + Sync>,
}

/// What the virtual camera shows when a video pipeline opens, before the phone's first frame
/// arrives (unless video is paused, which always shows the neutral slate).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OpeningFrame {
    #[default]
    Black,
    KeepLast,
    Slate,
}

pub struct PipelineConfig {
    pub adb: Adb,
    pub server_file: PathBuf,
    /// This phone only; while it is away the stream waits instead of taking another phone. With
    /// `None`, the first ready one, USB first.
    pub serial: Option<String>,
    /// Hardware-serial guard applied when streaming or reconnecting a plain-TCP (`ip:5555`) serial.
    pub expected_hw: ExpectedHw,
    pub params: Option<CameraParams>,
    /// Manual bit rate picked by the user, in bits per second; `None` = automatic (Wi-Fi starts at
    /// `WIFI_START_BITRATE`).
    pub manual_bitrate: Option<u32>,
    pub mic: Option<PipelineMic>,
    pub opening_frame: OpeningFrame,
    /// Shows the neutral slate instead of the picture; can change while streaming.
    pub video_paused: bool,
    pub mirror: bool,
    /// Clockwise degrees, turned on the PC so it can change without restarting the stream.
    pub rotation: u16,
    /// Brightness, contrast, saturation and warmth; can change while streaming.
    pub color: ColorAdjust,
    /// Sides cut off the picture as shown; can change while streaming.
    pub crop: Crop,
    /// Record the raw video stream (packets after the codec id) for test fixtures.
    pub dump: Option<PathBuf>,
    /// Where to offer frames for the app window's preview.
    pub preview: Option<Arc<PreviewSlot>>,
    /// Told the camera zoom whenever the phone sets it.
    pub on_zoom: Option<Arc<dyn Fn(f32) + Send + Sync>>,
    /// Told `(old, new)` when a Wi-Fi phone came back under another serial (an mDNS phone
    /// connected again by address).
    pub on_serial: Option<OnSerial>,
    /// Whether a phone may still be used; `false` for one the user forgot, so it is neither
    /// picked nor connected again.
    pub wanted: Option<Wanted>,
}

pub type OnSerial = Arc<dyn Fn(&str, &str) + Send + Sync>;
pub type Wanted = Arc<dyn Fn(&str) -> bool + Send + Sync>;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AudioStatus {
    #[default]
    Off,
    Starting,
    Live,
    Silent,
    Unsupported,
    Failed { message: String },
    Reconnecting,
    DeviceLost { name: String },
    CableBusy { app: String },
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Status {
    WaitingForDevice,
    Connecting { serial: String },
    Streaming { serial: String, device: String, width: u32, height: u32 },
    Listening { serial: String, device: String },
    /// A Wi-Fi phone stopped answering; the camera keeps the last picture while it is
    /// connected again.
    Reconnecting { serial: String, attempt: u32, tries: u32 },
    /// The selected camera streams nothing; retrying will not help (and may upset the
    /// phone's camera service for a while, docs/stage2.md).
    NoPicture { serial: String },
    /// The phone's hardware video encoder rejected the requested mode before any frame arrived;
    /// the lens itself works.
    EncoderFailed { serial: String },
    Error { message: String },
    Stopped,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Stats {
    pub fps: f32,
    /// Decode + convert + send, averaged over the last period.
    pub process_ms: f32,
    /// Bit rate asked of the phone, in bits per second.
    pub bitrate: u32,
    /// Worst extra frame delay in the last `STATS_PERIOD` above `LagMeter`'s best frame,
    /// rounded to 10 ms. `None` over USB or before the first period completes. The baseline
    /// leaks at 1 ms/s to account for clock drift, so this is relative frame lag, not absolute
    /// glass-to-glass latency.
    pub lag_ms: Option<u32>,
}

struct Shared {
    stop: AtomicBool,
    video_paused: AtomicBool,
    mirror: AtomicBool,
    rotation: AtomicU16,
    /// `ColorAdjust::to_bits`.
    color: AtomicU32,
    /// `Crop::to_bits`.
    crop: AtomicU64,
    /// The phone to use when it is ready (and its plain-TCP hardware-serial guard); can change
    /// without restarting the stream.
    target: Mutex<(Option<String>, ExpectedHw)>,
    video: Mutex<Option<TcpStream>>,
    audio: Mutex<Option<TcpStream>>,
    control: Mutex<Option<TcpStream>>,
    stats: Mutex<Stats>,
}

impl Shared {
    fn paused(&self) -> bool {
        self.video_paused.load(Ordering::SeqCst)
    }
}

/// Serializes virtual camera writes against immediate pause transitions: pausing paints and
/// publishes the neutral slate synchronously under the camera lock, and every live or dimmed send
/// rechecks the flag under the same lock so an in-flight frame can never overwrite the slate.
struct PauseVcam<V> {
    vcam: Mutex<V>,
}

impl<V> PauseVcam<V> {
    fn new(vcam: V) -> Self {
        Self { vcam: Mutex::new(vcam) }
    }

    fn into_inner(self) -> Option<V> {
        self.vcam.into_inner().ok()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, V> {
        self.vcam.lock().unwrap()
    }

    /// Sets `flag` and, when pausing, immediately publishes the neutral slate under the camera lock.
    fn set_paused(
        &self,
        flag: &AtomicBool,
        on: bool,
        shape: impl FnOnce(&V) -> FrameShape,
        send: impl FnOnce(&V, &[u8]),
    ) {
        flag.store(on, Ordering::SeqCst);
        if on {
            let guard = self.vcam.lock().unwrap();
            if flag.load(Ordering::SeqCst) {
                let slate = crate::frame::slate(shape(&guard));
                send(&guard, &slate);
            }
        }
    }

    /// Sends a live frame and runs `on_sent` only if `flag` is still unpaused under the camera
    /// lock. Returns `false` if pause started before the frame could go out.
    fn send_if_live(
        &self,
        flag: &AtomicBool,
        frame: &[u8],
        send: impl FnOnce(&V, &[u8]),
        on_sent: impl FnOnce(),
    ) -> bool {
        let guard = self.vcam.lock().unwrap();
        if flag.load(Ordering::SeqCst) {
            return false;
        }
        send(&guard, frame);
        on_sent();
        true
    }

    fn with_pause_state<R>(&self, flag: &AtomicBool, f: impl FnOnce(&V, bool) -> R) -> R {
        let guard = self.vcam.lock().unwrap();
        let paused = flag.load(Ordering::SeqCst);
        f(&guard, paused)
    }
}

pub struct Pipeline {
    shared: Arc<Shared>,
    vcam: Option<Arc<PauseVcam<VirtualCamera>>>,
    thread: Option<JoinHandle<()>>,
}

impl Pipeline {
    pub fn start(config: PipelineConfig, vcam: Option<VirtualCamera>, on_status: impl Fn(&Status) + Send + 'static) -> Self {
        assert_eq!(config.params.is_some(), vcam.is_some(), "video needs both camera parameters and a virtual camera");
        let shared = Arc::new(Shared {
            stop: AtomicBool::new(false),
            video_paused: AtomicBool::new(config.video_paused),
            mirror: AtomicBool::new(config.mirror),
            rotation: AtomicU16::new(config.rotation),
            color: AtomicU32::new(config.color.to_bits()),
            crop: AtomicU64::new(config.crop.to_bits()),
            target: Mutex::new((config.serial.clone(), config.expected_hw.clone())),
            video: Mutex::new(None),
            audio: Mutex::new(None),
            control: Mutex::new(None),
            stats: Mutex::new(Stats::default()),
        });
        let vcam = vcam.map(|v| Arc::new(PauseVcam::new(v)));
        let thread_vcam = vcam.clone();
        let thread_shared = shared.clone();
        let thread = std::thread::Builder::new()
            .name("pipeline".into())
            .spawn(move || run(config, thread_vcam.as_deref(), &thread_shared, on_status))
            .expect("spawn pipeline thread");
        Self { shared, vcam, thread: Some(thread) }
    }

    /// Torch and zoom; fails when no phone is streaming.
    pub fn send_control(&self, msg: ControlMessage) -> io::Result<()> {
        match self.shared.control.lock().unwrap().as_mut() {
            Some(s) => s.write_all(&msg.serialize()),
            None => Err(io::Error::new(io::ErrorKind::NotConnected, "no phone is streaming")),
        }
    }

    /// The virtual camera and preview show a neutral slate while on; the phone keeps streaming
    /// and decoding so the picture is back with the next frame.
    pub fn set_video_paused(&self, on: bool) {
        if let Some(vcam) = &self.vcam {
            vcam.set_paused(&self.shared.video_paused, on, |v| FrameShape { width: v.width(), height: v.height(), format: v.format() }, VirtualCamera::send_frame);
        } else {
            self.shared.video_paused.store(on, Ordering::SeqCst);
        }
    }

    pub fn set_mirror(&self, on: bool) {
        self.shared.mirror.store(on, Ordering::Relaxed);
    }

    pub fn set_rotation(&self, degrees: u16) {
        self.shared.rotation.store(degrees, Ordering::Relaxed);
    }

    pub fn set_color(&self, adjust: ColorAdjust) {
        self.shared.color.store(adjust.to_bits(), Ordering::Relaxed);
    }

    pub fn set_crop(&self, crop: Crop) {
        self.shared.crop.store(crop.to_bits(), Ordering::Relaxed);
    }

    /// The phone to go back to after the stream breaks; the running stream is left alone.
    pub fn set_preferred(&self, serial: Option<String>, expected_hw: ExpectedHw) {
        *self.shared.target.lock().unwrap() = (serial, expected_hw);
    }

    pub fn stats(&self) -> Stats {
        *self.shared.stats.lock().unwrap()
    }

    /// True while an external app is reading this pipeline's virtual camera.
    pub fn is_vcam_connected(&self) -> bool {
        self.vcam.as_ref().is_some_and(|vcam| vcam.lock().is_connected())
    }

    /// Stops streaming and gives the virtual camera back, so it can be reused for the next
    /// pipeline without disappearing from the apps that have it open.
    pub fn stop(mut self) -> Option<VirtualCamera> {
        self.shutdown()
    }

    fn shutdown(&mut self) -> Option<VirtualCamera> {
        self.shared.stop.store(true, Ordering::SeqCst);
        // Unblocks the read the pipeline thread may be sitting in. While the server is still
        // starting there is no socket yet; the thread sees the flag at its first packet instead.
        for socket in [&self.shared.video, &self.shared.audio, &self.shared.control] {
            if let Some(socket) = socket.lock().unwrap().as_ref() {
                let _ = socket.shutdown(Shutdown::Both);
            }
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self.vcam.take().and_then(|vcam| Arc::try_unwrap(vcam).ok()).and_then(PauseVcam::into_inner)
    }
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn run(config: PipelineConfig, vcam: Option<&PauseVcam<VirtualCamera>>, shared: &Shared, on_status: impl Fn(&Status)) {
    let mut last_status = None;
    let mut status = |s: Status| {
        if last_status.as_ref() != Some(&s) {
            log::info!("status: {s:?}");
            on_status(&s);
            last_status = Some(s);
        }
    };
    let stopped = || shared.stop.load(Ordering::SeqCst);
    let mut video = vcam.map(|vcam| VideoOutput::new(vcam, shared, config.opening_frame));
    let mut vcam_gate = VcamGate::default();
    if let Some(mic) = &config.mic {
        (mic.on_audio)(AudioStatus::Starting);
    }

    let wanted = |serial: &str| config.wanted.as_ref().is_none_or(|w| w(serial));
    let user_rate = config.manual_bitrate;
    let mut wifi_rate = WifiRate::new(user_rate);
    // Wi-Fi sessions in a row that ended before `SHORT_SESSION`.
    let mut wifi_failures = 0u32;
    // The phone the two above are about; another phone starts both over.
    let mut last_serial: Option<String> = None;
    // Phones the server refused as older than Android 12: starting it again will not help.
    let mut too_old: HashSet<String> = HashSet::new();
    let want_h265 = config.params.as_ref().is_some_and(|c| c.codec == Codec::H265);
    let pc_h265 = want_h265 && VideoDecoder::supports(Codec::H265);
    if want_h265 && !pc_h265 {
        log::warn!("no HEVC decoder on this PC (HEVC video extensions), streaming H.264 instead");
    }
    let mut codec_policy = CodecPolicy::new(pc_h265);

    while !stopped() {
        if let Some(video) = &mut video {
            video.sync(shared);
        }
        let (preferred, expected_hw) = shared.target.lock().unwrap().clone();
        if matches!(expected_hw, ExpectedHw::Unverified)
            && preferred.as_deref().is_some_and(wifi::is_plain)
        {
            status(Status::WaitingForDevice);
            wait(shared, &mut video, Duration::from_secs(1));
            continue;
        }
        let usable = |serial: &str| wanted(serial) && !too_old.contains(serial);
        let device = match pick_device(&config.adb, preferred.as_deref(), &usable) {
            Ok(Some(device)) => device,
            Ok(None) => {
                status(Status::WaitingForDevice);
                wait(shared, &mut video, Duration::from_secs(1));
                continue;
            }
            Err(message) => {
                status(Status::Error { message });
                wait(shared, &mut video, RETRY_DELAY);
                continue;
            }
        };
        let serial = device.serial.clone();
        let (allowed, session_hw) =
            plain_start_allowed(&device, &expected_hw, || config.adb.hw_serial(&serial, wifi::QUICK_TIMEOUT));
        if !allowed {
            log::warn!("refusing plain-TCP {serial}: handset identity does not match picked phone");
            invalidate_transport_guard(&mut shared.target.lock().unwrap(), &serial, &expected_hw);
            status(Status::WaitingForDevice);
            wait(shared, &mut video, Duration::from_secs(1));
            continue;
        }
        let wifi = device.is_wifi();
        if last_serial.as_deref() != Some(serial.as_str()) {
            wifi_rate = WifiRate::new(user_rate);
            wifi_failures = 0;
            last_serial = Some(serial.clone());
        }
        let mut camera = config.params.clone();
        let requested_codec = codec_policy.for_phone(&serial);
        if let Some(camera) = &mut camera {
            camera.codec = requested_codec;
        }
        if wifi && let Some(camera) = &mut camera {
            camera.key_frame_interval = Some(WIFI_KEY_FRAME_INTERVAL);
            camera.bit_rate = Some(wifi_rate.current);
        }
        let bitrate = camera.as_ref().and_then(|camera| camera.bit_rate).unwrap_or_default();
        let capture = SessionConfig { camera, mic: config.mic.as_ref().map(|mic| mic.source) };

        status(Status::Connecting { serial: serial.clone() });
        let started = Instant::now();
        let mut progress = SessionProgress { serial: &serial, delivered: false, vcam_gate: &mut vcam_gate };
        let result = match server::start(&config.adb, &serial, &config.server_file, &capture) {
            Ok(session) => {
                if let Some(on_zoom) = &config.on_zoom {
                    let on_zoom = on_zoom.clone();
                    session.log.on_zoom(move |z| on_zoom(z));
                }
                shared.stats.lock().unwrap().bitrate = bitrate;

                let link = Link { wifi, can_slow_down: wifi && wifi_rate.can_slow_down() };
                let result = stream_session(&session, video.as_mut(), link, &config, shared, &mut status, &mut progress);

                for socket in [&shared.video, &shared.audio, &shared.control] {
                    *socket.lock().unwrap() = None;
                }
                if let Some(mic) = &config.mic {
                    mic.bus.mark_gap();
                    if !stopped() {
                        (mic.on_audio)(AudioStatus::Reconnecting);
                    }
                }
                let problems = session.log.problems();
                session.close();
                *shared.stats.lock().unwrap() = Stats::default();
                result.map_err(|e| match e {
                    StreamEnd::Broken(e) => StreamEnd::Broken(format!("{e}{problems}")),
                    e => e,
                })
            }
            Err(e) => {
                if let (ServerError::Audio(header), Some(mic)) = (&e, &config.mic) {
                    (mic.on_audio)(unavailable_audio(*header));
                }
                Err(start_error_end(requested_codec, e))
            }
        };

        if stopped() {
            break;
        }
        if let Err(StreamEnd::Broken(e)) = &result
            && e.contains(server::OLD_ANDROID_ERROR)
        {
            log::warn!("{serial} is older than Android 12, not trying it again: {e}");
            too_old.insert(serial);
            if let Some(video) = &mut video {
                video.disconnected(shared);
            }
            continue;
        }
        if let Some(reason) = codec_policy.take_fallback(&serial, requested_codec, &result) {
            log::warn!("H.265 failed ({reason}); falling back to H.264");
            continue;
        }
        if !wifi {
            if let Some(video) = &mut video {
                video.disconnected(shared);
            }
            match result {
                Ok(()) | Err(StreamEnd::Congested | StreamEnd::CodecFallback { .. }) => wait(shared, &mut video, RETRY_DELAY),
                Err(StreamEnd::NoPicture) => {
                    status(Status::NoPicture { serial });
                    wait(shared, &mut video, NO_PICTURE_RETRY_DELAY);
                }
                Err(StreamEnd::EncoderFailed) => {
                    status(Status::EncoderFailed { serial });
                    wait(shared, &mut video, NO_PICTURE_RETRY_DELAY);
                }
                Err(StreamEnd::Broken(e)) => {
                    status(Status::Error { message: e });
                    wait(shared, &mut video, RETRY_DELAY);
                }
            }
            continue;
        }

        // Wi-Fi: keep the last picture while trying to get the stream back.
        let streamed = if progress.delivered { started.elapsed() } else { Duration::ZERO };
        wifi_failures = if streamed >= SHORT_SESSION { 0 } else { wifi_failures + 1 };
        // A phone that left the network says nothing about what the network can carry. A phone
        // that is no longer wanted is not asked.
        let alive = !matches!(result, Err(StreamEnd::Broken(_))) || (wanted(&serial) && wifi::is_alive(&config.adb, &serial));
        if video.is_some() {
            let congested = match &result {
                Err(StreamEnd::Congested) => true,
                Err(StreamEnd::Broken(_)) => progress.delivered && alive,
                _ => false,
            };
            wifi_rate.session_ended(streamed, congested);
        }
        match result {
            Ok(()) | Err(StreamEnd::Congested | StreamEnd::CodecFallback { .. }) => {}
            Err(StreamEnd::NoPicture) => {
                if let Some(video) = &mut video {
                    video.disconnected(shared);
                }
                status(Status::NoPicture { serial });
                wait(shared, &mut video, NO_PICTURE_RETRY_DELAY);
            }
            Err(StreamEnd::EncoderFailed) => {
                if let Some(video) = &mut video {
                    video.disconnected(shared);
                }
                status(Status::EncoderFailed { serial });
                wait(shared, &mut video, NO_PICTURE_RETRY_DELAY);
            }
            Err(StreamEnd::Broken(_)) if !alive => {
                let still_wanted = || !stopped() && wanted(&serial);
                match bring_back(
                    &config.adb,
                    &serial,
                    session_hw.as_deref(),
                    &mut status,
                    &mut |d| wait(shared, &mut video, d),
                    &still_wanted,
                ) {
                    Some(back) => {
                        follow_serial(&mut shared.target.lock().unwrap(), &serial, &back, session_hw.as_deref());
                        last_serial = Some(back.clone()); // the same phone: keep its bit rate
                        if back != serial
                            && let Some(on_serial) = &config.on_serial
                        {
                            on_serial(&serial, &back);
                        }
                        if wifi_failures >= 2 {
                            wait(shared, &mut video, retry_delay(wifi_failures));
                        }
                    }
                    None => {
                        // Wait for it like for any phone; the app keeps looking for it.
                        // A temporary Transport-bound pick ends when its live transport dies.
                        invalidate_transport_guard(&mut shared.target.lock().unwrap(), &serial, &expected_hw);
                        if let Some(video) = &mut video {
                            video.disconnected(shared);
                        }
                        status(Status::WaitingForDevice);
                    }
                }
            }
            Err(StreamEnd::Broken(e)) => {
                if wifi_failures >= 2 {
                    if let Some(video) = &mut video {
                        video.disconnected(shared);
                    }
                    status(Status::Error { message: e });
                } else {
                    log::info!("Wi-Fi stream ended, starting again: {e}");
                }
                wait(shared, &mut video, retry_delay(wifi_failures));
            }
        }
    }
    status(Status::Stopped);
}

/// Sleeps `d` in short steps, putting the pause slate on the virtual camera as soon as pause
/// is pressed even while no phone is streaming.
fn wait(shared: &Shared, video: &mut Option<VideoOutput<'_>>, d: Duration) {
    let until = Instant::now() + d;
    while !shared.stop.load(Ordering::SeqCst) && Instant::now() < until {
        if let Some(video) = video {
            video.sync(shared);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Connects a Wi-Fi phone that stopped answering again, a few times, as long as it is still
/// wanted. Returns its serial once it is back and (for plain TCP) confirmed to be the same handset.
fn bring_back(
    adb: &Adb,
    serial: &str,
    session_hw: Option<&str>,
    status: &mut impl FnMut(Status),
    pause: &mut impl FnMut(Duration),
    still_wanted: &impl Fn() -> bool,
) -> Option<String> {
    for attempt in 1..=RECONNECT_TRIES {
        if !still_wanted() {
            return None;
        }
        status(Status::Reconnecting { serial: serial.to_string(), attempt, tries: RECONNECT_TRIES });
        if let Some(back) = wifi::reconnect(adb, serial, still_wanted) {
            if !still_wanted() {
                // Forgotten while it was being connected.
                let _ = adb.disconnect_within(&back, wifi::QUICK_TIMEOUT);
                return None;
            }
            if !plain_reconnect_allowed(&back, session_hw, || adb.hw_serial(&back, wifi::QUICK_TIMEOUT)) {
                log::warn!("refusing plain-TCP reconnect on {back}: handset identity does not match");
                return None;
            }
            log::info!("{serial} is back as {back}");
            return Some(back);
        }
        pause(RETRY_DELAY);
    }
    None
}

/// Checks whether a plain-TCP (`ip:5555`) device may start streaming under `expected`, returning
/// `(allowed, session_hw)` where `session_hw` is the confirmed hardware serial for reconnect checks.
fn plain_start_allowed(
    device: &Device,
    expected: &ExpectedHw,
    probe: impl FnOnce() -> Option<String>,
) -> (bool, Option<String>) {
    if !wifi::is_plain(&device.serial) {
        return (true, None);
    }
    match expected {
        ExpectedHw::Unverified => (false, None),
        ExpectedHw::Exact(hw) => {
            if probe().as_deref() == Some(hw.as_str()) {
                (true, Some(hw.clone()))
            } else {
                (false, None)
            }
        }
        ExpectedHw::Transport(tid) => {
            if device.transport_id.as_deref() == Some(tid.as_str()) {
                (true, None)
            } else {
                (false, None)
            }
        }
        ExpectedHw::Any => (true, probe()),
    }
}

/// Demotes a temporary `ExpectedHw::Transport` guard to `ExpectedHw::Unverified` once that
/// transport has ended or been replaced, so the outer loop cannot stream a replacement handset.
fn invalidate_transport_guard(target: &mut (Option<String>, ExpectedHw), serial: &str, used: &ExpectedHw) {
    if let ExpectedHw::Transport(tid) = used
        && target.0.as_deref() == Some(serial)
        && matches!(&target.1, ExpectedHw::Transport(cur) if cur == tid)
    {
        target.1 = ExpectedHw::Unverified;
    }
}

/// Plain-TCP reconnect requires confirming that the same physical handset (`session_hw`) answers
/// on the new transport; another handset that reused the IP is refused.
fn plain_reconnect_allowed(
    back: &str,
    session_hw: Option<&str>,
    probe: impl FnOnce() -> Option<String>,
) -> bool {
    if !wifi::is_plain(back) {
        return true;
    }
    let Some(expected) = session_hw else {
        return false;
    };
    probe().as_deref() == Some(expected)
}

/// A phone came back as `new`: if it was the preferred one (or the controller temporarily pointed
/// `preferred` at its USB serial while plain TCP was away), it still is. Any other preferred phone
/// (or none: automatic) stays as it was.
fn follow_serial(target: &mut (Option<String>, ExpectedHw), old: &str, new: &str, session_hw: Option<&str>) {
    if target.0.as_deref() == Some(old) {
        target.0 = Some(new.to_string());
    } else if wifi::is_plain(new)
        && let Some(hw) = session_hw
        && target.0.as_deref() == Some(hw)
    {
        target.0 = Some(new.to_string());
        target.1 = ExpectedHw::Exact(hw.to_string());
    }
}

/// The bit rate Wi-Fi sessions ask for: the user's choice as the top, a step down whenever the
/// network cannot carry it, a step back up after `WIFI_SPEEDUP_AFTER` of streaming without trouble.
struct WifiRate {
    current: u32,
    /// The user's bit rate, or `WIFI_START_BITRATE` when it is automatic.
    top: u32,
    /// Streaming time since the last change.
    clean: Duration,
}

impl WifiRate {
    fn new(user: Option<u32>) -> Self {
        let top = user.unwrap_or(WIFI_START_BITRATE);
        Self { current: top, top, clean: Duration::ZERO }
    }

    fn can_slow_down(&self) -> bool {
        self.current > WIFI_MIN_BITRATE
    }

    /// After a session that gave a picture for `streamed`; `congested` when it ended because
    /// the network could not keep up.
    fn session_ended(&mut self, streamed: Duration, congested: bool) {
        let old = self.current;
        if congested {
            self.clean = Duration::ZERO;
            if self.can_slow_down() {
                self.current = ((self.current as f64 * WIFI_SLOWDOWN).round() as u32).max(WIFI_MIN_BITRATE);
            }
        } else {
            self.clean += streamed;
            if self.clean >= WIFI_SPEEDUP_AFTER && self.current < self.top {
                self.clean = Duration::ZERO;
                self.current = ((self.current as f64 / WIFI_SLOWDOWN).round() as u32).min(self.top);
            }
        }
        if self.current != old {
            log::info!("Wi-Fi bit rate {:.1} → {:.1} Mbit/s", old as f32 / 1e6, self.current as f32 / 1e6);
        }
    }
}

/// How long to wait before the next Wi-Fi session after `failures` short ones in a row: at
/// once for a single hiccup, then longer and longer.
fn retry_delay(failures: u32) -> Duration {
    match failures {
        0 | 1 => Duration::from_millis(500),
        n => RETRY_DELAY.saturating_mul(1 << (n - 2).min(8)).min(NO_PICTURE_RETRY_DELAY),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum StreamEnd {
    NoPicture,
    /// The phone's hardware video encoder failed before delivering the first frame.
    EncoderFailed,
    /// Frames kept arriving late: the network cannot carry this bit rate.
    Congested,
    /// H.265 failed at the phone encoder or PC decoder; retry immediately on H.264 without
    /// stepping down Wi-Fi bit rate or marking the lens broken.
    CodecFallback { pc: bool, reason: String },
    Broken(String),
}

/// Tracks whether H.265 may be requested for each phone, falling back to H.264 on PC-side
/// decoder errors (for all phones) or phone-side encoder/no-picture failures (for that phone).
struct CodecPolicy {
    pc_h265: bool,
    phone_h265_failed: HashSet<String>,
}

impl CodecPolicy {
    fn new(pc_h265: bool) -> Self {
        Self { pc_h265, phone_h265_failed: HashSet::new() }
    }

    fn for_phone(&self, serial: &str) -> Codec {
        if self.pc_h265 && !self.phone_h265_failed.contains(serial) {
            Codec::H265
        } else {
            Codec::H264
        }
    }

    fn take_fallback<'a>(
        &mut self,
        serial: &str,
        requested: Codec,
        result: &'a Result<(), StreamEnd>,
    ) -> Option<&'a str> {
        match result {
            Err(StreamEnd::CodecFallback { pc, reason }) => {
                if *pc {
                    self.pc_h265 = false;
                } else {
                    self.phone_h265_failed.insert(serial.to_string());
                }
                Some(reason.as_str())
            }
            Err(StreamEnd::NoPicture | StreamEnd::EncoderFailed) if requested == Codec::H265 => {
                self.phone_h265_failed.insert(serial.to_string());
                Some(if matches!(result, Err(StreamEnd::EncoderFailed)) { "encoder failed" } else { "no picture" })
            }
            _ => None,
        }
    }
}

fn start_error_end(codec: Codec, err: ServerError) -> StreamEnd {
    let msg = err.to_string();
    if codec == Codec::H265
        && !msg.contains(server::OLD_ANDROID_ERROR)
        && matches!(err, ServerError::Exited(_) | ServerError::Codec { .. })
    {
        return StreamEnd::CodecFallback { pc: false, reason: msg };
    }
    StreamEnd::Broken(msg)
}

fn decode_stream_end(codec: Codec, reason: String) -> StreamEnd {
    if codec == Codec::H265 {
        StreamEnd::CodecFallback { pc: true, reason }
    } else {
        StreamEnd::Broken(reason)
    }
}

impl From<String> for StreamEnd {
    fn from(e: String) -> Self {
        StreamEnd::Broken(e)
    }
}

/// The phone to stream from: `preferred` only when it is ready (never traded for another one),
/// or with `None`, the first ready phone, USB first.
fn pick_device(adb: &Adb, preferred: Option<&str>, wanted: &impl Fn(&str) -> bool) -> Result<Option<Device>, String> {
    let mut devices = adb.devices().map_err(|e| e.to_string())?;
    devices.retain(|d| wanted(&d.serial));
    Ok(adb::choose(&devices, preferred).cloned())
}

#[derive(Clone, Copy)]
struct Link {
    wifi: bool,
    /// The bit rate can still go down, so falling behind again and again ends the session.
    can_slow_down: bool,
}

struct SessionProgress<'a> {
    serial: &'a str,
    delivered: bool,
    vcam_gate: &'a mut VcamGate,
}

fn unavailable_audio(header: AudioHeader) -> AudioStatus {
    match header {
        AudioHeader::Disabled => AudioStatus::Unsupported,
        _ => AudioStatus::Failed { message: ServerError::Audio(header).to_string() },
    }
}

fn stream_session(
    session: &Session,
    video: Option<&mut VideoOutput<'_>>,
    link: Link,
    config: &PipelineConfig,
    shared: &Shared,
    status: &mut impl FnMut(Status),
    progress: &mut SessionProgress<'_>,
) -> Result<(), StreamEnd> {
    for (slot, socket) in [
        (&shared.video, &session.video),
        (&shared.audio, &session.audio),
        (&shared.control, &session.control),
    ] {
        *slot.lock().unwrap() = socket.as_ref().map(TcpStream::try_clone).transpose().map_err(|e| e.to_string())?;
    }
    let mic = config.mic.as_ref();
    let audio = mic.zip(session.audio.as_ref());
    let Some(video) = video else {
        let (mic, socket) = audio.expect("an audio-only session has a raw PCM socket");
        return read_audio_socket(socket, mic, link, &shared.stop, || {
            progress.delivered = true;
            status(Status::Listening { serial: progress.serial.to_string(), device: session.device_name.clone() });
            (mic.on_audio)(AudioStatus::Live);
        })
        .map_err(|e| format!("audio stream ended: {e}").into());
    };

    let Some((mic, socket)) = audio else {
        if let Some((mic, header)) = mic.zip(session.audio_header) {
            (mic.on_audio)(unavailable_audio(header));
        }
        return stream_video(video, session, link, config, shared, status, progress);
    };

    let stop_audio = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let reader = std::thread::Builder::new().name("audio-reader".into()).spawn_scoped(scope, || {
            let result = read_audio_socket(socket, mic, link, &stop_audio, || (mic.on_audio)(AudioStatus::Live));
            if let Err(e) = result
                && !stop_audio.load(Ordering::SeqCst)
                && !shared.stop.load(Ordering::SeqCst)
            {
                let _ = socket.shutdown(Shutdown::Both);
                let message = format!("audio stream ended: {e}");
                log::warn!("{message}");
                mic.bus.mark_gap();
                (mic.on_audio)(AudioStatus::Failed { message });
            }
        });
        if let Err(e) = &reader {
            let _ = socket.shutdown(Shutdown::Both);
            (mic.on_audio)(AudioStatus::Failed { message: format!("start audio reader: {e}") });
        }
        let result = stream_video(video, session, link, config, shared, status, progress);
        stop_audio.store(true, Ordering::SeqCst);
        let _ = socket.shutdown(Shutdown::Both);
        if let Ok(reader) = reader {
            reader.join().expect("audio reader panicked");
        }
        result
    })
}

fn read_audio_socket(
    socket: &TcpStream,
    mic: &PipelineMic,
    link: Link,
    stop: &AtomicBool,
    on_first_packet: impl FnOnce(),
) -> io::Result<()> {
    let timeout = if link.wifi { STALL_TIMEOUT_WIFI } else { STALL_TIMEOUT };
    socket.set_read_timeout(Some(timeout))?;
    run_audio(socket, &mic.bus, stop, on_first_packet)?;
    if stop.load(Ordering::SeqCst) {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::UnexpectedEof, "phone closed the audio socket"))
    }
}

pub(crate) fn run_audio<R: Read>(
    reader: R,
    bus: &AudioBus,
    stop: &AtomicBool,
    on_first_packet: impl FnOnce(),
) -> io::Result<()> {
    let mut reader = BufReader::new(reader);
    let mut first = Some(on_first_packet);
    let mut data = Vec::new();
    // EOF between packets is normal. Once a packet starts, read_packet_into reports a truncated one.
    while !stop.load(Ordering::SeqCst) && !reader.fill_buf()?.is_empty() {
        if let PacketHead::Frame { pts_us, .. } = protocol::read_packet_into(&mut reader, &mut data)? {
            if !data.len().is_multiple_of(4) {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "unaligned stereo PCM packet"));
            }
            if !data.is_empty() {
                bus.push_stereo_s16(&data, pts_us);
                if let Some(on_first_packet) = first.take() {
                    on_first_packet();
                }
            }
        }
    }
    Ok(())
}

struct PreviewDelivery<'a> {
    slot: Option<&'a PreviewSlot>,
    preview_conv: Option<FrameConverter>,
    error_logged: bool,
}

/// A preview that fails to render is dropped without stopping the camera; the first failure is logged.
fn preview_result<T>(result: Result<T, FrameError>, error_logged: &mut bool) -> Option<T> {
    result
        .inspect_err(|e| {
            if !std::mem::replace(error_logged, true) {
                log::warn!("preview: {e}");
            }
        })
        .ok()
}

fn sync_vcam_shape<V>(
    vcam: &PauseVcam<V>,
    converter: &mut FrameConverter,
    shape: impl FnOnce(&V) -> FrameShape,
) {
    let current = {
        let guard = vcam.lock();
        shape(&guard)
    };
    if converter.shape() != current {
        converter.set_output(current);
    }
}

fn deliver(
    picture: &Nv12Frame<'_>,
    converter: &mut FrameConverter,
    preview: &mut PreviewDelivery<'_>,
    uncropped: bool,
    mut send_frame: impl FnMut(&[u8], &mut dyn FnMut()),
) -> Result<Instant, FrameError> {
    let slot = preview.slot.filter(|slot| slot.is_enabled());
    let separate_preview = slot.is_some() && uncropped && converter.has_crop() && !picture.prescaled;
    if !separate_preview {
        preview.preview_conv = None;
    }
    converter.convert(picture)?;
    let FrameShape { width: vw, height: vh, format } = converter.shape();
    let preview_frame = if slot.is_none() {
        None
    } else if separate_preview {
        let (pw, ph) = preview_size(vw, vh);
        let target = FrameShape { width: pw, height: ph, format: PixelFormat::Bgr24 };
        if preview.preview_conv.as_ref().is_some_and(|conv| conv.shape() != target) {
            preview.preview_conv = None;
        }
        let preview_conv = preview.preview_conv.get_or_insert_with(|| FrameConverter::new(pw, ph));
        converter.copy_adjustments_to(preview_conv);
        preview_result(preview_conv.convert(picture), &mut preview.error_logged).map(|pbgr| (pbgr, pw, ph))
    } else if format == PixelFormat::Nv12 {
        let (pw, ph) = preview_size(vw, vh);
        preview_result(converter.render_preview(pw, ph), &mut preview.error_logged).map(|()| (converter.preview_output(), pw, ph))
    } else {
        Some((converter.output(), vw, vh))
    };
    let bgr = converter.output();
    let mut offer_preview = || {
        if let (Some(slot), Some((pbgr, pw, ph))) = (slot, preview_frame) {
            slot.offer(pbgr, pw, ph);
        }
    };
    send_frame(bgr, &mut offer_preview);
    Ok(Instant::now())
}

/// Skips GPU crop and scale while paused (keeping decoder references intact) or while the crop
/// editor needs the full uncropped picture, and restores the configured prescale on resume.
fn prescale_for_frame(
    paused: bool,
    uncropped: bool,
    picture_size: Option<(u32, u32)>,
    compute: impl FnOnce(u32, u32) -> Option<Prescale>,
) -> Option<Prescale> {
    if paused || uncropped {
        return None;
    }
    picture_size.and_then(|(w, h)| compute(w, h))
}

#[derive(Default)]
struct VcamGate {
    last_sent: Option<Instant>,
}

impl VcamGate {
    /// `watched` is true when a consumer or the preview needs every decoded picture.
    fn admit(&mut self, watched: bool, now: Instant) -> bool {
        let admitted = watched || self.last_sent.is_none_or(|last| now.duration_since(last) >= IDLE_VCAM_INTERVAL);
        if admitted {
            self.last_sent = Some(now);
        }
        admitted
    }
}

fn on_picture(
    progress: &mut SessionProgress<'_>,
    period_frames: &mut u32,
    watched: bool,
    now: Instant,
    (pts_us, started): (u64, Instant),
    audio_sync: Option<(&mut LagMeter, impl FnOnce(f32))>,
    deliver: impl FnOnce() -> Result<Instant, FrameError>,
) -> Result<(), FrameError> {
    progress.delivered = true;
    *period_frames += 1;
    let sent = if progress.vcam_gate.admit(watched, now) { deliver() } else { Ok(now) };
    if let Some((lag, set_latency)) = audio_sync {
        let video_at = *sent.as_ref().unwrap_or(&now);
        let latency = lag.lag(pts_us, started) + video_at.duration_since(started);
        set_latency(latency.as_secs_f32() * 1000.0);
    }
    sent.map(|_| ())
}

/// Sends the neutral slate once the pause flag is set and `converter` does not already hold it.
fn sync_slate<V>(
    vcam: &PauseVcam<V>,
    flag: &AtomicBool,
    converter: &mut FrameConverter,
    shape: impl FnOnce(&V) -> FrameShape,
    send: impl FnOnce(&V, &[u8]),
) {
    if !flag.load(Ordering::SeqCst) || converter.holds_slate() {
        return;
    }
    vcam.with_pause_state(flag, |cam, paused| {
        if paused {
            let current = shape(cam);
            if converter.shape() != current {
                converter.set_output(current);
            }
            send(cam, converter.show_slate());
        }
    });
}

/// The frame to send when the phone is gone: dimmed picture, or the slate itself if paused.
fn disconnected_frame(converter: &mut FrameConverter, paused: bool) -> &[u8] {
    if paused { converter.show_slate() } else { converter.dim() }
}

/// The first frame of a new output: the slate if paused or waking from standby, black unless
/// the last picture stays.
fn opening_frame(converter: &mut FrameConverter, opening: OpeningFrame, paused: bool) -> Option<&[u8]> {
    if paused || opening == OpeningFrame::Slate {
        Some(converter.show_slate())
    } else {
        (opening == OpeningFrame::Black).then(|| converter.output())
    }
}

struct VideoOutput<'a> {
    vcam: &'a PauseVcam<VirtualCamera>,
    converter: FrameConverter,
}

impl<'a> VideoOutput<'a> {
    fn new(vcam: &'a PauseVcam<VirtualCamera>, shared: &Shared, opening: OpeningFrame) -> Self {
        let (w, h, format) = {
            let cam = vcam.lock();
            (cam.width(), cam.height(), cam.format())
        };
        let mut converter = FrameConverter::with_format(w, h, format);
        vcam.with_pause_state(&shared.video_paused, |cam, paused| {
            if let Some(frame) = opening_frame(&mut converter, opening, paused) {
                cam.send_frame(frame);
            }
        });
        Self { vcam, converter }
    }

    fn sync(&mut self, shared: &Shared) {
        sync_vcam_shape(
            self.vcam,
            &mut self.converter,
            |cam| FrameShape { width: cam.width(), height: cam.height(), format: cam.format() },
        );
        sync_slate(
            self.vcam,
            &shared.video_paused,
            &mut self.converter,
            |cam| FrameShape { width: cam.width(), height: cam.height(), format: cam.format() },
            VirtualCamera::send_frame,
        );
    }

    fn disconnected(&mut self, shared: &Shared) {
        sync_vcam_shape(
            self.vcam,
            &mut self.converter,
            |cam| FrameShape { width: cam.width(), height: cam.height(), format: cam.format() },
        );
        self.vcam.with_pause_state(&shared.video_paused, |cam, paused| {
            cam.send_frame(disconnected_frame(&mut self.converter, paused));
        });
    }
}

/// Reads the video stream of one session. Returns `Ok` when stopped on request.
fn stream_video(
    output: &mut VideoOutput<'_>,
    session: &Session,
    link: Link,
    config: &PipelineConfig,
    shared: &Shared,
    status: &mut impl FnMut(Status),
    progress: &mut SessionProgress<'_>,
) -> Result<(), StreamEnd> {
    let (first_timeout, stall_timeout) =
        if link.wifi { (FIRST_FRAME_TIMEOUT_WIFI, STALL_TIMEOUT_WIFI) } else { (FIRST_FRAME_TIMEOUT, STALL_TIMEOUT) };
    let socket = session.video.as_ref().expect("camera session has a video socket");
    socket.set_read_timeout(Some(first_timeout)).map_err(|e| e.to_string())?;
    let dump = match &config.dump {
        Some(path) => Some(File::create(path).map_err(|e| format!("{}: {e}", path.display()))?),
        None => None,
    };
    let mut reader = BufReader::with_capacity(1 << 20, Tee { inner: socket, copy: dump });
    let mut data = Vec::new();

    let mut decoder: Option<VideoDecoder> = None;
    let mut period_start = Instant::now();
    let mut period_frames = 0u32;
    let mut period_busy = Duration::ZERO;
    let mut frame_error = None;
    let mut stall_timeout_set = false;
    let mut catch_up = link.wifi.then(CatchUp::default);
    let mut audio_sync = config.mic.as_ref().filter(|_| session.audio.is_some()).map(|mic| (&mic.bus, LagMeter::default()));
    let VideoOutput { vcam, converter } = output;
    let mut preview = PreviewDelivery {
        slot: config.preview.as_deref(),
        preview_conv: None,
        error_logged: false,
    };

    loop {
        // A stop that came while the server was starting had no socket to shut down, and a
        // healthy stream never fails a read, so the flag is checked on every packet too.
        if shared.stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        let packet = match protocol::read_packet_into(&mut reader, &mut data) {
            Ok(p) => p,
            Err(_) if shared.stop.load(Ordering::SeqCst) => return Ok(()),
            // Over USB, no first frame means the lens gives no picture (some listed lenses
            // never do) unless the server reported an encoder failure. Over Wi-Fi it may just be
            // the network, unless the server says otherwise.
            Err(e) if !progress.delivered => {
                std::thread::sleep(server::LOG_GRACE);
                if session.log.encoder_failed() {
                    return Err(StreamEnd::EncoderFailed);
                }
                if !link.wifi || session.log.camera_failed() {
                    return Err(StreamEnd::NoPicture);
                }
                return Err(format!("no video from the phone: {e}").into());
            }
            Err(e) => return Err(format!("video stream ended: {e}").into()),
        };

        let started = Instant::now();
        match packet {
            PacketHead::Session { width, height } => {
                log::info!("session {width}x{height} ({})", session.codec.as_str());
                decoder = Some(
                    VideoDecoder::new(session.codec, width, height)
                        .map_err(|e| decode_stream_end(session.codec, e.to_string()))?,
                );
                if let Some(c) = catch_up.as_mut() {
                    c.reset();
                    shared.stats.lock().unwrap().lag_ms = None;
                    (period_start, period_frames, period_busy) = (started, 0, Duration::ZERO);
                }
                if let Some((_, lag)) = &mut audio_sync {
                    lag.reset();
                }
                status(Status::Streaming { serial: progress.serial.to_string(), device: session.device_name.clone(), width, height });
            }
            PacketHead::Config => {
                if let Some(d) = decoder.as_mut() {
                    d.decode(&data, 0, &mut |_| {})
                        .map_err(|e| decode_stream_end(session.codec, e.to_string()))?;
                }
            }
            PacketHead::Frame { pts_us, key_frame } => {
                let Some(d) = decoder.as_mut() else { continue };
                sync_vcam_shape(
                    vcam,
                    converter,
                    |cam| FrameShape { width: cam.width(), height: cam.height(), format: cam.format() },
                );
                sync_slate(
                    vcam,
                    &shared.video_paused,
                    converter,
                    |cam| FrameShape { width: cam.width(), height: cam.height(), format: cam.format() },
                    VirtualCamera::send_frame,
                );
                if let Some(c) = catch_up.as_mut() {
                    match c.check(pts_us, key_frame, started) {
                        Verdict::Show => {}
                        Verdict::Skip => continue,
                        Verdict::Congested if link.can_slow_down => return Err(StreamEnd::Congested),
                        Verdict::Congested => continue,
                    }
                }
                converter.set_mirror(shared.mirror.load(Ordering::Relaxed));
                converter.set_rotation(shared.rotation.load(Ordering::Relaxed));
                converter.set_color(ColorAdjust::from_bits(shared.color.load(Ordering::Relaxed)));
                converter.set_crop(Crop::from_bits(shared.crop.load(Ordering::Relaxed)));
                let uncropped = preview.slot.is_some_and(PreviewSlot::wants_uncropped);
                let prescale = prescale_for_frame(shared.paused(), uncropped, d.picture_size(), |w, h| converter.prescale(w, h));
                d.set_prescale(prescale);
                // Decoding goes on while paused so the references stay intact and the picture is
                // back with the next frame.
                d.decode(&data, pts_us, &mut |picture| {
                    let paused = shared.paused();
                    let watched = !paused
                        && (preview.slot.is_some_and(PreviewSlot::is_enabled) || vcam.lock().is_connected());
                    let sync = audio_sync.as_mut().map(|(bus, lag)| (lag, |ms| bus.set_video_latency_ms(ms)));
                    if let Err(e) = on_picture(progress, &mut period_frames, watched, Instant::now(), (pts_us, started), sync, || {
                        sync_vcam_shape(
                            vcam,
                            converter,
                            |cam| FrameShape { width: cam.width(), height: cam.height(), format: cam.format() },
                        );
                        if paused {
                            // The gate lets this through at the idle rate: the slate again, no conversion.
                            vcam.with_pause_state(&shared.video_paused, |cam, still_paused| {
                                if still_paused {
                                    cam.send_frame(converter.show_slate());
                                }
                            });
                            return Ok(Instant::now());
                        }
                        deliver(picture, converter, &mut preview, uncropped, |bgr, offer_preview| {
                            vcam.send_if_live(&shared.video_paused, bgr, VirtualCamera::send_frame, offer_preview);
                        })
                    }) {
                        frame_error = Some(e.to_string());
                    }
                })
                .map_err(|e| decode_stream_end(session.codec, e.to_string()))?;
                if let Some(e) = frame_error.take() {
                    return Err(e.into());
                }
                if progress.delivered && !stall_timeout_set {
                    socket.set_read_timeout(Some(stall_timeout)).map_err(|e| e.to_string())?;
                    stall_timeout_set = true;
                }
            }
        }
        period_busy += started.elapsed();

        let elapsed = period_start.elapsed();
        if elapsed >= STATS_PERIOD {
            let mut stats = shared.stats.lock().unwrap();
            stats.fps = period_frames as f32 / elapsed.as_secs_f32();
            stats.process_ms = period_busy.as_secs_f32() * 1000.0 / period_frames.max(1) as f32;
            stats.lag_ms = catch_up.as_mut().map(|c| round_lag_ms(c.take_peak()));
            log::info!("{:.1} fps, {:.1} ms per frame", stats.fps, stats.process_ms);
            (period_start, period_frames, period_busy) = (Instant::now(), 0, Duration::ZERO);
        }
    }
}

/// How far behind the phone the picture is: time passed on the PC since the reference frame
/// minus time passed on the phone's clock. Frames that sat in a queue make the difference grow.
#[derive(Default)]
struct LagMeter {
    /// PC time and phone time of the reference frame.
    base: Option<(Instant, u64)>,
    /// The smallest difference seen, in microseconds: the frame that came through fastest.
    min_offset: i64,
    last: Option<Instant>,
}

impl LagMeter {
    fn lag(&mut self, pts_us: u64, now: Instant) -> Duration {
        let (t0, p0) = *self.base.get_or_insert((now, pts_us));
        let offset = now.duration_since(t0).as_micros() as i64 - (pts_us as i64 - p0 as i64);
        // Let the minimum rise by 1 ms per second, so a slow drift between the two clocks
        // (a fraction of a second per hour) is never taken for lag.
        let leak = self.last.map_or(0, |l| now.duration_since(l).as_micros() as i64 / 1000);
        self.min_offset = (self.min_offset + leak).min(offset);
        self.last = Some(now);
        Duration::from_micros((offset - self.min_offset).max(0) as u64)
    }

    fn reset(&mut self) {
        *self = Self::default();
    }
}

enum Verdict {
    Show,
    Skip,
    /// Skipping ahead keeps being needed.
    Congested,
}

/// Skips frames up to the next key frame once the picture is `MAX_LAG` behind.
#[derive(Default)]
struct CatchUp {
    lag: LagMeter,
    peak: Duration,
    skipping_since: Option<Instant>,
    skipped: u32,
    /// When each recent catch-up started.
    recent: VecDeque<Instant>,
}

impl CatchUp {
    fn check(&mut self, pts_us: u64, key_frame: bool, now: Instant) -> Verdict {
        let behind = self.lag.lag(pts_us, now);
        self.peak = self.peak.max(behind);
        let Some(since) = self.skipping_since else {
            if behind <= MAX_LAG {
                return Verdict::Show;
            }
            log::info!("{} ms behind, skipping to the next key frame", behind.as_millis());
            self.skipping_since = Some(now);
            self.skipped = 1;
            self.recent.retain(|t| now.duration_since(*t) < CONGESTION_WINDOW);
            self.recent.push_back(now);
            if self.recent.len() >= CONGESTION_SKIPS {
                self.recent.clear();
                return Verdict::Congested;
            }
            return Verdict::Skip;
        };
        let caught_up = behind <= MAX_LAG / 2;
        if key_frame && (caught_up || now.duration_since(since) > MAX_SKIP) {
            log::info!("skipped {} frames, {} ms behind now", self.skipped, behind.as_millis());
            if !caught_up {
                // The PC cannot keep up; measure from here instead of skipping forever.
                self.reset();
                self.lag.lag(pts_us, now);
            }
            self.skipping_since = None;
            return Verdict::Show;
        }
        self.skipped += 1;
        Verdict::Skip
    }

    fn take_peak(&mut self) -> Duration {
        std::mem::take(&mut self.peak)
    }

    fn reset(&mut self) {
        self.lag.reset();
        self.peak = Duration::ZERO;
    }
}

fn round_lag_ms(lag: Duration) -> u32 {
    let rounded = (lag.as_millis() + 5) / 10 * 10;
    rounded.min(u32::MAX as u128) as u32
}

/// Copies everything read into an optional file.
struct Tee<'a> {
    inner: &'a TcpStream,
    copy: Option<File>,
}

impl Read for Tee<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        if let Some(f) = self.copy.as_mut() {
            f.write_all(&buf[..n])?;
        }
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::MeterSlot;
    use std::io::Cursor;

    fn audio_packet(pts_and_flags: u64, pcm: &[u8]) -> Vec<u8> {
        let mut bytes = pts_and_flags.to_be_bytes().to_vec();
        bytes.extend((pcm.len() as u32).to_be_bytes());
        bytes.extend(pcm);
        bytes
    }

    #[test]
    fn audio_reader_delivers_pcm_and_calls_back_once() {
        let bus = AudioBus::new(MeterSlot::new());
        let mut input = audio_packet(1 << 62, &[0xff]);
        input.extend([0x80, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1]);
        input.extend(audio_packet(10_000, &[]));
        // Feed >40 ms of PCM so AudioBus clears its startup jitter buffer and fade-in.
        let pos = [0u8, 0x40, 0, 0x40].repeat(2_200);
        let neg = [0u8, 0xc0, 0, 0xc0].repeat(2_200);
        input.extend(audio_packet(20_000, &pos));
        input.extend(audio_packet(65_833, &neg));
        let mut first_packets = 0;
        run_audio(Cursor::new(input), &bus, &AtomicBool::new(false), || {
            assert_eq!(bus.stats().packets_received, 1);
            first_packets += 1;
        }).unwrap();
        assert_eq!(first_packets, 1);
        assert_eq!(bus.stats().packets_received, 2);
        let mut pulled = Vec::new();
        for _ in 0..8 {
            let mut block = [0.0_f32; 480];
            bus.pull_mono_f32(&mut block, 0, 0.0);
            pulled.extend_from_slice(&block);
        }
        assert!(pulled.iter().any(|&s| s > 0.25), "expected positive post-warmup PCM");
        assert!(pulled.iter().any(|&s| s < -0.25), "expected negative post-warmup PCM");
    }

    #[test]
    fn audio_reader_distinguishes_eof_and_invalid_pcm() {
        let bus = AudioBus::new(MeterSlot::new());
        let stop = AtomicBool::new(false);
        let no_audio = || panic!("no PCM delivered");
        run_audio(Cursor::new([]), &bus, &stop, no_audio).unwrap();
        let unaligned = audio_packet(10_000, &[1, 2, 3]);
        let truncated = audio_packet(10_000, &[1, 2, 3, 4]);
        for (input, error) in [
            (unaligned.as_slice(), io::ErrorKind::InvalidData),
            (&truncated[..truncated.len() - 1], io::ErrorKind::UnexpectedEof),
        ] {
            assert_eq!(run_audio(Cursor::new(input), &bus, &stop, no_audio).unwrap_err().kind(), error);
        }
        assert_eq!(bus.stats().packets_received, 0);
    }

    #[test]
    fn delivery_keeps_the_committed_crop_on_the_virtual_camera() {
        let (w, h) = (32, 16);
        let y: Vec<_> = (0..w * h).map(|i| (16 + i % w * 6) as u8).collect();
        let uv = vec![128; (w * h / 2) as usize];
        let picture = Nv12Frame {
            width: w,
            height: h,
            y: &y,
            y_stride: w,
            uv: &uv,
            uv_stride: w,
            color: Default::default(),
            prescaled: false,
        };
        let setup = |w, h| {
            let mut converter = FrameConverter::new(w, h);
            converter.set_mirror(true);
            converter.set_rotation(90);
            converter.set_color(ColorAdjust { brightness: 20, ..ColorAdjust::default() });
            converter
        };
        let (vw, vh) = (1280, 720);
        let (pw, ph) = (960, 540);
        let crop = Crop::percent(25.0, 25.0, 0.0, 0.0);
        let mut cropped_converter = setup(vw, vh);
        cropped_converter.set_crop(crop);
        let expected_vcam = cropped_converter.convert(&picture).unwrap();
        let mut uncropped_converter = setup(pw, ph);
        let expected_uncropped = uncropped_converter.convert(&picture).unwrap();
        let mut cropped_at_preview_size = setup(pw, ph);
        cropped_at_preview_size.set_crop(crop);
        assert_ne!(expected_uncropped, cropped_at_preview_size.convert(&picture).unwrap());

        for editing in [true, false] {
            let mut converter = setup(vw, vh);
            converter.set_crop(crop);
            let slot = PreviewSlot::default();
            slot.set_enabled(true);
            slot.set_uncropped(editing);
            let mut preview = PreviewDelivery {
                slot: Some(&slot),
                preview_conv: None,
                error_logged: false,
            };
            let mut received = Vec::new();
            deliver(&picture, &mut converter, &mut preview, slot.wants_uncropped(), |bgr, offer| {
                received.extend_from_slice(bgr);
                offer();
            })
            .unwrap();
            assert_eq!(received, expected_vcam);
            let mut preview_bytes = Vec::new();
            let size = slot.take(&mut preview_bytes, || {}).map(|(w, h, _)| (w, h));
            if editing {
                assert_eq!(size, Some((pw, ph)));
                assert_eq!(preview_bytes, expected_uncropped);
                assert!(preview.preview_conv.is_some());
                slot.set_uncropped(false);
                deliver(&picture, &mut converter, &mut preview, slot.wants_uncropped(), |_, offer| offer()).unwrap();
                assert!(preview.preview_conv.is_none());

                slot.set_uncropped(true);
                deliver(&picture, &mut converter, &mut preview, slot.wants_uncropped(), |_, offer| offer()).unwrap();
                assert!(preview.preview_conv.is_some());
                let uncropped = slot.wants_uncropped();
                slot.release();
                deliver(&picture, &mut converter, &mut preview, uncropped, |_, offer| offer()).unwrap();
                assert!(preview.preview_conv.is_none());
            } else {
                assert_eq!(size, Some((vw, vh)));
                assert_eq!(preview_bytes, received);
            }
        }
    }

    const MS: u64 = 1000;

    fn clock() -> impl Fn(u64) -> Instant {
        let t0 = Instant::now();
        move |ms| t0 + Duration::from_millis(ms)
    }

    #[test]
    fn vcam_gate_admits_every_watched_picture() {
        let at = clock();
        let mut gate = VcamGate::default();
        for ms in 0..30 {
            assert!(gate.admit(true, at(ms)));
        }
    }

    #[test]
    fn vcam_gate_limits_idle_delivery_to_every_500_ms() {
        let at = clock();
        let mut gate = VcamGate::default();
        assert!(gate.admit(false, at(0)));
        assert!(!gate.admit(false, at(499)));
        assert!(gate.admit(false, at(500)));

        let mut gate = VcamGate::default();
        let sent: Vec<_> = (0..=60)
            .map(|frame| at(frame * 1000 / 30))
            .filter(|&now| gate.admit(false, now))
            .collect();
        assert!((4..=5).contains(&sent.len()));
        assert_eq!(sent[0], at(0));
        assert!(sent.windows(2).all(|pair| pair[1] - pair[0] >= IDLE_VCAM_INTERVAL));
    }

    #[test]
    fn vcam_gate_resumes_immediately_when_watched() {
        let at = clock();
        let mut gate = VcamGate::default();
        assert!(gate.admit(false, at(0)));
        assert!(gate.admit(true, at(1)));
    }

    #[test]
    fn vcam_gate_measures_idle_time_from_the_last_watched_picture() {
        let at = clock();
        let mut gate = VcamGate::default();
        assert!(gate.admit(true, at(0)));
        assert!(gate.admit(true, at(40)));
        assert!(!gate.admit(false, at(539)));
        assert!(gate.admit(false, at(540)));
    }

    #[test]
    fn on_picture_keeps_bookkeeping_for_skipped_idle_pictures() {
        let at = clock();
        let mut gate = VcamGate::default();
        let mut progress = SessionProgress { serial: "test", delivered: false, vcam_gate: &mut gate };
        let mut period_frames = 0;
        let mut lag = LagMeter::default();
        let mut latency_samples = Vec::new();
        let mut sends = 0;

        for frame in 0..30 {
            let ms = frame * 1000 / 30;
            let started = at(ms);
            let now = at(ms + 2);
            progress.delivered = false;
            on_picture(
                &mut progress,
                &mut period_frames,
                false,
                now,
                (ms * MS, started),
                Some((&mut lag, |ms| latency_samples.push(ms))),
                || {
                    sends += 1;
                    Ok(at(ms + 5))
                },
            )
            .unwrap();
            assert!(progress.delivered);
        }

        assert_eq!(period_frames, 30);
        assert!((1..=2).contains(&sends), "{sends}");
        assert_eq!(latency_samples.len(), 30);
        assert!((latency_samples[0] - 5.0).abs() < 0.01);
        assert!((latency_samples[1] - 2.0).abs() < 0.01);
    }

    #[test]
    fn lag_is_how_much_later_than_the_fastest_frame() {
        let at = clock();
        let mut m = LagMeter::default();
        assert_eq!(m.lag(1_000 * MS, at(0)), Duration::ZERO);
        assert!((6..=7).contains(&m.lag(1_033 * MS, at(40)).as_millis()));
        // A frame that came through faster becomes the reference.
        assert_eq!(m.lag(1_066 * MS, at(60)), Duration::ZERO);
        // Frames stuck for a second.
        assert!(m.lag(1_100 * MS, at(1_100)).as_millis() >= 900);
    }

    #[test]
    fn slow_clock_drift_is_not_lag() {
        let at = clock();
        let mut m = LagMeter::default();
        // The phone's clock runs 100 ppm slow for an hour: 0.36 s apart by the end.
        let mut worst = Duration::ZERO;
        for s in 0..3600u64 {
            let pts = s * 1_000_000 - s * 100;
            worst = worst.max(m.lag(pts, at(s * 1000)));
        }
        assert!(worst < Duration::from_millis(5), "{worst:?}");
    }

    #[test]
    fn catch_up_peak_tracks_delays_and_resets_each_period() {
        let at = clock();
        let mut c = CatchUp::default();
        c.check(0, true, at(0));
        c.check(33 * MS, false, at(33));
        assert_eq!(c.take_peak(), Duration::ZERO);
        assert!(matches!(c.check(66 * MS, false, at(186)), Verdict::Show));
        let peak = c.take_peak();
        // A 120 ms delay loses a fraction of a millisecond to the baseline's drift correction.
        assert!((119..=120).contains(&peak.as_millis()), "{peak:?}");
        assert_eq!(round_lag_ms(peak), 120);
        c.check(198 * MS, false, at(198));
        c.check(231 * MS, false, at(231));
        assert_eq!(c.take_peak(), Duration::ZERO);
    }

    #[test]
    fn catch_up_session_reset_drops_old_peak_and_baseline() {
        let at = clock();
        let mut c = CatchUp::default();
        c.check(0, true, at(0));
        c.check(33 * MS, false, at(153));
        c.reset();
        c.check(0, true, at(200));
        assert_eq!(c.take_peak(), Duration::ZERO);
    }

    #[test]
    fn round_lag_ms_uses_nearest_ten_and_saturates() {
        for (input, expected) in [(0, 0), (4, 0), (5, 10), (14, 10), (15, 20), (124, 120), (126, 130)] {
            assert_eq!(round_lag_ms(Duration::from_millis(input)), expected);
        }
        assert_eq!(round_lag_ms(Duration::from_millis(u64::MAX)), u32::MAX);
    }

    #[test]
    fn catches_up_at_the_next_key_frame() {
        let at = clock();
        let mut c = CatchUp::default();
        assert!(matches!(c.check(0, true, at(0)), Verdict::Show));
        assert!(matches!(c.check(33 * MS, false, at(33)), Verdict::Show));
        // Two seconds of frames arrive at once after a hiccup.
        assert!(matches!(c.check(66 * MS, false, at(2_000)), Verdict::Skip));
        assert!(matches!(c.check(1_000 * MS, true, at(2_001)), Verdict::Skip)); // key frame, still late
        assert!(matches!(c.check(1_500 * MS, false, at(2_002)), Verdict::Skip));
        assert!(matches!(c.check(2_000 * MS, true, at(2_010)), Verdict::Show)); // caught up
        assert!(matches!(c.check(2_033 * MS, false, at(2_043)), Verdict::Show));
        assert!(c.take_peak() > MAX_LAG);
    }

    #[test]
    fn gives_up_skipping_when_the_pc_is_too_slow() {
        let at = clock();
        let mut c = CatchUp::default();
        c.check(0, true, at(0));
        assert!(matches!(c.check(33 * MS, false, at(1_000)), Verdict::Skip));
        assert!(matches!(c.check(1_000 * MS, true, at(3_000)), Verdict::Skip));
        assert!(matches!(c.check(2_000 * MS, true, at(4_100)), Verdict::Show)); // 3 s passed
        assert!(matches!(c.check(2_033 * MS, false, at(4_133)), Verdict::Show));
        assert_eq!(c.take_peak(), Duration::ZERO);
    }

    #[test]
    fn repeated_catch_ups_mean_congestion() {
        let at = clock();
        let mut c = CatchUp::default();
        let mut verdicts = Vec::new();
        let mut now = 0;
        for _ in 0..3 {
            c.check(now * MS, true, at(now));
            // One second stuck, then a key frame that is on time.
            verdicts.push(c.check((now + 33) * MS, false, at(now + 1_000)));
            now += 1_000;
            assert!(matches!(c.check(now * MS, true, at(now)), Verdict::Show));
            now += 5_000;
        }
        assert!(matches!(verdicts[0], Verdict::Skip));
        assert!(matches!(verdicts[1], Verdict::Skip));
        assert!(matches!(verdicts[2], Verdict::Congested));
    }

    #[test]
    fn wifi_bit_rate_starts_where_the_user_asked() {
        assert_eq!(WifiRate::new(Some(25_000_000)).current, 25_000_000);
        assert_eq!(WifiRate::new(Some(4_500_000)).current, 4_500_000);
        assert_eq!(WifiRate::new(Some(4_000_000)).current, 4_000_000);
        assert_eq!(WifiRate::new(Some(500_000)).current, 500_000);
        assert_eq!(WifiRate::new(None).current, WIFI_START_BITRATE);
    }

    #[test]
    fn wifi_bit_rate_steps_down_and_back_up() {
        let min = Duration::from_secs(60);
        let mut r = WifiRate::new(Some(12_000_000));
        assert_eq!(r.current, 12_000_000);
        r.session_ended(min, true);
        assert_eq!(r.current, 8_400_000);
        r.session_ended(min, true);
        r.session_ended(min, true);
        assert_eq!(r.current, 4_116_000);
        for _ in 0..4 {
            r.session_ended(min, true);
        }
        assert_eq!(r.current, WIFI_MIN_BITRATE);
        assert!(!r.can_slow_down());
        r.session_ended(min, true);
        assert_eq!(r.current, WIFI_MIN_BITRATE);
        // Clean streaming adds up across sessions (e.g. the phone left the network in between).
        r.session_ended(4 * min, false);
        assert_eq!(r.current, WIFI_MIN_BITRATE);
        r.session_ended(min, false);
        assert_eq!(r.current, 2_857_143);
        for _ in 0..6 {
            r.session_ended(5 * min, false);
        }
        assert_eq!(r.current, 12_000_000);
        r.session_ended(60 * min, false);
        assert_eq!(r.current, 12_000_000);
        // Trouble starts the clean time over.
        r.session_ended(4 * min, false);
        r.session_ended(Duration::ZERO, true);
        r.session_ended(4 * min, false);
        assert_eq!(r.current, 8_400_000);
    }

    #[test]
    fn wifi_bit_rate_never_above_the_users() {
        let mut r = WifiRate::new(Some(4_000_000));
        assert_eq!(r.current, 4_000_000);
        r.session_ended(Duration::ZERO, true);
        r.session_ended(Duration::from_secs(600), false);
        assert_eq!(r.current, 4_000_000);
    }

    #[test]
    fn only_the_preferred_phone_is_followed_to_a_new_serial() {
        let mut t = (Some("adb-1._adb-tls-connect._tcp".to_string()), ExpectedHw::Any);
        follow_serial(&mut t, "adb-1._adb-tls-connect._tcp", "10.0.0.2:4000", None);
        assert_eq!(t.0.as_deref(), Some("10.0.0.2:4000"));
        let mut t = (Some("usb1".to_string()), ExpectedHw::Any);
        follow_serial(&mut t, "10.0.0.2:4000", "10.0.0.2:4001", None);
        assert_eq!(t.0.as_deref(), Some("usb1"));
        let mut t = (None, ExpectedHw::Any);
        follow_serial(&mut t, "10.0.0.2:4000", "10.0.0.2:4001", None);
        assert_eq!(t.0, None);
        // Plain-TCP verified reconnect restores the IP even if the controller temporarily targeted USB.
        let mut t = (Some("834ee2d7".to_string()), ExpectedHw::Any);
        follow_serial(&mut t, "192.168.1.20:5555", "192.168.1.20:5555", Some("834ee2d7"));
        assert_eq!(t, (Some("192.168.1.20:5555".to_string()), ExpectedHw::Exact("834ee2d7".to_string())));
    }

    #[test]
    fn plain_tcp_guard_verifies_handset_identity_on_start_and_reconnect() {
        let dev = |serial: &str, tid: Option<&str>| Device {
            serial: serial.into(),
            state: "device".into(),
            model: None,
            transport_id: tid.map(str::to_string),
        };
        let ip = dev("192.168.1.20:5555", Some("7"));
        let ip_replaced = dev("192.168.1.20:5555", Some("8"));
        let ip_no_tid = dev("192.168.1.20:5555", None);
        // Exact guard accepts A and rejects B or failed probes.
        let guard = ExpectedHw::Exact("834ee2d7".into());
        assert_eq!(plain_start_allowed(&ip, &guard, || Some("834ee2d7".into())), (true, Some("834ee2d7".into())));
        assert_eq!(plain_start_allowed(&ip, &guard, || Some("PIXEL8".into())), (false, None));
        assert_eq!(plain_start_allowed(&ip, &guard, || None), (false, None));
        assert_eq!(plain_start_allowed(&ip, &ExpectedHw::Unverified, || Some("834ee2d7".into())), (false, None));
        // Transport guard accepts ONLY the exact live ADB transport_id and invalidates once ended.
        let t_guard = ExpectedHw::Transport("7".into());
        assert_eq!(plain_start_allowed(&ip, &t_guard, || panic!("should not probe")), (true, None));
        assert_eq!(plain_start_allowed(&ip_replaced, &t_guard, || panic!("should not probe")), (false, None));
        assert_eq!(plain_start_allowed(&ip_no_tid, &t_guard, || panic!("should not probe")), (false, None));
        let mut target = (Some("192.168.1.20:5555".into()), t_guard.clone());
        invalidate_transport_guard(&mut target, "192.168.1.20:5555", &t_guard);
        assert_eq!(target.1, ExpectedHw::Unverified);
        // Any (Automatic/CLI) captures the session hardware serial for subsequent reconnect checks.
        assert_eq!(plain_start_allowed(&ip, &ExpectedHw::Any, || Some("834ee2d7".into())), (true, Some("834ee2d7".into())));
        // Non-plain transports do not need a hardware-serial probe.
        assert_eq!(plain_start_allowed(&dev("834ee2d7", Some("1")), &ExpectedHw::Unverified, || panic!("should not probe USB")), (true, None));
        assert_eq!(
            plain_start_allowed(&dev("adb-834ee2d7-Xy._adb-tls-connect._tcp", Some("2")), &ExpectedHw::Unverified, || panic!("should not probe mDNS")),
            (true, None)
        );
        // Reconnect requires a matching session hardware serial on plain TCP.
        assert!(plain_reconnect_allowed("192.168.1.20:5555", Some("834ee2d7"), || Some("834ee2d7".into())));
        assert!(!plain_reconnect_allowed("192.168.1.20:5555", Some("834ee2d7"), || Some("PIXEL8".into())));
        assert!(!plain_reconnect_allowed("192.168.1.20:5555", Some("834ee2d7"), || None));
        assert!(!plain_reconnect_allowed("192.168.1.20:5555", None, || Some("834ee2d7".into())));
        assert!(plain_reconnect_allowed("adb-834ee2d7-Xy._adb-tls-connect._tcp", None, || panic!("should not probe mDNS")));
    }

    #[test]
    fn h265_fallback_handles_encoder_decoder_and_no_picture_without_breaking_guards() {
        let mut policy = CodecPolicy::new(true);
        assert_eq!(policy.for_phone("phone-a"), Codec::H265);

        // Phone-side encoder crash falls back for that phone only.
        let end = start_error_end(Codec::H265, ServerError::Exited(": MediaCodec failed".into()));
        assert!(matches!(end, StreamEnd::CodecFallback { pc: false, .. }));
        assert!(policy.take_fallback("phone-a", Codec::H265, &Err(end)).is_some());
        assert_eq!(policy.for_phone("phone-a"), Codec::H264);
        assert_eq!(policy.for_phone("phone-b"), Codec::H265);

        // Old-Android and ADB errors are never swallowed by H.265 fallback.
        let old = start_error_end(Codec::H265, ServerError::Exited(format!(": {}", server::OLD_ANDROID_ERROR)));
        assert!(matches!(old, StreamEnd::Broken(ref msg) if msg.contains(server::OLD_ANDROID_ERROR)));
        let disconnect = start_error_end(Codec::H265, ServerError::Adb(adb::AdbError::NotFound));
        assert!(matches!(disconnect, StreamEnd::Broken(_)));

        // NoPicture and EncoderFailed under H.265 retry on H.264 before hiding a lens or
        // reporting an encoder error; under H.264 both still propagate.
        assert!(policy.take_fallback("phone-b", Codec::H265, &Err(StreamEnd::NoPicture)).is_some());
        assert_eq!(policy.for_phone("phone-b"), Codec::H264);
        assert!(policy.take_fallback("phone-b", Codec::H264, &Err(StreamEnd::NoPicture)).is_none());

        assert!(policy.take_fallback("phone-e", Codec::H265, &Err(StreamEnd::EncoderFailed)).is_some());
        assert_eq!(policy.for_phone("phone-e"), Codec::H264);
        assert!(policy.take_fallback("phone-e", Codec::H264, &Err(StreamEnd::EncoderFailed)).is_none());

        // PC-side decoder failure (open, config, or frame) disables H.265 for all phones.
        let pc_fail = decode_stream_end(Codec::H265, "MFT rejected bitstream".into());
        assert!(matches!(pc_fail, StreamEnd::CodecFallback { pc: true, .. }));
        assert!(policy.take_fallback("phone-c", Codec::H265, &Err(pc_fail)).is_some());
        assert_eq!(policy.for_phone("phone-c"), Codec::H264);
        assert_eq!(policy.for_phone("phone-d"), Codec::H264);

        // H.264 decoder errors stay Broken.
        assert!(matches!(decode_stream_end(Codec::H264, "err".into()), StreamEnd::Broken(_)));
    }

    #[test]
    fn failed_sessions_back_off() {
        let delays: Vec<u64> = (0..9).map(|n| retry_delay(n).as_millis() as u64).collect();
        assert_eq!(delays, [500, 500, 2_000, 4_000, 8_000, 15_000, 15_000, 15_000, 15_000]);
        assert_eq!(retry_delay(u32::MAX), NO_PICTURE_RETRY_DELAY);
    }

    const COLORED: [u8; 2] = [60, 200];

    /// A saturated picture, so a leaked live or dimmed frame is never gray.
    fn show_colored_picture(converter: &mut FrameConverter, w: u32, h: u32) -> Vec<u8> {
        let y = vec![120u8; (w * h) as usize];
        let uv = COLORED.repeat((w * h / 4) as usize);
        let picture = Nv12Frame { width: w, height: h, y: &y, y_stride: w, uv: &uv, uv_stride: w, color: Default::default(), prescaled: false };
        let live = converter.convert(&picture).unwrap().to_vec();
        assert!(live.as_chunks::<3>().0.iter().any(|p| p[0] != p[1] || p[1] != p[2]), "the test picture must be colored");
        live
    }

    fn is_neutral(frame: &[u8]) -> bool {
        frame.as_chunks::<3>().0.iter().all(|p| p[0] == p[1] && p[1] == p[2])
    }

    #[test]
    fn pause_shows_slate_at_once_and_disconnect_keeps_it() {
        use std::cell::RefCell;

        let (w, h) = (64, 36);
        let mut converter = FrameConverter::new(w, h);
        let live = show_colored_picture(&mut converter, w, h);
        let flag = AtomicBool::new(false);
        let vcam = PauseVcam::new(RefCell::new(Vec::<Vec<u8>>::new()));
        let send = |frames: &RefCell<Vec<Vec<u8>>>, bgr: &[u8]| frames.borrow_mut().push(bgr.to_vec());

        sync_slate(&vcam, &flag, &mut converter, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
        assert!(vcam.lock().borrow().is_empty());

        flag.store(true, Ordering::SeqCst);
        sync_slate(&vcam, &flag, &mut converter, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
        assert_eq!(vcam.lock().borrow().len(), 1, "the slate goes out when pause starts");
        let shown = vcam.lock().borrow()[0].clone();
        assert!(is_neutral(&shown));
        assert_ne!(shown, live);
        sync_slate(&vcam, &flag, &mut converter, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
        assert_eq!(vcam.lock().borrow().len(), 1, "the slate is sent once, not on every tick");
        assert_eq!(disconnected_frame(&mut converter, true), shown);
        assert_eq!(disconnected_frame(&mut converter, true), shown, "dimming never darkens the slate");

        // Resume, then lose the phone: the last picture is dimmed as before.
        flag.store(false, Ordering::SeqCst);
        sync_slate(&vcam, &flag, &mut converter, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
        let live = show_colored_picture(&mut converter, w, h);
        let dimmed = disconnected_frame(&mut converter, false).to_vec();
        assert_eq!(dimmed, live.iter().map(|b| b / 3).collect::<Vec<_>>());
        flag.store(true, Ordering::SeqCst);
        sync_slate(&vcam, &flag, &mut converter, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
        assert_eq!(vcam.lock().borrow().len(), 2, "pausing again shows the slate again");
        assert_eq!(vcam.lock().borrow()[1], shown);
    }

    #[test]
    fn reconnect_while_paused_never_leaks_live_or_dim() {
        let (w, h) = (64, 36);
        let mut converter = FrameConverter::new(w, h);
        show_colored_picture(&mut converter, w, h);
        let expected = converter.show_slate().to_vec();
        for attempt in 0..5 {
            assert_eq!(disconnected_frame(&mut converter, true), expected, "disconnect {attempt}");
        }

        // Pause pressed right as the phone went away, before the slate was sent.
        let mut converter = FrameConverter::new(w, h);
        show_colored_picture(&mut converter, w, h);
        assert_eq!(disconnected_frame(&mut converter, true), expected);

        // A new output (rebuild with the camera kept) opens on the slate when paused, regardless
        // of the requested opening frame mode.
        for opening in [OpeningFrame::Black, OpeningFrame::KeepLast, OpeningFrame::Slate] {
            let mut converter = FrameConverter::new(w, h);
            let first = opening_frame(&mut converter, opening, true).expect("opens on the slate").to_vec();
            assert!(is_neutral(&first));
            assert_eq!(first, expected);
        }
        let mut converter = FrameConverter::new(w, h);
        assert_eq!(opening_frame(&mut converter, OpeningFrame::Black, false), Some(&vec![0u8; (w * h * 3) as usize][..]));
        assert_eq!(opening_frame(&mut converter, OpeningFrame::KeepLast, false), None);
        let mut converter = FrameConverter::new(w, h);
        assert_eq!(opening_frame(&mut converter, OpeningFrame::Slate, false), Some(&expected[..]));
    }

    #[test]
    fn resume_during_decode_then_pause_and_disconnect_never_leaks_live_pixels() {
        use std::cell::RefCell;

        let (w, h) = (64, 36);
        let expected_slate = FrameConverter::new(w, h).show_slate().to_vec();
        assert!(is_neutral(&expected_slate));

        for reject_in_flight in [false, true] {
            let mut converter = FrameConverter::new(w, h);
            let flag = AtomicBool::new(true);
            let vcam = PauseVcam::new(RefCell::new(Vec::<Vec<u8>>::new()));
            let send = |frames: &RefCell<Vec<Vec<u8>>>, bgr: &[u8]| frames.borrow_mut().push(bgr.to_vec());

            // Paused and synced: converter.out holds the neutral slate.
            sync_slate(&vcam, &flag, &mut converter, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
            assert!(converter.holds_slate());

            // User resumes while a packet is decoding, so the callback converts a live colored
            // frame into converter.out.
            vcam.set_paused(&flag, false, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
            let live = show_colored_picture(&mut converter, w, h);
            assert!(!converter.holds_slate());

            let pause_confirm_idx = if reject_in_flight {
                // User pauses again synchronously before send_if_live acquires the lock.
                vcam.set_paused(&flag, true, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
                let idx = vcam.lock().borrow().len() - 1;
                assert!(!vcam.send_if_live(&flag, &live, send, || panic!("rejected send must not offer preview")));
                idx
            } else {
                // Live frame publishes, then the phone stalls and the user pauses again without
                // another packet arriving.
                assert!(vcam.send_if_live(&flag, &live, send, || {}));
                vcam.set_paused(&flag, true, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
                vcam.lock().borrow().len() - 1
            };

            // Phone disconnects without another packet (no sync_slate in between).
            vcam.with_pause_state(&flag, |cam, paused| send(cam, disconnected_frame(&mut converter, paused)));
            // Follow-up idle resend and repeated disconnects also stay on the exact neutral slate.
            vcam.with_pause_state(&flag, |cam, still_paused| {
                if still_paused {
                    send(cam, converter.show_slate());
                }
            });
            vcam.with_pause_state(&flag, |cam, paused| send(cam, disconnected_frame(&mut converter, paused)));

            let guard = vcam.lock();
            let frames = guard.borrow();
            assert!(frames.len() >= pause_confirm_idx + 4);
            for (offset, frame) in frames[pause_confirm_idx..].iter().enumerate() {
                assert_eq!(frame, &expected_slate, "reject_in_flight={reject_in_flight}, frame +{offset}");
            }
        }
    }

    #[test]
    fn paused_pictures_resend_at_idle_rate_and_resume_at_once() {
        let at = clock();
        let mut gate = VcamGate::default();
        let mut progress = SessionProgress { serial: "test", delivered: false, vcam_gate: &mut gate };
        let mut period_frames = 0;
        let mut sent_at = Vec::new();

        // Paused at 30 fps for a second and a half: nothing is watched, so the gate lets the
        // slate through every 500 ms only.
        for frame in 0..45u64 {
            let ms = frame * 1000 / 30;
            on_picture(&mut progress, &mut period_frames, false, at(ms), (ms * MS, at(ms)), None::<(&mut LagMeter, fn(f32))>, || {
                sent_at.push(ms);
                Ok(at(ms))
            })
            .unwrap();
        }
        assert_eq!(period_frames, 45, "paused pictures still count as decoded");
        assert_eq!(sent_at, [0, 500, 1000]);

        // Resume: the very next picture is watched, so it is delivered without waiting.
        sent_at.clear();
        on_picture(&mut progress, &mut period_frames, true, at(1501), (1501 * MS, at(1501)), None::<(&mut LagMeter, fn(f32))>, || {
            sent_at.push(1501);
            Ok(at(1501))
        })
        .unwrap();
        assert_eq!(sent_at, [1501]);
    }

    #[test]
    fn prescale_skipped_while_paused_and_restored_on_resume() {
        let mut converter = FrameConverter::new(1280, 720);
        converter.set_crop(Crop::percent(25.0, 25.0, 0.0, 0.0));
        let expected = converter.prescale(1920, 1080).expect("cropped 1080p uses GPU prescale");

        assert_eq!(
            prescale_for_frame(true, false, Some((1920, 1080)), |_, _| panic!("must not compute prescale while paused")),
            None
        );
        assert_eq!(
            prescale_for_frame(false, true, Some((1920, 1080)), |_, _| panic!("must not compute prescale when uncropped")),
            None
        );
        assert_eq!(prescale_for_frame(false, false, None, |w, h| converter.prescale(w, h)), None);
        assert_eq!(
            prescale_for_frame(false, false, Some((1920, 1080)), |w, h| converter.prescale(w, h)),
            Some(expected)
        );
    }

    #[test]
    fn pause_publishes_slate_immediately_and_blocks_in_flight_live_frame() {
        use std::cell::RefCell;

        let (w, h) = (64, 36);
        let mut converter = FrameConverter::new(w, h);
        let live = show_colored_picture(&mut converter, w, h);
        let expected_slate = converter.show_slate().to_vec();
        let flag = AtomicBool::new(false);
        let vcam = PauseVcam::new(RefCell::new(Vec::<Vec<u8>>::new()));
        let send = |frames: &RefCell<Vec<Vec<u8>>>, bgr: &[u8]| frames.borrow_mut().push(bgr.to_vec());

        // Live frame goes through and offers preview.
        let mut preview_offers = 0;
        assert!(vcam.send_if_live(&flag, &live, send, || preview_offers += 1));
        assert_eq!(preview_offers, 1);
        assert_eq!(vcam.lock().borrow().last().unwrap(), &live);

        // Pausing publishes the neutral slate synchronously without waiting for a pipeline tick.
        vcam.set_paused(&flag, true, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
        assert_eq!(vcam.lock().borrow().len(), 2);
        assert!(is_neutral(vcam.lock().borrow().last().unwrap()));
        assert_eq!(vcam.lock().borrow().last().unwrap(), &expected_slate);

        // A live frame that was already in flight before pause is rejected and never overwrites
        // the slate or offers a stale preview.
        assert!(!vcam.send_if_live(&flag, &live, send, || preview_offers += 1));
        assert_eq!(preview_offers, 1);
        assert_eq!(vcam.lock().borrow().len(), 2);
        assert_eq!(vcam.lock().borrow().last().unwrap(), &expected_slate);

        // Resuming allows the next fresh frame through again.
        vcam.set_paused(&flag, false, |_| FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }, send);
        assert!(vcam.send_if_live(&flag, &live, send, || preview_offers += 1));
        assert_eq!(preview_offers, 2);
        assert_eq!(vcam.lock().borrow().last().unwrap(), &live);
    }

    #[test]
    fn nv12_camera_gets_nv12_slate_black_opening_dimmed_reconnect_and_a_jpeg_preview() {
        use crate::frame::{black_frame, slate};
        use crate::preview::PreviewEncoder;
        use std::cell::RefCell;

        let (w, h) = (64, 36);
        let shape = FrameShape { width: w, height: h, format: PixelFormat::Nv12 };
        let mut converter = FrameConverter::with_format(w, h, PixelFormat::Nv12);
        let expected_slate = slate(shape);
        let flag = AtomicBool::new(false);
        let vcam = PauseVcam::new(RefCell::new(Vec::<Vec<u8>>::new()));
        let send = |frames: &RefCell<Vec<Vec<u8>>>, frame: &[u8]| frames.borrow_mut().push(frame.to_vec());
        let last = || vcam.lock().borrow().last().unwrap().clone();
        let jpeg_of = |bgr: &[u8]| PreviewEncoder::new(960).encode(bgr, w, h).unwrap();
        let is_jpeg = |jpeg: &[u8]| jpeg.starts_with(&[0xFF, 0xD8]) && jpeg.ends_with(&[0xFF, 0xD9]);

        // A new output opens black, or on the slate when paused or waking from standby.
        assert_eq!(opening_frame(&mut converter, OpeningFrame::Black, false), Some(&black_frame(shape)[..]));
        assert_eq!(opening_frame(&mut converter, OpeningFrame::Black, true), Some(&expected_slate[..]));
        assert_eq!(opening_frame(&mut converter, OpeningFrame::Slate, false), Some(&expected_slate[..]));
        converter.set_output(shape);

        // A live picture reaches the camera as NV12 and the preview as a small BGR picture.
        let y = vec![120u8; (w * h) as usize];
        let uv = COLORED.repeat((w * h / 4) as usize);
        let picture = Nv12Frame { width: w, height: h, y: &y, y_stride: w, uv: &uv, uv_stride: w, color: Default::default(), prescaled: false };
        let slot = PreviewSlot::default();
        slot.set_enabled(true);
        let mut delivery = PreviewDelivery { slot: Some(&slot), preview_conv: None, error_logged: false };
        deliver(&picture, &mut converter, &mut delivery, false, |frame, offer| {
            assert!(vcam.send_if_live(&flag, frame, send, offer));
        })
        .unwrap();
        let live = last();
        assert_eq!(live.len(), shape.format.frame_len(w, h));
        let mut preview = Vec::new();
        assert_eq!(slot.take(&mut preview, || {}).map(|(pw, ph, _)| (pw, ph)), Some((w, h)));
        assert_eq!(preview.len(), (w * h * 3) as usize);
        assert!(!is_neutral(&preview), "the preview shows the colored picture");
        assert!(is_jpeg(&jpeg_of(&preview)));

        // Pausing publishes the NV12 slate at once, and a live frame already in flight is dropped.
        vcam.set_paused(&flag, true, |_| shape, send);
        assert_eq!(last(), expected_slate);
        assert!(!vcam.send_if_live(&flag, &live, send, || panic!("rejected send must not offer preview")));
        assert_eq!(last(), expected_slate);
        assert_eq!(disconnected_frame(&mut converter, true), expected_slate, "reconnecting while paused stays on the slate");
        converter.render_preview(w, h).unwrap();
        assert!(is_neutral(converter.preview_output()));
        assert!(is_jpeg(&jpeg_of(converter.preview_output())));

        // Resumed, a lost phone dims the last picture toward NV12 black.
        vcam.set_paused(&flag, false, |_| shape, send);
        deliver(&picture, &mut converter, &mut delivery, false, |frame, offer| {
            assert!(vcam.send_if_live(&flag, frame, send, offer));
        })
        .unwrap();
        let dimmed = disconnected_frame(&mut converter, false).to_vec();
        assert_ne!(dimmed, expected_slate);
        let y_len = (w * h) as usize;
        assert_eq!(dimmed[0], 16 + (live[0] - 16) / 3);
        assert!(dimmed[..y_len].iter().all(|&v| v < live[0]));
        converter.render_preview(w, h).unwrap();
        assert!(is_jpeg(&jpeg_of(converter.preview_output())));
    }

    #[test]
    fn nv12_shape_sync_repaints_pause_slate_after_consumer_resize() {
        use crate::frame::{NV12_GLYPH_Y, NV12_SLATE_Y};
        use std::cell::RefCell;

        struct ShapeCamera {
            shape: RefCell<FrameShape>,
            frames: RefCell<Vec<Vec<u8>>>,
        }
        let camera = ShapeCamera {
            shape: RefCell::new(FrameShape { width: 1280, height: 720, format: PixelFormat::Nv12 }),
            frames: RefCell::new(Vec::new()),
        };
        let vcam = PauseVcam::new(camera);
        let flag = AtomicBool::new(true);
        let mut converter = FrameConverter::with_format(1280, 720, PixelFormat::Nv12);
        let send = |cam: &ShapeCamera, frame: &[u8]| cam.frames.borrow_mut().push(frame.to_vec());
        let shape = |cam: &ShapeCamera| *cam.shape.borrow();

        sync_vcam_shape(&vcam, &mut converter, shape);
        sync_slate(&vcam, &flag, &mut converter, shape, send);
        assert_eq!(converter.output().len(), 1280 * 720 * 3 / 2);

        *vcam.lock().shape.borrow_mut() = FrameShape { width: 720, height: 1280, format: PixelFormat::Nv12 };
        sync_vcam_shape(&vcam, &mut converter, shape);
        sync_slate(&vcam, &flag, &mut converter, shape, send);
        let frame = vcam.lock().frames.borrow().last().unwrap().clone();
        assert_eq!(frame.len(), 720 * 1280 * 3 / 2);
        let y_len = 720 * 1280;
        assert!(frame[..y_len].contains(&NV12_SLATE_Y));
        assert!(frame[..y_len].contains(&NV12_GLYPH_Y));
        assert!(frame[y_len..].iter().all(|&uv| uv == 128));
    }

    #[test]
    fn preview_follows_portrait_shape_across_reconnect() {
        let landscape = FrameShape { width: 1920, height: 1080, format: PixelFormat::Nv12 };
        let portrait = FrameShape { width: 720, height: 1280, format: PixelFormat::Nv12 };
        let y = vec![120u8; 64 * 36];
        let uv = COLORED.repeat(64 * 36 / 4);
        let picture = Nv12Frame {
            width: 64,
            height: 36,
            y: &y,
            y_stride: 64,
            uv: &uv,
            uv_stride: 64,
            color: Default::default(),
            prescaled: false,
        };

        let after_reconnect = [false, true].map(|uncropped| {
            let vcam = PauseVcam::new(landscape);
            let mut converter = FrameConverter::with_format(landscape.width, landscape.height, landscape.format);
            converter.set_crop(Crop::percent(20.0, 20.0, 0.0, 0.0));

            let slot = PreviewSlot::default();
            slot.set_enabled(true);
            slot.set_uncropped(uncropped);
            let new_session = || PreviewDelivery { slot: Some(&slot), preview_conv: None, error_logged: false };
            let mut bytes = Vec::new();
            let mut render = |converter: &mut FrameConverter, preview: &mut PreviewDelivery<'_>| {
                slot.clear();
                deliver(&picture, converter, preview, slot.wants_uncropped(), |_, offer| offer()).unwrap();
                let (w, h, _) = slot.take(&mut bytes, || {}).unwrap();
                assert_eq!(bytes.len(), PixelFormat::Bgr24.frame_len(w, h));
                if uncropped {
                    assert_eq!(
                        preview.preview_conv.as_ref().unwrap().shape(),
                        FrameShape { width: w, height: h, format: PixelFormat::Bgr24 }
                    );
                }
                (w, h)
            };

            let mut first_session = new_session();
            assert_eq!(render(&mut converter, &mut first_session), (960, 540));
            *vcam.lock() = portrait;
            sync_vcam_shape(&vcam, &mut converter, |cam| *cam);
            assert_eq!(render(&mut converter, &mut first_session), (540, 960));

            let mut next_session = new_session();
            sync_vcam_shape(&vcam, &mut converter, |cam| *cam);
            render(&mut converter, &mut next_session)
        });
        assert_eq!(after_reconnect, [(540, 960); 2], "cropped and uncropped previews after reconnect");
    }
}
