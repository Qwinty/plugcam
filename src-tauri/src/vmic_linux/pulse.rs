//! PulseAudio's native control socket and module-pipe-source PCM transport.

use std::env;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::audio::{AudioBus, RATE};

use super::{DEVICE_ID, DEVICE_NAME};

const VERSION: u32 = 32;
const VERSION_MASK: u32 = 0x0000_ffff;
const COOKIE_BYTES: usize = 256;
const DESCRIPTOR_BYTES: usize = 20;
const MAX_PACKET: usize = 16 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(2);
const WSLSOCKET: &str = "/mnt/wslg/PulseServer";
const WSL_NATIVE: &str = "/mnt/wslg/runtime-dir/pulse/native";
const MODULE: &str = "module-pipe-source";
const OWNER: &str = "plugcam.owner=1";
const LATENCY_MS: u64 = 20;
const PERIOD: Duration = Duration::from_millis(LATENCY_MS);
const FRAMES: usize = RATE as usize * LATENCY_MS as usize / 1000;
const SAMPLE_BYTES: usize = size_of::<f32>();

#[derive(Debug, Clone, Copy)]
#[repr(u32)]
enum Command {
    Auth = 8,
    SetClientName = 9,
    GetServerInfo = 20,
    GetModuleInfoList = 26,
    SetDefaultSource = 45,
    LoadModule = 51,
    UnloadModule = 52,
}

#[derive(Debug, thiserror::Error)]
pub(super) enum Error {
    #[error("{0}")]
    Io(#[from] io::Error),
    #[error("invalid PulseAudio native packet")]
    Protocol,
    #[error("{0}")]
    Message(String),
    #[error("{command}: {reason} (PA error {code})")]
    Server { command: String, reason: &'static str, code: u32 },
}

#[derive(Debug, PartialEq)]
enum Tag<'a> {
    U32(u32),
    U8(u8),
    String(Option<&'a str>),
    Arbitrary(&'a [u8]),
    Boolean(bool),
    Proplist(Vec<(&'a str, &'a [u8])>),
}

impl Tag<'_> {
    fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Self::U32(value) => {
                out.push(b'L');
                out.extend(value.to_be_bytes());
            }
            Self::U8(value) => out.extend([b'B', *value]),
            Self::String(Some(value)) => {
                out.push(b't');
                out.extend(value.as_bytes());
                out.push(0);
            }
            Self::String(None) => out.push(b'N'),
            Self::Arbitrary(value) => {
                out.push(b'x');
                out.extend((value.len() as u32).to_be_bytes());
                out.extend_from_slice(value);
            }
            Self::Boolean(value) => out.push(if *value { b'1' } else { b'0' }),
            Self::Proplist(entries) => {
                out.push(b'P');
                for (key, value) in entries {
                    Self::String(Some(key)).encode(out);
                    Self::U32(value.len() as u32).encode(out);
                    Self::Arbitrary(value).encode(out);
                }
                Self::String(None).encode(out);
            }
        }
    }
}

struct Tags<'a>(&'a [u8]);

impl<'a> Tags<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], Error> {
        let (value, rest) = self.0.split_at_checked(len).ok_or(Error::Protocol)?;
        self.0 = rest;
        Ok(value)
    }

    fn byte(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }

    fn expect(&mut self, byte: u8) -> Result<(), Error> {
        if self.byte()? == byte { Ok(()) } else { Err(Error::Protocol) }
    }

    fn raw_u32(&mut self) -> Result<u32, Error> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u32(&mut self) -> Result<u32, Error> {
        self.expect(b'L')?;
        self.raw_u32()
    }

    fn string(&mut self) -> Result<Option<&'a str>, Error> {
        match self.byte()? {
            b'N' => Ok(None),
            b't' => {
                let end = self.0.iter().position(|&b| b == 0).ok_or(Error::Protocol)?;
                let value = self.take(end + 1)?;
                Ok(Some(std::str::from_utf8(&value[..end]).map_err(|_| Error::Protocol)?))
            }
            _ => Err(Error::Protocol),
        }
    }

    fn arbitrary(&mut self) -> Result<&'a [u8], Error> {
        self.expect(b'x')?;
        let len = self.raw_u32()?;
        self.take(len as usize)
    }

    fn read(&mut self) -> Result<Tag<'a>, Error> {
        match self.0.first() {
            Some(b'L') => self.u32().map(Tag::U32),
            Some(b't' | b'N') => self.string().map(Tag::String),
            Some(b'x') => self.arbitrary().map(Tag::Arbitrary),
            Some(b'B') => {
                self.byte()?;
                self.byte().map(Tag::U8)
            }
            Some(b'0' | b'1') => Ok(Tag::Boolean(self.byte()? == b'1')),
            Some(b'P') => {
                self.byte()?;
                let mut entries = Vec::new();
                while let Some(key) = self.string()? {
                    let len = self.u32()?;
                    let value = self.arbitrary()?;
                    if value.len() != len as usize {
                        return Err(Error::Protocol);
                    }
                    entries.push((key, value));
                }
                Ok(Tag::Proplist(entries))
            }
            _ => Err(Error::Protocol),
        }
    }
}

struct Connection {
    socket: UnixStream,
    tag: u32,
    path: PathBuf,
}

impl Connection {
    fn connect() -> Result<Self, Error> {
        let path = server_socket();
        let socket = UnixStream::connect(&path)
            .map_err(|error| Error::Message(format!("connect to {}: {error}", path.display())))?;
        socket.set_read_timeout(Some(TIMEOUT))?;
        socket.set_write_timeout(Some(TIMEOUT))?;
        let mut connection = Self { socket, tag: 0, path };
        let auth = connection.request(Command::Auth, &[Tag::U32(VERSION), Tag::Arbitrary(&cookie())])?;
        let version = Tags(&auth).u32()? & VERSION_MASK;
        if version < VERSION {
            return Err(Error::Message(format!("native protocol {version} is older than {VERSION}")));
        }
        let reply =
            connection.request(Command::SetClientName, &[Tag::Proplist(vec![("application.name", b"Plugcam\0")])])?;
        Tags(&reply).u32()?;
        Ok(connection)
    }

    fn request(&mut self, command: Command, fields: &[Tag<'_>]) -> Result<Vec<u8>, Error> {
        const REPLY: u32 = 2;
        const ERROR: u32 = 0;
        self.tag = self.tag.wrapping_add(1);
        let mut packet = vec![0; DESCRIPTOR_BYTES];
        Tag::U32(command as u32).encode(&mut packet);
        Tag::U32(self.tag).encode(&mut packet);
        for field in fields {
            field.encode(&mut packet);
        }
        let len = (packet.len() - DESCRIPTOR_BYTES) as u32;
        packet[..4].copy_from_slice(&len.to_be_bytes());
        packet[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
        self.socket.write_all(&packet)?;

        let mut descriptor = [0; DESCRIPTOR_BYTES];
        self.socket.read_exact(&mut descriptor)?;
        let len = u32::from_be_bytes(descriptor[..4].try_into().unwrap()) as usize;
        if !(10..=MAX_PACKET).contains(&len) || descriptor[4..8] != [0xff; 4] || descriptor[8..] != [0; 12] {
            return Err(Error::Protocol);
        }
        let mut reply = vec![0; len];
        self.socket.read_exact(&mut reply)?;
        let mut fields = Tags(&reply);
        let kind = fields.u32()?;
        if fields.u32()? != self.tag {
            return Err(Error::Protocol);
        }
        match kind {
            REPLY => Ok(reply.split_off(10)),
            ERROR => {
                let code = fields.u32()?;
                let reason = match code {
                    1 => "access denied",
                    5 => "no such entity",
                    14 => "module initialization failed",
                    19 => "operation not supported",
                    _ => "request rejected",
                };
                Err(Error::Server { command: format!("{command:?}"), reason, code })
            }
            _ => Err(Error::Protocol),
        }
    }

    fn default_source(&mut self) -> Result<Option<String>, Error> {
        let reply = self.request(Command::GetServerInfo, &[])?;
        let mut fields = Tags(&reply);
        for _ in 0..4 {
            fields.string()?;
        }
        fields.expect(b'a')?; // sample specification: format, channels, rate
        fields.take(6)?;
        fields.string()?; // default sink
        Ok(fields.string()?.map(str::to_owned))
    }

    fn owned_modules(&mut self) -> Result<Vec<u32>, Error> {
        let reply = self.request(Command::GetModuleInfoList, &[])?;
        let mut fields = Tags(&reply);
        let mut modules = Vec::new();
        while !fields.0.is_empty() {
            let index = fields.u32()?;
            let name = fields.string()?;
            let args = fields.string()?;
            fields.u32()?; // use count
            if !matches!(fields.read()?, Tag::Proplist(_)) {
                return Err(Error::Protocol);
            }
            if owned_module(name, args) {
                modules.push(index);
            }
        }
        Ok(modules)
    }

    fn unload(&mut self, index: u32) -> Result<(), Error> {
        self.request(Command::UnloadModule, &[Tag::U32(index)])?;
        Ok(())
    }
}

fn owned_module(name: Option<&str>, args: Option<&str>) -> bool {
    name == Some(MODULE)
        && args.is_some_and(|args| {
            args.split(|c: char| c.is_ascii_whitespace() || c == '\'' || c == '"').any(|arg| arg == OWNER)
        })
}

fn server_socket() -> PathBuf {
    if let Some(server) = env::var_os("PULSE_SERVER") {
        let bytes = server.as_bytes();
        if let Some(path) = bytes.strip_prefix(b"unix:").filter(|path| !path.is_empty()) {
            return PathBuf::from(std::ffi::OsStr::from_bytes(path));
        }
        let path = PathBuf::from(server);
        if path.is_absolute() {
            return path;
        }
    }
    let runtime = env::var_os("XDG_RUNTIME_DIR").filter(|dir| !dir.is_empty()).map_or_else(
        // SAFETY: geteuid has no preconditions.
        || PathBuf::from(format!("/run/user/{}", unsafe { libc::geteuid() })),
        PathBuf::from,
    );
    let path = runtime.join("pulse/native");
    if !path.exists() && Path::new(WSL_NATIVE).exists() { PathBuf::from(WSL_NATIVE) } else { path }
}

fn cookie() -> [u8; COOKIE_BYTES] {
    let home = env::var_os("HOME").map(PathBuf::from);
    [
        env::var_os("PULSE_COOKIE").map(PathBuf::from),
        home.as_ref().map(|home| home.join(".config/pulse/cookie")),
        home.map(|home| home.join(".pulse-cookie")),
    ]
    .into_iter()
    .flatten()
    .find_map(|path| fs::read(path).ok()?.try_into().ok())
    .unwrap_or([0; COOKIE_BYTES])
}

fn fifo_path(socket: &Path) -> PathBuf {
    let file = format!("plugcam-mic-{}.fifo", std::process::id());
    // WSLg's PulseAudio runs in the system distro's mount namespace.
    if socket == Path::new(WSLSOCKET) || socket == Path::new(WSL_NATIVE) {
        return Path::new(WSL_NATIVE).with_file_name(file);
    }
    env::var_os("XDG_RUNTIME_DIR").filter(|dir| !dir.is_empty()).map_or_else(
        // SAFETY: geteuid has no preconditions.
        || PathBuf::from(format!("/tmp/plugcam-mic-{}-{}.fifo", unsafe { libc::geteuid() }, std::process::id())),
        |dir| PathBuf::from(dir).join(file),
    )
}

struct LoadedSource {
    connection: Connection,
    index: u32,
    path: PathBuf,
}

impl LoadedSource {
    fn load(mut connection: Connection) -> Result<Self, Error> {
        let path = fifo_path(&connection.path);
        let file = path.to_str().ok_or_else(|| Error::Message("PulseAudio FIFO path is not UTF-8".into()))?;
        // PulseAudio's modargs parser unescapes quotes and backslashes inside a quoted value.
        let file = file.replace('\\', "\\\\").replace('"', "\\\"");
        let args = format!(
            "source_name={DEVICE_ID} file=\"{file}\" format=float32le rate={RATE} channels=1 \
             source_properties='device.description=\"{DEVICE_NAME}\" {OWNER}'"
        );
        let reply = connection.request(Command::LoadModule, &[Tag::String(Some(MODULE)), Tag::String(Some(&args))])?;
        let index = Tags(&reply).u32()?;
        Ok(Self { connection, index, path })
    }

    fn fifo(&self) -> Result<File, Error> {
        // module-pipe-source creates the FIFO itself and rejects an existing path.
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(&self.path)?;
        let info = file.metadata()?;
        // SAFETY: geteuid has no preconditions.
        if !info.file_type().is_fifo() || info.uid() != unsafe { libc::geteuid() } {
            return Err(Error::Message(format!("not a FIFO owned by this user: {}", self.path.display())));
        }
        file.set_permissions(Permissions::from_mode(0o600))?;
        // SAFETY: fcntl takes a byte count for F_SETPIPE_SZ on this live FIFO fd.
        unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETPIPE_SZ, 4096) };
        Ok(file)
    }
}

impl Drop for LoadedSource {
    fn drop(&mut self) {
        if let Err(error) = self.connection.unload(self.index) {
            log::debug!("Unload PulseAudio module {}: {error}", self.index);
        }
        // PulseAudio also unlinks it when the module's deferred unload completes.
        let _ = fs::remove_file(&self.path);
    }
}

pub(super) struct Source {
    writer: Option<JoinHandle<()>>,
    stop: Arc<AtomicBool>,
    lost: Arc<OnceLock<String>>,
    _module: LoadedSource,
}

impl Source {
    pub(super) fn open(bus: Arc<AudioBus>) -> Result<Self, Error> {
        let mut connection = Connection::connect()?;
        for index in connection.owned_modules()? {
            connection.unload(index)?;
        }
        let default = connection.default_source()?.filter(|name| !name.is_empty());
        let mut module = LoadedSource::load(connection)?;
        if let Some(default) = default
            && module.connection.default_source()?.as_deref() != Some(&default)
        {
            module.connection.request(Command::SetDefaultSource, &[Tag::String(Some(&default))])?;
        }
        let file = module.fifo().map_err(|error| Error::Message(format!("open {}: {error}", module.path.display())))?;
        let control = module.connection.socket.try_clone()?;
        let stop = Arc::new(AtomicBool::new(false));
        let lost = Arc::new(OnceLock::new());
        let stop_writer = stop.clone();
        let writer_lost = lost.clone();
        let writer = thread::Builder::new().name("plugcam-pulse-mic".into()).spawn(move || {
            if let Err(error) = write_audio(file, control, &bus, &stop_writer) {
                let _ = writer_lost.set(error.to_string());
            }
        })?;
        Ok(Self { writer: Some(writer), stop, lost, _module: module })
    }

    pub(super) fn lost(&self) -> Option<String> {
        self.lost.get().cloned()
    }

    pub(super) fn latency_ms(&self) -> f32 {
        LATENCY_MS as f32
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(writer) = self.writer.take() {
            writer.thread().unpark();
            let _ = writer.join();
        }
    }
}

fn write_audio(mut file: File, control: UnixStream, bus: &AudioBus, stop: &AtomicBool) -> io::Result<()> {
    let mut samples = [0.0; FRAMES];
    let mut pcm = [0; FRAMES * SAMPLE_BYTES];
    let mut deadline = Instant::now();
    let mut server = libc::pollfd { fd: control.as_raw_fd(), events: 0, revents: 0 };
    while !stop.load(Ordering::Acquire) {
        if let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            thread::park_timeout(remaining);
            continue;
        }
        let mut queued: libc::c_int = 0;
        // SAFETY: both descriptors stay live, poll gets one writable entry and FIONREAD takes a c_int output.
        unsafe {
            if libc::poll(&mut server, 1, 0) > 0 || file.metadata()?.nlink() == 0 {
                return Err(io::Error::new(io::ErrorKind::BrokenPipe, "PulseAudio microphone disconnected"));
            }
            if libc::ioctl(file.as_raw_fd(), libc::FIONREAD, &mut queued) < 0 {
                return Err(io::Error::last_os_error());
            }
        }
        bus.pull_mono_f32(&mut samples, queued as u32 / SAMPLE_BYTES as u32, LATENCY_MS as f32);
        for (frame, sample) in pcm.as_chunks_mut::<SAMPLE_BYTES>().0.iter_mut().zip(samples) {
            frame.copy_from_slice(&sample.to_le_bytes());
        }
        // A block fits in PIPE_BUF, so Linux writes all of it or returns EAGAIN.
        match file.write_all(&pcm) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
        let now = Instant::now();
        deadline += PERIOD;
        if deadline <= now {
            deadline = now + PERIOD;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::MeterSlot;
    use crate::vmic::{Backend, VirtualMic, live_tests::record_tone};

    #[test]
    fn native_tags_match_pulseaudio_encoding() {
        let tags = [
            Tag::U32(0x10203040),
            Tag::String(Some("mic")),
            Tag::String(None),
            Tag::Arbitrary(b"\0a"),
            Tag::Proplist(vec![("x", b"a\0")]),
            Tag::Boolean(true),
            Tag::Boolean(false),
            Tag::U8(7),
        ];
        let wire = b"L\x10\x20\x30\x40tmic\0Nx\0\0\0\x02\0aPtx\0L\0\0\0\x02x\0\0\0\x02a\0N10B\x07";
        let mut encoded = Vec::new();
        let mut decoded = Tags(wire);
        for tag in tags {
            tag.encode(&mut encoded);
            assert_eq!(decoded.read().unwrap(), tag);
        }
        assert_eq!(encoded, wire);
        assert!(decoded.0.is_empty());
        assert!(Tags(b"Ptx\0L\0\0\0\x03x\0\0\0\x02a\0N").read().is_err());
    }

    #[test]
    fn only_removes_pipe_source_modules_with_the_exact_owner_marker() {
        assert!(owned_module(
            Some(MODULE),
            Some("source_properties='device.description=\"Plugcam Microphone\" plugcam.owner=1'")
        ));
        assert!(!owned_module(Some(MODULE), Some("source_name=plugcam_mic")));
        assert!(!owned_module(Some(MODULE), Some("source_properties='plugcam.owner=10'")));
        assert!(!owned_module(Some("module-null-source"), Some(OWNER)));
        assert!(!owned_module(Some(MODULE), None));
    }

    #[test]
    #[ignore = "requires PulseAudio with module-pipe-source, parec, and an unavailable PipeWire server"]
    fn live_fallback_preserves_default_and_records_tone() {
        let mut observer = Connection::connect().unwrap();
        let default = observer.default_source().unwrap();
        for index in observer.owned_modules().unwrap() {
            observer.unload(index).unwrap();
        }
        let stale = LoadedSource::load(Connection::connect().unwrap()).unwrap();
        let bus = AudioBus::new(MeterSlot::new());
        let mic = VirtualMic::open(None, bus.clone()).unwrap();
        assert_eq!(mic.backend(), Backend::PulseModule);
        let crate::vmic::Source::Pulse(source) = &mic.source else { unreachable!() };
        assert_eq!(observer.owned_modules().unwrap(), [source._module.index]);
        assert_ne!(stale.index, source._module.index);
        assert_eq!(observer.default_source().unwrap(), default);
        assert_eq!(fs::metadata(&source._module.path).unwrap().permissions().mode() & 0o777, 0o600);

        record_tone(
            bus,
            &[
                "parec",
                "--device=plugcam_mic",
                "--raw",
                "--format=float32le",
                "--rate=48000",
                "--channels=1",
                "--latency-msec=20",
            ],
        );
        assert!(mic.lost().is_none());
        let path = source._module.path.clone();
        mic.close();
        drop(stale);
        assert!(observer.owned_modules().unwrap().is_empty());
        assert!(!path.exists());
        assert_eq!(observer.default_source().unwrap(), default);
    }
}
