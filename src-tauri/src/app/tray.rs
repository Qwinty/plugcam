//! Tray icon: turn the camera on/off, open the window, quit.

use std::sync::{Arc, Mutex};

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use super::controller::{Controller, Snapshot};
use super::i18n;

const TRAY_ID: &str = "main";

/// What the tray should show: camera on, and the language. Updates run later on the main
/// thread and read the newest value, so a late one cannot put back an older label.
static WANTED: Mutex<Option<(bool, String)>> = Mutex::new(None);

/// Kept to change the toggle's text when the camera turns on or off.
struct ToggleItem(MenuItem<Wry>);

pub fn create(app: &AppHandle, snap: &Snapshot) -> tauri::Result<()> {
    let t = i18n::tray(&snap.language);
    let toggle = MenuItem::with_id(app, "toggle", if snap.camera_on { t.off } else { t.on }, true, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", t.open, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", t.quit, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &open, &PredefinedMenuItem::separator(app)?, &quit])?;
    app.manage(ToggleItem(toggle));

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(app.default_window_icon().cloned().expect("app icon"))
        .tooltip(t.tooltip_off)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => {
                let c = app.state::<Arc<Controller>>().inner().clone();
                std::thread::spawn(move || c.set_camera_on(!c.is_camera_on()));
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
    *WANTED.lock().unwrap() = Some((snap.camera_on, snap.language.clone()));
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some((on, language)) = WANTED.lock().unwrap().clone() else { return };
        let t = i18n::tray(&language);
        if let Some(item) = handle.try_state::<ToggleItem>() {
            let _ = item.0.set_text(if on { t.off } else { t.on });
        }
        if let Some(tray) = handle.tray_by_id(TRAY_ID) {
            let _ = tray.set_tooltip(Some(if on { t.tooltip_on } else { t.tooltip_off }));
        }
    });
}
