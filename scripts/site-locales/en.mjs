// Strings may hold trusted inline HTML. Placeholders: {version} {win} {zip} {deb} {rpm} {appImage} {date} {langs} {windowsGuide} {linuxGuide} {micGuide}.
export default {
  size: { unit: 'MB', decimal: '.', sep: ' ' },
  months: ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'],
  dateFormat: '{d} {m} {y}',

  title: 'Android Phone as a PC Webcam & Mic (Free, Open Source) | Plugcam',
  description: "Lightweight Rust desktop app (GUI) to use Android as a Windows & Linux webcam & mic (USB/Wi-Fi). Free DroidCam, Iriun & WO Mic alternative — no phone app.",
  ogTitle: 'Plugcam: Android phone as a Windows & Linux webcam and microphone',
  ogDescription: "Lightweight Rust app (USB/Wi-Fi): webcam & mic, no phone app, no OBS, no watermarks. Free & open source.",
  ldDescription: "Free, open-source lightweight Rust desktop app (GUI): Android webcam & mic for Windows and Linux over USB or Wi-Fi. No phone app, no OBS, no watermarks.",

  langLabel: 'Language',
  nav: { compare: 'Compare', faq: 'FAQ' },
  guides: {
    label: "Guides",
    windows: "Windows setup",
    linux: "Linux setup",
    mic: "Android microphone on PC",
    alt: "DroidCam & WO Mic alternative",
    trouble: "Troubleshooting",
    langNote: "",
  },

  h1: 'Your Android phone as a webcam and microphone for Windows and Linux',
  lede: "A lightweight Rust graphical desktop app (GUI) for Windows and Linux — camera, microphone or both, over USB or Wi-Fi, one button. No phone app, no command line, no OBS, no watermarks. Free, open-source alternative to DroidCam, Iriun, iVCam and WO Mic.",
  download: 'Download Plugcam',
  source: 'Source on GitHub',
  dl: {
    winExe: "Windows installer ({win})",
    winZip: "Portable .zip ({zip})",
    linDeb: "Linux .deb ({deb})",
    linRpm: "Fedora .rpm ({rpm})",
    linAppImage: "AppImage ({appImage})",
    all: "All releases & SHA-256",
    note: "Unsigned Windows binary — <a href=\"https://github.com/Qwinty/plugcam/blob/main/SECURITY.md\">verify SHA-256 first</a>; SmartScreen may warn on first run (More info → Run anyway).",
  },
  meta: 'Version {version} · {win} on Windows, {deb} .deb on Linux · Android 12+ (mic: 11+) · Apache-2.0',
  shotAlt: "Plugcam's main window with preview area and camera, microphone, lens and color controls on the right",

  why: {
    h2: 'Why Plugcam',
    sub: '"Plugcam Camera" shows up next to your other cameras in Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge and Firefox — and on installed Windows 11 builds, opt-in Windows 11 camera mode also exposes it to Windows Camera, New Microsoft Teams and Store apps.',
    cards: [
      ['Nothing on the phone', 'Plugcam runs the camera part of scrcpy over USB debugging while you stream and removes it when you stop. No APK, no root.'],
      ['USB or Wi-Fi', "Low-latency USB cable or Wi-Fi: pair the phone once by QR code or a six-digit code, or move it from the cable with one click. It reconnects on its own and stays on the phone you picked."],
      ['Up to 4K, 30 or 60 fps', "4K if the phone's camera captures it, 60 fps on phones that support it. Hardware H.264 (plus optional H.265/HEVC on supported Windows PCs); decoded on the GPU on Windows and with OpenH264 on Linux."],
      ['Phone microphone too', "Send the <a href=\"{micGuide}\">phone's microphone</a> with the camera or on its own, over USB or Wi-Fi, with a gain slider and soft limiter. Uses a virtual cable (or one-click VB-CABLE) on Windows and PipeWire or PulseAudio on Linux — no APK, no FFmpeg, no root."],
      ['Light on your PC', '5 MB of memory waiting in the tray, under 1% CPU streaming from there, and opt-in on-demand streaming on Windows so the phone stays idle until an app opens the camera. A {win} Windows installer, {deb} Linux <code>.deb</code> or {rpm} Fedora <code>.rpm</code>.'],
      ['Free for good', 'No watermarks, ads, time limits, account or telemetry. The video never leaves your PC and your local network.'],
      ['Full camera controls', 'Front or back camera and each lens, Pause video with a neutral slate, zoom, crop, 16:9 / 4:3 / 1:1 / 9:16 output shapes, flashlight, rotation, mirror, and color controls.'],
      ['Windows and Linux', 'Windows 10 and 11 (DirectShow by default + opt-in Windows 11 Media Foundation camera; installer or portable zip with one-click signed updates) and 64-bit Linux (<code>.deb</code>, <code>.rpm</code> or AppImage using <code>v4l2loopback</code>).'],
      ['13 languages', '{langs}.'],
    ],
  },

  start: {
    h2: 'Get started',
    sub: 'The first time takes three steps. After that, plug in, or just be on the same Wi-Fi, and press one button.',
    steps: [
      ['Install Plugcam', 'From the <a href="https://github.com/Qwinty/plugcam/releases/latest">latest release</a>: on Windows, run the installer or portable zip (asks for admin rights once to add the camera; <a href="{windowsGuide}">Windows setup</a>). On Linux, install the <code>.deb</code>, <code>.rpm</code> (Fedora) or AppImage plus <code>v4l2loopback</code>, then click Add camera (<a href="{linuxGuide}">Linux setup</a>).'],
      ['Turn on USB debugging', "On the phone: Settings → About phone, tap Build number seven times, then Developer options → USB debugging. Plugcam's brand-aware first-run guide tailors steps for Samsung, Xiaomi, Pixel and OnePlus."],
      ['Plug in and stream', 'Tap Allow on the phone and press Turn camera on. In your video app, pick Plugcam Camera. Want the <a href="{micGuide}">phone\'s microphone</a> too? Press the microphone button next to the camera button: on Linux it works as is, on Windows Plugcam uses a virtual cable you have or installs VB-CABLE for you. For Wi-Fi, open Phones and Wi-Fi in the side panel and pair the phone by QR code or pairing code, or press From cable.'],
    ],
  },

  alpha: 'alpha',
  compare: {
    h2: 'How it compares',
    sub: "The apps people usually try first, as of September 2026 (microphone row checked December 2026). Free tiers change often, so each name links to the vendor's own page.",
    apps: [
      ['App on the phone', 'none', 'yes', 'yes', 'yes', 'yes', 'Link to Windows'],
      ['Free picture', 'up to 4K, 30 or 60 fps', '640×480; HD has a watermark', 'up to 4K, with a watermark', 'watermark; 640×480 after the trial', 'up to 720p', '720p'],
      ['Ads', 'none', 'yes', 'yes', 'yes', 'none', 'none'],
      ['Connection', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'Wi-Fi + Bluetooth'],
      ['Phone microphone', 'yes (USB or Wi-Fi, no ads or time limit)', 'yes', 'yes', 'yes (trial limits apply)', 'yes (audio controls: macOS only)', 'no'],
      ['Open source', 'yes, Apache-2.0', 'PC client only', 'no', 'no', 'no', 'no'],
      ['Windows download', '{win}', '98 MB', '8.8 MB, needs .NET Desktop Runtime', 'about 43 MB', 'about 475 MB', 'built into Windows 11'],
    ],
    note: "Plugcam sends the phone's microphone (since 0.4.0) and offers an opt-in Windows 11 Media Foundation camera (since 0.5.0) for Windows Camera, New Microsoft Teams and Store apps.",
    projectsH2: 'Other open-source projects',
    projectsSub: "Plugcam gives Windows and Linux a minimal one-button desktop webcam and microphone app over ADB with nothing installed on the phone and no OBS in between (Telescope also offers a browser-camera mode without a phone app). Others cover older Android versions, Google Play distribution, or audio effects. scrcpy, which Plugcam builds on, is a command-line tool; Plugcam wraps its camera and mic capture in a one-button app with preview and controls. Checked against each project's README in December 2026.",
    projects: [
      ['App on the phone', 'none', 'APK (or browser camera)', 'APK', 'APK', 'app (Google Play)', 'APK', 'none'],
      ['Virtual webcam', 'yes: DirectShow (Win) + opt-in MF (Win 11), v4l2loopback (Linux)', 'yes: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'yes: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'yes, DirectShow (Windows)', 'yes, DirectShow (Windows)', 'yes, Media Foundation (Windows 11 22H2+)', 'through OBS on Windows; v4l2loopback on Linux'],
      ['Phone microphone', 'yes (VB-CABLE on Win; PipeWire/PulseAudio on Linux)', 'yes', 'yes (WASAPI / PipeWire, RNNoise)', 'no', 'no', 'no', 'audio to PC (needs virtual cable for mic)'],
      ['Connection', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi, Bluetooth (audio, Windows)', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB', 'USB, Wi-Fi'],
      ['Android', '12+ (mic: 11+)', '8.0+ (or iPhone via browser)', '8.0+', '7.0+', '8.0+', '8.0+', '12+ for the camera'],
      ['On the PC', 'simple one-button GUI with preview, controls and first-run guide (Win + Linux)', 'feature-rich GUI with Pro controls and plugins (Win + Linux)', 'Windows GUI flyout; Linux CLI & native dialogs', 'basic Windows GUI', 'Windows GUI', 'Windows tray app (alpha)', 'command line; video-only window'],
      ['Install', 'Windows installer or zip (auto-updates); Linux .deb, .rpm or AppImage', 'Windows installer or zip; Linux AppImage or tar.gz', 'Windows installer; Linux .deb, .rpm or AppImage', 'zip, then install.bat as administrator', 'Windows installer', 'zip, no installer', 'zip or winget'],
      ['License', 'Apache-2.0', 'AGPL-3.0', 'MIT', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: 'FAQ',
    sub: 'Short answers to what people ask most.',
    items: [
      ['Can I use my Android phone as a webcam on Windows or Linux without installing an app on the phone?', "Yes, that is what Plugcam does. It starts the camera part of scrcpy on the phone over USB debugging while you stream, and removes it when you stop. No APK is installed, and the phone doesn't need root, only Android 12 or newer. Phones with Android 14 or newer may also have a built-in USB webcam mode, if the maker turned it on (Pixels do)."],
      ['Is there a free, open-source alternative to DroidCam, Iriun, iVCam or WO Mic?', 'Plugcam is one. It is open source under Apache-2.0 and gives up to 4K at 30 fps, or 60 fps on phones that support it, over USB or Wi-Fi, with no watermark, ads, time limit or account. Since version 0.4.0 it also sends the phone\'s microphone. See <a href="#compare">How it compares</a>.'],
      ['Which apps can use Plugcam Camera?', 'On Windows, DirectShow works out of the box in Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge and Firefox (including Google Meet). On Windows 11 installed in <code>Program Files</code>, turn on <b>Settings → Video → Windows 11 camera</b> (one administrator prompt) to also expose <b>Plugcam Camera</b> via Media Foundation to Windows Camera, Windows Settings preview, New Microsoft Teams and other Microsoft Store apps. On Linux, Plugcam Camera is a V4L2 device (<code>v4l2loopback</code>), so apps that read V4L2 cameras see it.'],
      ['Do I need OBS?', "No. Plugcam registers its own camera, so desktop video apps see it directly. With plain scrcpy on Windows you would capture its window in OBS and start OBS's virtual camera."],
      ['Does Plugcam work over Wi-Fi?', "Yes, since version 0.2.0. Open Phones and Wi-Fi and pair the phone once by QR code or a six-digit code from Developer options → Wireless debugging, or press From cable to move a phone that is on the cable to Wi-Fi. Paired phones connect by themselves when they show up on the network. Over Wi-Fi the picture never falls more than about half a second behind: Plugcam skips ahead instead of letting the delay pile up, and lowers the bit rate if the network can't keep up."],
      ['Does Plugcam send sound?', "Yes, the phone's microphone, since version 0.4.0. Press the microphone button next to the camera button, or switch it in the tray, to send the camera only (the default), the camera and the microphone, or the microphone alone, over USB or Wi-Fi. It is off by default, and while it is off there is no audio overhead. On Windows the sound goes into a virtual cable: Plugcam finds one you already have, or installs the official VB-CABLE (1.3 MB) on request, and in your apps you pick that cable's output as the microphone (for VB-CABLE, <code>CABLE Output</code>). On Linux Plugcam adds a <code>Plugcam Microphone</code> device through PipeWire or PulseAudio, with no <code>sudo</code>. It sends the phone's microphone only, not the sound the phone plays; microphone-only mode works from Android 11 (camera capture requires Android 12 or newer). See the <a href=\"{micGuide}\">Android microphone setup guide</a>."],
      ['Does Plugcam work on Linux?', 'Yes, since version 0.3.0, on 64-bit Linux as a <code>.deb</code> package, a native Fedora <code>.rpm</code> package or an AppImage (see <a href="{linuxGuide}">Linux setup</a>). The virtual camera uses <code>v4l2loopback</code> and Plugcam can load it with one click, leaving any existing setup (such as OBS Virtual Camera) intact. Video is decoded on the CPU with OpenH264. The phone microphone appears as <code>Plugcam Microphone</code> through PipeWire or PulseAudio. Updates on Linux notify you and open the release page instead of installing themselves.'],
      ['Does Plugcam work with an iPhone, or on macOS?', 'No, Plugcam needs an Android phone and a PC with Windows or Linux. On a Mac with an iPhone, Continuity Camera is built in.'],
      ['Which Android phones work with Plugcam?', "Camera capture needs Android 12 or newer, because scrcpy can capture the camera only from Android 12 on; microphone-only mode works from Android 11. It was built and tested with a OnePlus 11R (Android 15) and Chrome; other phones should work the same way. Some phones list lenses they won't stream from a third-party app; Plugcam notices, hides that lens and switches to the main camera. If your phone or app doesn't work, please <a href=\"https://github.com/Qwinty/plugcam/issues\">open an issue</a> with the phone model and the app. In Plugcam, Settings → Diagnostics → Save report makes a file to attach to it."],
      ['Is it safe?', 'Yes. Plugcam has no servers and no telemetry: video and sound go only from your phone to your PC. It goes online only to check GitHub for updates (you can turn this off) and, if you ask, to download VB-CABLE from VB-Audio. Windows may show "Windows protected your PC" because Plugcam isn\'t code-signed yet: click <b>More info → Run anyway</b>. The code is open on <a href="https://github.com/Qwinty/plugcam">GitHub</a>, and the <a href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md">security policy</a> explains how to verify a download.'],
      ["Is Plugcam a GUI for scrcpy?", "Plugcam is a standalone graphical desktop app (GUI) with a live preview, one-button camera and microphone toggles, Pause video, lens/zoom/crop/color controls, Wi-Fi pairing and a tray icon — no command line needed for everyday use. Under the hood it uses <code>scrcpy-server</code> over ADB to capture the phone without an APK, and adds its own native Rust decoder, DirectShow / Windows 11 Media Foundation / <code>v4l2loopback</code> virtual camera and Windows/Linux virtual microphone."],
    ],
  },

  final: 'Try it with your phone',
  footer: {
    license: 'Plugcam is free software under <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, by Maxim Esipov. Built on <a href="https://github.com/Genymobile/scrcpy">scrcpy</a>, <a href="https://github.com/tshino/softcam">Softcam</a> and <a href="https://github.com/cisco/openh264">OpenH264</a>.',
    updated: 'Updated {date}',
    codeSigning: 'Code signing policy',
  },
};
