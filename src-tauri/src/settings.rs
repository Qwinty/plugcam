//! User settings, stored as JSON in the app's config folder. Missing or unknown fields fall
//! back to defaults, so older and newer files both load.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::frame::{ColorAdjust, ColorOverride, Crop, MatrixMode, RangeMode, shown_picture};
use crate::pipeline::BufferLevel;
use crate::scrcpy::protocol::Codec;
use crate::scrcpy::server::{CameraParams, Facing, MicSource};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OutputAspect {
    #[serde(rename = "16:9")]
    Wide,
    #[serde(rename = "4:3")]
    Standard,
    #[serde(rename = "1:1")]
    Square,
    #[serde(rename = "9:16")]
    Portrait,
}

pub const OUTPUT_ASPECTS: [OutputAspect; 4] = [
    OutputAspect::Wide,
    OutputAspect::Standard,
    OutputAspect::Square,
    OutputAspect::Portrait,
];
pub const TIERS: [u32; 4] = [720, 1080, 1440, 2160];

impl OutputAspect {
    pub fn vcam_size(self, tier: u32) -> (u32, u32) {
        match self {
            Self::Portrait => (tier, tier * 16 / 9),
            Self::Square => (tier, tier),
            _ => self.capture_size(tier),
        }
    }

    pub fn capture_size(self, tier: u32) -> (u32, u32) {
        match self {
            Self::Wide | Self::Portrait => (tier * 16 / 9, tier),
            Self::Standard | Self::Square => (tier * 4 / 3, tier),
        }
    }
}

pub fn output_of(size: (u32, u32)) -> Option<(u32, OutputAspect)> {
    TIERS
        .into_iter()
        .flat_map(|tier| OUTPUT_ASPECTS.map(|aspect| (tier, aspect)))
        .find(|&(tier, aspect)| aspect.vcam_size(tier) == size)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CropAspect {
    Frame,
    Free,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub onboarding_done: bool,
    /// `back` or `front`.
    pub facing: String,
    /// A specific lens; `None` = the phone's default camera for `facing`.
    pub camera_id: Option<String>,
    /// 30 or 60; a lens that cannot do 60 runs at 30 (see `cameras::capture_mode`).
    pub fps: u32,
    /// Let 60 fps come from a high-speed session on phones without a regular 60: smoother
    /// but with worse colors and noise, so off unless the user turns it on.
    pub allow_high_speed: bool,
    /// Presets of 0.1.x (`economy`, `standard`, `smooth`), read once and turned into the
    /// fields above by `sanitized`.
    #[serde(skip_serializing)]
    pub quality: Option<String>,
    pub mirror: bool,
    /// Clockwise degrees of the picture: 0, 90, 180 or 270.
    pub rotation: u16,
    /// Picture adjustments made on the PC.
    pub color: ColorAdjust,
    /// Percent cut off each side of the picture as shown (like OBS's crop filter).
    pub crop: Crop,
    #[serde(default, deserialize_with = "lenient_crop_aspect")]
    pub crop_aspect: Option<CropAspect>,
    /// How to read the phone's YUV values; `auto` trusts the decoder's report.
    pub color_range: RangeMode,
    /// Which YUV→RGB matrix to use; `auto` trusts the decoder's report.
    pub color_matrix: MatrixMode,
    /// `None` = automatic, by resolution and fps.
    pub bitrate_mbps: Option<u32>,
    /// The codec the phone's encoder uses: `h264` (default) or `h265`.
    pub codec: Codec,
    /// How much jitter to absorb before skipping or dropping: `low`, `standard` or `smooth`.
    pub buffer: BufferLevel,
    /// The resolution picked in the window: the virtual camera's size, and the size the phone
    /// captures in when its lens offers it.
    pub vcam_width: u32,
    pub vcam_height: u32,
    pub launch_at_login: bool,
    pub close_to_tray: bool,
    pub auto_start_camera: bool,
    #[serde(default)]
    pub mic_enabled: bool,
    #[serde(default)]
    pub mic_device: Option<String>,
    #[serde(default = "default_mic_gain")]
    pub mic_gain: u16,
    #[serde(default)]
    pub mic_source: MicSource,
    /// UI language code (see `app::i18n`); `None` = same as Windows.
    pub language: Option<String>,
    /// Lenses that sent no picture, by phone model; hidden from the lens picker.
    pub broken_cameras: BTreeMap<String, Vec<String>>,
    /// Look for a new version at start and once a day.
    pub check_updates: bool,
    /// The version whose "What's new" was last shown; `None` on a fresh install.
    pub last_seen_version: Option<String>,
    /// The phone picked in the app: a USB phone's serial, or a Wi-Fi phone's id (see
    /// `WifiPhone::id`), which stays the same when its address changes. Only this phone is used;
    /// another one is never taken while it is away. `None` = the first ready one, USB first.
    pub phone: Option<String>,
    /// Human name of the picked phone (e.g. `OnePlus PHK110`), shown while it is away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_name: Option<String>,
    /// Hardware serial (`ro.serialno`) of a picked plain-TCP (`ip:5555`) phone, so another handset
    /// later reusing the same DHCP IP cannot hijack the pick across disconnects or restarts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_hw: Option<String>,
    /// Phones used over Wi-Fi, connected again whenever they are on the network.
    #[serde(deserialize_with = "skip_bad_entries")]
    pub wifi_phones: Vec<WifiPhone>,
    /// Ids of Wi-Fi phones the user forgot. They stay paired, so adb may connect them by
    /// itself; the app then leaves them alone until they are picked or added again.
    #[serde(deserialize_with = "skip_bad_entries")]
    pub forgotten_wifi: Vec<String>,
    /// Write a detailed log to a file for bug reports (see `crate::diag`).
    pub detailed_log: bool,
    /// Show the console window with the live log. Hidden by default so the app starts quiet.
    pub show_console: bool,
}

fn default_mic_gain() -> u16 {
    100
}

fn lenient_crop_aspect<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<CropAspect>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).ok())
}

/// A list where entries that do not parse are dropped, rather than the whole settings file.
fn skip_bad_entries<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let items = match value {
        serde_json::Value::Array(items) => items,
        _ => Vec::new(),
    };
    Ok(items.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect())
}

/// A phone remembered for Wi-Fi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiPhone {
    /// Its mDNS name (`adb-<serial>-<id>`) when paired, which survives new addresses; `ip:port`
    /// when it was switched over from the cable.
    pub id: String,
    /// Human name, e.g. `OnePlus PHK110`, once known.
    pub name: Option<String>,
    /// USB serial of this phone when known (e.g. from "From cable"), so plugging the same phone
    /// back in by USB still matches it after its temporary Wi-Fi address goes away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usb_serial: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            onboarding_done: false,
            facing: "back".into(),
            camera_id: None,
            fps: 30,
            allow_high_speed: false,
            quality: None,
            mirror: false,
            rotation: 0,
            color: ColorAdjust::default(),
            crop: Crop::default(),
            crop_aspect: Some(CropAspect::Frame),
            color_range: RangeMode::default(),
            color_matrix: MatrixMode::default(),
            bitrate_mbps: None,
            codec: Codec::default(),
            buffer: BufferLevel::default(),
            vcam_width: 1920,
            vcam_height: 1080,
            launch_at_login: false,
            close_to_tray: true,
            auto_start_camera: false,
            mic_enabled: false,
            mic_device: None,
            mic_gain: default_mic_gain(),
            mic_source: MicSource::Auto,
            language: None,
            broken_cameras: BTreeMap::new(),
            check_updates: true,
            last_seen_version: None,
            phone: None,
            phone_name: None,
            phone_hw: None,
            wifi_phones: Vec::new(),
            forgotten_wifi: Vec::new(),
            detailed_log: false,
            show_console: false,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str::<Settings>(&text)
                .map(Settings::sanitized)
                .unwrap_or_else(|e| {
                    log::warn!("{}: {e}; using defaults", path.display());
                    Settings::default()
                }),
            Err(_) => Settings::default(),
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Write then rename, so a crash never leaves half a file.
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self).expect("settings serialize"))?;
        std::fs::rename(tmp, path)
    }

    /// Replaces out-of-range values with defaults.
    pub fn sanitized(mut self) -> Self {
        let d = Settings::default();
        if !matches!(self.facing.as_str(), "back" | "front") {
            self.facing = d.facing;
        }
        match self.quality.take().as_deref() {
            Some("smooth") => self.fps = 60,
            // Saver captured 720p; the camera size stays if it was changed from the default.
            Some("economy") if (self.vcam_width, self.vcam_height) == (d.vcam_width, d.vcam_height) => {
                (self.vcam_width, self.vcam_height) = (1280, 720)
            }
            _ => {}
        }
        if !matches!(self.fps, 30 | 60) {
            self.fps = d.fps;
        }
        if !matches!(self.rotation, 0 | 90 | 180 | 270) {
            self.rotation = 0;
        }
        if output_of((self.vcam_width, self.vcam_height)).is_none() {
            (self.vcam_width, self.vcam_height) = (d.vcam_width, d.vcam_height);
        }
        self.bitrate_mbps = self.bitrate_mbps.map(|b| b.clamp(4, 40));
        self.mic_gain = self.mic_gain.min(200);
        self.color = self.color.clamped();
        self.crop = self.crop.clamped();
        if self.crop_aspect.is_none() {
            self.crop_aspect = Some(if self.crop.is_none() { CropAspect::Frame } else { CropAspect::Free });
        }
        if self.language.as_deref().is_some_and(|l| !crate::app::i18n::SUPPORTED_LANGUAGES.contains(&l)) {
            self.language = None;
        }
        if self.phone.as_deref().is_some_and(str::is_empty) {
            self.phone = None;
        }
        if self.phone.is_none() {
            self.phone_name = None;
            self.phone_hw = None;
        } else if self.phone.as_deref().is_some_and(|p| !crate::wifi::is_plain(p)) {
            self.phone_hw = None;
        }
        if self.phone_hw.as_deref().is_some_and(str::is_empty) {
            self.phone_hw = None;
        }
        let mut seen = std::collections::HashSet::new();
        self.wifi_phones.retain(|p| !p.id.is_empty() && seen.insert(p.id.clone()));
        let mut seen = std::collections::HashSet::new();
        self.forgotten_wifi.retain(|id| !id.is_empty() && seen.insert(id.clone()));
        self
    }

    /// Drops a Wi-Fi phone and remembers not to use it.
    pub fn forget_wifi_phone(&mut self, id: &str) {
        self.wifi_phones.retain(|p| p.id != id);
        if !self.forgotten_wifi.iter().any(|i| i == id) {
            self.forgotten_wifi.push(id.to_string());
        }
    }

    /// Adds a Wi-Fi phone, or refreshes its name / USB serial if known.
    pub fn remember_wifi_phone(&mut self, id: &str, name: Option<String>, usb_serial: Option<String>) {
        self.forgotten_wifi.retain(|i| i != id);
        match self.wifi_phones.iter_mut().find(|p| p.id == id) {
            Some(p) => {
                p.name = name.or(p.name.take());
                p.usb_serial = usb_serial.or(p.usb_serial.take());
            }
            None => self.wifi_phones.push(WifiPhone { id: id.to_string(), name, usb_serial }),
        }
    }

    pub fn tier(&self) -> u32 {
        output_of((self.vcam_width, self.vcam_height)).map_or(1080, |(tier, _)| tier)
    }

    pub fn output_aspect(&self) -> OutputAspect {
        output_of((self.vcam_width, self.vcam_height)).map_or(OutputAspect::Wide, |(_, aspect)| aspect)
    }

    pub fn capture_target(&self) -> (u32, u32) {
        self.output_aspect().capture_size(self.tier())
    }

    pub fn crop_aspect(&self) -> CropAspect {
        self.crop_aspect.unwrap_or(CropAspect::Frame)
    }

    /// Bit rate for the phone's encoder: the user's choice, or one that suits the resolution
    /// and frame rate (a third more for 60 fps).
    pub fn bitrate(&self) -> u32 {
        let auto = || {
            let mbps = match self.tier() {
                720 => 6,
                1080 => 12,
                1440 => 20,
                _ => 32,
            };
            if self.fps >= 60 { mbps * 4 / 3 } else { mbps }
        };
        self.bitrate_mbps.unwrap_or_else(auto) * 1_000_000
    }

    /// The user's color interpretation choices, for the frame converter.
    pub fn color_override(&self) -> ColorOverride {
        ColorOverride { range: self.color_range, matrix: self.color_matrix }
    }

    /// Server parameters without the capture mode (size, fps), which depends on the camera.
    pub fn camera_params(&self) -> CameraParams {
        CameraParams {
            camera_id: self.camera_id.clone(),
            facing: Some(if self.facing == "front" { Facing::Front } else { Facing::Back }),
            size: None,
            fps: 30,
            high_speed: false,
            bit_rate: Some(self.bitrate()),
            orientation: 0, // rotation is done on the PC, see `PipelineConfig::rotation`
            torch: false,
            zoom: None,
            key_frame_interval: None,
            codec: self.codec,
        }
    }

    pub fn is_broken(&self, model: &str, camera_id: &str) -> bool {
        self.broken_cameras.get(model).is_some_and(|ids| ids.iter().any(|i| i == camera_id))
    }

    pub fn mark_broken(&mut self, model: &str, camera_id: &str) {
        let ids = self.broken_cameras.entry(model.to_string()).or_default();
        if !ids.iter().any(|i| i == camera_id) {
            ids.push(camera_id.to_string());
        }
    }

    /// Shows this phone's hidden lenses again; false if none were hidden.
    pub fn clear_broken(&mut self, model: &str) -> bool {
        self.broken_cameras.remove(model).is_some()
    }
}

/// Keeps an existing crop on the same part of the picture as the view changes.
pub fn follow_crop(old: &Settings, new: &mut Settings, explicit_crop: bool, picture: (u32, u32)) {
    if explicit_crop {
        return;
    }
    let rotated = old.rotation != new.rotation;
    if (rotated || old.mirror != new.mirror) && !old.crop.is_none() {
        new.crop = Crop::from_source(old.crop.in_source(old.rotation, old.mirror), new.rotation, new.mirror);
    }
    let quarter_turn = rotated && !(old.rotation + new.rotation).is_multiple_of(180);
    if new.crop_aspect() == CropAspect::Frame
        && !new.crop.is_none()
        && (old.output_aspect() != new.output_aspect() || quarter_turn)
    {
        new.crop = new.crop.fit_to_aspect(shown_picture(picture, new.rotation), (new.vcam_width, new.vcam_height));
    }
}

/// `%APPDATA%\Plugcam\settings.json` on Windows, `$XDG_CONFIG_HOME/plugcam/settings.json`
/// (`~/.config/plugcam/...`) on Linux, unless the app passes its own folder.
pub fn default_path() -> PathBuf {
    #[cfg(windows)]
    {
        let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        base.join("Plugcam").join("settings.json")
    }
    #[cfg(not(windows))]
    linux_path(std::env::var_os("XDG_CONFIG_HOME"), std::env::var_os("HOME"))
}

/// A relative `XDG_CONFIG_HOME` is ignored, as the spec says.
#[cfg(not(windows))]
fn linux_path(config_home: Option<std::ffi::OsString>, home: Option<std::ffi::OsString>) -> PathBuf {
    let base = config_home
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home.filter(|h| !h.is_empty()).map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("plugcam").join("settings.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_settings_default_to_the_mic_off_with_unity_gain() {
        let settings = serde_json::from_str::<Settings>(r#"{"fps":60,"facing":"front"}"#).unwrap().sanitized();
        assert_eq!(settings.fps, 60);
        assert_eq!(settings.facing, "front");
        assert!(!settings.mic_enabled);
        assert_eq!(settings.mic_device, None);
        assert_eq!(settings.mic_gain, 100);
        assert_eq!(settings.mic_source, MicSource::Auto);
    }

    #[test]
    fn microphone_settings_clamp_gain_and_round_trip_sources() {
        let settings = serde_json::from_str::<Settings>(r#"{"micGain":500}"#).unwrap().sanitized();
        assert_eq!(settings.mic_gain, 200);
        for mic_source in [MicSource::Auto, MicSource::Mic, MicSource::VoiceRecognition, MicSource::Unprocessed] {
            let settings = Settings { mic_enabled: true, mic_device: Some("cable".into()), mic_gain: 135, mic_source, ..Settings::default() };
            let bytes = serde_json::to_vec(&settings).unwrap();
            assert_eq!(serde_json::from_slice::<Settings>(&bytes).unwrap().sanitized(), settings);
        }
    }

    #[test]
    fn output_sizes_round_trip_through_tier_and_aspect() {
        let sizes = [
            [(1280, 720), (960, 720), (720, 720), (720, 1280)],
            [(1920, 1080), (1440, 1080), (1080, 1080), (1080, 1920)],
            [(2560, 1440), (1920, 1440), (1440, 1440), (1440, 2560)],
            [(3840, 2160), (2880, 2160), (2160, 2160), (2160, 3840)],
        ];
        for (tier, row) in TIERS.into_iter().zip(sizes) {
            for (aspect, size) in OUTPUT_ASPECTS.into_iter().zip(row) {
                assert_eq!(aspect.vcam_size(tier), size);
                assert_eq!(output_of(size), Some((tier, aspect)));
                let settings = Settings { vcam_width: size.0, vcam_height: size.1, ..Settings::default() }.sanitized();
                assert_eq!((settings.tier(), settings.output_aspect()), (tier, aspect));
                let target = match aspect {
                    OutputAspect::Wide | OutputAspect::Portrait => row[0],
                    OutputAspect::Standard | OutputAspect::Square => row[1],
                };
                assert_eq!(settings.capture_target(), target);
            }
        }
        for size in [1000, 1920] {
            assert_eq!(output_of((size, size)), None);
            let settings = Settings { vcam_width: size, vcam_height: size, ..Settings::default() }.sanitized();
            assert_eq!((settings.vcam_width, settings.vcam_height), (1920, 1080));
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn linux_settings_follow_xdg_config_home() {
        use std::ffi::OsString;
        let os = |s: &str| Some(OsString::from(s));
        assert_eq!(linux_path(os("/cfg"), os("/home/ann")), PathBuf::from("/cfg/plugcam/settings.json"));
        assert_eq!(linux_path(None, os("/home/ann")), PathBuf::from("/home/ann/.config/plugcam/settings.json"));
        assert_eq!(linux_path(os(""), os("/home/ann")), PathBuf::from("/home/ann/.config/plugcam/settings.json"));
        assert_eq!(linux_path(os("cfg"), os("/home/ann")), PathBuf::from("/home/ann/.config/plugcam/settings.json"));
        assert_eq!(linux_path(None, None), PathBuf::from("./plugcam/settings.json"));
    }

    #[test]
    fn roundtrip_and_partial_files() {
        let dir = std::env::temp_dir().join(format!("plugcam-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        let crop = crate::frame::Crop::percent(12.25, 0.0, 5.0, 30.0);
        let mut s = Settings {
            mirror: true,
            fps: 60,
            allow_high_speed: true,
            crop,
            crop_aspect: Some(CropAspect::Frame),
            show_console: true,
            ..Settings::default()
        };
        s.mark_broken("PHK110", "4");
        s.save(&path).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["cropAspect"], "frame");
        assert_eq!(Settings::load(&path), s);
        assert!(Settings::load(&path).is_broken("PHK110", "4"));
        assert!(s.clear_broken("PHK110") && !s.is_broken("PHK110", "4"));
        assert!(!s.clear_broken("PHK110"));

        std::fs::write(&path, r#"{"mirror": true, "rotation": 45, "vcamWidth": 1000, "futureField": 1}"#).unwrap();
        let s = Settings::load(&path);
        assert!(s.mirror);
        assert_eq!(s.rotation, 0);
        assert_eq!((s.vcam_width, s.vcam_height), (1920, 1080));
        assert_eq!(s.crop, crate::frame::Crop::default());
        assert!(!s.show_console, "a settings file without the field starts with the window hidden");

        // Crop comes back clamped: opposite sides keep a tenth of the picture.
        std::fs::write(&path, r#"{"crop": {"left": 70, "right": 50, "top": 3}}"#).unwrap();
        assert_eq!(Settings::load(&path).crop, crate::frame::Crop::percent(70.0, 20.0, 3.0, 0.0));

        for (json, aspect, crop, mirror) in [
            (r#"{"crop":{"left":10}}"#, CropAspect::Free, Crop::percent(10.0, 0.0, 0.0, 0.0), false),
            ("{}", CropAspect::Frame, Crop::default(), false),
            (r#"{"cropAspect":"free"}"#, CropAspect::Free, Crop::default(), false),
            (r#"{"cropAspect":"bogus","mirror":true}"#, CropAspect::Frame, Crop::default(), true),
            (r#"{"cropAspect":null,"crop":{"left":10}}"#, CropAspect::Free, Crop::percent(10.0, 0.0, 0.0, 0.0), false),
            (r#"{"cropAspect":[],"mirror":true,"crop":{"left":10}}"#, CropAspect::Free, Crop::percent(10.0, 0.0, 0.0, 0.0), true),
        ] {
            std::fs::write(&path, json).unwrap();
            let s = Settings::load(&path);
            assert_eq!((s.crop_aspect, s.crop, s.mirror), (Some(aspect), crop, mirror), "{json}");
        }

        std::fs::write(&path, r#"{"wifiPhones": [{"id": "a"}, {"id": "a", "name": "x"}, {"id": ""}]}"#).unwrap();
        assert_eq!(Settings::load(&path).wifi_phones, [WifiPhone { id: "a".into(), name: None, usb_serial: None }]);

        // A bad entry costs only itself.
        std::fs::write(
            &path,
            r#"{"mirror": true, "wifiPhones": [{"name": "no id"}, "text", {"id": 5}, {"id": "b", "name": 7}, {"id": "c"}]}"#,
        )
        .unwrap();
        let s = Settings::load(&path);
        assert!(s.mirror);
        assert_eq!(s.wifi_phones, [WifiPhone { id: "c".into(), name: None, usb_serial: None }]);
        std::fs::write(&path, r#"{"mirror": true, "wifiPhones": {"id": "c"}}"#).unwrap();
        let s = Settings::load(&path);
        assert!(s.mirror && s.wifi_phones.is_empty());

        std::fs::write(&path, "not json").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn remembers_wifi_phones_once() {
        let mut s = Settings::default();
        s.remember_wifi_phone("adb-1-x", None, None);
        s.remember_wifi_phone("adb-1-x", Some("Pixel 8".into()), None);
        s.remember_wifi_phone("adb-1-x", None, None);
        s.remember_wifi_phone("10.0.0.2:5555", None, Some("usb1".into()));
        assert_eq!(s.wifi_phones.len(), 2);
        assert_eq!(s.wifi_phones[0].name.as_deref(), Some("Pixel 8"));
        assert_eq!(s.wifi_phones[1].usb_serial.as_deref(), Some("usb1"));
    }

    #[test]
    fn forgotten_wifi_phones() {
        let mut s = Settings::default();
        s.remember_wifi_phone("adb-1-x", None, None);
        s.forget_wifi_phone("adb-1-x");
        s.forget_wifi_phone("adb-1-x");
        assert!(s.wifi_phones.is_empty());
        assert_eq!(s.forgotten_wifi, ["adb-1-x"]);
        s.remember_wifi_phone("adb-1-x", None, None);
        assert!(s.forgotten_wifi.is_empty());

        let s: Settings =
            serde_json::from_str(r#"{"forgottenWifi": ["adb-1-x", 5, "", "adb-1-x", "10.0.0.2:5555"]}"#).unwrap();
        assert_eq!(s.sanitized().forgotten_wifi, ["adb-1-x", "10.0.0.2:5555"]);
        let s: Settings = serde_json::from_str(r#"{"mirror": true, "forgottenWifi": "adb-1-x"}"#).unwrap();
        assert!(s.mirror && s.forgotten_wifi.is_empty());
    }

    #[test]
    fn codec_settings() {
        let dir = std::env::temp_dir().join(format!("plugcam-codec-{}", std::process::id()));
        let path = dir.join("settings.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, r#"{"codec": "h265"}"#).unwrap();
        let s = Settings::load(&path);
        assert_eq!(s.codec, Codec::H265);
        let p = s.camera_params();
        assert_eq!(p.codec, Codec::H265);
        // An unknown codec falls back to H.264 instead of losing the settings file.
        std::fs::write(&path, r#"{"codec": "vp9"}"#).unwrap();
        assert_eq!(Settings::load(&path).codec, Codec::H264);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn buffer_level_round_trips_and_stays_lenient() {
        use std::time::Duration;
        let dir = std::env::temp_dir().join(format!("plugcam-buffer-{}", std::process::id()));
        let path = dir.join("settings.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, r#"{"buffer": "smooth"}"#).unwrap();
        let s = Settings::load(&path);
        assert_eq!(s.buffer, BufferLevel::Smooth);
        assert_eq!(s.buffer.video_max_lag(), Duration::from_secs(1));
        std::fs::write(&path, r#"{"buffer": "huge"}"#).unwrap();
        assert_eq!(Settings::load(&path).buffer, BufferLevel::Standard);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn color_range_choice_controls_expansion_end_to_end() {
        use crate::frame::{ColorInfo, FrameConverter, Nv12Frame};
        // Solid limited-range white (Y=235): only expanding turns it into full white.
        let y = vec![235u8; 32];
        let uv = vec![128u8; 16];
        let frame = ColorInfo { full_range: false, bt709: true };
        let f = Nv12Frame { width: 8, height: 4, y: &y, y_stride: 8, uv: &uv, uv_stride: 8, color: frame, prescaled: false };
        let pick = |json: &str| serde_json::from_str::<Settings>(json).unwrap().color_override();
        let mut conv = FrameConverter::new(8, 4);

        // The same JSON the window sends: "limited" declares 16-235 content and must expand it.
        conv.set_color_override(pick(r#"{"colorRange": "limited"}"#));
        let expanded = conv.convert(&f).unwrap().to_vec();
        assert!(expanded[0] >= 250, "16-235 content read as 16-235 expands to white, got {}", expanded[0]);

        // "full" declares 0-255 content: 235 stays well below white.
        conv.set_color_override(pick(r#"{"colorRange": "full"}"#));
        let kept = conv.convert(&f).unwrap().to_vec();
        assert!(kept[0] <= 240, "16-235 content read as 0-255 stays gray, got {}", kept[0]);

        // The two choices must differ on the same input.
        assert_ne!(expanded[0], kept[0]);
    }

    #[test]
    fn color_range_and_matrix_round_trip_and_stay_lenient() {
        let dir = std::env::temp_dir().join(format!("plugcam-colorinfo-{}", std::process::id()));
        let path = dir.join("settings.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, r#"{"colorRange": "limited", "colorMatrix": "bt709"}"#).unwrap();
        let s = Settings::load(&path);
        assert_eq!(s.color_range, RangeMode::Limited);
        assert_eq!(s.color_matrix, MatrixMode::Bt709);
        assert_eq!(s.color_override(), ColorOverride { range: RangeMode::Limited, matrix: MatrixMode::Bt709 });
        std::fs::write(&path, r#"{"colorRange": "wide", "colorMatrix": 5}"#).unwrap();
        let s = Settings::load(&path);
        assert_eq!((s.color_range, s.color_matrix), (RangeMode::Auto, MatrixMode::Auto));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn bitrate_follows_resolution_and_fps_unless_set() {
        let mut s = Settings::default();
        assert_eq!(s.bitrate(), 12_000_000);
        for (w, h, fps, mbps) in [(1080, 1920, 30, 12), (720, 1280, 30, 6), (2160, 3840, 30, 32), (1080, 1080, 60, 16)] {
            (s.vcam_width, s.vcam_height, s.fps) = (w, h, fps);
            assert_eq!(s.bitrate(), mbps * 1_000_000);
        }
        s.bitrate_mbps = Some(25);
        assert_eq!(s.bitrate(), 25_000_000);
    }

    #[test]
    fn crop_follows_rotation_and_mirror_in_source_coordinates() {
        let picture = (1920, 1080);
        let crop = Crop::percent(30.0, 40.0, 34.0, 46.0);
        let old = Settings { crop, ..Settings::default() };
        for (rotation, mirror, crop_aspect) in [
            (0, true, CropAspect::Frame),
            (180, false, CropAspect::Frame),
            (180, true, CropAspect::Frame),
            (90, false, CropAspect::Free),
            (270, true, CropAspect::Free),
        ] {
            let mut new = Settings { rotation, mirror, crop_aspect: Some(crop_aspect), ..old.clone() };
            follow_crop(&old, &mut new, false, picture);
            assert_eq!(new.crop.in_source(rotation, mirror), crop, "{rotation}° mirror={mirror}");
        }

        let mut new = Settings { rotation: 90, ..old.clone() };
        follow_crop(&old, &mut new, false, picture);
        assert!(new.crop.fills_frame((1080, 1920), (1920, 1080)));
    }

    #[test]
    fn frame_crop_changes_shape_around_its_existing_center() {
        let crop = Crop::percent(30.0, 40.0, 34.0, 46.0);
        let old = Settings { crop, ..Settings::default() };
        let mut new = Settings { vcam_width: 1080, vcam_height: 1920, ..old.clone() };
        follow_crop(&old, &mut new, false, (1920, 1080));
        assert!(new.crop.fills_frame((1920, 1080), (1080, 1920)));
        let area = |c: Crop| f64::from(10_000 - c.left - c.right) * f64::from(10_000 - c.top - c.bottom);
        assert!((area(new.crop) / area(crop) - 1.0).abs() <= 0.02);
        assert!((i32::from(new.crop.left) - i32::from(new.crop.right) + 1000).abs() <= 1);
        assert!((i32::from(new.crop.top) - i32::from(new.crop.bottom) + 1200).abs() <= 1);

        let mut free = Settings { crop, crop_aspect: Some(CropAspect::Free), ..new.clone() };
        follow_crop(&old, &mut free, false, (1920, 1080));
        assert_eq!(free.crop, crop);
    }

    #[test]
    fn crop_following_respects_no_crop_and_explicit_edits() {
        let old = Settings::default();
        let mut new = Settings { rotation: 90, vcam_width: 1080, vcam_height: 1920, ..old.clone() };
        follow_crop(&old, &mut new, false, (1920, 1080));
        assert!(new.crop.is_none());

        let old = Settings { crop: Crop::percent(5.0, 0.0, 0.0, 0.0), ..old };
        let explicit = Crop::percent(25.0, 25.0, 0.0, 0.0);
        new.crop = explicit;
        follow_crop(&old, &mut new, true, (1920, 1080));
        assert_eq!(new.crop, explicit);
    }

    #[test]
    fn presets_of_0_1_migrate() {
        let load = |json: &str| Settings::sanitized(serde_json::from_str(json).unwrap());
        let s = load(r#"{"quality": "smooth"}"#);
        assert_eq!((s.fps, s.allow_high_speed, s.vcam_height, s.quality), (60, false, 1080, None));
        let s = load(r#"{"quality": "economy"}"#);
        assert_eq!((s.fps, s.vcam_width, s.vcam_height), (30, 1280, 720));
        let s = load(r#"{"quality": "economy", "vcamWidth": 3840, "vcamHeight": 2160}"#);
        assert_eq!(s.vcam_height, 2160);
        let s = load(r#"{"quality": "standard", "fps": 45}"#);
        assert_eq!((s.fps, s.vcam_height), (30, 1080));
        assert!(!serde_json::to_string(&s).unwrap().contains("quality"));
    }
}
