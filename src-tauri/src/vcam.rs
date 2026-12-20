//! "Plugcam Camera" on Windows: the classic DirectShow camera from our Softcam fork (`vcam/`),
//! or, on installed Windows 11, the Media Foundation camera in `vcam_mf`.
//!
//! The DirectShow DLL is loaded at runtime so the same binary works whether it sits next to
//! the exe (installed app) or in `vcam/dist` (development). Registration with regsvr32 is
//! done by the installer; this module only feeds frames through the sender API.

use std::ffi::c_void;
use std::path::Path;
use std::time::{Duration, Instant};

use libloading::Library;

pub use crate::vcam_mf::{is_win11, mf_dll_machine_wide};
use crate::vcam_mf::{self, MfCamera};

type CreateCamera = unsafe extern "C" fn(width: i32, height: i32, framerate: f32) -> *mut c_void;
type DeleteCamera = unsafe extern "C" fn(camera: *mut c_void);
type SendFrame = unsafe extern "C" fn(camera: *mut c_void, image_bits: *const c_void);
type IsConnected = unsafe extern "C" fn(camera: *mut c_void) -> bool;

/// Receivers close the previous shared memory asynchronously after `scDeleteCamera` (about
/// 40–100 ms on a clean resize, or up to Softcam's 500 ms watchdog timeout after a crash), so
/// camera creation retries briefly before reporting busy.
const CREATE_RETRY_TIMEOUT: Duration = Duration::from_millis(750);
const CREATE_RETRY_INTERVAL: Duration = Duration::from_millis(25);

#[derive(Debug, thiserror::Error)]
pub enum VcamError {
    #[error("cannot load {path}: {source}")]
    Load { path: String, source: libloading::Error },
    #[error("width and height must be positive multiples of 4, got {0}x{1}")]
    BadSize(u32, u32),
    #[error(
        "Plugcam Camera is in use by another video app or another Plugcam instance; \
         close apps using Plugcam Camera and try again"
    )]
    Busy,
    #[error("{0}")]
    NotFound(String),
    #[error("the Windows 11 camera is not available on this PC")]
    Unsupported,
    #[error("{0}")]
    Setup(String),
    /// Windows refused the camera for this user, e.g. the camera privacy setting is off.
    #[error("{stage}: access denied (0x{hresult:08X})")]
    AccessDenied { stage: &'static str, hresult: u32 },
    #[error("{stage} failed (0x{hresult:08X})")]
    Mf { stage: &'static str, hresult: u32 },
}

impl VcamError {
    pub fn is_access_denied(&self) -> bool {
        matches!(self, Self::AccessDenied { .. })
    }
}

/// Which camera Windows shows for "Plugcam Camera".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraMode {
    DirectShow,
    MediaFoundation,
}

/// The machine-wide camera mode: Media Foundation exactly when its source is registered and the
/// DirectShow one is not, on an installed Windows 11. Read from the 64-bit HKLM registry, so
/// every user of the PC sees the same mode.
pub fn mode() -> CameraMode {
    mode_for(is_win11() && !crate::portable::is_portable(), vcam_mf::mf_clsid_registered(), vcam_mf::dshow_clsid_registered())
}

fn mode_for(supported: bool, mf_registered: bool, dshow_registered: bool) -> CameraMode {
    if supported && mf_registered && !dshow_registered { CameraMode::MediaFoundation } else { CameraMode::DirectShow }
}

/// The camera DLL: bundled, `PLUGCAM_VCAM_DLL`, or the development build in `vcam/dist`.
pub fn locate() -> Result<std::path::PathBuf, VcamError> {
    crate::resources::vcam_dll().ok_or_else(|| VcamError::NotFound("plugcam_cam.dll not found".into()))
}

/// Both Windows virtual cameras (DirectShow and Windows 11 Media Foundation) report whether an
/// app is reading them, so on-demand streaming works here.
pub fn supports_on_demand() -> bool {
    true
}

/// Path of the registered camera DLL of the current mode, if the camera is installed.
pub fn installed() -> Option<String> {
    installed_for(mode(), vcam_mf::mf_registered_path, crate::platform::vcam_registered_path)
}

fn installed_for(
    mode: CameraMode,
    mf_path: impl FnOnce() -> Option<std::path::PathBuf>,
    dshow_path: impl FnOnce() -> Option<String>,
) -> Option<String> {
    match mode {
        CameraMode::MediaFoundation => mf_path().map(|p| p.display().to_string()),
        CameraMode::DirectShow => dshow_path(),
    }
}

/// A live virtual camera. The DirectShow camera takes 24-bit BGR frames and disappears for
/// client apps when dropped; the Media Foundation one takes NV12, stays registered while the
/// app runs (`persistent`) and shows black when `park`ed. Rows run top to bottom, no padding.
pub struct VirtualCamera {
    backend: Backend,
}

enum Backend {
    DirectShow(DshowCamera),
    Mf(MfCamera),
}

struct DshowCamera {
    handle: *mut c_void,
    width: u32,
    height: u32,
    delete: DeleteCamera,
    send: SendFrame,
    is_connected: IsConnected,
    // Keeps the function pointers above valid; must outlive `handle`.
    _lib: Library,
}

// The sender API has no thread affinity; we only ever use a camera from one thread at a time.
unsafe impl Send for DshowCamera {}

impl Drop for DshowCamera {
    fn drop(&mut self) {
        unsafe { (self.delete)(self.handle) }
    }
}

impl VirtualCamera {
    pub fn format(&self) -> crate::frame::PixelFormat {
        match self.backend {
            Backend::DirectShow(_) => crate::frame::PixelFormat::Bgr24,
            Backend::Mf(_) => crate::frame::PixelFormat::Nv12,
        }
    }

    /// Creates the DirectShow camera with a fixed size. Framerate 0 means "every frame is
    /// pushed out as soon as `send_frame` is called", which is what a live source wants.
    pub fn create(dll: &Path, width: u32, height: u32) -> Result<Self, VcamError> {
        if width == 0 || height == 0 || !width.is_multiple_of(4) || !height.is_multiple_of(4) {
            return Err(VcamError::BadSize(width, height));
        }
        let load_err = |source| VcamError::Load { path: dll.display().to_string(), source };
        unsafe {
            let lib = Library::new(dll).map_err(load_err)?;
            let create = *lib.get::<CreateCamera>(b"scCreateCamera\0").map_err(load_err)?;
            let delete = *lib.get::<DeleteCamera>(b"scDeleteCamera\0").map_err(load_err)?;
            let send = *lib.get::<SendFrame>(b"scSendFrame\0").map_err(load_err)?;
            let is_connected = *lib.get::<IsConnected>(b"scIsConnected\0").map_err(load_err)?;

            let handle = retry_create(CREATE_RETRY_TIMEOUT, CREATE_RETRY_INTERVAL, || {
                let handle = create(width as i32, height as i32, 0.0);
                (!handle.is_null()).then_some(handle)
            })
            .ok_or(VcamError::Busy)?;
            let camera = DshowCamera { handle, width, height, delete, send, is_connected, _lib: lib };
            Ok(Self { backend: Backend::DirectShow(camera) })
        }
    }

    /// Creates the Windows 11 camera, offering apps `width`x`height` at `fps` first.
    pub fn create_mf(width: u32, height: u32, fps: u32) -> Result<Self, VcamError> {
        Ok(Self { backend: Backend::Mf(MfCamera::create(width, height, fps)?) })
    }

    pub fn width(&self) -> u32 {
        match &self.backend {
            Backend::DirectShow(c) => c.width,
            Backend::Mf(c) => c.width(),
        }
    }

    pub fn height(&self) -> u32 {
        match &self.backend {
            Backend::DirectShow(c) => c.height,
            Backend::Mf(c) => c.height(),
        }
    }

    /// Byte length `send_frame` expects.
    pub fn frame_len(&self) -> usize {
        match &self.backend {
            Backend::DirectShow(c) => c.width as usize * c.height as usize * 3,
            Backend::Mf(c) => c.frame_len(),
        }
    }

    /// Publishes one frame in `format()`. The DirectShow camera panics if the buffer size does
    /// not match the camera.
    pub fn send_frame(&self, frame: &[u8]) {
        match &self.backend {
            Backend::DirectShow(c) => {
                assert_eq!(frame.len(), self.frame_len(), "frame size does not match the camera");
                unsafe { (c.send)(c.handle, frame.as_ptr().cast()) }
            }
            Backend::Mf(c) => c.send_frame(frame),
        }
    }

    /// True while some application has the camera open.
    pub fn is_connected(&self) -> bool {
        match &self.backend {
            Backend::DirectShow(c) => unsafe { (c.is_connected)(c.handle) },
            Backend::Mf(c) => c.is_connected(),
        }
    }

    /// The camera outlives the camera being on: the app keeps it and `park`s it in between.
    pub fn persistent(&self) -> bool {
        matches!(self.backend, Backend::Mf(_))
    }

    /// A persistent camera shows black to the apps that have it open until the next frame.
    pub fn park(&self) {
        if let Backend::Mf(c) = &self.backend {
            c.park();
        }
    }

    /// Parks the camera for on-demand standby: the Windows 11 camera stays black without touching
    /// demand-zero slot pages, while DirectShow holds a neutral slate frame so opening apps get
    /// a valid frame immediately while the phone stream wakes.
    pub fn park_standby(&self) {
        match &self.backend {
            Backend::Mf(c) => c.park(),
            Backend::DirectShow(_) => {
                let slate = crate::frame::slate(crate::frame::FrameShape {
                    width: self.width(),
                    height: self.height(),
                    format: self.format(),
                });
                self.send_frame(&slate);
            }
        }
    }

    /// The `(width, height, fps)` Windows Frame Server cached at camera creation, for persistent cameras.
    pub fn advertised_mode(&self) -> Option<(u32, u32, u32)> {
        match &self.backend {
            Backend::Mf(c) => Some(c.advertised_mode()),
            Backend::DirectShow(_) => None,
        }
    }

    /// A persistent camera offers `width`x`height` at `fps` to apps that open it from now on.
    /// `false` when this camera cannot change or does not offer the mode.
    pub fn set_preferred(&mut self, width: u32, height: u32, fps: u32) -> bool {
        match &mut self.backend {
            Backend::Mf(c) => c.set_preferred(width, height, fps),
            Backend::DirectShow(_) => false,
        }
    }
}

fn retry_create<T>(timeout: Duration, interval: Duration, mut attempt: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(value) = attempt() {
            return Some(value);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return None;
        }
        std::thread::sleep(interval.min(remaining));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;
    use std::path::PathBuf;
    use std::sync::Mutex;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
        IClassFactory,
    };

    #[test]
    fn a_registered_media_foundation_source_with_a_missing_file_is_media_foundation_mode_and_not_installed() {
        let missing = std::env::temp_dir().join("plugcam-no-such-dir").join("plugcam_mf_missing.dll");
        let (registered, file) = vcam_mf::mf_registration(Some(missing.display().to_string()));
        assert!(registered, "the CLSID is in the registry");
        assert_eq!(file, None, "the file is not on disk");
        let mode = mode_for(true, registered, false);
        assert_eq!(mode, CameraMode::MediaFoundation);
        let dshow = || -> Option<String> { panic!("DirectShow must not be consulted in Media Foundation mode") };
        assert_eq!(installed_for(mode, || file, dshow), None);
    }

    #[test]
    fn camera_mode_is_media_foundation_only_when_supported_registered_and_directshow_is_not() {
        assert_eq!(mode_for(true, true, false), CameraMode::MediaFoundation);
        assert_eq!(mode_for(true, true, true), CameraMode::DirectShow);
        assert_eq!(mode_for(true, false, false), CameraMode::DirectShow);
        assert_eq!(mode_for(false, true, false), CameraMode::DirectShow);
    }

    #[test]
    fn an_unregistered_media_foundation_source_is_not_registered() {
        assert_eq!(vcam_mf::mf_registration(None), (false, None));
    }
    use windows::core::{GUID, HRESULT, IUnknown, Interface};

    /// Tests that touch the global `Plugcam Camera/SharedMemory` kernel object must not overlap.
    static SHARED_CAMERA_LOCK: Mutex<()> = Mutex::new(());

    const FILE_MAP_READ: u32 = 0x0004;
    const SHARED_MEMORY_NAME: &CStr = c"Plugcam Camera/SharedMemory";
    const CLSID_PLUGCAM_CAMERA: GUID = GUID::from_u128(0x518d4949_2206_4a92_b74a_6cf1c7348605);
    const CLSID_FILTER_GRAPH_NO_THREAD: GUID = GUID::from_u128(0xe436ebb8_524f_11ce_9f53_0020af0ba770);
    const CLSID_NULL_RENDERER: GUID = GUID::from_u128(0xc1f400a4_3f08_11d3_9f0b_006008039e37);
    const IID_IBASE_FILTER: GUID = GUID::from_u128(0x56a86895_0ad4_11ce_b03a_0020af0ba770);
    const IID_IGRAPH_BUILDER: GUID = GUID::from_u128(0x56a868a9_0ad4_11ce_b03a_0020af0ba770);
    const IID_IMEDIA_FILTER: GUID = GUID::from_u128(0x56a86899_0ad4_11ce_b03a_0020af0ba770);
    const IID_IMEDIA_CONTROL: GUID = GUID::from_u128(0x56a868b1_0ad4_11ce_b03a_0020af0ba770);
    const IID_IAM_STREAM_CONFIG: GUID = GUID::from_u128(0xc6e13340_30ac_11d0_a18c_00a0c9118956);

    type DllGetClassObject = unsafe extern "system" fn(
        rclsid: *const GUID,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT;

    unsafe fn vtable_fn(obj: *mut c_void, slot: usize) -> *const c_void {
        unsafe { *(*(obj as *const *const *const c_void)).add(slot) }
    }

    unsafe fn qi(obj: *mut c_void, iid: &GUID) -> *mut c_void {
        let func: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT =
            unsafe { std::mem::transmute(vtable_fn(obj, 0)) };
        let mut out = std::ptr::null_mut();
        let hr = unsafe { func(obj, iid, &mut out) };
        assert!(hr.is_ok() && !out.is_null(), "QueryInterface({iid:?}) failed: {hr:?}");
        out
    }

    unsafe fn release(obj: *mut c_void) {
        if !obj.is_null() {
            let func: unsafe extern "system" fn(*mut c_void) -> u32 =
                unsafe { std::mem::transmute(vtable_fn(obj, 2)) };
            unsafe {
                func(obj);
            }
        }
    }

    unsafe fn first_pin(filter: *mut c_void) -> *mut c_void {
        let enum_pins: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT =
            unsafe { std::mem::transmute(vtable_fn(filter, 10)) };
        let mut enumerator = std::ptr::null_mut();
        let hr = unsafe { enum_pins(filter, &mut enumerator) };
        assert!(hr.is_ok() && !enumerator.is_null(), "EnumPins failed: {hr:?}");

        let next: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void, *mut u32) -> HRESULT =
            unsafe { std::mem::transmute(vtable_fn(enumerator, 3)) };
        let mut pin = std::ptr::null_mut();
        let mut fetched = 0u32;
        let hr = unsafe { next(enumerator, 1, &mut pin, &mut fetched) };
        unsafe { release(enumerator) };
        assert!(hr.is_ok() && fetched == 1 && !pin.is_null(), "IEnumPins::Next failed: {hr:?}");
        pin
    }

    unsafe fn stream_config_size(filter: *mut c_void) -> (i32, i32) {
        let cfg = unsafe { qi(filter, &IID_IAM_STREAM_CONFIG) };
        let get_format: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT =
            unsafe { std::mem::transmute(vtable_fn(cfg, 4)) };
        let mut mt = std::ptr::null_mut();
        let hr = unsafe { get_format(cfg, &mut mt) };
        unsafe { release(cfg) };
        assert!(hr.is_ok() && !mt.is_null(), "IAMStreamConfig::GetFormat failed: {hr:?}");
        // AM_MEDIA_TYPE::pbFormat is at byte offset 80 on 64-bit Windows; VIDEOINFOHEADER::bmiHeader
        // starts at offset 48, with biWidth at +4 and biHeight at +8.
        let pb_format = unsafe { *((mt as *const u8).add(80) as *const *const u8) };
        let width = unsafe { *(pb_format.add(52) as *const i32) };
        let height = unsafe { *(pb_format.add(56) as *const i32) };
        unsafe {
            CoTaskMemFree(Some(pb_format.cast()));
            CoTaskMemFree(Some(mt.cast()));
        }
        (width, height)
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenFileMappingA(desired_access: u32, inherit_handle: i32, name: *const i8) -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    struct SharedMemoryGuard(*mut c_void);

    unsafe impl Send for SharedMemoryGuard {}

    impl SharedMemoryGuard {
        fn open() -> Option<Self> {
            let handle = unsafe { OpenFileMappingA(FILE_MAP_READ, 0, SHARED_MEMORY_NAME.as_ptr()) };
            (!handle.is_null()).then_some(Self(handle))
        }
    }

    impl Drop for SharedMemoryGuard {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    fn test_dll() -> Option<PathBuf> {
        let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(r"..\vcam\dist\bin\x64\plugcam_cam.dll");
        if dev.is_file() {
            return Some(dev);
        }
        locate().ok()
    }

    #[test]
    fn rejects_sizes_softcam_cannot_handle() {
        for (w, h) in [(0, 1080), (1920, 0), (1922, 1080), (1920, 1082)] {
            let err = VirtualCamera::create(Path::new("unused.dll"), w, h).err().unwrap();
            assert!(matches!(err, VcamError::BadSize(..)), "{w}x{h}: {err}");
        }
    }

    #[test]
    fn retry_create_succeeds_after_transient_failures_and_stops_at_timeout() {
        let mut tries = 0u32;
        let result = retry_create(Duration::from_millis(80), Duration::from_millis(5), || {
            tries += 1;
            (tries >= 3).then_some(tries)
        });
        assert_eq!(result, Some(3));

        let mut timed_out_tries = 0u32;
        let none: Option<()> = retry_create(Duration::from_millis(20), Duration::from_millis(5), || {
            timed_out_tries += 1;
            None
        });
        assert!(none.is_none());
        assert!(timed_out_tries >= 2);
    }

    #[test]
    fn recreates_at_new_size_when_receiver_releases_shared_memory_shortly_after_delete() {
        let _guard = SHARED_CAMERA_LOCK.lock().unwrap();
        let dll = test_dll().expect("plugcam_cam.dll must be built or staged for vcam tests");

        let landscape = VirtualCamera::create(&dll, 1920, 1080).expect("create initial 16:9 camera");
        let receiver = SharedMemoryGuard::open().expect("receiver opens Plugcam Camera/SharedMemory");
        drop(landscape);

        let releaser = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(120));
            drop(receiver);
        });
        let portrait = VirtualCamera::create(&dll, 1080, 1920).expect("recreate 9:16 camera after receiver release");
        releaser.join().unwrap();
        assert_eq!((portrait.width(), portrait.height()), (1080, 1920));
    }

    #[test]
    fn returns_busy_error_when_shared_memory_stays_held_past_timeout() {
        let _guard = SHARED_CAMERA_LOCK.lock().unwrap();
        let dll = test_dll().expect("plugcam_cam.dll must be built or staged for vcam tests");

        let landscape = VirtualCamera::create(&dll, 1920, 1080).expect("create initial 16:9 camera");
        let receiver = SharedMemoryGuard::open().expect("receiver opens Plugcam Camera/SharedMemory");
        drop(landscape);

        let err = VirtualCamera::create(&dll, 1080, 1920).err().expect("create should fail while held");
        assert!(matches!(err, VcamError::Busy), "unexpected error: {err}");
        let text = err.to_string();
        assert!(text.contains("another video app") && text.contains("Plugcam"), "{text}");

        drop(receiver);
        let recovered = VirtualCamera::create(&dll, 1080, 1920).expect("create succeeds once handle closes");
        assert_eq!((recovered.width(), recovered.height()), (1080, 1920));
    }

    #[test]
    fn idle_directshow_filter_does_not_block_resize_or_report_connected() {
        let _guard = SHARED_CAMERA_LOCK.lock().unwrap();
        let dll = test_dll().expect("plugcam_cam.dll must be built or staged for vcam tests");

        let landscape = VirtualCamera::create(&dll, 1920, 1080).expect("create initial 16:9 camera");

        unsafe {
            let com_hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            let lib = Library::new(&dll).expect("load plugcam_cam.dll");
            let get_class_object = *lib
                .get::<DllGetClassObject>(b"DllGetClassObject\0")
                .expect("DllGetClassObject export");

            let mut factory_ptr: *mut c_void = std::ptr::null_mut();
            let hr = get_class_object(&CLSID_PLUGCAM_CAMERA, &IClassFactory::IID, &mut factory_ptr);
            assert!(hr.is_ok() && !factory_ptr.is_null(), "DllGetClassObject failed: {hr:?}");
            let factory = IClassFactory::from_raw(factory_ptr);

            // Instantiate the real DirectShow Softcam filter without running its streaming thread.
            let filter: IUnknown = factory.CreateInstance(None).expect("create Softcam filter");
            assert!(!landscape.is_connected(), "idle constructed filter must not mark camera connected");

            drop(landscape);
            let portrait =
                VirtualCamera::create(&dll, 1080, 1920).expect("idle filter must not block resizing to 9:16");
            assert!(!portrait.is_connected(), "mismatched idle filter must not mark resized camera connected");

            drop(filter);
            drop(factory);
            drop(portrait);
            drop(lib);
            if com_hr.is_ok() {
                CoUninitialize();
            }
        }
    }

    #[test]
    fn paused_directshow_graph_releases_shared_memory_and_keeps_original_format() {
        let _guard = SHARED_CAMERA_LOCK.lock().unwrap();
        let dll = test_dll().expect("plugcam_cam.dll must be built or staged for vcam tests");

        let landscape = VirtualCamera::create(&dll, 1920, 1080).expect("create initial 16:9 camera");
        let frame = vec![0u8; landscape.frame_len()];
        landscape.send_frame(&frame);

        unsafe {
            let com_hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            let lib = Library::new(&dll).expect("load plugcam_cam.dll");
            let get_class_object = *lib
                .get::<DllGetClassObject>(b"DllGetClassObject\0")
                .expect("DllGetClassObject export");

            let mut factory_ptr = std::ptr::null_mut();
            let hr = get_class_object(&CLSID_PLUGCAM_CAMERA, &IClassFactory::IID, &mut factory_ptr);
            assert!(hr.is_ok() && !factory_ptr.is_null(), "DllGetClassObject failed: {hr:?}");
            let factory = IClassFactory::from_raw(factory_ptr);
            let softcam_unk: IUnknown = factory.CreateInstance(None).expect("create Softcam filter");
            let softcam = qi(softcam_unk.as_raw(), &IID_IBASE_FILTER);

            let graph_unk: IUnknown =
                CoCreateInstance(&CLSID_FILTER_GRAPH_NO_THREAD, None, CLSCTX_INPROC_SERVER).expect("FilterGraph");
            let graph = qi(graph_unk.as_raw(), &IID_IGRAPH_BUILDER);
            let null_unk: IUnknown =
                CoCreateInstance(&CLSID_NULL_RENDERER, None, CLSCTX_INPROC_SERVER).expect("NullRenderer");
            let null_renderer = qi(null_unk.as_raw(), &IID_IBASE_FILTER);

            let add_filter: unsafe extern "system" fn(*mut c_void, *mut c_void, *const u16) -> HRESULT =
                std::mem::transmute(vtable_fn(graph, 3));
            let connect_direct: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, *const c_void) -> HRESULT =
                std::mem::transmute(vtable_fn(graph, 7));

            let name_cam: Vec<u16> = "Plugcam Camera\0".encode_utf16().collect();
            let name_null: Vec<u16> = "Null Renderer\0".encode_utf16().collect();
            assert!(add_filter(graph, softcam, name_cam.as_ptr()).is_ok());
            assert!(add_filter(graph, null_renderer, name_null.as_ptr()).is_ok());
            let out_pin = first_pin(softcam);
            let in_pin = first_pin(null_renderer);
            assert!(connect_direct(graph, out_pin, in_pin, std::ptr::null()).is_ok());
            release(out_pin);
            release(in_pin);

            let media_filter = qi(graph, &IID_IMEDIA_FILTER);
            let set_sync_source: unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT =
                std::mem::transmute(vtable_fn(media_filter, 8));
            assert!(set_sync_source(media_filter, std::ptr::null_mut()).is_ok());
            release(media_filter);

            let control = qi(graph, &IID_IMEDIA_CONTROL);
            let mc_run: unsafe extern "system" fn(*mut c_void) -> HRESULT = std::mem::transmute(vtable_fn(control, 7));
            let mc_pause: unsafe extern "system" fn(*mut c_void) -> HRESULT = std::mem::transmute(vtable_fn(control, 8));
            let mc_stop: unsafe extern "system" fn(*mut c_void) -> HRESULT = std::mem::transmute(vtable_fn(control, 9));
            let mc_get_state: unsafe extern "system" fn(*mut c_void, i32, *mut i32) -> HRESULT =
                std::mem::transmute(vtable_fn(control, 10));

            // Stopped -> Paused (preroll delivered): resizing to 9:16 must succeed while graph stays Paused.
            let mut state = 0i32;
            assert!(mc_pause(control).is_ok());
            assert!(mc_get_state(control, 1000, &mut state).is_ok());
            assert_eq!(state, 1, "expected State_Paused");
            drop(landscape);
            let portrait =
                VirtualCamera::create(&dll, 1080, 1920).expect("resize to 9:16 must succeed while graph is Paused");
            assert_eq!(stream_config_size(softcam), (1920, 1080));
            assert!(!portrait.is_connected());

            // Paused -> Running on matching size, then Running -> Paused: resizing to 9:16 must also succeed.
            drop(portrait);
            let landscape2 = VirtualCamera::create(&dll, 1920, 1080).expect("recreate 16:9 camera");
            assert!(mc_run(control).is_ok());
            assert!(mc_get_state(control, 1000, &mut state).is_ok());
            assert_eq!(state, 2, "expected State_Running");
            for _ in 0..20 {
                if landscape2.is_connected() {
                    break;
                }
                landscape2.send_frame(&frame);
                std::thread::sleep(Duration::from_millis(25));
            }
            assert!(landscape2.is_connected(), "running graph must connect on matching size");

            assert!(mc_pause(control).is_ok());
            assert!(mc_get_state(control, 1000, &mut state).is_ok());
            assert_eq!(state, 1, "expected State_Paused after Running");
            drop(landscape2);
            let portrait2 = VirtualCamera::create(&dll, 1080, 1920)
                .expect("resize to 9:16 must succeed after Running -> Paused");
            assert_eq!(stream_config_size(softcam), (1920, 1080));
            assert!(!portrait2.is_connected());

            let _ = mc_stop(control);
            drop(portrait2);
            release(control);
            release(null_renderer);
            release(graph);
            release(softcam);
            drop(null_unk);
            drop(graph_unk);
            drop(softcam_unk);
            drop(factory);
            drop(lib);
            if com_hr.is_ok() {
                CoUninitialize();
            }
        }
    }

    #[test]
    fn directshow_standby_slate_detects_connect_and_disconnect_without_waking_on_enumeration() {
        let _guard = SHARED_CAMERA_LOCK.lock().unwrap();
        let dll = test_dll().expect("plugcam_cam.dll must be built or staged for vcam tests");
        let camera = VirtualCamera::create(&dll, 1280, 720).expect("create DirectShow camera");
        camera.park_standby();
        assert!(!camera.is_connected(), "freshly parked camera has no consumer");

        unsafe {
            let com_hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            let lib = Library::new(&dll).expect("load plugcam_cam.dll");
            let get_class_object = *lib
                .get::<DllGetClassObject>(b"DllGetClassObject\0")
                .expect("DllGetClassObject export");
            let mut factory_ptr = std::ptr::null_mut();
            let hr = get_class_object(&CLSID_PLUGCAM_CAMERA, &IClassFactory::IID, &mut factory_ptr);
            assert!(hr.is_ok() && !factory_ptr.is_null(), "DllGetClassObject failed: {hr:?}");
            let factory = IClassFactory::from_raw(factory_ptr);
            let softcam_unk: IUnknown = factory.CreateInstance(None).expect("create Softcam filter");
            let softcam = qi(softcam_unk.as_raw(), &IID_IBASE_FILTER);

            // Enumerating / reading media format alone must never flip is_connected().
            assert_eq!(stream_config_size(softcam), (1280, 720));
            std::thread::sleep(Duration::from_millis(250));
            assert!(!camera.is_connected(), "enumeration/GetFormat must not report a connected consumer");

            // Build a running DirectShow graph against the parked camera without sending any more frames.
            let graph_unk: IUnknown = CoCreateInstance(&CLSID_FILTER_GRAPH_NO_THREAD, None, CLSCTX_INPROC_SERVER)
                .expect("create FilterGraphNoThread");
            let null_unk: IUnknown = CoCreateInstance(&CLSID_NULL_RENDERER, None, CLSCTX_INPROC_SERVER)
                .expect("create NullRenderer");
            let graph = qi(graph_unk.as_raw(), &IID_IGRAPH_BUILDER);
            let null_renderer = qi(null_unk.as_raw(), &IID_IBASE_FILTER);

            let add_filter: unsafe extern "system" fn(*mut c_void, *mut c_void, *const u16) -> HRESULT =
                std::mem::transmute(vtable_fn(graph, 3));
            let connect_direct: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, *const c_void) -> HRESULT =
                std::mem::transmute(vtable_fn(graph, 12));
            let name_cam: Vec<u16> = "Plugcam Camera\0".encode_utf16().collect();
            let name_null: Vec<u16> = "Null Renderer\0".encode_utf16().collect();
            assert!(add_filter(graph, softcam, name_cam.as_ptr()).is_ok());
            assert!(add_filter(graph, null_renderer, name_null.as_ptr()).is_ok());
            let out_pin = first_pin(softcam);
            let in_pin = first_pin(null_renderer);
            assert!(connect_direct(graph, out_pin, in_pin, std::ptr::null()).is_ok());
            release(out_pin);
            release(in_pin);

            let control = qi(graph, &IID_IMEDIA_CONTROL);
            let mc_run: unsafe extern "system" fn(*mut c_void) -> HRESULT = std::mem::transmute(vtable_fn(control, 7));
            let mc_stop: unsafe extern "system" fn(*mut c_void) -> HRESULT = std::mem::transmute(vtable_fn(control, 9));

            // Starting the consumer connects against the parked neutral slate immediately.
            assert!(mc_run(control).is_ok());
            let deadline = Instant::now() + Duration::from_secs(2);
            while !camera.is_connected() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(25));
            }
            assert!(camera.is_connected(), "running consumer must connect while parked on the neutral slate");

            // Stopping the consumer returns is_connected() to false after the receiver watchdog expires.
            assert!(mc_stop(control).is_ok());
            let deadline = Instant::now() + Duration::from_secs(2);
            while camera.is_connected() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(25));
            }
            assert!(!camera.is_connected(), "stopping consumer must return is_connected() to false");

            // A second consumer start connects again on the same parked camera.
            assert!(mc_run(control).is_ok());
            let deadline = Instant::now() + Duration::from_secs(2);
            while !camera.is_connected() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(25));
            }
            assert!(camera.is_connected(), "second consumer open must connect again");

            let _ = mc_stop(control);
            drop(camera);
            release(control);
            release(null_renderer);
            release(graph);
            release(softcam);
            drop(null_unk);
            drop(graph_unk);
            drop(softcam_unk);
            drop(factory);
            drop(lib);
            if com_hr.is_ok() {
                CoUninitialize();
            }
        }
    }
}
