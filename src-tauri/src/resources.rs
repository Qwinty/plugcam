//! Finds files shipped with the app (adb, scrcpy-server, camera DLL).

use std::path::{Path, PathBuf};

/// The adb program's file name.
#[cfg(windows)]
pub const ADB_EXE: &str = "adb.exe";
#[cfg(target_os = "linux")]
pub const ADB_EXE: &str = "adb";

/// Folders under `<prefix>/lib/` where Tauri's `.deb` and AppImage put the bundled resources,
/// named after the product (`Plugcam`); the lowercase one is for packagers that rename it.
#[cfg(target_os = "linux")]
const LINUX_LIB_DIRS: [&str; 2] = ["Plugcam", "plugcam"];

/// Looks for `name` in this order: the path in environment variable `env_override`, next to
/// the executable, in `resources/` next to it (Tauri bundle layout on Windows), in
/// `../lib/Plugcam/resources/` (installed layout on Linux), then in the source tree
/// (`src-tauri/resources`, for `cargo run`).
pub fn find(name: &str, env_override: &str) -> Option<PathBuf> {
    if let Some(p) = std::env::var_os(env_override) {
        return Some(PathBuf::from(p));
    }
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from));
    search_paths(exe_dir.as_deref(), name).into_iter().find(|p| p.is_file())
}

/// The places `find` looks in, in order.
fn search_paths(exe_dir: Option<&Path>, name: &str) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(dir) = exe_dir {
        candidates.push(dir.join(name));
        candidates.push(dir.join("resources").join(name));
        #[cfg(target_os = "linux")]
        candidates.extend(linux_resource_dirs(dir).into_iter().map(|d| d.join(name)));
    }
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources").join(name));
    candidates
}

/// `<exe dir>/../lib/<Product>/resources`, for each spelling of the product folder.
#[cfg(target_os = "linux")]
fn linux_resource_dirs(exe_dir: &Path) -> Vec<PathBuf> {
    LINUX_LIB_DIRS.iter().map(|lib| exe_dir.join("..").join("lib").join(lib).join("resources")).collect()
}

/// Where the installer puts the bundled files: `resources/` next to the executable on Windows;
/// on Linux `../lib/Plugcam/resources` when the package has it, else the same `resources/`.
pub fn bundled_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from))?;
    Some(bundled_dir_of(&exe_dir))
}

fn bundled_dir_of(exe_dir: &Path) -> PathBuf {
    #[cfg(target_os = "linux")]
    if let Some(dir) = linux_resource_dirs(exe_dir).into_iter().find(|d| d.is_dir()) {
        return dir;
    }
    exe_dir.join("resources")
}

/// The camera DLL: bundled or `PLUGCAM_VCAM_DLL`, else the development build in `vcam/dist`.
#[cfg(windows)]
pub fn vcam_dll() -> Option<PathBuf> {
    find("plugcam_cam.dll", "PLUGCAM_VCAM_DLL").or_else(|| {
        let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(r"..\vcam\dist\bin\x64\plugcam_cam.dll");
        dev.is_file().then_some(dev)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn searches_next_to_the_exe_then_the_source_tree() {
        let paths = search_paths(Some(Path::new("app")), "tool");
        assert_eq!(paths[0], Path::new("app").join("tool"));
        assert_eq!(paths[1], Path::new("app").join("resources").join("tool"));
        assert_eq!(paths.last().unwrap(), &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources").join("tool"));
        assert_eq!(search_paths(None, "tool").len(), 1);
    }

    #[test]
    fn adb_name_follows_the_platform() {
        assert_eq!(ADB_EXE.ends_with(".exe"), cfg!(windows));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn searches_the_linux_package_layout() {
        let paths = search_paths(Some(Path::new("/usr/bin")), "adb");
        let lib = |p: &str| PathBuf::from("/usr/bin/../lib").join(p).join("resources/adb");
        assert!(paths.contains(&lib("Plugcam")) && paths.contains(&lib("plugcam")), "{paths:?}");
        // The package folder comes before the source tree.
        let pos = |p: &PathBuf| paths.iter().position(|x| x == p).unwrap();
        assert!(pos(&lib("Plugcam")) < paths.len() - 1);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn bundled_dir_prefers_the_package_folder() {
        let root = std::env::temp_dir().join(format!("plugcam-resources-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let bin = root.join("usr/bin");
        std::fs::create_dir_all(&bin).unwrap();
        // Nothing installed under lib/: the Windows-style folder next to the exe.
        assert_eq!(bundled_dir_of(&bin), bin.join("resources"));

        let lib = root.join("usr/lib/Plugcam/resources");
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(lib.join("adb"), "").unwrap();
        assert_eq!(bundled_dir_of(&bin), bin.join("../lib/Plugcam/resources"));
        assert!(search_paths(Some(&bin), "adb").iter().any(|p| p.is_file() && p.starts_with(&bin)));
        let _ = std::fs::remove_dir_all(root);
    }
}
