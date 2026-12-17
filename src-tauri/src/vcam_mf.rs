//! "Plugcam Camera" on Windows 11: a Media Foundation virtual camera (`vcam/mf`).
//!
//! The Windows Frame Server loads our COM source (`plugcam_mf_<version>.dll`) in Session 0. This
//! module creates the session-lifetime `IMFVirtualCamera`, then feeds NV12 frames through the
//! shared-memory ring the source created (layout and mapping-name contract: `vcam/mf/include/
//! plugcam_mf_abi.h`; the unit tests compare this file with that header). `mfsensorgroup.dll` is
//! bound at run time so Windows 10 starts the app without it.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::mem::offset_of;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI32, AtomicI64, Ordering, fence};
use std::time::Duration;

use sha2::{Digest, Sha256};
use windows::Win32::Foundation::{CloseHandle, E_ACCESSDENIED, HANDLE, HLOCAL, LocalFree};
use windows::Win32::Media::MediaFoundation::{
    IMFAsyncCallback, IMFVirtualCamera, MF_VERSION, MFSTARTUP_NOSOCKET, MFShutdown, MFStartup, MFVirtualCameraAccess,
    MFVirtualCameraAccess_CurrentUser, MFVirtualCameraLifetime, MFVirtualCameraLifetime_Session, MFVirtualCameraType,
    MFVirtualCameraType_SoftwareCameraSource,
};
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::System::Com::CoIncrementMTAUsage;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6464KEY, RegDeleteTreeW, RegGetValueW,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::{GUID, HRESULT, HSTRING, Interface, PCWSTR, s, w};

use crate::vcam::VcamError;

// ---- The contract with vcam/mf/include/plugcam_mf_abi.h -----------------------------------------

pub const CLSID_PLUGCAM_MF_SOURCE: GUID = GUID::from_u128(0x95018EAA_ABD3_4664_B473_F11857C814B6);
const CLSID_STRING: PCWSTR = w!("{95018EAA-ABD3-4664-B473-F11857C814B6}");
pub const CLSID_PLUGCAM_MF_STRING: &str = "{95018EAA-ABD3-4664-B473-F11857C814B6}";
/// Must match `CLSID_DShowSoftcam` in vcam/src/softcam/softcam.cpp.
const CLSID_DSHOW_STRING: &str = crate::platform::VCAM_CLSID;

const MF_PLUGCAM_MAP_NAME: GUID = GUID::from_u128(0x3E9D6310_17A2_43E1_8BB7_FC83C4475F91);
const MF_PLUGCAM_OWNER_SID: GUID = GUID::from_u128(0xE41B7DB8_EF74_47A0_B4E2_66A9CCCDCA16);
const MF_PLUGCAM_NONCE: GUID = GUID::from_u128(0x4251A58D_1414_4CB4_A0FF_3FF02CAB51AA);
const MF_PLUGCAM_ABI_VERSION: GUID = GUID::from_u128(0xC3A2913E_4416_4101_BC99_3908EF47CDAC);
const MF_PLUGCAM_INITIAL_SIZE: GUID = GUID::from_u128(0x07CD6B90_E9A0_41C2_905F_5660428784C7);
const MF_PLUGCAM_INITIAL_RATE: GUID = GUID::from_u128(0x897E055C_5B65_4A78_B7AC_77CAEA5C60FE);

const MAPPING_PREFIX: &str = "Global\\PlugcamMf_";
const NONCE_LENGTH: usize = 32;
const MAGIC: [u8; 4] = *b"PCMF";
const ABI_VERSION: u16 = 1;
const HEADER_BYTES: u16 = 256;
const FORMAT_NV12: u32 = 1;
const MAX_WIDTH: u32 = 3840;
const MAX_HEIGHT: u32 = 3840;
const SLOT_CAPACITY: u32 = 12_443_648;
const SLOT0_OFFSET: u32 = 4096;
const SLOT1_OFFSET: u32 = SLOT0_OFFSET + SLOT_CAPACITY;
const MAPPING_SIZE: u32 = SLOT0_OFFSET + 2 * SLOT_CAPACITY;

const FRAME_BLACK: u32 = 1 << 0;
const FRAME_PRODUCER_LIVE: u32 = 1 << 1;

/// The sizes the camera offers: `OutputAspect::vcam_size` for every shape and tier.
const ALLOWED_SIZES: [(u32, u32); 16] = [
    (1280, 720),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
    (960, 720),
    (1440, 1080),
    (1920, 1440),
    (2880, 2160),
    (720, 720),
    (1080, 1080),
    (1440, 1440),
    (2160, 2160),
    (720, 1280),
    (1080, 1920),
    (1440, 2560),
    (2160, 3840),
];
const ALLOWED_RATES: [u32; 2] = [30, 60];

/// The shared header. The producer (this app) owns the frame and config blocks; only the COM
/// source writes the sink block. Each block is a seqlock: an even sequence is stable.
#[repr(C, align(8))]
struct PlugcamMfHeader {
    magic: [u8; 4],
    abi_version: u16,
    header_bytes: u16,
    mapping_size: u32,
    slot_capacity: u32,
    max_width: u32,
    max_height: u32,
    format_code: u32,
    reserved0: u32,

    seq: i64,
    active_slot: i32,
    frame_flags: u32,
    frame_counter: u64,
    producer_qpc: i64,
    frame_width: u32,
    frame_height: u32,
    y_stride: u32,
    uv_stride: u32,
    valid_bytes: u32,
    producer_pid: u32,
    slot0_offset: u64,
    slot1_offset: u64,

    config_seq: i32,
    preferred_width: u32,
    preferred_height: u32,
    preferred_fps_num: u32,
    preferred_fps_den: u32,
    reserved1: u32,

    sink_seq: i32,
    streaming: u32,
    active_width: u32,
    active_height: u32,
    active_fps_num: u32,
    active_fps_den: u32,
    active_subtype: u32,
    stream_epoch: u32,
    reserved2: [u8; 96],
}

/// Declares every field's byte offset once: a compile-time check against `PlugcamMfHeader` and
/// a table the tests compare with the header's `static_assert(offsetof(...))` lines.
macro_rules! header_offsets {
    ($($field:ident = $offset:literal),+ $(,)?) => {
        $(const _: () = assert!(offset_of!(PlugcamMfHeader, $field) == $offset);)+
        #[cfg(test)]
        const HEADER_OFFSETS: &[(&str, usize)] = &[$((stringify!($field), $offset)),+];
    };
}

header_offsets! {
    magic = 0, abi_version = 4, header_bytes = 6, mapping_size = 8, slot_capacity = 12, max_width = 16,
    max_height = 20, format_code = 24, reserved0 = 28, seq = 32, active_slot = 40, frame_flags = 44,
    frame_counter = 48, producer_qpc = 56, frame_width = 64, frame_height = 68, y_stride = 72, uv_stride = 76,
    valid_bytes = 80, producer_pid = 84, slot0_offset = 88, slot1_offset = 96, config_seq = 104,
    preferred_width = 108, preferred_height = 112, preferred_fps_num = 116, preferred_fps_den = 120,
    reserved1 = 124, sink_seq = 128, streaming = 132, active_width = 136, active_height = 140,
    active_fps_num = 144, active_fps_den = 148, active_subtype = 152, stream_epoch = 156, reserved2 = 160,
}
const _: () = assert!(size_of::<PlugcamMfHeader>() == 256);
const _: () = assert!(align_of::<PlugcamMfHeader>() == 8);
const _: () = assert!(SLOT1_OFFSET == 12_447_744 && MAPPING_SIZE == 24_891_392);

fn nv12_bytes(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height) * 3 / 2
}

fn is_allowed(width: u32, height: u32, fps: u32) -> bool {
    ALLOWED_SIZES.contains(&(width, height)) && ALLOWED_RATES.contains(&fps)
}

fn is_allowed_size(width: u32, height: u32) -> bool {
    ALLOWED_SIZES.contains(&(width, height))
}

/// `Global\PlugcamMf_` + lowercase hex SHA-256 of the 32 ASCII bytes of the nonce. Kernel object
/// names are world-listable, so the name must not reveal the nonce the source checks it against.
fn map_name_for_nonce(nonce: &str) -> String {
    let digest = Sha256::digest(nonce.as_bytes());
    let mut name = String::with_capacity(MAPPING_PREFIX.len() + 64);
    name.push_str(MAPPING_PREFIX);
    for byte in digest.iter() {
        name.push_str(&format!("{byte:02x}"));
    }
    name
}

// ---- The shared memory ---------------------------------------------------------------------------

macro_rules! read_field {
    ($hdr:expr, $field:ident) => {
        // SAFETY: `Shm` is built only from a pointer to a live mapping (or test buffer) of the whole header.
        unsafe { std::ptr::addr_of!((*$hdr).$field).read_volatile() }
    };
}
macro_rules! write_field {
    ($hdr:expr, $field:ident, $value:expr) => {
        // SAFETY: as for `read_field`; the producer is the only writer of the fields it writes.
        unsafe { std::ptr::addr_of_mut!((*$hdr).$field).write_volatile($value) }
    };
}

/// What the COM source says it is doing with the camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sink {
    streaming: bool,
    width: u32,
    height: u32,
}

/// The mapped ring. Copyable: the owner (`Attached`, or a test buffer) keeps the memory alive.
#[derive(Clone, Copy)]
struct Shm {
    header: *mut PlugcamMfHeader,
}

impl Shm {
    /// The static fields an existing mapping must carry before it is trusted; the source writes
    /// the magic last, so a name that is visible before the header is ready is rejected.
    fn is_compatible(self) -> bool {
        let h = self.header;
        read_field!(h, magic) == MAGIC
            && read_field!(h, abi_version) == ABI_VERSION
            && read_field!(h, header_bytes) == HEADER_BYTES
            && read_field!(h, mapping_size) == MAPPING_SIZE
            && read_field!(h, slot_capacity) == SLOT_CAPACITY
            && read_field!(h, max_width) == MAX_WIDTH
            && read_field!(h, max_height) == MAX_HEIGHT
            && read_field!(h, format_code) == FORMAT_NV12
            && read_field!(h, slot0_offset) == u64::from(SLOT0_OFFSET)
            && read_field!(h, slot1_offset) == u64::from(SLOT1_OFFSET)
    }

    fn seq(self) -> &'static AtomicI64 {
        // SAFETY: `seq` is 8-aligned inside the header and lives as long as the mapping.
        unsafe { AtomicI64::from_ptr(std::ptr::addr_of_mut!((*self.header).seq)) }
    }

    fn config_seq(self) -> &'static AtomicI32 {
        // SAFETY: as for `seq`.
        unsafe { AtomicI32::from_ptr(std::ptr::addr_of_mut!((*self.header).config_seq)) }
    }

    fn sink_seq(self) -> &'static AtomicI32 {
        // SAFETY: as for `seq`.
        unsafe { AtomicI32::from_ptr(std::ptr::addr_of_mut!((*self.header).sink_seq)) }
    }

    fn slot_ptr(self, slot: i32) -> *mut u8 {
        let offset = if slot == 0 { SLOT0_OFFSET } else { SLOT1_OFFSET };
        // SAFETY: both slots lie inside the mapping (`MAPPING_SIZE`).
        unsafe { self.header.cast::<u8>().add(offset as usize) }
    }

    /// Copies `frame` into the slot the source is not showing, then flips to it. The unused slot is
    /// never touched otherwise, so an idle camera keeps its demand-zero pages.
    fn publish_frame(self, frame: &[u8], width: u32, height: u32, qpc: i64) {
        let h = self.header;
        debug_assert_eq!(frame.len() as u64, nv12_bytes(width, height));
        let target = 1 - (read_field!(h, active_slot) & 1);
        // SAFETY: the NV12 size of an allowed mode is at most `SLOT_CAPACITY`, checked by the caller.
        unsafe { std::ptr::copy_nonoverlapping(frame.as_ptr(), self.slot_ptr(target), frame.len()) };

        let seq = self.seq();
        let before = seq.load(Ordering::Relaxed);
        seq.store(before.wrapping_add(1), Ordering::Relaxed);
        fence(Ordering::SeqCst);
        write_field!(h, active_slot, target);
        write_field!(h, frame_flags, FRAME_PRODUCER_LIVE);
        let counter = read_field!(h, frame_counter);
        write_field!(h, frame_counter, counter.wrapping_add(1));
        write_field!(h, producer_qpc, qpc);
        write_field!(h, frame_width, width);
        write_field!(h, frame_height, height);
        write_field!(h, y_stride, width);
        write_field!(h, uv_stride, width);
        write_field!(h, valid_bytes, frame.len() as u32);
        write_field!(h, producer_pid, std::process::id());
        seq.store(before.wrapping_add(2), Ordering::Release);
    }

    /// Tells the source to show black, without touching either slot.
    fn park(self) {
        let h = self.header;
        let seq = self.seq();
        let before = seq.load(Ordering::Relaxed);
        seq.store(before.wrapping_add(1), Ordering::Relaxed);
        fence(Ordering::SeqCst);
        write_field!(h, frame_flags, FRAME_BLACK);
        seq.store(before.wrapping_add(2), Ordering::Release);
    }

    fn write_config(self, (width, height, fps): (u32, u32, u32)) {
        let h = self.header;
        let seq = self.config_seq();
        let before = seq.load(Ordering::Relaxed);
        seq.store(before.wrapping_add(1), Ordering::Relaxed);
        fence(Ordering::SeqCst);
        write_field!(h, preferred_width, width);
        write_field!(h, preferred_height, height);
        write_field!(h, preferred_fps_num, fps);
        write_field!(h, preferred_fps_den, 1);
        seq.store(before.wrapping_add(2), Ordering::Release);
    }

    fn read_sink(self) -> Option<Sink> {
        let h = self.header;
        let seq = self.sink_seq();
        for _ in 0..8 {
            let before = seq.load(Ordering::Acquire);
            if before & 1 != 0 {
                std::hint::spin_loop();
                continue;
            }
            let sink = Sink {
                streaming: read_field!(h, streaming) == 1,
                width: read_field!(h, active_width),
                height: read_field!(h, active_height),
            };
            fence(Ordering::Acquire);
            if seq.load(Ordering::Relaxed) == before {
                return Some(sink);
            }
        }
        None
    }
}

/// An open view of the source's mapping.
struct Attached {
    handle: *mut c_void,
    shm: Shm,
}

impl Attached {
    /// `None` while the source has not created the mapping (or finished its header) yet.
    fn open(name: &[u16]) -> Option<Self> {
        // SAFETY: `name` is NUL-terminated; the handle and view are released in `Drop`.
        unsafe {
            let handle = OpenFileMappingW(FILE_MAP_READ | FILE_MAP_WRITE, 0, name.as_ptr());
            if handle.is_null() {
                return None;
            }
            let view = MapViewOfFile(handle, FILE_MAP_READ | FILE_MAP_WRITE, 0, 0, MAPPING_SIZE as usize);
            if view.is_null() {
                let _ = CloseHandle(HANDLE(handle));
                return None;
            }
            let attached = Self { handle, shm: Shm { header: view.cast() } };
            attached.shm.is_compatible().then_some(attached)
        }
    }
}

impl Drop for Attached {
    fn drop(&mut self) {
        // SAFETY: the view and the handle were created in `open` and are released once.
        unsafe {
            UnmapViewOfFile(self.shm.header.cast());
            let _ = CloseHandle(HANDLE(self.handle));
        }
    }
}

const FILE_MAP_WRITE: u32 = 0x0002;
const FILE_MAP_READ: u32 = 0x0004;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenFileMappingW(desired_access: u32, inherit_handle: i32, name: *const u16) -> *mut c_void;
    fn MapViewOfFile(
        mapping: *mut c_void,
        desired_access: u32,
        offset_high: u32,
        offset_low: u32,
        bytes: usize,
    ) -> *mut c_void;
    fn UnmapViewOfFile(base: *const c_void) -> i32;
    fn QueryPerformanceCounter(count: *mut i64) -> i32;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn ConvertSidToStringSidW(sid: *mut c_void, string_sid: *mut *mut u16) -> i32;
}

fn qpc_now() -> i64 {
    let mut count = 0i64;
    // SAFETY: plain out-parameter.
    unsafe { QueryPerformanceCounter(&mut count) };
    count
}

// ---- Windows 11 virtual camera -------------------------------------------------------------------

/// Keeps Media Foundation started for as long as the camera lives.
struct MfRuntime;

impl MfRuntime {
    fn start() -> Result<Self, VcamError> {
        // Keeps the process-wide MTA alive so the camera object (created on whichever thread
        // creates it) is not torn down with a short-lived thread's implicit apartment.
        static MTA: OnceLock<()> = OnceLock::new();
        MTA.get_or_init(|| {
            // SAFETY: no preconditions; the usage is intentionally never released.
            let _ = unsafe { CoIncrementMTAUsage() };
        });
        // SAFETY: balanced by `MFShutdown` in `Drop`.
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET) }.map_err(|e| mf_error("MFStartup", &e))?;
        Ok(Self)
    }
}

impl Drop for MfRuntime {
    fn drop(&mut self) {
        // SAFETY: pairs the `MFStartup` in `start`.
        let _ = unsafe { MFShutdown() };
    }
}

type CreateVirtualCamera = unsafe extern "system" fn(
    MFVirtualCameraType,
    MFVirtualCameraLifetime,
    MFVirtualCameraAccess,
    PCWSTR,
    PCWSTR,
    *const GUID,
    u32,
    *mut *mut c_void,
) -> HRESULT;

/// `MFCreateVirtualCamera`, bound at run time: `mfsensorgroup.dll` does not exist before Windows 11.
fn create_virtual_camera_fn() -> Option<CreateVirtualCamera> {
    static FUNCTION: OnceLock<Option<CreateVirtualCamera>> = OnceLock::new();
    *FUNCTION.get_or_init(|| {
        // SAFETY: the module stays loaded for the life of the process; the symbol has this signature.
        unsafe {
            let module = LoadLibraryExW(w!("mfsensorgroup.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let function = GetProcAddress(module, s!("MFCreateVirtualCamera"))?;
            Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, CreateVirtualCamera>(function))
        }
    })
}

fn mf_error(stage: &'static str, error: &windows::core::Error) -> VcamError {
    let hresult = error.code().0 as u32;
    if error.code() == E_ACCESSDENIED {
        VcamError::AccessDenied { stage, hresult }
    } else {
        VcamError::Mf { stage, hresult }
    }
}

/// The current user's SID in its canonical string form (the source grants it read/write access).
fn current_user_sid() -> Result<String, VcamError> {
    // SAFETY: standard two-call token query; the SID string is freed with `LocalFree`.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).map_err(|e| mf_error("OpenProcessToken", &e))?;
        let mut needed = 0u32;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut needed);
        let mut buffer = vec![0u64; (needed as usize).div_ceil(8).max(1)];
        let queried = GetTokenInformation(token, TokenUser, Some(buffer.as_mut_ptr().cast()), needed, &mut needed);
        let _ = CloseHandle(token);
        queried.map_err(|e| mf_error("GetTokenInformation", &e))?;
        let sid = (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        let mut text: *mut u16 = std::ptr::null_mut();
        if ConvertSidToStringSidW(sid.0, &mut text) == 0 {
            return Err(mf_error("ConvertSidToStringSidW", &windows::core::Error::from_thread()));
        }
        let sid = PCWSTR(text).to_string().unwrap_or_default();
        let _ = LocalFree(Some(HLOCAL(text.cast())));
        Ok(sid)
    }
}

const ATTACH_TIMEOUT: Duration = Duration::from_secs(2);
const ATTACH_INTERVAL: Duration = Duration::from_millis(50);

/// A live Media Foundation virtual camera. It stays registered with Windows for as long as this
/// value lives (the app's lifetime in the Windows 11 mode); `park` shows black while no phone
/// feeds it. Frames are NV12, rows top to bottom, no padding.
pub struct MfCamera {
    vcam: IMFVirtualCamera,
    map_name: Vec<u16>,
    /// Opened lazily: Frame Server creates the mapping when it activates the source, which can
    /// take a moment after `Start`.
    attached: RefCell<Option<Attached>>,
    /// The mode Frame Server cached from `StreamDescriptor` when this camera started.
    advertised: (u32, u32, u32),
    preferred: Cell<(u32, u32, u32)>,
    // Declared last so Media Foundation stays started until the camera object is released.
    _runtime: MfRuntime,
}

// Used from one thread at a time (behind the pipeline's mutex); the interface pointer is agile.
unsafe impl Send for MfCamera {}

impl MfCamera {
    pub fn create(width: u32, height: u32, fps: u32) -> Result<Self, VcamError> {
        let (width, height, fps) = if is_allowed(width, height, fps) { (width, height, fps) } else { (1280, 720, 30) };
        let create = create_virtual_camera_fn().ok_or(VcamError::Unsupported)?;
        let runtime = MfRuntime::start()?;

        let mut random = [0u8; 16];
        getrandom::fill(&mut random).map_err(|e| VcamError::Setup(format!("random nonce: {e}")))?;
        let nonce: String = random.iter().map(|b| format!("{b:02x}")).collect();
        debug_assert_eq!(nonce.len(), NONCE_LENGTH);
        let map_name = map_name_for_nonce(&nonce);
        let sid = current_user_sid()?;

        let mut raw = std::ptr::null_mut();
        // SAFETY: the constants are valid wide strings; `raw` receives an owned interface pointer.
        let vcam = unsafe {
            create(
                MFVirtualCameraType_SoftwareCameraSource,
                MFVirtualCameraLifetime_Session,
                MFVirtualCameraAccess_CurrentUser,
                w!("Plugcam Camera"),
                CLSID_STRING,
                std::ptr::null(),
                0,
                &mut raw,
            )
            .ok()
            .map_err(|e| mf_error("MFCreateVirtualCamera", &e))?;
            IMFVirtualCamera::from_raw(raw)
        };

        // The attributes travel to the source with the activation (not as device properties).
        let started = (|| {
            // SAFETY: plain COM calls on the camera we own.
            unsafe {
                vcam.SetString(&MF_PLUGCAM_MAP_NAME, &HSTRING::from(map_name.as_str()))?;
                vcam.SetString(&MF_PLUGCAM_OWNER_SID, &HSTRING::from(sid.as_str()))?;
                vcam.SetString(&MF_PLUGCAM_NONCE, &HSTRING::from(nonce.as_str()))?;
                vcam.SetUINT32(&MF_PLUGCAM_ABI_VERSION, u32::from(ABI_VERSION))?;
                vcam.SetUINT64(&MF_PLUGCAM_INITIAL_SIZE, (u64::from(width) << 32) | u64::from(height))?;
                vcam.SetUINT64(&MF_PLUGCAM_INITIAL_RATE, (u64::from(fps) << 32) | 1)?;
                vcam.Start(None::<&IMFAsyncCallback>)
            }
        })();
        if let Err(e) = started {
            // SAFETY: releases what the half-built camera holds.
            let _ = unsafe { vcam.Shutdown() };
            return Err(mf_error("IMFVirtualCamera::Start", &e));
        }

        let camera = Self {
            vcam,
            map_name: map_name.encode_utf16().chain(Some(0)).collect(),
            attached: RefCell::new(None),
            advertised: (width, height, fps),
            preferred: Cell::new((width, height, fps)),
            _runtime: runtime,
        };
        let deadline = std::time::Instant::now() + ATTACH_TIMEOUT;
        while camera.shm().is_none() && std::time::Instant::now() < deadline {
            std::thread::sleep(ATTACH_INTERVAL);
        }
        if camera.shm().is_none() {
            log::warn!("the Media Foundation camera has not been activated yet; frames wait for it");
        }
        Ok(camera)
    }

    fn shm(&self) -> Option<Shm> {
        if let Some(attached) = &*self.attached.borrow() {
            return Some(attached.shm);
        }
        let attached = Attached::open(&self.map_name)?;
        let shm = attached.shm;
        shm.write_config(self.preferred.get());
        *self.attached.borrow_mut() = Some(attached);
        Some(shm)
    }

    /// The size frames must have: what the app that opened the camera negotiated, else the
    /// size the app prefers.
    fn size(&self) -> (u32, u32) {
        let (width, height, _) = self.preferred.get();
        match self.shm().and_then(Shm::read_sink) {
            Some(sink) if sink.streaming && is_allowed_size(sink.width, sink.height) => (sink.width, sink.height),
            _ => (width, height),
        }
    }

    pub fn width(&self) -> u32 {
        self.size().0
    }

    pub fn height(&self) -> u32 {
        self.size().1
    }

    pub fn frame_len(&self) -> usize {
        let (width, height) = self.size();
        nv12_bytes(width, height) as usize
    }

    /// Publishes one NV12 frame. A frame that fits neither the negotiated nor the preferred size
    /// (the picture was sized before the apps changed it) is dropped.
    pub fn send_frame(&self, nv12: &[u8]) {
        let Some(shm) = self.shm() else { return };
        let (width, height, _) = self.preferred.get();
        let negotiated = shm.read_sink().filter(|s| s.streaming).map(|s| (s.width, s.height));
        let size = [negotiated, Some((width, height))]
            .into_iter()
            .flatten()
            .find(|&(w, h)| is_allowed_size(w, h) && nv12_bytes(w, h) == nv12.len() as u64 && nv12.len() <= SLOT_CAPACITY as usize);
        match size {
            Some((w, h)) => shm.publish_frame(nv12, w, h, qpc_now()),
            None => log::debug!("dropped a {}-byte frame that fits no camera size", nv12.len()),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.shm().and_then(Shm::read_sink).is_some_and(|sink| sink.streaming)
    }

    /// Shows black to apps that have the camera open; the slots stay as they are.
    pub fn park(&self) {
        if let Some(shm) = self.shm() {
            shm.park();
        }
    }

    /// The `(width, height, fps)` Windows Frame Server cached when this virtual camera started.
    pub fn advertised_mode(&self) -> (u32, u32, u32) {
        self.advertised
    }

    /// Changes the mode offered to apps opening the camera from now on. `false` for a mode
    /// the source does not offer.
    pub fn set_preferred(&mut self, width: u32, height: u32, fps: u32) -> bool {
        if !is_allowed(width, height, fps) {
            return false;
        }
        self.preferred.set((width, height, fps));
        if let Some(shm) = self.shm() {
            shm.write_config((width, height, fps));
        }
        true
    }
}

impl Drop for MfCamera {
    fn drop(&mut self) {
        // The camera disappears from apps within a second of `Shutdown`.
        // SAFETY: the last use of the interface; the mapping is released with `attached`.
        let _ = unsafe { self.vcam.Shutdown() };
    }
}

// ---- Which camera mode this PC is in -------------------------------------------------------------

/// The versioned file name the installer puts in `resources`: Frame Server keeps the previous
/// version's file locked while an upgrade runs, so every version has its own.
pub const MF_DLL_NAME: &str = concat!("plugcam_mf_", env!("CARGO_PKG_VERSION"), ".dll");

pub fn locate_mf_dll() -> Option<PathBuf> {
    crate::resources::find(MF_DLL_NAME, "PLUGCAM_MF_DLL")
}

/// A `REG_SZ` value of the 64-bit registry view; `None` when the key or value is missing or empty.
fn registry_string(root: HKEY, subkey: &str, value: PCWSTR) -> Option<String> {
    let key = HSTRING::from(subkey);
    let mut buffer = [0u16; 1024];
    let mut bytes = (buffer.len() * 2) as u32;
    // SAFETY: `buffer` and `bytes` describe the same writable region.
    let status = unsafe {
        RegGetValueW(
            root,
            &key,
            value,
            RRF_RT_REG_SZ | RRF_SUBKEY_WOW6464KEY,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    if status.0 != 0 {
        return None;
    }
    let text = String::from_utf16_lossy(&buffer[..(bytes as usize / 2).saturating_sub(1)]);
    (!text.is_empty()).then_some(text)
}

/// The machine-wide (64-bit HKLM) default value of `CLSID\<clsid>\InprocServer32`.
fn registered_server(clsid: &str) -> Option<String> {
    registry_string(HKEY_LOCAL_MACHINE, &format!(r"SOFTWARE\Classes\CLSID\{clsid}\InprocServer32"), PCWSTR::null())
}

const CONSENT_STORE_WEBCAM: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam";

/// Whether Windows' camera privacy setting is off for this user, for this PC, or for desktop apps.
/// When Media Foundation refuses the camera with "access denied", this is why.
pub fn camera_privacy_denied() -> bool {
    let non_packaged = format!(r"{CONSENT_STORE_WEBCAM}\NonPackaged");
    consent_denied([
        registry_string(HKEY_CURRENT_USER, CONSENT_STORE_WEBCAM, w!("Value")),
        registry_string(HKEY_CURRENT_USER, &non_packaged, w!("Value")),
        registry_string(HKEY_LOCAL_MACHINE, CONSENT_STORE_WEBCAM, w!("Value")),
    ])
}

/// The three `ConsentStore\webcam` values (per-user, per-user desktop apps, per-machine): any
/// `Deny` means Windows blocks the camera.
fn consent_denied(values: impl IntoIterator<Item = Option<String>>) -> bool {
    values.into_iter().flatten().any(|value| value.eq_ignore_ascii_case("Deny"))
}

/// The registered Media Foundation source, if its file is there.
pub fn mf_registered_path() -> Option<PathBuf> {
    mf_registration(registered_server(CLSID_PLUGCAM_MF_STRING)).1
}

/// Whether the source's CLSID is in the 64-bit HKLM registry, whether or not its file is still
/// there: the camera mode is registry truth, a missing file is a missing camera.
pub fn mf_clsid_registered() -> bool {
    mf_registration(registered_server(CLSID_PLUGCAM_MF_STRING)).0
}

/// `(CLSID registered, registered file that exists)` for the registry's server path.
pub(crate) fn mf_registration(server: Option<String>) -> (bool, Option<PathBuf>) {
    let registered = server.is_some();
    (registered, server.map(PathBuf::from).filter(|p| p.is_file()))
}

pub fn dshow_clsid_registered() -> bool {
    registered_server(CLSID_DSHOW_STRING).is_some()
}

pub fn is_win11() -> bool {
    crate::platform::windows_build() >= 22000
}

/// Removes the source's CLSID key, for the case its file is gone and `regsvr32 /u` cannot run.
pub fn delete_mf_clsid() -> Result<(), String> {
    let key = HSTRING::from(format!(r"SOFTWARE\Classes\CLSID\{CLSID_PLUGCAM_MF_STRING}"));
    // SAFETY: plain registry call.
    let status = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, &key) };
    // ERROR_FILE_NOT_FOUND / ERROR_PATH_NOT_FOUND: nothing was registered.
    if matches!(status.0, 0 | 2 | 3) { Ok(()) } else { Err(format!("deleting the camera registration failed ({})", status.0)) }
}

/// Frame Server runs as `LOCAL SERVICE` and cannot load a DLL from a user profile, so the
/// Windows 11 camera needs the source under `Program Files`. `PLUGCAM_ALLOW_MF_DEV=1` lifts this
/// for a development build.
pub fn mf_dll_machine_wide() -> bool {
    if std::env::var_os("PLUGCAM_ALLOW_MF_DEV").is_some_and(|v| v == "1") {
        return true;
    }
    let Some(dll) = locate_mf_dll() else { return false };
    ["ProgramFiles", "ProgramW6432"]
        .iter()
        .filter_map(std::env::var_os)
        .any(|root| is_under(&dll, Path::new(&root)))
}

fn is_under(path: &Path, root: &Path) -> bool {
    let lower = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    !root.as_os_str().is_empty() && lower(path).starts_with(lower(root))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{OUTPUT_ASPECTS, TIERS};

    const ABI_HEADER: &str = include_str!("../../vcam/mf/include/plugcam_mf_abi.h");

    /// The text of `inline constexpr <type> name = ...;` or `name{...};`, without `//` comments.
    fn cpp_declaration(source: &str, name: &str) -> String {
        let at = [format!(" {name} ="), format!(" {name}{{")]
            .iter()
            .find_map(|pattern| source.find(pattern.as_str()))
            .unwrap_or_else(|| panic!("{name} is not declared in the header"));
        let rest: String = source[at..].lines().map(|line| line.split("//").next().unwrap()).collect::<Vec<_>>().join(" ");
        rest[..rest.find(';').unwrap()].to_string()
    }

    /// A `kName = 12 * kOther + 3u;` constant, evaluated.
    fn cpp_int(source: &str, name: &str) -> u64 {
        let declaration = cpp_declaration(source, name);
        let expression = declaration.split_once('=').unwrap().1;
        expression
            .split('+')
            .map(|sum| {
                sum.split('*')
                    .map(|factor| {
                        let factor = factor.trim().trim_end_matches('u');
                        factor.parse().unwrap_or_else(|_| cpp_int(source, factor))
                    })
                    .product::<u64>()
            })
            .sum()
    }

    fn hex_literals(text: &str) -> Vec<u64> {
        text.split(|c: char| !c.is_ascii_alphanumeric())
            .filter_map(|token| token.strip_prefix("0x"))
            .map(|digits| u64::from_str_radix(digits, 16).unwrap())
            .collect()
    }

    fn cpp_guid(source: &str, name: &str) -> GUID {
        let declaration = cpp_declaration(source, name);
        let values = hex_literals(declaration.split_once('{').unwrap().1);
        assert_eq!(values.len(), 11, "{name}");
        let tail = values[3..].iter().fold(0u128, |acc, byte| (acc << 8) | u128::from(*byte as u8));
        GUID::from_u128((u128::from(values[0]) << 96) | (u128::from(values[1]) << 80) | (u128::from(values[2]) << 64) | tail)
    }

    fn cpp_pairs(source: &str, name: &str) -> Vec<(u32, u32)> {
        let body = cpp_declaration(source, name);
        let numbers: Vec<u32> = body
            .split_once('=')
            .unwrap()
            .1
            .split(|c: char| !c.is_ascii_digit())
            .filter(|t| !t.is_empty())
            .map(|t| t.parse().unwrap())
            .collect();
        numbers.chunks(2).map(|pair| (pair[0], pair[1])).collect()
    }

    #[test]
    fn rust_constants_match_the_cpp_header() {
        for (name, rust) in [
            ("CLSID_PlugcamMfSource", CLSID_PLUGCAM_MF_SOURCE),
            ("MF_PLUGCAM_MAP_NAME", MF_PLUGCAM_MAP_NAME),
            ("MF_PLUGCAM_OWNER_SID", MF_PLUGCAM_OWNER_SID),
            ("MF_PLUGCAM_NONCE", MF_PLUGCAM_NONCE),
            ("MF_PLUGCAM_ABI_VERSION", MF_PLUGCAM_ABI_VERSION),
            ("MF_PLUGCAM_INITIAL_SIZE", MF_PLUGCAM_INITIAL_SIZE),
            ("MF_PLUGCAM_INITIAL_RATE", MF_PLUGCAM_INITIAL_RATE),
        ] {
            assert_eq!(cpp_guid(ABI_HEADER, name), rust, "{name}");
        }
        assert!(ABI_HEADER.contains(&format!("kClsidString[] = L\"{CLSID_PLUGCAM_MF_STRING}\"")));
        assert!(ABI_HEADER.contains(&format!("kMappingPrefix = L\"{}\"", MAPPING_PREFIX.replace('\\', "\\\\"))));
        assert!(ABI_HEADER.contains("kMagic[4] = {'P', 'C', 'M', 'F'}") && MAGIC == *b"PCMF");
        assert_eq!(cpp_int(ABI_HEADER, "kNonceLength") as usize, NONCE_LENGTH);
        assert_eq!(cpp_int(ABI_HEADER, "kAbiVersion"), u64::from(ABI_VERSION));
        assert_eq!(cpp_int(ABI_HEADER, "kHeaderBytes"), u64::from(HEADER_BYTES));
        assert_eq!(cpp_int(ABI_HEADER, "kFormatNv12"), u64::from(FORMAT_NV12));
        assert_eq!(cpp_int(ABI_HEADER, "kMaxWidth"), u64::from(MAX_WIDTH));
        assert_eq!(cpp_int(ABI_HEADER, "kMaxHeight"), u64::from(MAX_HEIGHT));
        assert_eq!(cpp_int(ABI_HEADER, "kSlotCapacity"), u64::from(SLOT_CAPACITY));
        assert_eq!(cpp_int(ABI_HEADER, "kSlot0Offset"), u64::from(SLOT0_OFFSET));
        assert_eq!(cpp_int(ABI_HEADER, "kSlot1Offset"), u64::from(SLOT1_OFFSET));
        assert_eq!(cpp_int(ABI_HEADER, "kMappingSize"), u64::from(MAPPING_SIZE));
        for (name, flag) in [("kFrameBlack", FRAME_BLACK), ("kFrameProducerLive", FRAME_PRODUCER_LIVE)] {
            assert!(ABI_HEADER.contains(&format!("{name} = 1u << {};", flag.trailing_zeros())), "{name}");
        }
        assert_eq!(cpp_int(ABI_HEADER, "kMapNameDigestChars"), 64);
        assert_eq!(map_name_for_nonce(&"0".repeat(NONCE_LENGTH)).len(), cpp_int(ABI_HEADER, "kMapNameLength") as usize);
    }

    #[test]
    fn allowed_modes_match_the_cpp_header_and_the_output_settings() {
        assert_eq!(cpp_pairs(ABI_HEADER, "kAllowedSizes[16]"), ALLOWED_SIZES);
        assert_eq!(cpp_pairs(ABI_HEADER, "kAllowedRates[2]"), ALLOWED_RATES.map(|fps| (fps, 1)));
        assert!(cpp_declaration(ABI_HEADER, "kFallbackMode").replace(' ', "").contains("{{1280,720},{30,1}}"));
        for aspect in OUTPUT_ASPECTS {
            for tier in TIERS {
                assert!(ALLOWED_SIZES.contains(&aspect.vcam_size(tier)), "{aspect:?} at {tier}");
            }
        }
        assert_eq!(ALLOWED_SIZES.len(), OUTPUT_ASPECTS.len() * TIERS.len());
    }

    #[test]
    fn header_offsets_match_the_cpp_static_asserts() {
        let declared: Vec<(&str, usize)> = ABI_HEADER
            .lines()
            .filter_map(|line| line.trim().strip_prefix("static_assert(offsetof(PlugcamMfHeader, "))
            .map(|rest| {
                let (field, rest) = rest.split_once(')').unwrap();
                let offset = rest.trim_start().strip_prefix("==").unwrap().trim().trim_end_matches(");").trim();
                (field, offset.parse().unwrap())
            })
            .collect();
        assert_eq!(declared, HEADER_OFFSETS);
        assert_eq!(size_of::<PlugcamMfHeader>(), 256);
    }

    #[test]
    fn map_name_is_the_sha256_of_the_nonce_text() {
        let name = map_name_for_nonce("0123456789abcdef0123456789abcdef");
        assert_eq!(name, "Global\\PlugcamMf_3eb1bd439947eb762998e566ccc2e099c791118b2f40579cc4f7da2b5061b7f9");
        assert_eq!(name.len(), 81);
        assert!(!name.contains("0123456789abcdef"));
    }

    /// A zeroed buffer laid out like the mapping (demand-zero, like the real one).
    struct Ring(Vec<u64>);

    impl Ring {
        fn new() -> Self {
            let mut ring = Self(vec![0u64; MAPPING_SIZE as usize / 8]);
            let shm = ring.shm();
            write_field!(shm.header, magic, MAGIC);
            write_field!(shm.header, abi_version, ABI_VERSION);
            write_field!(shm.header, header_bytes, HEADER_BYTES);
            write_field!(shm.header, mapping_size, MAPPING_SIZE);
            write_field!(shm.header, slot_capacity, SLOT_CAPACITY);
            write_field!(shm.header, max_width, MAX_WIDTH);
            write_field!(shm.header, max_height, MAX_HEIGHT);
            write_field!(shm.header, format_code, FORMAT_NV12);
            write_field!(shm.header, slot0_offset, u64::from(SLOT0_OFFSET));
            write_field!(shm.header, slot1_offset, u64::from(SLOT1_OFFSET));
            write_field!(shm.header, frame_flags, FRAME_BLACK);
            ring
        }

        fn shm(&mut self) -> Shm {
            Shm { header: self.0.as_mut_ptr().cast() }
        }

        fn slot(&self, index: usize) -> &[u8] {
            let bytes = unsafe { std::slice::from_raw_parts(self.0.as_ptr().cast::<u8>(), MAPPING_SIZE as usize) };
            let start = if index == 0 { SLOT0_OFFSET } else { SLOT1_OFFSET } as usize;
            &bytes[start..start + SLOT_CAPACITY as usize]
        }
    }

    #[test]
    fn frames_alternate_slots_and_park_leaves_both_untouched() {
        let mut ring = Ring::new();
        let shm = ring.shm();
        assert!(shm.is_compatible());
        let h = shm.header;
        let a = vec![0x11u8; nv12_bytes(1280, 720) as usize];
        let b = vec![0x22u8; nv12_bytes(1280, 720) as usize];

        shm.publish_frame(&a, 1280, 720, 7);
        assert_eq!(read_field!(h, active_slot), 1, "the first frame goes to the slot the source is not showing");
        assert_eq!(read_field!(h, frame_flags), FRAME_PRODUCER_LIVE);
        assert_eq!((read_field!(h, frame_width), read_field!(h, frame_height)), (1280, 720));
        assert_eq!((read_field!(h, y_stride), read_field!(h, uv_stride)), (1280, 1280));
        assert_eq!(read_field!(h, valid_bytes) as usize, a.len());
        assert_eq!(read_field!(h, frame_counter), 1);
        assert_eq!(shm.seq().load(Ordering::Relaxed) % 2, 0);
        assert_eq!(&ring.slot(1)[..a.len()], &a[..]);
        assert!(ring.slot(0).iter().all(|&byte| byte == 0), "the other slot stays demand-zero");

        let shm = ring.shm();
        shm.publish_frame(&b, 1280, 720, 8);
        assert_eq!(read_field!(h, active_slot), 0);
        assert_eq!(&ring.slot(0)[..b.len()], &b[..]);
        assert_eq!(&ring.slot(1)[..a.len()], &a[..], "the shown slot is not overwritten while it is shown");
        let tail = &ring.slot(0)[b.len()..];
        assert!(tail.iter().all(|&byte| byte == 0), "bytes past the frame are never written");

        let (slot0, slot1) = (ring.slot(0).to_vec(), ring.slot(1).to_vec());
        let shm = ring.shm();
        shm.park();
        assert_eq!(read_field!(h, frame_flags), FRAME_BLACK);
        assert_eq!(read_field!(h, active_slot), 0);
        assert_eq!(shm.seq().load(Ordering::Relaxed) % 2, 0);
        assert!(ring.slot(0) == slot0 && ring.slot(1) == slot1);
    }

    #[test]
    fn config_and_sink_blocks_use_their_own_seqlocks() {
        let mut ring = Ring::new();
        let shm = ring.shm();
        let h = shm.header;
        shm.write_config((1080, 1920, 60));
        assert_eq!(
            (
                read_field!(h, preferred_width),
                read_field!(h, preferred_height),
                read_field!(h, preferred_fps_num),
                read_field!(h, preferred_fps_den)
            ),
            (1080, 1920, 60, 1)
        );
        assert_eq!(shm.config_seq().load(Ordering::Relaxed), 2);
        assert_eq!(shm.seq().load(Ordering::Relaxed), 0, "the frame block is untouched by config writes");

        assert_eq!(shm.read_sink(), Some(Sink { streaming: false, width: 0, height: 0 }));
        write_field!(h, streaming, 1);
        write_field!(h, active_width, 1920);
        write_field!(h, active_height, 1080);
        assert_eq!(shm.read_sink(), Some(Sink { streaming: true, width: 1920, height: 1080 }));
        shm.sink_seq().store(5, Ordering::Relaxed);
        assert_eq!(shm.read_sink(), None, "a sink write that never finishes is given up on");
    }

    #[test]
    fn an_unfinished_or_foreign_mapping_is_not_trusted() {
        let mut ring = Ring::new();
        let shm = ring.shm();
        write_field!(shm.header, magic, [0; 4]);
        assert!(!shm.is_compatible());
        write_field!(shm.header, magic, MAGIC);
        write_field!(shm.header, abi_version, 2);
        assert!(!shm.is_compatible());
    }

    #[test]
    fn modes_outside_the_allowlist_are_refused() {
        assert!(is_allowed(1920, 1080, 30) && is_allowed(2160, 3840, 60));
        assert!(!is_allowed(1920, 1080, 24) && !is_allowed(1921, 1080, 30) && !is_allowed(0, 0, 30));
    }

    #[test]
    fn program_files_check_ignores_case_and_rejects_siblings() {
        let root = Path::new(r"C:\Program Files");
        assert!(is_under(Path::new(r"c:\program files\Plugcam\resources\a.dll"), root));
        assert!(!is_under(Path::new(r"C:\Program Files (x86)\Plugcam\a.dll"), root));
        assert!(!is_under(Path::new(r"C:\Users\me\AppData\Local\Plugcam\a.dll"), root));
        assert!(!is_under(Path::new(r"C:\a.dll"), Path::new("")));
    }

    #[test]
    fn camera_privacy_is_denied_when_any_consent_store_value_says_deny() {
        let value = |text: &str| Some(text.to_string());
        assert!(!consent_denied([None, None, None]), "no keys means nothing blocks the camera");
        assert!(!consent_denied([value("Allow"), value("Allow"), value("Allow")]));
        assert!(!consent_denied([value("Allow"), None, value("Allow")]));
        assert!(consent_denied([value("Deny"), value("Allow"), value("Allow")]), "per-user webcam");
        assert!(consent_denied([value("Allow"), value("Deny"), None]), "per-user NonPackaged (desktop apps)");
        assert!(consent_denied([None, None, value("Deny")]), "per-machine webcam");
        assert!(consent_denied([value("Allow"), value("deny"), value("Allow")]), "ASCII case does not matter");
        assert!(consent_denied([value("DENY"), None, None]));
        assert!(!consent_denied([value("Denied"), value("Prompt"), None]));
    }

    #[test]
    fn dll_name_carries_the_app_version() {
        assert_eq!(MF_DLL_NAME, format!("plugcam_mf_{}.dll", env!("CARGO_PKG_VERSION")));
    }
}
