//! Small facts about the PC the app needs: which OS, is the camera DLL registered (Windows), what
//! a bug report says about the PC, and how to open a folder or a link. The Linux half lives in
//! `platform_linux.rs`; both export the same helpers.

#[cfg(windows)]
use windows::Win32::Foundation::ERROR_SUCCESS;
#[cfg(windows)]
use windows::Win32::System::Registry::{HKEY, HKEY_CLASSES_ROOT, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
#[cfg(windows)]
use windows::core::{HSTRING, PCWSTR};

#[cfg(target_os = "linux")]
#[path = "platform_linux.rs"]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{downloads_dir, gpu_names, mica_supported, no_window, open, os_name, reveal, usb_phone_brand};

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

/// The maker of a phone seen on the USB bus, from its USB vendor id. Only a hint for which
/// Settings path the setup wizard shows first; it never decides anything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UsbPhoneBrand {
    Samsung,
    Xiaomi,
    Google,
    OnePlus,
    Motorola,
    Huawei,
    Sony,
}

impl UsbPhoneBrand {
    pub fn from_vendor_id(vid: u16) -> Option<Self> {
        match vid {
            0x04E8 => Some(Self::Samsung),
            0x2717 => Some(Self::Xiaomi),
            0x18D1 => Some(Self::Google),
            0x2A70 | 0x22D9 => Some(Self::OnePlus),
            0x22B8 => Some(Self::Motorola),
            0x12D1 => Some(Self::Huawei),
            0x0FCE => Some(Self::Sony),
            _ => None,
        }
    }
}

/// The vendor id in a Windows device instance id, e.g. `USB\VID_04E8&PID_6860\RF8N` → `0x04E8`.
#[cfg(any(windows, test))]
fn vendor_id_of_instance(id: &str) -> Option<u16> {
    let (_, rest) = id.split_once("VID_")?;
    u16::from_str_radix(rest.get(..4)?, 16).ok()
}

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

/// The first known phone maker among the USB devices plugged in now, if any. Asks the PnP
/// manager for present `USB\...` instance ids only (no handles, no device opened).
#[cfg(windows)]
pub fn usb_phone_brand() -> Option<UsbPhoneBrand> {
    use windows::Win32::Devices::DeviceAndDriverInstallation::{
        CM_GETIDLIST_FILTER_ENUMERATOR, CM_GETIDLIST_FILTER_PRESENT, CM_Get_Device_ID_ListW, CM_Get_Device_ID_List_SizeW, CR_SUCCESS,
    };
    let filter = HSTRING::from("USB");
    let flags = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
    let mut len = 0u32;
    if unsafe { CM_Get_Device_ID_List_SizeW(&mut len, &filter, flags) } != CR_SUCCESS {
        return None;
    }
    let mut buf = vec![0u16; len as usize];
    if unsafe { CM_Get_Device_ID_ListW(&filter, &mut buf, flags) } != CR_SUCCESS {
        return None;
    }
    // A list of NUL-terminated strings, closed by an empty one.
    buf.split(|&c| c == 0)
        .filter(|id| !id.is_empty())
        .find_map(|id| UsbPhoneBrand::from_vendor_id(vendor_id_of_instance(&String::from_utf16_lossy(id))?))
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

    #[test]
    fn maps_usb_vendor_ids_to_phone_brands() {
        assert_eq!(UsbPhoneBrand::from_vendor_id(0x04E8), Some(UsbPhoneBrand::Samsung));
        assert_eq!(UsbPhoneBrand::from_vendor_id(0x2717), Some(UsbPhoneBrand::Xiaomi));
        assert_eq!(UsbPhoneBrand::from_vendor_id(0x18D1), Some(UsbPhoneBrand::Google));
        assert_eq!(UsbPhoneBrand::from_vendor_id(0x2A70), Some(UsbPhoneBrand::OnePlus));
        assert_eq!(UsbPhoneBrand::from_vendor_id(0x22D9), Some(UsbPhoneBrand::OnePlus));
        assert_eq!(UsbPhoneBrand::from_vendor_id(0x22B8), Some(UsbPhoneBrand::Motorola));
        assert_eq!(UsbPhoneBrand::from_vendor_id(0x12D1), Some(UsbPhoneBrand::Huawei));
        assert_eq!(UsbPhoneBrand::from_vendor_id(0x0FCE), Some(UsbPhoneBrand::Sony));
        // Unknown makers fall back to the generic Android instructions.
        assert_eq!(UsbPhoneBrand::from_vendor_id(0x046D), None);
        assert_eq!(UsbPhoneBrand::from_vendor_id(0), None);
    }

    #[test]
    fn brands_serialize_in_camel_case() {
        assert_eq!(serde_json::to_string(&UsbPhoneBrand::OnePlus).unwrap(), "\"onePlus\"");
        assert_eq!(serde_json::to_string(&UsbPhoneBrand::Samsung).unwrap(), "\"samsung\"");
    }

    #[test]
    fn reads_the_vendor_id_from_an_instance_id() {
        assert_eq!(vendor_id_of_instance(r"USB\VID_04E8&PID_6860\RF8N30ABCDE"), Some(0x04E8));
        assert_eq!(vendor_id_of_instance(r"USB\VID_2717&PID_FF48&MI_00\6&1A2B"), Some(0x2717));
        assert_eq!(vendor_id_of_instance(r"USB\ROOT_HUB30\4&1"), None);
        assert_eq!(vendor_id_of_instance(r"USB\VID_ZZZZ&PID_0001\1"), None);
        assert_eq!(vendor_id_of_instance(r"USB\VID_04"), None);
    }

    #[cfg(windows)]
    #[test]
    fn lists_usb_devices_without_failing() {
        // Whatever is plugged in, the query itself works.
        let _ = usb_phone_brand();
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
