// A GUI process: Windows never gives it a console, so no cmd window can appear on its own.
// The "Log window" setting opens one on demand (see `platform::set_console_visible`).
#![windows_subsystem = "windows"]

fn main() {
    plugcam::diag::init();
    if let Some(code) = plugcam::portable::handle_args() {
        std::process::exit(code);
    }
    plugcam::app::run();
}
