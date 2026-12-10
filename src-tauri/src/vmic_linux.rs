//! Platform virtual microphone contract until the native backend is wired.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::audio::AudioBus;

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
    false
}

pub fn devices() -> Vec<MicDevice> {
    Vec::new()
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
    backend: Backend,
}

impl VirtualMic {
    pub fn open(_device_id: Option<&str>, _bus: Arc<AudioBus>) -> Result<Self, VmicError> {
        Err(VmicError::Unsupported("virtual microphone backend unavailable".into()))
    }

    pub fn device(&self) -> &MicDevice {
        &self.device
    }

    pub fn backend(&self) -> Backend {
        self.backend
    }

    pub fn lost(&self) -> Option<String> {
        None
    }

    pub fn latency_ms(&self) -> f32 {
        0.0
    }

    pub fn close(self) {}
}

pub fn install() -> Result<InstallOutcome, String> {
    Ok(InstallOutcome::NotNeeded)
}

pub fn open_sound_settings() -> Result<(), String> {
    Err("sound settings unavailable".into())
}
