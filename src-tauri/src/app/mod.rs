//! The Tauri app: window, tray, commands for the UI.

mod controller;
pub mod i18n;
mod report;
mod tray;
mod updates;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Manager, RunEvent, State, WebviewWindowBuilder, Window, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

pub use controller::{Controller, Snapshot};

use crate::audio::MicLevel;
use crate::preview::{self, PreviewEncoder};
use crate::vmic::{self, InstallOutcome};

/// Passed by the autostart entry so the app starts in the tray.
const MINIMIZED_ARG: &str = "--minimized";
const PREVIEW_PACKET_MAGIC: [u8; 4] = *b"PGEN";

/// Prefixes a preview JPEG with its monotonic slot generation so the window can drop a
/// pre-pause frame delayed across Tauri's async raw channel.
fn frame_preview_packet(generation: u64, jpeg: &[u8]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(PREVIEW_PACKET_MAGIC.len() + size_of::<u64>() + jpeg.len());
    packet.extend_from_slice(&PREVIEW_PACKET_MAGIC);
    packet.extend_from_slice(&generation.to_le_bytes());
    packet.extend_from_slice(jpeg);
    packet
}

/// Where preview JPEGs go; replaced when the window reloads.
#[derive(Default)]
struct PreviewChannel(Mutex<Option<Channel<InvokeResponseBody>>>);

#[derive(Default)]
struct MicChannel {
    channel: Mutex<Option<Channel<MicLevel>>>,
    generation: AtomicU64,
}

impl MicChannel {
    fn set_active(&self, app: &AppHandle, controller: &Controller, active: bool) {
        let channel = self.channel.lock().unwrap();
        let Some(channel) = channel.as_ref().filter(|_| active) else {
            self.generation.fetch_add(1, Ordering::SeqCst);
            controller.meter.set_enabled(false);
            return;
        };
        if controller.meter.is_enabled() {
            return;
        }

        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        let (app, meter, channel) = (app.clone(), controller.meter.clone(), channel.clone());
        controller.meter.set_enabled(true);
        let thread = std::thread::Builder::new().name("mic-meter".into()).spawn(move || {
            let subscription = app.state::<Self>();
            let current = || meter.is_enabled() && subscription.generation.load(Ordering::SeqCst) == generation;
            let interval = Duration::from_millis(34);
            let mut next = Instant::now();
            while current() {
                let Some(level) = meter.take(Duration::from_millis(100)) else { continue };
                if !current() {
                    break;
                }
                let now = Instant::now();
                if now < next {
                    continue;
                }
                if channel.send(level).is_err() {
                    let mut channel = subscription.channel.lock().unwrap();
                    if current() {
                        *channel = None;
                        meter.set_enabled(false);
                    }
                    break;
                }
                next = now + interval;
            }
        });
        if let Err(e) = thread {
            controller.meter.set_enabled(false);
            log::error!("starting mic meter: {e}");
        }
    }

    fn clear(&self, app: &AppHandle, controller: &Controller) {
        self.set_active(app, controller, false);
        *self.channel.lock().unwrap() = None;
    }
}

fn window_active(window: &Window) -> bool {
    window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(true)
}

fn set_window_active(app: &AppHandle, active: bool) {
    let c = app.state::<Arc<Controller>>();
    c.set_preview_active(active);
    if active && c.wizard_open() {
        // Look for a phone's USB maker right away rather than at the next poll.
        c.kick_device_watch();
    }
    app.state::<MicChannel>().set_active(app, &c, active);
}

pub fn run() {
    tauri::Builder::default()
        // Must be first: a second launch only brings the running window forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_window(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![MINIMIZED_ARG])))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(PreviewChannel::default())
        .manage(MicChannel::default())
        .manage(updates::Updates::default())
        .setup(|app| {
            let portable = crate::portable::is_portable();
            let dir = if portable { crate::portable::data_dir() } else { app.path().app_config_dir()? };
            let log_dir = if portable { dir.join("logs") } else { app.path().app_log_dir()? };
            let settings_path = dir.join("settings.json");
            let controller = Controller::new(app.handle().clone(), settings_path);
            crate::diag::configure(&log_dir, controller.snapshot().settings.detailed_log);
            log::info!(
                "Plugcam {} ({}), {}",
                env!("CARGO_PKG_VERSION"),
                if portable { "portable" } else { "installed" },
                crate::platform::os_name()
            );
            app.manage(controller.clone());
            tray::create(app.handle(), &controller.snapshot())?;
            start_preview_thread(app.handle().clone(), controller);
            updates::start(app.handle().clone());

            if !std::env::args().any(|a| a == MINIMIZED_ARG) {
                show_window(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // Closing to the tray destroys the window rather than hiding it: its web view processes
            // (WebView2 on Windows) hold about 200 MB that nothing needs while the camera works in
            // the background.
            WindowEvent::CloseRequested { api, .. } => {
                let app = window.app_handle();
                let controller = app.state::<Arc<Controller>>();
                controller.preview.set_uncropped(false);
                app.state::<MicChannel>().clear(app, &controller);
                if controller.snapshot().settings.close_to_tray {
                    controller.set_preview_active(false);
                    controller.set_wizard_open(false);
                } else {
                    api.prevent_close();
                    quit(app);
                }
            }
            // The web view does not report minimizing to the page (WebView2 and WebKitGTK alike),
            // so stop the preview from here.
            WindowEvent::Resized(_) | WindowEvent::Focused(_) => {
                set_window_active(window.app_handle(), window_active(window));
            }
            WindowEvent::Destroyed => {
                let app = window.app_handle();
                let controller = app.state::<Arc<Controller>>();
                let preview_channel = app.state::<PreviewChannel>();
                let mut channel = preview_channel.0.lock().unwrap();
                *channel = None;
                controller.preview.set_uncropped(false);
                controller.preview.release();
                controller.notify_on_demand();
                controller.set_wizard_open(false);
                drop(channel);
                app.state::<MicChannel>().clear(app, &controller);
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            set_camera,
            set_video_paused,
            set_mic,
            refresh_mic_devices,
            install_vb_cable,
            open_sound_settings,
            subscribe_mic_level,
            update_settings,
            set_torch,
            zoom,
            set_zoom,
            dismiss_notice,
            show_hidden_lenses,
            subscribe_preview,
            set_crop_preview,
            set_preview_active,
            set_wizard_open,
            set_preview_width,
            open_url,
            set_camera_registered,
            set_win11_camera,
            retry_win11_camera,
            open_camera_privacy_settings,
            select_phone,
            wifi_qr_start,
            wifi_qr_wait,
            wifi_qr_cancel,
            wifi_pair_code,
            wifi_connect,
            wifi_from_cable,
            wifi_forget,
            save_report,
            open_log_folder,
            updates::update_state,
            updates::check_for_updates,
            updates::install_update,
        ])
        .build(tauri::generate_context!())
        .expect("error while running Plugcam")
        .run(|_, event| {
            // The last window closing leaves the app in the tray; only `quit` ends it.
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}

/// Brings the window forward, creating it (from tauri.conf.json) if it was closed to the tray.
pub fn show_window(app: &AppHandle) {
    let window = app.get_webview_window("main").or_else(|| {
        let config = app.config().app.windows.iter().find(|w| w.label == "main")?;
        WebviewWindowBuilder::from_config(app, config)
            .and_then(|b| b.build())
            .map_err(|e| log::error!("creating the window: {e}"))
            .ok()
    });
    if let Some(w) = window {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        set_window_active(app, w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(true));
        let c = app.state::<Arc<Controller>>().inner().clone();
        tauri::async_runtime::spawn_blocking(move || c.refresh_mic_devices());
    }
}

/// Ends the app: stops the camera, then exits. Runs off the main thread, which has to stay
/// free while the camera stops: tray and window updates from other threads wait for it, so
/// blocking it here could hang the app for good (and froze the window meanwhile).
pub fn quit(app: &AppHandle) {
    static QUITTING: AtomicBool = AtomicBool::new(false);
    if QUITTING.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        set_window_active(app, false);
        let _ = window.hide();
    }
    let app = app.clone();
    std::thread::spawn(move || {
        app.state::<Arc<Controller>>().shutdown();
        app.exit(0);
    });
}

pub(crate) fn set_launch_at_login(app: &AppHandle, on: bool) {
    let autolaunch = app.autolaunch();
    let result = if on { autolaunch.enable() } else { autolaunch.disable() };
    if let Err(e) = result {
        log::error!("launch at login: {e}");
    }
}

/// Scales and encodes preview frames off the pipeline thread.
fn start_preview_thread(app: AppHandle, controller: Arc<Controller>) {
    std::thread::Builder::new()
        .name("preview".into())
        .spawn(move || {
            let mut encoder = PreviewEncoder::new(preview::MAX_WIDTH);
            let mut buf = Vec::new();
            let holder = app.state::<PreviewChannel>();
            loop {
                let Some((w, h, frame_gen)) = controller.preview.take(&mut buf, || encoder.release()) else { continue };
                if controller.preview.generation() != frame_gen || controller.is_video_paused() {
                    continue;
                }
                let channel = holder.0.lock().unwrap().clone();
                let Some(ch) = channel else { continue };
                encoder.set_max_width(controller.preview.width());
                let jpeg = match encoder.encode(&buf, w, h) {
                    Ok(j) => j,
                    Err(e) => {
                        log::warn!("preview: {e}");
                        continue;
                    }
                };
                if controller.preview.generation() != frame_gen || controller.is_video_paused() {
                    continue;
                }
                let packet = frame_preview_packet(frame_gen, &jpeg);
                if ch.send(InvokeResponseBody::Raw(packet)).is_err() {
                    let channel = holder.0.lock().unwrap();
                    if channel.as_ref().is_some_and(|current| current.id() == ch.id()) {
                        controller.set_preview_active(false);
                    }
                }
            }
        })
        .unwrap();
}

type Ctl<'a> = State<'a, Arc<Controller>>;

#[tauri::command]
async fn get_state(c: Ctl<'_>) -> Result<Snapshot, String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.window_snapshot()).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_camera(c: Ctl<'_>, on: bool) -> Result<(), String> {
    // Starting/stopping waits for threads and adb; keep it off the UI thread.
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.set_camera_on(on)).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_video_paused(c: Ctl<'_>, paused: bool) -> Result<(), String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.set_video_paused(paused)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn set_mic(c: Ctl<'_>, on: bool) -> Result<(), String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.set_mic_on(on)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn refresh_mic_devices(c: Ctl<'_>) -> Result<(), String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.refresh_mic_devices()).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_vb_cable(c: Ctl<'_>) -> Result<InstallOutcome, String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.install_vb_cable()).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn open_sound_settings() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(vmic::open_sound_settings).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn subscribe_mic_level(window: Window, channel: Channel<MicLevel>, holder: State<MicChannel>, c: Ctl) {
    let app = window.app_handle();
    holder.set_active(app, &c, false);
    *holder.channel.lock().unwrap() = Some(channel);
    holder.set_active(app, &c, window_active(&window));
}

#[tauri::command]
async fn update_settings(c: Ctl<'_>, patch: serde_json::Value) -> Result<(), String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.update_settings(patch)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn set_torch(c: Ctl, on: bool) -> Result<(), String> {
    c.set_torch(on)
}

#[tauri::command]
fn zoom(c: Ctl, zoom_in: bool) -> Result<(), String> {
    c.zoom(zoom_in)
}

#[tauri::command]
fn set_zoom(c: Ctl, value: f32) -> Result<(), String> {
    c.set_zoom(value)
}

#[tauri::command]
fn dismiss_notice(c: Ctl) {
    c.dismiss_notice()
}

#[tauri::command]
fn show_hidden_lenses(c: Ctl) {
    c.show_hidden_lenses()
}

#[tauri::command]
fn subscribe_preview(channel: Channel<InvokeResponseBody>, holder: State<PreviewChannel>, c: Ctl) {
    let mut current = holder.0.lock().unwrap();
    c.preview.set_uncropped(false);
    *current = Some(channel);
    c.set_preview_active(true);
}

#[tauri::command]
fn set_crop_preview(c: Ctl, active: bool) {
    c.preview.set_uncropped(active);
}

/// The window reports when it is hidden or minimized, so no preview is made for nobody.
#[tauri::command]
fn set_preview_active(window: Window, active: bool) {
    set_window_active(window.app_handle(), active && window_active(&window));
}

/// The window reports when the first-run guide opens or closes: only then is the USB bus looked at.
#[tauri::command]
fn set_wizard_open(c: Ctl, open: bool) {
    c.set_wizard_open(open);
}

/// How wide the window shows the preview, in physical pixels.
#[tauri::command]
fn set_preview_width(c: Ctl, width: u32) {
    c.preview.set_width(width);
}

/// Windows portable: adds "Plugcam Camera" to Windows (or removes it) after the consent prompt.
/// Linux: sets the virtual camera up (administrator rights asked for).
#[tauri::command]
async fn set_camera_registered(c: Ctl<'_>, on: bool) -> Result<(), String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.set_camera_registered(on)).await.map_err(|e| e.to_string())?
}

/// Windows 11: switches "Plugcam Camera" between the Media Foundation and the classic camera,
/// behind one administrator prompt. Declining the prompt changes nothing and is not an error.
#[tauri::command]
async fn set_win11_camera(c: Ctl<'_>, on: bool) -> Result<(), String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.set_win11_camera(on)).await.map_err(|e| e.to_string())?
}

/// Creates the Windows 11 camera again after it failed to start.
#[tauri::command]
async fn retry_win11_camera(c: Ctl<'_>) -> Result<(), String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.retry_win11_camera()).await.map_err(|e| e.to_string())?
}

/// Opens Windows' camera privacy page.
#[tauri::command]
fn open_camera_privacy_settings(c: Ctl) -> Result<(), String> {
    c.open_camera_privacy_settings()
}

#[tauri::command]
async fn select_phone(c: Ctl<'_>, serial: Option<String>) -> Result<(), String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.select_phone(serial)).await.map_err(|e| e.to_string())
}

/// A new QR code for Wi-Fi pairing, as SVG.
#[tauri::command]
fn wifi_qr_start(c: Ctl) -> String {
    c.wifi_qr_start()
}

/// Waits for the phone to scan the QR code (minutes), then pairs; returns the phone's serial.
#[tauri::command]
async fn wifi_qr_wait(c: Ctl<'_>) -> Result<String, String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.wifi_qr_wait()).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn wifi_qr_cancel(c: Ctl) {
    c.wifi_qr_cancel()
}

#[tauri::command]
async fn wifi_pair_code(c: Ctl<'_>, code: String, address: Option<String>) -> Result<String, String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.wifi_pair_code(&code, address.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn wifi_connect(c: Ctl<'_>, address: String) -> Result<String, String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.wifi_connect(&address)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn wifi_from_cable(c: Ctl<'_>) -> Result<String, String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.wifi_from_cable()).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn wifi_forget(c: Ctl<'_>, id: String) -> Result<(), String> {
    let c = c.inner().clone();
    tauri::async_runtime::spawn_blocking(move || c.wifi_forget(&id)).await.map_err(|e| e.to_string())
}

/// Opens help links (driver download, docs) in the default browser; https only.
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("only https links".into());
    }
    crate::platform::open(url.as_ref()).map_err(|e| e.to_string())
}

/// "Save report…": writes the report to Downloads, shows it in the file manager, opens the issue form.
#[tauri::command]
async fn save_report(c: Ctl<'_>) -> Result<String, String> {
    let c = c.inner().clone();
    let path = tauri::async_runtime::spawn_blocking(move || report::create(&c)).await.map_err(|e| e.to_string())??;
    Ok(path.display().to_string())
}

#[tauri::command]
fn open_log_folder() -> Result<(), String> {
    report::open_log_folder()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_packet_prefixes_magic_and_le_generation_before_jpeg() {
        let jpeg = [0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10];
        let generation = 0x0102_0304_0506_0708_u64;
        let packet = frame_preview_packet(generation, &jpeg);
        assert_eq!(packet.len(), 12 + jpeg.len());
        assert_eq!(&packet[..4], b"PGEN");
        assert_eq!(u64::from_le_bytes(packet[4..12].try_into().unwrap()), generation);
        assert_eq!(&packet[12..], &jpeg);
    }
}
