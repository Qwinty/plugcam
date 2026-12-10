//! User-space virtual microphone for Linux audio servers.

use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::audio::AudioBus;

#[path = "vmic_linux/pulse.rs"]
mod pulse;
#[path = "vmic_linux/pw.rs"]
mod pw;

const DEVICE_ID: &str = "plugcam_mic";
const DEVICE_NAME: &str = "Plugcam Microphone";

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
    vec![plugcam_device()]
}

fn plugcam_device() -> MicDevice {
    MicDevice { id: DEVICE_ID.into(), name: DEVICE_NAME.into(), app_name: DEVICE_NAME.into(), kind: CableKind::Plugcam }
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
    source: Source,
}

enum Source {
    PipeWire(pw::Source),
    Pulse(pulse::Source),
}

impl VirtualMic {
    pub fn open(_device_id: Option<&str>, bus: Arc<AudioBus>) -> Result<Self, VmicError> {
        let source = match pw::Source::open(bus.clone()) {
            Ok(source) => Source::PipeWire(source),
            Err(pipewire) => {
                log::debug!("PipeWire microphone unavailable: {pipewire}");
                match pulse::Source::open(bus) {
                    Ok(source) => Source::Pulse(source),
                    Err(pulse) => {
                        return Err(VmicError::Backend(format!("PipeWire: {pipewire}\nPulseAudio: {pulse}")));
                    }
                }
            }
        };
        Ok(Self { device: plugcam_device(), source })
    }

    pub fn device(&self) -> &MicDevice {
        &self.device
    }

    pub fn backend(&self) -> Backend {
        match self.source {
            Source::PipeWire(_) => Backend::PipeWire,
            Source::Pulse(_) => Backend::PulseModule,
        }
    }

    pub fn lost(&self) -> Option<String> {
        match &self.source {
            Source::PipeWire(source) => source.lost(),
            Source::Pulse(source) => source.lost(),
        }
    }

    pub fn latency_ms(&self) -> f32 {
        match &self.source {
            Source::PipeWire(source) => source.latency_ms(),
            Source::Pulse(source) => source.latency_ms(),
        }
    }

    pub fn close(self) {
        drop(self);
    }
}

pub fn install() -> Result<InstallOutcome, String> {
    Ok(InstallOutcome::NotNeeded)
}

pub fn open_sound_settings() -> Result<(), String> {
    let mut errors = Vec::new();
    for (program, args) in [
        ("gnome-control-center", &["sound"][..]),
        ("systemsettings", &["kcm_pulseaudio"][..]),
        ("systemsettings5", &["kcm_pulseaudio"][..]),
        ("pavucontrol", &[][..]),
    ] {
        match Command::new(program)
            .args(args)
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return Ok(());
            }
            Err(error) => errors.push(format!("{program}: {error}")),
        }
    }
    Err(format!("Sound settings unavailable ({})", errors.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_microphone_is_supported_and_exposes_plugcam_device() {
        assert!(supported());
        let devs = devices();
        assert_eq!(devs.len(), 1);
        assert_eq!(devs[0].id, DEVICE_ID);
        assert_eq!(devs[0].name, DEVICE_NAME);
        assert_eq!(devs[0].app_name, DEVICE_NAME);
        assert_eq!(devs[0].kind, CableKind::Plugcam);
        assert_eq!(preferred(&devs), Some(&devs[0]));
        assert_eq!(install(), Ok(InstallOutcome::NotNeeded));
    }
}

#[cfg(test)]
mod live_tests {
    use std::process::Command;
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::audio::RATE;

    pub(super) fn record_tone(bus: Arc<AudioBus>, recorder: &[&str]) {
        let period = Duration::from_millis(20);
        let tone: Vec<u8> = (0..RATE / 50)
            .flat_map(|frame| {
                let phase = std::f32::consts::TAU * frame as f32 * 1000.0 / RATE as f32;
                let sample = (phase.sin() * 8192.0) as i16;
                let [lo, hi] = sample.to_le_bytes();
                [lo, hi, lo, hi]
            })
            .collect();
        let feed = thread::spawn(move || {
            bus.push_stereo_s16(&tone.repeat(3), 0);
            for _ in 0..80 {
                thread::sleep(period);
                bus.push_stereo_s16(&tone, 0);
            }
        });
        let capture = Command::new("timeout").arg("2").args(recorder).output().unwrap();
        feed.join().unwrap();
        assert_eq!(capture.status.code(), Some(124), "{}", String::from_utf8_lossy(&capture.stderr));
        let samples: Vec<_> =
            capture.stdout.as_chunks::<4>().0.iter().map(|&bytes| f32::from_le_bytes(bytes)).collect();
        let crossings: Vec<_> = samples
            .windows(2)
            .enumerate()
            .filter_map(|(i, pair)| (pair[0] <= 0.0 && pair[1] > 0.0).then_some(i))
            .collect();
        let cycles = crossings.windows(2).filter(|pair| (47..=49).contains(&(pair[1] - pair[0]))).count();
        let peak = samples.iter().copied().fold(0.0_f32, f32::max);
        eprintln!("{}: {cycles} cycles near 1 kHz in {} frames, peak {peak:.3}", recorder[0], samples.len());
        assert!(peak > 0.15 && cycles > 600);
    }
}
