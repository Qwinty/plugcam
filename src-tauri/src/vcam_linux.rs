//! "Plugcam Camera" on Linux: a v4l2loopback output device fed with planar YUV 4:2:0 (YU12).
//!
//! The device is found through sysfs without opening any `/dev/video*` node, so a real webcam
//! is never touched (opening one can light its LED). The chosen node is then checked with
//! `VIDIOC_QUERYCAP` before anything is written to it. The V4L2 structs are declared here
//! for 64-bit Linux and checked against `<linux/videodev2.h>` by the layout test below.

use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use yuvutils_rs::{BufferStoreMut, YuvConversionMode, YuvPlanarImageMut, YuvRange, YuvStandardMatrix};

#[cfg(not(target_pointer_width = "64"))]
compile_error!("the V4L2 structs in vcam_linux.rs are laid out for 64-bit Linux only");

#[derive(Debug, thiserror::Error)]
pub enum VcamError {
    #[error("width and height must be positive multiples of 4, got {0}x{1}")]
    BadSize(u32, u32),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Busy(String),
    #[error("{0}")]
    NotLoopback(String),
    #[error("camera device: {0}")]
    Io(#[from] std::io::Error),
}

/// Card label the setup gives the loopback device; discovery prefers it.
const CARD_LABEL: &str = "Plugcam Camera";
/// Driver name v4l2loopback reports in `VIDIOC_QUERYCAP`.
const LOOPBACK_DRIVER: &[u8] = b"v4l2 loopback";
const DEVICE_ENV: &str = "PLUGCAM_VCAM_DEVICE";

// ---- V4L2 ABI (64-bit) -------------------------------------------------------------------

/// `struct v4l2_capability`.
#[repr(C)]
#[derive(Clone, Copy)]
#[allow(dead_code)] // mirrors the C layout; not every field is read
struct V4l2Capability {
    driver: [u8; 16],
    card: [u8; 32],
    bus_info: [u8; 32],
    version: u32,
    capabilities: u32,
    device_caps: u32,
    reserved: [u32; 3],
}

/// `struct v4l2_pix_format`.
#[repr(C)]
#[derive(Clone, Copy)]
#[allow(dead_code)] // mirrors the C layout; not every field is read
struct V4l2PixFormat {
    width: u32,
    height: u32,
    pixelformat: u32,
    field: u32,
    bytesperline: u32,
    sizeimage: u32,
    colorspace: u32,
    priv_: u32,
    flags: u32,
    ycbcr_enc: u32,
    quantization: u32,
    xfer_func: u32,
}

/// The `fmt` union of `struct v4l2_format`: 200 bytes, pointer-aligned because some members
/// (`v4l2_window`) hold pointers.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
#[allow(dead_code)] // mirrors the C layout; not every field is read
union V4l2FormatUnion {
    pix: V4l2PixFormat,
    raw: [u8; 200],
}

/// `struct v4l2_format`.
#[repr(C)]
#[derive(Clone, Copy)]
#[allow(dead_code)] // mirrors the C layout; not every field is read
struct V4l2Format {
    type_: u32,
    _pad: u32,
    fmt: V4l2FormatUnion,
}

/// `_IOR('V', 0, struct v4l2_capability)`.
const VIDIOC_QUERYCAP: libc::c_ulong = 0x8068_5600;
/// `_IOWR('V', 5, struct v4l2_format)`.
const VIDIOC_S_FMT: libc::c_ulong = 0xC0D0_5605;
const V4L2_BUF_TYPE_VIDEO_OUTPUT: u32 = 2;
const V4L2_FIELD_NONE: u32 = 1;
const V4L2_PIX_FMT_YUV420: u32 = u32::from_le_bytes(*b"YU12");
const V4L2_COLORSPACE_SMPTE170M: u32 = 1;
const V4L2_QUANTIZATION_LIM_RANGE: u32 = 2;

const _: () = {
    assert!(size_of::<V4l2Capability>() == 104);
    assert!(size_of::<V4l2PixFormat>() == 48);
    assert!(size_of::<V4l2FormatUnion>() == 200);
    assert!(size_of::<V4l2Format>() == 208);
    assert!(align_of::<V4l2Format>() == 8);
    assert!(V4L2_PIX_FMT_YUV420 == 0x3231_5559);
};

/// The C string in a fixed-size V4L2 char array.
fn c_str(bytes: &[u8]) -> &[u8] {
    bytes.split(|&b| b == 0).next().unwrap_or_default()
}

/// Runs an ioctl that takes a pointer to `arg`, retrying on EINTR.
fn ioctl<T>(file: &File, request: libc::c_ulong, arg: &mut T) -> std::io::Result<()> {
    loop {
        // SAFETY: `arg` is a live, exclusively borrowed struct whose layout matches what
        // `request` expects (checked by the const asserts and the layout test).
        let r = unsafe { libc::ioctl(file.as_raw_fd(), request as _, arg as *mut T) };
        if r != -1 {
            return Ok(());
        }
        let err = std::io::Error::last_os_error();
        if err.kind() != ErrorKind::Interrupted {
            return Err(err);
        }
    }
}

// ---- Camera ------------------------------------------------------------------------------

/// Reused between frames so sending allocates nothing.
struct WriteState {
    i420: Vec<u8>,
    last_warning: Option<Instant>,
}

/// A live virtual camera. Frames are 24-bit BGR, rows top to bottom, no padding.
/// The camera disappears for client apps when this is dropped.
pub struct VirtualCamera {
    file: File,
    path: PathBuf,
    width: u32,
    height: u32,
    state: RefCell<WriteState>,
}

impl VirtualCamera {
    pub fn format(&self) -> crate::frame::PixelFormat {
        crate::frame::PixelFormat::Bgr24
    }

    /// Opens the loopback device `device` (what `locate` found) and sets `width`x`height` YU12.
    pub fn create(device: &Path, width: u32, height: u32) -> Result<Self, VcamError> {
        if width == 0 || height == 0 || width % 4 != 0 || height % 4 != 0 {
            return Err(VcamError::BadSize(width, height));
        }
        let shown = device.display();
        // std opens with O_CLOEXEC on Linux.
        let file = OpenOptions::new().read(true).write(true).open(device).map_err(|e| match e.kind() {
            ErrorKind::PermissionDenied => VcamError::Io(std::io::Error::new(
                ErrorKind::PermissionDenied,
                format!("no permission to open {shown}: add your user to the 'video' group and log in again"),
            )),
            ErrorKind::NotFound => {
                VcamError::NotFound(format!("{shown} does not exist: is the v4l2loopback module loaded?"))
            }
            _ => VcamError::Io(std::io::Error::new(e.kind(), format!("cannot open {shown}: {e}"))),
        })?;

        // SAFETY: all-zero is a valid value for these plain C structs.
        let mut caps: V4l2Capability = unsafe { std::mem::zeroed() };
        ioctl(&file, VIDIOC_QUERYCAP, &mut caps)
            .map_err(|e| VcamError::NotLoopback(format!("{shown} is not a V4L2 device ({e})")))?;
        let driver = c_str(&caps.driver);
        if driver != LOOPBACK_DRIVER {
            return Err(VcamError::NotLoopback(format!(
                "{shown} is a {:?} device, not a v4l2loopback virtual camera; Plugcam will not write to it",
                String::from_utf8_lossy(driver)
            )));
        }

        let frame_bytes = width * height * 3 / 2;
        // SAFETY: as above.
        let mut format: V4l2Format = unsafe { std::mem::zeroed() };
        format.type_ = V4L2_BUF_TYPE_VIDEO_OUTPUT;
        format.fmt.pix = V4l2PixFormat {
            width,
            height,
            pixelformat: V4L2_PIX_FMT_YUV420,
            field: V4L2_FIELD_NONE,
            bytesperline: width,
            sizeimage: frame_bytes,
            colorspace: V4L2_COLORSPACE_SMPTE170M,
            priv_: 0,
            flags: 0,
            ycbcr_enc: 0,
            quantization: V4L2_QUANTIZATION_LIM_RANGE,
            xfer_func: 0,
        };
        if let Err(e) = ioctl(&file, VIDIOC_S_FMT, &mut format) {
            return Err(if e.raw_os_error() == Some(libc::EBUSY) {
                VcamError::Busy(format!(
                    "{shown} is in use by another video app at a different size; close the apps \
                     using Plugcam Camera to switch it to {width}x{height}"
                ))
            } else {
                VcamError::Io(std::io::Error::new(e.kind(), format!("{shown}: cannot set {width}x{height} YU12: {e}")))
            });
        }
        // SAFETY: VIDIOC_S_FMT on a video output type fills the `pix` member.
        let got = unsafe { format.fmt.pix };
        if (got.width, got.height, got.pixelformat) != (width, height, V4L2_PIX_FMT_YUV420) {
            let fourcc = got.pixelformat.to_le_bytes();
            return Err(VcamError::Busy(format!(
                "{shown} accepted {}x{} {} instead of {width}x{height} YU12; another video app may \
                 hold it at that size, close it and try again",
                got.width,
                got.height,
                String::from_utf8_lossy(&fourcc)
            )));
        }
        log::info!("virtual camera {shown}: {width}x{height} YU12");

        let state = WriteState { i420: vec![0; frame_bytes as usize], last_warning: None };
        Ok(Self { file, path: device.to_path_buf(), width, height, state: RefCell::new(state) })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Byte length `send_frame` expects.
    pub fn frame_len(&self) -> usize {
        self.width as usize * self.height as usize * 3
    }

    /// Publishes one BGR frame. Panics if the buffer size does not match the camera; a failed
    /// write (the module was unloaded, say) only logs a warning, at most every 5 seconds.
    pub fn send_frame(&self, bgr: &[u8]) {
        assert_eq!(bgr.len(), self.frame_len(), "frame size does not match the camera");
        let mut state = self.state.borrow_mut();
        let result = bgr_to_i420(bgr, self.width, self.height, &mut state.i420)
            .map_err(|e| std::io::Error::other(format!("color conversion: {e}")))
            .and_then(|()| (&self.file).write_all(&state.i420));
        if let Err(e) = result {
            if state.last_warning.is_none_or(|t| t.elapsed() >= Duration::from_secs(5)) {
                log::warn!("virtual camera {}: {e}", self.path.display());
                state.last_warning = Some(Instant::now());
            }
        }
    }

    /// Always true: a V4L2 output device does not report reliably whether some app is
    /// reading it (that would take polling v4l2loopback events).
    pub fn is_connected(&self) -> bool {
        true
    }

    /// Only the Windows 11 camera outlives the camera being on.
    pub fn persistent(&self) -> bool {
        false
    }

    pub fn park(&self) {}

    pub fn park_standby(&self) {}

    pub fn advertised_mode(&self) -> Option<(u32, u32, u32)> {
        None
    }

    pub fn set_preferred(&mut self, _width: u32, _height: u32, _fps: u32) -> bool {
        false
    }

    /// The Windows 11 camera does not exist here.
    pub fn create_mf(_width: u32, _height: u32, _fps: u32) -> Result<Self, VcamError> {
        Err(VcamError::NotFound("the Windows 11 camera is Windows-only".into()))
    }
}

/// Same names as the Windows module; Linux has the one camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraMode {
    DirectShow,
    MediaFoundation,
}

pub fn mode() -> CameraMode {
    CameraMode::DirectShow
}

/// Linux `v4l2loopback` currently stubs `is_connected() -> true`, so on-demand standby stays
/// hidden and disabled here until reliable consumer detection exists.
pub fn supports_on_demand() -> bool {
    false
}

pub fn is_win11() -> bool {
    false
}

pub fn mf_dll_machine_wide() -> bool {
    false
}

impl VcamError {
    /// Only Windows can deny camera access.
    pub fn is_access_denied(&self) -> bool {
        false
    }
}

/// Converts top-down BGR24 to I420 (BT.601 limited range) into `out`, which must be
/// `width * height * 3 / 2` bytes: Y, then U, then V, each without row padding.
fn bgr_to_i420(bgr: &[u8], width: u32, height: u32, out: &mut [u8]) -> Result<(), yuvutils_rs::YuvError> {
    let luma = width as usize * height as usize;
    let (y, chroma) = out.split_at_mut(luma);
    let (u, v) = chroma.split_at_mut(luma / 4);
    let mut image = YuvPlanarImageMut {
        y_plane: BufferStoreMut::Borrowed(y),
        y_stride: width,
        u_plane: BufferStoreMut::Borrowed(u),
        u_stride: width / 2,
        v_plane: BufferStoreMut::Borrowed(v),
        v_stride: width / 2,
        width,
        height,
    };
    yuvutils_rs::bgr_to_yuv420(
        &mut image,
        bgr,
        width * 3,
        YuvRange::Limited,
        YuvStandardMatrix::Bt601,
        YuvConversionMode::Balanced,
    )
}

// ---- Discovery ---------------------------------------------------------------------------

/// The camera device to open: `PLUGCAM_VCAM_DEVICE`, else the v4l2loopback device named
/// "Plugcam Camera", else the lowest-numbered virtual video device.
pub fn locate() -> Result<PathBuf, VcamError> {
    discover_in(Path::new("/sys/class/video4linux"), Path::new("/dev"), std::env::var_os(DEVICE_ENV)).ok_or_else(
        || {
            VcamError::NotFound(
                "no virtual camera found: the v4l2loopback module is not loaded (set up Plugcam Camera, \
                 or run `sudo modprobe v4l2loopback card_label=\"Plugcam Camera\" exclusive_caps=1`)"
                    .into(),
            )
        },
    )
}

/// The camera device, if the camera is installed.
pub fn installed() -> Option<String> {
    locate().ok().map(|p| p.display().to_string())
}

/// Finds the camera node without opening any device. `sys_video4linux` is
/// `<sysfs>/class/video4linux`; only entries resolving under `<sysfs>/devices/virtual` count,
/// so real webcams (under `devices/pci…`, `devices/platform…`) are skipped.
fn discover_in(sys_video4linux: &Path, dev_dir: &Path, env_override: Option<OsString>) -> Option<PathBuf> {
    if let Some(device) = env_override.filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(device));
    }
    let sysfs = sys_video4linux.parent()?.parent()?;
    let virtual_root = sysfs.join("devices/virtual").canonicalize().ok()?;

    let mut candidates: Vec<(u32, String)> = std::fs::read_dir(sys_video4linux)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let n: u32 = name.strip_prefix("video")?.parse().ok()?;
            let real = entry.path().canonicalize().ok()?;
            if !real.starts_with(&virtual_root) {
                return None;
            }
            let label = std::fs::read_to_string(entry.path().join("name")).unwrap_or_default();
            Some((n, label.trim().to_owned()))
        })
        .filter(|(n, _)| dev_dir.join(format!("video{n}")).symlink_metadata().is_ok())
        .collect();
    candidates.sort();

    if let Some((n, _)) = candidates.iter().find(|(_, label)| label == CARD_LABEL) {
        return Some(dev_dir.join(format!("video{n}")));
    }
    let (n, label) = candidates.first()?;
    log::info!("no video device is named {CARD_LABEL:?}; using virtual video{n} ({label:?})");
    Some(dev_dir.join(format!("video{n}")))
}

// ---- Setup -------------------------------------------------------------------------------

/// Root script for `install`. Fixed text: nothing from the user or the environment goes in.
const SETUP_SCRIPT: &str = r#"
if ! modinfo v4l2loopback >/dev/null 2>&1; then
  echo "the v4l2loopback kernel module is not installed" >&2
  exit 3
fi

persist_plugcam_config() {
  printf 'v4l2loopback\n' > /etc/modules-load.d/plugcam.conf || exit 1
  printf 'options v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1\n' > /etc/modprobe.d/plugcam.conf || exit 1
}

plugcam_found=0
virtual_devices=0
for device in /sys/class/video4linux/video*; do
  case "$(readlink -f "$device")" in
    /sys/devices/virtual/*) ;;
    *) continue ;;
  esac
  virtual_devices=$((virtual_devices + 1))
  if grep -qx 'Plugcam Camera' "$device/name" 2>/dev/null; then
    plugcam_found=1
  fi
done

if [ "$plugcam_found" -eq 1 ]; then
  # Other virtual devices may share the module's boot configuration.
  if [ "$virtual_devices" -eq 1 ]; then
    persist_plugcam_config
  fi
  exit 0
fi

if [ -d /sys/module/v4l2loopback ]; then
  if command -v v4l2loopback-ctl >/dev/null 2>&1 &&
     v4l2loopback-ctl add -n "Plugcam Camera" -x 1; then
    exit 0
  fi
  exit 4
fi

persist_plugcam_config
modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1 || exit 5
"#;

/// Sets up the virtual camera with administrator rights through polkit. An existing
/// shared v4l2loopback module can get a new device for the current session.
pub fn install() -> Result<(), String> {
    let output = std::process::Command::new("pkexec")
        .args(["/bin/sh", "-c", SETUP_SCRIPT])
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| {
            if e.kind() == ErrorKind::NotFound {
                "pkexec is not installed: install polkit, or run as root: modprobe v4l2loopback \
                 devices=1 card_label=\"Plugcam Camera\" exclusive_caps=1"
                    .to_string()
            } else {
                format!("cannot run pkexec: {e}")
            }
        })?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stderr = stderr.trim();
    match output.status.code() {
        Some(0) => {
            log::info!("v4l2loopback set up as Plugcam Camera");
            Ok(())
        }
        Some(126 | 127) => Err("administrator rights were not granted".into()),
        Some(3) => Err("the v4l2loopback kernel module is not installed: install the v4l2loopback-dkms \
                        package (and kernel headers), then try again"
            .into()),
        Some(4) => Err("v4l2loopback is already loaded by another app (such as OBS). Plugcam will not \
                        unload it. Install or update v4l2loopback-ctl to add Plugcam Camera alongside it."
            .into()),
        Some(5) => Err(format!("cannot load v4l2loopback: {stderr}")),
        code => Err(format!("camera setup failed ({}): {stderr}", code.map_or("signal".into(), |c| c.to_string()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::offset_of;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn setup_script_never_unloads_v4l2loopback() {
        assert!(!SETUP_SCRIPT.contains("modprobe -r"));
        assert!(!SETUP_SCRIPT.contains("rmmod"));
    }

    #[test]
    fn setup_script_can_add_a_device_to_the_loaded_module() {
        assert!(SETUP_SCRIPT.contains("command -v v4l2loopback-ctl"));
        assert!(SETUP_SCRIPT.contains(r#"v4l2loopback-ctl add -n "Plugcam Camera" -x 1"#));
    }

    #[test]
    fn rejects_sizes_vcam_cannot_handle() {
        for (w, h) in [(0, 1080), (1920, 0), (1922, 1080), (1920, 1082)] {
            let err = VirtualCamera::create(Path::new("/nonexistent/video0"), w, h).err().unwrap();
            assert!(matches!(err, VcamError::BadSize(..)), "{w}x{h}: {err}");
        }
    }

    /// Values printed by a C program built against `<linux/videodev2.h>` on x86_64.
    #[test]
    fn v4l2_abi_layout_matches_kernel_headers() {
        assert_eq!(size_of::<V4l2Capability>(), 104);
        assert_eq!(offset_of!(V4l2Capability, driver), 0);
        assert_eq!(offset_of!(V4l2Capability, card), 16);
        assert_eq!(offset_of!(V4l2Capability, bus_info), 48);
        assert_eq!(offset_of!(V4l2Capability, version), 80);
        assert_eq!(offset_of!(V4l2Capability, capabilities), 84);
        assert_eq!(offset_of!(V4l2Capability, device_caps), 88);
        assert_eq!(offset_of!(V4l2Capability, reserved), 92);

        assert_eq!(size_of::<V4l2PixFormat>(), 48);
        let pix = [
            offset_of!(V4l2PixFormat, width),
            offset_of!(V4l2PixFormat, height),
            offset_of!(V4l2PixFormat, pixelformat),
            offset_of!(V4l2PixFormat, field),
            offset_of!(V4l2PixFormat, bytesperline),
            offset_of!(V4l2PixFormat, sizeimage),
            offset_of!(V4l2PixFormat, colorspace),
            offset_of!(V4l2PixFormat, priv_),
            offset_of!(V4l2PixFormat, flags),
            offset_of!(V4l2PixFormat, ycbcr_enc),
            offset_of!(V4l2PixFormat, quantization),
            offset_of!(V4l2PixFormat, xfer_func),
        ];
        assert_eq!(pix, [0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44]);

        assert_eq!(size_of::<V4l2Format>(), 208);
        assert_eq!(align_of::<V4l2Format>(), 8);
        assert_eq!(size_of::<V4l2FormatUnion>(), 200);
        assert_eq!(offset_of!(V4l2Format, type_), 0);
        assert_eq!(offset_of!(V4l2Format, fmt), 8);

        assert_eq!(VIDIOC_QUERYCAP, 0x8068_5600);
        assert_eq!(VIDIOC_S_FMT, 0xC0D0_5605);
        assert_eq!(V4L2_PIX_FMT_YUV420, 0x3231_5559);
        assert_eq!(
            (V4L2_BUF_TYPE_VIDEO_OUTPUT, V4L2_FIELD_NONE, V4L2_COLORSPACE_SMPTE170M, V4L2_QUANTIZATION_LIM_RANGE),
            (2, 1, 1, 2)
        );
    }

    /// A throwaway sysfs + /dev tree: `<root>/sys/class/video4linux/videoN` symlinks into
    /// `<root>/sys/devices/{virtual|pci0000:00/…}/video4linux/videoN`.
    struct FakeSys {
        root: PathBuf,
    }

    impl FakeSys {
        fn new() -> Self {
            static N: AtomicU32 = AtomicU32::new(0);
            let root = std::env::temp_dir().join(format!(
                "plugcam-vcam-test-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = std::fs::remove_dir_all(&root);
            for dir in ["sys/class/video4linux", "sys/devices/virtual", "dev"] {
                std::fs::create_dir_all(root.join(dir)).unwrap();
            }
            Self { root }
        }

        fn add(&self, n: u32, is_virtual: bool, label: &str) {
            let parent = if is_virtual { "virtual" } else { "pci0000:00/0000:00:14.0/usb1/1-1/1-1:1.0" };
            let dev = self.root.join(format!("sys/devices/{parent}/video4linux/video{n}"));
            std::fs::create_dir_all(&dev).unwrap();
            std::fs::write(dev.join("name"), format!("{label}\n")).unwrap();
            std::os::unix::fs::symlink(&dev, self.class().join(format!("video{n}"))).unwrap();
            std::fs::write(self.dev().join(format!("video{n}")), b"").unwrap();
        }

        fn class(&self) -> PathBuf {
            self.root.join("sys/class/video4linux")
        }

        fn dev(&self) -> PathBuf {
            self.root.join("dev")
        }

        fn discover(&self) -> Option<PathBuf> {
            discover_in(&self.class(), &self.dev(), None)
        }
    }

    impl Drop for FakeSys {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn sysfs_discovery_skips_real_webcams() {
        let sys = FakeSys::new();
        sys.add(0, false, "Integrated Camera");
        sys.add(1, false, "Integrated Camera");
        sys.add(4, true, "Dummy video device (0x0000)");
        assert_eq!(sys.discover(), Some(sys.dev().join("video4")));
    }

    #[test]
    fn sysfs_discovery_prefers_plugcam_camera() {
        let sys = FakeSys::new();
        sys.add(0, true, "OBS Virtual Camera");
        sys.add(2, true, "Plugcam Camera");
        sys.add(10, true, "Another loopback");
        assert_eq!(sys.discover(), Some(sys.dev().join("video2")));
    }

    #[test]
    fn sysfs_discovery_falls_back_to_lowest_virtual_device() {
        let sys = FakeSys::new();
        sys.add(10, true, "Loopback 10");
        sys.add(9, true, "Loopback 9");
        sys.add(0, false, "Integrated Camera");
        assert_eq!(sys.discover(), Some(sys.dev().join("video9")));
    }

    #[test]
    fn sysfs_discovery_finds_nothing_without_a_virtual_device() {
        let sys = FakeSys::new();
        sys.add(0, false, "Integrated Camera");
        sys.add(2, false, "Plugcam Camera");
        assert_eq!(sys.discover(), None);
    }

    #[test]
    fn sysfs_discovery_needs_the_dev_node() {
        let sys = FakeSys::new();
        sys.add(3, true, "Plugcam Camera");
        sys.add(5, true, "Other");
        std::fs::remove_file(sys.dev().join("video3")).unwrap();
        assert_eq!(sys.discover(), Some(sys.dev().join("video5")));
    }

    #[test]
    fn sysfs_discovery_honors_env_override() {
        let sys = FakeSys::new();
        sys.add(2, true, "Plugcam Camera");
        let forced = discover_in(&sys.class(), &sys.dev(), Some("/dev/video7".into()));
        assert_eq!(forced, Some(PathBuf::from("/dev/video7")));
        assert_eq!(discover_in(&sys.class(), &sys.dev(), Some("".into())), Some(sys.dev().join("video2")));
    }

    #[test]
    fn bgr_to_i420_produces_expected_planes() {
        let (w, h) = (16u32, 8u32);
        let planes = |bgr: [u8; 3]| {
            let frame: Vec<u8> = bgr.iter().copied().cycle().take((w * h * 3) as usize).collect();
            let mut out = vec![0xAAu8; (w * h * 3 / 2) as usize];
            bgr_to_i420(&frame, w, h, &mut out).unwrap();
            let luma = (w * h) as usize;
            let (y, chroma) = out.split_at(luma);
            let (u, v) = chroma.split_at(luma / 4);
            let uniform = |p: &[u8]| {
                assert!(p.iter().all(|&x| x == p[0]), "plane not uniform: {p:?}");
                p[0] as i32
            };
            (uniform(y), uniform(u), uniform(v))
        };
        let near = |got: (i32, i32, i32), want: (i32, i32, i32)| {
            let ok = (got.0 - want.0).abs() <= 2 && (got.1 - want.1).abs() <= 2 && (got.2 - want.2).abs() <= 2;
            assert!(ok, "got {got:?}, want about {want:?}");
        };
        // BT.601 limited range.
        near(planes([255, 255, 255]), (235, 128, 128));
        near(planes([0, 0, 0]), (16, 128, 128));
        near(planes([0, 0, 255]), (81, 90, 240)); // red
    }
}
