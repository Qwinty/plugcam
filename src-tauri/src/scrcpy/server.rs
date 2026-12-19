//! Starts one scrcpy-server on the phone and opens the sockets for camera and microphone capture.

use std::collections::VecDeque;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, BufRead, BufReader, Read};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::protocol::{self, AudioHeader, Codec};
use super::zoom;
use crate::adb::{Adb, AdbError};
use crate::resources;

/// The server refuses to run for any other client version. Bump only together with a
/// protocol review (docs/SPEC.md 1.4).
pub const SERVER_VERSION: &str = "4.1";
pub const SERVER_SHA256: &str = "deacb991ed2509715160ffdc7907e47b4160eb30d1566217e9047fd5b8850cae";
/// Camera capture needs Android 12 (API 31); older phones only get `OLD_ANDROID_ERROR`.
pub const MIN_SDK: u32 = 31;
/// What scrcpy-server says on a phone older than `MIN_SDK`.
pub const OLD_ANDROID_ERROR: &str = "not supported before Android 12";
/// Brief wait for the server's output threads to drain trailing stderr lines after a crash or EOF.
pub const LOG_GRACE: Duration = Duration::from_millis(200);

const DEVICE_SERVER_PATH: &str = "/data/local/tmp/plugcam-server.jar";
const DEVICE_LIST_PATH: &str = "/data/local/tmp/plugcam-list.jar";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const AUDIO_HEADER_TIMEOUT: Duration = Duration::from_secs(3);
const LIST_TIMEOUT: Duration = Duration::from_secs(30);
/// A server left over from a crashed session keeps the camera busy for a moment after it is
/// killed ("Too many other clients connecting"), see docs/stage0.md.
const STALE_SERVER_GRACE: Duration = Duration::from_secs(3);
const LOG_LINES_KEPT: usize = 20;

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error(transparent)]
    Adb(#[from] AdbError),
    #[error("{0}")]
    Io(#[from] io::Error),
    #[error("scrcpy-server file not found (bundled or PLUGCAM_SERVER)")]
    NotFound,
    #[error("scrcpy-server checksum mismatch: expected {expected}, got {actual}")]
    Checksum { expected: &'static str, actual: String },
    #[error("unexpected video codec {got:#010x}, expected {expected}")]
    Codec { got: u32, expected: &'static str },
    #[error("phone microphone unavailable ({0:?})")]
    Audio(AudioHeader),
    #[error("the phone did not connect within {0:?}{1}")]
    Timeout(Duration, String),
    #[error("scrcpy-server exited{0}")]
    Exited(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Back,
    Front,
    External,
}

impl Facing {
    fn as_str(self) -> &'static str {
        match self {
            Facing::Back => "back",
            Facing::Front => "front",
            Facing::External => "external",
        }
    }
}

/// What to capture. `camera_id` wins over `facing` when both are set.
#[derive(Debug, Clone, PartialEq)]
pub struct CameraParams {
    pub camera_id: Option<String>,
    pub facing: Option<Facing>,
    pub size: Option<(u32, u32)>,
    pub fps: u32,
    /// Camera2 constrained high-speed session: fps must be one of the high-speed rates
    /// (120 on the OnePlus 11R, which reaches the PC as ~60 fps).
    pub high_speed: bool,
    /// Bits per second; `None` keeps scrcpy's default (8 Mbit/s).
    pub bit_rate: Option<u32>,
    /// 0, 90, 180 or 270, applied on the phone before encoding.
    pub orientation: u16,
    pub torch: bool,
    pub zoom: Option<f32>,
    /// Seconds between key frames; `None` keeps scrcpy's 10. Over Wi-Fi a short interval lets
    /// the PC skip ahead to real time quickly after a hiccup.
    pub key_frame_interval: Option<u32>,
    /// The codec the phone's encoder uses: H.264 everywhere, H.265 where both ends have it.
    pub codec: Codec,
}

impl Default for CameraParams {
    fn default() -> Self {
        Self {
            camera_id: None,
            facing: Some(Facing::Back),
            size: Some((1920, 1080)),
            fps: 30,
            high_speed: false,
            bit_rate: None,
            orientation: 0,
            torch: false,
            zoom: None,
            key_frame_interval: None,
            codec: Codec::default(),
        }
    }
}

impl CameraParams {
    fn server_args(&self) -> Vec<String> {
        let mut args = vec!["video_source=camera".to_string(), format!("video_codec={}", self.codec.as_str())];
        match (&self.camera_id, self.facing) {
            (Some(id), _) => args.push(format!("camera_id={id}")),
            (None, Some(facing)) => args.push(format!("camera_facing={}", facing.as_str())),
            (None, None) => {}
        }
        if let Some((w, h)) = self.size {
            args.push(format!("camera_size={w}x{h}"));
        }
        args.push(format!("camera_fps={}", self.fps));
        if self.high_speed {
            args.push("camera_high_speed=true".into());
        }
        if let Some(rate) = self.bit_rate {
            args.push(format!("video_bit_rate={rate}"));
        }
        if self.orientation != 0 {
            args.push(format!("capture_orientation={}", self.orientation));
        }
        if self.torch {
            args.push("camera_torch=true".into());
        }
        if let Some(zoom) = self.zoom {
            args.push(format!("camera_zoom={zoom}"));
        }
        if let Some(secs) = self.key_frame_interval {
            args.push(format!("video_codec_options=i-frame-interval={secs}"));
        }
        args
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MicSource {
    #[default]
    Auto,
    Mic,
    VoiceRecognition,
    Unprocessed,
}

impl MicSource {
    pub fn server_value(self, video: bool) -> &'static str {
        match self {
            Self::Auto if video => "mic-camcorder",
            Self::Auto | Self::Mic => "mic",
            Self::VoiceRecognition => "mic-voice-recognition",
            Self::Unprocessed => "mic-unprocessed",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionConfig {
    pub camera: Option<CameraParams>,
    pub mic: Option<MicSource>,
}

impl SessionConfig {
    fn socket_count(&self) -> usize {
        2 * usize::from(self.camera.is_some()) + usize::from(self.mic.is_some())
    }

    fn server_args(&self) -> io::Result<Vec<String>> {
        let video = self.camera.is_some();
        let audio = self.mic.is_some();
        if !video && !audio {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "a session needs a camera or microphone"));
        }
        let mut args = vec![
            format!("video={video}"),
            format!("audio={audio}"),
            format!("control={video}"),
            "log_level=info".into(),
            "cleanup=true".into(),
        ];
        if let Some(camera) = &self.camera {
            args.extend(camera.server_args());
        }
        if let Some(mic) = self.mic {
            args.push("audio_codec=raw".into());
            args.push(format!("audio_source={}", mic.server_value(video)));
        }
        Ok(args)
    }
}

type ZoomHook = Box<dyn Fn(f32) + Send>;

/// Last lines printed by the server, used to explain failures, and the camera zoom it reports.
#[derive(Clone, Default)]
pub struct ServerLog {
    lines: Arc<Mutex<VecDeque<String>>>,
    zoom: Arc<Mutex<(Option<f32>, Option<ZoomHook>)>>,
    encoder: Arc<AtomicBool>,
}

impl ServerLog {
    fn push(&self, line: String) {
        if let Some(z) = zoom::parse_log_line(&line) {
            let mut zoom = self.zoom.lock().unwrap();
            zoom.0 = Some(z);
            if let Some(hook) = &zoom.1 {
                hook(z);
            }
        }
        let encoder_error = line.contains("android.media.MediaCodec")
            || line.contains("Video encoding error")
            || (line.contains("Capture/encoding error:")
                && (line.contains("IllegalStateException")
                    || line.contains("IllegalArgumentException")
                    || line.contains("MediaCodec")
                    || line.contains("CodecException")));
        if encoder_error {
            self.encoder.store(true, Ordering::Release);
        }
        let mut lines = self.lines.lock().unwrap();
        if lines.len() == LOG_LINES_KEPT {
            lines.pop_front();
        }
        lines.push_back(line);
    }

    /// Calls `hook` with every zoom the server sets from now on, and with the last one it
    /// already set, if any.
    pub fn on_zoom(&self, hook: impl Fn(f32) + Send + 'static) {
        let mut zoom = self.zoom.lock().unwrap();
        if let Some(z) = zoom.0 {
            hook(z);
        }
        zoom.1 = Some(Box::new(hook));
    }

    /// The phone's hardware video encoder rejected the capture mode (e.g. unsupported resolution
    /// or codec exception); sticky so trailing log lines cannot evict it from the ring buffer.
    pub fn encoder_failed(&self) -> bool {
        self.encoder.load(Ordering::Acquire)
    }

    /// The camera itself failed (e.g. `Camera capture failed: frame 0` from a lens that is listed
    /// but gives no picture), as opposed to the connection being slow.
    pub fn camera_failed(&self) -> bool {
        let lines = self.lines.lock().unwrap();
        lines.iter().any(|l| l.contains("Camera capture failed") || (l.contains("ERROR") && l.contains("amera")))
    }

    /// Distinct error and warning lines (at most 3), formatted to be appended to a message.
    pub fn problems(&self) -> String {
        let lines = self.lines.lock().unwrap();
        let mut bad: Vec<&str> = Vec::new();
        for line in lines.iter().map(|l| l.trim()) {
            let is_problem = line.contains("ERROR") || line.contains("Exception") || line.contains("WARN");
            // "Camera capture failed: frame 0", "…frame 1"… count as one problem.
            let key = |l: &str| l.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
            if is_problem && bad.len() < 3 && !bad.iter().any(|b| key(b) == key(line)) {
                bad.push(line);
            }
        }
        if bad.is_empty() { String::new() } else { format!(": {}", bad.join(" | ")) }
    }
}

/// A running server with its sockets. Dropping it closes the sockets and stops the server.
pub struct Session {
    pub device_name: String,
    /// The codec the video socket negotiated.
    pub codec: Codec,
    pub video: Option<TcpStream>,
    pub audio: Option<TcpStream>,
    pub audio_header: Option<AudioHeader>,
    pub control: Option<TcpStream>,
    pub log: ServerLog,
    child: Child,
}

impl Session {
    /// Closing the sockets makes the server exit on its own; kill the adb process if it does not.
    pub fn close(self) {
        drop(self);
    }

    fn shutdown(&mut self) {
        for socket in [&self.video, &self.audio, &self.control].into_iter().flatten() {
            let _ = socket.shutdown(Shutdown::Both);
        }
        let deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Bundled `scrcpy-server` (or `PLUGCAM_SERVER`), checked against the pinned SHA-256.
pub fn server_file() -> Result<PathBuf, ServerError> {
    let path = resources::find("scrcpy-server", "PLUGCAM_SERVER").ok_or(ServerError::NotFound)?;
    let actual = hex(&Sha256::digest(std::fs::read(&path)?));
    if actual != SERVER_SHA256 {
        return Err(ServerError::Checksum { expected: SERVER_SHA256, actual });
    }
    Ok(path)
}

/// Pushes and starts the server, then connects the requested sockets.
pub fn start(adb: &Adb, serial: &str, server: &Path, config: &SessionConfig) -> Result<Session, ServerError> {
    let mut args = config.server_args()?;
    kill_stale_servers(adb, serial);
    adb.push(serial, server, DEVICE_SERVER_PATH)?;

    let scid = random_scid();
    let socket = format!("localabstract:scrcpy_{scid:08x}");

    // Reverse tunnel first (the phone connects to us); forward as a fallback, as scrcpy does.
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let reverse = match adb.reverse(serial, &socket, &format!("tcp:{port}")) {
        Ok(()) => true,
        Err(e) => {
            log::warn!("adb reverse failed, trying forward: {e}");
            adb.forward(serial, &format!("tcp:{port}"), &socket)?;
            false
        }
    };

    if !reverse {
        args.push("tunnel_forward=true".into());
    }
    let started = spawn_server(adb, serial, scid, &args).map(|mut child| {
        let log = capture_output(&mut child);
        let count = config.socket_count();
        let stalled = || exited(&mut child, &log);
        let sockets = if reverse {
            accept_reverse(&listener, count, &log, stalled)
        } else {
            drop(listener);
            connect_forward(port, count, &log, stalled)
        };
        (child, log, sockets)
    });
    // Established connections survive; the tunnel itself is no longer needed.
    let _ = if reverse { adb.reverse_remove(serial, &socket) } else { adb.forward_remove(serial, &format!("tcp:{port}")) };

    let (mut child, log, sockets) = started?;
    let sockets = sockets.and_then(|sockets| read_handshake(sockets, config, &log));
    let ConnectedSockets { device_name, video, audio, audio_header, control } = match sockets {
        Ok(s) => s,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
    };
    Ok(Session {
        device_name,
        codec: config.camera.as_ref().map_or(Codec::default(), |c| c.codec),
        video,
        audio,
        audio_header,
        control,
        log,
        child,
    })
}

struct ConnectedSockets {
    device_name: String,
    video: Option<TcpStream>,
    audio: Option<TcpStream>,
    audio_header: Option<AudioHeader>,
    control: Option<TcpStream>,
}

fn read_handshake(sockets: Vec<TcpStream>, config: &SessionConfig, log: &ServerLog) -> Result<ConnectedSockets, ServerError> {
    let mut first = &sockets[0];
    first.set_read_timeout(Some(CONNECT_TIMEOUT))?;
    let has_video = config.camera.is_some();
    let meta = protocol::read_device_name(&mut first)
        .and_then(|name| Ok((name, has_video.then(|| protocol::read_codec_id(&mut first)).transpose()?)));
    let (device_name, video_codec) = meta.map_err(|_| {
        // The server can close the socket right away, e.g. "Camera with id 1 not found".
        std::thread::sleep(LOG_GRACE);
        ServerError::Exited(log.problems())
    })?;
    first.set_read_timeout(None)?;
    if let Some(codec) = video_codec
        && let Some(camera) = &config.camera
        && Codec::from_id(codec) != Some(camera.codec)
    {
        return Err(ServerError::Codec { got: codec, expected: camera.codec.as_str() });
    }
    let mut sockets = sockets.into_iter();
    let video = has_video.then(|| sockets.next().unwrap());
    let (audio, audio_header) = if config.mic.is_some() {
        let mut socket = sockets.next().unwrap();
        socket.set_read_timeout(Some(AUDIO_HEADER_TIMEOUT))?;
        let header = protocol::read_audio_header(&mut socket);
        socket.set_read_timeout(None)?;
        let audio = if header == AudioHeader::Raw {
            Some(socket)
        } else {
            let _ = socket.shutdown(Shutdown::Both);
            if !has_video {
                return Err(ServerError::Audio(header));
            }
            None
        };
        (audio, Some(header))
    } else {
        (None, None)
    };
    let control = sockets.next();
    Ok(ConnectedSockets { device_name, video, audio, audio_header, control })
}

/// Runs the server in list mode and returns its report of cameras and their sizes.
pub fn list_cameras(adb: &Adb, serial: &str, server: &Path) -> Result<String, ServerError> {
    // Own copy: the server deletes its jar when it exits, which must not hit a streaming session
    // that is starting at the same time.
    adb.push(serial, server, DEVICE_LIST_PATH)?;
    let classpath = format!("CLASSPATH={DEVICE_LIST_PATH}");
    let args = ["shell", &classpath, "app_process", "/", "com.genymobile.scrcpy.Server", SERVER_VERSION];
    let args = [&args[..], &["log_level=info", "list_cameras=true", "list_camera_sizes=true"]].concat();
    let out = adb.output(Some(serial), &args, LIST_TIMEOUT)?;
    Ok(out.stdout + &out.stderr)
}

fn kill_stale_servers(adb: &Adb, serial: &str) {
    // The bracket keeps pkill from matching the shell that runs this very command.
    if adb.shell(serial, "pkill -f 'com[.]genymobile[.]scrcpy[.]Server'").is_ok() {
        log::info!("killed a leftover scrcpy-server, waiting for the camera to be released");
        std::thread::sleep(STALE_SERVER_GRACE);
    }
}

fn spawn_server(adb: &Adb, serial: &str, scid: u32, extra: &[String]) -> io::Result<Child> {
    let mut cmd = adb.command(Some(serial));
    cmd.args(["shell", &format!("CLASSPATH={DEVICE_SERVER_PATH}")])
        .args(["app_process", "/", "com.genymobile.scrcpy.Server", SERVER_VERSION])
        .arg(format!("scid={scid:08x}"))
        .args(extra)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    log::debug!("starting server: {cmd:?}");
    cmd.spawn()
}

fn capture_output(child: &mut Child) -> ServerLog {
    let log = ServerLog::default();
    let pipes: [Option<Box<dyn Read + Send>>; 2] = [
        child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>),
        child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>),
    ];
    for pipe in pipes.into_iter().flatten() {
        let log = log.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(pipe).lines().map_while(Result::ok) {
                log::info!("{line}");
                log.push(line);
            }
        });
    }
    log
}

fn exited(child: &mut Child, log: &ServerLog) -> Option<ServerError> {
    match child.try_wait() {
        Ok(Some(_)) => {
            // Give the output threads a moment to collect the last lines.
            std::thread::sleep(LOG_GRACE);
            Some(ServerError::Exited(log.problems()))
        }
        _ => None,
    }
}

fn accept_reverse(
    listener: &TcpListener,
    count: usize,
    log: &ServerLog,
    mut exited: impl FnMut() -> Option<ServerError>,
) -> Result<Vec<TcpStream>, ServerError> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + CONNECT_TIMEOUT;
    let mut sockets = Vec::with_capacity(count);
    while sockets.len() < count {
        match listener.accept() {
            Ok((s, _)) => {
                s.set_nonblocking(false)?;
                s.set_nodelay(true)?;
                sockets.push(s);
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                if let Some(e) = exited() {
                    return Err(e);
                }
                if Instant::now() > deadline {
                    return Err(ServerError::Timeout(CONNECT_TIMEOUT, log.problems()));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(sockets)
}

fn connect_forward(
    port: u16,
    count: usize,
    log: &ServerLog,
    mut exited: impl FnMut() -> Option<ServerError>,
) -> Result<Vec<TcpStream>, ServerError> {
    let deadline = Instant::now() + CONNECT_TIMEOUT;
    let first = loop {
        // adb accepts the connection even before the server listens; the dummy byte proves it's there.
        if let Ok(mut s) = TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
            s.set_read_timeout(Some(Duration::from_secs(2)))?;
            if protocol::read_dummy_byte(&mut s).is_ok() {
                s.set_read_timeout(None)?;
                break s;
            }
        }
        if let Some(e) = exited() {
            return Err(e);
        }
        if Instant::now() > deadline {
            return Err(ServerError::Timeout(CONNECT_TIMEOUT, log.problems()));
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let mut sockets = Vec::with_capacity(count);
    sockets.push(first);
    for _ in 1..count {
        sockets.push(TcpStream::connect((Ipv4Addr::LOCALHOST, port))?);
    }
    for socket in &sockets {
        socket.set_nodelay(true)?;
    }
    Ok(sockets)
}

/// 31-bit random session id, so parallel clients on one phone get different socket names.
fn random_scid() -> u32 {
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(Instant::now().elapsed().as_nanos() ^ std::process::id() as u128);
    (h.finish() & 0x7fff_ffff) as u32
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn default_args() {
        assert_eq!(
            CameraParams::default().server_args(),
            ["video_source=camera", "video_codec=h264", "camera_facing=back", "camera_size=1920x1080", "camera_fps=30"]
        );
    }

    #[test]
    fn camera_id_wins_and_extras_are_passed() {
        let p = CameraParams {
            camera_id: Some("2".into()),
            facing: Some(Facing::Front),
            size: None,
            fps: 120,
            high_speed: true,
            bit_rate: Some(16_000_000),
            orientation: 90,
            torch: true,
            zoom: Some(2.0),
            key_frame_interval: Some(1),
            codec: Codec::H265,
        };
        assert_eq!(
            p.server_args(),
            [
                "video_source=camera",
                "video_codec=h265",
                "camera_id=2",
                "camera_fps=120",
                "camera_high_speed=true",
                "video_bit_rate=16000000",
                "capture_orientation=90",
                "camera_torch=true",
                "camera_zoom=2",
                "video_codec_options=i-frame-interval=1",
            ]
        );
    }

    #[test]
    fn session_args_match_enabled_streams_and_microphone_sources() {
        let camera = Some(CameraParams::default());
        let args = SessionConfig { camera: camera.clone(), mic: None }.server_args().unwrap();
        assert_eq!(
            args,
            [
                "video=true", "audio=false", "control=true", "log_level=info", "cleanup=true",
                "video_source=camera", "video_codec=h264", "camera_facing=back", "camera_size=1920x1080", "camera_fps=30",
            ]
        );
        for (mic, with_camera, alone) in [
            (MicSource::Auto, "audio_source=mic-camcorder", "audio_source=mic"),
            (MicSource::Mic, "audio_source=mic", "audio_source=mic"),
            (MicSource::VoiceRecognition, "audio_source=mic-voice-recognition", "audio_source=mic-voice-recognition"),
            (MicSource::Unprocessed, "audio_source=mic-unprocessed", "audio_source=mic-unprocessed"),
        ] {
            let both = SessionConfig { camera: camera.clone(), mic: Some(mic) }.server_args().unwrap();
            assert_eq!(&both[..3], ["video=true", "audio=true", "control=true"]);
            assert_eq!(&both[3..10], &args[3..]);
            assert_eq!(&both[10..], ["audio_codec=raw", with_camera]);
            let only_audio = SessionConfig { camera: None, mic: Some(mic) }.server_args().unwrap();
            assert_eq!(
                only_audio,
                ["video=false", "audio=true", "control=false", "log_level=info", "cleanup=true", "audio_codec=raw", alone]
            );
        }
        let empty = SessionConfig { camera: None, mic: None };
        assert_eq!(empty.server_args().unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn reverse_and_forward_handshake_keep_media_and_control_in_order() {
        for forward in [false, true] {
            for (video, audio, expected, count) in [
                (true, None, None, 2),
                (true, Some(&b"\0raw"[..]), Some(AudioHeader::Raw), 3),
                (true, Some(&[0, 0, 0, 0][..]), Some(AudioHeader::Disabled), 3),
                (true, Some(&[0, 0, 0, 1][..]), Some(AudioHeader::Failed), 3),
                (true, Some(&b"\0ra"[..]), Some(AudioHeader::Eof), 3),
                (false, Some(&b"\0raw"[..]), Some(AudioHeader::Raw), 1),
                (false, Some(&[0, 0, 0, 1][..]), Some(AudioHeader::Failed), 1),
            ] {
                let config = SessionConfig { camera: video.then(CameraParams::default), mic: audio.map(|_| MicSource::Auto) };
                assert_eq!(config.socket_count(), count);
                let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
                let addr = listener.local_addr().unwrap();
                let peer_listener = listener.try_clone().unwrap();
                let peer = std::thread::spawn(move || {
                    // Payloads are in phone-side order. Only the first socket has device metadata.
                    let mut payloads = Vec::new();
                    if video {
                        payloads.push(&b"h264v"[..]);
                    }
                    let audio_payload = audio.map(|header| {
                        let mut bytes = header.to_vec();
                        if header == b"\0raw" {
                            bytes.push(b'a');
                        }
                        bytes
                    });
                    if let Some(bytes) = &audio_payload {
                        payloads.push(bytes);
                    }
                    if video {
                        payloads.push(&b"c"[..]);
                    }
                    payloads.into_iter().enumerate().map(|(index, bytes)| {
                        let mut socket = if forward { peer_listener.accept().unwrap().0 } else { TcpStream::connect(addr).unwrap() };
                        if index == 0 {
                            if forward {
                                socket.write_all(&[0]).unwrap();
                            }
                            let mut name = [0; 64];
                            name[..4].copy_from_slice(b"Test");
                            socket.write_all(&name).unwrap();
                        }
                        socket.write_all(bytes).unwrap();
                        if expected == Some(AudioHeader::Eof) && index == usize::from(video) {
                            socket.shutdown(Shutdown::Write).unwrap();
                        }
                        socket
                    }).collect::<Vec<_>>()
                });
                let log = ServerLog::default();
                let sockets = if forward {
                    connect_forward(addr.port(), count, &log, || None)
                } else {
                    accept_reverse(&listener, count, &log, || None)
                }.unwrap();
                assert_eq!(sockets.len(), count);
                let result = read_handshake(sockets, &config, &log);
                let _peer_sockets = peer.join().unwrap();
                if !video && expected == Some(AudioHeader::Failed) {
                    assert!(matches!(result, Err(ServerError::Audio(AudioHeader::Failed))));
                    continue;
                }
                let session = result.unwrap();
                assert_eq!(session.device_name, "Test");
                assert_eq!(session.audio_header, expected);
                for (socket, expected_byte) in [
                    (session.video, video.then_some(b'v')),
                    (session.audio, (expected == Some(AudioHeader::Raw)).then_some(b'a')),
                    (session.control, video.then_some(b'c')),
                ] {
                    assert_eq!(socket.is_some(), expected_byte.is_some());
                    if let (Some(mut socket), Some(byte)) = (socket, expected_byte) {
                        assert_eq!(socket.read_timeout().unwrap(), None);
                        socket.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
                        let mut actual = [0];
                        socket.read_exact(&mut actual).unwrap();
                        assert_eq!(actual, [byte]);
                    }
                }
            }
        }
    }

    #[test]
    fn scid_is_31_bit() {
        for _ in 0..100 {
            assert!(random_scid() <= 0x7fff_ffff);
        }
    }

    #[test]
    fn bundled_server_matches_pinned_checksum() {
        server_file().unwrap();
    }

    #[test]
    fn server_log_distinguishes_encoder_failure_from_broken_lens() {
        // Real-world Galaxy A52s 4K encode failure: encoder exception followed by camera capture warning.
        let log = ServerLog::default();
        log.push("[server] INFO: Using camera '0'".into());
        log.push(
            "[server] ERROR: Capture/encoding error: java.lang.IllegalStateException: Pending dequeue output buffer request cancelled"
                .into(),
        );
        log.push("[server] WARN: Camera capture failed: frame 7".into());
        assert!(log.encoder_failed());
        assert!(log.camera_failed());

        // Sticky flag survives after more than LOG_LINES_KEPT trailing lines evict the original error.
        for i in 0..=LOG_LINES_KEPT + 5 {
            log.push(format!("[server] INFO: trailing line {i}"));
        }
        assert!(log.encoder_failed());

        // MediaCodec and explicit video encoding error signatures.
        for line in [
            "android.media.MediaCodec$CodecException: Error 0xfffffc0e",
            "\tat android.media.MediaCodec.native_configure(Native Method)",
            "[server] ERROR: Video encoding error",
            "[server] ERROR: Capture/encoding error: java.lang.IllegalArgumentException: unsupported size",
        ] {
            let log = ServerLog::default();
            log.push(line.into());
            assert!(log.encoder_failed(), "expected encoder_failed for: {line}");
        }

        // Camera-side failures must not trigger encoder_failed.
        let cam_only = ServerLog::default();
        cam_only.push("[server] WARN: Camera capture failed: frame 0".into());
        assert!(cam_only.camera_failed());
        assert!(!cam_only.encoder_failed());

        for line in [
            "[server] ERROR: Capture/encoding error: android.hardware.camera2.CameraAccessException: CAMERA_IN_USE",
            "[server] ERROR: Capture/encoding error: android.hardware.camera2.CameraCaptureException",
            "[server] ERROR: Capture/encoding error: java.io.IOException: broken pipe",
        ] {
            let log = ServerLog::default();
            log.push(line.into());
            assert!(!log.encoder_failed(), "did not expect encoder_failed for: {line}");
        }
    }
}
