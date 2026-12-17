#[cfg(not(any(windows, target_os = "linux")))]
compile_error!("Plugcam supports Windows and Linux only");

pub mod adb;
pub mod app;
pub mod audio;
#[cfg(windows)]
pub mod decode;
#[cfg(target_os = "linux")]
#[path = "decode_linux.rs"]
pub mod decode;
pub mod diag;
pub mod frame;
pub mod pipeline;
pub mod platform;
#[cfg(windows)]
pub mod portable;
#[cfg(target_os = "linux")]
#[path = "portable_linux.rs"]
pub mod portable;
pub mod preview;
pub mod resources;
pub mod scrcpy;
pub mod settings;
#[cfg(windows)]
pub mod vcam;
#[cfg(target_os = "linux")]
#[path = "vcam_linux.rs"]
pub mod vcam;
#[cfg(windows)]
pub mod vcam_mf;
#[cfg(windows)]
pub mod vmic;
#[cfg(target_os = "linux")]
#[path = "vmic_linux.rs"]
pub mod vmic;
pub mod wifi;
