//! "Report a problem": a text file with what an issue needs, saved to Downloads and shown in
//! the file manager, then GitHub's new-issue form with the version, OS and phone filled in.
//! Nothing is sent anywhere by the app: the user reads the file and attaches it.

use std::path::PathBuf;

use super::Controller;
use crate::{diag, platform, portable};

const NEW_ISSUE: &str = "https://github.com/Qwinty/plugcam/issues/new?template=bug.yml";

/// Saves the report and opens the file manager and the issue form. Returns the file's path.
pub fn create(c: &Controller) -> Result<PathBuf, String> {
    let text = diag::redact(&build(c));
    let dir = platform::downloads_dir().or_else(diag::log_dir).ok_or("no folder for the report")?;
    let stamp = jiff::Timestamp::now().strftime("%Y%m%d-%H%M%S");
    let path = dir.join(format!("plugcam-report-{stamp}.txt"));
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    log::info!("report saved");

    platform::reveal(&path);
    let mut url = format!("{NEW_ISSUE}&version={}", encode(env!("CARGO_PKG_VERSION")));
    url += &format!("&windows={}", encode(&platform::os_name()));
    if let Some(phone) = c.phone_summary() {
        url += &format!("&phone={}", encode(&phone));
    }
    let _ = platform::open(url.as_ref());
    Ok(path)
}

/// Opens the folder with the log files.
pub fn open_log_folder() -> Result<(), String> {
    let dir = diag::log_dir().ok_or("no log folder")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    platform::open(dir.as_os_str()).map_err(|e| e.to_string())
}

fn build(c: &Controller) -> String {
    let mut out = String::from("Plugcam diagnostic report\n");
    out += "Review it before sharing: it has no passwords or files, but it names your phone and PC.\n";
    out += "Times are UTC.\n\n";
    out += &format!("Created: {:.0}\n", jiff::Timestamp::now());
    out += &format!(
        "Plugcam {} ({})\n",
        env!("CARGO_PKG_VERSION"),
        if portable::is_portable() { "portable" } else { "installed" }
    );
    out += &format!("{}\n", platform::os_name());
    let gpus = platform::gpu_names();
    out += &format!("GPU: {}\n", if gpus.is_empty() { "none found".into() } else { gpus.join("; ") });
    out += &camera_line(platform::OS, crate::vcam::installed());
    out += &format!("Detailed log: {}\n", if diag::is_detailed() { "on" } else { "off" });
    out += &c.report_facts();
    out += "\n## Microphone\n";
    out += &c.microphone_report();

    if let Some(crash) = diag::crash_log() {
        out += "\n===== last-crash.log =====\n";
        out += &crash;
    }
    for (title, log) in diag::report_logs() {
        out += &format!("\n===== Log ({title}) =====\n");
        out += &log;
    }
    out
}

/// The report line about the virtual camera: the registered DLL on Windows, the v4l2loopback
/// device on Linux.
fn camera_line(os: platform::Os, installed: Option<String>) -> String {
    match os {
        platform::Os::Windows => format!("Camera DLL: {}\n", installed.unwrap_or_else(|| "not registered".into())),
        platform::Os::Linux => format!("Virtual camera: {}\n", installed.unwrap_or_else(|| "none".into())),
    }
}

/// Percent-encodes a query value.
fn encode(value: &str) -> String {
    let mut out = String::new();
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(b as char),
            _ => out += &format!("%{b:02X}"),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{camera_line, encode};
    use crate::platform::Os;

    #[test]
    fn camera_line_follows_the_os() {
        assert_eq!(camera_line(Os::Windows, Some(r"C:\Plugcam\plugcam_cam.dll".into())), "Camera DLL: C:\\Plugcam\\plugcam_cam.dll\n");
        assert_eq!(camera_line(Os::Windows, None), "Camera DLL: not registered\n");
        assert_eq!(camera_line(Os::Linux, Some("/dev/video2".into())), "Virtual camera: /dev/video2\n");
        assert_eq!(camera_line(Os::Linux, None), "Virtual camera: none\n");
    }

    #[test]
    fn encodes_query_values() {
        assert_eq!(encode("OnePlus 11R, Android 15"), "OnePlus%2011R%2C%20Android%2015");
        assert_eq!(encode("0.1.1"), "0.1.1");
        assert_eq!(encode("é"), "%C3%A9");
    }
}
