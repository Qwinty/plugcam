//! PipeWire stream ABI from pipewire/stream.h and spa/buffer/buffer.h.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::io;
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicPtr, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

use crate::audio::{AudioBus, RATE};

const NAME: &CStr = c"Plugcam Microphone";
const PROPERTIES: &CStr = c"media.type=Audio media.category=Capture media.role=Communication \
    media.class=Audio/Source node.name=plugcam_mic node.description=\"Plugcam Microphone\" \
    audio.channels=1 audio.rate=48000 priority.session=100";
const DIRECTION_OUTPUT: c_int = 1;
const ANY_ID: u32 = u32::MAX;
const MAP_BUFFERS: u32 = 1 << 2;
const RT_PROCESS: u32 = 1 << 4;
const STATE_ERROR: c_int = -1;
const STATE_UNCONNECTED: c_int = 0;
const STATE_PAUSED: c_int = 2;
const STATE_STREAMING: c_int = 3;
const DEFAULT_QUANTUM: u32 = 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const SAMPLE_BYTES: u32 = size_of::<f32>() as u32;

type ThreadLoop = c_void;
type Loop = c_void;
type Properties = c_void;
type Stream = c_void;
type Callback = unsafe extern "C" fn(*mut c_void);

#[repr(C)]
struct StreamEvents {
    version: u32,
    destroy: Option<Callback>,
    state_changed: Option<unsafe extern "C" fn(*mut c_void, c_int, c_int, *const c_char)>,
    control_info: Option<unsafe extern "C" fn(*mut c_void, u32, *const c_void)>,
    io_changed: Option<unsafe extern "C" fn(*mut c_void, u32, *mut c_void, u32)>,
    param_changed: Option<unsafe extern "C" fn(*mut c_void, u32, *const c_void)>,
    add_buffer: Option<unsafe extern "C" fn(*mut c_void, *mut PwBuffer)>,
    remove_buffer: Option<unsafe extern "C" fn(*mut c_void, *mut PwBuffer)>,
    process: Option<Callback>,
    drained: Option<Callback>,
    command: Option<unsafe extern "C" fn(*mut c_void, *const c_void)>,
    trigger_done: Option<Callback>,
}

static EVENTS: StreamEvents = StreamEvents {
    version: 2,
    destroy: None,
    state_changed: Some(state_changed),
    control_info: None,
    io_changed: None,
    param_changed: None,
    add_buffer: None,
    remove_buffer: None,
    process: Some(process),
    drained: None,
    command: None,
    trigger_done: None,
};

#[repr(C)]
struct PwBuffer {
    buffer: *mut SpaBuffer,
    user_data: *mut c_void,
    size: u64,
}

// 0.3.49 added requested. 1.0.5 appended time, which the source never reads.
#[repr(C)]
struct PwBufferSince0349 {
    base: PwBuffer,
    requested: u64,
}

#[repr(C)]
struct SpaBuffer {
    n_metas: u32,
    n_datas: u32,
    metas: *mut c_void,
    datas: *mut SpaData,
}

#[repr(C)]
struct SpaData {
    kind: u32,
    flags: u32,
    fd: i64,
    mapoffset: u32,
    maxsize: u32,
    data: *mut c_void,
    chunk: *mut SpaChunk,
}

#[repr(C)]
struct SpaChunk {
    offset: u32,
    size: u32,
    stride: i32,
    flags: i32,
}

// SPA POD headers and scalar values use native byte order, even for an F32LE stream.
#[repr(C, align(8))]
struct FormatPod([u32; 42]);

const fn format_pod() -> FormatPod {
    const TYPE_ID: u32 = 3;
    const TYPE_INT: u32 = 4;
    const TYPE_ARRAY: u32 = 13;
    const TYPE_OBJECT: u32 = 15;
    const OBJECT_FORMAT: u32 = 0x40003;
    const PARAM_ENUM_FORMAT: u32 = 3;
    const MEDIA_TYPE_AUDIO: u32 = 1;
    const MEDIA_SUBTYPE_RAW: u32 = 1;
    const AUDIO_FORMAT_F32_LE: u32 = 0x11b;
    const AUDIO_POSITION: u32 = 0x10005;
    const CHANNEL_MONO: u32 = 2;

    let properties = [
        (1, TYPE_ID, MEDIA_TYPE_AUDIO),
        (2, TYPE_ID, MEDIA_SUBTYPE_RAW),
        (0x10001, TYPE_ID, AUDIO_FORMAT_F32_LE),
        (0x10003, TYPE_INT, RATE),
        (0x10004, TYPE_INT, 1),
    ];
    let mut words = [0; 42];
    words[0] = (size_of::<FormatPod>() - 8) as u32;
    words[1] = TYPE_OBJECT;
    words[2] = OBJECT_FORMAT;
    words[3] = PARAM_ENUM_FORMAT;
    let mut i = 0;
    while i < properties.len() {
        let (key, kind, value) = properties[i];
        let offset = 4 + i * 6;
        words[offset] = key;
        words[offset + 2] = 4;
        words[offset + 3] = kind;
        words[offset + 4] = value;
        i += 1;
    }
    // A positioned mono source avoids the adapter mixing an unspecified channel layout.
    words[34] = AUDIO_POSITION;
    words[36] = 12;
    words[37] = TYPE_ARRAY;
    words[38] = 4;
    words[39] = TYPE_ID;
    words[40] = CHANNEL_MONO;
    FormatPod(words)
}

struct Library(NonNull<c_void>);

// SAFETY: the loader handle is immutable and dlsym/dlclose are thread-safe.
unsafe impl Send for Library {}
// SAFETY: sharing the handle only permits symbol lookup, and Drop owns the final reference.
unsafe impl Sync for Library {}

impl Library {
    fn symbol(&self, name: &CStr) -> Result<*mut c_void, String> {
        // SAFETY: library is live and name ends in NUL.
        let address = unsafe { libc::dlsym(self.0.as_ptr(), name.as_ptr()) };
        if address.is_null() { Err(format!("{}: {}", name.to_string_lossy(), dl_error())) } else { Ok(address) }
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: owns a successful dlopen reference.
        unsafe { libc::dlclose(self.0.as_ptr()) };
    }
}

macro_rules! pipewire_api {
    ($($field:ident: $function:ty = $name:literal),+ $(,)?) => {
        struct Api {
            _library: Library,
            has_requested: bool,
            $($field: $function,)+
        }

        impl Api {
            fn resolve(library: Library, has_requested: bool) -> Result<Self, String> {
                Ok(Self {
                    // SAFETY: each function pointer signature matches the declared C symbol.
                    $($field: unsafe { std::mem::transmute::<*mut c_void, $function>(library.symbol($name)?) },)+
                    has_requested,
                    _library: library,
                })
            }
        }
    };
}

pipewire_api! {
    loop_new: unsafe extern "C" fn(*const c_char, *const c_void) -> *mut ThreadLoop = c"pw_thread_loop_new",
    loop_get: unsafe extern "C" fn(*mut ThreadLoop) -> *mut Loop = c"pw_thread_loop_get_loop",
    loop_start: unsafe extern "C" fn(*mut ThreadLoop) -> c_int = c"pw_thread_loop_start",
    loop_stop: unsafe extern "C" fn(*mut ThreadLoop) = c"pw_thread_loop_stop",
    loop_lock: unsafe extern "C" fn(*mut ThreadLoop) = c"pw_thread_loop_lock",
    loop_unlock: unsafe extern "C" fn(*mut ThreadLoop) = c"pw_thread_loop_unlock",
    loop_destroy: unsafe extern "C" fn(*mut ThreadLoop) = c"pw_thread_loop_destroy",
    properties_new: unsafe extern "C" fn(*const c_char) -> *mut Properties = c"pw_properties_new_string",
    stream_new: unsafe extern "C" fn(*mut Loop, *const c_char, *mut Properties, *const StreamEvents, *mut c_void)
        -> *mut Stream = c"pw_stream_new_simple",
    stream_connect: unsafe extern "C" fn(*mut Stream, c_int, u32, u32, *const *const FormatPod, u32)
        -> c_int = c"pw_stream_connect",
    stream_dequeue: unsafe extern "C" fn(*mut Stream) -> *mut PwBuffer = c"pw_stream_dequeue_buffer",
    stream_queue: unsafe extern "C" fn(*mut Stream, *mut PwBuffer) -> c_int = c"pw_stream_queue_buffer",
    stream_destroy: unsafe extern "C" fn(*mut Stream) = c"pw_stream_destroy",
}

impl Api {
    fn load() -> Result<Self, String> {
        // SAFETY: the filename is a NUL-terminated library name.
        let handle = unsafe { libc::dlopen(c"libpipewire-0.3.so.0".as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL) };
        let library = Library(NonNull::new(handle).ok_or_else(dl_error)?);
        type Init = unsafe extern "C" fn(*mut c_int, *mut *mut *mut c_char);
        type Version = unsafe extern "C" fn() -> *const c_char;
        // SAFETY: the function pointer types match the respective PipeWire declarations.
        let (init, version) = unsafe {
            (
                std::mem::transmute::<*mut c_void, Init>(library.symbol(c"pw_init")?),
                std::mem::transmute::<*mut c_void, Version>(library.symbol(c"pw_get_library_version")?),
            )
        };
        // SAFETY: pw_get_library_version returns a static NUL-terminated string.
        let version = unsafe { CStr::from_ptr(version()) }.to_string_lossy();
        let mut version = version.split('.').map(|part| part.parse::<u32>().unwrap_or_default());
        let has_requested = version.next().unwrap_or_default() >= 1
            || (version.next() == Some(3) && version.next().unwrap_or_default() >= 49);
        let api = Self::resolve(library, has_requested)?;
        // SAFETY: PipeWire accepts NULL argv/argc when no arguments need parsing.
        unsafe { init(ptr::null_mut(), ptr::null_mut()) };
        Ok(api)
    }
}

fn dl_error() -> String {
    // SAFETY: dlerror returns a NUL-terminated, thread-local diagnostic or NULL.
    unsafe {
        let message = libc::dlerror();
        if message.is_null() {
            "dynamic loader returned no diagnostic".into()
        } else {
            CStr::from_ptr(message).to_string_lossy().into_owned()
        }
    }
}

// pw_init is process-wide. Versions before 0.3.49 cannot be initialized again after pw_deinit.
static API: OnceLock<Result<Api, String>> = OnceLock::new();

enum State {
    Connecting,
    Ready,
    Lost(String),
}

struct Context {
    api: &'static Api,
    bus: Arc<AudioBus>,
    stream: AtomicPtr<Stream>,
    state: Mutex<State>,
    state_changed: Condvar,
    quantum: AtomicU32,
}

pub(super) struct Source {
    event_loop: NonNull<ThreadLoop>,
    context: Box<Context>,
    started: bool,
}

// SAFETY: the running loop and its callbacks own native execution. Moving Source transfers
// the sole teardown handle, and Drop joins the loop before destroying the native objects.
unsafe impl Send for Source {}

impl Source {
    pub(super) fn open(bus: Arc<AudioBus>) -> Result<Self, String> {
        let api = API.get_or_init(Api::load).as_ref().map_err(Clone::clone)?;
        // SAFETY: the loop name is static, and no extra properties are required.
        let event_loop = unsafe { (api.loop_new)(c"plugcam-mic".as_ptr(), ptr::null()) };
        let event_loop =
            NonNull::new(event_loop).ok_or_else(|| format!("create thread loop: {}", io::Error::last_os_error()))?;
        let mut source = Self {
            event_loop,
            context: Box::new(Context {
                api,
                bus,
                stream: AtomicPtr::new(ptr::null_mut()),
                state: Mutex::new(State::Connecting),
                state_changed: Condvar::new(),
                quantum: AtomicU32::new(DEFAULT_QUANTUM),
            }),
            started: false,
        };
        // SAFETY: this is a newly created loop owned by source.
        let result = unsafe { (api.loop_start)(event_loop.as_ptr()) };
        check(result, "start thread loop")?;
        source.started = true;
        // SAFETY: the started loop stays alive and locked across stream creation and connection.
        let result = unsafe {
            (api.loop_lock)(event_loop.as_ptr());
            let result = source.connect();
            (api.loop_unlock)(event_loop.as_ptr());
            result
        };
        result?;
        {
            let context = &source.context;
            let (state, _) = context
                .state_changed
                .wait_timeout_while(context.state.lock().unwrap(), CONNECT_TIMEOUT, |state| {
                    matches!(state, State::Connecting)
                })
                .unwrap();
            match &*state {
                State::Ready => {}
                State::Lost(error) => return Err(error.clone()),
                State::Connecting => {
                    return Err("timed out waiting for the audio source to register".into());
                }
            }
        }
        Ok(source)
    }

    // The caller holds the event loop lock.
    unsafe fn connect(&mut self) -> Result<(), String> {
        let api = self.context.api;
        // SAFETY: properties and stream name stay valid until copied; stream_new takes ownership
        // of properties. The boxed context and static events outlive the stream.
        unsafe {
            let properties = (api.properties_new)(PROPERTIES.as_ptr());
            if properties.is_null() {
                return Err(format!("create properties: {}", io::Error::last_os_error()));
            }
            let stream = (api.stream_new)(
                (api.loop_get)(self.event_loop.as_ptr()),
                NAME.as_ptr(),
                properties,
                &EVENTS,
                ptr::from_ref(self.context.as_ref()).cast_mut().cast(),
            );
            if stream.is_null() {
                return Err(format!("create stream: {}", io::Error::last_os_error()));
            }
            self.context.stream.store(stream, Ordering::Release);
            let format = format_pod();
            check(
                (api.stream_connect)(
                    stream,
                    DIRECTION_OUTPUT,
                    ANY_ID,
                    MAP_BUFFERS | RT_PROCESS,
                    &ptr::from_ref(&format),
                    1,
                ),
                "connect stream",
            )
        }
    }

    pub(super) fn lost(&self) -> Option<String> {
        match &*self.context.state.lock().unwrap() {
            State::Lost(error) => Some(error.clone()),
            _ => None,
        }
    }

    pub(super) fn latency_ms(&self) -> f32 {
        quantum_ms(self.context.quantum.load(Ordering::Relaxed))
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        let api = self.context.api;
        // SAFETY: this owns the loop and stream. Stopping the thread loop and destroying the
        // stream (including its context and data loop) quiesces callbacks before Context drops.
        unsafe {
            if self.started {
                (api.loop_stop)(self.event_loop.as_ptr());
            }
            let stream = self.context.stream.load(Ordering::Acquire);
            if !stream.is_null() {
                (api.stream_destroy)(stream);
            }
            (api.loop_destroy)(self.event_loop.as_ptr());
        }
    }
}

fn check(result: c_int, operation: &str) -> Result<(), String> {
    if result < 0 { Err(format!("{operation}: {}", io::Error::from_raw_os_error(-result))) } else { Ok(()) }
}

fn quantum_ms(frames: u32) -> f32 {
    frames as f32 * 1000.0 / RATE as f32
}

unsafe extern "C" fn state_changed(data: *mut c_void, old: c_int, state: c_int, error: *const c_char) {
    // SAFETY: the registered callback context stays live until the native stream is destroyed.
    let context = unsafe { &*data.cast::<Context>() };
    let mut current = context.state.lock().unwrap();
    if matches!(*current, State::Lost(_)) {
        return;
    }
    *current = match state {
        STATE_PAUSED | STATE_STREAMING => State::Ready,
        STATE_ERROR | STATE_UNCONNECTED if state == STATE_ERROR || old != STATE_UNCONNECTED => {
            let error = if error.is_null() {
                format!("audio source disconnected (state {state})")
            } else {
                // SAFETY: PipeWire supplies a live C string for the duration of this callback.
                unsafe { CStr::from_ptr(error) }.to_string_lossy().into_owned()
            };
            State::Lost(error)
        }
        _ => return,
    };
    context.state_changed.notify_one();
}

unsafe extern "C" fn process(data: *mut c_void) {
    // SAFETY: the registered callback context stays live until the native stream is destroyed.
    let context = unsafe { &*data.cast::<Context>() };
    let stream = context.stream.load(Ordering::Acquire);
    // SAFETY: process runs after stream_connect and PipeWire grants exclusive access to a
    // dequeued buffer until queue returns it to the graph.
    unsafe {
        let buffer = (context.api.stream_dequeue)(stream);
        if buffer.is_null() {
            return;
        }
        let spa = &*(*buffer).buffer;
        if spa.n_datas > 0 {
            let plane = &*spa.datas;
            let samples = plane.data.cast::<f32>();
            if !samples.is_null() && samples.is_aligned() {
                let requested =
                    if context.api.has_requested { (*buffer.cast::<PwBufferSince0349>()).requested } else { 0 };
                let requested = if requested == 0 { u64::from(DEFAULT_QUANTUM) } else { requested };
                let frames = requested.min(u64::from(plane.maxsize / SAMPLE_BYTES)) as u32;
                let latency = quantum_ms(frames);
                context.quantum.store(frames, Ordering::Relaxed);
                let samples = std::slice::from_raw_parts_mut(samples, frames as usize);
                context.bus.pull_mono_f32(samples, 0, latency);
                #[cfg(target_endian = "big")]
                for sample in samples {
                    *sample = f32::from_bits(sample.to_bits().to_le());
                }
                *plane.chunk =
                    SpaChunk { offset: 0, size: frames * SAMPLE_BYTES, stride: SAMPLE_BYTES as i32, flags: 0 };
                (*buffer).size = u64::from(frames);
            }
        }
        (context.api.stream_queue)(stream, buffer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::MeterSlot;
    use crate::vmic::{Backend, DEVICE_ID, DEVICE_NAME, VirtualMic, live_tests::record_tone};
    use std::mem::{align_of, offset_of};
    use std::process::Command;

    #[test]
    fn enum_format_matches_spa_pod_abi() {
        let pod = format_pod();
        assert_eq!(align_of::<FormatPod>(), 8);
        assert_eq!(size_of::<FormatPod>(), 168);
        assert_eq!(
            pod.0,
            [
                160, 15, 0x40003, 3, 1, 0, 4, 3, 1, 0, 2, 0, 4, 3, 1, 0, 0x10001, 0, 4, 3, 0x11b, 0, 0x10003, 0, 4, 4,
                48_000, 0, 0x10004, 0, 4, 4, 1, 0, 0x10005, 0, 12, 13, 4, 3, 2, 0,
            ]
        );
    }

    #[test]
    fn pipewire_64_bit_struct_layouts() {
        assert_eq!((size_of::<StreamEvents>(), align_of::<StreamEvents>()), (96, 8));
        assert_eq!(
            [
                offset_of!(StreamEvents, version),
                offset_of!(StreamEvents, destroy),
                offset_of!(StreamEvents, state_changed),
                offset_of!(StreamEvents, control_info),
                offset_of!(StreamEvents, io_changed),
                offset_of!(StreamEvents, param_changed),
                offset_of!(StreamEvents, add_buffer),
                offset_of!(StreamEvents, remove_buffer),
                offset_of!(StreamEvents, process),
                offset_of!(StreamEvents, drained),
                offset_of!(StreamEvents, command),
                offset_of!(StreamEvents, trigger_done),
            ],
            [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88]
        );

        assert_eq!((size_of::<SpaChunk>(), align_of::<SpaChunk>()), (16, 4));
        assert_eq!(
            [
                offset_of!(SpaChunk, offset),
                offset_of!(SpaChunk, size),
                offset_of!(SpaChunk, stride),
                offset_of!(SpaChunk, flags)
            ],
            [0, 4, 8, 12]
        );
        assert_eq!((size_of::<SpaData>(), align_of::<SpaData>()), (40, 8));
        assert_eq!(
            [
                offset_of!(SpaData, kind),
                offset_of!(SpaData, flags),
                offset_of!(SpaData, fd),
                offset_of!(SpaData, mapoffset),
                offset_of!(SpaData, maxsize),
                offset_of!(SpaData, data),
                offset_of!(SpaData, chunk)
            ],
            [0, 4, 8, 16, 20, 24, 32]
        );
        assert_eq!((size_of::<SpaBuffer>(), align_of::<SpaBuffer>()), (24, 8));
        assert_eq!(
            [
                offset_of!(SpaBuffer, n_metas),
                offset_of!(SpaBuffer, n_datas),
                offset_of!(SpaBuffer, metas),
                offset_of!(SpaBuffer, datas)
            ],
            [0, 4, 8, 16]
        );
        assert_eq!((size_of::<PwBuffer>(), align_of::<PwBuffer>(), size_of::<PwBufferSince0349>()), (24, 8, 32));
        assert_eq!(
            [
                offset_of!(PwBuffer, buffer),
                offset_of!(PwBuffer, user_data),
                offset_of!(PwBuffer, size),
                offset_of!(PwBufferSince0349, requested)
            ],
            [0, 8, 16, 24]
        );
    }

    #[test]
    #[ignore = "requires libpipewire-0.3.so.0"]
    fn load_runtime_symbols() {
        API.get_or_init(Api::load).as_ref().unwrap();
    }

    #[test]
    #[ignore = "requires a PipeWire session with a session manager, pw-cat, and pw-dump"]
    fn live_source_registers_records_and_disappears() {
        let bus = AudioBus::new(MeterSlot::new());
        let mic = VirtualMic::open(None, bus.clone()).unwrap();
        assert_eq!(mic.backend(), Backend::PipeWire);
        let props = source_properties().expect("PipeWire registry is missing plugcam_mic");
        assert_eq!(props["media.class"], "Audio/Source");
        assert_eq!(props["node.description"], DEVICE_NAME);
        assert_eq!(props["priority.session"], 100);
        record_tone(
            bus,
            &[
                "pw-cat",
                "--record",
                "--target=plugcam_mic",
                "--format=f32",
                "--rate=48000",
                "--channels=1",
                "--latency=20ms",
                "-",
            ],
        );
        assert!(mic.lost().is_none());
        mic.close();
        assert!(source_properties().is_none());
    }

    fn source_properties() -> Option<serde_json::Value> {
        let output = Command::new("timeout").args(["2", "pw-dump"]).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let objects: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
        objects.into_iter().find_map(|object| {
            let props = &object["info"]["props"];
            (props["node.name"] == DEVICE_ID).then(|| props.clone())
        })
    }
}
