//! Small facts about the PC the app needs: which OS, is the camera DLL registered (Windows), what
//! a bug report says about the PC, and how to open a folder or a link. The Linux half lives in
//! `platform_linux.rs`; both export the same helpers.

#[cfg(windows)]
use std::ffi::c_void;
#[cfg(windows)]
use std::sync::atomic::{AtomicIsize, Ordering};

#[cfg(windows)]
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, GENERIC_READ, GENERIC_WRITE, HANDLE};
#[cfg(windows)]
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, WriteFile,
};
#[cfg(windows)]
use windows::Win32::System::Console::{AllocConsole, AttachConsole, FreeConsole, SetConsoleTitleW, ATTACH_PARENT_PROCESS};
#[cfg(windows)]
use windows::Win32::System::Registry::{HKEY, HKEY_CLASSES_ROOT, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
#[cfg(windows)]
use windows::core::{HSTRING, PCWSTR, w};

/// The console output the log lines go to while the "Log window" is open; null when closed.
#[cfg(windows)]
static CONSOLE_OUT: AtomicIsize = AtomicIsize::new(0);

/// Opens the console window for the live log, or closes it. The app is a GUI process and never
/// starts with a console, so nothing pops up unless this opens one: creating is the only way a
/// window can appear (hiding one is not enough when Windows Terminal hosts it).
#[cfg(windows)]
pub fn set_console_visible(visible: bool) {
    if visible {
        open_console();
    } else {
        close_console();
    }
}

#[cfg(windows)]
fn open_console() {
    if CONSOLE_OUT.load(Ordering::Relaxed) != 0 {
        return; // already open
    }
    // Started from a terminal? The log goes there instead of opening a second window.
    let own = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) }.is_err();
    if own && unsafe { AllocConsole() }.is_err() {
        return;
    }
    let out = unsafe {
        CreateFileW(
            w!("CONOUT$"),
            (GENERIC_READ | GENERIC_WRITE).0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    };
    match out {
        Ok(handle) => {
            CONSOLE_OUT.store(handle.0 as isize, Ordering::Relaxed);
            if own {
                unsafe {
                    let _ = SetConsoleTitleW(w!("Plugcam log"));
                }
            }
        }
        Err(e) => {
            log::warn!("log window: {e}");
            if own {
                unsafe {
                    let _ = FreeConsole();
                }
            }
        }
    }
}

#[cfg(windows)]
fn close_console() {
    let handle = CONSOLE_OUT.swap(0, Ordering::Relaxed);
    if handle != 0 {
        unsafe {
            let _ = CloseHandle(HANDLE(handle as *mut c_void));
        }
    }
    // Destroys the console this app created; when it was attached to a terminal, this only
    // detaches and the terminal stays.
    unsafe {
        let _ = FreeConsole();
    }
}

/// Where the logger writes while the "Log window" is open; lines go nowhere when it is closed.
#[cfg(windows)]
pub struct ConsoleSink;

#[cfg(windows)]
impl std::io::Write for ConsoleSink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let handle = CONSOLE_OUT.load(Ordering::Relaxed);
        if handle != 0 {
            let _ = unsafe { WriteFile(HANDLE(handle as *mut c_void), Some(buf), None, None) };
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(target_os = "linux")]
#[path = "platform_linux.rs"]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{ConsoleSink, downloads_dir, gpu_names, mica_supported, no_window, open, os_name, reveal, set_console_visible};

/// The OS the app is running on, as the window sees it (`"windows"` / `"linux"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Os {
    Windows,
    Linux,
}

#[cfg(windows)]
pub const OS: Os = Os::Windows;
#[cfg(target_os = "linux")]
pub const OS: Os = Os::Linux;

/// Must match `CLSID_DShowSoftcam` in vcam/src/softcam/softcam.cpp.
#[cfg(windows)]
pub const VCAM_CLSID: &str = "{518D4949-2206-4A92-B74A-6CF1C7348605}";

#[cfg(windows)]
fn reg_string(root: HKEY, key: &str, value: Option<&str>) -> Option<String> {
    let key = HSTRING::from(key);
    let value = value.map(HSTRING::from);
    let value_ptr = value.as_ref().map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr()));
    let mut buf = [0u16; 1024];
    let mut len = (buf.len() * 2) as u32;
    let rc = unsafe { RegGetValueW(root, &key, value_ptr, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut len)) };
    if rc != ERROR_SUCCESS {
        return None;
    }
    let chars = (len as usize / 2).saturating_sub(1); // without the trailing NUL
    Some(String::from_utf16_lossy(&buf[..chars]))
}

/// Path of the registered 64-bit "Plugcam Camera" DLL, if it is registered and present.
#[cfg(windows)]
pub fn vcam_registered_path() -> Option<String> {
    let path = reg_string(HKEY_CLASSES_ROOT, &format!(r"CLSID\{VCAM_CLSID}\InprocServer32"), None)?;
    std::path::Path::new(&path).is_file().then_some(path)
}

/// Windows build number (22000+ is Windows 11), 0 if unknown.
#[cfg(windows)]
pub fn windows_build() -> u32 {
    reg_string(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", Some("CurrentBuildNumber"))
        .and_then(|b| b.parse().ok())
        .unwrap_or(0)
}

/// e.g. `Windows 11 24H2 (build 26100)`.
#[cfg(windows)]
pub fn windows_name() -> String {
    let build = windows_build();
    let release = reg_string(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", Some("DisplayVersion"));
    let major = if build >= 22000 { 11 } else { 10 };
    match release {
        Some(r) => format!("Windows {major} {r} (build {build})"),
        None => format!("Windows {major} (build {build})"),
    }
}

/// Names of the graphics adapters, e.g. `NVIDIA GeForce RTX 3060`; software ones left out.
#[cfg(windows)]
pub fn gpu_names() -> Vec<String> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1};
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else { return Vec::new() };
    let mut names = Vec::new();
    for i in 0.. {
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(i) }) else { break };
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else { continue };
        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            continue;
        }
        let len = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
        let name = String::from_utf16_lossy(&desc.Description[..len]);
        // DXGI can list one GPU more than once, e.g. a laptop's with the display on another.
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// The user's Downloads folder.
#[cfg(windows)]
pub fn downloads_dir() -> Option<std::path::PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Downloads, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None).ok()?;
        let result = path.to_string().ok().map(std::path::PathBuf::from);
        CoTaskMemFree(Some(path.0 as *const _));
        result
    }
}

/// e.g. `Windows 11 24H2 (build 26100)`.
#[cfg(windows)]
pub fn os_name() -> String {
    windows_name()
}

/// Whether the window can use a translucent Mica backdrop (Windows 11 only).
#[cfg(windows)]
pub fn mica_supported() -> bool {
    windows_build() >= 22000
}

/// Opens a folder, file or link with the system's default handler.
#[cfg(windows)]
pub fn open(target: &std::ffi::OsStr) -> std::io::Result<()> {
    std::process::Command::new("explorer").arg(target).spawn().map(drop)
}

/// Shows `path` selected in its folder.
#[cfg(windows)]
pub fn reveal(path: &std::path::Path) {
    use std::os::windows::process::CommandExt;
    // `/select,"path"` has to reach Explorer unquoted as a whole, which `arg` would do.
    let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", path.display())).spawn();
}

/// Keeps a helper program from flashing a console window when the GUI app starts it.
#[cfg(windows)]
pub fn no_window(cmd: &mut std::process::Command) -> &mut std::process::Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_serializes_in_camel_case() {
        assert_eq!(serde_json::to_string(&Os::Windows).unwrap(), "\"windows\"");
        assert_eq!(serde_json::to_string(&Os::Linux).unwrap(), "\"linux\"");
    }

    #[test]
    fn os_constant_matches_the_target() {
        assert_eq!(OS == Os::Windows, cfg!(windows));
        assert_eq!(OS == Os::Linux, cfg!(target_os = "linux"));
    }

    #[cfg(windows)]
    #[test]
    fn reads_windows_build() {
        assert!(windows_build() >= 10240, "Windows 10 or later");
        assert!(windows_name().starts_with("Windows 1"));
    }

    #[cfg(windows)]
    #[test]
    fn finds_downloads() {
        assert!(downloads_dir().is_some_and(|d| d.is_dir()));
    }
}
