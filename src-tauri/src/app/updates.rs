//! Updates from GitHub Releases: a check at start and once a day (unless turned off), and an
//! install when the user asks. Each release publishes identical signed manifests per platform
//! (`latest-windows.json`, `latest-windows-portable.json`, `latest-linux.json`) alongside
//! `latest.json` (used as fallback and by older builds). Every file listed in the manifest is
//! signed with the key whose public half is in tauri.conf.json, so a changed download is refused.
//!
//! The installed app downloads the new installer, which replaces it and starts it again. The
//! portable one downloads the portable zip and swaps its own files (see `crate::portable`).
//!
//! Linux only looks: it reads the version and release notes from the same manifest and tells
//! the window to send the user to the GitHub Releases page (`UpdateView::manual`). Nothing is
//! downloaded or installed there; the packages come from the release by hand.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

use super::Controller;
use crate::portable;

const FIRST_CHECK_DELAY: Duration = Duration::from_secs(10);
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
const MANIFEST_BASE_URL: &str = "https://github.com/Qwinty/plugcam/releases/latest/download";
const LEGACY_MANIFEST: &str = "latest.json";
/// Manifest entries: the installer for installed copies, the zip for portable ones.
const TARGET_INSTALLER: &str = "windows-x86_64";
#[cfg(windows)]
const TARGET_PORTABLE: &str = "windows-x86_64-portable";
/// Linux builds only notify: the user downloads the package from GitHub Releases.
const MANUAL: bool = cfg!(target_os = "linux");

fn manifest_name(portable: bool) -> &'static str {
    if cfg!(target_os = "linux") {
        "latest-linux.json"
    } else if portable {
        "latest-windows-portable.json"
    } else {
        "latest-windows.json"
    }
}

fn resolve_endpoints(override_url: Option<&str>, portable: bool) -> Result<Vec<tauri::Url>, String> {
    if let Some(url) = override_url.and_then(|u| u.parse().ok()) {
        return Ok(vec![url]);
    }
    let primary = format!("{MANIFEST_BASE_URL}/{}", manifest_name(portable));
    let fallback = format!("{MANIFEST_BASE_URL}/{LEGACY_MANIFEST}");
    [primary, fallback]
        .into_iter()
        .map(|u| u.parse().map_err(|e| format!("invalid update endpoint {u}: {e}")))
        .collect()
}

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    Installing,
    Error,
}

/// What the window shows about updates. Sent as the `update` event on every change.
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateView {
    pub phase: Phase,
    /// The newer version, once one was found.
    pub version: Option<String>,
    /// Its release notes (Markdown).
    pub notes: Option<String>,
    /// 0..1 while downloading, when the size is known.
    pub progress: Option<f32>,
    pub error: Option<String>,
    pub portable: bool,
    /// The user installs the new version by hand from the releases page (Linux); the window
    /// opens it instead of asking the app to install.
    pub manual: bool,
}

#[derive(Default)]
pub struct Updates {
    view: Mutex<UpdateView>,
    pending: Mutex<Option<Update>>,
    /// One check or install at a time.
    busy: AtomicBool,
}

/// Holds `Updates::busy` until dropped.
struct Busy<'a>(&'a AtomicBool);

impl<'a> Busy<'a> {
    fn take(flag: &'a AtomicBool) -> Option<Self> {
        (!flag.swap(true, Ordering::AcqRel)).then_some(Self(flag))
    }
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Updates {
    fn set(&self, app: &AppHandle, f: impl FnOnce(&mut UpdateView)) {
        let mut view = self.view.lock().unwrap();
        f(&mut view);
        view.portable = portable::is_portable();
        view.manual = MANUAL;
        let _ = app.emit("update", view.clone());
    }
}

fn updater(app: &AppHandle) -> Result<tauri_plugin_updater::Updater, String> {
    // Linux only reads the version and release notes from `latest-linux.json` (falling back to
    // `latest.json`) and never downloads anything, so it asks for the Windows installer entry,
    // the one every release has; the manifest and its signing key stay as they are.
    let is_portable = portable::is_portable();
    #[cfg(windows)]
    let target = if is_portable { TARGET_PORTABLE } else { TARGET_INSTALLER };
    #[cfg(target_os = "linux")]
    let target = TARGET_INSTALLER;
    let env_url = std::env::var("PLUGCAM_UPDATE_URL").ok();
    // PLUGCAM_UPDATE_URL allows testing against a local server; files must still carry our signature.
    let endpoints = resolve_endpoints(env_url.as_deref(), is_portable)?;
    let builder = app
        .updater_builder()
        .target(target)
        .timeout(Duration::from_secs(30))
        .endpoints(endpoints)
        .map_err(|e| e.to_string())?;
    // Windows installer only; Linux never installs, so there is nothing to make way for.
    #[cfg(windows)]
    let builder = if !is_portable {
        let app = app.clone();
        // The installer takes over from here: stop the camera and let adb go first.
        builder.on_before_exit(move || app.state::<Arc<Controller>>().shutdown())
    } else {
        builder
    };
    builder.build().map_err(|e| e.to_string())
}

/// Checks the manifest. `manual` checks report "up to date" and errors; automatic ones stay
/// quiet unless they find something.
async fn check(app: &AppHandle, manual: bool) {
    let updates = app.state::<Updates>();
    let Some(_busy) = Busy::take(&updates.busy) else { return };
    if manual {
        updates.set(app, |v| {
            v.phase = Phase::Checking;
            v.error = None;
        });
    }
    let result = match updater(app) {
        Ok(u) => u.check().await.map_err(|e| e.to_string()),
        Err(e) => Err(e),
    };
    match result {
        Ok(Some(update)) => {
            log::info!("update available: {}", update.version);
            let (version, notes) = (update.version.clone(), update.body.clone());
            *updates.pending.lock().unwrap() = Some(update);
            updates.set(app, |v| {
                v.phase = Phase::Available;
                v.version = Some(version);
                v.notes = notes;
                v.error = None;
            });
        }
        Ok(None) => {
            *updates.pending.lock().unwrap() = None;
            updates.set(app, |v| *v = UpdateView { phase: if manual { Phase::UpToDate } else { Phase::Idle }, ..Default::default() });
        }
        Err(e) => {
            log::warn!("update check: {e}");
            if manual {
                updates.set(app, |v| {
                    v.phase = Phase::Error;
                    v.error = Some(e);
                });
            }
        }
    }
}

/// Checks at start and then daily while the setting is on.
pub fn start(app: AppHandle) {
    std::thread::Builder::new()
        .name("updates".into())
        .spawn(move || {
            std::thread::sleep(FIRST_CHECK_DELAY);
            loop {
                if app.state::<Arc<Controller>>().snapshot().settings.check_updates {
                    tauri::async_runtime::block_on(check(&app, false));
                }
                std::thread::sleep(CHECK_EVERY);
            }
        })
        .unwrap();
}

#[tauri::command]
pub fn update_state(updates: State<Updates>) -> UpdateView {
    let mut view = updates.view.lock().unwrap().clone();
    view.portable = portable::is_portable();
    view.manual = MANUAL;
    view
}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle) {
    check(&app, true).await
}

/// Downloads the update, checks its signature and installs it. Returns only on failure: on
/// success this process exits and the new version starts.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    if MANUAL {
        // The window opens GitHub Releases itself; this is only a guard.
        return Err("manual download required on Linux".into());
    }
    let updates = app.state::<Updates>();
    let _busy = Busy::take(&updates.busy).ok_or("busy")?;
    let Some(update) = updates.pending.lock().unwrap().clone() else { return Err("no update".into()) };
    let result = download_and_install(&app, &update).await;
    if let Err(e) = &result {
        log::error!("update to {}: {e}", update.version);
        updates.set(&app, |v| {
            v.phase = Phase::Error;
            v.progress = None;
            v.error = Some(e.clone());
        });
    }
    result
}

async fn download_and_install(app: &AppHandle, update: &Update) -> Result<(), String> {
    let updates = app.state::<Updates>();
    updates.set(app, |v| {
        v.phase = Phase::Downloading;
        v.progress = Some(0.0);
        v.error = None;
    });
    let mut received = 0usize;
    let mut last_emit = Instant::now();
    let bytes = update
        .download(
            |chunk, total| {
                received += chunk;
                if last_emit.elapsed() > Duration::from_millis(100) {
                    last_emit = Instant::now();
                    let progress = total.map(|t| (received as f64 / t.max(1) as f64) as f32);
                    updates.set(app, |v| v.progress = progress);
                }
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    updates.set(app, |v| {
        v.phase = Phase::Installing;
        v.progress = None;
    });

    let app = app.clone();
    let update = update.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if portable::is_portable() {
            portable::install_update(&bytes)?;
            super::quit(&app);
            Ok(())
        } else {
            // Starts the installer and exits the process.
            update.install(bytes).map_err(|e| e.to_string())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_tells_the_window_whether_updates_are_manual() {
        let json = serde_json::to_value(UpdateView { manual: MANUAL, ..Default::default() }).unwrap();
        assert_eq!(json["manual"], cfg!(target_os = "linux"));
        assert_eq!(json["phase"], "idle");
        assert_eq!(json["portable"], false);
        assert!(json.get("manual").is_some_and(|m| m.is_boolean()));
    }

    #[test]
    fn manifest_target_is_the_installer_entry() {
        // Linux asks for it too, only to read the version and notes (see `updater`).
        assert_eq!(TARGET_INSTALLER, "windows-x86_64");
    }

    #[test]
    fn default_endpoints_use_platform_manifest_with_legacy_fallback() {
        let installed = resolve_endpoints(None, false).unwrap();
        let expected_installed = if cfg!(target_os = "linux") {
            "https://github.com/Qwinty/plugcam/releases/latest/download/latest-linux.json"
        } else {
            "https://github.com/Qwinty/plugcam/releases/latest/download/latest-windows.json"
        };
        assert_eq!(
            installed.iter().map(tauri::Url::as_str).collect::<Vec<_>>(),
            vec![
                expected_installed,
                "https://github.com/Qwinty/plugcam/releases/latest/download/latest.json",
            ]
        );

        let portable = resolve_endpoints(None, true).unwrap();
        let expected_portable = if cfg!(target_os = "linux") {
            "https://github.com/Qwinty/plugcam/releases/latest/download/latest-linux.json"
        } else {
            "https://github.com/Qwinty/plugcam/releases/latest/download/latest-windows-portable.json"
        };
        assert_eq!(
            portable.iter().map(tauri::Url::as_str).collect::<Vec<_>>(),
            vec![
                expected_portable,
                "https://github.com/Qwinty/plugcam/releases/latest/download/latest.json",
            ]
        );
    }

    #[test]
    fn override_url_replaces_default_endpoints_and_ignores_invalid() {
        let custom = resolve_endpoints(Some("http://127.0.0.1:8000/latest.json"), false).unwrap();
        assert_eq!(
            custom.iter().map(tauri::Url::as_str).collect::<Vec<_>>(),
            vec!["http://127.0.0.1:8000/latest.json"]
        );

        let invalid = resolve_endpoints(Some("not a url"), false).unwrap();
        assert_eq!(invalid.len(), 2);
        assert!(invalid[1].as_str().ends_with("/latest.json"));
    }
}
