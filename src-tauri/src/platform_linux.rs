//! The Linux half of `platform`: what to say about the PC, the Downloads folder, graphics
//! adapters from sysfs, and opening folders and links with `xdg-open`.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::UsbPhoneBrand;

/// The first known phone maker among the USB devices plugged in now, from sysfs
/// (`/sys/bus/usb/devices/*/idVendor`, e.g. `04e8`).
pub fn usb_phone_brand() -> Option<UsbPhoneBrand> {
    usb_phone_brand_in(Path::new("/sys/bus/usb/devices"))
}

fn usb_phone_brand_in(devices: &Path) -> Option<UsbPhoneBrand> {
    std::fs::read_dir(devices).ok()?.flatten().find_map(|entry| {
        let vendor = std::fs::read_to_string(entry.path().join("idVendor")).ok()?;
        UsbPhoneBrand::from_vendor_id(u16::from_str_radix(vendor.trim(), 16).ok()?)
    })
}

/// e.g. `Ubuntu 24.04.3 LTS (Linux 6.6.87.2-microsoft-standard-WSL2)`.
pub fn os_name() -> String {
    let release = ["/etc/os-release", "/usr/lib/os-release"]
        .iter()
        .find_map(|p| std::fs::read_to_string(p).ok())
        .and_then(|text| parse_os_release(&text));
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease").ok();
    format_os_name(release.as_deref(), kernel.as_deref().map(str::trim))
}

fn format_os_name(distro: Option<&str>, kernel: Option<&str>) -> String {
    match (distro, kernel.filter(|k| !k.is_empty())) {
        (Some(d), Some(k)) => format!("{d} (Linux {k})"),
        (Some(d), None) => d.to_string(),
        (None, Some(k)) => format!("Linux {k}"),
        (None, None) => "Linux".to_string(),
    }
}

/// `PRETTY_NAME` of an `os-release` file, else `NAME` with `VERSION_ID`.
fn parse_os_release(text: &str) -> Option<String> {
    let value = |key: &str| {
        text.lines().find_map(|line| {
            let (k, v) = line.trim().split_once('=')?;
            (k == key).then(|| unquote(v).to_string())
        })
    };
    let non_empty = |v: Option<String>| v.filter(|v| !v.is_empty());
    non_empty(value("PRETTY_NAME")).or_else(|| {
        let name = non_empty(value("NAME"))?;
        Some(match non_empty(value("VERSION_ID")) {
            Some(version) => format!("{name} {version}"),
            None => name,
        })
    })
}

/// `"text"` or `'text'` → `text`.
fn unquote(value: &str) -> &str {
    let value = value.trim();
    for q in ['"', '\''] {
        if let Some(inner) = value.strip_prefix(q).and_then(|v| v.strip_suffix(q)) {
            return inner;
        }
    }
    value
}

/// Linux has no Mica.
pub fn mica_supported() -> bool {
    false
}

/// Opens a folder, file or link with the desktop's default handler (`xdg-open`).
pub fn open(target: &OsStr) -> std::io::Result<()> {
    let mut child =
        Command::new("xdg-open").arg(target).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    // Collects the exit status so a finished `xdg-open` does not stay a zombie.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// File managers have no portable "select this file", so this opens the folder it is in.
pub fn reveal(path: &Path) {
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(path);
    if let Err(e) = open(dir.as_os_str()) {
        log::warn!("xdg-open {}: {e}", dir.display());
    }
}

/// Nothing to hide: a child process of a GUI app has no console window on Linux.
pub fn no_window(cmd: &mut Command) -> &mut Command {
    cmd
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// The user's Downloads folder: `XDG_DOWNLOAD_DIR` of `user-dirs.dirs`, else `~/Downloads`.
pub fn downloads_dir() -> Option<PathBuf> {
    downloads_dir_in(&env_path("HOME")?, env_path("XDG_CONFIG_HOME"))
}

fn downloads_dir_in(home: &Path, config_home: Option<PathBuf>) -> Option<PathBuf> {
    let config_home = config_home.filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(".config"));
    std::fs::read_to_string(config_home.join("user-dirs.dirs"))
        .ok()
        .and_then(|text| parse_user_dirs(&text, home))
        .or_else(|| Some(home.join("Downloads")))
}

/// The value of `XDG_DOWNLOAD_DIR="$HOME/Downloads"` in `user-dirs.dirs`, `$HOME` expanded.
/// Only absolute paths count.
fn parse_user_dirs(text: &str, home: &Path) -> Option<PathBuf> {
    let value = text.lines().find_map(|line| line.trim().strip_prefix("XDG_DOWNLOAD_DIR=").map(unquote))?;
    let expanded = if let Some(rest) = value.strip_prefix("${HOME}").or_else(|| value.strip_prefix("$HOME")) {
        if !rest.is_empty() && !rest.starts_with('/') {
            return None;
        }
        let mut path = home.to_path_buf();
        path.extend(rest.split('/').filter(|part| !part.is_empty()));
        path
    } else {
        PathBuf::from(value)
    };
    expanded.is_absolute().then_some(expanded)
}

/// Graphics adapters, e.g. `NVIDIA [10de:2504] (nvidia)`, read from sysfs without running
/// anything. Empty without a DRM device (headless, WSL, a container).
pub fn gpu_names() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else { return Vec::new() };
    let mut cards: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| {
            // `card0`, not the `card0-HDMI-A-1` connectors or `renderD128`.
            let name = e.file_name();
            name.to_str().and_then(|n| n.strip_prefix("card")).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
        .map(|e| e.path().join("device"))
        .collect();
    cards.sort();
    let mut names = Vec::new();
    for dir in cards {
        let read = |file: &str| std::fs::read_to_string(dir.join(file)).ok();
        let (Some(vendor), Some(device)) = (read("vendor"), read("device")) else { continue };
        let driver = read("uevent").and_then(|u| parse_driver(&u));
        let Some(name) = describe_gpu(&vendor, &device, driver.as_deref()) else { continue };
        // One GPU can show up as several cards.
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// `DRIVER=nvidia` of a sysfs `uevent` file.
fn parse_driver(uevent: &str) -> Option<String> {
    uevent.lines().find_map(|l| l.strip_prefix("DRIVER=")).map(|d| d.trim().to_string()).filter(|d| !d.is_empty())
}

fn describe_gpu(vendor: &str, device: &str, driver: Option<&str>) -> Option<String> {
    let id = |s: &str| u16::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok();
    let (vendor_id, device_id) = (id(vendor)?, id(device)?);
    let maker = match vendor_id {
        0x10de => "NVIDIA",
        0x1002 => "AMD",
        0x8086 => "Intel",
        0x1af4 => "virtio",
        0x15ad => "VMware",
        0x1414 => "Microsoft",
        0x1234 | 0x1b36 => "QEMU",
        0x5143 => "Qualcomm",
        0x13b5 => "Arm",
        _ => "GPU",
    };
    let mut name = format!("{maker} [{vendor_id:04x}:{device_id:04x}]");
    if let Some(driver) = driver {
        name += &format!(" ({driver})");
    }
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_phone_maker_in_sysfs() {
        let root = std::env::temp_dir().join(format!("plugcam-usb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (dir, vendor) in [("usb1", "1d6b\n"), ("1-2", "046d\n"), ("1-3", "2717\n")] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
            std::fs::write(root.join(dir).join("idVendor"), vendor).unwrap();
        }
        // An interface entry has no idVendor file.
        std::fs::create_dir_all(root.join("1-3:1.0")).unwrap();
        assert_eq!(usb_phone_brand_in(&root), Some(UsbPhoneBrand::Xiaomi));
        std::fs::remove_dir_all(root.join("1-3")).unwrap();
        assert_eq!(usb_phone_brand_in(&root), None);
        assert_eq!(usb_phone_brand_in(&root.join("missing")), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn reads_pretty_name_of_os_release() {
        let text = "NAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\nPRETTY_NAME=\"Ubuntu 24.04.3 LTS\"\nID=ubuntu\n";
        assert_eq!(parse_os_release(text).as_deref(), Some("Ubuntu 24.04.3 LTS"));
        assert_eq!(parse_os_release("PRETTY_NAME='Arch Linux'\n").as_deref(), Some("Arch Linux"));
        assert_eq!(parse_os_release("NAME=Fedora\nVERSION_ID=41\n").as_deref(), Some("Fedora 41"));
        assert_eq!(parse_os_release("NAME=\"Void\"\nPRETTY_NAME=\n").as_deref(), Some("Void"));
        assert_eq!(parse_os_release("ID=x\n"), None);
        assert_eq!(parse_os_release(""), None);
    }

    #[test]
    fn names_the_os_with_its_kernel() {
        assert_eq!(
            format_os_name(Some("Ubuntu 24.04.3 LTS"), Some("6.6.87.2-microsoft-standard-WSL2")),
            "Ubuntu 24.04.3 LTS (Linux 6.6.87.2-microsoft-standard-WSL2)"
        );
        assert_eq!(format_os_name(None, Some("6.12.9")), "Linux 6.12.9");
        assert_eq!(format_os_name(Some("Arch Linux"), None), "Arch Linux");
        assert_eq!(format_os_name(None, None), "Linux");
        assert!(!os_name().is_empty());
    }

    #[test]
    fn expands_home_in_user_dirs() {
        let home = Path::new("/home/ann");
        let text = "# comment\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_DOWNLOAD_DIR=\"$HOME/Downloads\"\n";
        assert_eq!(parse_user_dirs(text, home), Some(PathBuf::from("/home/ann/Downloads")));
        assert_eq!(parse_user_dirs("XDG_DOWNLOAD_DIR=\"${HOME}/Загрузки\"\n", home), Some(PathBuf::from("/home/ann/Загрузки")));
        assert_eq!(parse_user_dirs("XDG_DOWNLOAD_DIR=\"/data/dl\"\n", home), Some(PathBuf::from("/data/dl")));
        assert_eq!(parse_user_dirs("XDG_DOWNLOAD_DIR=\"$HOME/\"\n", home), Some(PathBuf::from("/home/ann")));
        // Not a path we can use.
        assert_eq!(parse_user_dirs("XDG_DOWNLOAD_DIR=\"$HOMEWORK/dl\"\n", home), None);
        assert_eq!(parse_user_dirs("XDG_DOWNLOAD_DIR=\"dl\"\n", home), None);
        assert_eq!(parse_user_dirs("XDG_DESKTOP_DIR=\"$HOME/Desktop\"\n", home), None);
    }

    #[test]
    fn downloads_dir_falls_back_to_home() {
        let root = std::env::temp_dir().join(format!("plugcam-platform-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("home");
        let config = root.join("config");
        std::fs::create_dir_all(&config).unwrap();

        // No user-dirs.dirs: ~/Downloads.
        assert_eq!(downloads_dir_in(&home, Some(config.clone())), Some(home.join("Downloads")));
        assert_eq!(downloads_dir_in(&home, None), Some(home.join("Downloads")));

        // The file in $XDG_CONFIG_HOME wins.
        std::fs::write(config.join("user-dirs.dirs"), "XDG_DOWNLOAD_DIR=\"$HOME/Incoming\"\n").unwrap();
        assert_eq!(downloads_dir_in(&home, Some(config.clone())), Some(home.join("Incoming")));
        // A relative XDG_CONFIG_HOME is ignored, as the spec says: ~/.config instead.
        assert_eq!(downloads_dir_in(&home, Some("config".into())), Some(home.join("Downloads")));

        // The file in ~/.config is used when XDG_CONFIG_HOME is not set.
        std::fs::create_dir_all(home.join(".config")).unwrap();
        std::fs::write(home.join(".config/user-dirs.dirs"), "XDG_DOWNLOAD_DIR=\"/srv/dl\"\n").unwrap();
        assert_eq!(downloads_dir_in(&home, None), Some(PathBuf::from("/srv/dl")));
        // A file without the line falls back too.
        std::fs::write(config.join("user-dirs.dirs"), "XDG_MUSIC_DIR=\"$HOME/Music\"\n").unwrap();
        assert_eq!(downloads_dir_in(&home, Some(config)), Some(home.join("Downloads")));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn describes_gpus_by_pci_ids() {
        assert_eq!(describe_gpu("0x10de\n", "0x2504\n", Some("nvidia")).as_deref(), Some("NVIDIA [10de:2504] (nvidia)"));
        assert_eq!(describe_gpu("0x8086\n", "0x46a6\n", None).as_deref(), Some("Intel [8086:46a6]"));
        assert_eq!(describe_gpu("0xabcd\n", "0x0001\n", Some("x")).as_deref(), Some("GPU [abcd:0001] (x)"));
        assert_eq!(describe_gpu("garbage", "0x1\n", None), None);
        assert_eq!(parse_driver("DRIVER=amdgpu\nPCI_CLASS=30000\n").as_deref(), Some("amdgpu"));
        assert_eq!(parse_driver("PCI_CLASS=30000\n"), None);
        // Whatever this machine has (nothing in WSL or a container), it must not panic or repeat.
        let names = gpu_names();
        let unique: std::collections::HashSet<_> = names.iter().collect();
        assert_eq!(unique.len(), names.len());
    }

    #[test]
    fn no_window_leaves_the_command_alone() {
        let mut cmd = Command::new("true");
        assert_eq!(no_window(&mut cmd).get_program(), "true");
    }
}
