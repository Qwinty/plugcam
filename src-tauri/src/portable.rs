//! The portable build: a folder with `Plugcam.exe`, `resources\` and `portable.txt`, run from
//! anywhere without installing. It keeps its data next to the exe, registers the camera itself
//! (one administrator prompt) and updates by swapping its own files.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    GetExitCodeProcess, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{HRESULT, HSTRING, PCWSTR, w};

/// Its presence next to the exe turns the portable mode on.
pub const MARKER: &str = "portable.txt";
/// `Plugcam.exe --camera register|unregister|use-mf|use-directshow`: what the elevated copy of
/// the app does. The first two (un)register the DirectShow camera of a portable build; the last
/// two swap the machine-wide camera between Media Foundation (Windows 11) and DirectShow.
pub const CAMERA_ARG: &str = "--camera";
/// `--wait-pid <pid>`: the updated app waits for the old one to exit before starting.
pub const WAIT_PID_ARG: &str = "--wait-pid";
const OLD_SUFFIX: &str = ".old";

/// The exe's path as it was at start: the running file gets renamed during an update.
fn exe_path() -> &'static Path {
    static EXE: OnceLock<PathBuf> = OnceLock::new();
    EXE.get_or_init(|| std::env::current_exe().unwrap_or_else(|_| PathBuf::from("Plugcam.exe")))
}

fn exe_dir() -> &'static Path {
    exe_path().parent().unwrap_or(Path::new("."))
}

pub fn is_portable() -> bool {
    static PORTABLE: OnceLock<bool> = OnceLock::new();
    *PORTABLE.get_or_init(|| exe_dir().join(MARKER).is_file())
}

/// `data\` next to the exe: settings and the WebView's cache.
pub fn data_dir() -> PathBuf {
    exe_dir().join("data")
}

/// Runs before the app starts. Returns an exit code when this process only had a helper job.
pub fn handle_args() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    if let Some(action) = value(CAMERA_ARG) {
        let result = match action.as_str() {
            "register" => run_regsvr32(false),
            "unregister" => run_regsvr32(true),
            "use-mf" => use_media_foundation(),
            "use-directshow" => use_directshow(),
            other => Err(format!("unknown camera action {other}")),
        };
        return Some(match result {
            Ok(()) => 0,
            Err(e) => {
                log::error!("camera {action}: {e}");
                1
            }
        });
    }
    if let Some(pid) = value(WAIT_PID_ARG).and_then(|p| p.parse::<u32>().ok()) {
        wait_for_exit(pid, Duration::from_secs(15));
    }
    if is_portable() {
        let webview = data_dir().join("webview");
        // Read by WebView2 when the window is created; nothing else runs yet.
        unsafe { std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", webview) };
        remove_old_files(exe_dir());
    }
    None
}

fn wait_for_exit(pid: u32, timeout: Duration) {
    unsafe {
        if let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(process, timeout.as_millis() as u32);
            let _ = CloseHandle(process);
        }
    }
}

/// The two camera DLLs: x64 for 64-bit apps, x86 for 32-bit ones.
fn camera_dlls() -> Result<(PathBuf, Option<PathBuf>), String> {
    let x64 = crate::resources::find("plugcam_cam.dll", "PLUGCAM_VCAM_DLL").ok_or("plugcam_cam.dll not found")?;
    let x86 = x64.parent().map(|d| d.join("x86").join("plugcam_cam.dll")).filter(|p| p.is_file());
    Ok((x64, x86))
}

fn system_regsvr32(wow64: bool) -> PathBuf {
    let windir = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| r"C:\Windows".into());
    windir.join(if wow64 { r"SysWOW64\regsvr32.exe" } else { r"System32\regsvr32.exe" })
}

fn regsvr32(exe: &Path, dll: &Path, unregister: bool) -> Result<(), String> {
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("/s");
    if unregister {
        cmd.arg("/u");
    }
    let status = cmd.arg(dll).status().map_err(|e| format!("{}: {e}", exe.display()))?;
    if status.success() { Ok(()) } else { Err(format!("regsvr32 {} failed ({status})", dll.display())) }
}

/// Registers or removes the DirectShow "Plugcam Camera" (64-bit, and 32-bit when shipped);
/// needs administrator rights.
fn run_regsvr32(unregister: bool) -> Result<(), String> {
    let (x64, x86) = camera_dlls()?;
    regsvr32(&system_regsvr32(false), &x64, unregister)?;
    match x86 {
        Some(x86) => regsvr32(&system_regsvr32(true), &x86, unregister),
        None => Ok(()),
    }
}

/// Registers the Media Foundation source, then removes the DirectShow camera: the registry
/// then says Media Foundation (see `vcam::mode`). A failure puts DirectShow back.
fn use_media_foundation() -> Result<(), String> {
    let mf = crate::vcam_mf::locate_mf_dll().ok_or_else(|| format!("{} not found", crate::vcam_mf::MF_DLL_NAME))?;
    regsvr32(&system_regsvr32(false), &mf, false)?;
    run_regsvr32(true).inspect_err(|_| {
        let _ = run_regsvr32(false);
        let _ = unregister_media_foundation();
    })
}

/// The registration steps of a swap to DirectShow, so the rollback order can be tested.
trait DirectShowSwap {
    fn register_directshow(&mut self) -> Result<(), String>;
    fn unregister_directshow(&mut self) -> Result<(), String>;
    fn unregister_media_foundation(&mut self) -> Result<(), String>;
    fn register_media_foundation(&mut self, dll: &Path) -> Result<(), String>;
}

struct SystemSwap;

impl DirectShowSwap for SystemSwap {
    fn register_directshow(&mut self) -> Result<(), String> {
        run_regsvr32(false)
    }
    fn unregister_directshow(&mut self) -> Result<(), String> {
        run_regsvr32(true)
    }
    fn unregister_media_foundation(&mut self) -> Result<(), String> {
        unregister_media_foundation()
    }
    fn register_media_foundation(&mut self, dll: &Path) -> Result<(), String> {
        regsvr32(&system_regsvr32(false), dll, false)
    }
}

/// Registers the DirectShow camera, then removes the Media Foundation source. A failure puts
/// the machine back as it was: DirectShow is removed again and the Media Foundation source, when
/// one was registered, is re-registered from its previous path.
fn use_directshow() -> Result<(), String> {
    swap_to_directshow_with(&mut SystemSwap, crate::vcam_mf::mf_registered_path())
}

fn swap_to_directshow_with(steps: &mut impl DirectShowSwap, previous_mf: Option<PathBuf>) -> Result<(), String> {
    steps.register_directshow().inspect_err(|_| {
        let _ = steps.unregister_directshow();
    })?;
    steps.unregister_media_foundation().inspect_err(|_| {
        let _ = steps.unregister_directshow();
        if let Some(path) = &previous_mf {
            let _ = steps.register_media_foundation(path);
        }
    })
}

/// Runs the source's own unregistration from the path it was registered at, then makes sure
/// its CLSID key is gone even when that file has been deleted.
fn unregister_media_foundation() -> Result<(), String> {
    let unregistered = match crate::vcam_mf::mf_registered_path() {
        Some(path) => regsvr32(&system_regsvr32(false), &path, true),
        None => Ok(()),
    };
    crate::vcam_mf::delete_mf_clsid()?;
    unregistered
}

enum Elevated {
    Done,
    Cancelled,
}

/// Starts this exe as administrator with `--camera <action>` and waits for it. Windows shows
/// its consent prompt; declining it is `Cancelled`.
fn run_elevated_camera(action: &str) -> Result<Elevated, String> {
    let file = HSTRING::from(exe_path().as_os_str());
    let params = HSTRING::from(format!("{CAMERA_ARG} {action}"));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        if let Err(e) = ShellExecuteExW(&mut info) {
            return if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) {
                Ok(Elevated::Cancelled)
            } else {
                Err(e.message())
            };
        }
        let process = info.hProcess;
        let waited = WaitForSingleObject(process, INFINITE);
        let mut code = 1u32;
        let _ = GetExitCodeProcess(process, &mut code);
        let _ = CloseHandle(process);
        if waited != WAIT_OBJECT_0 || code != 0 {
            return Err(format!("camera {action} failed (exit code {code})"));
        }
    }
    Ok(Elevated::Done)
}

/// Starts this exe as administrator to register (or remove) the camera and waits for it.
/// Windows shows its consent prompt; saying no is an error too.
pub fn set_camera_registered(on: bool) -> Result<(), String> {
    match run_elevated_camera(if on { "register" } else { "unregister" })? {
        Elevated::Done => Ok(()),
        Elevated::Cancelled => Err("the administrator prompt was declined".into()),
    }
}

/// How asking for a camera mode change ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchOutcome {
    Switched,
    /// The user declined the administrator prompt: nothing changed.
    Cancelled,
}

/// Swaps the machine-wide camera between Media Foundation (`use_mf`) and DirectShow, with one
/// administrator prompt. Waits for the helper.
pub fn switch_camera_mode(use_mf: bool) -> Result<SwitchOutcome, String> {
    Ok(match run_elevated_camera(if use_mf { "use-mf" } else { "use-directshow" })? {
        Elevated::Done => SwitchOutcome::Switched,
        Elevated::Cancelled => SwitchOutcome::Cancelled,
    })
}

/// Replaces the app's files with the ones in `zip` (the portable release) and starts the new
/// version, which waits for this process to exit. Files in use (the exe, a camera DLL loaded
/// by a video app) can be renamed but not overwritten, so each old file is moved to `*.old`
/// first; the next start deletes those. On any error the old files are put back.
pub fn install_update(zip: &[u8]) -> Result<(), String> {
    let dir = exe_dir();
    let staging = dir.join(".update");
    let _ = std::fs::remove_dir_all(&staging);
    let result = (|| {
        zip::ZipArchive::new(Cursor::new(zip)).and_then(|mut a| a.extract(&staging)).map_err(|e| e.to_string())?;
        let root = release_root(&staging).ok_or("Plugcam.exe not found in the update")?;
        swap_in(&root, dir)
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result?;

    std::process::Command::new(exe_path())
        .arg(WAIT_PID_ARG)
        .arg(std::process::id().to_string())
        .spawn()
        .map_err(|e| format!("cannot start the new version: {e}"))?;
    Ok(())
}

/// The folder holding `Plugcam.exe`: the archive root or its only subfolder.
fn release_root(staging: &Path) -> Option<PathBuf> {
    if staging.join("Plugcam.exe").is_file() {
        return Some(staging.to_path_buf());
    }
    let mut dirs = std::fs::read_dir(staging).ok()?.flatten().filter(|e| e.path().is_dir());
    let only = dirs.next()?.path();
    (dirs.next().is_none() && only.join("Plugcam.exe").is_file()).then_some(only)
}

fn swap_in(from: &Path, to: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    collect_files(from, &mut files).map_err(|e| e.to_string())?;
    let mut done: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let result = files.iter().try_for_each(|src| {
        let rel = src.strip_prefix(from).unwrap();
        // The exe keeps whatever name the user gave it.
        let dest = if rel == Path::new("Plugcam.exe") { exe_path().to_path_buf() } else { to.join(rel) };
        let backup = if dest.exists() {
            let backup = free_old_name(&dest);
            std::fs::rename(&dest, &backup).map_err(|e| format!("{}: {e}", dest.display()))?;
            Some(backup)
        } else {
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            None
        };
        done.push((dest.clone(), backup));
        std::fs::rename(src, &dest).map_err(|e| format!("{}: {e}", dest.display()))
    });
    if result.is_err() {
        for (dest, backup) in done.into_iter().rev() {
            let _ = std::fs::remove_file(&dest);
            if let Some(backup) = backup {
                let _ = std::fs::rename(backup, &dest);
            }
        }
    }
    result
}

/// `name.old`, or `name.1.old`… when an older one is still locked.
fn free_old_name(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    (0..100)
        .map(|i| path.with_file_name(if i == 0 { format!("{name}{OLD_SUFFIX}") } else { format!("{name}.{i}{OLD_SUFFIX}") }))
        .find(|p| !p.exists() || std::fs::remove_file(p).is_ok())
        .unwrap_or_else(|| path.with_file_name(format!("{name}.{}{OLD_SUFFIX}", std::process::id())))
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// Deletes the `*.old` files an update left behind; ones still in use stay for next time.
fn remove_old_files(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for path in entries.flatten().map(|e| e.path()) {
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "data") {
                remove_old_files(&path);
            }
        } else if path.to_string_lossy().ends_with(OLD_SUFFIX) {
            let _ = std::fs::remove_file(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("plugcam-portable-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Records every registration step; fails the ones named in `failing`.
    struct FakeSwap {
        calls: Vec<String>,
        failing: &'static [&'static str],
    }

    impl FakeSwap {
        fn step(&mut self, name: &str) -> Result<(), String> {
            self.calls.push(name.to_string());
            if self.failing.contains(&name) { Err(format!("{name} failed")) } else { Ok(()) }
        }
    }

    impl DirectShowSwap for FakeSwap {
        fn register_directshow(&mut self) -> Result<(), String> {
            self.step("register-directshow")
        }
        fn unregister_directshow(&mut self) -> Result<(), String> {
            self.step("unregister-directshow")
        }
        fn unregister_media_foundation(&mut self) -> Result<(), String> {
            self.step("unregister-mf")
        }
        fn register_media_foundation(&mut self, dll: &Path) -> Result<(), String> {
            self.step(&format!("register-mf {}", dll.display()))
        }
    }

    #[test]
    fn directshow_register_failure_removes_directshow_and_leaves_media_foundation_alone() {
        let mut swap = FakeSwap { calls: vec![], failing: &["register-directshow"] };
        let result = swap_to_directshow_with(&mut swap, Some(PathBuf::from("mf.dll")));
        assert!(result.is_err());
        assert_eq!(swap.calls, ["register-directshow", "unregister-directshow"]);
    }

    #[test]
    fn media_foundation_unregister_failure_rolls_directshow_back_and_restores_media_foundation() {
        let mut swap = FakeSwap { calls: vec![], failing: &["unregister-mf"] };
        let result = swap_to_directshow_with(&mut swap, Some(PathBuf::from("mf.dll")));
        assert_eq!(result, Err("unregister-mf failed".to_string()));
        assert_eq!(
            swap.calls,
            ["register-directshow", "unregister-mf", "unregister-directshow", "register-mf mf.dll"]
        );
    }

    #[test]
    fn media_foundation_unregister_failure_without_a_previous_path_only_removes_directshow() {
        let mut swap = FakeSwap { calls: vec![], failing: &["unregister-mf"] };
        assert!(swap_to_directshow_with(&mut swap, None).is_err());
        assert_eq!(swap.calls, ["register-directshow", "unregister-mf", "unregister-directshow"]);
    }

    #[test]
    fn a_swap_to_directshow_registers_it_and_unregisters_media_foundation_without_rollback() {
        let mut swap = FakeSwap { calls: vec![], failing: &[] };
        assert_eq!(swap_to_directshow_with(&mut swap, Some(PathBuf::from("mf.dll"))), Ok(()));
        assert_eq!(swap.calls, ["register-directshow", "unregister-mf"]);
    }

    #[test]
    fn swaps_files_and_keeps_backups() {
        let dir = temp_dir("swap");
        let (new, app) = (dir.join("new"), dir.join("app"));
        std::fs::create_dir_all(new.join("resources")).unwrap();
        std::fs::create_dir_all(app.join("resources")).unwrap();
        std::fs::write(new.join("resources/adb.exe"), "new adb").unwrap();
        std::fs::write(new.join("resources/added.txt"), "added").unwrap();
        std::fs::write(app.join("resources/adb.exe"), "old adb").unwrap();
        std::fs::write(app.join("resources/adb.exe.old"), "older").unwrap();

        swap_in(&new, &app).unwrap();
        assert_eq!(std::fs::read_to_string(app.join("resources/adb.exe")).unwrap(), "new adb");
        assert_eq!(std::fs::read_to_string(app.join("resources/adb.exe.old")).unwrap(), "old adb");
        assert!(app.join("resources/added.txt").is_file());

        remove_old_files(&app);
        assert!(!app.join("resources/adb.exe.old").exists());
        assert!(app.join("resources/adb.exe").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn finds_the_release_in_a_subfolder() {
        let dir = temp_dir("root");
        assert_eq!(release_root(&dir), None);
        std::fs::create_dir_all(dir.join("Plugcam")).unwrap();
        std::fs::write(dir.join("Plugcam/Plugcam.exe"), "").unwrap();
        assert_eq!(release_root(&dir), Some(dir.join("Plugcam")));
        std::fs::write(dir.join("Plugcam.exe"), "").unwrap();
        assert_eq!(release_root(&dir), Some(dir.clone()));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
