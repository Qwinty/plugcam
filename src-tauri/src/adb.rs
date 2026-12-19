//! Thin wrapper around adb (adb.exe on Windows): device list, push, tunnels, shell commands and the Wi-Fi
//! side (pairing, connecting, mDNS discovery).

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::{platform, resources};

/// Longer than any normal command takes, even pushing the server over slow Wi-Fi.
const RUN_TIMEOUT: Duration = Duration::from_secs(30);
// Windows can take over two seconds to report a refusal even on loopback.
const TRACK_CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const MDNS_SOCKET_TIMEOUT: Duration = Duration::from_millis(500);
const TRACK_RETRY: &[Duration] = &[
    Duration::from_millis(250),
    Duration::from_millis(500),
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
    Duration::from_secs(10),
];

#[derive(Debug, thiserror::Error)]
pub enum AdbError {
    #[error("{} not found (bundled, PLUGCAM_ADB or PATH)", resources::ADB_EXE)]
    NotFound,
    #[error("cannot run adb: {0}")]
    Io(#[from] io::Error),
    #[error("adb {args} failed: {output}")]
    Failed { args: String, output: String },
    #[error("adb {args} did not finish within {after:?}")]
    Timeout { args: String, after: Duration },
}

pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone)]
pub struct Adb {
    exe: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub serial: String,
    /// `device` when ready; also `unauthorized`, `offline`, `no permissions`…
    pub state: String,
    pub model: Option<String>,
    /// ADB's per-connection `transport_id` from `adb devices -l`; changes whenever a transport
    /// disconnects and another connection takes its place.
    pub transport_id: Option<String>,
}

impl Device {
    pub fn is_ready(&self) -> bool {
        self.state == "device"
    }

    /// Linux: adb sees the phone but the user may not use it (missing udev rules, not in
    /// `plugdev`). The state reads `no permissions (...)`.
    pub fn lacks_permissions(&self) -> bool {
        self.state.starts_with("no permissions")
    }

    /// Wi-Fi devices are `ip:port` or mDNS `adb-…._adb-tls-connect._tcp`.
    pub fn is_wifi(&self) -> bool {
        self.serial.contains(':') || self.serial.contains("._adb-tls-connect.")
    }
}

impl Adb {
    /// Bundled adb next to the app first, then `PLUGCAM_ADB`, then whatever is on PATH.
    pub fn locate() -> Result<Self, AdbError> {
        if let Some(exe) = resources::find(resources::ADB_EXE, "PLUGCAM_ADB") {
            return Ok(Self { exe });
        }
        let on_path = platform::no_window(Command::new("adb").arg("version"))
            .stdin(Stdio::null())
            .output()
            .is_ok_and(|o| o.status.success());
        if on_path { Ok(Self { exe: "adb".into() }) } else { Err(AdbError::NotFound) }
    }

    pub fn exe(&self) -> &Path {
        &self.exe
    }

    /// `adb [-s serial]` with no console window and stdin closed.
    pub fn command(&self, serial: Option<&str>) -> Command {
        let mut cmd = Command::new(&self.exe);
        platform::no_window(&mut cmd).stdin(Stdio::null());
        if let Some(serial) = serial {
            cmd.args(["-s", serial]);
        }
        cmd
    }

    /// Runs adb to completion; a non-zero exit becomes `AdbError::Failed` with its output.
    pub fn run(&self, serial: Option<&str>, args: &[&str]) -> Result<String, AdbError> {
        self.run_within(serial, args, RUN_TIMEOUT)
    }

    /// `run` with its own time limit.
    pub fn run_within(&self, serial: Option<&str>, args: &[&str], timeout: Duration) -> Result<String, AdbError> {
        let out = self.output(serial, args, timeout)?;
        if out.success {
            Ok(out.stdout)
        } else {
            Err(AdbError::Failed {
                args: args.join(" "),
                output: format!("{}{}", out.stderr.trim(), out.stdout.trim()),
            })
        }
    }

    /// Runs adb and collects its output, killing it after `timeout`: a command for a Wi-Fi
    /// phone that has just left the network can otherwise wait for minutes.
    pub fn output(&self, serial: Option<&str>, args: &[&str], timeout: Duration) -> Result<Output, AdbError> {
        let mut child = self.command(serial).args(args).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
        let read_all = |pipe: Option<Box<dyn Read + Send>>| {
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                if let Some(mut p) = pipe {
                    let _ = p.read_to_end(&mut buf);
                }
                String::from_utf8_lossy(&buf).into_owned()
            })
        };
        let stdout = read_all(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
        let stderr = read_all(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
        let deadline = Instant::now() + timeout;
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err(AdbError::Timeout { args: args.join(" "), after: timeout });
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        Ok(Output {
            success: status.success(),
            stdout: stdout.join().unwrap_or_default(),
            stderr: stderr.join().unwrap_or_default(),
        })
    }

    pub fn devices(&self) -> Result<Vec<Device>, AdbError> {
        Ok(parse_devices(&self.run(None, &["devices", "-l"])?))
    }

    pub(crate) fn track_devices(&self, tx: Sender<DeviceEvent>, poll_period: Duration) -> DeviceTracker {
        let (starter, poller) = (self.clone(), self.clone());
        DeviceTracker::spawn(
            ServerEndpoint::from_env(),
            move || starter.run_within(None, &["start-server"], RUN_TIMEOUT).is_ok(),
            move || poller.devices(),
            tx,
            poll_period,
            TRACK_RETRY,
        )
    }

    pub fn push(&self, serial: &str, local: &Path, remote: &str) -> Result<(), AdbError> {
        self.run(Some(serial), &["push", &local.to_string_lossy(), remote]).map(drop)
    }

    pub fn reverse(&self, serial: &str, remote: &str, local: &str) -> Result<(), AdbError> {
        self.run(Some(serial), &["reverse", remote, local]).map(drop)
    }

    pub fn reverse_remove(&self, serial: &str, remote: &str) -> Result<(), AdbError> {
        self.run(Some(serial), &["reverse", "--remove", remote]).map(drop)
    }

    pub fn forward(&self, serial: &str, local: &str, remote: &str) -> Result<(), AdbError> {
        self.run(Some(serial), &["forward", local, remote]).map(drop)
    }

    pub fn forward_remove(&self, serial: &str, local: &str) -> Result<(), AdbError> {
        self.run(Some(serial), &["forward", "--remove", local]).map(drop)
    }

    /// Runs a device shell command; fails if it exits non-zero.
    pub fn shell(&self, serial: &str, command: &str) -> Result<String, AdbError> {
        self.run(Some(serial), &["shell", command])
    }

    /// `adb connect host:port`. Older adb versions exit 0 even when it fails, so the output
    /// decides.
    pub fn connect(&self, address: &str) -> Result<(), AdbError> {
        self.connect_within(address, RUN_TIMEOUT)
    }

    /// `connect` that gives up after `timeout`; a phone that left the network can keep adb
    /// trying for a long time.
    pub fn connect_within(&self, address: &str, timeout: Duration) -> Result<(), AdbError> {
        let out = self.run_within(None, &["connect", address], timeout)?;
        if out.contains("connected to") && !out.contains("failed") && !out.contains("cannot") {
            Ok(())
        } else {
            Err(AdbError::Failed { args: format!("connect {address}"), output: out.trim().to_string() })
        }
    }

    pub fn disconnect(&self, serial: &str) -> Result<(), AdbError> {
        self.disconnect_within(serial, RUN_TIMEOUT)
    }

    pub fn disconnect_within(&self, serial: &str, timeout: Duration) -> Result<(), AdbError> {
        self.run_within(None, &["disconnect", serial], timeout).map(drop)
    }

    /// Pairs with a phone in "Pair device" mode (Android 11+). Returns the phone's mDNS name
    /// (`adb-<serial>-<id>`), which stays the same across networks and restarts.
    pub fn pair(&self, address: &str, code: &str) -> Result<Option<String>, AdbError> {
        self.pair_within(address, code, RUN_TIMEOUT)
    }

    pub fn pair_within(&self, address: &str, code: &str, timeout: Duration) -> Result<Option<String>, AdbError> {
        let fail = |output: String| AdbError::Failed { args: format!("pair {address}"), output };
        let out = self.run_within(None, &["pair", address, code], timeout).map_err(|e| match e {
            AdbError::Failed { output, .. } => fail(output),
            e => e,
        })?;
        if !out.contains("Successfully paired") {
            return Err(fail(out.trim().to_string()));
        }
        Ok(out.split_once("[guid=").and_then(|(_, g)| g.split(']').next()).map(str::to_string))
    }

    /// Phones announcing wireless debugging on the local network.
    pub fn mdns_services(&self) -> Result<Vec<MdnsService>, AdbError> {
        if let Some(endpoint) = ServerEndpoint::from_env()
            && let Ok(services) = socket_mdns_services(&endpoint, MDNS_SOCKET_TIMEOUT)
        {
            return Ok(services);
        }
        self.mdns_services_within(RUN_TIMEOUT)
    }

    pub fn mdns_services_within(&self, timeout: Duration) -> Result<Vec<MdnsService>, AdbError> {
        Ok(parse_mdns_services(&self.run_within(None, &["mdns", "services"], timeout)?))
    }

    /// Switches a phone connected by cable to plain TCP adb on `port` (lost on reboot).
    pub fn tcpip(&self, serial: &str, port: u16) -> Result<(), AdbError> {
        self.run(Some(serial), &["tcpip", &port.to_string()]).map(drop)
    }

    /// The phone's IPv4 address on Wi-Fi, if it is on Wi-Fi.
    pub fn wifi_ip(&self, serial: &str) -> Option<String> {
        let addr = self.shell(serial, "ip -f inet addr show wlan0").ok().and_then(|o| parse_inet(&o));
        addr.or_else(|| self.shell(serial, "ip route").ok().and_then(|o| parse_route_src(&o)))
    }

    /// The phone's hardware serial (`ro.serialno`), which stays the same across USB, mDNS and
    /// plain-TCP (`ip:5555`) transports. Returns `None` if adb cannot read it within `timeout`.
    pub fn hw_serial(&self, serial: &str, timeout: Duration) -> Option<String> {
        let out = self.output(Some(serial), &["shell", "getprop", "ro.serialno"], timeout).ok()?;
        if !out.success {
            return None;
        }
        let hw = out.stdout.trim();
        (!hw.is_empty()).then(|| hw.to_string())
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ServerEndpoint {
    host: String,
    port: u16,
}

impl ServerEndpoint {
    fn from_env() -> Option<Self> {
        let socket = std::env::var("ADB_SERVER_SOCKET");
        let port = std::env::var("ANDROID_ADB_SERVER_PORT");
        let host = std::env::var("ANDROID_ADB_SERVER_ADDRESS");
        Self::from_config(socket.as_deref().ok(), port.as_deref().ok(), host.as_deref().ok())
    }

    fn from_config(socket: Option<&str>, port: Option<&str>, host: Option<&str>) -> Option<Self> {
        let (host, port) = match socket.filter(|s| !s.is_empty()) {
            None => (host.filter(|h| !h.is_empty()).unwrap_or("127.0.0.1"), server_port(port)),
            Some(socket) => {
                let address = socket.strip_prefix("tcp:")?;
                let (host, port) = address.rsplit_once(':').unwrap_or(("127.0.0.1", address));
                let host = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
                (host, port.parse::<u16>().ok().filter(|&p| p != 0)?)
            }
        };
        (!host.is_empty()).then(|| Self { host: host.into(), port })
    }

    fn connect(&self, timeout: Duration) -> io::Result<TcpStream> {
        let mut error = io::Error::new(io::ErrorKind::AddrNotAvailable, "ADB server address did not resolve");
        for address in (self.host.as_str(), self.port).to_socket_addrs()? {
            match TcpStream::connect_timeout(&address, timeout) {
                Ok(stream) => return Ok(stream),
                Err(err) => error = err,
            }
        }
        Err(error)
    }
}

fn server_port(env: Option<&str>) -> u16 {
    env.and_then(|s| s.parse().ok()).filter(|&port| port != 0).unwrap_or(5037)
}

enum ServiceStatus {
    Okay,
    Rejected(String),
}

fn request_service(stream: &mut TcpStream, service: &str) -> io::Result<ServiceStatus> {
    stream.write_all(format!("{:04x}{service}", service.len()).as_bytes())?;
    let mut status = [0; 4];
    stream.read_exact(&mut status)?;
    match &status {
        b"OKAY" => Ok(ServiceStatus::Okay),
        b"FAIL" => Ok(ServiceStatus::Rejected(required_frame(stream)?)),
        _ => Err(io::Error::new(io::ErrorKind::InvalidData, "invalid ADB service status")),
    }
}

fn read_frame<R: Read>(r: &mut R) -> io::Result<Option<String>> {
    let mut header = [0; 4];
    match r.read_exact(&mut header[..1]) {
        Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        result => result?,
    }
    r.read_exact(&mut header[1..])?;
    let len = str::from_utf8(&header)
        .ok()
        .filter(|s| s.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|s| u16::from_str_radix(s, 16).ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid ADB frame length"))?;
    let mut payload = vec![0; usize::from(len)];
    r.read_exact(&mut payload)?;
    Ok(Some(String::from_utf8_lossy(&payload).into_owned()))
}

fn required_frame(stream: &mut TcpStream) -> io::Result<String> {
    read_frame(stream)?.ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "missing ADB response frame"))
}

fn socket_mdns_services(endpoint: &ServerEndpoint, timeout: Duration) -> io::Result<Vec<MdnsService>> {
    let mut stream = endpoint.connect(timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    match request_service(&mut stream, "host:mdns:services")? {
        ServiceStatus::Okay => Ok(parse_mdns_services(&required_frame(&mut stream)?)),
        ServiceStatus::Rejected(message) => Err(io::Error::other(message)),
    }
}

pub(crate) enum DeviceEvent {
    Devices(Vec<Device>),
    Kick,
}

pub(crate) struct DeviceTracker {
    control: Arc<TrackerControl>,
    thread: Option<JoinHandle<()>>,
}

#[derive(Default)]
struct TrackerState {
    stopped: bool,
    stream: Option<TcpStream>,
}

#[derive(Default)]
struct TrackerControl {
    state: Mutex<TrackerState>,
    wake: Condvar,
}

impl TrackerControl {
    fn stopped(&self) -> bool {
        self.state.lock().unwrap().stopped
    }

    fn wait(&self, delay: Duration) {
        let state = self.state.lock().unwrap();
        drop(self.wake.wait_timeout_while(state, delay, |state| !state.stopped).unwrap());
    }
}

enum TrackOutcome {
    Reconnect,
    Poll,
    Stop,
}

impl DeviceTracker {
    fn spawn(
        endpoint: Option<ServerEndpoint>,
        mut start_server: impl FnMut() -> bool + Send + 'static,
        mut poll: impl FnMut() -> Result<Vec<Device>, AdbError> + Send + 'static,
        tx: Sender<DeviceEvent>,
        poll_period: Duration,
        retry_delays: &'static [Duration],
    ) -> Self {
        let control = Arc::new(TrackerControl::default());
        let worker_control = control.clone();
        let thread = thread::Builder::new().name("adb-track".into()).spawn(move || {
            let control = &worker_control;
            if let Some(endpoint) = endpoint {
                let mut retry = 0;
                while !control.stopped() {
                    let mut connection = endpoint.connect(TRACK_CONNECT_TIMEOUT);
                    if connection.as_ref().is_err_and(|e| e.kind() == io::ErrorKind::ConnectionRefused) {
                        if control.stopped() {
                            return;
                        }
                        if !start_server() {
                            log::debug!("ADB start-server did not succeed");
                        }
                        if control.stopped() {
                            return;
                        }
                        connection = endpoint.connect(TRACK_CONNECT_TIMEOUT);
                        // Keep the last list across an EOF while the daemon comes back.
                        if connection.is_err() && tx.send(DeviceEvent::Devices(Vec::new())).is_err() {
                            return;
                        }
                    }
                    match connection.and_then(|stream| track_stream(stream, control, &tx, &mut retry)) {
                        Ok(TrackOutcome::Stop) => return,
                        Ok(TrackOutcome::Poll) => break,
                        Ok(TrackOutcome::Reconnect) => {}
                        Err(err) if !control.stopped() => log::debug!("ADB device tracker: {err}"),
                        Err(_) => return,
                    }
                    control.wait(retry_delays[retry]);
                    retry = (retry + 1).min(retry_delays.len() - 1);
                }
            }
            while !control.stopped() {
                if tx.send(DeviceEvent::Devices(poll().unwrap_or_default())).is_err() {
                    return;
                }
                control.wait(poll_period);
            }
        }).unwrap();
        Self { control, thread: Some(thread) }
    }
}

fn track_stream(
    mut stream: TcpStream,
    control: &TrackerControl,
    tx: &Sender<DeviceEvent>,
    retry: &mut usize,
) -> io::Result<TrackOutcome> {
    {
        let mut state = control.state.lock().unwrap();
        if state.stopped {
            return Ok(TrackOutcome::Stop);
        }
        // Shut down the blocking socket on Drop. A read timeout could split a frame.
        state.stream = Some(stream.try_clone()?);
    }
    let result = (|| {
        if let ServiceStatus::Rejected(message) = request_service(&mut stream, "host:track-devices-l")? {
            log::debug!("ADB device tracker rejected: {message}");
            return Ok(TrackOutcome::Poll);
        }
        *retry = 0;
        while let Some(frame) = read_frame(&mut stream)? {
            if tx.send(DeviceEvent::Devices(parse_device_lines(&frame))).is_err() {
                return Ok(TrackOutcome::Stop);
            }
        }
        Ok(TrackOutcome::Reconnect)
    })();
    control.state.lock().unwrap().stream = None;
    result
}

impl Drop for DeviceTracker {
    fn drop(&mut self) {
        {
            let mut state = self.control.state.lock().unwrap();
            state.stopped = true;
            if let Some(stream) = state.stream.take() {
                let _ = stream.shutdown(Shutdown::Both);
                #[cfg(windows)]
                cancel_pending_socket_io(&stream);
            }
        }
        self.control.wake.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(windows)]
fn cancel_pending_socket_io(stream: &TcpStream) {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawSocket;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CancelIoEx(handle: *mut c_void, overlapped: *const c_void) -> i32;
    }

    // Winsock can leave an already-blocked recv pending even after shutdown succeeds.
    // SAFETY: stream owns a live socket handle. Null cancels all pending I/O on that socket.
    unsafe { CancelIoEx(stream.as_raw_socket() as *mut c_void, std::ptr::null()) };
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdnsKind {
    /// `_adb-tls-pairing._tcp`: the phone shows a pairing code or scanned a QR code.
    Pairing,
    /// `_adb-tls-connect._tcp`: a phone with wireless debugging on, ready for `adb connect`.
    Connect,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MdnsService {
    /// `adb-<serial>-<id>` for phones, or the name in our QR code while pairing by QR.
    pub name: String,
    pub kind: MdnsKind,
    /// `ip:port`.
    pub address: String,
}

impl MdnsService {
    pub fn ip(&self) -> &str {
        self.address.rsplit_once(':').map_or(&self.address, |(ip, _)| ip)
    }
}

/// Parses `adb mdns services`: `name<TAB>type<TAB>ip:port` per line.
pub fn parse_mdns_services(output: &str) -> Vec<MdnsService> {
    output
        .lines()
        .filter_map(|line| {
            // Names may contain spaces; the type and the address never do.
            let (rest, address) = line.trim_end().rsplit_once(char::is_whitespace)?;
            let (name, kind) = rest.trim_end().rsplit_once(char::is_whitespace)?;
            let kind = match kind.trim_end_matches('.') {
                "_adb-tls-pairing._tcp" => MdnsKind::Pairing,
                "_adb-tls-connect._tcp" => MdnsKind::Connect,
                _ => return None,
            };
            let name = name.trim();
            (!name.is_empty() && address.contains(':')).then(|| MdnsService { name: name.into(), kind, address: address.into() })
        })
        .collect()
}

/// `inet 192.168.1.20/24 brd …` → `192.168.1.20`.
fn parse_inet(output: &str) -> Option<String> {
    output.split_whitespace().skip_while(|w| *w != "inet").nth(1).and_then(|a| a.split('/').next()).map(str::to_string)
}

/// `192.168.1.0/24 dev wlan0 proto kernel scope link src 192.168.1.20` → `192.168.1.20`.
fn parse_route_src(output: &str) -> Option<String> {
    let line = output.lines().find(|l| l.contains("wlan"))?;
    line.split_whitespace().skip_while(|w| *w != "src").nth(1).map(str::to_string)
}

/// Ready USB devices when two or more are connected and automatic mode cannot tell which one
/// is the phone. Empty when zero or one ready USB device is attached.
pub fn usb_choices<'a>(devices: impl IntoIterator<Item = &'a Device>) -> Vec<&'a Device> {
    let usb: Vec<&Device> = devices.into_iter().filter(|d| d.is_ready() && !d.is_wifi()).collect();
    if usb.len() >= 2 { usb } else { Vec::new() }
}

/// The phone to use. A picked phone is used only when it is ready: another phone never takes
/// its place while it is away. With no pick (`None`), the sole ready USB phone, none when two
/// or more ready USB devices are connected (so the user picks via `usb_choices`), else the
/// first ready one on Wi-Fi.
pub fn choose<'a>(devices: impl IntoIterator<Item = &'a Device>, preferred: Option<&str>) -> Option<&'a Device> {
    let ready: Vec<&Device> = devices.into_iter().filter(|d| d.is_ready()).collect();
    match preferred {
        Some(p) => ready.into_iter().find(|d| d.serial == p),
        None => {
            let mut usb = ready.iter().copied().filter(|d| !d.is_wifi());
            match (usb.next(), usb.next()) {
                (Some(one), None) => Some(one),
                (Some(_), Some(_)) => None, // several on the cable: user picks (usb_choices)
                (None, _) => ready.first().copied(), // Wi-Fi only: unchanged
            }
        }
    }
}

/// States `adb devices` prints after the serial. mDNS serials can contain spaces
/// (`adb-R58N-AbCd (2)._adb-tls-connect._tcp`), so the state word is what ends the serial.
const STATES: [&str; 11] = [
    "device", "offline", "unauthorized", "authorizing", "connecting", "bootloader", "recovery",
    "sideload", "rescue", "host", "unknown",
];

/// Parses `adb devices -l`.
pub fn parse_devices(output: &str) -> Vec<Device> {
    let mut remaining = output;
    while let Some((line, rest)) = remaining.split_once('\n') {
        if line.starts_with("List of devices attached") {
            return parse_device_lines(rest);
        }
        remaining = rest;
    }
    Vec::new()
}

pub(crate) fn parse_device_lines(text: &str) -> Vec<Device> {
    text.lines().filter_map(parse_device_line).collect()
}

fn parse_device_line(line: &str) -> Option<Device> {
    let words = words_with_offsets(line);
    // The first word is always part of the serial, even if it happens to be "device".
    let at = (1..words.len()).find(|&i| {
        let w = words[i].1;
        STATES.contains(&w) || (w == "no" && words.get(i + 1).is_some_and(|n| n.1 == "permissions"))
    })?;
    let serial = line[..words[at].0].trim().to_string();
    // "no permissions (...)" has spaces; the state is everything up to the first key:value.
    let mut state = Vec::new();
    let mut model = None;
    let mut transport_id = None;
    for &(_, w) in &words[at..] {
        if let Some(m) = w.strip_prefix("model:") {
            model = Some(m.replace('_', " "));
        } else if let Some(tid) = w.strip_prefix("transport_id:") {
            transport_id = (!tid.is_empty()).then(|| tid.to_string());
        } else if !is_property(w) && model.is_none() && state.len() < 8 {
            state.push(w);
        }
    }
    Some(Device { serial, state: state.join(" "), model, transport_id })
}

/// `usb:1-1`, `product:x`, `transport_id:7`…
fn is_property(word: &str) -> bool {
    word.split_once(':').is_some_and(|(k, _)| !k.is_empty() && k.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'))
}

fn words_with_offsets(line: &str) -> Vec<(usize, &str)> {
    let mut words = Vec::new();
    let mut start = None;
    for (i, c) in line.char_indices() {
        match (c.is_whitespace(), start) {
            (true, Some(s)) => {
                words.push((s, &line[s..i]));
                start = None;
            }
            (false, None) => start = Some(i),
            _ => {}
        }
    }
    if let Some(s) = start {
        words.push((s, &line[s..]));
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::{self, Receiver};

    const TEST_WAIT: Duration = Duration::from_secs(10);
    const TEST_DROP_LIMIT: Duration = Duration::from_secs(1);
    const TEST_RETRY: &[Duration] = &[Duration::from_millis(10), Duration::from_millis(20)];

    fn test_server() -> (TcpListener, ServerEndpoint) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = ServerEndpoint { host: "127.0.0.1".into(), port: listener.local_addr().unwrap().port() };
        (listener, endpoint)
    }

    fn expect_request(listener: &TcpListener, expected: &[u8]) -> TcpStream {
        listener.set_nonblocking(true).unwrap();
        let deadline = Instant::now() + TEST_WAIT;
        let (mut stream, _) = loop {
            match listener.accept() {
                Err(err) if err.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(5));
                }
                result => break result.unwrap(),
            }
        };
        stream.set_nonblocking(false).unwrap();
        stream.set_read_timeout(Some(TEST_WAIT)).unwrap();
        let mut request = vec![0; expected.len()];
        stream.read_exact(&mut request).unwrap();
        assert_eq!(request, expected);
        stream
    }

    fn next_devices(rx: &Receiver<DeviceEvent>) -> Vec<Device> {
        let DeviceEvent::Devices(devices) = rx.recv_timeout(TEST_WAIT).unwrap() else { panic!("expected devices") };
        devices
    }

    #[test]
    fn parses_headerless_tracking_payload() {
        let devices = parse_device_lines(
            "834ee2d7 device usb:1-1 product:PHK110 model:OnePlus_11R device:OP5913L1 transport_id:4\n\
             adb-834ee2d7-Xy1AbC (2)._adb-tls-connect._tcp device model:OnePlus_11R transport_id:7\n\
             ABC123 no permissions (missing udev rules?) usb:1-2 transport_id:9\n",
        );
        assert_eq!(devices.len(), 3);
        assert_eq!(devices[0].serial, "834ee2d7");
        assert_eq!(devices[0].transport_id.as_deref(), Some("4"));
        assert_eq!(devices[0].model.as_deref(), Some("OnePlus 11R"));
        assert_eq!(devices[1].serial, "adb-834ee2d7-Xy1AbC (2)._adb-tls-connect._tcp");
        assert!(devices[1].is_ready() && devices[1].is_wifi());
        assert!(devices[2].lacks_permissions());
        assert!(parse_device_lines("").is_empty());
    }

    #[test]
    fn reads_complete_hex_frames_even_when_split_into_single_bytes() {
        struct ByteAtATime<R>(R);
        impl<R: Read> Read for ByteAtATime<R> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                let len = buf.len().min(1);
                self.0.read(&mut buf[..len])
            }
        }

        let mut frames = &b"0000"[..];
        assert_eq!(read_frame(&mut frames).unwrap(), Some(String::new()));
        assert_eq!(read_frame(&mut frames).unwrap(), None);
        for (prefix, len) in [("0059", 89), ("005A", 90), ("005a", 90)] {
            let payload = "x".repeat(len);
            let frame = format!("{prefix}{payload}");
            assert_eq!(read_frame(&mut ByteAtATime(frame.as_bytes())).unwrap(), Some(payload));
        }
        for invalid in [b"00zz", b"+003"] {
            assert_eq!(read_frame(&mut &invalid[..]).unwrap_err().kind(), io::ErrorKind::InvalidData);
        }
        for mut partial in [b"00".as_slice(), b"0003ab".as_slice()] {
            assert_eq!(read_frame(&mut partial).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        }
    }

    #[test]
    fn tracker_emits_frames_and_reconnects_without_an_empty_list_on_eof() {
        let (listener, endpoint) = test_server();
        let (tx, rx) = mpsc::channel();
        let starts = Arc::new(AtomicUsize::new(0));
        let start_count = starts.clone();
        let _tracker = DeviceTracker::spawn(Some(endpoint), move || {
            start_count.fetch_add(1, Ordering::Relaxed);
            true
        }, || panic!("unexpected poll"), tx, TEST_WAIT, TEST_RETRY);
        let server = thread::spawn(move || {
            let mut first = expect_request(&listener, b"0014host:track-devices-l");
            first.write_all(b"OKAY0009a device\n000ab offline\n").unwrap();
            drop(first);
            let mut second = expect_request(&listener, b"0014host:track-devices-l");
            second.write_all(b"OKAY0009c device\n").unwrap();
            // Hold the listener through the assertion so a third connect cannot be refused.
            listener
        });
        for (serial, state) in [("a", "device"), ("b", "offline"), ("c", "device")] {
            let devices = next_devices(&rx);
            assert_eq!(devices.len(), 1);
            assert_eq!(devices[0].serial, serial);
            assert_eq!(devices[0].state, state);
        }
        let _listener = server.join().unwrap();
        assert!(rx.try_recv().is_err());
        assert_eq!(starts.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn refused_connection_starts_server_once_and_then_tracks() {
        let (listener, endpoint) = test_server();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let (startup, started) = mpsc::channel();
        let (tx, rx) = mpsc::channel();
        let starts = Arc::new(AtomicUsize::new(0));
        let start_count = starts.clone();
        let _tracker = DeviceTracker::spawn(Some(endpoint), move || {
            assert_eq!(start_count.fetch_add(1, Ordering::Relaxed), 0);
            startup.send(TcpListener::bind(address).unwrap()).unwrap();
            true
        }, || panic!("unexpected poll"), tx, TEST_WAIT, TEST_RETRY);
        let listener = started.recv_timeout(TEST_WAIT).unwrap();
        let mut stream = expect_request(&listener, b"0014host:track-devices-l");
        stream.write_all(b"OKAY0009a device\n").unwrap();
        assert_eq!(next_devices(&rx)[0].serial, "a");
        assert_eq!(starts.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn failed_reconnect_after_start_emits_empty_and_drop_interrupts_backoff() {
        let (listener, endpoint) = test_server();
        drop(listener);
        let (tx, rx) = mpsc::channel();
        let starts = Arc::new(AtomicUsize::new(0));
        let start_count = starts.clone();
        let tracker = DeviceTracker::spawn(
            Some(endpoint),
            move || {
                start_count.fetch_add(1, Ordering::Relaxed);
                false
            },
            || panic!("unexpected poll"),
            tx,
            TEST_WAIT,
            &[TEST_WAIT],
        );
        assert!(next_devices(&rx).is_empty());
        assert_eq!(starts.load(Ordering::Relaxed), 1);
        let start = Instant::now();
        drop(tracker);
        let shutdown_time = start.elapsed();
        assert!(shutdown_time < TEST_DROP_LIMIT, "drop took {shutdown_time:?}");
    }

    #[test]
    fn rejected_tracker_service_polls_without_reconnecting() {
        let (listener, endpoint) = test_server();
        let (tx, rx) = mpsc::channel();
        let _tracker = DeviceTracker::spawn(
            Some(endpoint),
            || panic!("unexpected server start"),
            || Ok(parse_device_lines("a device\n")),
            tx,
            Duration::from_millis(10),
            TEST_RETRY,
        );
        let mut stream = expect_request(&listener, b"0014host:track-devices-l");
        stream.write_all(b"FAIL0010unknown service!").unwrap();
        drop(stream);
        assert_eq!(next_devices(&rx)[0].serial, "a");
        assert_eq!(next_devices(&rx)[0].serial, "a");
        assert_eq!(listener.accept().unwrap_err().kind(), io::ErrorKind::WouldBlock);
    }

    #[test]
    fn tracker_drop_interrupts_a_blocked_frame_read() {
        let (listener, endpoint) = test_server();
        let (tx, rx) = mpsc::channel();
        let tracker = DeviceTracker::spawn(
            Some(endpoint), || panic!("unexpected server start"), || panic!("unexpected poll"), tx, TEST_WAIT, TEST_RETRY,
        );
        let mut stream = expect_request(&listener, b"0014host:track-devices-l");
        stream.write_all(b"OKAY0000").unwrap();
        assert!(next_devices(&rx).is_empty());
        let (done, wait) = mpsc::channel();
        let peer = thread::spawn(move || {
            let _ = wait.recv_timeout(Duration::from_secs(5));
            drop(stream);
        });
        thread::sleep(Duration::from_millis(20));
        let start = Instant::now();
        drop(tracker);
        let shutdown_time = start.elapsed();
        let _ = done.send(());
        peer.join().unwrap();
        assert!(shutdown_time < TEST_DROP_LIMIT, "drop took {shutdown_time:?}");
    }

    #[test]
    fn selects_adb_server_port_and_supports_only_tcp_sockets() {
        for (value, expected) in [(None, 5037), (Some("5038"), 5038), (Some("0"), 5037), (Some("x"), 5037), (Some("70000"), 5037)] {
            assert_eq!(server_port(value), expected);
        }
        for socket in ["tcp:5038", "tcp:127.0.0.1:5038"] {
            let endpoint = ServerEndpoint::from_config(Some(socket), Some("5039"), None).unwrap();
            assert_eq!(endpoint, ServerEndpoint { host: "127.0.0.1".into(), port: 5038 });
        }
        let endpoint = ServerEndpoint::from_config(None, Some("5038"), Some("adb-host")).unwrap();
        assert_eq!(endpoint, ServerEndpoint { host: "adb-host".into(), port: 5038 });
        for socket in ["localfilesystem:/tmp/adb", "tcp:0", "tcp:localhost:bad"] {
            assert!(ServerEndpoint::from_config(Some(socket), None, None).is_none());
        }
    }

    #[test]
    fn mdns_socket_request_reads_one_frame_including_an_empty_list() {
        let (listener, endpoint) = test_server();
        let server = thread::spawn(move || {
            let mut stream = expect_request(&listener, b"0012host:mdns:services");
            let services = "adb-1-x\t_adb-tls-connect._tcp\t192.168.1.20:37899\n";
            write!(stream, "OKAY{:04x}{services}", services.len()).unwrap();
            let mut stream = expect_request(&listener, b"0012host:mdns:services");
            stream.write_all(b"OKAY0000").unwrap();
        });
        let services = socket_mdns_services(&endpoint, TEST_WAIT).unwrap();
        assert_eq!(services.len(), 1);
        assert_eq!(services[0].name, "adb-1-x");
        assert_eq!(services[0].address, "192.168.1.20:37899");
        assert!(socket_mdns_services(&endpoint, TEST_WAIT).unwrap().is_empty());
        server.join().unwrap();
    }

    #[test]
    fn parses_device_list() {
        let out = "* daemon started successfully\n\
            List of devices attached\n\
            834ee2d7               device product:PHK110 model:PHK110 device:OP5913L1 transport_id:4\n\
            192.168.1.20:5555      device product:x model:Pixel_8 device:shiba transport_id:7\n\
            R58N1234               unauthorized usb:1-1 transport_id:9\n\
            \n";
        let devices = parse_devices(out);
        assert_eq!(devices.len(), 3);
        assert_eq!(devices[0].serial, "834ee2d7");
        assert!(devices[0].is_ready() && !devices[0].is_wifi());
        assert_eq!(devices[0].model.as_deref(), Some("PHK110"));
        assert_eq!(devices[1].model.as_deref(), Some("Pixel 8"));
        assert!(devices[1].is_wifi());
        assert_eq!(devices[2].state, "unauthorized");
        assert!(!devices[2].is_ready());
    }

    #[test]
    fn mdns_serials_with_spaces() {
        let out = "List of devices attached
            adb-834ee2d7-Xy1AbC (2)._adb-tls-connect._tcp device product:PHK110 model:PHK110 device:OP5913L1 transport_id:3
            adb-834ee2d7-Xy1AbC._adb-tls-connect._tcp offline transport_id:4
            device                 device product:p model:Odd_Serial transport_id:5
            ABC123                 no permissions (missing udev rules? user is in the plugdev group); see [http://x] usb:1-2 transport_id:6
";
        let devices = parse_devices(out);
        assert_eq!(devices.len(), 4);
        assert_eq!(devices[0].serial, "adb-834ee2d7-Xy1AbC (2)._adb-tls-connect._tcp");
        assert!(devices[0].is_ready() && devices[0].is_wifi());
        assert_eq!(devices[0].model.as_deref(), Some("PHK110"));
        assert_eq!(devices[1].serial, "adb-834ee2d7-Xy1AbC._adb-tls-connect._tcp");
        assert_eq!(devices[1].state, "offline");
        assert_eq!(devices[2].serial, "device");
        assert!(devices[2].is_ready());
        assert_eq!(devices[3].serial, "ABC123");
        assert!(devices[3].state.starts_with("no permissions"));
        assert!(devices[3].lacks_permissions() && !devices[0].lacks_permissions());
        assert!(!devices[3].is_ready());
    }

    #[test]
    fn mdns_list() {
        let out = "List of discovered mdns services\n\
            adb-834ee2d7-Xy1AbC\t_adb-tls-connect._tcp\t192.168.1.20:37899\n\
            plugcam-k3j9\t_adb-tls-pairing._tcp.\t192.168.1.20:41234\n\
            adb-834ee2d7-Xy1AbC (2)\t_adb-tls-connect._tcp\t192.168.1.21:5555\n\
            something\t_other._tcp\t1.2.3.4:1\n";
        let s = parse_mdns_services(out);
        assert_eq!(s.len(), 3);
        assert_eq!(
            s[0],
            MdnsService { name: "adb-834ee2d7-Xy1AbC".into(), kind: MdnsKind::Connect, address: "192.168.1.20:37899".into() }
        );
        assert_eq!(s[1].kind, MdnsKind::Pairing);
        assert_eq!(s[1].name, "plugcam-k3j9");
        assert_eq!(s[1].ip(), "192.168.1.20");
        assert_eq!(s[2].name, "adb-834ee2d7-Xy1AbC (2)");
        assert!(parse_mdns_services("List of discovered mdns services\n").is_empty());
    }

    #[test]
    fn phone_ip() {
        let addr = "37: wlan0: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500\n    inet 192.168.1.20/24 brd 192.168.1.255 scope global wlan0\n";
        assert_eq!(parse_inet(addr).as_deref(), Some("192.168.1.20"));
        assert_eq!(parse_inet(""), None);
        let route = "10.0.0.0/8 dev rmnet0 src 10.1.2.3\n192.168.1.0/24 dev wlan0 proto kernel scope link src 192.168.1.20\n";
        assert_eq!(parse_route_src(route).as_deref(), Some("192.168.1.20"));
    }

    #[test]
    fn choose_keeps_the_picked_phone() {
        let d = |serial: &str, state: &str| Device { serial: serial.into(), state: state.into(), model: None, transport_id: None };
        let list = [d("1.2.3.4:5555", "device"), d("abc", "unauthorized"), d("usb1", "device")];
        assert_eq!(choose(&list, None).unwrap().serial, "usb1");
        assert!(usb_choices(&list).is_empty());
        assert_eq!(choose(&list, Some("1.2.3.4:5555")).unwrap().serial, "1.2.3.4:5555");
        assert_eq!(choose(&list, Some("usb1")).unwrap().serial, "usb1");
        // Not ready or gone: wait for the picked phone instead of taking another one.
        assert!(choose(&list, Some("abc")).is_none());
        assert!(choose(&list, Some("gone")).is_none());
        assert!(choose(&list[1..2], None).is_none());
    }

    #[test]
    fn choose_waits_for_pick_when_multiple_ready_usb_devices_are_connected() {
        let d = |serial: &str, state: &str| Device { serial: serial.into(), state: state.into(), model: None, transport_id: None };
        // Single USB device: picked immediately, no choices.
        let one_usb = [d("usb1", "device")];
        assert_eq!(choose(&one_usb, None).unwrap().serial, "usb1");
        assert!(usb_choices(&one_usb).is_empty());

        // Single USB + Wi-Fi: USB wins, no choices.
        let usb_and_wifi = [d("1.2.3.4:5555", "device"), d("usb1", "device")];
        assert_eq!(choose(&usb_and_wifi, None).unwrap().serial, "usb1");
        assert!(usb_choices(&usb_and_wifi).is_empty());

        // Two ready USB devices in auto mode: do not guess, expose both in usb_choices.
        let two_usb = [d("usb1", "device"), d("quest3", "device")];
        assert!(choose(&two_usb, None).is_none());
        let choices: Vec<&str> = usb_choices(&two_usb).into_iter().map(|dev| dev.serial.as_str()).collect();
        assert_eq!(choices, vec!["usb1", "quest3"]);
        // Explicit pick still selects the chosen USB device.
        assert_eq!(choose(&two_usb, Some("quest3")).unwrap().serial, "quest3");

        // Two ready USB + unauthorized USB + Wi-Fi: only the two ready USB devices are offered.
        let mixed = [d("1.2.3.4:5555", "device"), d("usb1", "device"), d("unauth", "unauthorized"), d("quest3", "device")];
        assert!(choose(&mixed, None).is_none());
        let mixed_choices: Vec<&str> = usb_choices(&mixed).into_iter().map(|dev| dev.serial.as_str()).collect();
        assert_eq!(mixed_choices, vec!["usb1", "quest3"]);

        // Wi-Fi only (even multiple): unchanged, first ready Wi-Fi device is chosen.
        let wifi_only = [d("1.2.3.4:5555", "device"), d("1.2.3.5:5555", "device")];
        assert_eq!(choose(&wifi_only, None).unwrap().serial, "1.2.3.4:5555");
        assert!(usb_choices(&wifi_only).is_empty());
    }

    #[test]
    fn empty_list() {
        assert!(parse_devices("List of devices attached\n\n").is_empty());
    }
}
