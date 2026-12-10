//! Sends phone audio to a selected Windows virtual cable using WASAPI.

#[cfg(target_arch = "x86_64")]
mod vbcable;

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

use serde::{Deserialize, Serialize};
use windows::Win32::Devices::FunctionDiscovery::{PKEY_Device_FriendlyName, PKEY_DeviceInterface_FriendlyName};
use windows::Win32::Foundation::{
    ERROR_DEVICE_NOT_CONNECTED, ERROR_NOT_FOUND, HANDLE, PROPERTYKEY, RPC_E_CHANGED_MODE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_E_DEVICE_IN_USE, AUDCLNT_E_DEVICE_INVALIDATED, AUDCLNT_E_RESOURCES_INVALIDATED,
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
    AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, AudioSessionStateActive, DEVICE_STATE_ACTIVE, EDataFlow, IAudioClient,
    IAudioRenderClient, IAudioSessionControl2, IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, WAVEFORMATEX, eCapture, eRender,
};
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
    STGM_READ,
};
use windows::Win32::System::Threading::{
    CreateEventW, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    SetEvent, WaitForMultipleObjects,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HRESULT, HSTRING, Interface, PCWSTR, PWSTR, w};

use crate::audio::{AudioBus, RATE};
use crate::platform;

const BUFFER_DURATION: i64 = 200_000;
const BUFFER_MS: f32 = BUFFER_DURATION as f32 / 10_000.0;
const CONVERT_PCM: u32 = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
const MONO_FLOAT: WAVEFORMATEX = WAVEFORMATEX {
    wFormatTag: 3, // WAVE_FORMAT_IEEE_FLOAT
    nChannels: 1,
    nSamplesPerSec: RATE,
    nAvgBytesPerSec: RATE * 4,
    nBlockAlign: 4,
    wBitsPerSample: 32,
    cbSize: 0,
};

#[derive(Debug, thiserror::Error)]
pub enum VmicError {
    #[error("virtual microphone device not found")]
    NotFound,
    #[error("virtual microphone is in use by {app}")]
    Busy { app: String },
    #[error("virtual microphone device disconnected")]
    Gone,
    #[error("{0}")]
    Unsupported(String),
    #[error("{0}")]
    Backend(String),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CableKind {
    VbCable,
    Voicemeeter,
    SteamStreaming,
    Other,
    Plugcam,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MicDevice {
    pub id: String,
    pub name: String,
    pub app_name: String,
    pub kind: CableKind,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Backend {
    Wasapi,
    PipeWire,
    PulseModule,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum InstallOutcome {
    Installed,
    RebootRequired,
    Cancelled,
    NotNeeded,
}

pub fn supported() -> bool {
    true
}

pub fn devices() -> Vec<MicDevice> {
    let result = (|| {
        let _com = ComApartment::enter()?;
        discover_cables(&audio_enumerator()?)
    })();
    result.unwrap_or_else(|err| {
        log::warn!("enumerate virtual audio cables: {err}");
        Vec::new()
    })
}

pub fn preferred(devs: &[MicDevice]) -> Option<&MicDevice> {
    devs.iter().min_by_key(|device| match device.kind {
        CableKind::VbCable => 0,
        CableKind::Voicemeeter => 1,
        CableKind::SteamStreaming => 2,
        CableKind::Plugcam => 3,
        CableKind::Other => 4,
    })
}

pub struct VirtualMic {
    device: MicDevice,
    latency_ms: f32,
    lost: Arc<Mutex<Option<String>>>,
    stop: Arc<OwnedHandle>,
    thread: Option<JoinHandle<()>>,
}

impl VirtualMic {
    pub fn open(device_id: Option<&str>, bus: Arc<AudioBus>) -> Result<Self, VmicError> {
        let stop = Arc::new(event(true).map_err(VmicError::from_windows)?);
        let lost = Arc::new(Mutex::new(None));
        let (ready, startup) = mpsc::sync_channel(0);
        let worker_stop = stop.clone();
        let worker_lost = lost.clone();
        let device_id = device_id.map(str::to_owned);
        let thread = thread::Builder::new()
            .name("wasapi-mic".into())
            .spawn(move || {
                let result = (|| {
                    let _com = ComApartment::enter().map_err(VmicError::from_windows)?;
                    let (device, stream) = RenderStream::open(device_id.as_deref())?;
                    let name = device.name.clone();
                    if ready.send(Ok((device, stream.latency_ms))).is_ok()
                        && let Err(err) = stream.render(&worker_stop, &bus)
                    {
                        log::warn!("WASAPI render on {name} stopped: {err}");
                        *worker_lost.lock().unwrap() = Some(name);
                    }
                    Ok(())
                })();
                if let Err(err) = result {
                    let _ = ready.send(Err(err));
                }
            })
            .map_err(|err| VmicError::Backend(format!("start WASAPI thread: {err}")))?;
        let started = startup
            .recv()
            .map_err(|err| VmicError::Backend(format!("WASAPI thread failed to start: {err}")))
            .and_then(|result| result);
        match started {
            Ok((device, latency_ms)) => Ok(Self { device, latency_ms, lost, stop, thread: Some(thread) }),
            Err(err) => {
                let _ = thread.join();
                Err(err)
            }
        }
    }

    pub fn device(&self) -> &MicDevice {
        &self.device
    }

    pub fn backend(&self) -> Backend {
        Backend::Wasapi
    }

    pub fn lost(&self) -> Option<String> {
        self.lost.lock().unwrap().clone()
    }

    pub fn latency_ms(&self) -> f32 {
        self.latency_ms
    }

    pub fn close(self) {}
}

impl Drop for VirtualMic {
    fn drop(&mut self) {
        let _ = unsafe { SetEvent(handle(&self.stop)) };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub fn install() -> Result<InstallOutcome, String> {
    #[cfg(target_arch = "x86_64")]
    {
        vbcable::install()
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        Err("Automatic VB-CABLE installation requires an x64 build. Install it manually from vb-cable.com.".into())
    }
}

pub fn open_sound_settings() -> Result<(), String> {
    let result = unsafe {
        ShellExecuteW(None, w!("open"), w!("ms-settings:sound"), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL)
    };
    if result.0 as isize <= 32 {
        platform::no_window(Command::new("control.exe").raw_arg("mmsys.cpl ,1"))
            .spawn()
            .map_err(|err| format!("open Windows sound settings: {err}"))?;
    }
    Ok(())
}

impl VmicError {
    fn from_windows(err: windows::core::Error) -> Self {
        match err.code() {
            AUDCLNT_E_DEVICE_IN_USE => Self::Busy { app: "another app".into() },
            code if is_device_gone(code) => Self::Gone,
            _ => Self::Backend(err.to_string()),
        }
    }
}

fn is_device_gone(code: HRESULT) -> bool {
    matches!(code, AUDCLNT_E_DEVICE_INVALIDATED | AUDCLNT_E_RESOURCES_INVALIDATED)
        || code == ERROR_DEVICE_NOT_CONNECTED.to_hresult()
}

struct ComApartment(bool);

impl ComApartment {
    fn enter() -> windows::core::Result<Self> {
        let result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        match result {
            RPC_E_CHANGED_MODE => Ok(Self(false)),
            _ => result.ok().map(|()| Self(true)),
        }
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

fn audio_enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER) }
}

fn endpoint_id(endpoint: &IMMDevice) -> windows::core::Result<String> {
    let id = unsafe { endpoint.GetId()? };
    Ok(take_com_string(id))
}

fn take_com_string(value: PWSTR) -> String {
    unsafe {
        let string = String::from_utf16_lossy(value.as_wide());
        CoTaskMemFree(Some(value.0.cast()));
        string
    }
}

struct Endpoint {
    id: String,
    name: String,
    interface: String,
}

fn enumerate_endpoints(enumerator: &IMMDeviceEnumerator, flow: EDataFlow) -> windows::core::Result<Vec<Endpoint>> {
    unsafe {
        let collection = enumerator.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
        Ok((0..collection.GetCount()?)
            .filter_map(|index| {
                let endpoint = collection.Item(index).ok()?;
                let store = endpoint.OpenPropertyStore(STGM_READ).ok()?;
                Some(Endpoint {
                    id: endpoint_id(&endpoint).ok()?,
                    name: endpoint_property(&store, &PKEY_Device_FriendlyName),
                    interface: endpoint_property(&store, &PKEY_DeviceInterface_FriendlyName),
                })
            })
            .collect())
    }
}

fn endpoint_property(store: &IPropertyStore, key: &PROPERTYKEY) -> String {
    unsafe {
        let Ok(mut value) = store.GetValue(key) else {
            return String::new();
        };
        let text = PropVariantToStringAlloc(&value).map(take_com_string).unwrap_or_default();
        let _ = PropVariantClear(&mut value);
        text
    }
}

fn discover_cables(enumerator: &IMMDeviceEnumerator) -> windows::core::Result<Vec<MicDevice>> {
    let renders = enumerate_endpoints(enumerator, eRender)?;
    let captures = enumerate_endpoints(enumerator, eCapture).unwrap_or_else(|err| {
        log::warn!("enumerate virtual cable capture endpoints: {err}");
        Vec::new()
    });
    Ok(renders.into_iter().filter_map(|render| classify_cable(render, &captures)).collect())
}

fn classify_cable(render: Endpoint, captures: &[Endpoint]) -> Option<MicDevice> {
    let name = endpoint_label(&render.name).to_ascii_lowercase();
    let interface = render.interface.to_ascii_lowercase();
    let (kind, fallback, capture_labels): (_, _, &[&str]) = match name.as_str() {
        "cable-a input" => (CableKind::VbCable, "CABLE-A Output", &["cable-a output"]),
        "cable-b input" => (CableKind::VbCable, "CABLE-B Output", &["cable-b output"]),
        "cable-c input" => (CableKind::VbCable, "CABLE-C Output", &["cable-c output"]),
        "cable-d input" => (CableKind::VbCable, "CABLE-D Output", &["cable-d output"]),
        _ if name == "voicemeeter aux input" || interface.contains("voicemeeter aux vaio") => {
            (CableKind::Voicemeeter, "Voicemeeter Output", &["voicemeeter aux output", "voicemeeter out b2"])
        }
        _ if name == "voicemeeter vaio3 input" || interface.contains("voicemeeter vaio3") => {
            (CableKind::Voicemeeter, "Voicemeeter Output", &["voicemeeter vaio3 output", "voicemeeter out b3"])
        }
        "steam streaming speakers" => (CableKind::SteamStreaming, "Steam Streaming Microphone", &[]),
        _ if name.contains("cable input") || interface.contains("vb-audio virtual cable") => {
            (CableKind::VbCable, "CABLE Output", &["cable output"])
        }
        _ if name.contains("voicemeeter input")
            || name.contains("voicemeeter vaio")
            || interface.contains("voicemeeter vaio") =>
        {
            (CableKind::Voicemeeter, "Voicemeeter Output", &["voicemeeter output", "voicemeeter out b1"])
        }
        _ if name.contains("virtual audio cable") || interface.contains("virtual audio cable") => {
            (CableKind::Other, render.name.as_str(), &[name.as_str()])
        }
        _ => return None,
    };
    let paired = captures
        .iter()
        .filter(|capture| capture_labels.iter().any(|label| endpoint_label(&capture.name).eq_ignore_ascii_case(label)))
        .min_by_key(|capture| !capture.interface.eq_ignore_ascii_case(&render.interface))
        .or_else(|| {
            if render.interface.is_empty() || !matches!(kind, CableKind::VbCable | CableKind::Voicemeeter) {
                return None;
            }
            let mut matching =
                captures.iter().filter(|capture| capture.interface.eq_ignore_ascii_case(&render.interface));
            let only = matching.next()?;
            matching.next().is_none().then_some(only)
        });
    let app_name = paired.map_or_else(|| fallback.to_owned(), |capture| capture.name.clone());
    let name = if render.name.is_empty() { render.interface } else { render.name };
    Some(MicDevice { id: render.id, name, app_name, kind })
}

fn endpoint_label(name: &str) -> &str {
    name.split_once(" (").map_or(name, |(label, _)| label)
}

fn active_session_owner(endpoint: &IMMDevice) -> windows::core::Result<Option<String>> {
    unsafe {
        let manager: IAudioSessionManager2 = endpoint.Activate(CLSCTX_INPROC_SERVER, None)?;
        let sessions = manager.GetSessionEnumerator()?;
        for index in 0..sessions.GetCount()? {
            let session = sessions.GetSession(index)?;
            if session.GetState()? == AudioSessionStateActive {
                let pid = session.cast::<IAudioSessionControl2>()?.GetProcessId()?;
                if pid != std::process::id() {
                    return Ok(Some(process_name(pid).unwrap_or_else(|| "another app".into())));
                }
            }
        }
    }
    Ok(None)
}

fn process_name(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let process = OwnedHandle::from_raw_handle(process.0);
        let mut path = vec![0_u16; 32_768];
        let mut len = path.len() as u32;
        QueryFullProcessImageNameW(handle(&process), PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len).ok()?;
        let path = String::from_utf16_lossy(&path[..len as usize]);
        Path::new(&path).file_name().map(|name| name.to_string_lossy().into_owned())
    }
}

fn event(manual_reset: bool) -> windows::core::Result<OwnedHandle> {
    unsafe {
        let event = CreateEventW(None, manual_reset, false, PCWSTR::null())?;
        Ok(OwnedHandle::from_raw_handle(event.0))
    }
}

fn handle(owned: &OwnedHandle) -> HANDLE {
    HANDLE(owned.as_raw_handle())
}

struct RenderStream {
    render: IAudioRenderClient,
    client: IAudioClient,
    ready: OwnedHandle,
    frames: u32,
    latency_ms: f32,
}

impl RenderStream {
    fn open(device_id: Option<&str>) -> Result<(MicDevice, Self), VmicError> {
        let enumerator = audio_enumerator().map_err(VmicError::from_windows)?;
        let devices = discover_cables(&enumerator).map_err(VmicError::from_windows)?;
        let device = match device_id {
            Some(id) => devices.iter().find(|device| device.id == id),
            None => preferred(&devices),
        }
        .ok_or(VmicError::NotFound)?;
        let endpoint = unsafe { enumerator.GetDevice(&HSTRING::from(&device.id)) }.map_err(endpoint_open_error)?;
        if unsafe { endpoint.GetState() }.map_err(endpoint_open_error)? != DEVICE_STATE_ACTIVE {
            return Err(VmicError::NotFound);
        }
        if let Some(app) = active_session_owner(&endpoint).map_err(VmicError::from_windows)? {
            return Err(VmicError::Busy { app });
        }
        let stream = Self::start(&endpoint).map_err(VmicError::from_windows)?;
        Ok((device.clone(), stream))
    }

    fn start(endpoint: &IMMDevice) -> windows::core::Result<Self> {
        let ready = event(false)?;
        unsafe {
            let client: IAudioClient = endpoint.Activate(CLSCTX_INPROC_SERVER, None)?;
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_EVENTCALLBACK | CONVERT_PCM,
                BUFFER_DURATION,
                0,
                &MONO_FLOAT,
                None,
            )?;
            client.SetEventHandle(handle(&ready))?;
            let frames = client.GetBufferSize()?;
            let latency_ms = client.GetStreamLatency().map_or(BUFFER_MS, |units| units as f32 / 10_000.0);
            let render: IAudioRenderClient = client.GetService()?;
            render.GetBuffer(frames)?;
            render.ReleaseBuffer(frames, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)?;
            client.Start()?;
            Ok(Self { render, client, ready, frames, latency_ms })
        }
    }

    fn render(&self, stop: &OwnedHandle, bus: &AudioBus) -> windows::core::Result<()> {
        let events = [handle(stop), handle(&self.ready)];
        loop {
            unsafe {
                // Invalidation can stop the audio engine from signaling the buffer event.
                let wait = WaitForMultipleObjects(&events, false, 500);
                match wait {
                    WAIT_OBJECT_0 => return Ok(()),
                    WAIT_TIMEOUT => {
                        self.client.GetCurrentPadding()?;
                        continue;
                    }
                    _ if wait.0 == WAIT_OBJECT_0.0 + 1 => {}
                    _ => return Err(windows::core::Error::from_thread()),
                }
                let padding = self.client.GetCurrentPadding()?;
                let available = self.frames - padding;
                if available != 0 {
                    let samples = self.render.GetBuffer(available)?.cast::<f32>();
                    // WASAPI may return uninitialized memory. Initialize it before borrowing a Rust slice.
                    samples.write_bytes(0, available as usize);
                    bus.pull_mono_f32(
                        std::slice::from_raw_parts_mut(samples, available as usize),
                        padding,
                        self.latency_ms,
                    );
                    self.render.ReleaseBuffer(available, 0)?;
                }
            }
        }
    }
}

fn endpoint_open_error(err: windows::core::Error) -> VmicError {
    if err.code() == ERROR_NOT_FOUND.to_hresult() || is_device_gone(err.code()) {
        VmicError::NotFound
    } else {
        VmicError::from_windows(err)
    }
}

impl Drop for RenderStream {
    fn drop(&mut self) {
        let _ = unsafe { self.client.Stop() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::MeterSlot;
    use std::f32::consts::TAU;
    use std::ptr::null_mut;
    use std::time::{Duration, Instant};
    use windows::Win32::Media::Audio::IAudioCaptureClient;

    #[test]
    fn no_default_endpoint_fallback_in_vmic_rs() {
        assert!(!include_str!("vmic.rs").contains(concat!("GetDefault", "AudioEndpoint")));
    }

    #[test]
    fn cable_classification_and_pairing() {
        let captures = [
            endpoint("CABLE Output (VB-Audio Virtual Cable)", "VB-Audio Virtual Cable"),
            endpoint("Voicemeeter Out B1 (VB-Audio Voicemeeter VAIO)", "VB-Audio Voicemeeter VAIO"),
            endpoint("Voicemeeter Aux Output (VB-Audio Voicemeeter AUX VAIO)", "VB-Audio Voicemeeter AUX VAIO"),
        ];
        let cases = [
            (
                "CABLE Input (VB-Audio Virtual Cable)",
                "VB-Audio Virtual Cable",
                CableKind::VbCable,
                captures[0].name.as_str(),
            ),
            ("Renamed", "VB-Audio Virtual Cable", CableKind::VbCable, captures[0].name.as_str()),
            ("CABLE Input", "", CableKind::VbCable, captures[0].name.as_str()),
            ("Voicemeeter Input", "", CableKind::Voicemeeter, captures[1].name.as_str()),
            ("Voicemeeter AUX Input", "", CableKind::Voicemeeter, captures[2].name.as_str()),
            ("Steam Streaming Speakers", "", CableKind::SteamStreaming, "Steam Streaming Microphone"),
            ("Line 1 (Virtual Audio Cable)", "Virtual Audio Cable", CableKind::Other, "Line 1 (Virtual Audio Cable)"),
        ];
        for (name, interface, kind, app_name) in cases {
            let device = classify_cable(endpoint(name, interface), &captures).unwrap();
            assert_eq!(device.kind, kind, "{name}");
            assert_eq!(device.app_name, app_name, "{name}");
        }
        let unpaired = classify_cable(endpoint("CABLE Input", ""), &[]).unwrap();
        assert_eq!(unpaired.app_name, "CABLE Output");
        assert!(
            classify_cable(
                endpoint("Speakers (Realtek High Definition Audio)", "Realtek High Definition Audio"),
                &captures
            )
            .is_none()
        );
    }

    fn endpoint(name: &str, interface: &str) -> Endpoint {
        Endpoint { id: name.into(), name: name.into(), interface: interface.into() }
    }

    #[test]
    fn open_missing_device_returns_not_found() {
        let bus = AudioBus::new(MeterSlot::new());
        assert!(matches!(VirtualMic::open(Some("nonexistent-plugcam-device-id"), bus), Err(VmicError::NotFound)));
    }

    #[test]
    #[ignore = "requires an installed, unused VB-CABLE"]
    fn vbcable_capture_receives_rendered_tone() {
        let _com = ComApartment::enter().unwrap();
        let enumerator = audio_enumerator().unwrap();
        let cable = discover_cables(&enumerator)
            .unwrap()
            .into_iter()
            .find(|device| device.kind == CableKind::VbCable)
            .expect("install VB-CABLE before running this test");
        let capture = enumerate_endpoints(&enumerator, eCapture)
            .unwrap()
            .into_iter()
            .find(|capture| capture.name == cable.app_name)
            .expect("enable VB-CABLE's capture endpoint");
        let endpoint = unsafe { enumerator.GetDevice(&HSTRING::from(capture.id)) }.unwrap();
        let client: IAudioClient = unsafe { endpoint.Activate(CLSCTX_INPROC_SERVER, None) }.unwrap();
        unsafe { client.Initialize(AUDCLNT_SHAREMODE_SHARED, CONVERT_PCM, BUFFER_DURATION, 0, &MONO_FLOAT, None) }
            .unwrap();
        let capture: IAudioCaptureClient = unsafe { client.GetService() }.unwrap();
        unsafe { client.Start() }.unwrap();

        let bus = AudioBus::new(MeterSlot::new());
        let mic = VirtualMic::open(Some(&cable.id), bus.clone()).unwrap();
        let pcm: Vec<u8> = (0..480)
            .flat_map(|frame| {
                let sample = ((frame as f32 * TAU / 48.0).sin() * 12_000.0) as i16;
                [sample, sample].into_iter().flat_map(i16::to_le_bytes)
            })
            .collect();
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut heard = false;
        while !heard && Instant::now() < deadline {
            bus.push_stereo_s16(&pcm, 0);
            thread::sleep(Duration::from_millis(10));
            unsafe {
                while capture.GetNextPacketSize().unwrap() != 0 {
                    let (mut data, mut frames, mut flags) = (null_mut(), 0, 0);
                    capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None).unwrap();
                    if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 && frames >= 48 {
                        let samples = std::slice::from_raw_parts(data.cast::<f32>(), frames as usize);
                        let (in_phase, quadrature) =
                            samples.iter().enumerate().fold((0.0, 0.0), |(i, q), (frame, sample)| {
                                let (sin, cos) = (frame as f32 * TAU / 48.0).sin_cos();
                                (i + sin * sample, q + cos * sample)
                            });
                        heard |= in_phase.hypot(quadrature) / frames as f32 > 0.03;
                    }
                    capture.ReleaseBuffer(frames).unwrap();
                }
            }
        }
        mic.close();
        unsafe { client.Stop() }.unwrap();
        assert!(heard, "1 kHz tone did not reach {}", cable.app_name);
    }
}
