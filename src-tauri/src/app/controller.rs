//! App state behind the window and the tray: settings, phones, the running pipeline.
//!
//! Locking rule: never stop a pipeline while holding `state`. The pipeline thread reports
//! through a channel that the status thread applies, so it never waits on `state` itself.
//! Starting and stopping go through `lifecycle` (taken before `state`), so two of them never
//! overlap: otherwise a second start could try to create the camera while the first pipeline
//! still owns it.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::adb::{self, Adb, Device, DeviceEvent, MdnsKind, MdnsService};
use crate::audio::{AudioBus, MeterSlot};
use crate::pipeline::{AudioStatus, ExpectedHw, OpeningFrame, Pipeline, PipelineConfig, PipelineMic, Status};
use crate::platform::{Os, UsbPhoneBrand};
use crate::preview::PreviewSlot;
use crate::scrcpy::cameras::{self, CameraInfo, CaptureMode, FpsOption};
use crate::scrcpy::protocol::{Codec, ControlMessage};
use crate::scrcpy::{server, zoom};
use crate::settings::{OUTPUT_ASPECTS, OutputAspect, Settings, TIERS, WifiPhone, follow_crop};
use crate::portable::SwitchOutcome;
use crate::vcam::{self, CameraMode, VirtualCamera};
use crate::vmic::{self, Backend, CableKind, InstallOutcome, MicDevice, VirtualMic, VmicError};
use crate::wifi::{self, QrPairing};
use super::i18n;
use crate::{platform, portable, resources};

const DEVICE_POLL: Duration = Duration::from_millis(1500);
/// Consumer poll cadence while on-demand streaming is active.
const ON_DEMAND_POLL: Duration = Duration::from_millis(100);
/// Minimum spacing between two counted consumer reads (tolerates timer jitter while filtering
/// back-to-back spurious wakeups from unrelated notifications).
const ON_DEMAND_READ_GAP: Duration = Duration::from_millis(80);
/// Consecutive connected reads required before waking the phone stream (~200 ms at 100 ms poll),
/// filtering brief camera-enumeration probes from browsers, Teams, and Discord.
const ON_DEMAND_CONNECT_READS: u8 = 2;
/// Grace delay after the last consumer disconnects or the preview window closes before stopping
/// the phone stream.
const ON_DEMAND_STOP_DELAY: Duration = Duration::from_secs(1);
/// After this long without zoom messages, the zoom the phone reported is trusted over the
/// steps counted here (a message sent before the camera was ready is dropped by the server).
const ZOOM_RESYNC: Duration = Duration::from_secs(1);
/// How long the QR code waits for the phone to scan it.
const QR_WAIT: Duration = Duration::from_secs(180);
/// After pairing, how long to wait for the phone to show up for connecting.
const PAIRED_CONNECT_WAIT: Duration = Duration::from_secs(15);
/// `adb pair` per address tried; the key exchange can take a few seconds on a slow network.
const PAIR_TIMEOUT: Duration = Duration::from_secs(10);
/// Our QR codes announce themselves as `plugcam-…` while pairing; phones as `adb-…`.
const QR_NAME_PREFIX: &str = "plugcam-";
const ADB_MISSING: &str = "adb.exe not found";

/// Keep the prefix that the window matches when adb is missing.
fn adb_missing_message(os: Os, bundled_dir: Option<&Path>) -> String {
    match os {
        Os::Windows => match bundled_dir {
            Some(dir) => format!("{ADB_MISSING} in {}", dir.display()),
            None => ADB_MISSING.into(),
        },
        Os::Linux => "adb not found (install adb on Debian/Ubuntu or android-tools on Fedora/Arch)".into(),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MicInstall {
    #[default]
    Idle,
    Installing,
    RebootRequired,
    Failed { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MicView {
    pub supported: bool,
    pub status: AudioStatus,
    pub device: Option<MicDevice>,
    pub devices: Vec<MicDevice>,
    pub backend: Option<Backend>,
    pub install: MicInstall,
}

/// Why the Windows 11 camera cannot be switched on from this copy of Plugcam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Win11CameraBlocked {
    /// The portable ZIP: the Frame Server cannot load a DLL from wherever the folder is.
    Portable,
    /// Installed outside `Program Files`, where `LOCAL SERVICE` cannot read the DLL.
    UserInstall,
}

/// What went wrong with the Windows 11 camera, until the next attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Win11CameraError {
    /// Windows refused the camera (the camera privacy setting is off).
    PrivacyDenied,
    ActivationFailed { detail: String },
    SwitchFailed { detail: String },
}

/// The Windows 11 camera toggle. Absent (`None` in the snapshot) on Windows 10 and Linux.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Win11CameraState {
    /// The machine-wide camera mode is Media Foundation.
    pub on: bool,
    /// The administrator prompt or the registration is in progress.
    pub switching: bool,
    pub blocked: Option<Win11CameraBlocked>,
    pub error: Option<Win11CameraError>,
}

/// What decides whether and how the Windows 11 camera is offered.
struct Win11Env {
    is_win11: bool,
    portable: bool,
    machine_wide_dll: bool,
    media_foundation_mode: bool,
}

impl Win11Env {
    fn probe() -> Self {
        Self {
            is_win11: vcam::is_win11(),
            portable: portable::is_portable(),
            machine_wide_dll: vcam::mf_dll_machine_wide(),
            media_foundation_mode: vcam::mode() == CameraMode::MediaFoundation,
        }
    }

    fn state(&self) -> Option<Win11CameraState> {
        let blocked = if self.portable {
            Some(Win11CameraBlocked::Portable)
        } else if !self.machine_wide_dll {
            Some(Win11CameraBlocked::UserInstall)
        } else {
            None
        };
        self.is_win11.then_some(Win11CameraState {
            on: self.media_foundation_mode,
            switching: false,
            blocked,
            error: None,
        })
    }
}

/// The one place every Windows 11 camera creation (startup, retry, switch, rebuild) turns its
/// failure into what the window shows.
fn win11_error(error: &vcam::VcamError) -> Win11CameraError {
    classify_win11_error(error, camera_privacy_denied)
}

/// "Access denied" is `PrivacyDenied` only when Windows' camera privacy setting says `Deny`;
/// any other refusal is a failed activation with its detail.
fn classify_win11_error(error: &vcam::VcamError, privacy_denied: impl FnOnce() -> bool) -> Win11CameraError {
    if error.is_access_denied() && privacy_denied() {
        Win11CameraError::PrivacyDenied
    } else {
        Win11CameraError::ActivationFailed { detail: error.to_string() }
    }
}

#[cfg(windows)]
fn camera_privacy_denied() -> bool {
    crate::vcam_mf::camera_privacy_denied()
}

#[cfg(not(windows))]
fn camera_privacy_denied() -> bool {
    false
}

/// What the window needs to draw itself. Sent whole on every change (it is small).
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub settings: Settings,
    pub camera_on: bool,
    /// On-demand mode is holding the virtual camera parked while no app or preview window uses it.
    pub standby: bool,
    /// This platform can detect camera consumers, so Settings offers on-demand streaming.
    pub on_demand_supported: bool,
    /// The camera stays on but apps see a neutral slate; the microphone is untouched. Only
    /// while `camera_on`, and not saved.
    pub video_paused: bool,
    /// Monotonic preview slot generation; bumps on every preview clear/release so the window can
    /// drop pre-pause JPEGs delayed across Tauri's async raw channel.
    pub preview_generation: u64,
    pub mic_on: bool,
    pub mic: MicView,
    pub status: Option<Status>,
    pub device: Option<DeviceView>,
    /// Usable lenses of the active phone (broken ones left out).
    pub cameras: Vec<CameraView>,
    /// Ids of the active phone's lenses hidden after they gave no picture.
    pub hidden_cameras: Vec<String>,
    /// The lens that is (or would be) used, if the phone's list is known.
    pub selected_camera: Option<String>,
    pub output_aspect: OutputAspect,
    pub tiers: Vec<TierOption>,
    pub aspects: Vec<AspectOption>,
    /// The phone captures fewer lines than the chosen tier.
    pub upscaled: bool,
    /// Frame rates offered at the chosen resolution.
    pub fps_options: Vec<FpsOption>,
    /// What the phone is asked for with the current settings, once its lens list is known.
    pub capture: Option<CaptureMode>,
    /// At the chosen resolution, 60 fps on this lens comes only from a high-speed session,
    /// behind a setting.
    pub high_speed_offered: bool,
    /// This PC can decode H.265, so the settings show the codec picker.
    pub hevc: bool,
    pub torch: bool,
    pub fps: f32,
    /// Bit rate the phone streams at, in bits per second; 0 when not streaming.
    pub bitrate: u32,
    /// Wi-Fi frame lag in milliseconds, or `None` over USB and when unavailable.
    pub lag_ms: Option<u32>,
    /// Every phone adb lists, to pick one from.
    pub devices: Vec<DeviceView>,
    /// Ready USB devices waiting for the user's pick in automatic mode (two or more on the cable).
    pub usb_choices: Vec<DeviceView>,
    /// Phones remembered for Wi-Fi and whether each is connected now.
    pub wifi_phones: Vec<WifiPhoneView>,
    /// Whether `settings.phone` refers to a Wi-Fi phone (`false` when automatic or USB).
    pub picked_wifi: bool,
    /// Camera zoom as the phone last reported it.
    pub zoom: f32,
    /// Zoom range of the running lens, when known.
    pub zoom_range: Option<(f32, f32)>,
    /// A transport setup problem that prevents phone capture.
    pub problem: Option<String>,
    /// One-off information, e.g. a lens that was hidden.
    pub notice: Option<Notice>,
    /// The OS the app runs on; the window words some texts by it.
    pub os: platform::Os,
    /// The maker of a phone plugged in over USB that adb does not list as usable yet. Looked up
    /// only while the window is open and no phone works, so the tray stays idle.
    pub usb_vendor: Option<UsbPhoneBrand>,
    /// Running from a portable folder rather than installed.
    pub portable: bool,
    /// The virtual camera still has to be registered on Windows or created on Linux.
    pub camera_missing: bool,
    /// The Windows 11 camera setting; `None` where it does not exist (Windows 10, Linux).
    pub win11_camera: Option<Win11CameraState>,
    pub mica: bool,
    /// The UI language in use: the setting, else the one matching Windows.
    pub language: String,
    /// What "same as Windows" means on this PC.
    pub system_language: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceView {
    pub serial: String,
    /// adb model, e.g. `PHK110`; also the key for broken lenses.
    pub model: String,
    /// Human name, e.g. `OnePlus PHK110`, once known.
    pub name: Option<String>,
    pub wifi: bool,
    /// `device`, `unauthorized`, `offline`…
    pub state: String,
    /// The phone's Android version when it is too old for camera capture (before 12).
    pub old_android: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WifiPhoneView {
    pub id: String,
    pub name: Option<String>,
    /// The serial it is connected under, when it is connected.
    pub serial: Option<String>,
    /// Switched over from the cable (`adb tcpip`): not encrypted, gone after the phone restarts.
    pub plain: bool,
    /// Whether `settings.phone` resolves to this remembered Wi-Fi phone.
    pub picked: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CameraView {
    pub id: String,
    pub facing: String,
    pub megapixels: f32,
    pub zoom_min: Option<f32>,
    pub zoom_max: Option<f32>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TierOption {
    pub tier: u32,
    pub size: (u32, u32),
    pub available: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AspectOption {
    pub aspect: OutputAspect,
    pub size: (u32, u32),
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Notice {
    LensHidden { id: String },
    /// The phone's hardware video encoder rejected the capture mode; the lens itself works.
    EncoderFailed,
    /// The camera could not be turned on; pressing the button again may work.
    StartFailed { message: String },
    SizeChanged { width: u32, height: u32 },
}

/// What a pipeline reports, tagged with its generation.
enum Event {
    Audio(AudioStatus),
    Status(Status),
    Zoom(f32),
    /// A Wi-Fi phone came back under another serial.
    Serial { old: String, new: String },
}

/// Per-phone facts fetched once per connection.
#[derive(Debug, Clone)]
struct PhoneInfo {
    name: Option<String>,
    /// e.g. `15`.
    android: Option<String>,
    /// API level, e.g. `35`.
    sdk: Option<u32>,
    cameras: Vec<CameraInfo>,
}

impl PhoneInfo {
    fn too_old(&self) -> bool {
        self.sdk.is_some_and(|sdk| sdk < server::MIN_SDK)
    }
}

/// Confirmed identity of a currently connected plain-TCP (`ip:5555`) transport.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PlainIdentity {
    /// Verified `getprop ro.serialno` read from the live connection (tagged with its ADB
    /// `transport_id` when known, so a replacement connection at the same IP invalidates it).
    Hardware { hw: String, transport_id: Option<String> },
    /// Explicitly picked/connected in this session when `ro.serialno` was unavailable, bound to
    /// the live ADB `transport_id`. Evicted as soon as that transport ends or is replaced.
    SessionOnly(String),
    /// Probed while connected, but `ro.serialno` could not be read; retried after
    /// `PLAIN_PROBE_RETRY` or as soon as that transport disconnects or is replaced.
    Unknown { transport_id: Option<String>, probed_at: Instant },
}

impl PlainIdentity {
    /// Single constructor for plain-TCP live identity: prefers confirmed hardware serial, then
    /// live ADB `transport_id` (session-only), else `Unknown`.
    fn from_parts(hw: Option<String>, transport_id: Option<String>) -> Self {
        match (hw, transport_id) {
            (Some(hw), transport_id) => Self::Hardware { hw, transport_id },
            (None, Some(tid)) => Self::SessionOnly(tid),
            (None, None) => Self::Unknown { transport_id: None, probed_at: Instant::now() },
        }
    }

    fn hw(&self) -> Option<&str> {
        match self {
            Self::Hardware { hw, .. } => Some(hw),
            _ => None,
        }
    }

    /// Whether this cached identity still belongs to live ready device `d`.
    fn matches_live(&self, d: &Device) -> bool {
        match self {
            Self::SessionOnly(tid) => d.transport_id.as_deref() == Some(tid.as_str()),
            Self::Hardware { transport_id: Some(tid), .. } | Self::Unknown { transport_id: Some(tid), .. } => {
                d.transport_id.as_deref() == Some(tid.as_str())
            }
            Self::Hardware { transport_id: None, .. } | Self::Unknown { transport_id: None, .. } => true,
        }
    }
}

/// Details for remembering and activating a newly connected Wi-Fi phone.
#[derive(Debug, Default)]
struct WifiConnectInfo {
    name: Option<String>,
    usb_serial: Option<String>,
    transport_id: Option<String>,
    from_cable: bool,
}

/// Plain-TCP identity context passed into phone-matching helpers.
struct PlainGuard<'a> {
    hw: &'a HashMap<String, PlainIdentity>,
    grace: &'a HashMap<String, Instant>,
    phone_hw: Option<&'a str>,
}

struct State {
    settings: Settings,
    camera_on: bool,
    /// On-demand standby: `camera_on` is armed, the virtual camera is parked, and no phone stream
    /// is running until an app or the preview window opens it. Never true while `mic_on` or off.
    standby: bool,
    /// Session-only; cleared whenever the camera goes off or enters standby.
    video_paused: bool,
    mic_on: bool,
    vmic: Option<VirtualMic>,
    mic_devices: Vec<MicDevice>,
    mic_status: AudioStatus,
    mic_install: MicInstall,
    last_vmic_error: Option<String>,
    pipeline: Option<Pipeline>,
    /// Bumped on every pipeline start; statuses from older pipelines are ignored.
    generation: u64,
    running_camera: Option<String>,
    status: Option<Status>,
    /// The last phone serial the current session streamed (or tried to stream), kept across
    /// `WaitingForDevice` so forgetting that phone still stops capture.
    last_stream_serial: Option<String>,
    /// Verified hardware serial (`ro.serialno`) of `last_stream_serial` when it was a plain-TCP
    /// (`ip:5555`) phone, so forgetting an offline plain-TCP phone stops capture only if it
    /// was that handset rather than another phone at a reused IP.
    last_stream_hw: Option<String>,
    devices: Vec<Device>,
    phones: HashMap<String, PhoneInfo>,
    fetching: Vec<String>,
    torch: bool,
    fps: f32,
    bitrate: u32,
    lag_ms: Option<u32>,
    /// Live hardware-serial identity for each currently connected plain-TCP (`ip:5555`) device.
    /// Evicted as soon as the device leaves ready `devices`, so another handset reusing the IP
    /// after a drop, reconnect, or restart is never trusted.
    plain_hw: HashMap<String, PlainIdentity>,
    /// Plain-TCP serials currently being probed for `ro.serialno`.
    probing_plain: Vec<String>,
    /// Short grace window after an explicit "From cable to Wi-Fi" switch so a stale USB-only poll
    /// does not bounce back to USB before the new `ip:5555` serial appears in `adb devices`.
    plain_switch_grace: HashMap<String, Instant>,
    /// Remembered Wi-Fi phone ids of connected `ip:port` serials (mDNS serials carry theirs).
    wifi_ids: HashMap<String, String>,
    next_auto_connect: Option<Instant>,
    auto_connect_failures: u32,
    auto_connecting: bool,
    /// Reported by the phone; also passed to the next pipeline so a restart keeps it.
    zoom: f32,
    /// The step counted after the last zoom messages, and when they were sent.
    zoom_sent: Option<(i32, Instant)>,
    zoom_range: Option<(f32, f32)>,
    problem: Option<String>,
    camera_missing: bool,
    /// The Windows 11 camera toggle; `None` where it does not exist.
    win11: Option<Win11CameraState>,
    /// The persistent (Media Foundation) camera while no pipeline has it: it stays registered
    /// with Windows for the app's lifetime and shows black until the next camera-on.
    parked_vcam: Option<VirtualCamera>,
    /// The running pipeline was given a virtual camera, so stopping it must hand one back.
    pipeline_camera: bool,
    usb_vendor: Option<UsbPhoneBrand>,
    notice: Option<Notice>,
    last_sent: Option<Snapshot>,
}

struct DeviceWatch {
    events: Sender<DeviceEvent>,
    _tracker: adb::DeviceTracker,
}

/// Whether the first-run setup guide is on screen. Only then does the app look at the USB bus, so
/// the main and settings screens, a minimized window and the tray never pay for it.
#[derive(Default)]
struct WizardGate(AtomicBool);

impl WizardGate {
    /// Returns whether the guide just opened, so a look can start right away.
    fn set(&self, open: bool) -> bool {
        let was_open = self.0.swap(open, Ordering::AcqRel);
        open && !was_open
    }

    fn is_open(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    fn scan_wanted(&self, window_active: bool) -> bool {
        window_active && self.is_open()
    }
}

#[derive(Default)]
struct DemandWake {
    stop: bool,
    seq: u64,
}

#[derive(Default)]
struct DemandSignal {
    state: Mutex<DemandWake>,
    changed: Condvar,
}

impl DemandSignal {
    fn notify(&self) {
        let mut s = self.state.lock().unwrap();
        s.seq = s.seq.wrapping_add(1);
        self.changed.notify_one();
    }

    fn stop(&self) {
        let mut s = self.state.lock().unwrap();
        s.stop = true;
        s.seq = s.seq.wrapping_add(1);
        self.changed.notify_one();
    }
}

pub struct Controller {
    app: AppHandle,
    lifecycle: Mutex<()>,
    state: Mutex<State>,
    pub preview: Arc<PreviewSlot>,
    pub meter: Arc<MeterSlot>,
    audio_bus: Arc<AudioBus>,
    adb: Option<Adb>,
    server_file: Result<PathBuf, String>,
    settings_path: PathBuf,
    status_tx: Sender<(u64, Event)>,
    device_watch: Mutex<Option<DeviceWatch>>,
    /// Without adb there is no device watch; this wakes the USB look-up thread instead.
    usb_kick: Mutex<Option<Sender<DeviceEvent>>>,
    demand_signal: DemandSignal,
    demand_thread: Mutex<Option<JoinHandle<()>>>,
    wizard: WizardGate,
    /// The QR code on screen, tagged so a wait for an older one gives up.
    qr: Mutex<Option<(u64, QrPairing)>>,
    qr_counter: AtomicU64,
    /// Wi-Fi phones the user forgot: neither shown as the active phone nor picked or reconnected
    /// by pipelines. Not in `state`, since pipelines read it (see the locking rule); taken after
    /// `state` when both are needed.
    forgotten: Arc<Mutex<Forgotten>>,
    /// The last phone paired in this session: its mDNS name (when adb gave it) and the Wi-Fi IP
    /// it was paired at. Used when the address the phone shows does not work (a VPN on it).
    paired: Mutex<Option<(Option<String>, String)>>,
    mica: bool,
    /// Probed once when the window first asks for state (`window_snapshot`), so tray-idle
    /// startup and polling never load Media Foundation; `decode::VideoDecoder::supports` also
    /// caches the result for pipeline startup.
    hevc: HevcProbe,
    /// Windows locale, e.g. `ru-RU`.
    system_locale: String,
}

impl Controller {
    pub fn new(app: AppHandle, settings_path: PathBuf) -> Arc<Self> {
        let settings = Settings::load(&settings_path);
        let forgotten = Forgotten { ids: settings.forgotten_wifi.iter().cloned().collect(), serials: HashSet::new() };
        let adb = Adb::locate().map_err(|e| log::error!("{e}")).ok();
        let server_file = server::server_file().map_err(|e| e.to_string());
        let camera_missing = vcam::installed().is_none();
        let win11 = Win11Env::probe().state();
        let park_at_start = vcam::mode() == CameraMode::MediaFoundation && win11.as_ref().is_some_and(|w| w.blocked.is_none());
        let problem = if adb.is_none() {
            Some(adb_missing_message(platform::OS, resources::bundled_dir().as_deref()))
        } else if let Err(e) = &server_file {
            Some(e.clone())
        } else {
            None
        };
        let (status_tx, status_rx) = mpsc::channel::<(u64, Event)>();
        let (device_tx, device_rx) = mpsc::channel();
        let usb_kick = adb.is_none().then(|| device_tx.clone());
        let device_watch = adb.as_ref().map(|adb| DeviceWatch {
            _tracker: adb.track_devices(device_tx.clone(), DEVICE_POLL),
            events: device_tx,
        });
        let meter = MeterSlot::new();
        let audio_bus = AudioBus::new(meter.clone());
        audio_bus.set_gain(settings.mic_gain);

        let this = Arc::new(Self {
            app,
            lifecycle: Mutex::new(()),
            state: Mutex::new(State {
                settings,
                camera_on: false,
                standby: false,
                video_paused: false,
                mic_on: false,
                vmic: None,
                mic_devices: vmic::devices(),
                mic_status: AudioStatus::Off,
                mic_install: MicInstall::Idle,
                last_vmic_error: None,
                pipeline: None,
                generation: 0,
                running_camera: None,
                status: None,
                last_stream_serial: None,
                last_stream_hw: None,
                devices: Vec::new(),
                phones: HashMap::new(),
                fetching: Vec::new(),
                torch: false,
                fps: 0.0,
                bitrate: 0,
                lag_ms: None,
                plain_hw: HashMap::new(),
                probing_plain: Vec::new(),
                plain_switch_grace: HashMap::new(),
                wifi_ids: HashMap::new(),
                next_auto_connect: None,
                auto_connect_failures: 0,
                auto_connecting: false,
                zoom: 1.0,
                zoom_sent: None,
                zoom_range: None,
                problem,
                camera_missing,
                win11,
                parked_vcam: None,
                pipeline_camera: false,
                usb_vendor: None,
                notice: None,
                last_sent: None,
            }),
            preview: Arc::new(PreviewSlot::default()),
            meter,
            audio_bus,
            adb,
            server_file,
            settings_path,
            status_tx,
            device_watch: Mutex::new(device_watch),
            usb_kick: Mutex::new(usb_kick),
            demand_signal: DemandSignal::default(),
            demand_thread: Mutex::new(None),
            wizard: WizardGate::default(),
            qr: Mutex::new(None),
            qr_counter: AtomicU64::new(0),
            forgotten: Arc::new(Mutex::new(forgotten)),
            paired: Mutex::new(None),
            mica: platform::mica_supported(),
            hevc: HevcProbe::new(),
            system_locale: sys_locale::get_locale().unwrap_or_default(),
        });

        let c = this.clone();
        std::thread::Builder::new()
            .name("status".into())
            .spawn(move || {
                for (generation, event) in status_rx {
                    match event {
                        Event::Audio(status) => c.on_audio_status(generation, status),
                        Event::Status(status) => c.on_pipeline_status(generation, status),
                        Event::Zoom(z) => c.on_zoom(generation, z),
                        Event::Serial { old, new } => c.on_serial_change(generation, &old, &new),
                    }
                }
            })
            .unwrap();
        let c = this.clone();
        std::thread::Builder::new().name("devices".into()).spawn(move || c.watch_devices(device_rx)).unwrap();
        if vcam::supports_on_demand() {
            let c = this.clone();
            let handle = std::thread::Builder::new()
                .name("on-demand".into())
                .spawn(move || c.watch_on_demand())
                .unwrap();
            *this.demand_thread.lock().unwrap() = Some(handle);
        }
        if park_at_start {
            // Off the starting thread: Windows can take a moment to activate the camera.
            let c = this.clone();
            std::thread::Builder::new().name("vcam-park".into()).spawn(move || c.park_at_start()).unwrap();
        }
        this
    }

    /// The Windows 11 camera lives as long as the app, from the start on, so apps see it before
    /// the phone camera is turned on. A failure is shown in the Windows 11 camera setting.
    fn park_at_start(&self) {
        let _lifecycle = self.lifecycle.lock().unwrap();
        {
            let st = self.state.lock().unwrap();
            // A camera turned on first brings its own, which is parked when it turns off.
            if st.parked_vcam.is_some() || st.camera_on {
                return;
            }
        }
        let result = self.create_parked_camera();
        let mut st = self.state.lock().unwrap();
        if let Some(win11) = st.win11.as_mut() {
            win11.error = result.err();
        }
        self.publish(&mut st);
    }

    /// Creates the Windows 11 camera and parks it. The caller holds `lifecycle`.
    fn create_parked_camera(&self) -> Result<(), Win11CameraError> {
        let (size, fps) = {
            let st = self.state.lock().unwrap();
            ((st.settings.vcam_width, st.settings.vcam_height), st.settings.fps)
        };
        let mut host = ControllerRebuild::new(self);
        park_new_camera(&mut host, size, fps).map_err(|detail| {
            log::error!("creating the Windows 11 camera: {detail}");
            host.error.take().unwrap_or(Win11CameraError::ActivationFailed { detail })
        })
    }

    pub fn snapshot(&self) -> Snapshot {
        let st = self.state.lock().unwrap();
        self.build_snapshot(&st)
    }

    /// Snapshot for an open window: probes HEVC decode support once off the tray-idle path.
    pub fn window_snapshot(&self) -> Snapshot {
        self.hevc.resolve(|| crate::decode::VideoDecoder::supports(Codec::H265));
        self.snapshot()
    }

    /// The phone and camera part of a bug report (see `super::report`).
    pub fn report_facts(&self) -> String {
        let st = self.state.lock().unwrap();
        let mut out = String::new();
        if st.devices.is_empty() {
            out += "Phone: none connected\n";
        }
        for d in &st.devices {
            let model = d.model.clone().unwrap_or_default();
            let phone = st.phones.get(&d.serial);
            out += &format!(
                "Phone: {} ({model}), Android {}, {}, adb state `{}`\n",
                phone.and_then(|p| p.name.as_deref()).unwrap_or("?"),
                phone.and_then(|p| p.android.as_deref()).unwrap_or("?"),
                if d.is_wifi() { "Wi-Fi" } else { "USB" },
                d.state,
            );
            for c in phone.map(|p| p.cameras.as_slice()).unwrap_or_default() {
                out += &format!(
                    "  lens {} {}: {:.0} MP, fps {:?}, zoom {:?}, {} sizes, {} high-speed modes{}\n",
                    c.id,
                    c.facing,
                    c.megapixels(),
                    c.fps,
                    c.zoom,
                    c.sizes.len(),
                    c.high_speed.len(),
                    if st.settings.is_broken(&model, &c.id) { ", hidden: sent no picture" } else { "" },
                );
            }
        }
        out += &format!(
            "Camera: {}, lens {:?}, status {:?}, {:.1} fps\n",
            if st.camera_on {
                if st.standby { "on (standby)" } else { "on" }
            } else {
                "off"
            },
            st.running_camera,
            st.status,
            st.fps
        );
        if let Some(problem) = &st.problem {
            out += &format!("Problem: {problem}\n");
        }
        if let Some(notice) = &st.notice {
            out += &format!("Notice: {notice:?}\n");
        }
        out += &format!("Settings: {}\n", serde_json::to_string_pretty(&st.settings).unwrap_or_default());
        out
    }

    pub fn microphone_report(&self) -> String {
        let st = self.state.lock().unwrap();
        let mic = st.mic_view();
        let mode = match (st.camera_on, st.mic_on) {
            (true, true) => "camera+mic",
            (false, true) => "mic-only",
            (_, false) => "off",
        };
        let mut out = format!(
            "Supported: {}\nmic_on: {}\nMode: {mode}\nAudioStatus: {:?}\nBackend: {:?}\n",
            mic.supported, st.mic_on, mic.status, mic.backend,
        );
        if let Some(device) = mic.device {
            out += &format!("Device: id={:?}, name={:?}, app_name={:?}\n", device.id, device.name, device.app_name);
        } else {
            out += "Device: none\n";
        }
        out += &format!(
            "Discovered devices: {}\nAudioStats: {:?}\nlast_vmic_error: {:?}\n",
            mic.devices.len(), self.audio_bus.stats(), st.last_vmic_error,
        );
        out
    }

    /// Phone name and Android version for the new-issue form, when a phone is connected.
    pub fn phone_summary(&self) -> Option<String> {
        let st = self.state.lock().unwrap();
        let d = st.active(&self.forgotten.lock().unwrap())?;
        let phone = st.phones.get(&d.serial);
        let name = phone.and_then(|p| p.name.clone()).or_else(|| d.model.clone())?;
        Some(match phone.and_then(|p| p.android.as_deref()) {
            Some(v) => format!("{name}, Android {v}"),
            None => name,
        })
    }

    fn build_snapshot(&self, st: &State) -> Snapshot {
        let view = |d: &Device| DeviceView {
            serial: d.serial.clone(),
            model: d.model.clone().unwrap_or_else(|| d.serial.clone()),
            name: st.phones.get(&d.serial).and_then(|p| p.name.clone()),
            wifi: d.is_wifi(),
            state: d.state.clone(),
            old_android: st
                .phones
                .get(&d.serial)
                .filter(|p| p.too_old())
                .map(|p| p.android.clone().unwrap_or_else(|| "?".to_string())),
        };
        let forgotten = self.forgotten.lock().unwrap();
        let device = st.active(&forgotten).map(view);
        let usb_choices = st.usb_choices(&forgotten).into_iter().map(view).collect();
        let usable = usable_cameras(st, &forgotten);
        let hidden_cameras = hidden_cameras(st, &forgotten);
        drop(forgotten);
        let selected = selected_camera(&st.settings, &usable);
        let s = &st.settings;
        let output_aspect = s.output_aspect();
        let tier = s.tier();
        let target = s.capture_target();
        let capture = selected.and_then(|c| capture_mode(s, c));
        let fps_options = match selected {
            Some(cam) => cameras::fps_options(cam, target, s.allow_high_speed),
            None => [30, 60].map(|fps| FpsOption { value: fps, fps, high_speed: false }).to_vec(),
        };
        Snapshot {
            settings: st.settings.clone(),
            camera_on: st.camera_on,
            standby: st.standby,
            on_demand_supported: vcam::supports_on_demand(),
            video_paused: st.video_paused,
            preview_generation: self.preview.generation(),
            mic_on: st.mic_on,
            mic: st.mic_view(),
            status: st.status.clone(),
            device,
            cameras: usable
                .iter()
                .map(|c| CameraView {
                    id: c.id.clone(),
                    facing: c.facing.clone(),
                    megapixels: c.megapixels(),
                    zoom_min: c.zoom.map(|z| z.0),
                    zoom_max: c.zoom.map(|z| z.1),
                })
                .collect(),
            hidden_cameras,
            selected_camera: selected.map(|c| c.id.clone()),
            output_aspect,
            tiers: tier_options(output_aspect, selected),
            aspects: aspect_options(tier),
            upscaled: capture.is_some_and(|m| m.size.1 < tier),
            fps_options,
            capture,
            high_speed_offered: selected.is_some_and(|c| cameras::sixty_needs_high_speed(c, target)),
            hevc: self.hevc.cached(),
            torch: st.torch,
            fps: st.fps,
            bitrate: st.bitrate,
            lag_ms: st.lag_ms,
            devices: st.devices.iter().map(view).collect(),
            usb_choices,
            wifi_phones: st
                .settings
                .wifi_phones
                .iter()
                .map(|p| WifiPhoneView {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    serial: connected_serial(st, p),
                    plain: wifi::is_plain(&p.id),
                    picked: matches_wifi_pick(st.settings.phone.as_deref(), &p.id),
                })
                .collect(),
            picked_wifi: st.settings.phone.as_deref().is_some_and(wifi::is_wifi_id),
            zoom: st.zoom,
            zoom_range: st.zoom_range,
            problem: st.problem.clone(),
            notice: st.notice.clone(),
            os: platform::OS,
            usb_vendor: st.usb_vendor,
            portable: portable::is_portable(),
            camera_missing: st.camera_missing,
            win11_camera: st.win11.clone(),
            mica: self.mica,
            language: i18n::resolve(st.settings.language.as_deref(), &self.system_locale).into(),
            system_language: i18n::resolve(None, &self.system_locale).into(),
        }
    }

    /// Sends changed snapshots to the window and refreshes the tray when its labels can change.
    fn publish(&self, st: &mut State) {
        let snap = self.build_snapshot(st);
        if st.last_sent.as_ref() == Some(&snap) {
            return;
        }
        let _ = self.app.emit("state", &snap);
        if st.last_sent.as_ref().is_none_or(|old| {
            old.language != snap.language
                || old.camera_on != snap.camera_on
                || old.standby != snap.standby
                || old.video_paused != snap.video_paused
                || old.mic_on != snap.mic_on
                || (snap.mic_on && old.mic.device != snap.mic.device)
        }) {
            super::tray::update(&self.app, &snap);
        }
        st.last_sent = Some(snap);
    }

    pub fn set_camera_on(&self, on: bool) {
        if on {
            self.recheck_camera();
        }
        let _lifecycle = self.lifecycle.lock().unwrap();
        let mut st = self.state.lock().unwrap();
        let switching = st.win11.as_ref().is_some_and(|w| w.switching);
        if st.camera_on == on || (on && (st.problem.is_some() || st.camera_missing || switching)) {
            return;
        }
        st.camera_on = on;
        st.standby = on && st.on_demand_active() && !self.preview.is_enabled();
        st.notice = None;
        self.rebuild_pipeline(st);
        self.notify_on_demand();
    }

    /// Shows apps a neutral slate instead of the picture, or the picture again. The phone keeps
    /// streaming, so resuming is instant.
    pub fn set_video_paused(&self, paused: bool) -> Result<(), String> {
        let _lifecycle = self.lifecycle.lock().unwrap();
        let mut st = self.state.lock().unwrap();
        if paused && !st.camera_on {
            return Err("camera is off".into());
        }
        if st.video_paused == paused {
            return Ok(());
        }
        st.video_paused = paused;
        if let Some(pipeline) = &st.pipeline {
            pipeline.set_video_paused(paused);
        }
        if paused {
            // A frame already on its way to the window must not outlive the pause.
            self.preview.set_uncropped(false);
            self.preview_clear();
        }
        self.publish(&mut st);
        Ok(())
    }

    pub fn set_mic_on(&self, on: bool) -> Result<(), String> {
        let _lifecycle = self.lifecycle.lock().unwrap();
        let mut st = self.state.lock().unwrap();
        let was_on = st.mic_on;
        let was_standby = st.standby;
        if on {
            if !vmic::supported() {
                return Err("microphone not supported on this platform".into());
            }
            if let Some(problem) = &st.problem {
                return Err(problem.clone());
            }
            if was_on {
                return Ok(());
            }
            self.open_mic(&mut st, None);
            if st.mic_on {
                // Phone microphone disables on-demand standby so one A/V session stays live.
                st.standby = false;
            }
        } else {
            self.stop_mic(&mut st, AudioStatus::Off);
            if st.on_demand_active() && !self.preview.is_enabled() && !st.has_vcam_consumer() {
                st.standby = true;
            }
        }
        self.save(&st.settings);
        if was_on != st.mic_on {
            self.rebuild_pipeline_with(st, was_standby);
            self.notify_on_demand();
        } else {
            self.publish(&mut st);
        }
        Ok(())
    }

    /// An explicit device change must open that device or fail. Enabling the mic can use
    /// the preferred cable if the saved one has disappeared.
    fn open_mic(&self, st: &mut State, requested: Option<&str>) {
        if st.mic_devices.is_empty() {
            st.mic_devices = vmic::devices();
        }
        let device = match requested {
            Some(id) => st.mic_devices.iter().find(|d| d.id == id),
            None => st.selected_mic(),
        };
        if cfg!(windows) && device.is_none() && requested.is_none() {
            self.stop_mic(st, AudioStatus::Off);
            return;
        }
        let id = requested.or_else(|| device.map(|d| d.id.as_str())).map(str::to_string);
        let name = device.map(|d| d.name.as_str()).or(id.as_deref()).unwrap_or("Plugcam Microphone").to_string();
        let reusable = st.vmic.as_ref().is_some_and(|mic| {
            id.as_deref().is_none_or(|id| mic.device().id == id) && mic.lost().is_none()
        });
        if !reusable {
            self.audio_bus.mark_gap();
            if let Some(mic) = st.vmic.take() {
                mic.close();
            }
            match VirtualMic::open(id.as_deref(), self.audio_bus.clone()) {
                Ok(mic) => st.vmic = Some(mic),
                Err(error) => {
                    st.last_vmic_error = Some(error.to_string());
                    let status = match error {
                        VmicError::Busy { app } => AudioStatus::CableBusy { app },
                        VmicError::NotFound | VmicError::Gone => {
                            st.mic_devices = vmic::devices();
                            AudioStatus::DeviceLost { name }
                        }
                        other => AudioStatus::Failed { message: other.to_string() },
                    };
                    self.stop_mic(st, status);
                    return;
                }
            }
        }
        let mic = st.vmic.as_ref().expect("virtual microphone opened or reused");
        st.settings.mic_device = Some(mic.device().id.clone());
        st.settings.mic_enabled = true;
        self.audio_bus.set_gain(st.settings.mic_gain);
        st.mic_on = true;
        st.mic_status = AudioStatus::Starting;
    }

    fn stop_mic(&self, st: &mut State, status: AudioStatus) {
        st.settings.mic_enabled = false;
        st.mic_on = false;
        st.mic_status = status;
        self.audio_bus.mark_gap();
        if (cfg!(windows) || st.mic_status != AudioStatus::Off)
            && let Some(mic) = st.vmic.take()
        {
            mic.close();
        }
    }

    pub fn refresh_mic_devices(&self) {
        let mut st = self.state.lock().unwrap();
        st.mic_devices = vmic::devices();
        self.publish(&mut st);
    }

    pub fn install_vb_cable(&self) -> Result<InstallOutcome, String> {
        {
            let mut st = self.state.lock().unwrap();
            if st.mic_install == MicInstall::Installing {
                return Err("VB-CABLE installation is already running".into());
            }
            st.mic_install = MicInstall::Installing;
            self.publish(&mut st);
        }
        let result = vmic::install();
        let mut st = self.state.lock().unwrap();
        st.mic_install = match &result {
            Ok(InstallOutcome::Installed) => {
                st.mic_devices = vmic::devices();
                if st.settings.mic_device.is_none()
                    && let Some(device) = vmic::preferred(&st.mic_devices).filter(|d| d.kind == CableKind::VbCable)
                {
                    st.settings.mic_device = Some(device.id.clone());
                    self.save(&st.settings);
                }
                MicInstall::Idle
            }
            Ok(InstallOutcome::RebootRequired) => MicInstall::RebootRequired,
            Ok(InstallOutcome::Cancelled | InstallOutcome::NotNeeded) => MicInstall::Idle,
            Err(message) => MicInstall::Failed { message: message.clone() },
        };
        self.publish(&mut st);
        result
    }

    /// Stops the running pipeline (if any) and starts a new one with the current settings.
    fn restart(&self) {
        let _lifecycle = self.lifecycle.lock().unwrap();
        self.rebuild_pipeline(self.state.lock().unwrap());
    }

    /// The caller holds `lifecycle` while the old pipeline gives back its virtual camera.
    fn rebuild_pipeline(&self, st: MutexGuard<'_, State>) {
        self.rebuild_pipeline_with(st, false);
    }

    fn rebuild_pipeline_with(&self, st: MutexGuard<'_, State>, opening_slate: bool) {
        let can_start = self.adb.is_some() && self.server_file.is_ok();
        run_rebuild(&self.state, st, can_start, opening_slate, &mut ControllerRebuild::new(self));
    }

    fn start_pipeline(&self, st: &mut State, vcam: Option<VirtualCamera>, opening_frame: OpeningFrame) {
        let (Some(adb), Ok(server_file)) = (self.adb.clone(), self.server_file.clone()) else { return };

        let camera_active = st.camera_on && !st.standby;
        let params = camera_active.then(|| self.camera_params(st));
        let generation = st.generation;
        let tx = self.status_tx.clone();
        let zoom_tx = self.status_tx.clone();
        let serial_tx = self.status_tx.clone();
        let audio_tx = self.status_tx.clone();
        let forgotten = self.forgotten.clone();
        let (serial, expected_hw) = st.picked_target(&self.forgotten.lock().unwrap());
        let mic = st.mic_on.then(|| {
            st.mic_status = AudioStatus::Starting;
            PipelineMic {
                source: st.settings.mic_source,
                bus: self.audio_bus.clone(),
                on_audio: Arc::new(move |status| {
                    let _ = audio_tx.send((generation, Event::Audio(status)));
                }),
            }
        });
        let config = PipelineConfig {
            adb,
            server_file,
            serial,
            expected_hw,
            params,
            manual_bitrate: manual_bitrate(&st.settings),
            mic,
            opening_frame,
            video_paused: camera_active && st.video_paused,
            mirror: st.settings.mirror,
            rotation: st.settings.rotation,
            color: st.settings.color,
            crop: st.settings.crop,
            dump: None,
            preview: camera_active.then(|| self.preview.clone()),
            on_zoom: Some(Arc::new(move |z| {
                let _ = zoom_tx.send((generation, Event::Zoom(z)));
            })),
            on_serial: Some(Arc::new(move |old, new| {
                let _ = serial_tx.send((generation, Event::Serial { old: old.into(), new: new.into() }));
            })),
            wanted: Some(Arc::new(move |serial| !forgotten.lock().unwrap().contains(serial))),
        };
        st.status = Some(Status::WaitingForDevice);
        st.pipeline_camera = vcam.is_some();
        st.pipeline = Some(Pipeline::start(config, vcam, move |s| {
            let _ = tx.send((generation, Event::Status(s.clone())));
        }));
    }

    fn camera_params(&self, st: &mut State) -> server::CameraParams {
        let mut params = st.settings.camera_params();
        let usable = usable_cameras(st, &self.forgotten.lock().unwrap());
        let selected = selected_camera(&st.settings, &usable);
        let zoom_range = selected.and_then(|c| c.zoom);
        // Without the lens list the server picks the lens by facing, at a size every phone has.
        params.camera_id = selected.map(|c| c.id.clone());
        match selected.and_then(|c| capture_mode(&st.settings, c)) {
            Some(m) => (params.size, params.fps, params.high_speed) = (Some(m.size), m.fps, m.high_speed),
            None => {
                let size = if st.settings.tier() <= 720 { (1280, 720) } else { (1920, 1080) };
                (params.size, params.fps) = (Some(size), 30);
            }
        }
        if st.running_camera != params.camera_id {
            st.zoom = 1.0; // another lens starts at its own 1x
        }
        st.running_camera = params.camera_id.clone();
        st.zoom_range = zoom_range;
        st.zoom_sent = None;
        params.zoom = (st.zoom != 1.0).then_some(st.zoom);

        params
    }

    fn on_audio_status(&self, generation: u64, status: AudioStatus) {
        let mut st = self.state.lock().unwrap();
        if generation == st.generation && st.mic_on {
            st.mic_status = status;
            self.publish(&mut st);
        }
    }

    fn on_pipeline_status(self: &Arc<Self>, generation: u64, status: Status) {
        let mut st = self.state.lock().unwrap();
        if generation != st.generation || !st.wants_stream() {
            return;
        }
        // A streaming event starts a new capture session. Its first lag sample is still pending.
        st.lag_ms = None;
        if !matches!(status, Status::Streaming { .. }) {
            st.fps = 0.0;
            st.bitrate = 0;
        }
        match react_to_status(&mut st, &status) {
            StatusReaction::LensHidden => {
                self.save(&st.settings);
                st.status = Some(status);
                self.publish(&mut st);
                drop(st);
                let c = self.clone();
                std::thread::spawn(move || c.restart());
                return;
            }
            StatusReaction::StopCamera => {
                st.status = Some(status);
                self.publish(&mut st);
                drop(st);
                let c = self.clone();
                std::thread::spawn(move || c.stop_after_encoder_failure(generation));
                return;
            }
            StatusReaction::None => {}
        }
        record_stream_status(&mut st, &status);
        if let Status::Streaming { serial, .. } | Status::Listening { serial, .. } = &status
            && promote_plain_pick_to_usb(&mut st, serial)
        {
            self.save(&st.settings);
        }
        st.status = Some(status);
        self.publish(&mut st);
    }

    fn stop_after_encoder_failure(&self, generation: u64) {
        let _lifecycle = self.lifecycle.lock().unwrap();
        let mut st = self.state.lock().unwrap();
        if st.generation != generation || !st.camera_on {
            return;
        }
        st.camera_on = false;
        st.standby = false;
        st.notice = Some(Notice::EncoderFailed);
        self.rebuild_pipeline(st);
        self.notify_on_demand();
    }

    /// Keeps a phone's Wi-Fi id when a pipeline got it back under a new serial, so the picked
    /// phone (stored by id) still resolves to it in the window and in the running pipeline.
    fn on_serial_change(&self, generation: u64, old: &str, new: &str) {
        let mut st = self.state.lock().unwrap();
        if generation != st.generation {
            return;
        }
        let id = st.wifi_ids.remove(old).or_else(|| wifi::mdns_name(old).map(str::to_string));
        if let Some(id) = id {
            st.wifi_ids.insert(new.to_string(), id);
        }
        if st.last_stream_serial.as_deref() == Some(old) {
            st.last_stream_serial = Some(new.to_string());
        }
        self.follow_picked(&st);
        self.publish(&mut st);
    }

    /// Points the running pipeline at the picked phone's current target serial and plain-TCP
    /// hardware-serial guard.
    fn follow_picked(&self, st: &State) {
        if let Some(p) = &st.pipeline
            && st.settings.phone.is_some()
        {
            let (serial, expected_hw) = st.picked_target(&self.forgotten.lock().unwrap());
            p.set_preferred(serial, expected_hw);
        }
    }

    fn on_zoom(&self, generation: u64, z: f32) {
        let mut st = self.state.lock().unwrap();
        if generation == st.generation && st.camera_on {
            st.zoom = z;
            self.publish(&mut st);
        }
    }

    /// Applies a partial settings object from the window (camelCase keys).
    pub fn update_settings(&self, patch: serde_json::Value) -> Result<(), String> {
        let _lifecycle = self.lifecycle.lock().unwrap();
        let mut st = self.state.lock().unwrap();
        let patch = patch.as_object().ok_or("settings patch must be an object")?;
        let mut new = settings_with_patch(&st.settings, patch, &self.audio_bus)?;
        let usable = usable_cameras(&st, &self.forgotten.lock().unwrap());
        let mode = |s: &Settings| selected_camera(s, &usable).and_then(|c| capture_mode(s, c));
        let old = &st.settings;
        let new_mode = mode(&new);
        let picture = new_mode.map(|m| m.size).unwrap_or_else(|| new.capture_target());
        follow_crop(old, &mut new, patch.contains_key("crop"), picture);
        let camera_changed = camera_stream_changed(old, &new, mode(old), new_mode);
        let vcam_mode_changed = (old.vcam_width, old.vcam_height, old.fps) != (new.vcam_width, new.vcam_height, new.fps);
        let on_demand_changed = old.on_demand != new.on_demand;
        let wake_on_demand_off = old.on_demand && !new.on_demand && st.standby;
        let reopen_mic = st.mic_on && old.mic_device != new.mic_device;
        let restart = (st.camera_on && !st.standby && camera_changed)
            || (st.camera_on && st.standby && vcam_mode_changed)
            || wake_on_demand_off
            || (st.mic_on && (reopen_mic || old.mic_source != new.mic_source));
        if wake_on_demand_off {
            st.standby = false;
        }
        let old = std::mem::replace(&mut st.settings, new.clone());
        // Windows Frame Server caches a virtual camera's media types at creation: replace an idle
        // parked camera so apps opening it see the new mode immediately, but keep it alive while
        // an app is already connected.
        let mut parked_to_replace = None;
        let mut parked_size_notice = None;
        if vcam_mode_changed
            && !restart
            && let Some(camera) = st.parked_vcam.as_mut()
        {
            let target = (new.vcam_width, new.vcam_height, new.fps);
            if camera.advertised_mode() != Some(target) {
                if camera.is_connected() {
                    camera.set_preferred(new.vcam_width, new.vcam_height, new.fps);
                    if (old.vcam_width, old.vcam_height) != (new.vcam_width, new.vcam_height) {
                        parked_size_notice = Some(Notice::SizeChanged { width: new.vcam_width, height: new.vcam_height });
                    }
                } else {
                    parked_to_replace = st.parked_vcam.take();
                }
            }
        }
        if reopen_mic {
            self.open_mic(&mut st, new.mic_device.as_deref());
        }
        self.save(&st.settings);

        if let Some(p) = &st.pipeline {
            p.set_mirror(new.mirror);
            p.set_rotation(new.rotation);
            p.set_color(new.color);
            p.set_crop(new.crop);
        }
        if old.launch_at_login != new.launch_at_login {
            super::set_launch_at_login(&self.app, new.launch_at_login);
        }
        if old.detailed_log != new.detailed_log {
            crate::diag::set_detailed(new.detailed_log);
        }
        st.notice = parked_size_notice;
        if restart {
            self.rebuild_pipeline_with(st, wake_on_demand_off);
        } else if let Some(old_parked) = parked_to_replace {
            drop(st);
            drop(old_parked);
            let result = self.create_parked_camera();
            let mut st = self.state.lock().unwrap();
            if let Some(win11) = st.win11.as_mut() {
                win11.error = result.err();
            }
            self.publish(&mut st);
        } else {
            self.publish(&mut st);
        }
        if on_demand_changed {
            self.notify_on_demand();
        }
        Ok(())
    }

    pub fn set_torch(&self, on: bool) -> Result<(), String> {
        let mut st = self.state.lock().unwrap();
        let pipeline = st.camera_pipeline().ok_or("camera is off")?;
        pipeline.send_control(ControlMessage::SetTorch(on)).map_err(|e| e.to_string())?;
        st.torch = on;
        self.publish(&mut st);
        Ok(())
    }

    /// One zoom step in or out.
    pub fn zoom(&self, zoom_in: bool) -> Result<(), String> {
        self.zoom_by(|step| if zoom_in { step + 1 } else { step - 1 })
    }

    /// Zooms to `target` (e.g. 2.0) by sending as many steps as the phone needs to get there.
    pub fn set_zoom(&self, target: f32) -> Result<(), String> {
        self.zoom_by(|_| zoom::step_of(target))
    }

    fn zoom_by(&self, target_step: impl FnOnce(i32) -> i32) -> Result<(), String> {
        let mut st = self.state.lock().unwrap();
        let current = match st.zoom_sent {
            Some((step, at)) if at.elapsed() < ZOOM_RESYNC => step,
            _ => zoom::step_of(st.zoom),
        };
        let (lo, hi) = st.zoom_range.map(zoom::step_range).unwrap_or((i32::MIN, i32::MAX));
        let target = target_step(current).clamp(lo, hi);
        if target == current {
            return Ok(());
        }
        let pipeline = st.camera_pipeline().ok_or("camera is off")?;
        let msg = if target > current { ControlMessage::ZoomIn } else { ControlMessage::ZoomOut };
        for _ in 0..(target - current).abs() {
            pipeline.send_control(msg).map_err(|e| e.to_string())?;
        }
        st.zoom_sent = Some((target, Instant::now()));
        Ok(())
    }

    pub fn dismiss_notice(&self) {
        let mut st = self.state.lock().unwrap();
        st.notice = None;
        self.publish(&mut st);
    }

    /// Lists the active phone's hidden lenses again, to pick them by hand.
    pub fn show_hidden_lenses(&self) {
        let mut st = self.state.lock().unwrap();
        let Some(model) = st.active(&self.forgotten.lock().unwrap()).and_then(|d| d.model.clone()) else { return };
        if st.settings.clear_broken(&model) {
            log::info!("hidden lenses of {model} are shown again");
            self.save(&st.settings);
            if matches!(st.notice, Some(Notice::LensHidden { .. })) {
                st.notice = None;
            }
            self.publish(&mut st);
        }
    }

    pub fn is_camera_on(&self) -> bool {
        self.state.lock().unwrap().camera_on
    }

    pub fn is_video_paused(&self) -> bool {
        self.state.lock().unwrap().video_paused
    }

    pub fn is_mic_on(&self) -> bool {
        self.state.lock().unwrap().mic_on
    }

    /// Before the app exits: stop streaming and release the virtual devices.
    pub fn shutdown(&self) {
        self.demand_signal.stop();
        if let Some(handle) = self.demand_thread.lock().unwrap().take() {
            let _ = handle.join();
        }
        let watch = self.device_watch.lock().unwrap().take();
        drop(watch);
        // Lets the look-up thread of the no-adb case end.
        drop(self.usb_kick.lock().unwrap().take());
        let _lifecycle = self.lifecycle.lock().unwrap();
        self.preview.set_uncropped(false);
        let old = {
            let mut st = self.state.lock().unwrap();
            st.generation += 1;
            st.camera_on = false;
            st.standby = false;
            st.video_paused = false;
            st.mic_on = false;
            st.pipeline.take()
        };
        drop(old.and_then(Pipeline::stop));
        // The Windows 11 camera disappears from apps now, not when the process is torn down.
        let parked = self.state.lock().unwrap().parked_vcam.take();
        drop(parked);
        let mic = self.state.lock().unwrap().vmic.take();
        if let Some(mic) = mic {
            mic.close();
        }
    }

    pub fn set_preview_active(&self, active: bool) {
        self.preview.set_enabled(active);
        self.notify_on_demand();
    }

    pub fn notify_on_demand(&self) {
        self.demand_signal.notify();
    }

    /// Watches virtual camera consumer state and window visibility while on-demand mode is active.
    /// Sleeps indefinitely on a condvar whenever on-demand is inactive (zero idle CPU).
    fn watch_on_demand(self: Arc<Self>) {
        let mut gate = OnDemandGate::default();
        let mut seen_seq = 0u64;
        loop {
            let active = self.state.lock().unwrap().on_demand_active();
            if !active {
                gate.reset();
                let mut sig = self.demand_signal.state.lock().unwrap();
                while !sig.stop && sig.seq == seen_seq {
                    sig = self.demand_signal.changed.wait(sig).unwrap();
                }
                if sig.stop {
                    return;
                }
                seen_seq = sig.seq;
                continue;
            }

            let sample = {
                let st = self.state.lock().unwrap();
                st.on_demand_active().then(|| (st.standby, self.preview.is_enabled(), st.has_vcam_consumer()))
            };
            if let Some((standby, preview_active, vcam_connected)) = sample {
                match gate.step(standby, preview_active, vcam_connected, Instant::now()) {
                    DemandAction::Wake => {
                        self.wake_from_standby();
                        gate.reset();
                    }
                    DemandAction::EnterStandby => {
                        self.enter_standby();
                        gate.reset();
                    }
                    DemandAction::None => {}
                }
            }

            let mut sig = self.demand_signal.state.lock().unwrap();
            if sig.stop {
                return;
            }
            if sig.seq == seen_seq {
                let (guard, _) = self.demand_signal.changed.wait_timeout(sig, ON_DEMAND_POLL).unwrap();
                sig = guard;
                if sig.stop {
                    return;
                }
            }
            seen_seq = sig.seq;
        }
    }

    fn wake_from_standby(&self) {
        let _lifecycle = self.lifecycle.lock().unwrap();
        let mut st = self.state.lock().unwrap();
        if !st.standby || !st.on_demand_active() {
            return;
        }
        log::info!("on-demand: waking camera stream");
        st.standby = false;
        self.rebuild_pipeline_with(st, true);
    }

    fn enter_standby(&self) {
        let _lifecycle = self.lifecycle.lock().unwrap();
        let mut st = self.state.lock().unwrap();
        if st.standby || !st.on_demand_active() {
            return;
        }
        if self.preview.is_enabled() || st.has_vcam_consumer() {
            return;
        }
        log::info!("on-demand: entering standby");
        st.standby = true;
        self.rebuild_pipeline(st);
    }

    /// Windows, portable only: adds "Plugcam Camera" to Windows or removes it, after Windows'
    /// consent prompt; the camera is turned off before removing. Linux: sets the virtual camera
    /// up (loads v4l2loopback, asking for administrator rights); removing is not offered.
    pub fn set_camera_registered(&self, on: bool) -> Result<(), String> {
        if platform::OS == platform::Os::Windows && !portable::is_portable() {
            return Err("the installer manages the camera".into());
        }
        let result = self.change_camera_registration(on);
        let mut st = self.state.lock().unwrap();
        st.camera_missing = vcam::installed().is_none();
        self.publish(&mut st);
        result
    }

    #[cfg(windows)]
    fn change_camera_registration(&self, on: bool) -> Result<(), String> {
        if !on {
            self.set_camera_on(false);
        }
        portable::set_camera_registered(on)
    }

    #[cfg(target_os = "linux")]
    fn change_camera_registration(&self, on: bool) -> Result<(), String> {
        if on { vcam::install() } else { Err("not supported on Linux".into()) }
    }

    /// Switches the machine-wide camera between the Windows 11 (Media Foundation) camera and the
    /// classic DirectShow one, behind one administrator prompt. The camera is stopped for the
    /// change and started again after it, whatever the outcome.
    pub fn set_win11_camera(&self, on: bool) -> Result<(), String> {
        struct ControllerSwitch<'a>(&'a Controller);
        impl SwitchHost for ControllerSwitch<'_> {
            fn stop_camera(&mut self) -> bool {
                let was_on = self.0.state.lock().unwrap().camera_on;
                if was_on {
                    self.0.set_camera_on(false);
                }
                was_on
            }
            fn switch_mode(&mut self, use_mf: bool) -> Result<SwitchOutcome, String> {
                portable::switch_camera_mode(use_mf)
            }
            fn reload_mode(&mut self) -> bool {
                let _lifecycle = self.0.lifecycle.lock().unwrap();
                let old = self.0.state.lock().unwrap().parked_vcam.take();
                drop(old);
                let mut st = self.0.state.lock().unwrap();
                st.camera_missing = vcam::installed().is_none();
                vcam::mode() == CameraMode::MediaFoundation
            }
            fn create_parked(&mut self) -> Result<(), Win11CameraError> {
                let _lifecycle = self.0.lifecycle.lock().unwrap();
                self.0.create_parked_camera()
            }
            fn resume_camera(&mut self) {
                self.0.set_camera_on(true);
            }
            fn publish(&mut self) {
                let mut st = self.0.state.lock().unwrap();
                self.0.publish(&mut st);
            }
        }
        run_win11_switch(&self.state, &mut ControllerSwitch(self), on)
    }

    /// Creates the Windows 11 camera again after it failed to start.
    pub fn retry_win11_camera(&self) -> Result<(), String> {
        if vcam::mode() != CameraMode::MediaFoundation {
            return Err("the Windows 11 camera is off".into());
        }
        let was_on = self.state.lock().unwrap().camera_on;
        if was_on {
            self.set_camera_on(false);
        }
        {
            let _lifecycle = self.lifecycle.lock().unwrap();
            let old = self.state.lock().unwrap().parked_vcam.take();
            drop(old);
            let result = self.create_parked_camera();
            let mut st = self.state.lock().unwrap();
            if let Some(win11) = st.win11.as_mut() {
                win11.error = result.err();
            }
            self.publish(&mut st);
        }
        if was_on {
            self.set_camera_on(true);
        }
        Ok(())
    }

    /// Opens Windows' camera privacy page, for when Windows refused the camera.
    pub fn open_camera_privacy_settings(&self) -> Result<(), String> {
        if platform::OS != Os::Windows {
            return Err("not supported on Linux".into());
        }
        platform::open("ms-settings:privacy-webcam".as_ref()).map_err(|e| e.to_string())
    }

    /// Linux: the user may have loaded v4l2loopback in a terminal since the app started; the
    /// setup card goes away then, and turning the camera on works. Cheap, so also done on every
    /// device poll while the camera is missing. Windows keeps what it found at start.
    fn recheck_camera(&self) {
        if platform::OS != platform::Os::Linux || !self.state.lock().unwrap().camera_missing {
            return;
        }
        let missing = vcam::installed().is_none();
        let mut st = self.state.lock().unwrap();
        if st.camera_missing != missing {
            st.camera_missing = missing;
            self.publish(&mut st);
        }
    }

    fn save(&self, settings: &Settings) {
        if let Err(e) = settings.save(&self.settings_path) {
            log::error!("saving settings: {e}");
        }
    }

    fn preview_clear(&self) {
        let generation = self.preview.clear();
        let _ = self.app.emit("preview-clear", generation);
    }

    /// Reconciles ADB updates immediately and uses the last list for periodic UI and audio checks.
    fn watch_devices(self: Arc<Self>, rx: Receiver<DeviceEvent>) {
        let Some(adb) = &self.adb else { return self.watch_usb_only(rx) };
        let mut devices_cache = Vec::new();
        while wait_for_reconcile(&rx, &mut devices_cache, DEVICE_POLL) {
            self.reconcile_devices(adb, &devices_cache);
        }
    }

    /// Without adb the setup guide can still tell which phone maker is plugged in. Sleeps until the
    /// guide opens, looks every poll while it stays open, and sleeps again once it closes.
    fn watch_usb_only(self: Arc<Self>, rx: Receiver<DeviceEvent>) {
        while rx.recv().is_ok() {
            while self.usb_scan_wanted() {
                let mut st = self.state.lock().unwrap();
                st.refresh_usb_vendor(true, &[], platform::usb_phone_brand);
                self.publish(&mut st);
                drop(st);
                if let Err(RecvTimeoutError::Disconnected) = rx.recv_timeout(DEVICE_POLL) {
                    return;
                }
            }
        }
    }

    /// The window tells when the setup guide opens or closes; opening starts a look at once.
    pub fn set_wizard_open(&self, open: bool) {
        if self.wizard.set(open) {
            self.kick_device_watch();
        }
    }

    pub fn wizard_open(&self) -> bool {
        self.wizard.is_open()
    }

    fn usb_scan_wanted(&self) -> bool {
        self.wizard.scan_wanted(self.preview.is_enabled())
    }

    pub fn kick_device_watch(&self) {
        if let Some(watch) = self.device_watch.lock().unwrap().as_ref() {
            let _ = watch.events.send(DeviceEvent::Kick);
        }
        if let Some(tx) = self.usb_kick.lock().unwrap().as_ref() {
            let _ = tx.send(DeviceEvent::Kick);
        }
    }

    fn reconcile_devices(self: &Arc<Self>, adb: &Adb, devices: &[Device]) {
        self.recheck_camera();
        for d in devices {
            crate::diag::hide_serial(&d.serial);
        }
        let mut st = self.state.lock().unwrap();
        if devices != st.devices {
            let list: Vec<String> = devices.iter().map(|d| format!("{} {}", d.serial, d.state)).collect();
            log::info!("phones: {}", if list.is_empty() { "none".into() } else { list.join(", ") });
        }
        let DeviceChanges { was_ready, was_plain_usb_fallback, plain_probes } =
            st.reconcile_device_list(devices, &self.forgotten.lock().unwrap(), Instant::now());
        st.refresh_usb_vendor(self.usb_scan_wanted(), devices, platform::usb_phone_brand);
        for (serial, transport_id) in plain_probes {
            let (c, adb) = (self.clone(), adb.clone());
            std::thread::spawn(move || c.probe_plain_hw(&adb, &serial, transport_id));
        }
        let now_ready = st.active(&self.forgotten.lock().unwrap()).filter(|d| d.is_ready()).cloned();
        if was_plain_usb_fallback
            && let Some(d) = now_ready.as_ref().filter(|d| !d.is_wifi())
            && promote_plain_pick_to_usb(&mut st, &d.serial)
        {
            self.save(&st.settings);
        }
        self.follow_picked(&st);
        self.name_wifi_phones(&mut st);
        self.auto_connect(&mut st, adb);

        if let Some(d) = &now_ready
            && !st.phones.contains_key(&d.serial)
            && !st.fetching.contains(&d.serial)
        {
            st.fetching.push(d.serial.clone());
            let (c, adb, serial) = (self.clone(), adb.clone(), d.serial.clone());
            std::thread::spawn(move || c.fetch_phone(&adb, &serial));
        }
        if let Some(p) = st.pipeline.as_ref() {
            let stats = p.stats();
            let streaming = matches!(st.status, Some(Status::Streaming { .. }));
            (st.fps, st.bitrate, st.lag_ms) =
                if streaming { (stats.fps, stats.bitrate, stats.lag_ms) } else { (0.0, 0, None) };
        }
        let auto_start = should_auto_start(was_ready, now_ready.as_ref(), &st);
        // If the picked phone's preferred transport came back while a live session is still
        // running on its other transport (e.g. USB plugged back in during a Wi-Fi stream),
        // restart the pipeline so the stream moves back to the transport shown in the window.
        let switch_transport = st.pipeline.is_some()
            && should_restart_for_picked_transport(
                st.picked_ready(&self.forgotten.lock().unwrap()).as_deref(),
                st.status.as_ref(),
            );
        let mic_lost = st.mic_on && st.vmic.as_ref().and_then(VirtualMic::lost).is_some();
        if st.mic_on && !mic_lost {
            let silent = self.audio_bus.stats().silent_for_ms;
            match st.mic_status {
                AudioStatus::Live if silent >= 3000 => st.mic_status = AudioStatus::Silent,
                AudioStatus::Silent if silent < 500 => st.mic_status = AudioStatus::Live,
                _ => {}
            }
        }
        self.publish(&mut st);
        drop(st);
        if mic_lost {
            self.handle_mic_loss();
        }
        if auto_start {
            self.set_camera_on(true);
        } else if switch_transport && !mic_lost {
            self.restart();
        }
    }

    fn handle_mic_loss(&self) {
        let _lifecycle = self.lifecycle.lock().unwrap();
        let mut st = self.state.lock().unwrap();
        if st.mic_on && let Some(name) = st.vmic.as_ref().and_then(VirtualMic::lost) {
            st.last_vmic_error = Some(format!("virtual microphone disconnected: {name}"));
            self.stop_mic(&mut st, AudioStatus::DeviceLost { name });
            st.mic_devices = vmic::devices();
            self.save(&st.settings);
            self.rebuild_pipeline(st);
            self.notify_on_demand();
        }
    }

    /// Keeps the names of remembered Wi-Fi phones and the picked phone up to date once fetched.
    fn name_wifi_phones(&self, st: &mut State) {
        if sync_phone_names(st, &self.forgotten.lock().unwrap()) {
            self.save(&st.settings);
        }
    }

    /// Now and then, connects remembered Wi-Fi phones that are on the network but not connected.
    /// Paired phones are found by their mDNS name, so a new address does not matter.
    fn auto_connect(self: &Arc<Self>, st: &mut State, adb: &Adb) {
        if st.auto_connecting || st.next_auto_connect.is_some_and(|next| Instant::now() < next) {
            return;
        }
        let missing: Vec<String> = st
            .settings
            .wifi_phones
            .iter()
            .filter(|p| connected_serial(st, p).is_none() && !st.devices.iter().any(|d| d.serial == p.id))
            .map(|p| p.id.clone())
            .collect();
        if missing.is_empty() {
            st.auto_connect_failures = 0;
            st.next_auto_connect = None;
            return;
        }
        st.auto_connecting = true;
        st.next_auto_connect = None;
        let (c, adb) = (self.clone(), adb.clone());
        std::thread::spawn(move || {
            let services = if missing.iter().any(|id| !id.contains(':')) {
                adb.mdns_services().unwrap_or_default()
            } else {
                Vec::new()
            };
            let connected: Vec<(String, String)> = missing
                .iter()
                .filter_map(|id| connect_known(&adb, id, &services).map(|serial| (serial, id.clone())))
                .collect();
            let all_connected = connected.len() == missing.len();
            let mut st = c.state.lock().unwrap();
            let (unwanted, auto_start) = record_auto_connections(&mut st, &c.forgotten.lock().unwrap(), connected);
            st.auto_connecting = false;
            // A device event or manual action during this attempt already reset the schedule.
            let reset_during_attempt = st.next_auto_connect.is_some();
            if !reset_during_attempt {
                if all_connected {
                    st.auto_connect_failures = 0;
                }
                st.next_auto_connect = Some(Instant::now() + auto_connect_delay(st.auto_connect_failures));
                if !all_connected {
                    st.auto_connect_failures = st.auto_connect_failures.saturating_add(1);
                }
            }
            drop(st);
            for serial in unwanted {
                let _ = adb.disconnect(&serial);
            }
            if auto_start {
                c.set_camera_on(true);
            }
            if reset_during_attempt {
                c.kick_device_watch();
            }
        });
    }

    fn retry_auto_connect(&self) {
        self.state.lock().unwrap().reset_auto_connect(Instant::now());
        self.kick_device_watch();
    }

    fn adb(&self) -> Result<Adb, String> {
        self.adb.clone().ok_or_else(|| adb_missing_message(platform::OS, None))
    }

    /// Picks the phone to use (`None`: the first ready one, USB first). A Wi-Fi phone is stored
    /// by its id, so the choice holds when its address changes.
    pub fn select_phone(&self, serial: Option<String>) {
        let probed_hw = serial.as_deref().filter(|s| wifi::is_plain(s)).and_then(|s| {
            let cached = self.state.lock().unwrap().plain_hw.get(s).and_then(PlainIdentity::hw).map(str::to_string);
            cached.or_else(|| self.adb.as_ref().and_then(|adb| adb.hw_serial(s, wifi::QUICK_TIMEOUT)))
        });
        let restart = {
            let mut st = self.state.lock().unwrap();
            let (changed, target, expected_hw) = {
                let mut forgotten = self.forgotten.lock().unwrap();
                apply_select_phone(&mut st, &mut forgotten, serial.as_deref(), probed_hw)
            };
            st.reset_auto_connect(Instant::now());
            self.save(&st.settings);
            if let Some(p) = &st.pipeline {
                p.set_preferred(target.clone(), expected_hw);
            }
            self.publish(&mut st);
            // A picked phone the pipeline is on already (found automatically) needs no restart;
            // one it is not on does, even when picked again, so a click brings it back.
            let on_it = target.is_some() && st.status.as_ref().and_then(status_serial) == target.as_deref();
            st.wants_stream() && if target.is_some() { !on_it } else { changed }
        };
        if restart {
            self.restart();
        }
        self.kick_device_watch();
    }

    /// A new QR code for pairing; the phone scans it under Wireless debugging → "Pair device
    /// with QR code". Returns it as SVG.
    pub fn wifi_qr_start(&self) -> String {
        let pairing = QrPairing::new();
        let svg = pairing.svg();
        let id = self.qr_counter.fetch_add(1, Ordering::Relaxed) + 1;
        *self.qr.lock().unwrap() = Some((id, pairing));
        svg
    }

    pub fn wifi_qr_cancel(&self) {
        *self.qr.lock().unwrap() = None;
    }

    /// Waits for the phone to scan the QR code on screen, then pairs and connects. Returns the
    /// phone's serial. Fails with `cancelled` when the code was closed or replaced.
    pub fn wifi_qr_wait(&self) -> Result<String, String> {
        let adb = self.adb()?;
        let (id, pairing) = self.qr.lock().unwrap().clone().ok_or("cancelled")?;
        let current = || self.qr.lock().unwrap().as_ref().is_some_and(|(i, _)| *i == id);
        let until = Instant::now() + QR_WAIT;
        loop {
            if !current() {
                return Err("cancelled".into());
            }
            if Instant::now() > until {
                return Err("qrTimeout".into());
            }
            let found = adb
                .mdns_services()
                .unwrap_or_default()
                .into_iter()
                .find(|s| s.kind == MdnsKind::Pairing && s.name == pairing.name);
            if let Some(service) = found {
                let guid = adb.pair(&service.address, &pairing.password).map_err(|e| e.to_string());
                if current() {
                    *self.qr.lock().unwrap() = None;
                }
                return self.finish_pairing(&adb, guid?, service.ip());
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    /// Pairs with the six-digit code the phone shows under Wireless debugging → "Pair device with
    /// pairing code". Without an address the phone is looked up on the network.
    pub fn wifi_pair_code(&self, code: &str, address: Option<&str>) -> Result<String, String> {
        let adb = self.adb()?;
        let code: String = code.chars().filter(char::is_ascii_digit).collect();
        if code.len() != 6 {
            return Err("badCode".into());
        }
        let address = match address.map(str::trim).filter(|a| !a.is_empty()) {
            Some(a) => a.to_string(),
            None => find_pairing_phone(&adb).ok_or("noPairingPhone")?,
        };
        let (address, guid) =
            self.try_addresses(&adb, &address, MdnsKind::Pairing, |a| adb.pair_within(a, &code, PAIR_TIMEOUT))?;
        let ip = address.rsplit_once(':').map_or(address.as_str(), |(ip, _)| ip).to_string();
        self.finish_pairing(&adb, guid, &ip)
    }

    /// After pairing: connects the phone (adb usually does it by itself once the phone announces
    /// itself on mDNS), remembers it and switches to it.
    /// Fails with `pairedNotFound:<ip>` when the phone does not announce itself for connecting
    /// (a VPN on the phone does that): the window then asks for the port at that IP.
    fn finish_pairing(&self, adb: &Adb, guid: Option<String>, ip: &str) -> Result<String, String> {
        log::info!("paired with {guid:?} at {ip}");
        *self.paired.lock().unwrap() = Some((guid.clone(), ip.to_string()));
        let until = Instant::now() + PAIRED_CONNECT_WAIT;
        let serial = loop {
            let devices = adb.devices().unwrap_or_default();
            let by_mdns = devices.iter().find(|d| d.is_ready() && guid.is_some() && wifi::mdns_name(&d.serial) == guid.as_deref());
            if let Some(d) = by_mdns {
                break d.serial.clone();
            }
            let service = adb.mdns_services().unwrap_or_default().into_iter().find(|s| {
                s.kind == MdnsKind::Connect && guid.as_ref().map_or(s.ip() == ip, |g| &s.name == g)
            });
            if let Some(s) = service
                && adb.connect(&s.address).is_ok()
            {
                break s.address;
            }
            if Instant::now() > until {
                self.retry_auto_connect();
                return Err(format!("pairedNotFound:{ip}"));
            }
            std::thread::sleep(Duration::from_secs(1));
        };
        let id = guid.unwrap_or_else(|| serial.clone());
        self.use_wifi_phone(&serial, &id, WifiConnectInfo::default());
        Ok(serial)
    }

    /// Connects to `ip:port` from the Wireless debugging screen, for networks where phones cannot
    /// be found by name. The phone must have been paired before.
    pub fn wifi_connect(&self, address: &str) -> Result<String, String> {
        let adb = self.adb()?;
        let address = address.trim();
        if !address.contains(':') {
            return Err("badAddress".into());
        }
        let (address, ()) = self
            .try_addresses(&adb, address, MdnsKind::Connect, |a| {
                // A failed connect can leave an `offline` transport behind (an address that
                // answers but is not the phone, e.g. the phone's VPN address); drop it.
                adb.connect_within(a, wifi::QUICK_TIMEOUT).inspect_err(|_| {
                    let _ = adb.disconnect_within(a, wifi::QUICK_TIMEOUT);
                })
            })
            .inspect_err(|_| self.retry_auto_connect())?;
        // A paired phone is remembered by its mDNS name when the network lets us see it, or by
        // the name it was just paired under at this IP (a VPN on the phone hides it from mDNS).
        let paired_name = self
            .paired
            .lock()
            .unwrap()
            .clone()
            .and_then(|(name, ip)| name.filter(|_| address.rsplit_once(':').is_some_and(|(a, _)| a == ip)));
        let id = adb
            .mdns_services()
            .unwrap_or_default()
            .into_iter()
            .find(|s| s.kind == MdnsKind::Connect && s.address == address)
            .map(|s| s.name)
            .or(paired_name)
            .unwrap_or_else(|| address.clone());
        let usb_serial = wifi::is_plain(&id).then(|| adb.hw_serial(&address, wifi::QUICK_TIMEOUT)).flatten();
        let transport_id = wifi::is_plain(&id).then(|| live_transport_id(&adb, &address)).flatten();
        self.use_wifi_phone(&address, &id, WifiConnectInfo { usb_serial, transport_id, ..Default::default() });
        Ok(address)
    }

    /// Runs `attempt` (pair or connect) on the address the user typed; if that fails, on the
    /// same port at other IPs this phone may have (see `other_addresses`). Returns the address
    /// that worked, or the first error.
    fn try_addresses<T>(
        &self,
        adb: &Adb,
        address: &str,
        kind: MdnsKind,
        attempt: impl Fn(&str) -> Result<T, adb::AdbError>,
    ) -> Result<(String, T), String> {
        let first = match attempt(address) {
            Ok(v) => return Ok((address.to_string(), v)),
            Err(e) => e.to_string(),
        };
        for other in self.other_addresses(adb, address, kind) {
            log::info!("{address} failed, trying {other}");
            if let Ok(v) = attempt(&other) {
                return Ok((other, v));
            }
        }
        Err(first)
    }

    /// With a VPN on, the phone shows its VPN address, which the PC cannot reach; the port is
    /// right. IPs worth trying with that port: a phone announcing the same port on the network,
    /// the IP the last phone was paired at, and the Wi-Fi IP of the phone on the cable when it
    /// is plausibly the same phone.
    fn other_addresses(&self, adb: &Adb, address: &str, kind: MdnsKind) -> Vec<String> {
        let port = address.rsplit_once(':').map(|(_, p)| p).unwrap_or_default();
        let mut ips: Vec<String> = adb
            .mdns_services_within(wifi::QUICK_TIMEOUT)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| s.kind == kind && s.address.rsplit_once(':').is_some_and(|(_, p)| p == port))
            .map(|s| s.ip().to_string())
            .collect();
        let paired = self.paired.lock().unwrap().clone();
        if let Some((_, ip)) = &paired {
            ips.push(ip.clone());
        }
        let usb: Vec<String> = {
            let st = self.state.lock().unwrap();
            st.devices.iter().filter(|d| d.is_ready() && !d.is_wifi()).map(|d| d.serial.clone()).collect()
        };
        let usb: Vec<&str> = usb.iter().map(String::as_str).collect();
        let guid = paired.as_ref().and_then(|(g, _)| g.as_deref());
        if let Some(ip) = usb_phone_for(guid, &usb).and_then(|serial| adb.wifi_ip(serial)) {
            ips.push(ip);
        }
        let mut out: Vec<String> = Vec::new();
        for other in ips.iter().filter_map(|ip| with_ip(address, ip)) {
            if !out.contains(&other) {
                out.push(other);
            }
        }
        out
    }

    /// "From cable to Wi-Fi": moves the phone on the cable to plain TCP adb and connects over the
    /// network. Not encrypted; lasts until the phone restarts.
    pub fn wifi_from_cable(&self) -> Result<String, String> {
        let adb = self.adb()?;
        let (serial, name) = {
            let st = self.state.lock().unwrap();
            let d = pick_usb_for_wifi(&st.devices, st.settings.phone.as_deref())?;
            (d.serial.clone(), st.phones.get(&d.serial).and_then(|p| p.name.clone()))
        };
        let address = wifi::switch_from_cable(&adb, &serial).map_err(|e| match e {
            wifi::SwitchError::NoWifi => "phoneNotOnWifi".to_string(),
            e => e.to_string(),
        })?;
        let transport_id = live_transport_id(&adb, &address);
        self.use_wifi_phone(
            &address,
            &address,
            WifiConnectInfo { name, usb_serial: Some(serial), transport_id, from_cable: true },
        );
        Ok(address)
    }

    /// Remembers a phone just connected over Wi-Fi and switches to it when needed.
    fn use_wifi_phone(&self, serial: &str, id: &str, info: WifiConnectInfo) {
        let (auto_start, restart) = {
            let mut st = self.state.lock().unwrap();
            let (pinned, auto_start) = {
                let mut forgotten = self.forgotten.lock().unwrap();
                let was_ready = st.active(&forgotten).is_some_and(Device::is_ready);
                let pinned = apply_wifi_phone(&mut st, &mut forgotten, serial, id, info);
                let auto_start = should_auto_start(was_ready, st.active(&forgotten).filter(|d| d.is_ready()), &st);
                (pinned, auto_start)
            };
            st.reset_auto_connect(Instant::now());
            if pinned && let Some(p) = &st.pipeline {
                let (target, expected_hw) = st.picked_target(&self.forgotten.lock().unwrap());
                p.set_preferred(target, expected_hw);
            }
            self.save(&st.settings);
            self.publish(&mut st);
            (auto_start, st.wants_stream() && st.status.as_ref().and_then(status_serial) != Some(serial))
        };
        if auto_start {
            self.set_camera_on(true);
        } else if restart {
            self.restart();
        }
        self.kick_device_watch();
    }

    /// Forgets a Wi-Fi phone and disconnects it. If the camera was using or waiting for it, the
    /// camera turns off rather than silently switching to another phone. The phone stays paired
    /// with this PC; only the phone can remove that.
    pub fn wifi_forget(&self, id: &str) {
        let (live_tid, live_hw) = if wifi::is_plain(id) {
            let needs_hw = matches!(
                self.state.lock().unwrap().plain_hw.get(id),
                Some(PlainIdentity::Hardware { transport_id: None, .. })
            );
            let live_tid = self.adb.as_ref().and_then(|adb| live_transport_id(adb, id));
            let live_hw = needs_hw
                .then(|| self.adb.as_ref().and_then(|adb| adb.hw_serial(id, wifi::QUICK_TIMEOUT)))
                .flatten();
            (live_tid, live_hw)
        } else {
            (None, None)
        };
        let listed = {
            let _lifecycle = self.lifecycle.lock().unwrap();
            let mut st = self.state.lock().unwrap();
            invalidate_stale_plain_before_forget(&mut st, id, live_tid.as_deref(), live_hw.as_deref());
            let (listed, stop_stream) = {
                let mut forgotten = self.forgotten.lock().unwrap();
                apply_wifi_forget(&mut st, &mut forgotten, id)
            };
            st.reset_auto_connect(Instant::now());
            if stop_stream {
                st.camera_on = false;
                st.standby = false;
                st.notice = None;
                if st.mic_on {
                    self.stop_mic(&mut st, AudioStatus::Off);
                }
            }
            self.save(&st.settings);
            if stop_stream {
                self.rebuild_pipeline(st);
                self.notify_on_demand();
            } else {
                self.publish(&mut st);
            }
            listed
        };
        self.kick_device_watch();
        if let Some(adb) = &self.adb {
            for serial in &listed {
                let _ = adb.disconnect(serial);
            }
        }
    }

    fn fetch_phone(&self, adb: &Adb, serial: &str) {
        let name = adb
            .shell(serial, "echo $(getprop ro.product.manufacturer) $(getprop ro.product.marketname) $(getprop ro.product.model)")
            .ok()
            .map(|s| pretty_name(&s));
        let android = adb.shell(serial, "getprop ro.build.version.release").ok().map(|s| s.trim().to_string());
        let sdk = adb.shell(serial, "getprop ro.build.version.sdk").ok().and_then(|s| s.trim().parse().ok());
        let mut info = PhoneInfo { name, android, sdk, cameras: Vec::new() };
        if let (Ok(file), false) = (&self.server_file, info.too_old()) {
            info.cameras = server::list_cameras(adb, serial, file).map(|out| cameras::parse_camera_list(&out)).unwrap_or_default();
        }
        log::info!(
            "{serial}: {:?}, Android {} (API {}), {} cameras",
            info.name,
            info.android.as_deref().unwrap_or("?"),
            info.sdk.map_or("?".to_string(), |v| v.to_string()),
            info.cameras.len()
        );
        let mut st = self.state.lock().unwrap();
        st.fetching.retain(|s| s != serial);
        // An empty list means the camera service is busy (docs/stage2.md); try again later. A
        // phone too old for camera capture has none for good.
        if !info.cameras.is_empty() || info.too_old() {
            st.phones.insert(serial.to_string(), info);
        }
        self.publish(&mut st);
    }

    /// Reads `ro.serialno` for a ready plain-TCP (`ip:5555`) device so it can be matched safely
    /// against remembered handsets without letting DHCP IP reuse hijack a different phone.
    fn probe_plain_hw(&self, adb: &Adb, serial: &str, transport_id: Option<String>) {
        let hw = adb.hw_serial(serial, wifi::QUICK_TIMEOUT);
        let auto_start = {
            let mut st = self.state.lock().unwrap();
            let auto_start = {
                let forgotten = self.forgotten.lock().unwrap();
                apply_plain_hw_probe(&mut st, &forgotten, serial, hw, transport_id)
            };
            self.follow_picked(&st);
            self.publish(&mut st);
            auto_start
        };
        if auto_start {
            self.set_camera_on(true);
        }
    }
}

fn wait_for_reconcile(rx: &Receiver<DeviceEvent>, devices_cache: &mut Vec<Device>, interval: Duration) -> bool {
    match rx.recv_timeout(interval) {
        Ok(DeviceEvent::Devices(devices)) => *devices_cache = devices,
        Ok(DeviceEvent::Kick) => {}
        Err(RecvTimeoutError::Timeout) => return true,
        Err(RecvTimeoutError::Disconnected) => return false,
    }
    loop {
        match rx.try_recv() {
            Ok(DeviceEvent::Devices(devices)) => *devices_cache = devices,
            Ok(DeviceEvent::Kick) => {}
            Err(TryRecvError::Empty) => return true,
            Err(TryRecvError::Disconnected) => return false,
        }
    }
}

impl State {
    /// Updates the USB maker hint, only while a look is wanted (the setup guide is open in an active
    /// window): otherwise it is left alone and the USB bus is not scanned.
    fn refresh_usb_vendor(&mut self, scan_wanted: bool, devices: &[Device], scan: impl FnOnce() -> Option<UsbPhoneBrand>) {
        if scan_wanted {
            self.usb_vendor = usb_vendor_hint(devices, scan);
        }
    }
}

/// The USB maker hint for the setup wizard: asked for only while no phone is usable, so a phone
/// that works never costs a USB scan.
fn usb_vendor_hint(devices: &[Device], scan: impl FnOnce() -> Option<UsbPhoneBrand>) -> Option<UsbPhoneBrand> {
    if devices.iter().any(Device::is_ready) {
        return None;
    }
    scan()
}

fn auto_connect_delay(failures: u32) -> Duration {
    Duration::from_secs((10 << failures.min(3)).min(60))
}

struct DeviceChanges {
    was_ready: bool,
    was_plain_usb_fallback: bool,
    plain_probes: Vec<(String, Option<String>)>,
}

struct HevcProbe(OnceLock<bool>);

impl HevcProbe {
    fn new() -> Self {
        Self(OnceLock::new())
    }

    fn cached(&self) -> bool {
        self.0.get().copied().unwrap_or(false)
    }

    fn resolve(&self, probe: impl FnOnce() -> bool) -> bool {
        *self.0.get_or_init(probe)
    }
}

fn manual_bitrate(settings: &Settings) -> Option<u32> {
    settings.bitrate_mbps.is_some().then(|| settings.bitrate())
}

fn camera_stream_changed(
    old: &Settings,
    new: &Settings,
    old_mode: Option<CaptureMode>,
    new_mode: Option<CaptureMode>,
) -> bool {
    old.facing != new.facing
        || old.camera_id != new.camera_id
        || old_mode != new_mode
        || old.bitrate() != new.bitrate()
        || old.bitrate_mbps != new.bitrate_mbps
        || old.codec != new.codec
        || (old.vcam_width, old.vcam_height) != (new.vcam_width, new.vcam_height)
        || old.fps != new.fps
}

fn settings_with_patch(
    current: &Settings,
    patch: &serde_json::Map<String, serde_json::Value>,
    bus: &AudioBus,
) -> Result<Settings, String> {
    let mut fields = serde_json::to_value(current).map_err(|e| e.to_string())?;
    for (key, value) in patch {
        fields[key] = value.clone();
    }
    let new = serde_json::from_value::<Settings>(fields).map_err(|e| e.to_string())?.sanitized();
    if new.mic_gain != current.mic_gain {
        bus.set_gain(new.mic_gain);
    }
    Ok(new)
}

/// The real virtual camera behind `run_rebuild`.
struct ControllerRebuild<'a> {
    controller: &'a Controller,
    /// Why the last Windows 11 camera could not be created.
    error: Option<Win11CameraError>,
}

impl<'a> ControllerRebuild<'a> {
    fn new(controller: &'a Controller) -> Self {
        Self { controller, error: None }
    }
}

impl RebuildHost for ControllerRebuild<'_> {
    type Vcam = VirtualCamera;
    fn stop_old(&mut self, old: Option<Pipeline>) -> Option<VirtualCamera> {
        old.and_then(Pipeline::stop)
    }
    fn vcam_dims(&self, vcam: &VirtualCamera) -> (u32, u32) {
        (vcam.width(), vcam.height())
    }
    fn vcam_connected(&self, vcam: &VirtualCamera) -> bool {
        vcam.is_connected()
    }
    fn create_vcam(&mut self, w: u32, h: u32, fps: u32) -> Result<VirtualCamera, String> {
        if vcam::mode() != CameraMode::MediaFoundation {
            return vcam::locate().and_then(|dll| VirtualCamera::create(&dll, w, h)).map_err(|e| e.to_string());
        }
        let created = VirtualCamera::create_mf(w, h, fps);
        // The window shows why the Windows 11 camera is not working.
        self.error = created.as_ref().err().map(win11_error);
        if let Some(win11) = self.controller.state.lock().unwrap().win11.as_mut() {
            win11.error = self.error.clone();
        }
        created.map_err(|e| e.to_string())
    }
    fn is_persistent(&self, vcam: &VirtualCamera) -> bool {
        vcam.persistent()
    }
    fn vcam_advertised_mode(&self, vcam: &VirtualCamera) -> Option<(u32, u32, u32)> {
        vcam.advertised_mode()
    }
    fn retarget(&mut self, vcam: &mut VirtualCamera, w: u32, h: u32, fps: u32) -> Option<(u32, u32)> {
        if !vcam.set_preferred(w, h, fps) {
            return None;
        }
        let dims = (vcam.width(), vcam.height());
        (dims != (w, h)).then_some((w, h))
    }
    fn take_parked(&mut self) -> Option<VirtualCamera> {
        self.controller.state.lock().unwrap().parked_vcam.take()
    }
    fn park(&mut self, vcam: VirtualCamera) {
        vcam.park();
        self.controller.state.lock().unwrap().parked_vcam = Some(vcam);
    }
    fn park_standby(&mut self, vcam: VirtualCamera) {
        vcam.park_standby();
        self.controller.state.lock().unwrap().parked_vcam = Some(vcam);
    }
    fn clear_preview(&mut self) {
        self.controller.preview.set_uncropped(false);
        self.controller.preview_clear();
    }
    fn mark_audio_gap(&mut self) {
        self.controller.audio_bus.mark_gap();
    }
    fn start(&mut self, st: &mut State, vcam: Option<VirtualCamera>, opening_frame: OpeningFrame) {
        self.controller.start_pipeline(st, vcam, opening_frame);
    }
    fn publish(&mut self, st: &mut State) {
        self.controller.publish(st);
    }
}

/// The persistent camera is created once, when the app starts (or the Windows 11 camera is
/// switched on), and parked so apps see it before any phone camera is on.
fn park_new_camera<H: RebuildHost>(host: &mut H, size: (u32, u32), fps: u32) -> Result<(), String> {
    let camera = host.create_vcam(size.0, size.1, fps)?;
    host.park(camera);
    Ok(())
}


struct ReadyVcam<V> {
    vcam: V,
    opening: OpeningFrame,
    size_changed: Option<(u32, u32)>,
}

/// Result of preparing the virtual camera outside `state` (while holding `lifecycle`).
enum PreparedVcam<V> {
    None,
    Standby { size_changed: Option<(u32, u32)> },
    Ready(ReadyVcam<V>),
    Failed(String),
}

fn apply_prepared_vcam<V>(st: &mut State, prepared: PreparedVcam<V>, opening_slate: bool) -> (Option<V>, OpeningFrame) {
    match prepared {
        PreparedVcam::None => (None, OpeningFrame::Black),
        PreparedVcam::Standby { size_changed } => {
            if let Some((width, height)) = size_changed {
                st.notice = Some(Notice::SizeChanged { width, height });
            }
            (None, OpeningFrame::Black)
        }
        PreparedVcam::Ready(ready) => {
            if let Some((width, height)) = ready.size_changed {
                st.notice = Some(Notice::SizeChanged { width, height });
            }
            let opening = if opening_slate { OpeningFrame::Slate } else { ready.opening };
            (Some(ready.vcam), opening)
        }
        PreparedVcam::Failed(message) => {
            log::error!("creating the camera: {message}");
            st.notice = Some(Notice::StartFailed { message });
            st.camera_on = false;
            st.standby = false;
            (None, OpeningFrame::Black)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DemandAction {
    None,
    Wake,
    EnterStandby,
}

/// Pure debounce state machine for on-demand streaming:
/// - A visible Plugcam preview window wakes the stream immediately and keeps it alive.
/// - External camera consumers require `ON_DEMAND_CONNECT_READS` consecutive spaced reads (~200 ms)
///   before waking, filtering short enumeration probes from browsers, Teams, and Discord.
/// - Disconnecting all consumers (or closing/minimizing the preview window) applies
///   `ON_DEMAND_STOP_DELAY` (1 s) before entering standby.
#[derive(Debug, Default)]
struct OnDemandGate {
    connect_reads: u8,
    last_connect_read: Option<Instant>,
    disconnected_since: Option<Instant>,
}

impl OnDemandGate {
    fn reset(&mut self) {
        self.connect_reads = 0;
        self.last_connect_read = None;
        self.disconnected_since = None;
    }

    fn step(&mut self, standby: bool, preview_active: bool, vcam_connected: bool, now: Instant) -> DemandAction {
        if preview_active {
            self.disconnected_since = None;
            self.connect_reads = ON_DEMAND_CONNECT_READS;
            self.last_connect_read = Some(now);
            return if standby { DemandAction::Wake } else { DemandAction::None };
        }
        if vcam_connected {
            self.disconnected_since = None;
            if standby {
                let spaced = self.last_connect_read.is_none_or(|t| now.duration_since(t) >= ON_DEMAND_READ_GAP);
                if spaced {
                    self.connect_reads = self.connect_reads.saturating_add(1);
                    self.last_connect_read = Some(now);
                }
                if self.connect_reads >= ON_DEMAND_CONNECT_READS {
                    return DemandAction::Wake;
                }
            }
            return DemandAction::None;
        }
        self.connect_reads = 0;
        self.last_connect_read = None;
        if standby {
            self.disconnected_since = None;
            return DemandAction::None;
        }
        let since = *self.disconnected_since.get_or_insert(now);
        if now.duration_since(since) >= ON_DEMAND_STOP_DELAY {
            self.disconnected_since = None;
            DemandAction::EnterStandby
        } else {
            DemandAction::None
        }
    }
}

/// The steps of a Windows 11 camera mode change that touch the outside world.
trait SwitchHost {
    /// Turns the camera off if it is on (a persistent camera stays parked); whether it was on.
    fn stop_camera(&mut self) -> bool;
    fn switch_mode(&mut self, use_mf: bool) -> Result<SwitchOutcome, String>;
    /// Drops the camera of the old mode; whether the registry now says Media Foundation.
    fn reload_mode(&mut self) -> bool;
    fn create_parked(&mut self) -> Result<(), Win11CameraError>;
    fn resume_camera(&mut self);
    fn publish(&mut self);
}

fn run_win11_switch<H: SwitchHost>(state: &Mutex<State>, host: &mut H, use_mf: bool) -> Result<(), String> {
    {
        let mut st = state.lock().unwrap();
        match st.win11.as_mut() {
            None => return Err("the Windows 11 camera needs Windows 11".into()),
            Some(win11) if win11.blocked.is_some() => {
                return Err("the Windows 11 camera is not available in this installation".into());
            }
            Some(win11) if win11.switching => return Err("the camera mode is already being changed".into()),
            Some(win11) => (win11.switching, win11.error) = (true, None),
        }
    }
    host.publish();
    let was_on = host.stop_camera();
    let (mut now_on, mut error) = (None, None);
    match host.switch_mode(use_mf) {
        Ok(SwitchOutcome::Switched) => {
            let on = host.reload_mode();
            now_on = Some(on);
            if on {
                error = host.create_parked().err();
            }
        }
        // Declined: nothing changed, so the camera comes back as it was.
        Ok(SwitchOutcome::Cancelled) => {}
        Err(detail) => error = Some(Win11CameraError::SwitchFailed { detail }),
    }
    if let Some(win11) = state.lock().unwrap().win11.as_mut() {
        win11.switching = false;
        win11.error = error;
        win11.on = now_on.unwrap_or(win11.on);
    }
    if was_on {
        host.resume_camera();
    }
    host.publish();
    Ok(())
}

trait RebuildHost {
    type Vcam;
    fn stop_old(&mut self, old: Option<Pipeline>) -> Option<Self::Vcam>;
    fn vcam_dims(&self, vcam: &Self::Vcam) -> (u32, u32);
    fn vcam_connected(&self, vcam: &Self::Vcam) -> bool;
    fn create_vcam(&mut self, width: u32, height: u32, fps: u32) -> Result<Self::Vcam, String>;
    fn clear_preview(&mut self);
    fn mark_audio_gap(&mut self);
    fn start(&mut self, st: &mut State, vcam: Option<Self::Vcam>, opening_frame: OpeningFrame);
    fn publish(&mut self, st: &mut State);

    /// A persistent camera is kept (`park`ed) while the camera is off and kept alive during
    /// mid-call resizes when an app is connected; when idle and the advertised mode differs, it is
    /// recreated so Windows Frame Server caches the new media types immediately.
    fn is_persistent(&self, _vcam: &Self::Vcam) -> bool {
        false
    }
    fn vcam_advertised_mode(&self, _vcam: &Self::Vcam) -> Option<(u32, u32, u32)> {
        None
    }
    fn retarget(&mut self, _vcam: &mut Self::Vcam, _width: u32, _height: u32, _fps: u32) -> Option<(u32, u32)> { None }
    fn take_parked(&mut self) -> Option<Self::Vcam> {
        None
    }
    fn park(&mut self, _vcam: Self::Vcam) {}
    fn park_standby(&mut self, vcam: Self::Vcam) {
        self.park(vcam);
    }
}

fn prepare_vcam<H: RebuildHost>(
    host: &mut H,
    vcam: Option<H::Vcam>,
    target_size: (u32, u32),
    target_fps: u32,
) -> Result<ReadyVcam<H::Vcam>, String> {
    let mut size_changed = None;
    let reused = match vcam {
        Some(mut v) if host.is_persistent(&v) => {
            let target = (target_size.0, target_size.1, target_fps);
            if host.vcam_advertised_mode(&v) == Some(target) || host.vcam_connected(&v) {
                let size_changed = host.retarget(&mut v, target.0, target.1, target.2);
                Some(ReadyVcam { vcam: v, opening: OpeningFrame::KeepLast, size_changed })
            } else {
                drop(v);
                None
            }
        }
        Some(v) if host.vcam_dims(&v) == target_size => {
            Some(ReadyVcam { vcam: v, opening: OpeningFrame::KeepLast, size_changed: None })
        }
        Some(v) => {
            if host.vcam_connected(&v) {
                size_changed = Some(target_size);
            }
            drop(v);
            None
        }
        None => None,
    };
    match reused {
        Some(ready) => Ok(ready),
        None => host.create_vcam(target_size.0, target_size.1, target_fps).map(|vcam| ReadyVcam {
            vcam,
            opening: OpeningFrame::Black,
            size_changed,
        }),
    }
}

fn run_rebuild<H: RebuildHost>(
    state: &Mutex<State>,
    mut st: MutexGuard<'_, State>,
    can_start: bool,
    opening_slate: bool,
    host: &mut H,
) {
    st.generation += 1;
    let old = st.pipeline.take();
    let had_camera = std::mem::take(&mut st.pipeline_camera);
    let camera_on = st.camera_on;
    let standby = st.standby && camera_on && !st.mic_on;
    st.standby = standby;
    let target_size = (st.settings.vcam_width, st.settings.vcam_height);
    let target_fps = st.settings.fps;
    drop(st);

    let mut vcam = host.stop_old(old);
    // `Pipeline::stop` joins its thread before taking the camera back, so it cannot be missing.
    debug_assert!(vcam.is_some() || !had_camera, "a stopped pipeline must give its camera back");
    let wanted = camera_on && can_start;
    if wanted && vcam.is_none() {
        vcam = host.take_parked();
    }
    let prepared = if !wanted {
        if vcam.is_none()
            && let Some(parked) = host.take_parked()
        {
            if host.is_persistent(&parked) {
                vcam = Some(parked);
            } else {
                drop(parked);
            }
        }
        match vcam {
            Some(v) if host.is_persistent(&v) => {
                let target = (target_size.0, target_size.1, target_fps);
                if host.vcam_advertised_mode(&v) != Some(target) && !host.vcam_connected(&v) {
                    drop(v);
                    if let Err(detail) = park_new_camera(host, target_size, target_fps) {
                        log::error!("refreshing the Windows 11 camera: {detail}");
                    }
                } else {
                    host.park(v);
                }
            }
            other => drop(other),
        }
        PreparedVcam::None
    } else if standby {
        match prepare_vcam(host, vcam, target_size, target_fps) {
            Ok(ready) => {
                host.park_standby(ready.vcam);
                PreparedVcam::Standby { size_changed: ready.size_changed }
            }
            Err(message) => PreparedVcam::Failed(message),
        }
    } else {
        match prepare_vcam(host, vcam, target_size, target_fps) {
            Ok(ready) => PreparedVcam::Ready(ready),
            Err(message) => PreparedVcam::Failed(message),
        }
    };

    let mut st = state.lock().unwrap();
    let (vcam, opening_frame) = apply_prepared_vcam(&mut st, prepared, opening_slate);
    if !st.camera_on {
        st.video_paused = false;
    }
    if !st.camera_on || st.standby {
        st.running_camera = None;
        st.zoom = 1.0;
        st.zoom_sent = None;
        st.zoom_range = None;
        host.clear_preview();
    }
    st.torch = false;
    st.fps = 0.0;
    st.bitrate = 0;
    st.lag_ms = None;
    host.mark_audio_gap();
    if st.wants_stream() {
        host.start(&mut st, vcam, opening_frame);
    } else {
        st.status = None;
        st.last_stream_serial = None;
        st.last_stream_hw = None;
    }
    host.publish(&mut st);
}

impl State {
    fn reset_auto_connect(&mut self, now: Instant) {
        self.auto_connect_failures = 0;
        self.next_auto_connect = Some(now);
    }

    fn reconcile_device_list(&mut self, devices: &[Device], forgotten: &Forgotten, now: Instant) -> DeviceChanges {
        let previous = self.active(forgotten);
        let was_ready = previous.is_some_and(Device::is_ready);
        let was_plain_usb_fallback = previous
            .filter(|d| d.is_ready() && !d.is_wifi())
            .is_some_and(|d| is_plain_pick_for_usb(&self.settings, &d.serial));
        self.phones.retain(|serial, _| devices.iter().any(|d| &d.serial == serial && d.is_ready()));
        // Kept while the phone is off the network, so it is known again when it comes back.
        self.wifi_ids.retain(|_, id| self.settings.wifi_phones.iter().any(|p| &p.id == id));
        retain_plain_hw(&mut self.plain_hw, &mut self.plain_switch_grace, devices);
        if devices != self.devices {
            self.reset_auto_connect(now);
            devices.clone_into(&mut self.devices);
        }
        let mut plain_probes = Vec::new();
        for d in &self.devices {
            if d.is_ready()
                && wifi::is_plain(&d.serial)
                && !self.plain_hw.contains_key(&d.serial)
                && !self.probing_plain.contains(&d.serial)
            {
                self.probing_plain.push(d.serial.clone());
                plain_probes.push((d.serial.clone(), d.transport_id.clone()));
            }
        }
        DeviceChanges { was_ready, was_plain_usb_fallback, plain_probes }
    }

    fn wants_stream(&self) -> bool {
        (self.camera_on && !self.standby) || self.mic_on
    }

    /// On-demand standby runs only on platforms that report camera consumers, when opted in, while
    /// the camera is armed and the phone microphone is off.
    fn on_demand_active(&self) -> bool {
        vcam::supports_on_demand() && self.settings.on_demand && self.camera_on && !self.mic_on
    }

    fn has_vcam_consumer(&self) -> bool {
        if self.standby {
            self.parked_vcam.as_ref().is_some_and(VirtualCamera::is_connected)
        } else {
            self.pipeline.as_ref().is_some_and(Pipeline::is_vcam_connected)
        }
    }

    fn camera_pipeline(&self) -> Option<&Pipeline> {
        self.pipeline.as_ref().filter(|_| self.camera_on && !self.standby)
    }

    fn selected_mic(&self) -> Option<&MicDevice> {
        self.settings.mic_device.as_ref()
            .and_then(|id| self.mic_devices.iter().find(|d| &d.id == id))
            .or_else(|| vmic::preferred(&self.mic_devices))
    }

    fn mic_view(&self) -> MicView {
        MicView {
            supported: vmic::supported(),
            status: self.mic_status.clone(),
            device: self.vmic.as_ref().map(VirtualMic::device).or_else(|| self.selected_mic()).cloned(),
            devices: self.mic_devices.clone(),
            backend: self.vmic.as_ref().map(VirtualMic::backend),
            install: self.mic_install.clone(),
        }
    }

    fn plain_guard(&self) -> PlainGuard<'_> {
        PlainGuard {
            hw: &self.plain_hw,
            grace: &self.plain_switch_grace,
            phone_hw: self.settings.phone_hw.as_deref(),
        }
    }

    /// The pipeline target `(serial, expected_hw)` for the picked phone (see `resolve_phone_target`).
    fn picked_target(&self, forgotten: &Forgotten) -> (Option<String>, ExpectedHw) {
        let Some(phone) = self.settings.phone.as_deref() else {
            return (None, ExpectedHw::Any);
        };
        let plain = self.plain_guard();
        let (serial, expected) = resolve_phone_target(
            &self.devices,
            &self.wifi_ids,
            &self.settings.wifi_phones,
            &plain,
            phone,
            |s| !forgotten.contains(s),
        );
        (Some(serial), expected)
    }

    /// The picked phone's serial when it is connected and ready.
    fn picked_ready(&self, forgotten: &Forgotten) -> Option<String> {
        let phone = self.settings.phone.as_deref()?;
        let plain = self.plain_guard();
        find_phone(
            &self.devices,
            &self.wifi_ids,
            &self.settings.wifi_phones,
            &plain,
            phone,
            |s| !forgotten.contains(s),
        )
        .map(|d| d.serial.clone())
    }

    /// The phone the app works with, leaving out forgotten ones.
    fn active(&self, forgotten: &Forgotten) -> Option<&Device> {
        let wanted = |s: &str| !forgotten.contains(s);
        match self.settings.phone.as_deref() {
            Some(phone) => {
                let plain = self.plain_guard();
                match_picked(
                    &self.devices,
                    &self.wifi_ids,
                    &self.settings.wifi_phones,
                    &plain,
                    phone,
                    wanted,
                    false,
                )
            }
            None => {
                let usable = || self.devices.iter().filter(|d| wanted(&d.serial));
                if !adb::usb_choices(usable()).is_empty() {
                    return None;
                }
                adb::choose(usable(), None).or_else(|| usable().next())
            }
        }
    }

    /// Ready USB devices waiting for the user's pick in automatic mode.
    fn usb_choices(&self, forgotten: &Forgotten) -> Vec<&Device> {
        if self.settings.phone.is_some() {
            return Vec::new();
        }
        adb::usb_choices(self.devices.iter().filter(|d| !forgotten.contains(&d.serial)))
    }
}

/// Picks the ready USB device to switch to Wi-Fi: the explicitly picked USB phone if present,
/// else the sole ready USB phone; refuses to guess when two or more USB devices are attached.
fn pick_usb_for_wifi<'a>(devices: &'a [Device], picked: Option<&str>) -> Result<&'a Device, &'static str> {
    let usb: Vec<&Device> = devices.iter().filter(|d| d.is_ready() && !d.is_wifi()).collect();
    let chosen = picked.and_then(|p| usb.iter().copied().find(|d| d.serial == p));
    match (chosen, usb.as_slice()) {
        (Some(d), _) | (None, &[d]) => Ok(d),
        (None, []) => Err("noUsbPhone"),
        (None, _) => Err("pickPhone"),
    }
}

/// Wi-Fi phones the user forgot: by id (saved in the settings) and by the serials they had.
#[derive(Debug, Default)]
struct Forgotten {
    ids: HashSet<String>,
    serials: HashSet<String>,
}

impl Forgotten {
    fn contains(&self, serial: &str) -> bool {
        self.serials.contains(serial)
            || self.ids.contains(serial)
            || wifi::mdns_name(serial).is_some_and(|name| self.ids.contains(name))
    }

    /// Takes back a phone, by id or serial.
    fn remove(&mut self, key: &str) {
        self.ids.remove(key);
        self.serials.remove(key);
        if let Some(name) = wifi::mdns_name(key) {
            self.ids.remove(name);
        }
    }
}

/// Applies an explicit phone pick (`None` = automatic) to `State` and `Forgotten`.
/// Picking a plain-TCP (`ip:5555`) address binds it to its live hardware serial (`probed_hw`, if
/// available), replacing any stale binding from a previous handset that occupied the same IP.
fn apply_select_phone(
    st: &mut State,
    forgotten: &mut Forgotten,
    serial: Option<&str>,
    probed_hw: Option<String>,
) -> (bool, Option<String>, ExpectedHw) {
    let key = serial.map(|s| match st.devices.iter().find(|d| d.serial == s) {
        Some(d) => phone_key(d, &st.wifi_ids),
        None => wifi::mdns_name(s).unwrap_or(s).to_string(),
    });
    let mut picked_hw = None;
    if let Some(k) = key.as_deref()
        && wifi::is_plain(k)
    {
        let actual_hw = probed_hw.or_else(|| st.plain_hw.get(k).and_then(PlainIdentity::hw).map(str::to_string));
        let transport_id = st.devices.iter().find(|d| d.serial == k && d.is_ready()).and_then(|d| d.transport_id.clone());
        st.plain_hw.insert(k.to_string(), PlainIdentity::from_parts(actual_hw.clone(), transport_id));
        if let Some(w) = st.settings.wifi_phones.iter_mut().find(|p| p.id == k)
            && w.usb_serial != actual_hw
        {
            if w.usb_serial.is_some() {
                w.name = None;
            }
            w.usb_serial = actual_hw.clone();
        }
        picked_hw = actual_hw;
    }
    let name = serial.and_then(|s| {
        st.phones
            .get(s)
            .and_then(|p| p.name.clone())
            .or_else(|| {
                key.as_deref()
                    .and_then(|k| st.settings.wifi_phones.iter().find(|p| p.id == k))
                    .and_then(|p| p.name.clone())
            })
            .or_else(|| st.devices.iter().find(|d| d.serial == s).and_then(|d| d.model.clone()))
    });
    if let (Some(key), Some(serial)) = (&key, serial) {
        // Picking a forgotten phone that adb connected by itself takes it back.
        st.settings.forgotten_wifi.retain(|i| i != key);
        forgotten.remove(key);
        forgotten.remove(serial);
    }
    let changed = st.settings.phone != key;
    st.settings.phone = key;
    st.settings.phone_name = if st.settings.phone.is_some() { name } else { None };
    st.settings.phone_hw = if st.settings.phone.is_some() { picked_hw } else { None };
    let (target, expected_hw) = st.picked_target(forgotten);
    (changed, target, expected_hw)
}

/// Applies a newly connected Wi-Fi phone to `State` and `Forgotten`. Returns whether it pinned
/// `settings.phone`. Leaves `st.devices` to the device watcher so the first `was_ready -> ready`
/// auto-start transition is preserved.
fn apply_wifi_phone(
    st: &mut State,
    forgotten: &mut Forgotten,
    serial: &str,
    id: &str,
    info: WifiConnectInfo,
) -> bool {
    let WifiConnectInfo { name, usb_serial, transport_id, from_cable } = info;
    forgotten.remove(serial);
    forgotten.remove(id);
    forgotten.remove(&wifi::mdns_serial(id));
    st.wifi_ids.insert(serial.to_string(), id.to_string());
    if wifi::is_plain(id) {
        if let Some(w) = st.settings.wifi_phones.iter_mut().find(|p| p.id == id)
            && !from_cable
            && w.usb_serial != usb_serial
        {
            // Manual "Connect by address" at an IP previously held by another handset replaces the
            // stale binding and name so the old handset cannot be confused with the new one.
            w.usb_serial = usb_serial.clone();
            w.name = None;
        }
        st.plain_hw.insert(serial.to_string(), PlainIdentity::from_parts(usb_serial.clone(), transport_id));
        if from_cable {
            st.plain_switch_grace.insert(id.to_string(), Instant::now());
        }
    }
    st.settings.remember_wifi_phone(id, name.clone(), usb_serial.clone());
    let pin = should_pin_wifi(&st.settings, from_cable, &st.devices, &st.wifi_ids, |s| !forgotten.contains(s), serial, id);
    if pin {
        let phone_name =
            name.or_else(|| st.settings.wifi_phones.iter().find(|p| p.id == id).and_then(|p| p.name.clone()));
        st.settings.phone = Some(id.to_string());
        st.settings.phone_name = phone_name;
        st.settings.phone_hw = wifi::is_plain(id).then_some(usb_serial).flatten();
    }
    pin
}

/// Reads the live ADB `transport_id` for a ready device serial.
fn live_transport_id(adb: &Adb, serial: &str) -> Option<String> {
    adb.devices()
        .ok()
        .and_then(|list| list.into_iter().find(|d| d.serial == serial && d.is_ready()).and_then(|d| d.transport_id))
}

/// Delay before retrying a failed `getprop ro.serialno` probe on a live plain-TCP transport.
const PLAIN_PROBE_RETRY: Duration = Duration::from_secs(10);

/// Retains cached plain-TCP identities only while the exact same live ADB transport remains ready
/// (or while a newly switched "From cable" address is within its short grace window). Evicts
/// `Unknown` entries after `PLAIN_PROBE_RETRY` so a transient shell timeout does not strand a phone.
fn retain_plain_hw(
    plain_hw: &mut HashMap<String, PlainIdentity>,
    plain_switch_grace: &mut HashMap<String, Instant>,
    devices: &[Device],
) {
    plain_switch_grace.retain(|_, at| at.elapsed() < PLAIN_SWITCH_GRACE);
    plain_hw.retain(|serial, id| match devices.iter().find(|d| &d.serial == serial && d.is_ready()) {
        Some(d) => {
            if let PlainIdentity::Unknown { probed_at, .. } = id
                && probed_at.elapsed() >= PLAIN_PROBE_RETRY
            {
                return false;
            }
            if let PlainIdentity::Hardware { transport_id, .. } = id
                && transport_id.is_none()
                && d.transport_id.is_some()
            {
                if plain_switch_grace.contains_key(serial) {
                    *transport_id = d.transport_id.clone();
                    return true;
                }
                return false;
            }
            id.matches_live(d)
        }
        None => plain_switch_grace.contains_key(serial),
    });
}

/// Records a completed plain-TCP hardware-serial probe and returns whether verifying this phone
/// made the active phone transition from not-ready to ready for auto-start.
/// Never overwrites an already-recorded `last_stream_hw` or touches it during `Reconnecting` /
/// `WaitingForDevice`, so discovering a replacement handset at a reused IP cannot erase the
/// identity of the previous streaming session.
fn apply_plain_hw_probe(
    st: &mut State,
    forgotten: &Forgotten,
    serial: &str,
    hw: Option<String>,
    transport_id: Option<String>,
) -> bool {
    st.probing_plain.retain(|s| s != serial);
    let Some(live) = st.devices.iter().find(|d| d.serial == serial && d.is_ready()) else {
        return false;
    };
    if transport_id.is_some() && live.transport_id != transport_id {
        return false;
    }
    let was_ready = st.active(forgotten).is_some_and(Device::is_ready);
    let identity = match hw.clone() {
        Some(hw) => PlainIdentity::Hardware { hw, transport_id },
        None => PlainIdentity::Unknown { transport_id, probed_at: Instant::now() },
    };
    st.plain_hw.insert(serial.to_string(), identity);
    let actively_on_serial = matches!(
        st.status.as_ref(),
        Some(Status::Connecting { serial: s } | Status::Streaming { serial: s, .. } | Status::Listening { serial: s, .. } | Status::NoPicture { serial: s })
            if s == serial
    );
    if actively_on_serial && st.last_stream_serial.as_deref() == Some(serial) && st.last_stream_hw.is_none() {
        st.last_stream_hw = hw;
    }
    let now_ready = st.active(forgotten).filter(|d| d.is_ready()).cloned();
    should_auto_start(was_ready, now_ready.as_ref(), st)
}

/// Expected hardware serial (`ro.serialno`) for a plain-TCP (`ip:5555`) id, if remembered.
fn expected_plain_hw<'a>(id: &str, wifi_phones: &'a [WifiPhone], phone_hw: Option<&'a str>) -> Option<&'a str> {
    wifi_phones
        .iter()
        .find(|p| p.id == id)
        .and_then(|p| p.usb_serial.as_deref())
        .or(phone_hw)
}

/// Whether the currently connected plain-TCP (`ip:5555`) device at `id` is verified to be the
/// expected handset (`Hardware { hw }` matching `expected_hw`, or an explicit in-session
/// transport-bound pick when `ro.serialno` was unavailable). Never trusts an unverified IP after
/// disconnect or restart.
fn plain_verified(id: &str, expected_hw: Option<&str>, plain_hw: &HashMap<String, PlainIdentity>) -> bool {
    match (expected_hw, plain_hw.get(id)) {
        (Some(expected), Some(PlainIdentity::Hardware { hw, .. })) => hw == expected,
        (None, Some(PlainIdentity::SessionOnly(_))) => true,
        _ => false,
    }
}

/// Whether a remembered Wi-Fi entry is an unverified plain-TCP (`ip:5555`) record whose live
/// transport has not been confirmed to be the same handset.
fn is_unverified_plain(phone: &WifiPhone, plain_hw: &HashMap<String, PlainIdentity>) -> bool {
    wifi::is_plain(&phone.id) && !plain_verified(&phone.id, phone.usb_serial.as_deref(), plain_hw)
}

/// Keeps the names of remembered Wi-Fi phones and the picked phone up to date once fetched.
/// Skips unverified plain-TCP entries so another handset reusing that IP cannot overwrite A's name.
fn sync_phone_names(st: &mut State, forgotten: &Forgotten) -> bool {
    let mut changed = false;
    for d in st.devices.iter().filter(|d| d.is_ready()) {
        let (Some(id), Some(name)) = (wifi_id_of(st, d), st.phones.get(&d.serial).and_then(|p| p.name.clone())) else {
            continue;
        };
        if let Some(p) = st
            .settings
            .wifi_phones
            .iter_mut()
            .find(|p| p.id == id && !is_unverified_plain(p, &st.plain_hw) && p.name.as_ref() != Some(&name))
        {
            p.name = Some(name);
            changed = true;
        }
    }
    if st.settings.phone.is_some() {
        let active_name = st
            .active(forgotten)
            .filter(|d| d.is_ready())
            .and_then(|d| st.phones.get(&d.serial).and_then(|p| p.name.clone()).or_else(|| d.model.clone()));
        if let Some(name) = active_name
            && st.settings.phone_name.as_ref() != Some(&name)
        {
            st.settings.phone_name = Some(name);
            changed = true;
        }
    }
    changed
}

/// Invalidates cached `plain_hw` right before Forget if ADB's live transport at `id` no longer
/// matches what the watcher last verified, so a replacement handset that took over the IP between
/// polls is neither disconnected nor marked forgotten.
fn invalidate_stale_plain_before_forget(
    st: &mut State,
    id: &str,
    live_tid: Option<&str>,
    live_hw: Option<&str>,
) {
    if !wifi::is_plain(id) {
        return;
    }
    let stale = match st.plain_hw.get(id) {
        Some(PlainIdentity::Hardware { transport_id: Some(tid), .. } | PlainIdentity::SessionOnly(tid)) => {
            live_tid != Some(tid.as_str())
        }
        Some(PlainIdentity::Hardware { hw, transport_id: None }) => live_hw != Some(hw.as_str()),
        _ => false,
    };
    if stale {
        st.plain_hw.remove(id);
    }
}

/// Applies "Forget" for a remembered Wi-Fi phone `id`. Returns `(serials_to_disconnect, stop_stream)`.
/// When `id` is an unverified plain-TCP record (`ip:5555`), only the saved record (and pick, if
/// it pointed to it) is removed — a different handset that may now occupy that IP is neither
/// disconnected, marked forgotten, nor interrupted. A repeated Forget once a plain-TCP record is
/// already gone is a no-op so it cannot disconnect a replacement handset at that IP.
fn apply_wifi_forget(st: &mut State, forgotten: &mut Forgotten, id: &str) -> (Vec<String>, bool) {
    let remembered = st.settings.wifi_phones.iter().find(|p| p.id == id);
    if wifi::is_plain(id) && remembered.is_none() {
        return (Vec::new(), false);
    }
    let unverified_plain = remembered.is_some_and(|p| is_unverified_plain(p, &st.plain_hw));
    if unverified_plain {
        let phone_usb = st.settings.wifi_phones.iter().find(|p| p.id == id).and_then(|p| p.usb_serial.clone());
        st.settings.wifi_phones.retain(|p| p.id != id);
        st.plain_switch_grace.remove(id);
        let serials: HashSet<String> = [id.to_string()].into();
        let picked = clear_forgotten_pick(&mut st.settings, &serials);
        let same_last_stream = match (&phone_usb, &st.last_stream_hw) {
            (Some(expected), Some(actual)) => expected == actual,
            (None, _) => !st.devices.iter().any(|d| d.serial == id && d.is_ready()),
            _ => false,
        };
        let armed = st.camera_on || st.mic_on;
        let stop_stream = if same_last_stream {
            should_stop_on_forget(armed, picked, st.status.as_ref(), st.last_stream_serial.as_deref(), &serials)
        } else {
            armed && picked
        };
        return (Vec::new(), stop_stream);
    }

    // Every serial it may have now or after coming back.
    let mut serials: HashSet<String> =
        st.devices.iter().filter(|d| wifi_id_of(st, d).as_deref() == Some(id)).map(|d| d.serial.clone()).collect();
    serials.extend(st.wifi_ids.iter().filter(|(_, i)| *i == id).map(|(s, _)| s.clone()));
    serials.insert(id.to_string());
    serials.insert(wifi::mdns_serial(id));
    st.wifi_ids.retain(|_, i| i != id);
    st.plain_hw.retain(|s, _| !matches_forgotten(s, &serials));
    st.plain_switch_grace.retain(|s, _| !matches_forgotten(s, &serials));
    st.settings.forget_wifi_phone(id);
    let picked = clear_forgotten_pick(&mut st.settings, &serials);
    let stop_stream = should_stop_on_forget(st.camera_on || st.mic_on, picked, st.status.as_ref(), st.last_stream_serial.as_deref(), &serials);
    let listed: Vec<String> = st.devices.iter().filter(|d| serials.contains(&d.serial)).map(|d| d.serial.clone()).collect();
    forgotten.ids.insert(id.to_string());
    forgotten.serials.extend(serials);
    (listed, stop_stream)
}

/// Whether the watcher observed a `not ready -> ready` transition that should auto-start.
fn should_auto_start(was_ready: bool, now_ready: Option<&Device>, st: &State) -> bool {
    !was_ready && now_ready.is_some() && st.settings.auto_start_camera && !st.camera_on
}

/// Whether connecting a Wi-Fi phone should pin `settings.phone` to it.
/// Pairing a lone phone while in automatic mode stays automatic (even if the same handset is also
/// attached by USB); pin when switching from cable (USB may be momentarily absent during `adb tcpip`
/// restart), when a phone is already picked, another handset is attached, or more than one Wi-Fi
/// phone is remembered.
fn should_pin_wifi(
    settings: &Settings,
    from_cable: bool,
    devices: &[Device],
    wifi_ids: &HashMap<String, String>,
    wanted: impl Fn(&str) -> bool,
    new_serial: &str,
    new_id: &str,
) -> bool {
    if from_cable || settings.phone.is_some() || settings.wifi_phones.len() > 1 {
        return true;
    }
    let key = canonical_pick_key(new_id);
    devices.iter().any(|d| {
        wanted(&d.serial)
            && d.serial != new_serial
            && wifi_id(d, wifi_ids).as_deref() != Some(key)
            && !same_physical_phone(d, new_id, key, wifi_ids, &settings.wifi_phones)
    })
}

/// Canonical pick key: normalizes legacy mDNS serials (including ADB's ` (2)` duplicate suffix)
/// to the bare mDNS name, leaving USB serials and plain-TCP addresses unchanged.
fn canonical_pick_key(phone: &str) -> &str {
    if let Some(name) = wifi::mdns_name(phone) {
        return name;
    }
    if phone.starts_with("adb-") {
        return wifi::strip_mdns_duplicate(phone);
    }
    phone
}

/// Whether `picked` (`settings.phone`) resolves to remembered Wi-Fi phone `wifi_id`.
fn matches_wifi_pick(picked: Option<&str>, wifi_id: &str) -> bool {
    picked.is_some_and(|p| canonical_pick_key(p) == wifi_id)
}

/// Whether `s` (a device serial, saved `settings.phone`, or `last_stream_serial`) matches a
/// forgotten Wi-Fi phone, including legacy mDNS serials with ADB's ` (2)` duplicate suffix.
fn matches_forgotten(s: &str, serials: &HashSet<String>) -> bool {
    serials.contains(s) || serials.contains(canonical_pick_key(s))
}

/// Clears `settings.phone` (and `phone_name`/`phone_hw`) if it refers to one of `serials`.
fn clear_forgotten_pick(settings: &mut Settings, serials: &HashSet<String>) -> bool {
    if settings.phone.as_deref().is_some_and(|s| matches_forgotten(s, serials)) {
        settings.phone = None;
        settings.phone_name = None;
        settings.phone_hw = None;
        true
    } else {
        false
    }
}

/// Whether forgetting a Wi-Fi phone should stop capture: true if capture is requested and Plugcam
/// either picked that phone, is currently using it, or was waiting for it after its reconnect
/// attempts expired (including mDNS duplicate-name suffixes like ` (2)`).
fn should_stop_on_forget(
    wants_stream: bool,
    picked: bool,
    status: Option<&Status>,
    last_stream_serial: Option<&str>,
    serials: &HashSet<String>,
) -> bool {
    if !wants_stream {
        return false;
    }
    let in_use = status.and_then(status_serial).or(last_stream_serial).is_some_and(|s| matches_forgotten(s, serials));
    picked || in_use
}

/// Whether the running pipeline is on a different serial than the picked phone's current best
/// transport (for example, streaming over Wi-Fi after the picked USB cable came back).
/// Never restarts a live stream onto an unencrypted `ip:5555` address, which another handset
/// could reuse after DHCP reassignment; switching to plain TCP happens only via explicit action.
fn should_restart_for_picked_transport(picked_ready: Option<&str>, status: Option<&Status>) -> bool {
    match (picked_ready, status.and_then(status_serial)) {
        (Some(target), Some(live)) => live != target && !wifi::is_plain(target),
        _ => false,
    }
}

/// Whether `settings.phone` is a temporary plain-TCP (`ip:5555`) pick saved for this USB serial.
fn is_plain_pick_for_usb(settings: &Settings, usb_serial: &str) -> bool {
    settings.phone.as_deref().is_some_and(|p| {
        wifi::is_plain(p) && expected_plain_hw(p, &settings.wifi_phones, settings.phone_hw.as_deref()) == Some(usb_serial)
    })
}

/// Once a temporary plain-TCP phone has fallen back to its own USB cable, promote `settings.phone`
/// back to the verified USB serial and drop any switch grace so a different handset later reusing
/// that IP address can never hijack it.
fn promote_plain_pick_to_usb(st: &mut State, usb_serial: &str) -> bool {
    if !is_plain_pick_for_usb(&st.settings, usb_serial) {
        return false;
    }
    if let Some(old) = st.settings.phone.replace(usb_serial.to_string()) {
        st.plain_switch_grace.remove(&old);
    }
    st.settings.phone_hw = None;
    true
}

/// The remembered Wi-Fi phone a device is, by its mDNS name or the address we connected to.
fn wifi_id(d: &Device, wifi_ids: &HashMap<String, String>) -> Option<String> {
    if !d.is_wifi() {
        return None;
    }
    let id = wifi::mdns_name(&d.serial).map(str::to_string).or_else(|| wifi_ids.get(&d.serial).cloned());
    Some(id.unwrap_or_else(|| d.serial.clone()))
}

fn wifi_id_of(st: &State, d: &Device) -> Option<String> {
    wifi_id(d, &st.wifi_ids)
}

/// What `settings.phone` stores for a device: a Wi-Fi phone's id, a USB phone's serial.
fn phone_key(d: &Device, wifi_ids: &HashMap<String, String>) -> String {
    wifi_id(d, wifi_ids).unwrap_or_else(|| d.serial.clone())
}

/// Whether `d` is the same physical phone as `phone` on the other transport (USB ↔ Wi-Fi):
/// - A Wi-Fi pick (`adb-<usb>-…` or a `WifiPhone` saved with `usb_serial`) matches that USB serial.
/// - A USB pick matches a Wi-Fi device only via its mDNS name (`adb-<usb>-…`), never by a bare
///   IP address, which DHCP can later hand to a different handset.
fn same_physical_phone(
    d: &Device,
    phone: &str,
    key: &str,
    wifi_ids: &HashMap<String, String>,
    wifi_phones: &[WifiPhone],
) -> bool {
    let pick_is_wifi = wifi::is_wifi_id(phone);
    if pick_is_wifi && !d.is_wifi() {
        usb_phone_for(Some(key), &[d.serial.as_str()]).is_some()
            || wifi_phones.iter().any(|p| p.id == key && p.usb_serial.as_deref() == Some(d.serial.as_str()))
    } else if !pick_is_wifi && d.is_wifi() {
        wifi_id(d, wifi_ids).is_some_and(|id| usb_phone_for(Some(&id), &[phone]).is_some())
    } else {
        false
    }
}

/// Grace window after an explicit "From cable to Wi-Fi" switch so a stale USB-only device poll
/// cannot overwrite the pipeline's preference back to USB before the new Wi-Fi serial appears.
const PLAIN_SWITCH_GRACE: Duration = Duration::from_secs(5);

/// Finds the device a `settings.phone` value refers to: first an exact match on the picked
/// transport, then the same physical phone on the other transport (USB ↔ Wi-Fi).
/// - For a plain-TCP (`ip:5555`) pick, an exact match requires live hardware-serial verification
///   (`plain_verified`); otherwise only the phone's verified USB serial is matched.
/// - During the short `PLAIN_SWITCH_GRACE` after "From cable to Wi-Fi", USB fallback is paused
///   so a stale USB-only poll cannot bounce the switch back to cable.
///
/// When `ready_only` is false, falls back to listed-but-not-ready matches (`unauthorized`,
/// `no permissions`, `offline`) so the window can explain what to do.
fn match_picked<'a>(
    devices: &'a [Device],
    wifi_ids: &HashMap<String, String>,
    wifi_phones: &[WifiPhone],
    plain: &PlainGuard<'_>,
    phone: &str,
    wanted: impl Fn(&str) -> bool,
    ready_only: bool,
) -> Option<&'a Device> {
    let key = canonical_pick_key(phone);
    let expected_hw = expected_plain_hw(key, wifi_phones, plain.phone_hw);
    let is_plain_pick = wifi::is_plain(key);
    let exact = |d: &&Device| {
        let id_ok = d.serial == phone || wifi_id(d, wifi_ids).as_deref() == Some(key);
        if !id_ok {
            return false;
        }
        !is_plain_pick || plain.hw.get(key).is_none_or(|id| id.matches_live(d))
    };
    let same = |d: &&Device| {
        same_physical_phone(d, phone, key, wifi_ids, wifi_phones)
            || (is_plain_pick && !d.is_wifi() && expected_hw == Some(d.serial.as_str()))
    };
    let usable: Vec<&Device> = devices.iter().filter(|d| wanted(&d.serial)).collect();

    let allow_exact = !is_plain_pick || plain_verified(key, expected_hw, plain.hw);
    let allow_same = !(is_plain_pick && plain.grace.get(key).is_some_and(|at| at.elapsed() < PLAIN_SWITCH_GRACE));

    let find_in = |require_ready: bool| {
        let ok = |d: &&Device| !require_ready || d.is_ready();
        (allow_exact.then(|| usable.iter().copied().find(|d| ok(d) && exact(d))).flatten())
            .or_else(|| allow_same.then(|| usable.iter().copied().find(|d| ok(d) && same(d))).flatten())
    };
    find_in(true).or_else(|| (!ready_only).then(|| find_in(false)).flatten())
}

/// The ready device a `settings.phone` value means now. Older settings may hold an mDNS serial
/// instead of the id.
fn find_phone<'a>(
    devices: &'a [Device],
    wifi_ids: &HashMap<String, String>,
    wifi_phones: &[WifiPhone],
    plain: &PlainGuard<'_>,
    phone: &str,
    wanted: impl Fn(&str) -> bool,
) -> Option<&'a Device> {
    match_picked(devices, wifi_ids, wifi_phones, plain, phone, wanted, true)
}

/// The pipeline target `(serial, expected_hw)` for `settings.phone`:
/// - Ready match (exact verified transport or same physical phone on the other transport), paired
///   with `ExpectedHw::Exact` when targeting plain TCP with a known hardware serial.
/// - Otherwise, what the pipeline should wait for: for plain TCP outside the short switch grace,
///   either the verified USB serial (when known) or `ExpectedHw::Unverified` (never letting an
///   unverified bare IP stream another handset).
fn resolve_phone_target(
    devices: &[Device],
    wifi_ids: &HashMap<String, String>,
    wifi_phones: &[WifiPhone],
    plain: &PlainGuard<'_>,
    phone: &str,
    wanted: impl Fn(&str) -> bool,
) -> (String, ExpectedHw) {
    let key = canonical_pick_key(phone);
    let expected_hw = expected_plain_hw(key, wifi_phones, plain.phone_hw);
    if let Some(d) = find_phone(devices, wifi_ids, wifi_phones, plain, phone, wanted) {
        let guard = if wifi::is_plain(&d.serial) {
            match (expected_hw, plain.hw.get(key)) {
                (Some(hw), _) => ExpectedHw::Exact(hw.to_string()),
                (None, Some(PlainIdentity::SessionOnly(tid))) => ExpectedHw::Transport(tid.clone()),
                _ => ExpectedHw::Unverified,
            }
        } else {
            ExpectedHw::Any
        };
        return (d.serial.clone(), guard);
    }
    if wifi::is_plain(key) {
        if plain.grace.get(key).is_some_and(|at| at.elapsed() < PLAIN_SWITCH_GRACE) {
            let guard = expected_hw.map_or(ExpectedHw::Any, |hw| ExpectedHw::Exact(hw.to_string()));
            return (phone.to_string(), guard);
        }
        return match expected_hw {
            Some(usb) => (usb.to_string(), ExpectedHw::Any),
            None => (phone.to_string(), ExpectedHw::Unverified),
        };
    }
    let serial = if wifi::mdns_name(phone).is_none() && phone.starts_with("adb-") && !phone.contains(':') {
        wifi::mdns_serial(phone)
    } else {
        phone.to_string()
    };
    (serial, ExpectedHw::Any)
}

/// Updates `last_stream_serial` and `last_stream_hw` from a pipeline status event.
/// Preserves the confirmed plain-TCP hardware serial across `Reconnecting` retries (never reading
/// a newly discovered handset B from `plain_hw` while retrying A), while replacing it when a new
/// `Connecting` / `Streaming` session actually starts.
fn record_stream_status(st: &mut State, status: &Status) {
    let Some(serial) = status_serial(status) else { return };
    let same_serial = st.last_stream_serial.as_deref() == Some(serial);
    st.last_stream_serial = Some(serial.to_string());
    if !wifi::is_plain(serial) {
        st.last_stream_hw = None;
        return;
    }
    if matches!(status, Status::Reconnecting { .. }) {
        if !same_serial {
            st.last_stream_hw = None;
        }
        return;
    }
    st.last_stream_hw = st.plain_hw.get(serial).and_then(PlainIdentity::hw).map(str::to_string);
}

#[derive(Debug, PartialEq, Eq)]
enum StatusReaction {
    None,
    LensHidden,
    StopCamera,
}

fn react_to_status(st: &mut State, status: &Status) -> StatusReaction {
    match status {
        Status::NoPicture { serial } => {
            let model = st.devices.iter().find(|d| &d.serial == serial).and_then(|d| d.model.clone());
            if let (Some(model), Some(id)) = (model, st.running_camera.clone()) {
                log::warn!("camera {id} on {model} sends no picture, hiding it");
                st.settings.mark_broken(&model, &id);
                st.settings.camera_id = None;
                st.notice = Some(Notice::LensHidden { id });
                return StatusReaction::LensHidden;
            }
            StatusReaction::None
        }
        Status::EncoderFailed { serial } => {
            log::warn!("video encoder failed on {serial}, stopping camera without hiding lens");
            StatusReaction::StopCamera
        }
        _ => StatusReaction::None,
    }
}

/// The phone a pipeline status is about.
fn status_serial(status: &Status) -> Option<&str> {
    match status {
        Status::Connecting { serial }
        | Status::Streaming { serial, .. }
        | Status::Listening { serial, .. }
        | Status::Reconnecting { serial, .. }
        | Status::NoPicture { serial }
        | Status::EncoderFailed { serial } => Some(serial),
        Status::WaitingForDevice | Status::Error { .. } | Status::Stopped => None,
    }
}

fn connected_serial(st: &State, phone: &WifiPhone) -> Option<String> {
    // Do not attribute an unverified plain-TCP address to another handset that may now sit at
    // that IP (otherwise UI actions would label B with A's name).
    if is_unverified_plain(phone, &st.plain_hw) {
        return None;
    }
    st.devices
        .iter()
        .find(|d| d.is_ready() && wifi_id_of(st, d).as_deref() == Some(phone.id.as_str()))
        .map(|d| d.serial.clone())
}

/// Lenses of the active phone, without the ones that turned out broken.
fn usable_cameras<'a>(st: &'a State, forgotten: &Forgotten) -> Vec<&'a CameraInfo> {
    active_cameras(st, forgotten, false)
}

fn hidden_cameras(st: &State, forgotten: &Forgotten) -> Vec<String> {
    active_cameras(st, forgotten, true).into_iter().map(|c| c.id.clone()).collect()
}

/// Lenses of the active phone that are hidden (`broken`) or are not.
fn active_cameras<'a>(st: &'a State, forgotten: &Forgotten, broken: bool) -> Vec<&'a CameraInfo> {
    let Some(device) = st.active(forgotten) else { return Vec::new() };
    let model = device.model.as_deref().unwrap_or_default();
    st.phones
        .get(&device.serial)
        .map(|p| p.cameras.iter().filter(|c| st.settings.is_broken(model, &c.id) == broken).collect())
        .unwrap_or_default()
}

fn capture_mode(settings: &Settings, cam: &CameraInfo) -> Option<CaptureMode> {
    cameras::capture_mode(cam, settings.capture_target(), settings.fps, settings.allow_high_speed)
}

fn tier_options(aspect: OutputAspect, cam: Option<&CameraInfo>) -> Vec<TierOption> {
    let mut tiers = TIERS.map(|tier| TierOption {
        tier,
        size: aspect.vcam_size(tier),
        available: cam.is_none_or(|c| cameras::tier_available(c, aspect.capture_size(tier))),
    });
    if !tiers.iter().any(|option| option.available) {
        tiers[0].available = true;
    }
    tiers.to_vec()
}

fn aspect_options(tier: u32) -> Vec<AspectOption> {
    OUTPUT_ASPECTS.map(|aspect| AspectOption { aspect, size: aspect.vcam_size(tier) }).to_vec()
}

fn selected_camera<'a>(settings: &Settings, usable: &[&'a CameraInfo]) -> Option<&'a CameraInfo> {
    let of_facing = |c: &&&CameraInfo| c.facing == settings.facing;
    settings
        .camera_id
        .as_ref()
        .and_then(|id| usable.iter().filter(of_facing).find(|c| &c.id == id))
        .or_else(|| usable.iter().find(of_facing))
        .copied()
}

/// Connects a remembered Wi-Fi phone if it is on the network. Returns its serial.
fn connect_known(adb: &Adb, id: &str, services: &[MdnsService]) -> Option<String> {
    let address = if id.contains(':') {
        id
    } else {
        &services.iter().find(|s| s.kind == MdnsKind::Connect && s.name == id)?.address
    };
    adb.connect(address).ok().map(|()| address.to_string())
}

fn record_auto_connections(st: &mut State, forgotten: &Forgotten, connected: Vec<(String, String)>) -> (Vec<String>, bool) {
    let was_ready = st.active(forgotten).is_some_and(Device::is_ready);
    let mut unwanted = Vec::new();
    for (serial, id) in connected {
        if st.settings.wifi_phones.iter().any(|p| p.id == id) {
            log::info!("connected {id} over Wi-Fi as {serial}");
            st.wifi_ids.insert(serial, id);
        } else if !wifi::is_plain(&id) || forgotten.contains(&serial) {
            unwanted.push(serial); // forgotten while it was being connected
        }
    }
    // The tracker can see the IP transport before adb connect returns its remembered identity.
    let auto_start = should_auto_start(was_ready, st.active(forgotten).filter(|d| d.is_ready()), st);
    (unwanted, auto_start)
}

/// The address of the phone showing "Pair device with pairing code", if exactly one does.
fn find_pairing_phone(adb: &Adb) -> Option<String> {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let phones: Vec<String> = adb
            .mdns_services()
            .unwrap_or_default()
            .into_iter()
            .filter(|s| s.kind == MdnsKind::Pairing && !s.name.starts_with(QR_NAME_PREFIX))
            .map(|s| s.address)
            .collect();
        if phones.len() == 1 {
            return phones.into_iter().next();
        }
        if Instant::now() > until {
            return None;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// `address` with its IP replaced by `ip`, keeping the port; `None` when there is no port or
/// the IP is the same.
fn with_ip(address: &str, ip: &str) -> Option<String> {
    let (host, port) = address.rsplit_once(':')?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let valid = !ip.is_empty() && !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit());
    (valid && host != ip).then(|| format!("{ip}:{port}"))
}

/// The phone on the cable that is the one paired over Wi-Fi: the one named in its mDNS name
/// (`adb-<serial>-…`), or without a name, the only phone on the cable.
fn usb_phone_for<'a>(mdns_name: Option<&str>, usb: &[&'a str]) -> Option<&'a str> {
    match mdns_name {
        Some(name) => {
            let rest = name.strip_prefix("adb-")?;
            usb.iter().copied().find(|s| rest.strip_prefix(s).is_some_and(|r| r.starts_with('-')))
        }
        None => (usb.len() == 1).then(|| usb[0]),
    }
}

/// `OnePlus  PHK110` → `OnePlus PHK110`; drops the model when the marketing name has it.
fn pretty_name(raw: &str) -> String {
    let mut words: Vec<&str> = Vec::new();
    for w in raw.split_whitespace() {
        if !words.iter().any(|x| x.eq_ignore_ascii_case(w)) {
            words.push(w);
        }
    }
    words.join(" ")
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::audio::MicLevel;
    use crate::scrcpy::server::MicSource;
    use serde_json::{Value, json, to_value};

    fn assert_wire(value: impl Serialize, expected: Value) {
        assert_eq!(to_value(value).unwrap(), expected);
    }

    #[test]
    fn microphone_snapshot_and_ipc_types_match_the_frontend() {
        for (value, name) in [
            (MicSource::Auto, "auto"),
            (MicSource::Mic, "mic"),
            (MicSource::VoiceRecognition, "voice-recognition"),
            (MicSource::Unprocessed, "unprocessed"),
        ] {
            assert_wire(value, json!(name));
        }
        for (value, name) in [
            (CableKind::VbCable, "vbCable"),
            (CableKind::Voicemeeter, "voicemeeter"),
            (CableKind::SteamStreaming, "steamStreaming"),
            (CableKind::Other, "other"),
            (CableKind::Plugcam, "plugcam"),
        ] {
            assert_wire(value, json!(name));
        }
        for (value, name) in [(Backend::Wasapi, "wasapi"), (Backend::PipeWire, "pipeWire"), (Backend::PulseModule, "pulseModule")] {
            assert_wire(value, json!(name));
        }
        for (value, name) in [
            (InstallOutcome::Installed, "installed"),
            (InstallOutcome::RebootRequired, "rebootRequired"),
            (InstallOutcome::Cancelled, "cancelled"),
            (InstallOutcome::NotNeeded, "notNeeded"),
        ] {
            assert_wire(value, json!(name));
        }
        for (value, wire) in [
            (AudioStatus::Off, json!({"kind": "off"})),
            (AudioStatus::Starting, json!({"kind": "starting"})),
            (AudioStatus::Live, json!({"kind": "live"})),
            (AudioStatus::Silent, json!({"kind": "silent"})),
            (AudioStatus::Unsupported, json!({"kind": "unsupported"})),
            (AudioStatus::Failed { message: "capture".into() }, json!({"kind": "failed", "message": "capture"})),
            (AudioStatus::Reconnecting, json!({"kind": "reconnecting"})),
            (AudioStatus::DeviceLost { name: "Cable".into() }, json!({"kind": "deviceLost", "name": "Cable"})),
            (AudioStatus::CableBusy { app: "OBS".into() }, json!({"kind": "cableBusy", "app": "OBS"})),
        ] {
            assert_wire(value, wire);
        }
        for (value, wire) in [
            (MicInstall::Idle, json!({"kind": "idle"})),
            (MicInstall::Installing, json!({"kind": "installing"})),
            (MicInstall::RebootRequired, json!({"kind": "rebootRequired"})),
            (MicInstall::Failed { message: "installer".into() }, json!({"kind": "failed", "message": "installer"})),
        ] {
            assert_wire(value, wire);
        }
        let cable = MicDevice { id: "cable".into(), name: "CABLE Input".into(), app_name: "CABLE Output".into(), kind: CableKind::VbCable };
        let cable_json = json!({"id": "cable", "name": "CABLE Input", "appName": "CABLE Output", "kind": "vbCable"});
        assert_wire(&cable, cable_json.clone());
        assert_wire(
            MicView {
                supported: true,
                status: AudioStatus::Live,
                device: Some(cable.clone()),
                devices: vec![cable],
                backend: Some(Backend::Wasapi),
                install: MicInstall::Idle,
            },
            json!({
                "supported": true,
                "status": {"kind": "live"},
                "device": cable_json,
                "devices": [cable_json],
                "backend": "wasapi",
                "install": {"kind": "idle"}
            }),
        );
        assert_wire(MicLevel { rms: 0.125, peak: 0.5, hot: true }, json!({"rms": 0.125, "peak": 0.5, "hot": true}));
        assert_wire(
            Status::Listening { serial: "usb1".into(), device: "Test phone".into() },
            json!({"kind": "listening", "serial": "usb1", "device": "Test phone"}),
        );
        let mut snapshot = empty_snapshot();
        assert_eq!(
            to_value(&snapshot).unwrap()["mic"],
            json!({
                "supported": vmic::supported(),
                "status": {"kind": "off"},
                "device": null,
                "devices": [],
                "backend": null,
                "install": {"kind": "idle"}
            }),
        );
        snapshot.mic_on = true;
        snapshot.mic.status = AudioStatus::Live;
        assert_eq!(to_value(&snapshot).unwrap()["micOn"], true);
        assert_eq!(to_value(&snapshot).unwrap()["mic"]["status"], json!({"kind": "live"}));
        snapshot.mic_on = false;
        snapshot.mic.install = MicInstall::RebootRequired;
        for (status, wire) in [
            (AudioStatus::CableBusy { app: "OBS".into() }, json!({"kind": "cableBusy", "app": "OBS"})),
            (AudioStatus::DeviceLost { name: "Cable".into() }, json!({"kind": "deviceLost", "name": "Cable"})),
        ] {
            snapshot.mic.status = status;
            let wire_snapshot = to_value(&snapshot).unwrap();
            assert_eq!(wire_snapshot["micOn"], false);
            assert_eq!(wire_snapshot["mic"]["status"], wire);
            assert_eq!(wire_snapshot["mic"]["install"], json!({"kind": "rebootRequired"}));
        }
    }

    #[test]
    fn settings_patch_clamps_gain_and_updates_the_running_audio_bus() {
        let bus = AudioBus::new(MeterSlot::new());
        let settings = Settings::default();
        let pcm: Vec<u8> = (0..480).flat_map(|i| {
            let sample: i16 = if i % 48 < 24 { 512 } else { -512 };
            sample.to_le_bytes().repeat(2)
        }).collect();
        let pull = || {
            let mut out = [0.0_f32; 480];
            for block in 0..15 {
                bus.push_stereo_s16(&pcm, block * 10_000);
                bus.pull_mono_f32(&mut out, 0, 0.0);
            }
            out.iter().map(|sample| sample.abs()).fold(0.0, f32::max)
        };
        let before = pull();
        let patch = json!({"micGain": 500});
        let new = settings_with_patch(&settings, patch.as_object().unwrap(), &bus).unwrap();
        assert_eq!(new.mic_gain, 200);
        assert!(before > 0.0);
        assert!(pull() > before * 2.0);
    }

    fn device(serial: &str, state: &str) -> Device {
        Device { serial: serial.into(), state: state.into(), model: Some("M".into()), transport_id: None }
    }

    pub(in crate::app) fn empty_snapshot() -> Snapshot {
        Snapshot {
            settings: Settings::default(),
            camera_on: false,
            standby: false,
            on_demand_supported: vcam::supports_on_demand(),
            video_paused: false,
            preview_generation: 0,
            mic_on: false,
            mic: test_state(Settings::default()).mic_view(),
            status: None,
            device: None,
            cameras: Vec::new(),
            hidden_cameras: Vec::new(),
            selected_camera: None,
            output_aspect: OutputAspect::Wide,
            tiers: tier_options(OutputAspect::Wide, None),
            aspects: aspect_options(1080),
            upscaled: false,
            fps_options: Vec::new(),
            capture: None,
            high_speed_offered: false,
            hevc: true,
            torch: false,
            fps: 0.0,
            bitrate: 0,
            lag_ms: None,
            devices: Vec::new(),
            usb_choices: Vec::new(),
            wifi_phones: Vec::new(),
            picked_wifi: false,
            zoom: 1.0,
            zoom_range: None,
            problem: None,
            notice: None,
            os: platform::OS,
            usb_vendor: None,
            portable: portable::is_portable(),
            camera_missing: false,
            win11_camera: None,
            mica: false,
            language: "en".into(),
            system_language: "en".into(),
        }
    }

    #[test]
    fn hevc_probe_stays_lazy_until_window_requests_state() {
        let probe = HevcProbe::new();
        let mut calls = 0;
        assert!(!probe.cached());
        assert_eq!(calls, 0);
        assert!(probe.resolve(|| {
            calls += 1;
            true
        }));
        assert!(probe.cached());
        assert!(probe.resolve(|| {
            calls += 1;
            false
        }));
        assert_eq!(calls, 1);
    }

    #[test]
    fn toggling_auto_and_equal_manual_bitrate_restarts_camera() {
        let auto = Settings { bitrate_mbps: None, ..Settings::default() };
        let manual = Settings { bitrate_mbps: Some(12), ..Settings::default() };
        assert_eq!(auto.bitrate(), manual.bitrate());
        assert_eq!(manual_bitrate(&auto), None);
        assert_eq!(manual_bitrate(&manual), Some(manual.bitrate()));
        assert!(camera_stream_changed(&auto, &manual, None, None));
        assert!(camera_stream_changed(&manual, &auto, None, None));
        assert!(!camera_stream_changed(&auto, &auto, None, None));
        let h265 = Settings { codec: Codec::H265, ..auto.clone() };
        assert!(camera_stream_changed(&auto, &h265, None, None));
    }

    #[test]
    fn snapshot_tells_the_window_the_os() {
        let json = serde_json::to_value(empty_snapshot()).unwrap();
        let expected = if cfg!(target_os = "linux") { "linux" } else { "windows" };
        assert_eq!(json["os"], expected);
        assert_eq!(json["cameraMissing"], false);
        assert_eq!(json["portable"], portable::is_portable());
    }

    #[test]
    fn usb_vendor_is_only_scanned_while_no_phone_works() {
        let found = || Some(UsbPhoneBrand::Samsung);
        assert_eq!(usb_vendor_hint(&[], found), Some(UsbPhoneBrand::Samsung));
        assert_eq!(usb_vendor_hint(&[device("R58M1", "unauthorized")], found), Some(UsbPhoneBrand::Samsung));
        assert_eq!(usb_vendor_hint(&[device("R58M1", "device")], || panic!("a working phone needs no scan")), None);
        assert_eq!(to_value(empty_snapshot()).unwrap().get("usbVendor"), Some(&Value::Null));
    }

    #[test]
    fn usb_vendor_updates_without_adb_and_only_while_scanning_is_wanted() {
        // No adb: the device list is always empty, so only the wish to look decides.
        let mut st = test_state(Settings::default());
        st.refresh_usb_vendor(true, &[], || Some(UsbPhoneBrand::Xiaomi));
        assert_eq!(st.usb_vendor, Some(UsbPhoneBrand::Xiaomi));
        st.refresh_usb_vendor(true, &[], || None);
        assert_eq!(st.usb_vendor, None);

        st.usb_vendor = Some(UsbPhoneBrand::Google);
        st.refresh_usb_vendor(false, &[], || panic!("nothing wanted, so no scan of the USB bus"));
        assert_eq!(st.usb_vendor, Some(UsbPhoneBrand::Google));
    }

    #[test]
    fn usb_scan_needs_the_wizard_open_not_just_the_window() {
        let gate = WizardGate::default();
        // Main or settings screen in an open window: no scan.
        assert!(!gate.scan_wanted(true));
        // The guide opens: the first call asks for an immediate look, a repeat does not.
        assert!(gate.set(true));
        assert!(!gate.set(true));
        assert!(gate.scan_wanted(true));
        // Minimized or in the tray while the guide is open: no scan.
        assert!(!gate.scan_wanted(false));
        // Done or Skip with the window still open: scanning stops.
        assert!(!gate.set(false));
        assert!(!gate.scan_wanted(true));
        // Reopening asks for a look again.
        assert!(gate.set(true));
    }

    #[test]
    fn snapshot_lag_is_serialized_and_part_of_equality() {
        let snapshot = empty_snapshot();
        assert_eq!(to_value(&snapshot).unwrap().get("lagMs"), Some(&Value::Null));
        let mut changed = snapshot.clone();
        changed.lag_ms = Some(120);
        assert_ne!(snapshot, changed);
        assert_eq!(serde_json::to_value(changed).unwrap()["lagMs"], 120);
    }

    #[test]
    fn tier_picker_keeps_the_smallest_tier_for_a_low_resolution_lens() {
        let lenses = cameras::parse_camera_list("--camera-id=0 (back, 640x480)\n- 640x480\n");
        let tiers = tier_options(OutputAspect::Portrait, Some(&lenses[0]));
        assert_eq!(
            tiers.iter().map(|o| (o.tier, o.size, o.available)).collect::<Vec<_>>(),
            [
                (720, (720, 1280), true),
                (1080, (1080, 1920), false),
                (1440, (1440, 2560), false),
                (2160, (2160, 3840), false),
            ]
        );
        assert!(tier_options(OutputAspect::Portrait, None).iter().all(|o| o.available));
    }

    #[test]
    fn output_picker_and_size_notice_use_the_window_wire_format() {
        let mut snap = empty_snapshot();
        snap.notice = Some(Notice::SizeChanged { width: 1080, height: 1920 });
        let json = serde_json::to_value(snap).unwrap();
        assert_eq!(json["outputAspect"], "16:9");
        assert_eq!(json["tiers"][0], serde_json::json!({"tier": 720, "size": [1280, 720], "available": true}));
        assert_eq!(
            json["aspects"],
            serde_json::json!([
                {"aspect": "16:9", "size": [1920, 1080]},
                {"aspect": "4:3", "size": [1440, 1080]},
                {"aspect": "1:1", "size": [1080, 1080]},
                {"aspect": "9:16", "size": [1080, 1920]},
            ])
        );
        assert_eq!(json["upscaled"], false);
        assert_eq!(json["notice"], serde_json::json!({"kind": "sizeChanged", "width": 1080, "height": 1920}));
    }

    #[test]
    fn adb_missing_on_windows_includes_the_bundled_dir_when_available() {
        assert_eq!(adb_missing_message(Os::Windows, None), "adb.exe not found");
        assert_eq!(
            adb_missing_message(Os::Windows, Some(Path::new("resources"))),
            "adb.exe not found in resources"
        );
    }

    #[test]
    fn adb_missing_on_linux_gives_package_install_guidance() {
        for dir in [None, Some(Path::new("resources"))] {
            assert_eq!(
                adb_missing_message(Os::Linux, dir),
                "adb not found (install adb on Debian/Ubuntu or android-tools on Fedora/Arch)"
            );
        }
    }

    #[test]
    fn phone_without_permissions_is_listed_but_never_used() {
        let forgotten = Forgotten::default();
        let denied = device("ABC123", "no permissions (missing udev rules? user is in the plugdev group)");
        assert!(denied.lacks_permissions() && !denied.is_ready());
        // Alone, it is the one the window explains (state kept as adb printed it).
        let mut st = test_state(Settings::default());
        st.devices = vec![denied.clone()];
        let shown = st.active(&forgotten).unwrap();
        assert_eq!(shown.serial, "ABC123");
        assert!(shown.state.starts_with("no permissions"));
        // In automatic mode, a ready phone wins over it.
        st.devices = vec![denied.clone(), device("usb1", "device")];
        assert_eq!(st.active(&forgotten).unwrap().serial, "usb1");
        // When explicitly picked, the window keeps showing its permissions hint and never streams
        // another phone instead.
        st.settings.phone = Some("ABC123".into());
        let picked = st.active(&forgotten).unwrap();
        assert_eq!(picked.serial, "ABC123");
        assert!(picked.lacks_permissions());
        assert!(adb::choose(&st.devices, st.picked_target(&forgotten).0.as_deref()).is_none());
        // The picked phone is not "ready" while it has no permissions, so nothing starts on it.
        assert!(st.picked_ready(&forgotten).is_none());
    }

    #[test]
    fn active_device_keeps_the_picked_phone() {
        let forgotten = Forgotten::default();
        let list = vec![device("1.2.3.4:5555", "device"), device("abc", "unauthorized"), device("usb1", "device")];
        let mut st = test_state(Settings::default());
        st.devices = list;
        assert_eq!(st.active(&forgotten).unwrap().serial, "usb1");
        st.settings.phone = Some("1.2.3.4:5555".into());
        st.settings.phone_hw = Some("HW_WIFI".into());
        st.plain_hw.insert(
            "1.2.3.4:5555".into(),
            PlainIdentity::Hardware { hw: "HW_WIFI".into(), transport_id: None },
        );
        assert_eq!(st.active(&forgotten).unwrap().serial, "1.2.3.4:5555");
        // Without matching live hardware identity, an unverified plain-TCP pick is not active.
        st.plain_hw.clear();
        assert!(st.active(&forgotten).is_none());
        // A picked phone that is gone does not hand the app to another phone.
        st.settings.phone = Some("gone".into());
        st.settings.phone_hw = None;
        assert!(st.active(&forgotten).is_none());
        st.devices = vec![device("abc", "unauthorized")];
        st.settings.phone = None;
        assert_eq!(st.active(&forgotten).unwrap().serial, "abc");
        st.settings.phone = Some("abc".into());
        assert_eq!(st.active(&forgotten).unwrap().state, "unauthorized");
        st.devices.clear();
        st.settings.phone = None;
        assert!(st.active(&forgotten).is_none());
    }

    #[test]
    fn active_waits_for_pick_when_multiple_usb_devices_are_ready_in_auto_mode() {
        let forgotten = Forgotten::default();
        let mut st = test_state(Settings::default());
        // Two ready USB devices (+ unauthorized USB + Wi-Fi) in auto mode: active is None, usb_choices has the 2 ready USB ones.
        st.devices = vec![
            device("1.2.3.4:5555", "device"),
            device("usb1", "device"),
            device("unauth", "unauthorized"),
            device("quest3", "device"),
        ];
        assert!(st.active(&forgotten).is_none());
        let choices: Vec<&str> = st.usb_choices(&forgotten).into_iter().map(|d| d.serial.as_str()).collect();
        assert_eq!(choices, vec!["usb1", "quest3"]);

        // Explicit pick selects that phone and clears usb_choices.
        st.settings.phone = Some("quest3".into());
        assert_eq!(st.active(&forgotten).unwrap().serial, "quest3");
        assert!(st.usb_choices(&forgotten).is_empty());

        // Single ready USB + Wi-Fi in auto mode: USB is active and usb_choices is empty.
        st.settings.phone = None;
        st.devices = vec![device("1.2.3.4:5555", "device"), device("usb1", "device")];
        assert_eq!(st.active(&forgotten).unwrap().serial, "usb1");
        assert!(st.usb_choices(&forgotten).is_empty());

        // Snapshot serializes usbChoices in camelCase.
        let json = serde_json::to_value(empty_snapshot()).unwrap();
        assert_eq!(json["usbChoices"], serde_json::json!([]));
    }

    #[test]
    fn pick_usb_for_wifi_refuses_to_guess_with_multiple_usb_devices() {
        let wifi_only = vec![device("1.2.3.4:5555", "device"), device("unauth", "unauthorized")];
        assert_eq!(pick_usb_for_wifi(&wifi_only, None), Err("noUsbPhone"));

        let one_usb = vec![device("1.2.3.4:5555", "device"), device("usb1", "device")];
        assert_eq!(pick_usb_for_wifi(&one_usb, None).unwrap().serial, "usb1");
        assert_eq!(pick_usb_for_wifi(&one_usb, Some("1.2.3.4:5555")).unwrap().serial, "usb1");

        let two_usb = vec![device("usb1", "device"), device("quest3", "device")];
        assert_eq!(pick_usb_for_wifi(&two_usb, None), Err("pickPhone"));
        assert_eq!(pick_usb_for_wifi(&two_usb, Some("1.2.3.4:5555")), Err("pickPhone"));
        assert_eq!(pick_usb_for_wifi(&two_usb, Some("quest3")).unwrap().serial, "quest3");
    }

    #[test]
    fn forgotten_phones_are_never_active() {
        let mut forgotten = Forgotten { ids: ["adb-1-x".to_string()].into(), serials: ["10.0.0.2:4000".to_string()].into() };
        let mut st = test_state(Settings::default());
        st.devices = vec![device("adb-1-x._adb-tls-connect._tcp", "device"), device("10.0.0.2:4000", "device")];
        assert!(st.active(&forgotten).is_none());
        st.devices = vec![device("adb-1-x._adb-tls-connect._tcp", "device"), device("10.0.0.3:5555", "device")];
        // The picked one is forgotten: the other phone is not taken instead.
        st.settings.phone = Some("adb-1-x._adb-tls-connect._tcp".into());
        assert!(st.active(&forgotten).is_none());
        forgotten.remove("adb-1-x._adb-tls-connect._tcp");
        assert!(!forgotten.contains("adb-1-x._adb-tls-connect._tcp") && forgotten.contains("10.0.0.2:4000"));
    }

    fn empty_plain<'a>(hw: &'a HashMap<String, PlainIdentity>, grace: &'a HashMap<String, Instant>) -> PlainGuard<'a> {
        PlainGuard { hw, grace, phone_hw: None }
    }

    #[test]
    fn picked_wifi_phone_follows_its_address() {
        let all = |_: &str| true;
        let mut ids = HashMap::new();
        let hw = HashMap::new();
        let grace = HashMap::new();
        let plain = empty_plain(&hw, &grace);
        let usb = device("usb1", "device");
        let mdns = device("adb-1-x._adb-tls-connect._tcp", "device");
        let by_address = device("10.0.0.2:4001", "device");
        // Stored by id, found under whichever serial it has now.
        assert_eq!(phone_key(&mdns, &ids), "adb-1-x");
        assert_eq!(phone_key(&usb, &ids), "usb1");
        assert_eq!(resolve_phone_target(&[usb.clone(), mdns.clone()], &ids, &[], &plain, "adb-1-x", all).0, mdns.serial);
        ids.insert(by_address.serial.clone(), "adb-1-x".to_string());
        assert_eq!(phone_key(&by_address, &ids), "adb-1-x");
        assert_eq!(resolve_phone_target(&[usb.clone(), by_address.clone()], &ids, &[], &plain, "adb-1-x", all).0, "10.0.0.2:4001");
        // Older settings stored the mDNS serial.
        assert_eq!(resolve_phone_target(std::slice::from_ref(&by_address), &ids, &[], &plain, &mdns.serial, all).0, "10.0.0.2:4001");
        // Not connected (and USB is a different handset): waits for the picked phone.
        let only_usb = std::slice::from_ref(&usb);
        assert_eq!(resolve_phone_target(only_usb, &ids, &[], &plain, "adb-1-x", all).0, mdns.serial);
        assert!(find_phone(only_usb, &ids, &[], &plain, "adb-1-x", all).is_none());
        // Older unverified plain-TCP pick with no saved hardware serial stays Unverified.
        assert_eq!(
            resolve_phone_target(&[], &ids, &[], &plain, "10.0.0.9:5555", all),
            ("10.0.0.9:5555".into(), ExpectedHw::Unverified)
        );
        assert_eq!(resolve_phone_target(only_usb, &ids, &[], &plain, "usb1", all).0, "usb1");
        assert!(find_phone(&[device("usb1", "offline")], &ids, &[], &plain, "usb1", all).is_none());
    }

    #[test]
    fn picked_phone_matches_same_handset_across_usb_and_wifi() {
        let all = |_: &str| true;
        let ids = HashMap::new();
        let hw = HashMap::new();
        let grace = HashMap::new();
        let plain = empty_plain(&hw, &grace);
        let mine_usb = device("834ee2d7", "device");
        let other_usb = device("R58N1234", "device");
        let mine_mdns = device("adb-834ee2d7-nJE3Xk._adb-tls-connect._tcp", "device");
        let mine_tcpip = WifiPhone { id: "192.168.1.20:5555".into(), name: Some("OnePlus".into()), usb_serial: Some("834ee2d7".into()) };

        // Paired Wi-Fi phone plugged in by USB: recognized as the same phone.
        let list = [other_usb.clone(), mine_usb.clone()];
        assert_eq!(find_phone(&list, &ids, &[], &plain, "adb-834ee2d7-nJE3Xk", all).unwrap().serial, "834ee2d7");
        // Another handset is never taken.
        assert!(find_phone(std::slice::from_ref(&other_usb), &ids, &[], &plain, "adb-834ee2d7-nJE3Xk", all).is_none());

        // "From cable to Wi-Fi" phone restarted and plugged back in by USB: recognized via usb_serial.
        let saved = [mine_tcpip.clone()];
        assert_eq!(find_phone(&list, &ids, &saved, &plain, "192.168.1.20:5555", all).unwrap().serial, "834ee2d7");
        assert!(find_phone(std::slice::from_ref(&other_usb), &ids, &saved, &plain, "192.168.1.20:5555", all).is_none());

        // When both transports of the same phone are ready, the picked transport wins.
        let both = [mine_usb.clone(), mine_mdns.clone()];
        assert_eq!(find_phone(&both, &ids, &[], &plain, "adb-834ee2d7-nJE3Xk", all).unwrap().serial, mine_mdns.serial);
        assert_eq!(find_phone(&both, &ids, &[], &plain, "834ee2d7", all).unwrap().serial, "834ee2d7");

        // USB pick unplugged while the same phone is on Wi-Fi: follows mDNS, unless forgotten,
        // and never trusts a bare IP address (which another handset could reuse).
        assert_eq!(
            find_phone(std::slice::from_ref(&mine_mdns), &ids, &[], &plain, "834ee2d7", all).unwrap().serial,
            mine_mdns.serial
        );
        assert!(find_phone(&[mine_mdns], &ids, &[], &plain, "834ee2d7", |s| !s.contains("adb-834ee2d7")).is_none());
        let reused_ip = device("192.168.1.20:5555", "device");
        assert!(find_phone(&[reused_ip], &ids, &saved, &plain, "834ee2d7", all).is_none());
    }

    #[test]
    fn transport_restore_restarts_live_stream() {
        let wifi = Status::Streaming {
            serial: "adb-834ee2d7-nJE3Xk._adb-tls-connect._tcp".into(),
            device: "OnePlus".into(),
            width: 1920,
            height: 1080,
        };
        let usb = Status::Streaming {
            serial: "834ee2d7".into(),
            device: "OnePlus".into(),
            width: 1920,
            height: 1080,
        };
        assert!(should_restart_for_picked_transport(Some("834ee2d7"), Some(&wifi)));
        // Returning mDNS Wi-Fi for the same handset moves a live USB stream back to Wi-Fi.
        assert!(should_restart_for_picked_transport(Some("adb-834ee2d7-nJE3Xk._adb-tls-connect._tcp"), Some(&usb)));
        // A bare plain-TCP address (which another handset could reuse) never hijacks a live USB stream.
        assert!(!should_restart_for_picked_transport(Some("192.168.1.20:5555"), Some(&usb)));
        assert!(!should_restart_for_picked_transport(Some("adb-834ee2d7-nJE3Xk._adb-tls-connect._tcp"), Some(&wifi)));
        assert!(!should_restart_for_picked_transport(Some("834ee2d7"), Some(&Status::WaitingForDevice)));
        assert!(!should_restart_for_picked_transport(None, Some(&wifi)));
    }

    fn test_state(settings: Settings) -> State {
        State {
            settings,
            camera_on: false,
            standby: false,
            video_paused: false,
            mic_on: false,
            vmic: None,
            mic_devices: Vec::new(),
            mic_status: AudioStatus::Off,
            mic_install: MicInstall::Idle,
            last_vmic_error: None,
            pipeline: None,
            generation: 0,
            running_camera: None,
            status: None,
            last_stream_serial: None,
            last_stream_hw: None,
            devices: Vec::new(),
            phones: HashMap::new(),
            fetching: Vec::new(),
            torch: false,
            fps: 0.0,
            bitrate: 0,
            lag_ms: None,
            plain_hw: HashMap::new(),
            probing_plain: Vec::new(),
            plain_switch_grace: HashMap::new(),
            wifi_ids: HashMap::new(),
            next_auto_connect: None,
            auto_connect_failures: 0,
            auto_connecting: false,
            zoom: 1.0,
            zoom_sent: None,
            zoom_range: None,
            problem: None,
            camera_missing: false,
            win11: None,
            parked_vcam: None,
            pipeline_camera: false,
            usb_vendor: None,
            notice: None,
            last_sent: None,
        }
    }

    #[test]
    fn wifi_auto_connect_backoff_resets_when_the_device_list_changes() {
        let delays = [0, 1, 2, 3, 4, u32::MAX].map(|failures| auto_connect_delay(failures).as_secs());
        assert_eq!(delays, [10, 20, 40, 60, 60, 60]);

        let (tx, rx) = mpsc::channel();
        let mut st = test_state(Settings::default());
        let mut cache = vec![device("usb1", "offline")];
        st.devices.clone_from(&cache);
        let now = Instant::now();
        let next = now + Duration::from_secs(60);
        st.next_auto_connect = Some(next);
        st.auto_connect_failures = 5;
        st.reconcile_device_list(&cache, &Forgotten::default(), now);
        assert_eq!(st.next_auto_connect, Some(next));
        assert_eq!(st.auto_connect_failures, 5);

        tx.send(DeviceEvent::Devices(vec![])).unwrap();
        tx.send(DeviceEvent::Kick).unwrap();
        tx.send(DeviceEvent::Devices(vec![device("usb1", "device")])).unwrap();
        assert!(wait_for_reconcile(&rx, &mut cache, Duration::ZERO));
        assert_eq!(cache, vec![device("usb1", "device")]);
        st.reconcile_device_list(&cache, &Forgotten::default(), now);
        assert_eq!(st.next_auto_connect, Some(now));
        assert_eq!(st.auto_connect_failures, 0);
    }

    #[test]
    fn reconcile_timeout_retries_an_unknown_plain_identity_without_a_device_event() {
        let (_tx, rx) = mpsc::channel();
        let mut st = test_state(Settings::default());
        let serial = "192.168.1.20:5555";
        let mut phone = device(serial, "device");
        phone.transport_id = Some("7".into());
        let mut cache = vec![phone];
        st.devices.clone_from(&cache);
        let now = Instant::now();
        st.plain_hw.insert(serial.into(), PlainIdentity::Unknown {
            probed_at: now - Duration::from_secs(11),
            transport_id: Some("7".into()),
        });

        assert!(wait_for_reconcile(&rx, &mut cache, Duration::ZERO));
        let changes = st.reconcile_device_list(&cache, &Forgotten::default(), now);
        assert!(!st.plain_hw.contains_key(serial));
        assert_eq!(st.probing_plain, vec![serial]);
        assert_eq!(changes.plain_probes, vec![(serial.into(), Some("7".into()))]);
    }

    #[test]
    fn plain_wifi_fallback_promotes_pick_to_usb_against_reused_ip() {
        let all = |_: &str| true;
        let ids = HashMap::new();
        let empty_hw = HashMap::new();
        let empty_grace = HashMap::new();
        let unverified = empty_plain(&empty_hw, &empty_grace);
        let mut settings = Settings::default();
        settings.remember_wifi_phone("192.168.1.20:5555", Some("OnePlus".into()), Some("834ee2d7".into()));
        settings.phone = Some("192.168.1.20:5555".into());
        settings.phone_hw = Some("834ee2d7".into());

        // Startup snapshot with BOTH phone B at the old plain-TCP address and phone A on its
        // verified USB serial: before the address is verified via ro.serialno, A's USB wins.
        let usb_a = device("834ee2d7", "device");
        let usb_a_unauth = device("834ee2d7", "unauthorized");
        let plain_ip = Device { transport_id: Some("7".into()), ..device("192.168.1.20:5555", "device") };
        assert_eq!(
            find_phone(&[plain_ip.clone(), usb_a.clone()], &ids, &settings.wifi_phones, &unverified, "192.168.1.20:5555", all)
                .unwrap()
                .serial,
            "834ee2d7"
        );
        // B-only or B + unauthorized A when B reports a different hardware serial (or is unprobed):
        // neither the UI nor the stream pipeline accepts B at the reused IP.
        let hw_id = |hw: &str, tid: Option<&str>| PlainIdentity::Hardware {
            hw: hw.into(),
            transport_id: tid.map(str::to_string),
        };
        let b_hw: HashMap<String, PlainIdentity> = [("192.168.1.20:5555".into(), hw_id("PIXEL8", Some("8")))].into();
        let guard_b = empty_plain(&b_hw, &empty_grace);
        let b_only = [plain_ip.clone()];
        let b_and_unauth_a = [plain_ip.clone(), usb_a_unauth];
        for guard in [&unverified, &guard_b] {
            assert!(find_phone(&b_only, &ids, &settings.wifi_phones, guard, "192.168.1.20:5555", all).is_none());
            assert!(match_picked(&b_only, &ids, &settings.wifi_phones, guard, "192.168.1.20:5555", all, false).is_none());
            let (target_b, _) = resolve_phone_target(&b_only, &ids, &settings.wifi_phones, guard, "192.168.1.20:5555", all);
            assert_eq!(target_b, "834ee2d7");
            assert!(adb::choose(&b_only, Some(&target_b)).is_none());

            assert!(find_phone(&b_and_unauth_a, &ids, &settings.wifi_phones, guard, "192.168.1.20:5555", all).is_none());
            assert_eq!(
                match_picked(&b_and_unauth_a, &ids, &settings.wifi_phones, guard, "192.168.1.20:5555", all, false)
                    .unwrap()
                    .serial,
                "834ee2d7"
            );
            let (target_unauth, _) =
                resolve_phone_target(&b_and_unauth_a, &ids, &settings.wifi_phones, guard, "192.168.1.20:5555", all);
            assert_eq!(target_unauth, "834ee2d7");
            assert!(adb::choose(&b_and_unauth_a, Some(&target_unauth)).is_none());
        }

        // Older save without usb_serial after restart: unverified plain-TCP is refused both in UI
        // and in pipeline target (`ExpectedHw::Unverified`) so B cannot hijack it.
        let mut legacy = Settings::default();
        legacy.remember_wifi_phone("192.168.1.20:5555", Some("OldPhone".into()), None);
        legacy.phone = Some("192.168.1.20:5555".into());
        assert!(find_phone(&b_only, &ids, &legacy.wifi_phones, &guard_b, "192.168.1.20:5555", all).is_none());
        assert_eq!(
            resolve_phone_target(&b_only, &ids, &legacy.wifi_phones, &guard_b, "192.168.1.20:5555", all),
            ("192.168.1.20:5555".into(), ExpectedHw::Unverified)
        );

        // Explicit "From cable to Wi-Fi" switch -> stale USB-only poll: during the 5 s switch
        // grace, resolve_phone_target targets the new Wi-Fi address with Exact(A) and find_phone
        // does NOT fall back to USB, so the live stream stays on Wi-Fi.
        let a_hw: HashMap<String, PlainIdentity> =
            [("192.168.1.20:5555".into(), hw_id("834ee2d7", Some("7")))].into();
        let active_grace: HashMap<String, Instant> = [("192.168.1.20:5555".into(), Instant::now())].into();
        let guard_switch = PlainGuard { hw: &a_hw, grace: &active_grace, phone_hw: Some("834ee2d7") };
        assert_eq!(
            resolve_phone_target(std::slice::from_ref(&usb_a), &ids, &settings.wifi_phones, &guard_switch, "192.168.1.20:5555", all),
            ("192.168.1.20:5555".into(), ExpectedHw::Exact("834ee2d7".into()))
        );
        assert!(find_phone(std::slice::from_ref(&usb_a), &ids, &settings.wifi_phones, &guard_switch, "192.168.1.20:5555", all).is_none());
        // Once the fresh poll arrives with verified A at the Wi-Fi IP, it matches A with Exact(A).
        assert_eq!(
            resolve_phone_target(&[usb_a.clone(), plain_ip.clone()], &ids, &settings.wifi_phones, &guard_switch, "192.168.1.20:5555", all),
            ("192.168.1.20:5555".into(), ExpectedHw::Exact("834ee2d7".into()))
        );

        // When B sits at A's IP (probed as PIXEL8), neither `connected_serial` nor `sync_phone_names`
        // attributes B to A's remembered Wi-Fi record (A keeps "OnePlus").
        let mut st_b_at_ip = test_state(settings.clone());
        st_b_at_ip.settings.phone = None;
        st_b_at_ip.devices = vec![plain_ip.clone()];
        st_b_at_ip.plain_hw.insert("192.168.1.20:5555".into(), hw_id("PIXEL8", Some("8")));
        st_b_at_ip.phones.insert(
            plain_ip.serial.clone(),
            PhoneInfo { name: Some("Pixel 9".into()), android: None, sdk: None, cameras: Vec::new() },
        );
        assert!(connected_serial(&st_b_at_ip, &st_b_at_ip.settings.wifi_phones[0]).is_none());
        assert!(!sync_phone_names(&mut st_b_at_ip, &Forgotten::default()));
        assert_eq!(st_b_at_ip.settings.wifi_phones[0].name.as_deref(), Some("OnePlus"));

        // Forgetting A's record while B occupies A's old IP removes A's record without
        // disconnecting B, marking the IP forgotten, or stopping B's stream.
        let mut st_forget_a = test_state(settings.clone());
        let mut forget_list = Forgotten::default();
        st_forget_a.settings.phone = None;
        st_forget_a.camera_on = true;
        st_forget_a.last_stream_serial = Some(plain_ip.serial.clone());
        st_forget_a.last_stream_hw = Some("PIXEL8".into());
        st_forget_a.status = Some(Status::Streaming {
            serial: plain_ip.serial.clone(),
            device: "Pixel 9".into(),
            width: 1920,
            height: 1080,
        });
        st_forget_a.devices = vec![plain_ip.clone()];
        st_forget_a.plain_hw.insert("192.168.1.20:5555".into(), hw_id("PIXEL8", Some("8")));
        let (to_disconnect, stop_cam) = apply_wifi_forget(&mut st_forget_a, &mut forget_list, "192.168.1.20:5555");
        assert!(to_disconnect.is_empty());
        assert!(!stop_cam);
        assert!(st_forget_a.settings.wifi_phones.is_empty());
        assert!(!forget_list.contains("192.168.1.20:5555"));
        assert_eq!(st_forget_a.active(&forget_list).unwrap().serial, "192.168.1.20:5555");
        // A repeated Forget click queued before the offline row disappears is a no-op and never
        // disconnects or stops B.
        let (to_disconnect_2, stop_cam_2) = apply_wifi_forget(&mut st_forget_a, &mut forget_list, "192.168.1.20:5555");
        assert!(to_disconnect_2.is_empty());
        assert!(!stop_cam_2);
        assert!(!forget_list.contains("192.168.1.20:5555"));

        // Forget before the next watcher poll when ADB already swapped transport 7 (A) -> 8 (B):
        // live transport check invalidates A's cache so B is never disconnected or forgotten,
        // while still stopping the camera because A was picked/last streaming.
        let mut st_prepoll_forget = test_state(settings.clone());
        let mut forget_prepoll = Forgotten::default();
        st_prepoll_forget.camera_on = true;
        st_prepoll_forget.devices = vec![plain_ip.clone()];
        st_prepoll_forget.plain_hw.insert("192.168.1.20:5555".into(), hw_id("834ee2d7", Some("7")));
        st_prepoll_forget.last_stream_serial = Some("192.168.1.20:5555".into());
        st_prepoll_forget.last_stream_hw = Some("834ee2d7".into());
        invalidate_stale_plain_before_forget(&mut st_prepoll_forget, "192.168.1.20:5555", Some("8"), None);
        let (to_disconnect, stop_cam) =
            apply_wifi_forget(&mut st_prepoll_forget, &mut forget_prepoll, "192.168.1.20:5555");
        assert!(to_disconnect.is_empty());
        assert!(stop_cam);
        assert!(!forget_prepoll.contains("192.168.1.20:5555"));
        assert!(st_prepoll_forget.settings.wifi_phones.is_empty());

        // By contrast, forgetting an offline plain-TCP phone A that WAS the last streaming phone
        // in Automatic mode (including if B is discovered at the same IP during Reconnecting
        // retries) DOES turn the camera off without disconnecting B.
        let mut st_forget_offline_last = test_state(settings.clone());
        let mut forget_offline = Forgotten::default();
        st_forget_offline_last.settings.phone = None;
        st_forget_offline_last.camera_on = true;
        st_forget_offline_last.plain_hw.insert("192.168.1.20:5555".into(), hw_id("834ee2d7", Some("7")));
        let streaming_a = Status::Streaming {
            serial: "192.168.1.20:5555".into(),
            device: "OnePlus".into(),
            width: 1920,
            height: 1080,
        };
        record_stream_status(&mut st_forget_offline_last, &streaming_a);
        st_forget_offline_last.status = Some(streaming_a);
        // Phone A drops and B appears on a new transport_id (8) during Reconnecting retries:
        // retain_plain_hw invalidates A's transport_id 7, probe discovers B (PIXEL8), and a
        // subsequent Reconnecting event must NOT overwrite last_stream_hw with B.
        let dev_b_tid8 = Device { transport_id: Some("8".into()), ..plain_ip.clone() };
        retain_plain_hw(
            &mut st_forget_offline_last.plain_hw,
            &mut st_forget_offline_last.plain_switch_grace,
            std::slice::from_ref(&dev_b_tid8),
        );
        assert!(!st_forget_offline_last.plain_hw.contains_key("192.168.1.20:5555"));
        st_forget_offline_last.devices = vec![dev_b_tid8];
        let reconnecting_1 = Status::Reconnecting { serial: "192.168.1.20:5555".into(), attempt: 1, tries: 5 };
        record_stream_status(&mut st_forget_offline_last, &reconnecting_1);
        st_forget_offline_last.status = Some(reconnecting_1);
        apply_plain_hw_probe(
            &mut st_forget_offline_last,
            &forget_offline,
            "192.168.1.20:5555",
            Some("PIXEL8".into()),
            Some("8".into()),
        );
        assert_eq!(st_forget_offline_last.last_stream_hw.as_deref(), Some("834ee2d7"));
        let reconnecting_2 = Status::Reconnecting { serial: "192.168.1.20:5555".into(), attempt: 2, tries: 5 };
        record_stream_status(&mut st_forget_offline_last, &reconnecting_2);
        st_forget_offline_last.status = Some(reconnecting_2);
        assert_eq!(st_forget_offline_last.last_stream_hw.as_deref(), Some("834ee2d7"));
        let (to_disconnect, stop_cam) =
            apply_wifi_forget(&mut st_forget_offline_last, &mut forget_offline, "192.168.1.20:5555");
        assert!(to_disconnect.is_empty());
        assert!(stop_cam);
        assert!(st_forget_offline_last.settings.wifi_phones.is_empty());
        // Legacy plain-TCP record (usb_serial = None) streamed in Automatic (so last_stream_hw
        // was probed as Some(A)), then went offline: Forget stops the camera while the address is
        // vacant, but leaves a live replacement handset at that address alone.
        let mut st_legacy_offline = test_state(legacy.clone());
        let mut forget_legacy = Forgotten::default();
        st_legacy_offline.settings.phone = None;
        st_legacy_offline.camera_on = true;
        st_legacy_offline.devices = vec![device("192.168.1.20:5555", "offline")];
        st_legacy_offline.status = Some(Status::WaitingForDevice);
        st_legacy_offline.last_stream_serial = Some("192.168.1.20:5555".into());
        st_legacy_offline.last_stream_hw = Some("834ee2d7".into());
        let (to_disconnect, stop_cam) = apply_wifi_forget(&mut st_legacy_offline, &mut forget_legacy, "192.168.1.20:5555");
        assert!(to_disconnect.is_empty());
        assert!(stop_cam);
        let mut st_legacy_reused = test_state(legacy);
        let mut forget_legacy_reused = Forgotten::default();
        st_legacy_reused.settings.phone = None;
        st_legacy_reused.camera_on = true;
        st_legacy_reused.devices = vec![Device { transport_id: Some("8".into()), ..plain_ip.clone() }];
        st_legacy_reused.last_stream_serial = Some("192.168.1.20:5555".into());
        st_legacy_reused.last_stream_hw = Some("PIXEL8".into());
        let (to_disconnect, stop_cam) =
            apply_wifi_forget(&mut st_legacy_reused, &mut forget_legacy_reused, "192.168.1.20:5555");
        assert!(to_disconnect.is_empty());
        assert!(!stop_cam);

        // Consecutive polls seeing A (transport_id 7) then B (transport_id 8) at the same IP:
        // retain_plain_hw invalidates A's Hardware entry so Forget never disconnects B.
        let mut st_replaced_poll = test_state(settings.clone());
        let mut forget_replaced = Forgotten::default();
        st_replaced_poll.settings.phone = None;
        st_replaced_poll.plain_hw.insert("192.168.1.20:5555".into(), hw_id("834ee2d7", Some("7")));
        let b_poll = vec![Device { transport_id: Some("8".into()), ..plain_ip.clone() }];
        retain_plain_hw(&mut st_replaced_poll.plain_hw, &mut st_replaced_poll.plain_switch_grace, &b_poll);
        st_replaced_poll.devices = b_poll;
        assert!(!st_replaced_poll.plain_hw.contains_key("192.168.1.20:5555"));
        let (to_disconnect, stop_cam) = apply_wifi_forget(&mut st_replaced_poll, &mut forget_replaced, "192.168.1.20:5555");
        assert!(to_disconnect.is_empty());
        assert!(!stop_cam);
        // If a new Connecting/Streaming session starts for an unrelated handset B at that IP,
        // record_stream_status replaces/clears A's last_stream_hw so forgetting A leaves B alone.
        let mut st_new_b = test_state(settings.clone());
        st_new_b.settings.phone = None;
        st_new_b.camera_on = true;
        st_new_b.last_stream_serial = Some("192.168.1.20:5555".into());
        st_new_b.last_stream_hw = Some("834ee2d7".into());
        st_new_b.devices = vec![plain_ip.clone()];
        let connecting_b = Status::Connecting { serial: "192.168.1.20:5555".into() };
        record_stream_status(&mut st_new_b, &connecting_b);
        st_new_b.status = Some(connecting_b);
        assert!(st_new_b.last_stream_hw.is_none());
        let mut forget_new_b = Forgotten::default();
        let (to_disconnect, stop_cam) = apply_wifi_forget(&mut st_new_b, &mut forget_new_b, "192.168.1.20:5555");
        assert!(to_disconnect.is_empty());
        assert!(!stop_cam);

        // By contrast, forgetting verified A DOES disconnect and stop A.
        let mut st_forget_active = test_state(settings.clone());
        let mut forget_active = Forgotten::default();
        st_forget_active.plain_hw.insert("192.168.1.20:5555".into(), hw_id("834ee2d7", Some("7")));
        st_forget_active.camera_on = true;
        st_forget_active.status = Some(Status::Streaming {
            serial: plain_ip.serial.clone(),
            device: "OnePlus".into(),
            width: 1920,
            height: 1080,
        });
        st_forget_active.devices = vec![plain_ip.clone()];
        let (to_disconnect, stop_cam) = apply_wifi_forget(&mut st_forget_active, &mut forget_active, "192.168.1.20:5555");
        assert_eq!(to_disconnect, ["192.168.1.20:5555"]);
        assert!(stop_cam);
        assert!(forget_active.contains("192.168.1.20:5555"));

        // Re-clicking verified A preserves A's usb_serial and name.
        let mut st_reclick = test_state(settings.clone());
        let mut forgotten = Forgotten::default();
        st_reclick.devices = vec![plain_ip.clone()];
        st_reclick.plain_hw.insert("192.168.1.20:5555".into(), hw_id("834ee2d7", Some("7")));
        apply_select_phone(&mut st_reclick, &mut forgotten, Some("192.168.1.20:5555"), Some("834ee2d7".into()));
        assert_eq!(st_reclick.settings.wifi_phones[0].usb_serial.as_deref(), Some("834ee2d7"));
        assert_eq!(st_reclick.settings.wifi_phones[0].name.as_deref(), Some("OnePlus"));

        // Explicitly picking B (PIXEL8) at the reused IP replaces A's usb_serial with PIXEL8 and
        // clears A's stale name, so when B later disconnects and A plugs in by USB, A is NOT mistaken for B.
        let mut st_b = test_state(settings.clone());
        st_b.devices = vec![plain_ip.clone()];
        let (_, target_b, guard_pick_b) =
            apply_select_phone(&mut st_b, &mut forgotten, Some("192.168.1.20:5555"), Some("PIXEL8".into()));
        assert_eq!(target_b.as_deref(), Some("192.168.1.20:5555"));
        assert_eq!(guard_pick_b, ExpectedHw::Exact("PIXEL8".into()));
        assert_eq!(st_b.settings.wifi_phones[0].usb_serial.as_deref(), Some("PIXEL8"));
        assert!(st_b.settings.wifi_phones[0].name.is_none());
        assert_eq!(st_b.settings.phone_hw.as_deref(), Some("PIXEL8"));
        st_b.plain_hw.clear();
        st_b.devices = vec![usb_a.clone()];
        assert!(st_b.active(&forgotten).is_none());

        // Manual "Connect by address" for B (PIXEL8) at A's IP also replaces A's usb_serial and
        // clears stale name, protecting B across drops and restarts.
        let mut st_manual_b = test_state(settings.clone());
        apply_wifi_phone(
            &mut st_manual_b,
            &mut forgotten,
            "192.168.1.20:5555",
            "192.168.1.20:5555",
            WifiConnectInfo { usb_serial: Some("PIXEL8".into()), ..Default::default() },
        );
        assert_eq!(st_manual_b.settings.wifi_phones[0].usb_serial.as_deref(), Some("PIXEL8"));
        assert!(st_manual_b.settings.wifi_phones[0].name.is_none());
        st_manual_b.plain_hw.clear();
        st_manual_b.devices = vec![usb_a.clone()];
        assert!(st_manual_b.active(&forgotten).is_none());

        // Session-only pick when ro.serialno is unavailable binds to the live ADB transport_id
        // (`ExpectedHw::Transport`), never `ExpectedHw::Any`, and rejects a replacement transport.
        let mut st_sess = test_state(Settings::default());
        let dev_tid7 = Device { transport_id: Some("7".into()), ..plain_ip.clone() };
        let dev_tid8 = Device { transport_id: Some("8".into()), ..plain_ip.clone() };
        st_sess.devices = vec![dev_tid7.clone()];
        let (_, target_sess, guard_sess) =
            apply_select_phone(&mut st_sess, &mut forgotten, Some("192.168.1.20:5555"), None);
        assert_eq!(target_sess.as_deref(), Some("192.168.1.20:5555"));
        assert_eq!(guard_sess, ExpectedHw::Transport("7".into()));
        assert_eq!(st_sess.active(&forgotten).unwrap().serial, "192.168.1.20:5555");
        // Replacement handset on transport_id 8 is rejected immediately even before watch_devices evicts.
        st_sess.devices = vec![dev_tid8];
        assert!(st_sess.active(&forgotten).is_none());
        assert_eq!(st_sess.picked_target(&forgotten), (Some("192.168.1.20:5555".into()), ExpectedHw::Unverified));

        // Auto-start triggers when hardware-serial probe verifies the returning picked phone,
        // while a mismatched handset B stays ineligible and does not auto-start.
        let mut st_auto_a = test_state(Settings { auto_start_camera: true, ..settings.clone() });
        st_auto_a.devices = vec![plain_ip.clone()];
        assert!(st_auto_a.active(&forgotten).is_none());
        assert!(apply_plain_hw_probe(&mut st_auto_a, &forgotten, "192.168.1.20:5555", Some("834ee2d7".into()), None));
        assert_eq!(st_auto_a.active(&forgotten).unwrap().serial, "192.168.1.20:5555");
        let mut st_auto_b = test_state(Settings { auto_start_camera: true, ..settings.clone() });
        st_auto_b.devices = vec![plain_ip.clone()];
        assert!(!apply_plain_hw_probe(&mut st_auto_b, &forgotten, "192.168.1.20:5555", Some("PIXEL8".into()), None));
        assert!(st_auto_b.active(&forgotten).is_none());
        // A transient failed probe (`Unknown`) expires after PLAIN_PROBE_RETRY so the watcher
        // retries and verifies A once its shell recovers.
        if let Some(expired) = Instant::now().checked_sub(PLAIN_PROBE_RETRY + Duration::from_secs(1)) {
            let mut st_retry = test_state(settings.clone());
            st_retry.devices = vec![plain_ip.clone()];
            st_retry.plain_hw.insert(
                "192.168.1.20:5555".into(),
                PlainIdentity::Unknown { transport_id: Some("7".into()), probed_at: expired },
            );
            retain_plain_hw(&mut st_retry.plain_hw, &mut st_retry.plain_switch_grace, &st_retry.devices);
            assert!(!st_retry.plain_hw.contains_key("192.168.1.20:5555"));
        }

        // After A drops off Wi-Fi (plain_hw evicted) and returns at the same IP, re-probing A's
        // hardware serial verifies A again; if instead A's USB cable is plugged in, fallback picks
        // USB A and promotes settings.phone to USB.
        let mut st_after = test_state(settings.clone());
        st_after.plain_hw.insert("192.168.1.20:5555".into(), hw_id("834ee2d7", Some("7")));
        let guard_a = st_after.plain_guard();
        assert_eq!(
            resolve_phone_target(std::slice::from_ref(&plain_ip), &ids, &st_after.settings.wifi_phones, &guard_a, "192.168.1.20:5555", all),
            ("192.168.1.20:5555".into(), ExpectedHw::Exact("834ee2d7".into()))
        );
        assert_eq!(
            find_phone(std::slice::from_ref(&usb_a), &ids, &st_after.settings.wifi_phones, &guard_a, "192.168.1.20:5555", all)
                .unwrap()
                .serial,
            "834ee2d7"
        );
        assert!(promote_plain_pick_to_usb(&mut st_after, "834ee2d7"));
        assert_eq!(st_after.settings.phone.as_deref(), Some("834ee2d7"));
        assert!(st_after.settings.phone_hw.is_none());

        // Promoting the fallback pick to A's USB serial ensures B at the reused IP is never picked
        // even if A is later unplugged.
        let mut st_promoted = test_state(settings);
        assert!(promote_plain_pick_to_usb(&mut st_promoted, "834ee2d7"));
        assert_eq!(st_promoted.settings.phone.as_deref(), Some("834ee2d7"));
        assert_eq!(
            find_phone(&[plain_ip.clone(), usb_a], &ids, &st_promoted.settings.wifi_phones, &unverified, "834ee2d7", all)
                .unwrap()
                .serial,
            "834ee2d7"
        );
        assert!(find_phone(&[plain_ip], &ids, &st_promoted.settings.wifi_phones, &unverified, "834ee2d7", all).is_none());
    }

    #[test]
    fn manual_wifi_connect_from_empty_list_preserves_auto_start_transition() {
        let mut st = test_state(Settings { auto_start_camera: true, ..Settings::default() });
        let mut forgotten = Forgotten::default();
        let wifi = device("adb-1-x._adb-tls-connect._tcp", "device");

        // Manual Wi-Fi connection while st.devices is empty must not pre-populate st.devices:
        // on the next watcher poll, was_ready is false and now_ready is true -> auto-start fires.
        let pinned = apply_wifi_phone(&mut st, &mut forgotten, &wifi.serial, "adb-1-x", WifiConnectInfo::default());
        assert!(!pinned);
        let was_ready = st.active(&forgotten).is_some_and(Device::is_ready);
        st.devices = vec![wifi];
        let now_ready = st.active(&forgotten).filter(|d| d.is_ready()).cloned();
        assert!(!was_ready && should_auto_start(was_ready, now_ready.as_ref(), &st));
    }

    #[test]
    fn auto_connect_starts_picked_phone_when_its_ip_transport_arrives_before_the_identity() {
        let id = "adb-1-x";
        let address = "192.168.1.20:37899";
        let mut settings = Settings { phone: Some(id.into()), auto_start_camera: true, ..Settings::default() };
        settings.remember_wifi_phone(id, None, None);
        let mut st = test_state(settings);
        let forgotten = Forgotten::default();
        st.reconcile_device_list(&[device(address, "device")], &forgotten, Instant::now());
        assert!(st.active(&forgotten).is_none());
        let connected = vec![(address.into(), id.into()), ("192.168.1.21:37899".into(), "adb-forgotten-x".into())];
        let (unwanted, auto_start) = record_auto_connections(&mut st, &forgotten, connected);
        assert_eq!(unwanted, vec!["192.168.1.21:37899"]);
        assert!(auto_start);
    }

    #[test]
    fn forgetting_last_streaming_phone_turns_camera_off_even_while_waiting() {
        let serials: HashSet<String> =
            ["adb-1-x".into(), "adb-1-x._adb-tls-connect._tcp".into(), "10.0.0.2:4001".into()].into();
        // Automatic mode: reconnect attempts expired and status is WaitingForDevice (no serial),
        // but last_stream_serial remembers the phone that was streaming.
        assert!(should_stop_on_forget(
            true,
            false,
            Some(&Status::WaitingForDevice),
            Some("10.0.0.2:4001"),
            &serials
        ));
        // Offline mDNS phone with ADB's " (2)" duplicate suffix still matches the canonical id
        // for both last_stream_serial and a legacy saved settings.phone pick.
        let mdns_only: HashSet<String> = ["adb-1-x".into(), "adb-1-x._adb-tls-connect._tcp".into()].into();
        assert!(should_stop_on_forget(
            true,
            false,
            Some(&Status::WaitingForDevice),
            Some("adb-1-x (2)._adb-tls-connect._tcp"),
            &mdns_only
        ));
        let mut settings = Settings {
            phone: Some("adb-1-x (2)._adb-tls-connect._tcp".into()),
            phone_name: Some("Pixel".into()),
            ..Settings::default()
        };
        let picked = clear_forgotten_pick(&mut settings, &mdns_only);
        assert!(picked && settings.phone.is_none() && settings.phone_name.is_none());
        assert!(should_stop_on_forget(true, picked, Some(&Status::WaitingForDevice), None, &mdns_only));
        // Forgetting an unrelated offline Wi-Fi phone leaves a live stream on another phone alone.
        let other_stream = Status::Streaming {
            serial: "usb1".into(),
            device: "Pixel".into(),
            width: 1920,
            height: 1080,
        };
        assert!(!should_stop_on_forget(true, false, Some(&other_stream), Some("usb1"), &serials));
        // Camera already off: nothing to stop.
        assert!(!should_stop_on_forget(false, true, Some(&Status::WaitingForDevice), Some("10.0.0.2:4001"), &serials));
    }

    #[test]
    fn pairing_only_pins_when_needed() {
        let all = |_: &str| true;
        let ids = HashMap::new();
        let mut settings = Settings::default();
        settings.remember_wifi_phone("adb-1-x", None, None);
        // Lone phone paired while in automatic mode stays automatic.
        assert!(!should_pin_wifi(&settings, false, &[], &ids, all, "adb-1-x._adb-tls-connect._tcp", "adb-1-x"));
        assert!(!should_pin_wifi(
            &settings,
            false,
            &[device("adb-1-x._adb-tls-connect._tcp", "device")],
            &ids,
            all,
            "adb-1-x._adb-tls-connect._tcp",
            "adb-1-x"
        ));
        // Pairing A over Wi-Fi while A's own USB cable is still attached stays automatic.
        let mut same_usb = Settings::default();
        same_usb.remember_wifi_phone("adb-834ee2d7-nJE3Xk", None, None);
        assert!(!should_pin_wifi(
            &same_usb,
            false,
            &[device("834ee2d7", "device")],
            &ids,
            all,
            "adb-834ee2d7-nJE3Xk._adb-tls-connect._tcp",
            "adb-834ee2d7-nJE3Xk"
        ));
        // Pairing A over Wi-Fi while a different handset B is on USB pins A.
        assert!(should_pin_wifi(
            &same_usb,
            false,
            &[device("R58N1234", "device")],
            &ids,
            all,
            "adb-834ee2d7-nJE3Xk._adb-tls-connect._tcp",
            "adb-834ee2d7-nJE3Xk"
        ));
        // "From cable to Wi-Fi" always pins, even if USB momentarily disappeared during `adb tcpip`.
        assert!(should_pin_wifi(&settings, true, &[], &ids, all, "10.0.0.2:5555", "10.0.0.2:5555"));
        // Another phone attached, already pinned, or multiple remembered Wi-Fi phones: pin.
        assert!(should_pin_wifi(&settings, false, &[device("usb1", "device")], &ids, all, "10.0.0.2:5555", "10.0.0.2:5555"));
        let pinned = Settings { phone: Some("usb1".into()), ..settings.clone() };
        assert!(should_pin_wifi(&pinned, false, &[], &ids, all, "adb-1-x._adb-tls-connect._tcp", "adb-1-x"));
        settings.remember_wifi_phone("adb-2-y", None, None);
        assert!(should_pin_wifi(&settings, false, &[], &ids, all, "adb-2-y._adb-tls-connect._tcp", "adb-2-y"));
    }

    #[test]
    fn wifi_pick_matching_uses_canonical_mdns_duplicate_rules() {
        assert!(matches_wifi_pick(Some("adb-1-x"), "adb-1-x"));
        assert!(matches_wifi_pick(Some("adb-1-x._adb-tls-connect._tcp"), "adb-1-x"));
        assert!(matches_wifi_pick(Some("adb-1-x (2)"), "adb-1-x"));
        assert!(matches_wifi_pick(Some("adb-1-x (2)._adb-tls-connect._tcp"), "adb-1-x"));
        // Non-numeric parenthetical suffixes are NOT stripped by ADB's duplicate rule.
        assert!(!matches_wifi_pick(Some("adb-1-x (work)"), "adb-1-x"));
        assert!(!matches_wifi_pick(Some("adb-1-x (work)._adb-tls-connect._tcp"), "adb-1-x"));
        assert!(!matches_wifi_pick(None, "adb-1-x"));
    }

    #[test]
    fn other_ip_same_port() {
        assert_eq!(with_ip("26.26.26.1:37075", "192.168.3.237").as_deref(), Some("192.168.3.237:37075"));
        assert_eq!(with_ip("192.168.3.237:37075", "192.168.3.237"), None);
        assert_eq!(with_ip("26.26.26.1", "192.168.3.237"), None);
        assert_eq!(with_ip("26.26.26.1:", "192.168.3.237"), None);
        assert_eq!(with_ip("26.26.26.1:37075", ""), None);
    }

    #[test]
    fn cable_phone_is_the_paired_one() {
        assert_eq!(usb_phone_for(Some("adb-834ee2d7-nJE3Xk"), &["R58N", "834ee2d7"]), Some("834ee2d7"));
        assert_eq!(usb_phone_for(Some("adb-834ee2d7-nJE3Xk"), &["834ee2"]), None);
        assert_eq!(usb_phone_for(Some("adb-834ee2d7-nJE3Xk"), &["R58N"]), None);
        assert_eq!(usb_phone_for(None, &["R58N"]), Some("R58N"));
        assert_eq!(usb_phone_for(None, &["R58N", "834ee2d7"]), None);
        assert_eq!(usb_phone_for(None, &[]), None);
    }

    #[test]
    fn names() {
        assert_eq!(pretty_name("OnePlus  PHK110\n"), "OnePlus PHK110");
        assert_eq!(pretty_name("Google Pixel 8 Pixel 8"), "Google Pixel 8");
    }

    #[test]
    fn missing_camera_blocks_camera_without_blocking_mic_only_problem() {
        let mut snap = empty_snapshot();
        snap.os = platform::Os::Windows;
        snap.portable = false;
        snap.camera_missing = true;
        snap.problem = None;
        let json = serde_json::to_value(&snap).unwrap();
        assert_eq!(json["os"], "windows");
        assert_eq!(json["portable"], false);
        assert_eq!(json["cameraMissing"], true);
        assert!(json["problem"].is_null());
    }

    #[test]
    fn size_changed_notice_waits_for_new_camera_and_failure_reports_only_start_failed() {
        use std::cell::RefCell;
        use std::rc::Rc;

        #[derive(Debug)]
        struct FakeVcam {
            size: (u32, u32),
            connected: bool,
            dropped: Option<Rc<RefCell<bool>>>,
        }

        impl Drop for FakeVcam {
            fn drop(&mut self) {
                if let Some(flag) = &self.dropped {
                    *flag.borrow_mut() = true;
                }
            }
        }

        struct TestRebuild<'a> {
            state: &'a Mutex<State>,
            old_vcam: Option<FakeVcam>,
            old_dropped: Option<Rc<RefCell<bool>>>,
            create_result: Option<Result<(), String>>,
            published: Vec<Option<Notice>>,
            started: Option<(Option<(u32, u32)>, OpeningFrame)>,
            started_paused: Option<bool>,
            preview_cleared: bool,
        }

        impl RebuildHost for TestRebuild<'_> {
            type Vcam = FakeVcam;
            fn stop_old(&mut self, _old: Option<Pipeline>) -> Option<FakeVcam> {
                self.old_vcam.take()
            }
            fn vcam_dims(&self, vcam: &FakeVcam) -> (u32, u32) {
                vcam.size
            }
            fn vcam_connected(&self, vcam: &FakeVcam) -> bool {
                vcam.connected
            }
            fn create_vcam(&mut self, w: u32, h: u32, _fps: u32) -> Result<FakeVcam, String> {
                assert!(self.state.try_lock().is_ok(), "state mutex must be released while creating vcam");
                if let Some(flag) = &self.old_dropped {
                    assert!(*flag.borrow(), "old vcam must be dropped before creating new size");
                }
                assert!(self.published.is_empty(), "must not publish before create completes");
                match self.create_result.take().expect("unexpected create_vcam call") {
                    Ok(()) => Ok(FakeVcam { size: (w, h), connected: false, dropped: None }),
                    Err(msg) => Err(msg),
                }
            }
            fn clear_preview(&mut self) {
                self.preview_cleared = true;
            }
            fn mark_audio_gap(&mut self) {}
            fn start(&mut self, st: &mut State, vcam: Option<FakeVcam>, opening_frame: OpeningFrame) {
                self.started = Some((vcam.map(|v| v.size), opening_frame));
                self.started_paused = Some(st.video_paused);
            }
            fn publish(&mut self, st: &mut State) {
                self.published.push(st.notice.clone());
            }
        }

        // Connected resize succeeds: state is unlocked during create, old camera is dropped first,
        // and SizeChanged is published only after creation succeeds.
        let mut settings = Settings::default();
        (settings.vcam_width, settings.vcam_height) = (1080, 1920);
        let mut st = test_state(settings.clone());
        st.camera_on = true;
        let state = Mutex::new(st);
        let dropped = Rc::new(RefCell::new(false));
        let mut host = TestRebuild {
            state: &state,
            old_vcam: Some(FakeVcam { size: (1920, 1080), connected: true, dropped: Some(dropped.clone()) }),
            old_dropped: Some(dropped),
            create_result: Some(Ok(())),
            published: Vec::new(),
            started: None,
            started_paused: None,
            preview_cleared: false,
        };
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!(host.started, Some((Some((1080, 1920)), OpeningFrame::Black)));
        assert!(!host.preview_cleared);
        assert_eq!(host.published, vec![Some(Notice::SizeChanged { width: 1080, height: 1920 })]);
        assert!(state.lock().unwrap().camera_on);

        // Connected resize fails with Busy: SizeChanged is never published; only StartFailed is published.
        let mut st = test_state(settings.clone());
        st.camera_on = true;
        st.status = Some(Status::WaitingForDevice);
        st.lag_ms = Some(120);
        let state = Mutex::new(st);
        let mut host = TestRebuild {
            state: &state,
            old_vcam: Some(FakeVcam { size: (1920, 1080), connected: true, dropped: None }),
            old_dropped: None,
            create_result: Some(Err("camera busy".into())),
            published: Vec::new(),
            started: None,
            started_paused: None,
            preview_cleared: false,
        };
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert!(host.started.is_none());
        assert!(host.preview_cleared);
        assert_eq!(host.published, vec![Some(Notice::StartFailed { message: "camera busy".into() })]);
        let st = state.lock().unwrap();
        assert!(!st.camera_on);
        assert!(st.status.is_none());
        assert_eq!(st.lag_ms, None);

        // Connected resize fails while mic is on: mic-only pipeline still starts and only StartFailed is published.
        let mut st = test_state(settings);
        st.camera_on = true;
        st.mic_on = true;
        let state = Mutex::new(st);
        let mut host = TestRebuild {
            state: &state,
            old_vcam: Some(FakeVcam { size: (1920, 1080), connected: true, dropped: None }),
            old_dropped: None,
            create_result: Some(Err("camera busy".into())),
            published: Vec::new(),
            started: None,
            started_paused: None,
            preview_cleared: false,
        };
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!(host.started, Some((None, OpeningFrame::Black)));
        assert_eq!(host.published, vec![Some(Notice::StartFailed { message: "camera busy".into() })]);
        assert!(!state.lock().unwrap().camera_on);

        // Same-size reuse keeps last frame and preserves any prior notice (e.g. LensHidden).
        let mut st = test_state(Settings::default());
        st.camera_on = true;
        st.notice = Some(Notice::LensHidden { id: "4".into() });
        let state = Mutex::new(st);
        let mut host = TestRebuild {
            state: &state,
            old_vcam: Some(FakeVcam { size: (1920, 1080), connected: true, dropped: None }),
            old_dropped: None,
            create_result: None,
            published: Vec::new(),
            started: None,
            started_paused: None,
            preview_cleared: false,
        };
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!(host.started, Some((Some((1920, 1080)), OpeningFrame::KeepLast)));
        assert!(!host.preview_cleared);
        assert_eq!(host.published, vec![Some(Notice::LensHidden { id: "4".into() })]);
    }

    #[test]
    fn encoder_failure_stops_camera_without_marking_lens_broken() {
        let settings = Settings { camera_id: Some("0".into()), ..Default::default() };
        let mut st = test_state(settings);
        st.devices.push(Device {
            serial: "a52s".into(),
            state: "device".into(),
            model: Some("SM-A528B".into()),
            transport_id: None,
        });
        st.phones.insert(
            "a52s".into(),
            PhoneInfo {
                name: Some("Galaxy A52s".into()),
                android: Some("14".into()),
                sdk: Some(34),
                cameras: vec![CameraInfo {
                    id: "0".into(),
                    facing: "back".into(),
                    sensor: (4000, 3000),
                    sizes: vec![(3840, 2160), (1920, 1080)],
                    fps: vec![30],
                    high_speed: Vec::new(),
                    zoom: None,
                }],
            },
        );
        st.running_camera = Some("0".into());
        st.camera_on = true;
        let forgotten = Forgotten::default();

        let encoder_status = Status::EncoderFailed { serial: "a52s".into() };
        assert_eq!(status_serial(&encoder_status), Some("a52s"));
        assert_eq!(
            serde_json::to_value(&encoder_status).unwrap(),
            serde_json::json!({"kind": "encoderFailed", "serial": "a52s"})
        );
        assert_eq!(
            serde_json::to_value(Notice::EncoderFailed).unwrap(),
            serde_json::json!({"kind": "encoderFailed"})
        );

        assert_eq!(react_to_status(&mut st, &encoder_status), StatusReaction::StopCamera);
        assert!(st.settings.broken_cameras.is_empty());
        assert_eq!(st.settings.camera_id.as_deref(), Some("0"));
        assert!(hidden_cameras(&st, &forgotten).is_empty());
        assert_eq!(st.notice, None);

        // NoPicture still marks the lens broken, resets camera_id, hides it, and sets LensHidden.
        let no_pic = Status::NoPicture { serial: "a52s".into() };
        assert_eq!(react_to_status(&mut st, &no_pic), StatusReaction::LensHidden);
        assert!(st.settings.is_broken("SM-A528B", "0"));
        assert_eq!(st.settings.camera_id, None);
        assert_eq!(hidden_cameras(&st, &forgotten), vec!["0"]);
        assert_eq!(st.notice, Some(Notice::LensHidden { id: "0".into() }));
    }

    #[test]
    fn rebuild_keeps_video_paused_while_the_camera_is_on_and_clears_it_when_off() {
        struct Host(Option<bool>);
        impl RebuildHost for Host {
            type Vcam = ();
            fn stop_old(&mut self, _old: Option<Pipeline>) -> Option<()> {
                Some(())
            }
            fn vcam_dims(&self, _vcam: &()) -> (u32, u32) {
                (1920, 1080)
            }
            fn vcam_connected(&self, _vcam: &()) -> bool {
                false
            }
            fn create_vcam(&mut self, _w: u32, _h: u32, _fps: u32) -> Result<(), String> {
                Ok(())
            }
            fn clear_preview(&mut self) {}
            fn mark_audio_gap(&mut self) {}
            fn start(&mut self, st: &mut State, _vcam: Option<()>, _opening_frame: OpeningFrame) {
                self.0 = Some(st.camera_on && st.video_paused);
            }
            fn publish(&mut self, _st: &mut State) {}
        }
        let rebuild = |camera_on, mic_on, paused| {
            let mut st = test_state(Settings::default());
            (st.camera_on, st.mic_on, st.video_paused) = (camera_on, mic_on, paused);
            let state = Mutex::new(st);
            let mut host = Host(None);
            run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
            let paused = state.lock().unwrap().video_paused;
            (paused, host.0)
        };
        // A mic toggle (or any other rebuild) with the camera on keeps the pause and hands it on.
        assert_eq!(rebuild(true, true, true), (true, Some(true)));
        assert_eq!(rebuild(true, false, true), (true, Some(true)));
        assert_eq!(rebuild(true, true, false), (false, Some(false)));
        // Camera off: the pause is gone even though a mic-only pipeline starts.
        assert_eq!(rebuild(false, true, true), (false, Some(false)));
        assert_eq!(rebuild(false, false, true), (false, None));
    }

    #[test]
    fn snapshot_tells_the_window_the_video_is_paused() {
        let mut snapshot = empty_snapshot();
        assert_eq!(to_value(&snapshot).unwrap()["videoPaused"], false);
        assert_eq!(to_value(&snapshot).unwrap()["previewGeneration"], 0);
        snapshot.video_paused = true;
        snapshot.preview_generation = 12;
        assert_eq!(to_value(&snapshot).unwrap()["videoPaused"], true);
        assert_eq!(to_value(&snapshot).unwrap()["previewGeneration"], 12);
        assert_ne!(snapshot, empty_snapshot());
    }

    fn win11_env(is_win11: bool, portable: bool, machine_wide_dll: bool, mf: bool) -> Option<Win11CameraState> {
        Win11Env { is_win11, portable, machine_wide_dll, media_foundation_mode: mf }.state()
    }

    #[test]
    fn win11_camera_is_offered_only_on_windows_11_and_blocked_where_the_frame_server_cannot_load_it() {
        // Windows 10 and Linux (`is_win11` is false there): no toggle at all.
        assert_eq!(win11_env(false, false, true, false), None);
        assert_eq!(win11_env(false, true, false, false), None);

        let state = |blocked, on| Some(Win11CameraState { on, switching: false, blocked, error: None });
        assert_eq!(win11_env(true, true, false, false), state(Some(Win11CameraBlocked::Portable), false));
        assert_eq!(win11_env(true, false, false, false), state(Some(Win11CameraBlocked::UserInstall), false));
        assert_eq!(win11_env(true, false, true, false), state(None, false));
        assert_eq!(win11_env(true, false, true, true), state(None, true));
    }

    #[test]
    fn win11_camera_reaches_the_window_in_camel_case() {
        let mut snapshot = empty_snapshot();
        assert!(to_value(&snapshot).unwrap()["win11Camera"].is_null());
        snapshot.win11_camera = Some(Win11CameraState {
            on: true,
            switching: false,
            blocked: Some(Win11CameraBlocked::UserInstall),
            error: Some(Win11CameraError::ActivationFailed { detail: "0x80004005".into() }),
        });
        let json = to_value(&snapshot).unwrap()["win11Camera"].clone();
        assert_eq!(json["blocked"], "userInstall");
        assert_eq!(json["error"], serde_json::json!({ "kind": "activationFailed", "detail": "0x80004005" }));
        assert_eq!(to_value(Win11CameraError::PrivacyDenied).unwrap(), serde_json::json!({ "kind": "privacyDenied" }));
        assert_eq!(to_value(Win11CameraBlocked::Portable).unwrap(), "portable");
    }

    #[cfg(windows)]
    #[test]
    fn access_denied_is_privacy_only_when_the_consent_store_says_deny() {
        let denied = vcam::VcamError::AccessDenied { stage: "IMFVirtualCamera::Start", hresult: 0x8007_0005 };
        assert_eq!(classify_win11_error(&denied, || true), Win11CameraError::PrivacyDenied);
        assert_eq!(
            classify_win11_error(&denied, || false),
            Win11CameraError::ActivationFailed { detail: "IMFVirtualCamera::Start: access denied (0x80070005)".into() }
        );
        // Other failures never read the registry.
        let failed = vcam::VcamError::Mf { stage: "MFCreateVirtualCamera", hresult: 0x8004_0154 };
        assert_eq!(
            classify_win11_error(&failed, || panic!("the privacy setting is irrelevant here")),
            Win11CameraError::ActivationFailed { detail: "MFCreateVirtualCamera failed (0x80040154)".into() }
        );
    }

    #[derive(Debug, PartialEq)]
    struct PersistentCam {
        id: u32,
        advertised: (u32, u32, u32),
        size: (u32, u32),
        active: Option<(u32, u32)>,
        parks: u32,
    }

    /// A persistent camera that lives in the host between camera-on sessions.
    #[derive(Default)]
    struct PersistentHost {
        created: u32,
        parked: Option<PersistentCam>,
        running: Option<PersistentCam>,
        started: Vec<Option<u32>>,
        started_opening: Vec<OpeningFrame>,
        retargets: Vec<(u32, u32, u32)>,
        standby_parks: u32,
    }

    impl RebuildHost for PersistentHost {
        type Vcam = PersistentCam;
        fn stop_old(&mut self, _old: Option<Pipeline>) -> Option<PersistentCam> {
            self.running.take()
        }
        fn vcam_dims(&self, vcam: &PersistentCam) -> (u32, u32) {
            vcam.active.unwrap_or(vcam.size)
        }
        fn vcam_connected(&self, vcam: &PersistentCam) -> bool {
            vcam.active.is_some()
        }
        fn create_vcam(&mut self, w: u32, h: u32, fps: u32) -> Result<PersistentCam, String> {
            self.created += 1;
            Ok(PersistentCam { id: self.created, advertised: (w, h, fps), size: (w, h), active: None, parks: 0 })
        }
        fn clear_preview(&mut self) {}
        fn mark_audio_gap(&mut self) {}
        fn start(&mut self, _st: &mut State, vcam: Option<PersistentCam>, opening_frame: OpeningFrame) {
            self.started.push(vcam.as_ref().map(|v| v.id));
            self.started_opening.push(opening_frame);
            self.running = vcam;
        }
        fn publish(&mut self, _st: &mut State) {}
        fn is_persistent(&self, _vcam: &PersistentCam) -> bool {
            true
        }
        fn vcam_advertised_mode(&self, vcam: &PersistentCam) -> Option<(u32, u32, u32)> {
            Some(vcam.advertised)
        }
        fn retarget(&mut self, vcam: &mut PersistentCam, w: u32, h: u32, fps: u32) -> Option<(u32, u32)> {
            self.retargets.push((w, h, fps));
            vcam.size = (w, h);
            (self.vcam_dims(vcam) != (w, h)).then_some((w, h))
        }
        fn take_parked(&mut self) -> Option<PersistentCam> {
            self.parked.take()
        }
        fn park(&mut self, mut vcam: PersistentCam) {
            vcam.parks += 1;
            self.parked = Some(vcam);
        }
        fn park_standby(&mut self, vcam: PersistentCam) {
            self.standby_parks += 1;
            self.park(vcam);
        }
    }

    #[test]
    fn persistent_camera_is_created_once_and_reused_for_same_mode_sessions() {
        let rebuild = |state: &Mutex<State>, host: &mut PersistentHost, camera_on: bool| {
            state.lock().unwrap().camera_on = camera_on;
            run_rebuild(state, state.lock().unwrap(), true, false, host);
        };
        let state = Mutex::new(test_state(Settings::default()));
        let mut host = PersistentHost::default();

        // Startup: created and parked once at default 1920x1080@30; nothing is running.
        park_new_camera(&mut host, (1920, 1080), 30).unwrap();
        assert_eq!((host.created, host.parked.as_ref().map(|v| (v.id, v.parks))), (1, Some((1, 1))));
        assert!(host.started.is_empty());

        // Camera on: the parked camera itself starts the pipeline.
        rebuild(&state, &mut host, true);
        assert_eq!((host.created, host.started.clone(), host.parked.is_none()), (1, vec![Some(1)], true));

        // Camera off: the pipeline hands the same camera back and it is parked again.
        rebuild(&state, &mut host, false);
        assert_eq!(host.parked.as_ref().map(|v| (v.id, v.parks)), Some((1, 2)));
        assert!(host.running.is_none());

        // A restart with the same output mode keeps the exact same camera.
        rebuild(&state, &mut host, true);
        assert_eq!((host.created, host.started.clone()), (1, vec![Some(1), Some(1)]));

        // Changing shape while idle recreates the camera so Frame Server caches the new media type.
        {
            let mut st = state.lock().unwrap();
            (st.settings.vcam_width, st.settings.vcam_height) = (1080, 1920);
        }
        rebuild(&state, &mut host, true);
        assert_eq!((host.created, host.started.clone()), (2, vec![Some(1), Some(1), Some(2)]));
        assert_eq!(host.running.as_ref().map(|v| v.advertised), Some((1080, 1920, 30)));
    }

    #[test]
    fn camera_on_creates_the_persistent_camera_when_none_could_be_parked() {
        let state = Mutex::new(test_state(Settings::default()));
        state.lock().unwrap().camera_on = true;
        let mut host = PersistentHost::default();
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!((host.created, host.started), (1, vec![Some(1)]));
    }

    #[test]
    fn persistent_retarget_recreates_when_idle_and_preserves_camera_while_connected() {
        let state = Mutex::new(test_state(Settings::default()));
        state.lock().unwrap().camera_on = true;
        let mut host = PersistentHost::default();
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!(host.created, 1);

        // Idle fps change: no consumer is connected, so recreate to refresh Frame Server's cache.
        {
            let mut st = state.lock().unwrap();
            st.settings.vcam_width = 1920;
            st.settings.vcam_height = 1080;
            st.settings.fps = 60;
            st.notice = None;
        }
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!(host.created, 2);
        assert_eq!(host.running.as_ref().map(|v| v.advertised), Some((1920, 1080, 60)));
        assert!(state.lock().unwrap().notice.is_none());

        // A consumer that still owns the old negotiated shape gets the resize notice, while the
        // persistent camera and its identity continue through the rebuild.
        host.running.as_mut().unwrap().active = Some((1920, 1080));
        {
            let mut st = state.lock().unwrap();
            st.settings.vcam_width = 1080;
            st.settings.vcam_height = 1920;
            st.settings.fps = 30;
            st.notice = None;
        }
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!(host.created, 2);
        assert_eq!(host.running.as_ref().map(|v| v.id), Some(2));
        assert_eq!(state.lock().unwrap().notice, Some(Notice::SizeChanged { width: 1080, height: 1920 }));
        assert_eq!(host.retargets.last(), Some(&(1080, 1920, 30)));

        // Once the consumer disconnects and the camera parks, the stale advertised mode refreshes.
        host.running.as_mut().unwrap().active = None;
        state.lock().unwrap().camera_on = false;
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!(host.created, 3);
        assert_eq!(host.parked.as_ref().map(|v| (v.id, v.advertised)), Some((3, (1080, 1920, 30))));
    }

    #[derive(Default)]
    struct SwitchFake<'a> {
        state: Option<&'a Mutex<State>>,
        was_on: bool,
        outcome: Option<Result<SwitchOutcome, String>>,
        media_foundation_after: bool,
        create_result: Option<Result<(), Win11CameraError>>,
        steps: Vec<String>,
    }

    impl SwitchHost for SwitchFake<'_> {
        fn stop_camera(&mut self) -> bool {
            self.steps.push("stop".into());
            self.was_on
        }
        fn switch_mode(&mut self, use_mf: bool) -> Result<SwitchOutcome, String> {
            // The administrator prompt can take minutes: nothing may be locked meanwhile.
            assert!(self.state.unwrap().try_lock().is_ok());
            self.steps.push(format!("switch {use_mf}"));
            self.outcome.take().unwrap()
        }
        fn reload_mode(&mut self) -> bool {
            self.steps.push("reload".into());
            self.media_foundation_after
        }
        fn create_parked(&mut self) -> Result<(), Win11CameraError> {
            self.steps.push("create".into());
            self.create_result.take().unwrap_or(Ok(()))
        }
        fn resume_camera(&mut self) {
            self.steps.push("resume".into());
        }
        fn publish(&mut self) {
            let switching = self.state.unwrap().lock().unwrap().win11.as_ref().map(|w| w.switching);
            self.steps.push(format!("publish switching={}", switching.unwrap()));
        }
    }

    fn win11_state(on: bool) -> Mutex<State> {
        let mut st = test_state(Settings::default());
        st.win11 = Some(Win11CameraState { on, switching: false, blocked: None, error: None });
        Mutex::new(st)
    }

    fn run_switch(
        state: &Mutex<State>,
        use_mf: bool,
        was_on: bool,
        outcome: Result<SwitchOutcome, String>,
        configure: impl FnOnce(&mut SwitchFake),
    ) -> Vec<String> {
        let mut host = SwitchFake { state: Some(state), was_on, outcome: Some(outcome), ..Default::default() };
        configure(&mut host);
        run_win11_switch(state, &mut host, use_mf).unwrap();
        host.steps
    }

    #[test]
    fn declining_the_administrator_prompt_changes_nothing_and_resumes_the_camera() {
        let state = win11_state(false);
        let steps = run_switch(&state, true, true, Ok(SwitchOutcome::Cancelled), |_| {});
        assert_eq!(steps, ["publish switching=true", "stop", "switch true", "resume", "publish switching=false"]);
        let win11 = state.lock().unwrap().win11.clone().unwrap();
        assert_eq!((win11.on, win11.switching, win11.error), (false, false, None));
    }

    #[test]
    fn a_switch_to_windows_11_drops_the_old_camera_creates_and_parks_the_new_one_and_resumes() {
        let state = win11_state(false);
        let steps = run_switch(&state, true, true, Ok(SwitchOutcome::Switched), |h| h.media_foundation_after = true);
        assert_eq!(
            steps,
            ["publish switching=true", "stop", "switch true", "reload", "create", "resume", "publish switching=false"]
        );
        let win11 = state.lock().unwrap().win11.clone().unwrap();
        assert_eq!((win11.on, win11.switching, win11.error), (true, false, None));

        // Camera was off: nothing to resume.
        let state = win11_state(false);
        let steps = run_switch(&state, true, false, Ok(SwitchOutcome::Switched), |h| h.media_foundation_after = true);
        assert!(!steps.contains(&"resume".to_string()));
    }

    #[test]
    fn a_switch_back_to_the_classic_camera_creates_no_parked_camera() {
        let state = win11_state(true);
        let steps = run_switch(&state, false, true, Ok(SwitchOutcome::Switched), |_| {});
        assert_eq!(
            steps,
            ["publish switching=true", "stop", "switch false", "reload", "resume", "publish switching=false"]
        );
        assert!(!state.lock().unwrap().win11.as_ref().unwrap().on);
    }

    #[test]
    fn switch_failures_are_kept_for_the_window_and_the_previous_camera_resumes() {
        let state = win11_state(false);
        let steps = run_switch(&state, true, true, Err("regsvr32 failed".into()), |_| {});
        assert_eq!(steps.last().map(String::as_str), Some("publish switching=false"));
        assert!(steps.contains(&"resume".to_string()) && !steps.contains(&"reload".to_string()));
        let win11 = state.lock().unwrap().win11.clone().unwrap();
        assert_eq!(win11.error, Some(Win11CameraError::SwitchFailed { detail: "regsvr32 failed".into() }));
        assert!(!win11.on);

        // The new camera could not start (Windows refused it): the mode still changed.
        let state = win11_state(false);
        run_switch(&state, true, false, Ok(SwitchOutcome::Switched), |h| {
            h.media_foundation_after = true;
            h.create_result = Some(Err(Win11CameraError::PrivacyDenied));
        });
        let win11 = state.lock().unwrap().win11.clone().unwrap();
        assert_eq!((win11.on, win11.error), (true, Some(Win11CameraError::PrivacyDenied)));
    }

    #[test]
    fn a_blocked_or_unsupported_camera_cannot_be_switched() {
        let blocked = Mutex::new({
            let mut st = test_state(Settings::default());
            st.win11 = Some(Win11CameraState { on: false, switching: false, blocked: Some(Win11CameraBlocked::Portable), error: None });
            st
        });
        for state in [&blocked, &Mutex::new(test_state(Settings::default()))] {
            let mut host = SwitchFake { state: Some(state), ..Default::default() };
            assert!(run_win11_switch(state, &mut host, true).is_err());
            assert!(host.steps.is_empty());
        }
    }

    #[test]
    fn on_demand_gate_filters_brief_probes_wakes_on_two_reads_and_applies_stop_grace() {
        let mut gate = OnDemandGate::default();
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);

        // Single enumeration probe (< 200 ms) must not wake standby.
        assert_eq!(gate.step(true, false, true, ms(0)), DemandAction::None);
        assert_eq!(gate.step(true, false, true, ms(20)), DemandAction::None); // spurious wakeup too close
        assert_eq!(gate.step(true, false, false, ms(100)), DemandAction::None);

        // Two consecutive 100 ms connected reads wake standby.
        assert_eq!(gate.step(true, false, true, ms(200)), DemandAction::None);
        assert_eq!(gate.step(true, false, true, ms(300)), DemandAction::Wake);
        gate.reset();

        // While streaming, disconnect starts the 1 s grace delay; a consumer reconnecting resets it.
        assert_eq!(gate.step(false, false, false, ms(400)), DemandAction::None);
        assert_eq!(gate.step(false, false, false, ms(1200)), DemandAction::None);
        assert_eq!(gate.step(false, false, true, ms(1300)), DemandAction::None);
        assert_eq!(gate.step(false, false, false, ms(1400)), DemandAction::None);
        assert_eq!(gate.step(false, false, false, ms(2300)), DemandAction::None);
        assert_eq!(gate.step(false, false, false, ms(2400)), DemandAction::EnterStandby);
    }

    #[test]
    fn on_demand_gate_treats_visible_preview_window_as_immediate_consumer_with_stop_grace() {
        let mut gate = OnDemandGate::default();
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);

        // Opening the preview window wakes standby immediately without waiting for two polls.
        assert_eq!(gate.step(true, true, false, ms(0)), DemandAction::Wake);
        gate.reset();

        // Staying visible keeps the stream alive even with no external app connected.
        assert_eq!(gate.step(false, true, false, ms(500)), DemandAction::None);
        assert_eq!(gate.step(false, true, false, ms(5000)), DemandAction::None);

        // Closing/minimizing to tray applies the same 1 s stop delay.
        assert_eq!(gate.step(false, false, false, ms(5100)), DemandAction::None);
        assert_eq!(gate.step(false, false, false, ms(6000)), DemandAction::None);
        assert_eq!(gate.step(false, false, false, ms(6100)), DemandAction::EnterStandby);
    }

    #[test]
    fn rebuild_supports_directshow_standby_wake_with_slate_and_drop_on_camera_off() {
        use std::cell::RefCell;
        use std::rc::Rc;

        #[derive(Debug)]
        struct DshowCam {
            id: u32,
            size: (u32, u32),
            dropped: Rc<RefCell<u32>>,
        }
        impl Drop for DshowCam {
            fn drop(&mut self) {
                *self.dropped.borrow_mut() += 1;
            }
        }
        #[derive(Default)]
        struct DshowHost {
            created: u32,
            dropped: Rc<RefCell<u32>>,
            parked: Option<DshowCam>,
            running: Option<DshowCam>,
            standby_parks: u32,
            started: Vec<(Option<u32>, OpeningFrame, bool)>,
            preview_clears: u32,
        }
        impl RebuildHost for DshowHost {
            type Vcam = DshowCam;
            fn stop_old(&mut self, _old: Option<Pipeline>) -> Option<DshowCam> {
                self.running.take()
            }
            fn vcam_dims(&self, vcam: &DshowCam) -> (u32, u32) {
                vcam.size
            }
            fn vcam_connected(&self, _vcam: &DshowCam) -> bool {
                false
            }
            fn create_vcam(&mut self, w: u32, h: u32, _fps: u32) -> Result<DshowCam, String> {
                self.created += 1;
                Ok(DshowCam { id: self.created, size: (w, h), dropped: self.dropped.clone() })
            }
            fn clear_preview(&mut self) {
                self.preview_clears += 1;
            }
            fn mark_audio_gap(&mut self) {}
            fn start(&mut self, st: &mut State, vcam: Option<DshowCam>, opening_frame: OpeningFrame) {
                let paused = st.camera_on && !st.standby && st.video_paused;
                self.started.push((vcam.as_ref().map(|v| v.id), opening_frame, paused));
                self.running = vcam;
            }
            fn publish(&mut self, _st: &mut State) {}
            fn take_parked(&mut self) -> Option<DshowCam> {
                self.parked.take()
            }
            fn park_standby(&mut self, vcam: DshowCam) {
                self.standby_parks += 1;
                self.parked = Some(vcam);
            }
        }

        let settings = Settings { on_demand: true, ..Settings::default() };
        let state = Mutex::new(test_state(settings));
        let mut host = DshowHost::default();

        // Arming in standby creates the DirectShow camera once and parks it without starting a pipeline.
        {
            let mut st = state.lock().unwrap();
            st.camera_on = true;
            st.standby = true;
        }
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!((host.created, host.standby_parks, host.started.len()), (1, 1, 0));
        assert!(host.parked.is_some());
        assert_eq!(*host.dropped.borrow(), 0);

        // Waking reuses the exact parked camera and opens with OpeningFrame::Slate.
        state.lock().unwrap().standby = false;
        run_rebuild(&state, state.lock().unwrap(), true, true, &mut host);
        assert_eq!(host.created, 1);
        assert!(host.parked.is_none());
        assert_eq!(host.started, vec![(Some(1), OpeningFrame::Slate, false)]);

        // Returning to standby stops the pipeline, preserves video_paused, and parks the same camera again.
        {
            let mut st = state.lock().unwrap();
            st.standby = true;
            st.video_paused = true;
        }
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!((host.created, host.standby_parks, host.running.is_none()), (1, 2, true));
        assert!(state.lock().unwrap().video_paused, "standby must not silently clear a user video pause");
        assert!(host.parked.is_some());

        // Waking into the next app keeps video_paused so the new app never receives live frames.
        state.lock().unwrap().standby = false;
        run_rebuild(&state, state.lock().unwrap(), true, true, &mut host);
        assert_eq!(host.started.last(), Some(&(Some(1), OpeningFrame::Slate, true)));

        // Re-entering standby and turning the camera off clears video_paused and drops the DirectShow camera.
        state.lock().unwrap().standby = true;
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert!(state.lock().unwrap().video_paused);
        {
            let mut st = state.lock().unwrap();
            st.camera_on = false;
            st.standby = false;
        }
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert!(!state.lock().unwrap().video_paused);
        assert!(host.parked.is_none());
        assert_eq!(*host.dropped.borrow(), 1);
    }

    #[test]
    fn rebuild_supports_persistent_mf_standby_and_wakes_with_slate_and_negotiated_resize() {
        let settings = Settings { on_demand: true, ..Settings::default() };
        let state = Mutex::new(test_state(settings));
        let mut host = PersistentHost::default();

        // App startup parks the MF camera once.
        park_new_camera(&mut host, (1920, 1080), 30).unwrap();
        assert_eq!(host.created, 1);

        // Arming in standby keeps the existing parked MF camera without starting a pipeline.
        {
            let mut st = state.lock().unwrap();
            st.camera_on = true;
            st.standby = true;
        }
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!((host.created, host.standby_parks, host.started.len()), (1, 1, 0));
        assert!(host.parked.is_some());

        // Consumer opens at negotiated 1280x720 while parked; waking reuses the camera with Slate.
        host.parked.as_mut().unwrap().active = Some((1280, 720));
        state.lock().unwrap().standby = false;
        run_rebuild(&state, state.lock().unwrap(), true, true, &mut host);
        assert_eq!(host.created, 1);
        assert_eq!(host.started, vec![Some(1)]);
        assert_eq!(host.started_opening, vec![OpeningFrame::Slate]);

        // Consumer closes and on-demand returns to standby: same MF camera stays parked.
        host.running.as_mut().unwrap().active = None;
        state.lock().unwrap().standby = true;
        run_rebuild(&state, state.lock().unwrap(), true, false, &mut host);
        assert_eq!((host.created, host.standby_parks), (1, 2));
        assert!(host.parked.is_some() && host.running.is_none());

        // Enabling phone microphone forces standby off and starts streaming immediately.
        {
            let mut st = state.lock().unwrap();
            st.mic_on = true;
            st.standby = true; // run_rebuild itself enforces !standby while mic_on
        }
        run_rebuild(&state, state.lock().unwrap(), true, true, &mut host);
        assert!(!state.lock().unwrap().standby);
        assert_eq!(host.started.len(), 2);
        assert_eq!(host.started_opening.last(), Some(&OpeningFrame::Slate));
    }
}
