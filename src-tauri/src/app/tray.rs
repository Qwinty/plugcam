//! Tray icon: toggle the camera, pause its video, toggle the microphone, open the window, quit.

use std::sync::{Arc, Mutex};

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use super::controller::{Controller, Snapshot};
use super::i18n;

const TRAY_ID: &str = "main";

/// Updates run later on the main thread and read the newest value.
static WANTED: Mutex<Option<TrayLabels>> = Mutex::new(None);

#[derive(Clone)]
struct TrayLabels {
    camera: &'static str,
    pause: &'static str,
    /// Pausing needs the camera on.
    pause_enabled: bool,
    mic: &'static str,
    tooltip: String,
}

impl TrayLabels {
    fn new(snap: &Snapshot, t: &i18n::TrayTexts) -> Self {
        let mut tooltip = match (snap.camera_on, snap.standby, snap.mic_on) {
            (true, true, false) => t.tooltip_standby.into(),
            (true, _, true) => format!("{}\n{}", t.tooltip_on, t.status_mic_only),
            (false, _, true) => format!("Plugcam — {}", t.status_mic_only),
            (true, false, false) => t.tooltip_on.into(),
            (false, _, false) => t.tooltip_off.into(),
        };
        if snap.mic_on && let Some(device) = &snap.mic.device {
            tooltip.push_str(&format!(" ({})", device.app_name));
        }
        Self {
            camera: if snap.camera_on { t.off } else { t.on },
            pause: if snap.camera_on && snap.video_paused { t.resume_video } else { t.pause_video },
            pause_enabled: snap.camera_on,
            mic: if snap.mic_on { t.mic_off } else { t.mic_on },
            tooltip,
        }
    }
}

struct ToggleItems {
    camera: MenuItem<Wry>,
    pause: MenuItem<Wry>,
    mic: Option<MenuItem<Wry>>,
}

pub fn create(app: &AppHandle, snap: &Snapshot) -> tauri::Result<()> {
    let t = i18n::tray(&snap.language);
    let labels = TrayLabels::new(snap, &t);
    let camera = MenuItem::with_id(app, "toggle", labels.camera, true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "toggle_pause", labels.pause, labels.pause_enabled, None::<&str>)?;
    let mic = snap.mic.supported.then(|| MenuItem::with_id(app, "toggle_mic", labels.mic, true, None::<&str>)).transpose()?;
    let open = MenuItem::with_id(app, "open", t.open, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", t.quit, true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = if let Some(item) = &mic {
        Menu::with_items(app, &[&camera, &pause, item, &open, &separator, &quit])?
    } else {
        Menu::with_items(app, &[&camera, &pause, &open, &separator, &quit])?
    };
    app.manage(ToggleItems { camera, pause, mic });

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(app.default_window_icon().cloned().expect("app icon"))
        .tooltip(labels.tooltip)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => {
                let c = app.state::<Arc<Controller>>().inner().clone();
                std::thread::spawn(move || c.set_camera_on(!c.is_camera_on()));
            }
            "toggle_pause" => {
                let c = app.state::<Arc<Controller>>().inner().clone();
                std::thread::spawn(move || {
                    if let Err(e) = c.set_video_paused(!c.is_video_paused()) {
                        log::warn!("pausing the video: {e}");
                    }
                });
            }
            "toggle_mic" => {
                let c = app.state::<Arc<Controller>>().inner().clone();
                std::thread::spawn(move || {
                    if let Err(e) = c.set_mic_on(!c.is_mic_on()) {
                        log::warn!("toggling the microphone: {e}");
                    }
                });
            }
            "open" => super::show_window(app),
            "quit" => super::quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                super::show_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// Posted to the main thread without waiting: the caller holds the controller's state lock, and
/// a tray change made from another thread waits for the main thread, which may be waiting for
/// that same lock (a hang on quit, PR #20).
pub fn update(app: &AppHandle, snap: &Snapshot) {
    *WANTED.lock().unwrap() = Some(TrayLabels::new(snap, &i18n::tray(&snap.language)));
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(labels) = WANTED.lock().unwrap().clone() else { return };
        if let Some(items) = handle.try_state::<ToggleItems>() {
            let _ = items.camera.set_text(labels.camera);
            let _ = items.pause.set_text(labels.pause);
            let _ = items.pause.set_enabled(labels.pause_enabled);
            if let Some(item) = &items.mic {
                let _ = item.set_text(labels.mic);
            }
        }
        if let Some(tray) = handle.tray_by_id(TRAY_ID) {
            let _ = tray.set_tooltip(Some(labels.tooltip));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::controller::tests::empty_snapshot;

    #[test]
    fn pause_item_follows_the_camera_and_the_pause() {
        let t = i18n::tray("en");
        let snap = |camera_on, video_paused| Snapshot { camera_on, video_paused, ..empty_snapshot() };
        let labels = |camera_on, video_paused| {
            let l = TrayLabels::new(&snap(camera_on, video_paused), &t);
            (l.pause, l.pause_enabled)
        };
        assert_eq!(labels(false, false), (t.pause_video, false));
        assert_eq!(labels(true, false), (t.pause_video, true));
        assert_eq!(labels(true, true), (t.resume_video, true));
        // A stale flag with the camera off never offers "Resume".
        assert_eq!(labels(false, true), (t.pause_video, false));

        // Standby keeps the camera armed ("Turn camera off"), shows standby tooltip, and keeps Pause/Resume reachable.
        let standby = TrayLabels::new(&Snapshot { camera_on: true, standby: true, ..empty_snapshot() }, &t);
        assert_eq!((standby.camera, standby.pause, standby.pause_enabled, standby.tooltip.as_str()), (t.off, t.pause_video, true, t.tooltip_standby));
        let standby_paused = TrayLabels::new(&Snapshot { camera_on: true, standby: true, video_paused: true, ..empty_snapshot() }, &t);
        assert_eq!((standby_paused.camera, standby_paused.pause, standby_paused.pause_enabled, standby_paused.tooltip.as_str()), (t.off, t.resume_video, true, t.tooltip_standby));
    }
}
