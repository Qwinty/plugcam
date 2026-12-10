//! Downloads and verifies the official VB-CABLE installer on demand.

use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{self, Cursor, Read};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Component, Path, PathBuf};
use std::ptr::{null, null_mut};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{ERROR_CANCELLED, ERROR_NOT_FOUND, HANDLE, HWND, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    EDataFlow, ERole, IMMDeviceEnumerator, eCapture, eCommunications, eConsole, eMultimedia, eRender,
};
use windows::Win32::Networking::WinHttp::{
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE,
    WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle,
    WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
};
use windows::Win32::Security::Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW};
use windows::Win32::Security::WinTrust::{
    CRYPT_PROVIDER_SGNR, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
    WTD_CHOICE_FILE, WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
    WTD_UI_NONE, WTHelperGetProvCertFromChain, WinVerifyTrust,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Threading::{INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{BOOL, GUID, HRESULT, HSTRING, IUnknown, IUnknown_Vtbl, Interface, PCWSTR, w};
use zip::ZipArchive;

use super::{CableKind, ComApartment, InstallOutcome, audio_enumerator, endpoint_id};

// https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack45.zip
const DOWNLOAD_HOST: PCWSTR = w!("download.vb-audio.com");
const DOWNLOAD_PATH: PCWSTR = w!("/Download_CABLE/VBCABLE_Driver_Pack45.zip");
const MAX_ARCHIVE_BYTES: usize = 20 * 1024 * 1024;
const SETUP_EXE: &str = "VBCABLE_Setup_x64.exe";
const PUBLISHERS: &[&str] = &["BUREL VINCENT Entrepreneur individuel"];

// The generated bindings require the catalog and SIP features for these two exports.
// The provider data stays opaque here, so neither additional feature is needed.
#[link(name = "wintrust.dll", kind = "raw-dylib", modifiers = "+verbatim")]
unsafe extern "system" {
    fn WTHelperProvDataFromStateData(state: HANDLE) -> *mut c_void;
    fn WTHelperGetProvSignerFromChain(
        provider: *mut c_void,
        signer: u32,
        countersigner: BOOL,
        countersigner_index: u32,
    ) -> *mut CRYPT_PROVIDER_SGNR;
}

pub(super) fn install() -> Result<InstallOutcome, String> {
    if cable_present() {
        return Ok(InstallOutcome::NotNeeded);
    }

    let staging = StagingDir::new()?;
    let archive = download().map_err(|err| format!("{err}. Install VB-CABLE manually from vb-cable.com."))?;
    let setup = extract(&archive, &staging.0)?;
    verify_installer(&setup)?;

    let _com = ComApartment::enter().map_err(|err| format!("initialize COM for VB-CABLE setup: {err}"))?;
    let enumerator = audio_enumerator().map_err(|err| format!("open Windows sound endpoints: {err}"))?;
    let defaults =
        snapshot_defaults(&enumerator).map_err(|err| format!("read Windows sound defaults before setup: {err}"))?;
    match run_setup(&setup) {
        Ok(false) => return Ok(InstallOutcome::Cancelled),
        Ok(true) => restore_defaults(&enumerator, &defaults),
        Err(err) => {
            restore_defaults(&enumerator, &defaults);
            return Err(err);
        }
    }

    let deadline = Instant::now() + Duration::from_secs(20);
    let outcome = loop {
        if cable_present() {
            break InstallOutcome::Installed;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break InstallOutcome::RebootRequired;
        }
        thread::sleep(remaining.min(Duration::from_secs(1)));
    };
    // PnP can finish registering the endpoint after the elevated process exits.
    restore_defaults(&enumerator, &defaults);
    Ok(outcome)
}

fn cable_present() -> bool {
    super::devices().iter().any(|device| device.kind == CableKind::VbCable)
}

struct HttpHandle(*mut c_void);

impl HttpHandle {
    fn new(raw: *mut c_void) -> windows::core::Result<Self> {
        if raw.is_null() { Err(windows::core::Error::from_thread()) } else { Ok(Self(raw)) }
    }
}

impl Drop for HttpHandle {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn download() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    unsafe {
        let session = HttpHandle::new(WinHttpOpen(
            w!("Plugcam"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, 5_000, 5_000, 5_000, 5_000)?;
        let connection = HttpHandle::new(WinHttpConnect(session.0, DOWNLOAD_HOST, 443, 0))?;
        let request = HttpHandle::new(WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            DOWNLOAD_PATH,
            PCWSTR::null(),
            PCWSTR::null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        WinHttpSetOption(
            Some(request.0),
            WINHTTP_OPTION_DISABLE_FEATURE,
            Some(&WINHTTP_DISABLE_REDIRECTS.to_ne_bytes()),
        )?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0)?;
        WinHttpReceiveResponse(request.0, null_mut())?;

        let mut status = 0_u32;
        let mut size = size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status as *mut u32).cast()),
            &mut size,
            null_mut(),
        )?;
        if status != 200 {
            return Err(format!("VB-CABLE download returned HTTP {status}").into());
        }

        let deadline = Instant::now() + Duration::from_secs(30);
        let mut archive = Vec::new();
        let mut chunk = [0_u8; 16 * 1024];
        loop {
            if Instant::now() >= deadline {
                return Err("VB-CABLE download timed out".into());
            }
            let mut read = 0;
            let limit = chunk.len().min(MAX_ARCHIVE_BYTES - archive.len() + 1);
            WinHttpReadData(request.0, chunk.as_mut_ptr().cast(), limit as u32, &mut read)?;
            if read == 0 {
                return Ok(archive);
            }
            if archive.len() + read as usize > MAX_ARCHIVE_BYTES {
                return Err("VB-CABLE download exceeds 20 MiB".into());
            }
            archive.extend_from_slice(&chunk[..read as usize]);
        }
    }
}

struct StagingDir(PathBuf);

impl StagingDir {
    fn new() -> Result<Self, String> {
        let mut suffix = [0; 16];
        getrandom::fill(&mut suffix).map_err(|err| format!("create random VB-CABLE staging path: {err}"))?;
        let path = std::env::temp_dir().join(format!("plugcam-vbcable-{:032x}", u128::from_ne_bytes(suffix)));
        fs::create_dir(&path).map_err(|err| format!("create VB-CABLE staging directory: {err}"))?;
        Ok(Self(path))
    }
}

impl Drop for StagingDir {
    fn drop(&mut self) {
        if let Err(err) = fs::remove_dir_all(&self.0) {
            log::warn!("remove VB-CABLE staging directory: {err}");
        }
    }
}

fn extract(bytes: &[u8], staging: &Path) -> Result<PathBuf, String> {
    let result = (|| -> Result<PathBuf, Box<dyn std::error::Error>> {
        let mut archive = ZipArchive::new(Cursor::new(bytes))?;
        let mut installer = None;
        let mut remaining = MAX_ARCHIVE_BYTES as u64;
        for index in 0..archive.len() {
            let entry = archive.by_index(index)?;
            let relative = entry.enclosed_name().filter(|path| {
                path.components().all(|component| match component {
                    Component::Normal(name) => {
                        let name = name.to_string_lossy();
                        !name.contains(':') && !name.ends_with(['.', ' '])
                    }
                    _ => false,
                })
            });
            let relative = relative.ok_or_else(|| format!("unsafe ZIP path: {}", entry.name()))?;
            if entry.is_symlink() {
                return Err(format!("unsafe ZIP symlink: {}", entry.name()).into());
            }
            let output = staging.join(relative);
            if entry.is_dir() {
                fs::create_dir_all(output)?;
                continue;
            }

            if entry.size() > remaining {
                return Err("unpacked VB-CABLE archive exceeds 20 MiB".into());
            }
            fs::create_dir_all(output.parent().unwrap())?;
            let written = io::copy(&mut entry.take(remaining + 1), &mut File::create_new(&output)?)?;
            remaining = remaining.checked_sub(written).ok_or("unpacked VB-CABLE archive exceeds 20 MiB")?;
            if output.file_name().is_some_and(|name| name.eq_ignore_ascii_case(SETUP_EXE))
                && installer.replace(output).is_some()
            {
                return Err("multiple x64 installers in the archive".into());
            }
        }
        installer.ok_or_else(|| format!("{SETUP_EXE} is missing").into())
    })();
    result.map_err(|err| format!("Extract VB-CABLE archive: {err}"))
}

fn verify_installer(path: &Path) -> Result<(), String> {
    let path = HSTRING::from(path.as_os_str());
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(path.as_ptr()),
        ..Default::default()
    };
    let mut trust = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    unsafe {
        let status = WinVerifyTrust(HWND::default(), &mut action, (&mut trust as *mut WINTRUST_DATA).cast());
        let result = if status == 0 {
            signer_name(trust.hWVTStateData).and_then(|publisher| check_publisher(&publisher))
        } else {
            Err(format!("VB-CABLE installer signature verification failed (0x{:08X})", status as u32))
        };
        trust.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(HWND::default(), &mut action, (&mut trust as *mut WINTRUST_DATA).cast());
        result
    }
}

fn signer_name(state: HANDLE) -> Result<String, String> {
    unsafe {
        let provider = WTHelperProvDataFromStateData(state);
        let error = "VB-CABLE installer signature has no publisher";
        if provider.is_null() {
            return Err(error.into());
        }
        let signer = WTHelperGetProvSignerFromChain(provider, 0, false.into(), 0);
        if signer.is_null() {
            return Err(error.into());
        }
        let cert = WTHelperGetProvCertFromChain(signer, 0).as_ref().ok_or(error)?.pCert;
        if cert.is_null() {
            return Err(error.into());
        }
        let size = CertGetNameStringW(cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, None, None);
        if size <= 1 {
            return Err(error.into());
        }
        let mut name = vec![0_u16; size as usize];
        let written = CertGetNameStringW(cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, None, Some(&mut name));
        if written <= 1 {
            return Err(error.into());
        }
        Ok(String::from_utf16_lossy(&name[..written as usize - 1]))
    }
}

fn check_publisher(publisher: &str) -> Result<(), String> {
    if PUBLISHERS.iter().any(|allowed| publisher.eq_ignore_ascii_case(allowed)) {
        Ok(())
    } else {
        Err(format!("Unexpected VB-CABLE installer publisher: {publisher}"))
    }
}

fn run_setup(setup: &Path) -> Result<bool, String> {
    let file = HSTRING::from(setup.as_os_str());
    let dir = HSTRING::from(setup.parent().unwrap().as_os_str());
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: w!("-i -h"),
        lpDirectory: PCWSTR(dir.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        if let Err(err) = ShellExecuteExW(&mut info) {
            return if err.code() == ERROR_CANCELLED.to_hresult() {
                Ok(false)
            } else {
                Err(format!("Start the VB-CABLE installer: {err}"))
            };
        }
        if info.hProcess.is_invalid() {
            return Err("Windows did not return a VB-CABLE installer process handle".into());
        }
        let process = OwnedHandle::from_raw_handle(info.hProcess.0);
        if WaitForSingleObject(HANDLE(process.as_raw_handle()), INFINITE) != WAIT_OBJECT_0 {
            return Err(format!("Wait for VB-CABLE setup: {}", windows::core::Error::from_thread()));
        }
    }
    Ok(true)
}

type DefaultEndpoint = (EDataFlow, ERole, String);

fn read_default(
    enumerator: &IMMDeviceEnumerator,
    flow: EDataFlow,
    role: ERole,
) -> windows::core::Result<Option<String>> {
    match unsafe { enumerator.GetDefaultAudioEndpoint(flow, role) } {
        Ok(endpoint) => endpoint_id(&endpoint).map(Some),
        Err(err) if err.code() == ERROR_NOT_FOUND.to_hresult() => Ok(None),
        Err(err) => Err(err),
    }
}

fn snapshot_defaults(enumerator: &IMMDeviceEnumerator) -> windows::core::Result<Vec<DefaultEndpoint>> {
    let mut defaults = Vec::with_capacity(6);
    for flow in [eRender, eCapture] {
        for role in [eConsole, eMultimedia, eCommunications] {
            if let Some(id) = read_default(enumerator, flow, role)? {
                defaults.push((flow, role, id));
            }
        }
    }
    Ok(defaults)
}

fn restore_defaults(enumerator: &IMMDeviceEnumerator, defaults: &[DefaultEndpoint]) {
    let mut policy: Option<PolicyConfig> = None;
    for (flow, role, id) in defaults {
        let result = (|| unsafe {
            if read_default(enumerator, *flow, *role)?.as_ref() == Some(id) {
                return Ok(());
            }
            let id = HSTRING::from(id);
            enumerator.GetDevice(&id)?;
            let policy = match &policy {
                Some(policy) => policy,
                None => policy.insert(CoCreateInstance(&POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)?),
            };
            (policy.vtable().set_default_endpoint)(policy.as_raw(), PCWSTR(id.as_ptr()), *role).ok()
        })();
        if let Err(err) = result {
            log::warn!("restore Windows sound default for flow {} role {}: {err}", flow.0, role.0);
        }
    }
}

const POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

#[repr(transparent)]
#[derive(Clone)]
struct PolicyConfig(IUnknown);

unsafe impl Interface for PolicyConfig {
    type Vtable = PolicyConfigVtable;
    const IID: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
}

#[repr(C)]
struct PolicyConfigVtable {
    base: IUnknown_Vtbl,
    preceding_methods: [usize; 10],
    set_default_endpoint: unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::process::Command;
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    #[test]
    fn zip_extraction_rejects_path_traversal() {
        let staging = StagingDir::new().unwrap();
        let target = staging.0.join("extracted");
        fs::create_dir(&target).unwrap();
        let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
        archive.start_file("../evil.exe", SimpleFileOptions::default()).unwrap();
        archive.write_all(b"must remain in the archive").unwrap();
        let bytes = archive.finish().unwrap().into_inner();
        assert!(extract(&bytes, &target).unwrap_err().contains("unsafe ZIP path"));
        assert!(!staging.0.join("evil.exe").exists());
    }

    #[test]
    #[ignore = "downloads the official archive and validates its signature"]
    fn official_archive_has_expected_publisher() {
        let staging = StagingDir::new().unwrap();
        let archive = download().unwrap();
        let setup = extract(&archive, &staging.0).unwrap();
        verify_installer(&setup).unwrap();
    }

    #[test]
    fn authenticode_rejects_unsigned_and_wrong_signer() {
        let staging = StagingDir::new().unwrap();
        let unsigned = staging.0.join(SETUP_EXE);
        fs::write(&unsigned, b"unsigned dummy").unwrap();
        assert!(verify_installer(&unsigned).unwrap_err().contains("signature verification failed"));

        let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
        let err = verify_installer(&system.join("notepad.exe")).unwrap_err();
        if !err.contains("Unexpected VB-CABLE installer publisher") {
            // Some Windows releases sign Notepad via the system catalog. Verify that signature
            // through the Windows catalog-aware cmdlet, then exercise the same publisher check.
            let output = crate::platform::no_window(Command::new(system.join(r"WindowsPowerShell\v1.0\powershell.exe"))
                .env_remove("PSModulePath")
                .args(["-NoProfile", "-NonInteractive", "-Command", concat!(
                    "$sig = Get-AuthenticodeSignature -LiteralPath (Join-Path $env:SystemRoot 'System32/notepad.exe'); ",
                    "if ($sig.Status -ne 'Valid') { exit 1 }; ",
                    "$sig.SignerCertificate.GetNameInfo('SimpleName', $false)"
                )]))
                .output()
                .unwrap();
            assert!(output.status.success(), "Notepad catalog signature: {}", String::from_utf8_lossy(&output.stderr));
            let publisher = String::from_utf8_lossy(&output.stdout);
            assert!(publisher.contains("Microsoft"), "{publisher}");
            assert!(check_publisher(publisher.trim()).unwrap_err().contains("Unexpected VB-CABLE installer publisher"));

            let embedded = system.join("mrt.exe");
            if embedded.is_file() {
                let err = verify_installer(&embedded).unwrap_err();
                assert!(err.contains("Unexpected VB-CABLE installer publisher"), "{err}");
            }
        }
    }
}
