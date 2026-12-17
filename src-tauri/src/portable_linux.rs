//! Linux has no portable build: the app is installed (a package or an AppImage), keeps its data
//! in the XDG folders and updates through the updater plugin. These are the answers the shared
//! code expects from `portable`, all "not portable".

use std::path::PathBuf;

pub fn is_portable() -> bool {
    false
}

/// Only asked for in portable mode, which Linux never is.
pub fn data_dir() -> PathBuf {
    PathBuf::new()
}

/// Runs before the app starts. No helper jobs on Linux: the app always starts.
pub fn handle_args() -> Option<i32> {
    None
}

pub fn set_camera_registered(_on: bool) -> Result<(), String> {
    Err("not supported on Linux".into())
}

/// How asking for a camera mode change ended (Windows only; here it always fails).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchOutcome {
    Switched,
    Cancelled,
}

pub fn switch_camera_mode(_use_mf: bool) -> Result<SwitchOutcome, String> {
    Err("not supported on Linux".into())
}

pub fn install_update(_zip: &[u8]) -> Result<(), String> {
    Err("portable updates are Windows-only".into())
}
