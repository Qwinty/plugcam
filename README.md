<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="112" height="112" alt="">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Your Android phone as a webcam and microphone for Windows and Linux.</b><br>
  USB or Wi-Fi, one button. No app on the phone, no OBS, no watermarks.<br>
  A free, open-source alternative to DroidCam, Iriun and iVCam.
</p>

<p align="center">
  <a href="https://github.com/Qwinty/plugcam/releases/latest"><img src="https://img.shields.io/github/v/release/Qwinty/plugcam?include_prereleases&label=download&color=0a64c2" alt="Download"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a64c2" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Linux-x86--64-0a64c2" alt="Linux, x86-64">
  <img src="https://img.shields.io/badge/Android-12%2B%20(mic%2011%2B)-3ddc84" alt="Android 12+ (mic 11+)">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Qwinty/plugcam?color=555" alt="License"></a>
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

## Why Plugcam

- **Nothing to install on the phone.** Plugcam talks to the phone over USB debugging and runs the
  camera part of [scrcpy](https://github.com/Genymobile/scrcpy) on it for as long as you stream.
- **USB or Wi-Fi.** Pair the phone once by QR code or a six-digit code, or move a phone on the
  cable to Wi-Fi with one click. After that Plugcam connects on its own whenever the phone is on the
  network, waits for the phone you picked instead of switching to another, and reconnects on brief
  drops while apps keep the last picture.
- **A real webcam on Windows and Linux.** "Plugcam Camera" shows up next to your other cameras in
  desktop apps and browsers: DirectShow on Windows (Zoom, Discord, Telegram Desktop, OBS, Chrome,
  Edge, Firefox, and web calls like Google Meet) and V4L2 (`v4l2loopback`) on Linux.
- **Phone microphone too.** Send the phone's microphone with the camera or on its own, over USB or
  Wi-Fi: camera only (the default, no audio work at all), camera + microphone, or microphone only.
  Voice is processed in Rust, with a Gain slider and a soft limiter, and still no app on the phone
  and no FFmpeg. On Windows it goes into a virtual cable you already have or the official VB-CABLE
  (1.3 MB, installed on request); on Linux it is a "Plugcam Microphone" device through PipeWire or
  PulseAudio, with no `sudo` and no DKMS.
- **Good picture.** Up to 4K if the phone's camera captures it, at 30 fps, or 60 fps on phones
  that support it. The phone encodes H.264 in hardware; Windows decodes on the graphics chip and
  Linux decodes with OpenH264.
- **All the controls you'd expect.** Back or front camera and each lens, zoom with 1×/2×/5×
  presets, crop and 16:9 / 4:3 / 1:1 / 9:16 output aspect ratios, flashlight, rotation for a phone
  standing upright, mirror, and brightness, contrast, saturation and warmth.
- **Free for good.** No watermarks, no time limits, no account, no telemetry. Apache-2.0.
- **Light.** A 7.4 MB download on Windows (6.7 MB `.deb` on Linux). Waiting in the tray on Windows
  it takes 7 MB of memory; streaming from there, under 1% of the CPU. Windows updates install
  themselves with one click.
- **Speaks your language.** English, Deutsch, Español, Français, Italiano, Polski, Português,
  Türkçe, Українська, Русский, 日本語, 한국어, 简体中文.

## How it compares

The apps people usually try first, as of September 2026 (microphone row checked December 2026). Free tiers change often, so each name
links to the vendor's own page.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| App on the phone | **none** | yes | yes | yes | yes | Link to Windows |
| Free picture | **up to 4K, 30 or 60 fps** | 640×480; HD has a watermark | up to 4K, with a watermark | watermark; 640×480 after the trial | up to 720p | 720p |
| Ads | **none** | yes | yes | yes | none | none |
| Connection | **USB, Wi-Fi** | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | Wi-Fi + Bluetooth |
| Phone microphone | **yes (USB or Wi-Fi, no ads or time limit)** | yes | yes | yes (trial limits apply) | yes (audio controls: macOS only) | no |
| Open source | **yes, Apache-2.0** | PC client only | no | no | no | no |
| Windows download | **7.4 MB** | 98 MB | 8.8 MB, needs .NET Desktop Runtime | about 43 MB | about 475 MB | built into Windows 11 |

Two app-free options you may already have: phones with Android 14 or newer can act as a USB
webcam on their own if the maker turned that mode on (Pixels do), and
[scrcpy](https://github.com/Genymobile/scrcpy), which Plugcam builds on, shows the camera in a
window (on Windows you need OBS to turn that window into a webcam). Plugcam also sends the phone's
microphone, since version 0.4.0. What it still lacks on Windows is a Media Foundation camera, so
Microsoft Store apps such as the Windows Camera app don't see it yet.

### Other open-source projects

Of these, only Plugcam gives Windows a webcam with nothing installed on the phone and no OBS in
between. The others have things Plugcam doesn't: older Android versions, or (BestCam) a camera
that Microsoft Store apps can see. scrcpy, which Plugcam builds on, is a command-line
tool; Plugcam puts its camera mode into an app with a preview and controls. Checked against each
project's README in September 2026.

| | Plugcam | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (alpha) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|
| App on the phone | none | yes | yes | yes | none |
| Virtual webcam | yes: DirectShow on Windows, v4l2loopback on Linux | yes, DirectShow (Windows) | yes (Windows) | yes, Media Foundation (Windows 11 22H2+) | through OBS or another window-capture tool on Windows; a webcam on Linux |
| Connection | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB | USB, Wi-Fi |
| Android | 12+ (mic: 11+) | 7.0+ | 8.0+ | 8.0+ | 12+ for the camera |
| On the PC | app with a preview, controls and a first-run guide | app | app | Python script; app announced | command line; the window shows only the video |
| Install | Windows installer or zip (updates itself); Linux .deb or AppImage | zip, then install.bat as administrator | installer | zip, no installer | zip or winget |
| License | Apache-2.0 | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

### Light on your PC

Plugcam is a native Rust app with a small C++ virtual camera. The window is drawn by the WebView2
that comes with Windows (through [Tauri](https://tauri.app)), so there is no bundled Chromium as
in Electron apps. The video itself never goes through the web page: decoding (Windows' own H.264
decoder, on the graphics chip), rotating, scaling, color adjustments and handing frames to the
camera all happen in Rust, and the window only gets a small preview while it is open. The
WebView draws without the graphics chip, which saves about 80 MB for a window this simple. Closed
to the tray, Plugcam shuts the WebView down completely, so a camera streaming in the background
takes under 1% of the CPU.

Measured on a Ryzen 7 8845HS laptop with Windows 11, counting Plugcam and all its WebView2
processes, averaged over a minute with [`scripts/measure.ps1`](scripts/measure.ps1):

| | Memory | CPU |
|---|---|---|
| In the tray | **7 MB** | 0% |
| Window open, camera off | 83 MB | 0% |
| Streaming 1080p30, in the tray | 99 MB | **0.6%** |
| Streaming 1080p30, window open with preview | 204 MB | 4.4% |

Memory is what the *Memory* column of Task Manager shows (the private working set), so you can
compare with any other app there. CPU is the share of all 16 threads of the 8-core processor, as
in Task Manager too. Streaming was measured with a
OnePlus 11R at 1080p, 30 fps. The picture is decoded on the Radeon 780M built into the processor;
its video memory is ordinary RAM, so the decoder's frame buffers count in the memory column.

adb, which Plugcam talks to the phone through, adds about 2 MB; it is shared with any other
Android tool you run.

## Get started

### Windows

1. **Install.** Download `Plugcam_x.y.z_x64-setup.exe` from the
   [latest release](https://github.com/Qwinty/plugcam/releases/latest) and run it. Windows asks for
   administrator rights once, to register the camera. Plugcam then shows up in the Start menu.
   Prefer not to install? Take `Plugcam_x.y.z_x64-portable.zip`, extract it anywhere and run
   `Plugcam.exe`; it asks for administrator rights once on the first start, to add the camera.
2. **Turn on USB debugging** on the phone: *Settings → About phone*, tap *Build number* seven
   times, then *Settings → System → Developer options → USB debugging*. Plugcam's first-run guide
   walks you through it.
3. **Plug in the phone**, tap *Allow* on it, and press **Turn camera on**. In your video app, pick
   **Plugcam Camera**.
4. **Want it without the cable?** Open *Phones and Wi-Fi* in the side panel and pair the phone by
   QR code or pairing code (*Developer options → Wireless debugging*), or press *From cable* while
   it is still plugged in. The phone and the PC need to be on the same network.
5. **Want the phone's microphone too? (optional)** Click the microphone button next to the camera
   button, or switch it in the tray, and choose camera + microphone or microphone only. Plugcam
   uses a virtual cable you already have (VB-CABLE, Voicemeeter, Steam Streaming Microphone) or
   offers to install the official VB-CABLE (1.3 MB) in one click, after checking VB-Audio's
   Authenticode signature. It keeps your Windows default speakers and microphone, and Windows may
   ask for a restart once. In your call app, pick the cable's output as the microphone, such as
   **CABLE Output**.

The installer is not code-signed yet, so SmartScreen may say "Windows protected your PC". Click
*More info → Run anyway*, or check the file against `SHA256SUMS` (or `.sha256`) in the release.

### Linux

1. **Install.** Choose an x86-64 package from the [latest release](https://github.com/Qwinty/plugcam/releases/latest).
   - **`.deb` (6.7 MB)** is the lightweight package for Debian, Ubuntu and related distros.
     Run `sudo apt install ./Plugcam_x.y.z_amd64.deb` to install Plugcam along with `adb` and its udev rules.
   - **`.AppImage` (81.6 MB)** bundles WebKitGTK for other distros.
     Run `chmod +x Plugcam_*.AppImage`, then open it. Install `adb` separately
     (`sudo apt install adb`, `sudo dnf install android-tools`, or `sudo pacman -S android-tools`).
2. **Install the virtual camera driver**, `v4l2loopback`: `sudo apt install v4l2loopback-dkms`
   (Arch: `v4l2loopback-dkms` from Extra together with the matching kernel headers, such as
   `linux-headers`; Fedora: `v4l2loopback` from RPM Fusion).
   If no virtual camera is loaded yet, Plugcam shows the **Set up the virtual camera** card — click
   **Add camera** and enter your password. To load the module by hand if it isn't already loaded,
   run: `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`.
   If `v4l2loopback` is already loaded with an existing virtual device (such as `OBS Virtual Camera`),
   Plugcam leaves the module running, skips the setup card and reuses that device once it is free
   (stop OBS Virtual Camera output first if OBS is actively streaming to it).
3. **Turn on USB debugging** and **turn the camera on**, as in steps 2 and 3 for Windows above. In
   your video app pick **Plugcam Camera** (or the existing virtual camera name, such as
   **OBS Virtual Camera**, if Plugcam reused one). Wi-Fi pairing works the same way.
4. **Want the phone's microphone too? (optional)** Click the microphone button next to the camera
   button. Nothing to install: Plugcam shows a **"Plugcam Microphone"** device in user space
   through PipeWire, or PulseAudio if PipeWire isn't there, with no `sudo` and no DKMS. Pick it as
   the microphone in your call app.

Good to know on Linux:

- With Secure Boot on, a DKMS module has to be signed: `apt` offers to enroll a key (MOK) when
  it installs `v4l2loopback-dkms`; finish it at the next reboot, or the module will not load.
- If an app can't open `/dev/video*`, add yourself to the `video` group
  (`sudo usermod -aG video $USER`) and log in again.
- GNOME shows no tray icons by default: install the AppIndicator extension to get Plugcam's.
- If Plugcam opens a blank window or fails to draw it, especially on NVIDIA with Wayland, try
  launching it with `WEBKIT_DISABLE_DMABUF_RENDERER=1`.
- Plugcam leaves an already-loaded `v4l2loopback` module running, including when OBS Virtual Camera
  is using it.
- The AppImage's autostart entry points to where the file is now; if you move the file, switch
  autostart off and on again.
- When removing the AppImage, remove any camera setup files it created with
  `sudo rm -f /etc/modprobe.d/plugcam.conf /etc/modules-load.d/plugcam.conf`.
- Updates on Linux only tell you: when there is a new version, *Update* opens the update dialog,
  where *Download* opens the release page on GitHub. Install the new `.deb` or replace the AppImage
  yourself.

**Updates on Windows come by themselves.** Plugcam looks for a new version once a day; when there is one, an
*Update* button appears. One click downloads it, checks its signature, installs it and restarts
Plugcam, which then shows what changed. Both the installed and the portable version update this
way, and you can turn the daily check off in Settings.

## Screenshots

<table>
  <tr>
    <td><img src="docs/screenshots/main-dark-en.png" alt="Main window, dark theme, with the color controls open"></td>
    <td><img src="docs/screenshots/settings-en.png" alt="Settings"></td>
  </tr>
  <tr>
    <td align="center">Dark theme follows Windows</td>
    <td align="center">Settings</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/wizard-en.png" alt="First-run guide"></td>
    <td><img src="docs/screenshots/settings-dark-en.png" alt="Settings, dark theme"></td>
  </tr>
  <tr>
    <td align="center">First-run guide</td>
    <td align="center">Settings, dark theme</td>
  </tr>
</table>

## Requirements

- Windows 10 or 11, 64-bit (x86-64), or Linux, 64-bit x86-64 (Ubuntu, Debian, Fedora, Arch and similar) with
  `v4l2loopback` and `adb`. For the phone microphone: PipeWire or PulseAudio.
- An Android phone with Android 12 or newer for the camera (Android 11 or newer works for microphone-only mode), and a USB cable that
  carries data or the same Wi-Fi network as the PC.
- On Windows, the phone's USB driver comes with Windows Update on most PCs. If the phone is not found, install
  the [Google USB driver](https://developer.android.com/studio/run/win-usb) or your phone maker's
  driver.

## FAQ

### Can I use my Android phone as a webcam on Windows or Linux without installing an app on the phone?

Yes, that is what Plugcam does. It starts the camera part of scrcpy on the phone over USB
debugging while you stream, and removes it when you stop. No APK is installed, and the phone
doesn't need root, only Android 12 or newer. Phones with Android 14 or newer may also have a
built-in USB webcam mode, if the maker turned it on (Pixels do).

### Is there a free, open-source alternative to DroidCam, Iriun or iVCam?

Plugcam is one. It is open source under Apache-2.0 and gives up to 4K at 30 fps, or 60 fps on phones
that support it, over USB or Wi-Fi, with no watermark, ads, time limit or account. Since version
0.4.0 it also sends the phone's microphone. See [How it compares](#how-it-compares).

### Which apps can use Plugcam Camera?

On Windows, desktop apps and browsers that use DirectShow cameras: Zoom, Discord, Telegram Desktop,
OBS, Chrome, Edge and Firefox, so browser calls such as Google Meet work too. Apps from the
Microsoft Store, like the Windows Camera app, don't see it yet; a Media Foundation camera for them
is planned. Microsoft Teams hasn't been checked yet. On Linux, Plugcam Camera is a V4L2 device
(`v4l2loopback`), so apps that read V4L2 cameras see it.

### Do I need OBS?

No. Plugcam registers its own camera, so desktop video apps see it directly. With plain scrcpy on Windows
you would capture its window in OBS and start OBS's virtual camera.

### Does Plugcam work over Wi-Fi?

Yes, since version 0.2.0. Open *Phones and Wi-Fi* and pair the phone once by QR code or a six-digit
code from *Developer options → Wireless debugging*, or press *From cable* to move a phone that is on
the cable to Wi-Fi. Paired phones connect by themselves when they show up on the network. Over
Wi-Fi the picture never falls more than about half a second behind: Plugcam skips ahead instead of
letting the delay pile up, and lowers the bit rate if the network can't keep up.

### Does Plugcam send sound?

Yes, the phone's microphone, since version 0.4.0. Press the microphone button next to the camera
button, or switch it in the tray, to send the camera only (the default), the camera and the
microphone, or the microphone alone, over USB or Wi-Fi. It is off by default, and while it is off there is no audio
overhead. On Windows the sound goes into a virtual cable: Plugcam finds one you
already have, or installs the official VB-CABLE (1.3 MB) on request, and in your apps you pick that
cable's output as the microphone (for VB-CABLE, **CABLE Output**). On Linux Plugcam adds a **"Plugcam Microphone"** device through
PipeWire or PulseAudio, with no `sudo`. It sends the phone's microphone only, not the sound your
phone plays; microphone-only mode works from Android 11 (camera capture requires Android 12 or newer).
A step-by-step guide is at [qwinty.github.io/plugcam/android-microphone](https://qwinty.github.io/plugcam/android-microphone/).

### Does Plugcam work with an iPhone, or on macOS?

No, Plugcam needs an Android phone and a PC with Windows or Linux. On a Mac with an iPhone,
Continuity Camera is built in.

### Does Plugcam work on Linux?

Yes, on 64-bit x86-64 Linux, as a `.deb` or an AppImage; see [Get started](#linux). The virtual
camera is a `v4l2loopback` device, so apps that read V4L2 cameras see it. On Linux Plugcam decodes
the video on the processor (OpenH264) instead of the graphics chip. Updates on Linux notify you:
*Update* opens the update dialog, where *Download* opens the release page on GitHub. The Linux
version is new and has had less testing than the Windows one. A standalone Linux guide is at
[qwinty.github.io/plugcam/linux](https://qwinty.github.io/plugcam/linux/).

### Which Android phones work with Plugcam?

Camera capture needs Android 12 or newer (because scrcpy can capture the camera only from Android 12 on); microphone-only mode works from Android 11.
It was built and tested with a OnePlus 11R (Android 15) and Chrome; other phones should work the
same way. Some phones list lenses they won't stream from a third-party app; Plugcam notices, hides that
lens and switches to the main camera. If your phone or app doesn't work, please
[open an issue](https://github.com/Qwinty/plugcam/issues) with the phone model and the app.
In Plugcam, **Settings → Diagnostics → Save report** makes a file to attach to it.

### Is Plugcam safe?

Yes. Plugcam has no servers and no telemetry: video and sound go only from your phone to your PC. It goes online only to check GitHub for updates (you can turn this off) and, if you ask, to download VB-CABLE from VB-Audio. Windows may show "Windows protected your PC" because Plugcam isn't code-signed yet: click **More info → Run anyway**. The code is open on [GitHub](https://github.com/Qwinty/plugcam), and the [security policy](SECURITY.md) explains how to verify a download.

## How it works

```
phone camera ─▶ scrcpy-server ─▶ adb, USB/Wi-Fi ─▶ Plugcam ─▶ "Plugcam Camera" ─▶ Zoom, OBS, …
                (H.264 in the      (TCP tunnel)      (Media Foundation     (DirectShow / Softcam
                 phone's encoder)                      or OpenH264 → frames) on Windows; v4l2loopback on Linux)
phone microphone ─▶ (same server and tunnel) ─▶ Plugcam ─▶ virtual cable (Windows) or
                                                (voice processing)   "Plugcam Microphone" (Linux)
```

Plugcam pushes `scrcpy-server` 4.1 (pinned by checksum) to the phone, starts it through adb and
reads its video stream. Windows' built-in H.264 decoder (or OpenH264 on Linux) turns the stream
into pictures, which are rotated, cropped, scaled, color-adjusted and mirrored as needed and handed
to the virtual camera. With the microphone on, the same server also streams the phone's microphone
as raw audio; Plugcam cleans it up in Rust (mono downmix, clock-drift correction, camera sync,
gain and a soft limiter) and plays it into a virtual cable on Windows or a PipeWire or PulseAudio
device on Linux. When you stop, the server exits and removes itself from the phone.

The app is written in Rust with [Tauri](https://tauri.app) and [Svelte](https://svelte.dev). The
virtual camera is a fork of [Softcam](https://github.com/tshino/softcam) on Windows and
`v4l2loopback` on Linux.

## Build from source

### Windows

You need Rust (stable), Node.js 24 with pnpm, Visual Studio 2022 or newer with the C++ desktop
workload, and adb (Android platform-tools) on PATH.

```powershell
pnpm install
.\scripts\vcam-build.ps1          # builds plugcam_cam.dll (x64 and x86)
.\scripts\vcam-register.ps1       # registers the dev build as "Plugcam Camera" (asks for admin)
pnpm tauri dev                    # runs the app
```

To build the installer: `.\scripts\stage-resources.ps1` (copies adb and the camera DLL into
`src-tauri\resources`), then `pnpm tauri build`; `.\scripts\portable.ps1` packs the portable zip
from that build. Tests: `cargo test` in `src-tauri`. Releases are built by
[.github/workflows/release.yml](.github/workflows/release.yml) when a `v*` tag is pushed.

### Linux

On Ubuntu or Debian, install the build tools and libraries, then Rust (stable) and Node.js 24
with pnpm:

```bash
sudo apt install build-essential pkg-config cmake nasm patchelf libssl-dev libxdo-dev \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev adb
pnpm install
pnpm tauri dev                    # runs the app
pnpm tauri build                  # builds the .deb and the AppImage in src-tauri/target/release/bundle
```

Tests: `cargo test` in `src-tauri`. At run time the virtual camera needs `v4l2loopback`, see
[Get started](#linux).

The design notes (in Russian) are in [docs/SPEC.md](docs/SPEC.md).

## Privacy

Plugcam has no servers and sends nothing anywhere. The video goes from the phone to your PC over
the cable or your local network and stays there. The only things it fetches from the internet are the list of releases on
GitHub, once a day, to see whether there is an update (turn it off in Settings), and — on Windows,
only when you ask Plugcam to install it — the official VB-CABLE driver package from VB-Audio. Settings are a
JSON file in `%APPDATA%\io.github.plugcam` on Windows (or in the `data` folder of the portable version), or in your user configuration folder on Linux (usually `~/.config/io.github.plugcam`).

## License

[Apache-2.0](LICENSE). Plugcam ships scrcpy-server (Apache-2.0), adb from Android platform-tools,
a fork of Softcam (MIT) on Windows, and OpenH264 (BSD-2-Clause) on Linux; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
