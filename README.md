<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="112" height="112" alt="Plugcam logo">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Graphical desktop app (GUI) to use your Android phone as a webcam and microphone for Windows and Linux.</b><br>
  USB or Wi-Fi, one button. No app on the phone, no command line, no OBS, no watermarks.<br>
  A free, open-source alternative to DroidCam, Iriun, iVCam, and WO Mic.
</p>

<p align="center">
  <a href="https://github.com/Qwinty/plugcam/releases/latest"><img src="https://img.shields.io/github/v/release/Qwinty/plugcam?include_prereleases&label=download&color=0a64c2" alt="Download"></a>
  <a href="https://qwinty.github.io/plugcam/"><img src="https://img.shields.io/badge/website-qwinty.github.io-0a64c2" alt="Website"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a64c2" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Linux-x86--64-0a64c2" alt="Linux, x86-64">
  <img src="https://img.shields.io/badge/Android-12%2B%20(mic%2011%2B)-3ddc84" alt="Android 12+ (mic 11+)">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Qwinty/plugcam?color=555" alt="License: Apache-2.0"></a>
</p>

<p align="center">
  <a href="#get-started">Get started</a> ·
  <a href="#documentation">Docs &amp; guides</a> ·
  <a href="#how-it-compares">Compare</a> ·
  <a href="#troubleshooting">Troubleshooting</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="#contributing">Contributing</a>
</p>

<p align="center">
  <b>English</b> ·
  <a href="docs/readme/README.ru.md">Русский</a> ·
  <a href="docs/readme/README.de.md">Deutsch</a> ·
  <a href="docs/readme/README.es.md">Español</a> ·
  <a href="docs/readme/README.fr.md">Français</a> ·
  <a href="docs/readme/README.pt-BR.md">Português</a> ·
  <a href="docs/readme/README.zh-CN.md">简体中文</a> ·
  <a href="docs/readme/README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/210a2276-381a-4d6c-aeb7-60f995049b4e" width="800" alt="Plugcam demo: turning the camera on, zoom, crop, aspect ratios, and phone microphone">
</p>

<details>
<summary>Watch full 30 fps demo (0:34)</summary>

https://github.com/user-attachments/assets/6d505b68-8ea7-4996-96c7-9bba302664ec

</details>

<table>
  <tr><td><b>Nothing to install on the phone</b></td><td>No APK and no root: talks to Android over USB debugging and runs the camera server from <a href="https://github.com/Genymobile/scrcpy">scrcpy</a> only while streaming; removes it when you stop.</td></tr>
  <tr><td><b>USB or Wi-Fi</b></td><td>Pair once by QR code or 6-digit code, or click <i>From cable</i> to switch to Wi-Fi. Paired phones connect on their own, stay pinned, keep delay under ~0.5 s (adapting bit rate if needed), and auto-reconnect on brief drops while holding the last frame.</td></tr>
  <tr><td><b>Real virtual camera</b></td><td>Registers <b>Plugcam Camera</b> via DirectShow on Windows (Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox, Google Meet), optional <b>Windows 11 Media Foundation</b> mode (Windows Camera, New Microsoft Teams, Store apps), and V4L2 (<code>v4l2loopback</code>) on Linux.</td></tr>
  <tr><td><b>Phone microphone included</b></td><td>Camera only (default, zero audio overhead), camera + microphone, or microphone only, over USB or Wi-Fi. Processed in Rust with gain and a soft limiter; uses an existing virtual cable or 1-click VB-CABLE on Windows, and PipeWire/PulseAudio (no <code>sudo</code>) on Linux.</td></tr>
  <tr><td><b>Up to 4K + full controls</b></td><td>Up to 4K if the phone's camera captures it, at 30 fps (or 60 fps where supported). Hardware H.264 (and optional H.265/HEVC on supported Windows PCs), OpenH264 on Linux. Pause video with a neutral slate, switch lenses, 1×/2×/5× zoom, crop, 16:9 / 4:3 / 1:1 / 9:16 aspect ratios, rotation, mirror, flashlight, and color controls.</td></tr>
  <tr><td><b>Light and free for good</b></td><td>6.6 MB Windows installer (4.4 MB Linux <code>.deb</code>, 5.8 MB Fedora <code>.rpm</code>); on Windows, 5 MB RAM idle, under 1% CPU streaming from the tray, and opt-in on-demand streaming (keeps the phone idle until an app opens the camera). Apache-2.0, no ads, no account, no telemetry, 13 UI languages.</td></tr>
</table>

---

## Get started

### Windows

1. **Install.** Download `Plugcam_x.y.z_x64-setup.exe` from the [latest release](https://github.com/Qwinty/plugcam/releases/latest) and run it (asks for administrator rights once to register the virtual camera). Prefer portable? Extract `Plugcam_x.y.z_x64-portable.zip` anywhere and run `Plugcam.exe` (also asks for admin rights once on first start to add the camera).
2. **Turn on USB debugging** on the phone: *Settings → About phone*, tap *Build number* seven times, then *Settings → System → Developer options → USB debugging*. Plugcam's brand-aware first-run guide tailors instructions for Samsung, Xiaomi/Redmi/POCO, Google Pixel, and OnePlus/OPPO/Realme.
3. **Connect and start.** Plug in the phone, tap *Allow* on it, and press **Turn camera on**. In your video app, pick **Plugcam Camera**. On Windows 11 (installed in `Program Files`), turn on *Settings → Video → Windows 11 camera* (one UAC prompt) if you also need Windows Camera, New Microsoft Teams, or Microsoft Store apps.
4. **Optional — Wi-Fi.** Open *Phones and Wi-Fi* in the side panel and pair by QR code or 6-digit code (*Developer options → Wireless debugging*), or click *From cable* while plugged in. Phone and PC must be on the same network.
5. **Optional — phone microphone.** Click the microphone button next to the camera button (or switch from the tray) for camera + mic or mic only. Plugcam reuses a virtual cable you already have (VB-CABLE, Voicemeeter, Steam Streaming Microphone) or installs the official 1.3 MB VB-CABLE on request after verifying VB-Audio's Authenticode signature, keeping your default Windows audio devices intact (Windows may ask for a restart once). Pick the cable's output (e.g. **CABLE Output**) as the microphone in your call app. See the [Android microphone guide](https://qwinty.github.io/plugcam/android-microphone/).

**SmartScreen & updates:** The Windows binary is not code-signed yet, so SmartScreen may show *"Windows protected your PC"* — click *More info → Run anyway*, or verify `SHA256SUMS` per [SECURITY.md](SECURITY.md). Plugcam checks GitHub once a day for updates (can be turned off in Settings); clicking *Update* downloads, verifies the updater signature, installs, and restarts for both installed and portable builds. Full Windows walkthrough: [Windows setup guide](https://qwinty.github.io/plugcam/windows/).

### Linux

1. **Install** an x86-64 package from the [latest release](https://github.com/Qwinty/plugcam/releases/latest):
   - **`.deb` (4.4 MB)** for Debian/Ubuntu and derivatives: `sudo apt install ./Plugcam_x.y.z_amd64.deb` (includes `adb` and udev rules).
   - **`.rpm` (5.8 MB)** for Fedora: `sudo dnf install ./Plugcam-x.y.z-1.x86_64.rpm` (pulls `android-tools` and udev rules).
   - **`.AppImage` (80.8 MB)** bundles WebKitGTK for Arch and other distros: `chmod +x Plugcam_*.AppImage` and run it. Install `adb` separately (`sudo apt install adb`, `sudo dnf install android-tools`, or `sudo pacman -S android-tools`).
2. **Install `v4l2loopback`:** `sudo apt install v4l2loopback-dkms` (Arch: `v4l2loopback-dkms` from Extra plus your kernel headers such as `linux-headers`; Fedora: `v4l2loopback` from RPM Fusion). If no virtual camera is loaded, Plugcam shows **Set up the virtual camera → Add camera**; to load manually, run `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`. If `v4l2loopback` is already loaded (e.g. `OBS Virtual Camera`), Plugcam leaves it running and reuses that device once it is free.
3. **Connect and start.** Enable USB debugging on the phone (*Developer options → USB debugging*), plug it in, tap *Allow*, and press **Turn camera on**. Pick **Plugcam Camera** (or the reused virtual camera name) in your video app. Wi-Fi pairing works the same way as on Windows.
4. **Optional — phone microphone.** Click the microphone button next to the camera button. Nothing extra to install: Plugcam exposes **Plugcam Microphone** in user space via PipeWire (or PulseAudio) with no `sudo` and no DKMS.

Updates on Linux notify you and open GitHub Releases when you click *Update → Download*; install the new `.deb`/`.rpm` or replace the AppImage yourself. The Linux version is newer and has had less testing than the Windows one. Full Linux walkthrough: [Linux setup guide](https://qwinty.github.io/plugcam/linux/).

<details>
<summary>Linux distro notes &amp; edge cases (Secure Boot, permissions, GNOME tray, Wayland, AppImage removal)</summary>

- **Secure Boot:** `apt` offers to enroll a Machine Owner Key (MOK) when installing `v4l2loopback-dkms`; complete enrollment on the next reboot or the module will not load.
- **`/dev/video*` permissions:** Add your user to the `video` group (`sudo usermod -aG video $USER`) and log in again.
- **GNOME tray icon:** GNOME hides tray icons by default; install the AppIndicator extension.
- **Blank window (NVIDIA + Wayland):** Launch Plugcam with `WEBKIT_DISABLE_DMABUF_RENDERER=1`.
- **AppImage autostart & removal:** Autostart points to the AppImage's current path (toggle autostart off and on if you move it). When removing an AppImage, clean up setup files with `sudo rm -f /etc/modprobe.d/plugcam.conf /etc/modules-load.d/plugcam.conf`.

</details>

---

## Documentation

| Resource | Read when… |
|---|---|
| [Website](https://qwinty.github.io/plugcam/) | You want the full product overview and FAQ in 11 languages. |
| [Windows setup guide](https://qwinty.github.io/plugcam/windows/) | Choosing installer vs portable ZIP, USB/Wi-Fi setup, DirectShow vs Windows 11 Media Foundation (New Teams), SmartScreen, and Windows fixes. |
| [Android microphone guide](https://qwinty.github.io/plugcam/android-microphone/) | Setting up phone audio on Windows (VB-CABLE) or Linux (PipeWire/PulseAudio), or comparing WO Mic / AudioRelay. |
| [Linux setup guide](https://qwinty.github.io/plugcam/linux/) | Installing `.deb`, `.rpm` vs AppImage, configuring `v4l2loopback`, Secure Boot/MOK, or debugging Linux video/audio. |
| [DroidCam & WO Mic alternative](https://qwinty.github.io/plugcam/droidcam-alternative/) | Full comparison against DroidCam, Iriun, iVCam, Camo, WO Mic, AudioRelay, and open-source peers. |
| [Troubleshooting & compatibility](https://qwinty.github.io/plugcam/troubleshooting/) | Fixes for Windows Camera/UWP, Discord/Zoom audio, Secure Boot, USB detection, Wi-Fi lag, and SmartScreen. |
| [SECURITY.md](SECURITY.md) | Verifying release checksums (`SHA256SUMS`), [Code signing policy](SECURITY.md#code-signing-policy), network behavior, or reporting a security vulnerability. |
| [docs/llms.txt](docs/llms.txt) | You are an AI tool or agent needing a compact plain-text technical summary of Plugcam's capabilities and limits. |
| [AGENTS.md](AGENTS.md) | Navigating the codebase: module owners, performance invariants, checks, and area runbooks (Linux/WSL, phone tests, releases, screenshots). |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Filing a bug/compatibility report or opening a pull request (`pnpm verify`). |
| [CODING_STANDARDS.md](CODING_STANDARDS.md) | Writing or reviewing Rust, TypeScript, and Svelte changes in this repo. |
| [Architecture decisions](docs/adr/README.md) | Checking why key technical decisions were made (local gates, phone microphone audio, Windows 11 Media Foundation camera). |

---

## Screenshots

<table>
  <tr>
    <td><img src="docs/screenshots/main-dark-en.png" alt="Main window in dark theme"></td>
    <td><img src="docs/screenshots/settings-en.png" alt="Settings window in light theme"></td>
  </tr>
  <tr>
    <td align="center">Dark theme follows your system</td>
    <td align="center">Settings</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/wizard-en.png" alt="First-run USB debugging setup guide"></td>
    <td><img src="docs/screenshots/settings-dark-en.png" alt="Settings window in dark theme"></td>
  </tr>
  <tr>
    <td align="center">First-run guide</td>
    <td align="center">Settings, dark theme</td>
  </tr>
</table>

---

## Requirements & settings

- **PC:** Windows 10 or 11 (64-bit x86-64), or Linux (64-bit x86-64: Ubuntu, Debian, Fedora, Arch, and similar) with `v4l2loopback`, `adb`, and PipeWire or PulseAudio for microphone mode.
- **Phone:** Android 12+ for camera capture (Android 11+ works for microphone-only mode), plus a data-capable USB cable or the same Wi-Fi network as the PC.
- **UI languages (13):** English, Deutsch, Español, Français, Italiano, Polski, Português, Türkçe, Українська, Русский, 日本語, 한국어, 简体中文.
- **Settings file:** Stored locally as JSON in `%APPDATA%\io.github.plugcam\settings.json` on Windows (`data\settings.json` next to `Plugcam.exe` in portable mode), or `$XDG_CONFIG_HOME/io.github.plugcam/settings.json` (usually `~/.config/io.github.plugcam/settings.json`) on Linux. Exact keys and defaults live in [`src-tauri/src/settings.rs`](src-tauri/src/settings.rs).

---

## Troubleshooting

| Symptom | Fix |
|---|---|
| **Phone not detected** | On Windows, install the [Google USB driver](https://developer.android.com/studio/run/win-usb) or your phone maker's driver if Windows Update did not install one. On Linux, confirm `adb` is installed (the `.deb` includes `adb` and udev rules; AppImage users install `adb` separately — see [Linux setup guide](https://qwinty.github.io/plugcam/linux/)). |
| **"Windows protected your PC" (SmartScreen)** | Unsigned build — click *More info → Run anyway*, or check `SHA256SUMS` per [SECURITY.md](SECURITY.md). |
| **OBS Virtual Camera conflict on Linux** | Stop OBS Virtual Camera output first; Plugcam leaves `v4l2loopback` loaded and reuses the device once free. |
| **Blank window on Linux (NVIDIA / Wayland)** | Launch with `WEBKIT_DISABLE_DMABUF_RENDERER=1`. |
| **Phone lens won't stream or app fails** | Plugcam hides third-party-blocked lenses and falls back to the main camera. For other issues, save a report via **Settings → Diagnostics → Save report** (hides phone serials and your user folder) and attach it to an [issue](https://github.com/Qwinty/plugcam/issues/new/choose). |

---

## How it compares

Commercial apps people usually try first (checked September 2026; microphone row December 2026). Free tiers change often, so each name links to the vendor's page.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| App on the phone | **none** | yes | yes | yes | yes | Link to Windows |
| Free picture | **up to 4K, 30 or 60 fps** | 640×480; HD has a watermark | up to 4K, with a watermark | watermark; 640×480 after trial | up to 720p | 720p |
| Ads | **none** | yes | yes | yes | none | none |
| Connection | **USB, Wi-Fi** | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | Wi-Fi + Bluetooth |
| Phone microphone | **yes (USB or Wi-Fi, no ads/limit)** | yes | yes | yes (trial limits apply) | yes (audio controls: macOS only) | no |
| Open source | **yes, Apache-2.0** | PC client only | no | no | no | no |
| Windows download | **6.6 MB** | 98 MB | 8.8 MB, needs .NET Desktop Runtime | ~43 MB | ~475 MB | built into Windows 11 |

Two built-in/app-free alternatives: Android 14+ phones may include a USB webcam mode if enabled by the maker (Pixels do), and [scrcpy](https://github.com/Genymobile/scrcpy) shows the camera in a window (requiring OBS on Windows to expose it as a webcam).

<details>
<summary>Compare with other open-source projects (Telescope, Owlmic, VCamdroid, Android Webcam Project, BestCam, scrcpy)</summary>

Checked against each project's README in December 2026. Others cover older Android versions, Google Play distribution, or audio effects; Plugcam focuses on a minimal, lightweight GUI for Windows and Linux with nothing installed on the phone and no OBS.

| | Plugcam | [Telescope](https://github.com/LunarKittyy/Telescope) | [Owlmic](https://github.com/diveshpatil9104/owlmic) | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (alpha) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|---|---|
| App on the phone | **none** | APK (or browser camera) | APK | APK | app (Google Play) | APK | none |
| Virtual webcam | DirectShow (Win) + opt-in MF (Win 11), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | DirectShow (Windows) | DirectShow (Windows) | Media Foundation (Win 11 22H2+) | via OBS on Windows; v4l2loopback on Linux |
| Phone microphone | **yes** (VB-CABLE / PipeWire) | yes | yes (WASAPI / PipeWire, RNNoise) | no | no | no | audio to PC (needs virtual cable) |
| Connection | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi, Bluetooth (audio, Windows) | USB, Wi-Fi | USB, Wi-Fi | USB | USB, Wi-Fi |
| Android | 12+ (mic: 11+) | 8.0+ (or iPhone via browser) | 8.0+ | 7.0+ | 8.0+ | 8.0+ | 12+ for camera |
| On the PC | **simple one-button GUI** with preview, controls & first-run guide (Win + Linux) | feature-rich GUI with Pro controls & plugins (Win + Linux) | Windows GUI flyout; Linux CLI & native dialogs | basic Windows GUI | Windows GUI | Windows tray app (alpha) | CLI; video-only window |
| Install | Win installer/zip (auto-updates); Linux `.deb`/`.rpm`/AppImage | Win installer/zip; Linux AppImage/tar.gz | Win installer; Linux `.deb`/`.rpm`/AppImage | zip + `install.bat` (admin) | Windows installer | zip, no installer | zip or winget |
| License | Apache-2.0 | AGPL-3.0 | MIT | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

</details>

### Performance

Plugcam is a native Rust app with a small C++ virtual camera and system WebView2 ([Tauri](https://tauri.app), no bundled Chromium). Video decoding, scaling, crop, color adjustments, and virtual camera output stay in Rust; closing to the tray destroys WebView2 completely.

Measured on Windows 11 (Ryzen 7 8845HS / Radeon 780M, OnePlus 11R at 1080p30), counting Plugcam and all its WebView2 processes, averaged over one minute with [`scripts/measure.ps1`](scripts/measure.ps1) (private working set and total 16-thread CPU, matching Task Manager; shared `adb` adds ~2 MB):

| State | Memory | CPU |
|---|---|---|
| In the tray | **5 MB** | 0% |
| Window open, camera off | 80 MB | 0% |
| Streaming 1080p30, in the tray | 75 MB | **0.4%** |
| Streaming 1080p30, window open with preview | 199 MB | 3.4% |

---

## FAQ

### Can I use my Android phone as a webcam on Windows or Linux without installing an app on the phone?

Yes. Plugcam pushes `scrcpy`'s camera server to the phone over USB debugging while you stream and removes it when you stop. No APK is installed, no root is needed, and only Android 12+ is required (Android 14+ phones may also have a built-in USB webcam mode if enabled by the maker, as on Pixels). See [Get started](#get-started).

### Is there a free, open-source alternative to DroidCam, Iriun, or iVCam?

Yes — Plugcam is open source under Apache-2.0 and streams up to 4K at 30 fps (or 60 fps where supported) plus the phone's microphone, over USB or Wi-Fi, with no watermark, ads, time limit, or account. See [How it compares](#how-it-compares).

### Can I use my Android phone as a PC microphone?

Yes. Send the phone's microphone with the camera or on its own (Android 11+ for mic-only), over USB or Wi-Fi. On Windows, Plugcam routes audio into an existing virtual cable or installs VB-CABLE (1.3 MB) on request (pick **CABLE Output** in call apps); on Linux, it exposes **Plugcam Microphone** via PipeWire or PulseAudio with no `sudo`. It sends only the mic, not phone playback. See the [Android microphone guide](https://qwinty.github.io/plugcam/android-microphone/).

### Which apps can use Plugcam Camera?

On Windows, DirectShow works out of the box in Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox, and web calls such as Google Meet. On Windows 11 installed in `Program Files`, enable **Settings → Video → Windows 11 camera** (one UAC prompt) to expose **Plugcam Camera** through Windows Media Foundation to Windows Camera, Windows Settings preview, New Microsoft Teams, and other Microsoft Store apps. On Linux, apps that read V4L2 (`v4l2loopback`) cameras see it.

### Do I need OBS?

No. Plugcam registers its own virtual camera directly, so video apps see **Plugcam Camera** without capturing a window in OBS.

### Does Plugcam work with an iPhone or on macOS?

No — Plugcam is for Android phones with Windows or Linux PCs. On a Mac with an iPhone, Continuity Camera is built in.

### Which Android phones work?

Camera capture needs Android 12+ (a scrcpy requirement); microphone-only mode works on Android 11+. Built and tested primarily on a OnePlus 11R (Android 15) and Chrome; other Android 12+ phones should work the same way. If yours doesn't, file a compatibility report via [Issues](https://github.com/Qwinty/plugcam/issues/new/choose).

### Is Plugcam a GUI for scrcpy?

Plugcam is a standalone graphical desktop app (GUI) with a live preview, one-button camera and microphone toggles, Pause video, lens/zoom/crop/color controls, Wi-Fi pairing, and a tray icon — no command line needed for everyday use. Under the hood it pushes `scrcpy-server` over ADB only to capture the phone without an APK, and adds its own native Rust decoder, DirectShow / Windows 11 Media Foundation / `v4l2loopback` virtual camera, and virtual microphone.

### Is Plugcam safe?

Yes: Plugcam has no servers and no telemetry, so video and audio stay between your phone and PC. It connects online only for optional daily GitHub update checks and, if you ask on Windows, to download VB-CABLE from VB-Audio. Because the Windows build is not code-signed yet, SmartScreen may warn; inspect the source on GitHub or verify `SHA256SUMS` in [SECURITY.md](SECURITY.md).

---

## How it works

```text
phone camera ─────▶ scrcpy-server ──▶ adb, USB/Wi-Fi ──▶ Plugcam ──────────────▶ "Plugcam Camera" (DirectShow / Win 11 MF / v4l2loopback)
                    (H.264/HEVC)      (TCP tunnel)       (MF GPU or OpenH264)
phone microphone ─▶ (same server & tunnel) ────────────▶ Plugcam (Rust audio) ─▶ Virtual cable (Win) / "Plugcam Microphone" (Linux)
```

Plugcam pushes `scrcpy-server` 4.1 (verified by SHA-256) over `adb`, decodes H.264 (or optional H.265/HEVC on supported Windows PCs) in Rust (Windows Media Foundation on GPU; OpenH264 on Linux), applies rotation/crop/scale/color/pause slate, and writes frames to a fork of [Softcam](https://github.com/tshino/softcam) or our first-party Windows 11 Media Foundation source (`plugcam_mf_<version>.dll`) on Windows, or `v4l2loopback` on Linux. When the microphone is enabled, the same server streams raw mic audio (never device playback); Rust runs mono downmix, adaptive clock-drift resampling, A/V sync, gain, and a soft limiter. Stopping removes the server from the phone. UI is [Tauri](https://tauri.app) + [Svelte](https://svelte.dev).

---

## Build from source

### Building on Windows

Requires Rust (stable), Node.js 24 with `pnpm`, Visual Studio 2022+ with the C++ desktop workload, and `adb` (Android platform-tools) on `PATH` (or pass `-Download` to `stage-resources.ps1`).

```powershell
pnpm install
.\scripts\vcam-build.ps1                # builds plugcam_cam.dll (x64/x86) and plugcam_mf.dll (x64)
.\scripts\stage-resources.ps1           # stages adb and camera DLLs into src-tauri\resources (add -Download if adb is not on PATH)
.\scripts\vcam-register.ps1             # registers dev build as "Plugcam Camera" (asks for admin)
pnpm tauri dev                          # runs the app
```

Installer and portable zip: `pnpm tauri build`, then `.\scripts\portable.ps1`. Tests and full local gate: `cargo test --release` in `src-tauri`, or `pnpm verify` at the repo root. Releases are built by [.github/workflows/release.yml](.github/workflows/release.yml) on `v*` tags.

### Building on Linux

On Ubuntu or Debian, install build tools and system libraries, then Rust (stable) and Node.js 24 with `pnpm`:

```bash
sudo apt install build-essential pkg-config cmake nasm patchelf libssl-dev libxdo-dev \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev adb
pnpm install
pnpm tauri dev                          # runs the app
pnpm tauri build                        # builds .deb, .rpm and AppImage in src-tauri/target/release/bundle
```

Tests: `cargo test --release` in `src-tauri` (full local gate: `pnpm verify`). Runtime virtual camera setup is covered under [Linux](#linux); WSL verification steps are in [docs/agents/linux-wsl.md](docs/agents/linux-wsl.md).

---

## Contributing

Changing the code? Start with [AGENTS.md](AGENTS.md) — it maps each directory to its owning module, performance invariants, checks, and runbooks for people and coding agents alike. See [CONTRIBUTING.md](CONTRIBUTING.md) for bug reports, compatibility reports, and the pull request process.

## Privacy & security

Plugcam has no servers and no telemetry: video and audio stay between your phone and PC over USB or local Wi-Fi. Its only network requests are an optional daily GitHub release check for updates (toggleable in Settings) and, on Windows only when you ask, downloading the official VB-CABLE package from VB-Audio. Checksum verification, SmartScreen details, vulnerability reporting, and our [Code signing policy](SECURITY.md#code-signing-policy) (free code signing via SignPath.io / SignPath Foundation, onboarding in progress) are in [SECURITY.md](SECURITY.md).

## License

[Apache-2.0](LICENSE). Plugcam bundles `scrcpy-server` (Apache-2.0), `adb` from Android platform-tools, a fork of Softcam (MIT) on Windows, and OpenH264 (BSD-2-Clause) on Linux; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

[![As seen on Open Source Alternatives](https://www.opensourcealternatives.to/badge-osa.svg)](https://www.opensourcealternatives.to)
