// Standalone English guide pages. Strings marked "trusted inline HTML" may hold markup;
// everything else is plain text and escaped by the generator.
// Guides hold no hardcoded release version or installer sizes: direct download links resolve
// centrally from scripts/site-locales/shared.mjs via releaseDownloads().
// Internal links are relative to /<slug>/ ("../" is the homepage).
const RELEASES_LIST = 'https://github.com/Qwinty/plugcam/releases';
const RELEASES = `${RELEASES_LIST}/latest`;
const SECURITY = 'https://github.com/Qwinty/plugcam/blob/main/SECURITY.md';

export const guides = [
  {
    slug: 'windows',
    published: '2026-12-21',
    updated: '2026-12-21',
    downloads: ['winExe', 'winZip'],
    title: 'Plugcam on Windows 10 & 11: Android Webcam & Mic Setup Guide',
    description: 'Set up Plugcam on Windows 10 & 11: installer vs portable ZIP, USB & Wi-Fi, DirectShow vs Windows 11 Media Foundation (New Teams), SmartScreen and fixes.',
    ogTitle: 'Plugcam on Windows 10 & 11: use an Android phone as a webcam and microphone',
    h1: 'Plugcam on Windows 10 & 11: Android phone as a webcam and microphone',
    lead: `Plugcam runs on 64-bit Windows 10 and 11 as a lightweight Rust graphical desktop app (GUI) via an installer or portable ZIP, with nothing installed on the phone. Use DirectShow out of the box for Zoom, Discord, OBS and browsers, or enable the opt-in Windows 11 camera mode for New Microsoft Teams and Windows Camera.`,
    llmsSummary: 'Windows 10 and 11 setup guide for Plugcam: installer vs portable ZIP, USB debugging and Wi-Fi pairing, DirectShow vs opt-in Windows 11 Media Foundation camera (New Teams, Windows Camera), on-demand streaming, troubleshooting and limitations.',
    breadcrumb: 'Windows setup',
    sections: [
      {
        id: 'install',
        h2: 'Choose installer or portable ZIP (and SmartScreen)',
        html: `
<p>Download a 64-bit Windows build from the <a href="${RELEASES}">latest release</a> (<a href="${SECURITY}">verify download</a>):</p>
<ul>
  <li><b><a href="{winExe}">Windows installer (<code>-setup.exe</code>)</a> (recommended):</b> installs for all users in <code>Program Files</code>, asks for administrator rights once to register <b>Plugcam Camera</b>, supports one-click signed auto-updates, and is required for the opt-in <b>Windows 11 camera</b> (Media Foundation) mode.</li>
  <li><b><a href="{winZip}">Portable ZIP (<code>-portable.zip</code>)</a>:</b> extract anywhere and run <code>Plugcam.exe</code>. Settings stay beside the executable in <code>data\\settings.json</code>. On first start, click <b>Add camera</b> (one administrator prompt) to register the DirectShow camera. Supports one-click signed updates, but stays on DirectShow (no Windows 11 Media Foundation DLL). Before deleting a portable folder, click <b>Settings → About → Remove Plugcam Camera from Windows</b>.</li>
</ul>
<div class="callout">
<p><b>Windows SmartScreen warning ("Windows protected your PC")?</b> Plugcam is open source and not yet signed with a paid Windows code-signing certificate, so SmartScreen warns by reputation. Verify <code>SHA256SUMS</code> first per <a href="${SECURITY}">SECURITY.md</a>, then click <b>More info → Run anyway</b>.</p>
</div>`,
      },
      {
        id: 'usb-wifi',
        h2: 'Connect your phone over USB or Wi-Fi',
        html: `
<ul>
  <li><b>USB cable (lowest latency):</b> turn on <b>Developer options → USB debugging</b> on the phone (<a href="../#start">three-step overview</a> — Plugcam's brand-aware first-run guide detects your phone by USB vendor ID and tailors steps for Samsung, Xiaomi/Redmi/POCO, Google Pixel and OnePlus/OPPO/Realme). Plug in a data-capable cable, unlock the phone, tap <b>Allow</b> (tick <i>Always allow from this computer</i>) and press <b>Turn camera on</b>. If two or more ready phones are plugged in, Plugcam asks which phone to use instead of guessing.</li>
  <li><b>Wi-Fi:</b> keep the PC and phone on the same local network (5 GHz recommended), open <b>Phones and Wi-Fi</b> in the side panel, and pair once by <b>QR code</b> or <b>6-digit pairing code</b> (<i>Developer options → Wireless debugging</i>). Paired phones reconnect on their own, stay pinned and keep delay under roughly half a second. You can also click <b>From cable</b> to move a USB-connected phone to Wi-Fi — note that <b>From cable</b> is unencrypted and ends when the phone restarts, so use it only on your own network.</li>
</ul>
<p>If Windows asks about <code>adb.exe</code> in Windows Firewall on first Wi-Fi setup, allow it on private networks.</p>`,
      },
      {
        id: 'windows-11-camera',
        h2: 'DirectShow vs Windows 11 Media Foundation (and Microsoft Teams)',
        html: `
<p>Plugcam exposes a single <b>Plugcam Camera</b> to Windows using one of two backends:</p>
<div class="table compact">
<table>
  <thead>
    <tr><th></th><th class="us">DirectShow (default)</th><th>Windows 11 camera (Media Foundation, opt-in)</th></tr>
  </thead>
  <tbody>
    <tr><th scope="row">Where it works</th><td class="us">Windows 10 &amp; 11 (installer, per-user or portable ZIP)</td><td>Windows 11 (build 22000+) installed for all users in <code>Program Files</code></td></tr>
    <tr><th scope="row">Apps that see it</th><td class="us">Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox, Google Meet</td><td>All of those (including 32-bit DirectShow apps) plus <b>New Microsoft Teams</b>, Windows Camera, Windows Settings preview and Store / UWP apps</td></tr>
    <tr><th scope="row">How to switch</th><td class="us">Active by default</td><td><b>Settings → Video → Windows 11 camera</b> (one UAC prompt, no Plugcam restart; active calls must reselect <b>Plugcam Camera</b>)</td></tr>
    <tr><th scope="row">Video features</th><td class="us">Up to 4K 30/60 fps, Pause video slate, on-demand streaming</td><td>Native NV12 up to 4K 60 fps, 16 output sizes, Pause video slate, on-demand streaming</td></tr>
  </tbody>
</table>
</div>
<p><b>Microsoft Teams tip:</b> New Microsoft Teams on Windows 11 is an MSIX/Store app that reads Media Foundation virtual cameras. Install Plugcam in <code>Program Files</code> using the installer and turn on <b>Settings → Video → Windows 11 camera</b>, then pick <b>Plugcam Camera</b> in Teams. The chosen mode is machine-wide across Windows users and survives installer upgrades. On Windows 10 or portable ZIP builds, Microsoft Teams in Chrome or Edge works with DirectShow.</p>`,
      },
      {
        id: 'mic-and-tray',
        h2: 'Phone microphone, tray and on-demand streaming',
        html: `
<ul>
  <li><b>Phone microphone:</b> click the microphone button next to the camera button (off by default, zero audio overhead). Plugcam reuses VB-CABLE, Voicemeeter or Steam Streaming Microphone if installed, or offers a one-click install of the official VB-CABLE driver after verifying VB-Audio's Authenticode signature without changing your default speakers or mic. Pick <b>CABLE Output</b> (or your cable) in Zoom, Discord, Teams or OBS. Full steps in the <a href="../android-microphone/">Android microphone guide</a>.</li>
  <li><b>Low CPU in the tray:</b> closing the window to the tray destroys the UI WebView completely while the Rust pipeline keeps streaming below 1% CPU on a typical desktop.</li>
  <li><b>On-demand streaming (opt-in):</b> turn on <b>Settings → Startup → Stream only when needed</b> to keep <b>Plugcam Camera</b> available while keeping the phone idle in the tray until a video app or the Plugcam window opens the camera. Works with both DirectShow and Windows 11 Media Foundation, preserves <b>Pause video</b> across standby, and stays always on while the phone microphone is active.</li>
  <li><b>Optional H.265 / HEVC:</b> on Windows PCs with an HEVC decoder available, <b>Settings → Video → Video codec</b> lets you switch to H.265 for sharper detail at the same bit rate, falling back to H.264 automatically if the phone does not support it.</li>
</ul>`,
      },
      {
        id: 'troubleshooting',
        h2: 'Windows troubleshooting and limitations',
        html: `
<ul>
  <li><b>Windows is blocking the camera (privacy settings):</b> if Windows camera privacy denies desktop apps access, Plugcam shows an inline recovery card with <b>Open privacy settings</b> to enable camera access and retry.</li>
  <li><b>Smart App Control on Windows 11:</b> until code signing lands, Windows 11 Smart App Control in Enforcement mode may block the unsigned Media Foundation COM DLL. Plugcam shows a recovery card with one-click <b>Use classic camera</b> to switch back to DirectShow.</li>
  <li><b>Phone not detected over USB:</b> use a data-capable cable, unlock the phone and tap <b>Allow</b>. If Windows Update did not install an ADB driver, install the <a href="https://developer.android.com/studio/run/win-usb">Google USB Driver</a> or your phone maker's USB driver. If an antivirus quarantined <code>adb.exe</code>, restore it or reinstall Plugcam.</li>
  <li><b>Phone not found over Wi-Fi:</b> allow <code>adb.exe</code> on private networks in Windows Firewall, disable a VPN on the phone while pairing (or enter the phone's Wi-Fi IP with the Wireless debugging port), and avoid guest Wi-Fi with AP isolation or a phone hotspot.</li>
  <li><b>Honest limitations:</b> camera capture requires Android 12+ (microphone-only works on Android 11+); iPhone and macOS are not supported; Windows releases target 64-bit x86-64 Windows 10 and 11; Windows 10, per-user installs and portable ZIP builds stay on DirectShow; Windows binaries are currently unsigned (see <a href="${SECURITY}">SECURITY.md</a>).</li>
</ul>
<p>More fixes for audio, lenses, OBS and Wi-Fi lag live in <a href="../troubleshooting/">Troubleshooting &amp; compatibility</a>. Looking for Linux instead? See the <a href="../linux/">Linux setup guide</a>, or compare features in the <a href="../droidcam-alternative/">DroidCam &amp; WO Mic comparison</a>. Still stuck? Save a file via <b>Settings → Diagnostics → Save report</b> and attach it to a <a href="https://github.com/Qwinty/plugcam/issues">GitHub issue</a>.</p>`,
      },
    ],
    faq: [
      ['Should I use the Windows installer or the portable ZIP?', 'Use the Windows installer (-setup.exe) if you want the opt-in Windows 11 camera mode for New Microsoft Teams and Windows Camera. Use the portable ZIP if you prefer keeping settings next to Plugcam.exe and only need DirectShow apps such as Zoom, Discord, OBS and browsers.'],
      ['How do I use Plugcam with New Microsoft Teams or Windows Camera?', 'Install Plugcam for all users in Program Files on Windows 11, open Settings → Video → Windows 11 camera, and allow the one-time administrator prompt. Active calls must reselect Plugcam Camera. On Windows 10 or portable builds, use Microsoft Teams in Chrome or Edge.'],
      ['Why does Windows SmartScreen warn when I run Plugcam?', 'Plugcam is open source and not yet signed with a paid Windows code-signing certificate, so SmartScreen warns by reputation. Verify your download against SHA256SUMS as described in SECURITY.md, then click More info → Run anyway.'],
      ['Does Plugcam work on Windows 10?', 'Yes, on 64-bit Windows 10 with the default DirectShow virtual camera, which works in Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox and Google Meet. Only the opt-in Media Foundation camera mode requires Windows 11.'],
    ],
  },
  {
    slug: 'android-microphone',
    published: '2026-12-11',
    updated: '2026-12-21',
    downloads: ['winExe', 'linDeb', 'linRpm', 'linAppImage'],
    title: 'Android Phone as a PC Microphone, No App | Plugcam',
    description: 'Use an Android phone as a Windows or Linux microphone over USB or Wi-Fi with Plugcam. No app on the phone, no ads or time limits. Free, open source.',
    ogTitle: 'Use your Android phone as a PC microphone with no app on the phone',
    h1: 'Use your Android phone as a PC microphone, with no app on the phone',
    lead: `Plugcam sends your phone's microphone to Windows or Linux over USB or Wi-Fi, alone or together with the camera. Nothing is installed on the phone. Microphone-only mode needs Android 11 or newer; with the camera, Android 12 or newer.`,
    llmsSummary: 'How to use an Android phone as a Windows or Linux PC microphone over USB or Wi-Fi with Plugcam, with no app on the phone, plus a comparison with WO Mic and AudioRelay.',
    breadcrumb: 'Android microphone',
    sections: [
      {
        id: 'how-it-works',
        h2: 'How it works',
        html: `
<p>Plugcam has separate camera and microphone buttons, in the window and in the tray. Use either or both; with the microphone off there is no audio overhead. You get a gain slider with a limiter so loud peaks don't clip, and a choice of phone mic preset. Plugcam sends the phone's microphone only, not sounds the phone plays.</p>`,
      },
      {
        id: 'windows',
        h2: 'Windows setup',
        html: `
<p>Windows has no built-in virtual microphone, so Plugcam sends your voice into a virtual audio cable.</p>
<ol>
  <li><a href="{winExe}">Install Plugcam for Windows</a> (or get another package from the <a href="${RELEASES}">latest release</a>; <a href="${SECURITY}">verify download</a>) and connect the phone by USB or Wi-Fi. For installer vs portable ZIP and Windows 11 camera options, see the <a href="../windows/">Windows setup guide</a>.</li>
  <li>Click the microphone button. If you have VB-CABLE, Voicemeeter or Steam Streaming Microphone, Plugcam uses it. If not, it offers to install the free VB-CABLE driver. Your speakers and default mic stay as they are; Windows may ask for a restart.</li>
  <li>Leave the camera off for microphone only, or turn it on for both.</li>
  <li>In Zoom, Discord, OBS or your browser, pick <b>CABLE Output</b> (or your own cable) as the microphone.</li>
  <li>Speak and watch the level in Settings → Microphone. Adjust the gain if needed.</li>
</ol>
<p>If another app is using the cable, Plugcam warns you instead of playing your voice through your speakers.</p>
<p><b>Discord, Zoom and OBS tips:</b> pick <b>CABLE Output</b> (Windows) or <b>Plugcam Microphone</b> (Linux) as your input device. In Discord, Krisp noise suppression works on top of Plugcam's gain and soft limiter; in OBS, add it as an <b>Audio Input Capture</b> source. If an app still gets no audio, see <a href="../troubleshooting/#no-audio-discord">microphone troubleshooting</a>.</p>`,
      },
      {
        id: 'linux',
        h2: 'Linux setup',
        html: `
<p>On Linux the microphone needs no <code>sudo</code> or DKMS: it appears as <code>Plugcam Microphone</code> through PipeWire or PulseAudio. Click the microphone button, then pick it in your call app.</p>
<p>For the <code>.deb</code>, <code>.rpm</code> or AppImage setup, see the <a href="../linux/">Linux setup guide</a>.</p>`,
      },
      {
        id: 'connection',
        h2: 'USB or Wi-Fi',
        html: `
<ul>
  <li><b>USB cable.</b> Turn on Developer options → USB debugging on the phone, plug in a data cable and tap <b>Allow</b>.</li>
  <li><b>Wi-Fi.</b> With the phone on the same network, open <b>Phones and Wi-Fi</b> in Plugcam and pair once by QR code or six-digit code (Developer options → Wireless debugging). Paired phones reconnect on their own.</li>
</ul>
<p>A low-latency USB data cable is steadier for long recordings and podcasts; Wi-Fi saves a cable for quick calls.</p>`,
      },
      {
        id: 'compare',
        h2: 'How Plugcam compares to WO Mic and AudioRelay',
        html: `
<p>The two apps people usually try first for a phone microphone, checked in December 2026. Each name links to the vendor's page because free tiers and platforms change.</p>
<div class="table compact">
<table>
  <thead>
    <tr><th></th><th class="us">Plugcam</th><th><a href="https://wolicheng.com/womic/">WO Mic</a></th><th><a href="https://audiorelay.net/">AudioRelay</a></th></tr>
  </thead>
  <tbody>
    <tr><th scope="row">App on the phone</th><td class="us">none</td><td>yes (Android or iOS)</td><td>yes (Android 5+)</td></tr>
    <tr><th scope="row">PC</th><td class="us">Windows 10/11, Linux (x64)</td><td>Windows only (Linux dropped)</td><td>Windows, Linux, macOS</td></tr>
    <tr><th scope="row">Connection</th><td class="us">USB, Wi-Fi</td><td>USB, Wi-Fi, Wi-Fi Direct, Bluetooth</td><td>Wi-Fi, USB tethering</td></tr>
    <tr><th scope="row">Virtual mic on the PC</th><td class="us">uses your cable or installs VB-CABLE; Linux: built in, no <code>sudo</code></td><td>own kernel driver</td><td>bundled on Windows; manual PulseAudio setup on Linux</td></tr>
    <tr><th scope="row">Limits and ads</th><td class="us">no ads, no time limits</td><td>freeware</td><td>ads and mic time limits on free tier</td></tr>
    <tr><th scope="row">Also sends</th><td class="us">optional phone camera as a webcam</td><td>microphone</td><td>PC audio to the phone as well</td></tr>
    <tr><th scope="row">Android</th><td class="us">11+ for microphone only, 12+ with camera</td><td>older Android supported</td><td>5+</td></tr>
    <tr><th scope="row">Source</th><td class="us">open, Apache-2.0</td><td>closed, freeware</td><td>closed</td></tr>
  </tbody>
</table>
</div>
<p class="note">Where the others are stronger: WO Mic works over Bluetooth and on older phones, and AudioRelay also plays your PC's sound on the phone and runs on macOS and Android 5+. Choose Plugcam if you want nothing installed on the phone, a microphone on Linux that needs no root, or the camera and microphone in one app. For the broader webcam and microphone breakdown, see the <a href="../droidcam-alternative/#mic-apps">DroidCam &amp; WO Mic comparison</a>.</p>`,
      },
    ],
    faq: [
      ['Do I need an app on my Android phone?', 'No. Plugcam runs a small server on the phone over USB debugging while you stream and removes it when you stop. No APK is installed and the phone does not need root.'],
      ['Do I need VB-CABLE if I already use Voicemeeter or Steam Streaming Microphone?', 'No. Plugcam uses an existing virtual cable and plays the voice into it; pick that cable\'s output as the microphone in your app. The VB-CABLE install is offered only when there is no cable yet.'],
      ['Is it free? Are there ads or time limits?', 'Free and open source under Apache-2.0, with no ads, no time limits, no account and no telemetry.'],
    ],
  },
  {
    slug: 'linux',
    published: '2026-12-11',
    updated: '2026-12-21',
    downloads: ['linDeb', 'linRpm', 'linAppImage'],
    title: 'Android Phone as a Webcam on Linux (v4l2loopback GUI) | Plugcam',
    description: 'Graphical desktop app (GUI) to use an Android phone as a Linux webcam and mic via v4l2loopback and PipeWire/PulseAudio: .deb, .rpm (Fedora) and AppImage.',
    ogTitle: 'Android phone as a webcam on Linux — v4l2loopback GUI & mic setup',
    h1: 'Android phone as a webcam on Linux (v4l2loopback GUI)',
    lead: `Plugcam is a lightweight Rust graphical desktop app (GUI) for 64-bit x86-64 Linux that turns an Android phone into a <code>v4l2loopback</code> webcam and PipeWire/PulseAudio microphone over USB or Wi-Fi — with no phone app and no command line needed for everyday use. Install it as a <code>.deb</code>, a native Fedora <code>.rpm</code>, or an AppImage.`,
    llmsSummary: 'Linux install and troubleshooting guide for Plugcam (v4l2loopback GUI): .deb, .rpm (Fedora) and AppImage, v4l2loopback virtual camera, Secure Boot and MOK, permissions, and the PipeWire or PulseAudio phone microphone.',
    breadcrumb: 'Linux setup',
    sections: [
      {
        id: 'install',
        h2: 'Choose your package: .deb, .rpm or AppImage',
        html: `
<p>Download an x86-64 package directly below or from the <a href="${RELEASES}">latest release</a> (<a href="${SECURITY}">verify download</a>):</p>
<ul>
  <li><b><a href="{linDeb}"><code>.deb</code></a></b> is the light package for Debian, Ubuntu and related distros. Installing it pulls in <code>adb</code> and its udev rules:</li>
</ul>
<pre><code>sudo apt install ./Plugcam_*_amd64.deb</code></pre>
<ul>
  <li><b><a href="{linRpm}"><code>.rpm</code></a></b> is the native package for Fedora. Installing it pulls in <code>android-tools</code> and udev rules:</li>
</ul>
<pre><code>sudo dnf install ./Plugcam-*.x86_64.rpm</code></pre>
<ul>
  <li><b><a href="{linAppImage}"><code>.AppImage</code></a></b> bundles WebKitGTK and works on Arch and other distros. Make it executable and open it:</li>
</ul>
<pre><code>chmod +x Plugcam_*.AppImage
./Plugcam_*.AppImage</code></pre>
<p>The AppImage doesn't bring <code>adb</code>, so install it yourself:</p>
<pre><code>sudo apt install adb            # Debian, Ubuntu
sudo dnf install android-tools  # Fedora
sudo pacman -S android-tools    # Arch</code></pre>`,
      },
      {
        id: 'v4l2loopback',
        h2: 'Virtual camera: v4l2loopback and Secure Boot',
        html: `
<p>Plugcam Camera is a V4L2 device made by the <code>v4l2loopback</code> kernel module, so any app that reads V4L2 cameras can see it. Install the module for your distro:</p>
<pre><code>sudo apt install v4l2loopback-dkms   # Debian, Ubuntu</code></pre>
<ul>
  <li><b>Arch:</b> install <code>v4l2loopback-dkms</code> from Extra together with the matching kernel headers, such as <code>linux-headers</code>.</li>
  <li><b>Fedora:</b> install <code>v4l2loopback</code> from RPM Fusion.</li>
</ul>
<p>If no virtual camera is loaded yet, Plugcam shows a <b>Set up the virtual camera</b> card. Click <b>Add camera</b> and enter your password. To load the module by hand instead:</p>
<pre><code>sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1</code></pre>
<p><b>Using Plugcam with OBS Studio.</b> Add <b>Plugcam Camera</b> directly as a Video Capture Device (V4L2) source in OBS — no window capture or OBS Virtual Camera is needed. If <code>v4l2loopback</code> already has an active device such as <code>OBS Virtual Camera</code>, Plugcam reuses it once it is free: stop OBS Virtual Camera output first, then pick that device in your video app.</p>
<div class="callout">
<p><b>Secure Boot on?</b> A DKMS module has to be signed before the kernel will load it. When <code>apt</code> installs <code>v4l2loopback-dkms</code> it offers to enroll a key (MOK). Finish the enrollment at the next reboot, or <code>v4l2loopback</code> will refuse to load.</p>
</div>
<p>Once the virtual camera is ready, <a href="../#start">turn on USB debugging</a> on the phone, plug it in, tap <b>Allow</b> and press <b>Turn camera on</b>. Wi-Fi pairing works the same as on Windows (see the <a href="../windows/">Windows setup guide</a> if you also run Windows).</p>`,
      },
      {
        id: 'permissions',
        h2: 'Permissions and desktop integration',
        html: `
<ul>
  <li><b>An app can't open <code>/dev/video*</code>.</b> Add yourself to the <code>video</code> group and log in again:</li>
</ul>
<pre><code>sudo usermod -aG video $USER</code></pre>
<ul>
  <li><b>No tray icon on GNOME.</b> GNOME shows no tray icons by default. Install the AppIndicator extension to get Plugcam's.</li>
  <li><b>Blank or missing window.</b> Try launching Plugcam with <code>WEBKIT_DISABLE_DMABUF_RENDERER=1</code>, especially on NVIDIA with Wayland.</li>
  <li><b>AppImage autostart.</b> The autostart entry points to where the file is now, so if you move the AppImage, switch autostart off and on again.</li>
</ul>`,
      },
      {
        id: 'microphone',
        h2: 'Phone microphone on Linux',
        html: `
<p>Click the microphone button to turn it on, then pick <b>Plugcam Microphone</b> in your call app. It uses PipeWire or PulseAudio and needs no <code>sudo</code> or DKMS.</p>
<p>For modes, gain and presets, see the <a href="../android-microphone/">Android microphone guide</a>.</p>`,
      },
      {
        id: 'updates',
        h2: 'Updates and uninstall cleanup',
        html: `
<p>On Linux, Plugcam only notifies you: <b>Download</b> opens the <a href="${RELEASES}">release page</a>. Install the new <code>.deb</code> with <code>apt</code>, the <code>.rpm</code> with <code>dnf</code>, or replace the AppImage yourself.</p>
<p>After removing the AppImage, also remove the camera setup files it created:</p>
<pre><code>sudo rm -f /etc/modprobe.d/plugcam.conf /etc/modules-load.d/plugcam.conf</code></pre>
<p>Plugcam on Linux is newer than the Windows version. For Secure Boot/MOK, USB detection, Wi-Fi lag or Wayland fixes, check the <a href="../troubleshooting/#linux-secure-boot">Troubleshooting &amp; compatibility guide</a>. If something still doesn't work, <a href="https://github.com/Qwinty/plugcam/issues">open an issue</a> with your distro and phone model; Settings → Diagnostics → Save report makes a file to attach.</p>`,
      },
    ],
    faq: [
      ['Does the phone microphone need PipeWire or PulseAudio?', 'One of them. Plugcam creates Plugcam Microphone through PipeWire, and falls back to PulseAudio if PipeWire isn\'t there. It needs no sudo and no DKMS.'],
      ['Is video decoded on the GPU on Linux?', 'No. On Linux, Plugcam decodes the phone\'s H.264 video on the CPU with OpenH264, not the GPU.'],
      ['Can Plugcam share the virtual camera with OBS Virtual Camera?', 'Yes. If v4l2loopback already has a device such as OBS Virtual Camera, Plugcam reuses it once it is free. Stop OBS Virtual Camera output first if OBS is streaming to it.'],
    ],
  },
  {
    slug: 'droidcam-alternative',
    published: '2026-12-16',
    updated: '2026-12-21',
    downloads: ['winExe', 'linDeb', 'linRpm', 'linAppImage'],
    title: 'Plugcam vs DroidCam, Iriun, iVCam, Camo, WO Mic & AudioRelay',
    description: 'Compare Plugcam (free, lightweight Rust desktop app) with DroidCam, Iriun, iVCam, Camo, WO Mic & AudioRelay. No phone APK, no OBS, no watermarks.',
    ogTitle: 'Plugcam vs DroidCam, Iriun, iVCam, WO Mic & AudioRelay (open-source comparison)',
    h1: 'Free, open-source alternative to DroidCam, Iriun, iVCam and WO Mic',
    lead: `Plugcam is a lightweight Rust graphical desktop app (GUI) for Windows and Linux that turns an Android phone into a webcam and microphone over low-latency USB or Wi-Fi — with no companion APK on the phone, no OBS, no ads and no watermarks. Here is how it compares to the commercial and open-source tools people usually try first, including what changes when you switch and where the others are stronger.`,
    llmsSummary: 'Honest comparison and switching guide for Plugcam vs DroidCam, Iriun, iVCam, Camo, Phone Link, WO Mic, AudioRelay, Telescope, Owlmic, VCamdroid, Android Webcam Project, BestCam and scrcpy, including tradeoffs.',
    breadcrumb: 'DroidCam & WO Mic alternative',
    sections: [
      {
        id: 'summary',
        h2: 'What makes Plugcam different',
        html: `
<ul>
  <li><b>Lightweight Rust desktop app (GUI), not a CLI tool.</b> Built in Rust with Tauri v2: one button for the camera, one for the microphone, live preview, lens/zoom/crop/color controls, a first-run guide and tray controls — no terminal commands needed for everyday use.</li>
  <li><b>Nothing installed on the phone.</b> Instead of a Play Store companion app, Plugcam runs a checksum-pinned <code>scrcpy-server</code> over ADB while you stream and removes it when you stop. No APK, no root.</li>
  <li><b>Webcam and microphone in one app.</b> Direct virtual camera (DirectShow on Windows, optional Media Foundation on installed Windows 11 for Windows Camera / New Teams / Store apps — see the <a href="../windows/">Windows setup guide</a> — and <code>v4l2loopback</code> on Linux — see the <a href="../linux/">Linux setup guide</a>) plus phone microphone over low-latency USB or Wi-Fi and Pause video with a neutral slate. Works straight inside Zoom, Discord and OBS with no OBS window capture needed.</li>
  <li><b>Free and open source (Apache-2.0).</b> Up to 4K 30/60 fps (whatever the phone's camera exposes), no watermark, no ads, no time limit, no account and no telemetry. <a href="${RELEASES}">Download latest release</a> (<a href="${SECURITY}">verify download</a>).</li>
</ul>`,
      },
      {
        id: 'webcam-apps',
        h2: 'Plugcam vs DroidCam, Iriun, iVCam and Camo',
        html: `
<p>Free tiers change often, so each name links to the vendor's own page (webcam limits checked September 2026; microphone support checked December 2026).</p>
<div class="table">
<table>
  <thead>
    <tr><th></th><th class="us">Plugcam</th><th><a href="https://droidcam.app/">DroidCam</a></th><th><a href="https://iriun.com/">Iriun</a></th><th><a href="https://www.e2esoft.com/ivcam/">iVCam</a></th><th><a href="https://camo.com/pricing">Camo</a></th></tr>
  </thead>
  <tbody>
    <tr><th scope="row">Phone app required</th><td class="us">none</td><td>yes</td><td>yes</td><td>yes</td><td>yes</td></tr>
    <tr><th scope="row">Free picture</th><td class="us">up to 4K, 30 or 60 fps</td><td>640×480; HD has a watermark</td><td>up to 4K, with a watermark</td><td>watermark; 640×480 after trial</td><td>up to 720p</td></tr>
    <tr><th scope="row">Ads</th><td class="us">none</td><td>yes</td><td>yes</td><td>yes</td><td>none</td></tr>
    <tr><th scope="row">Phone microphone</th><td class="us">yes, USB or Wi-Fi (no ads or limit)</td><td>yes</td><td>yes</td><td>yes (trial limits apply)</td><td>yes (audio controls: macOS only)</td></tr>
    <tr><th scope="row">Desktop OS</th><td class="us">Windows 10/11, Linux (x64)</td><td>Windows, Linux</td><td>Windows, macOS, Linux</td><td>Windows</td><td>Windows, macOS</td></tr>
    <tr><th scope="row">Open source</th><td class="us">yes, Apache-2.0</td><td>PC client only</td><td>no</td><td>no</td><td>no</td></tr>
  </tbody>
</table>
</div>`,
      },
      {
        id: 'mic-apps',
        h2: 'Plugcam vs WO Mic and AudioRelay (phone microphone)',
        html: `
<p>If you mainly want a phone microphone without ads, session limits or closed kernel drivers, see the dedicated <a href="../android-microphone/">Android microphone setup guide</a>. Short summary:</p>
<div class="table compact">
<table>
  <thead>
    <tr><th></th><th class="us">Plugcam</th><th><a href="https://wolicheng.com/womic/">WO Mic</a></th><th><a href="https://audiorelay.net/">AudioRelay</a></th></tr>
  </thead>
  <tbody>
    <tr><th scope="row">Phone app</th><td class="us">none</td><td>yes</td><td>yes</td></tr>
    <tr><th scope="row">PC platforms</th><td class="us">Windows 10/11, Linux</td><td>Windows only (Linux dropped)</td><td>Windows, Linux, macOS</td></tr>
    <tr><th scope="row">Limits &amp; ads</th><td class="us">none</td><td>freeware (closed driver)</td><td>ads and mic time limits on free tier</td></tr>
    <tr><th scope="row">Open source</th><td class="us">yes, Apache-2.0</td><td>no</td><td>no</td></tr>
  </tbody>
</table>
</div>`,
      },
      {
        id: 'open-source',
        h2: 'Plugcam vs other open-source projects (scrcpy, Telescope, Owlmic, VCamdroid, AWP, BestCam)',
        html: `
<ul>
  <li><b><a href="https://github.com/Genymobile/scrcpy">scrcpy</a>:</b> the command-line tool Plugcam builds on. Plain <code>scrcpy</code> has no GUI controls and on Windows needs OBS (or another window-capture tool) to appear as a webcam. Plugcam wraps camera &amp; mic capture in a minimal desktop GUI with a native virtual camera and virtual microphone.</li>
  <li><b><a href="https://github.com/LunarKittyy/Telescope">Telescope</a>:</b> a feature-rich Rust app for Windows and Linux with Pro camera controls, multi-phone support, plugins and Windows 11 Media Foundation output, licensed under AGPL-3.0. It requires a companion APK (or browser camera) and ships a larger setup with optional ML packs.</li>
  <li><b><a href="https://github.com/diveshpatil9104/owlmic">Owlmic</a>:</b> a compact MIT-licensed Rust tool focused on phone microphone (RNNoise, AEC, plus Windows-only Bluetooth audio backup) and 1080p60 webcam on Windows and Linux. It requires a companion APK and uses a CLI/dialog workflow on Linux rather than a full desktop GUI.</li>
  <li><b><a href="https://github.com/darusc/VCamdroid">VCamdroid</a> &amp; <a href="https://github.com/soubhagyajit/Android-Webcam-Project">Android Webcam Project</a>:</b> both are Windows-only open-source webcams supporting older Android phones (7.0+ / 8.0+) without phone microphone support; both require a companion phone app (VCamdroid also installs via a manual zip and administrator <code>install.bat</code>).</li>
  <li><b><a href="https://github.com/OneLimeStudio/BestCam">BestCam</a> (alpha):</b> supports Windows 11 Media Foundation virtual camera (seen by Microsoft Store apps) via a Windows tray app distributed as a ZIP without an installer, but requires a phone app and USB only.</li>
</ul>`,
      },
      {
        id: 'switching',
        h2: 'Switching from DroidCam, Iriun, Camo, Phone Link or WO Mic',
        html: `
<p>What actually changes in day-to-day use when you move from another phone-camera or phone-mic app to Plugcam:</p>
<ul>
  <li><b>From DroidCam, Iriun or iVCam:</b> uninstall the companion app on your phone and turn on USB debugging once. You get up to 4K 30/60 fps with no watermark, no ads and no Pro paywall, over low-latency USB or Wi-Fi. Keep DroidCam or Iriun if you need iPhone, macOS or Android 11 and older for video.</li>
  <li><b>From Camo:</b> Plugcam unlocks 1080p/4K, 60 fps, zoom, crop, color controls and phone microphone on Windows and Linux for free (Camo's free tier stops at 720p and limits audio controls to macOS). Keep Camo if you rely on iOS/macOS or studio effects such as portrait blur.</li>
  <li><b>From Windows Phone Link:</b> Phone Link is built into Windows 11 but caps video at 720p, requires Link to Windows on the phone, skips the phone microphone and connects only over Wi-Fi/Bluetooth. Plugcam adds low-latency USB, 4K/60 fps, lens switching, zoom, crop, phone mic and Linux support; on installed Windows 11 builds, opt-in <b>Windows 11 camera</b> mode also makes Plugcam visible in Windows Camera and New Teams.</li>
  <li><b>From WO Mic or AudioRelay:</b> no phone APK, no closed kernel audio driver and no free-tier session limit. Plugcam reuses VB-CABLE, Voicemeeter or Steam Streaming Microphone on Windows (or installs the signed official VB-CABLE on request) and creates <code>Plugcam Microphone</code> via PipeWire or PulseAudio on Linux with no <code>sudo</code>. Keep WO Mic for Bluetooth or older Android phones, or AudioRelay to stream PC audio back to your phone.</li>
</ul>`,
      },
      {
        id: 'when-not',
        h2: 'Honest limitations: when another tool fits better',
        html: `
<ul>
  <li><b>Older Android phones:</b> camera capture needs Android 12+ (upstream <code>scrcpy</code> requirement); microphone-only mode works from Android 11. For older versions, use VCamdroid (Android 7+), Android Webcam Project (Android 8+) or DroidCam.</li>
  <li><b>iPhone or macOS:</b> Plugcam is Android + Windows/Linux only. On macOS with an iPhone, use Apple Continuity Camera; on Windows with an iPhone, try Camo, Iriun or DroidCam.</li>
  <li><b>Microsoft Store / UWP camera apps on Windows 10 or portable builds:</b> On installed Windows 11 builds (<code>Program Files</code>), enable <b>Settings → Video → Windows 11 camera</b> to use Plugcam in Windows Camera, New Microsoft Teams and Store apps. Windows 10 and portable ZIP builds stay on DirectShow (Zoom, Discord, OBS, Telegram Desktop, Chrome, Edge, Firefox and Google Meet). See <a href="../troubleshooting/">Troubleshooting</a> for details.</li>
  <li><b>Built-in Android 14+ USB webcam mode:</b> Pixel phones (and some other Android 14+ devices) include a basic USB webcam mode with zero PC software. Plugcam is still useful when you want Wi-Fi, microphone forwarding, lens switching, zoom, crop or color controls.</li>
</ul>`,
      },
    ],
    faq: [
      ['Is Plugcam really free without a watermark?', 'Yes. Plugcam is open source under Apache-2.0 with no paid tier, no watermark, no ads, no time limit and no account.'],
      ['Is Plugcam a command-line tool like scrcpy?', 'No. Plugcam is a graphical desktop app (GUI) with a preview window, one-button camera and microphone toggles, lens/zoom/crop/color controls and Wi-Fi pairing. It uses scrcpy-server internally over ADB so you do not need an APK on the phone.'],
      ['Does Plugcam replace WO Mic as well as DroidCam?', 'For Android 11+ phones on Windows or Linux over USB or Wi-Fi, yes: Plugcam can stream the phone microphone on its own or together with the camera, with no phone app, ads or session limit. WO Mic still supports Bluetooth and older Android versions.'],
      ['Does Plugcam work on Linux?', 'Yes, on 64-bit x86-64 Linux via .deb, .rpm (Fedora) or AppImage, using v4l2loopback for the camera and PipeWire or PulseAudio for the microphone.'],
    ],
  },
  {
    slug: 'troubleshooting',
    published: '2026-12-16',
    updated: '2026-12-21',
    downloads: ['winExe', 'linDeb', 'linRpm', 'linAppImage'],
    title: 'Plugcam troubleshooting & compatibility guide (Windows & Linux)',
    description: 'Fix Plugcam issues on Windows & Linux: Windows Camera/UWP vs DirectShow, Discord/Zoom audio, VB-CABLE, v4l2loopback Secure Boot, USB, Wi-Fi lag & SmartScreen.',
    ogTitle: 'Plugcam troubleshooting & compatibility (Windows and Linux)',
    h1: 'Plugcam troubleshooting and compatibility',
    lead: `Quick fixes for the most common camera, microphone, USB, Wi-Fi and Linux setup issues. If your case is not listed, open Plugcam → Settings → Diagnostics → Save report and attach it to a <a href="https://github.com/Qwinty/plugcam/issues">GitHub issue</a>. <a href="${RELEASES}">Latest release</a> (<a href="${SECURITY}">verify download</a>).`,
    llmsSummary: 'Symptom-by-symptom troubleshooting and compatibility guide for Plugcam: Microsoft Store/Windows Camera vs DirectShow, Discord/Zoom audio & VB-CABLE, Linux v4l2loopback Secure Boot/MOK, USB detection, Wi-Fi lag, SmartScreen and broken Android lenses.',
    breadcrumb: 'Troubleshooting',
    sections: [
      {
        id: 'windows-camera-uwp',
        h2: 'Windows Camera or Microsoft Store apps do not see Plugcam Camera',
        html: `
<p>By default on Windows, Plugcam registers a <b>DirectShow</b> virtual camera for classic desktop apps and browsers (<b>Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox</b> and web calls such as Google Meet).</p>
<p>Microsoft Store / UWP apps (including Windows Camera, Windows Settings preview and New Microsoft Teams) read Media Foundation virtual cameras. On <b>Windows 11</b> with Plugcam installed for all users in <code>Program Files</code>, turn on <b>Settings → Video → Windows 11 camera</b> (one administrator prompt, no app restart; active calls must reselect <b>Plugcam Camera</b>). Windows 10, per-user installs and portable ZIP builds stay on DirectShow.</p>
<p>If Windows camera privacy blocks access or Smart App Control rejects the unsigned Media Foundation DLL, Plugcam shows a recovery card to open Windows privacy settings or switch back to the classic camera in one click. If desktop apps do not list <b>Plugcam Camera</b> after installing, re-run the installer (or the portable setup step once as administrator). Full steps in the <a href="../windows/#windows-11-camera">Windows setup guide</a>.</p>`,
      },
      {
        id: 'no-audio-discord',
        h2: 'Discord or Zoom sees the camera, but there is no microphone sound',
        html: `
<ul>
  <li><b>Check the mic toggle in Plugcam.</b> The phone microphone is off by default. Click the microphone button next to the camera button (or toggle it in the tray).</li>
  <li><b>Windows — pick the virtual cable output:</b> Plugcam sends audio into a virtual audio cable (VB-CABLE, Voicemeeter or Steam Streaming Microphone). In Discord, Zoom or OBS, choose <b>CABLE Output</b> (for VB-CABLE) or your cable's output device as the input microphone — not your regular headset mic.</li>
  <li><b>Windows — cable busy or restart needed:</b> After installing VB-CABLE for the first time, Windows may need a reboot before apps see <code>CABLE Output</code>. If another app holds the cable exclusively, Plugcam warns instead of playing to your speakers.</li>
  <li><b>Linux:</b> Pick <b>Plugcam Microphone</b> in your call app (created automatically through PipeWire or PulseAudio, no <code>sudo</code>).</li>
  <li><b>Check Android version &amp; gain:</b> Microphone capture needs Android 11+ (camera needs 12+). Open Settings → Microphone in Plugcam and watch the level meter while speaking. See the <a href="../android-microphone/">Android microphone guide</a>.</li>
</ul>`,
      },
      {
        id: 'linux-secure-boot',
        h2: 'Linux: v4l2loopback fails to load (Secure Boot / MOK) or /dev/video* denied',
        html: `
<ul>
  <li><b>Secure Boot enabled:</b> <code>v4l2loopback-dkms</code> is an out-of-tree kernel module and must be signed before the kernel will load it. Complete the Machine Owner Key (MOK) enrollment prompt on the next reboot after installing <code>v4l2loopback-dkms</code>.</li>
  <li><b>Permission denied on <code>/dev/video*</code>:</b> Add your user to the <code>video</code> group and log out and back in:
  <pre><code>sudo usermod -aG video $USER</code></pre></li>
  <li><b>OBS Virtual Camera conflict:</b> If OBS Virtual Camera is already active on the <code>v4l2loopback</code> device, stop OBS's virtual camera output first — Plugcam reuses the device once free.</li>
  <li><b>AppImage missing <code>adb</code>:</b> The <code>.deb</code> package installs <code>adb</code> and the <code>.rpm</code> package installs <code>android-tools</code> automatically, while the AppImage requires installing <code>adb</code> / <code>android-tools</code> via your distro package manager. Full steps in the <a href="../linux/">Linux setup guide</a>.</li>
</ul>`,
      },
      {
        id: 'usb-not-detected',
        h2: 'Phone is not detected over USB',
        html: `
<ol>
  <li>Enable <b>Developer options → USB debugging</b> on the phone.</li>
  <li>Use a <b>data-capable USB cable</b> (many cheap charging cables lack data wires) and plug directly into a PC port.</li>
  <li>Unlock the phone screen and tap <b>Allow</b> on the USB debugging RSA prompt.</li>
  <li><b>Windows:</b> if the phone still does not show up in ADB, install the <a href="https://developer.android.com/studio/run/win-usb">Google USB Driver</a> or your phone maker's USB driver.</li>
</ol>`,
      },
      {
        id: 'wifi-issues',
        h2: 'Wi-Fi pairing fails or video lags',
        html: `
<ul>
  <li><b>Same network, no AP isolation:</b> The PC and phone must be on the same local subnet. Guest Wi-Fi or corporate networks often block peer-to-peer mDNS/TCP connections.</li>
  <li><b>Pairing code:</b> Open Developer options → <b>Wireless debugging</b> on the phone (stay on the pairing dialog while scanning the QR code or typing the 6-digit code), or connect once by USB and click <b>From cable</b>.</li>
  <li><b>Latency on weak Wi-Fi:</b> Plugcam drops stale frames so delay stays under roughly half a second, and lowers bit rate if the link cannot keep up. For long calls or 4K/60 fps, switch to USB or 5 GHz Wi-Fi.</li>
</ul>`,
      },
      {
        id: 'obs-and-latency',
        h2: 'Using Plugcam in OBS Studio and getting low-latency USB video',
        html: `
<ul>
  <li><b>OBS Studio (Windows &amp; Linux):</b> add <b>Plugcam Camera</b> directly as a <b>Video Capture Device</b> source — you do not need window capture or OBS Virtual Camera. For the phone microphone, add <b>CABLE Output</b> (Windows with VB-CABLE) or <b>Plugcam Microphone</b> (Linux) as an <b>Audio Input Capture</b> source.</li>
  <li><b>Lowest latency over USB:</b> a direct USB data cable gives the lowest latency and steady 1080p/4K at 30 or 60 fps without Wi-Fi jitter. Close the Plugcam preview window to the tray while streaming so the app stays near zero CPU overhead.</li>
  <li><b>Wi-Fi latency:</b> prefer 5 GHz Wi-Fi on the same local subnet; if the link slows down, Plugcam drops stale frames so delay stays under roughly half a second and lowers bit rate automatically.</li>
</ul>`,
      },
      {
        id: 'smartscreen-and-lenses',
        h2: 'SmartScreen warning, broken camera lenses and Linux Wayland',
        html: `
<ul>
  <li><b>Windows SmartScreen ("Windows protected your PC"):</b> Plugcam is open source and not yet signed with a paid Windows code-signing certificate, so SmartScreen warns by reputation. Verify the downloaded file against <code>SHA256SUMS</code> first as documented in <a href="${SECURITY}">SECURITY.md</a>, then click <b>More info → Run anyway</b>.</li>
  <li><b>One of the phone's lenses shows no video:</b> Some phones expose logical lenses that refuse to stream to third-party capture processes. Plugcam waits briefly for the first frame, hides that broken lens for your phone model and switches back to the main lens automatically.</li>
  <li><b>Blank window on Linux (NVIDIA + Wayland):</b> Launch Plugcam with <code>WEBKIT_DISABLE_DMABUF_RENDERER=1</code>.</li>
  <li><b>No tray icon on GNOME:</b> Install the GNOME AppIndicator extension.</li>
</ul>`,
      },
    ],
    faq: [
      ['Why does Windows Camera not show Plugcam Camera when Zoom and Discord do?', 'Windows Camera, Windows Settings preview and New Microsoft Teams read Media Foundation virtual cameras. On Windows 11 installed in Program Files, turn on Settings → Video → Windows 11 camera (one UAC prompt). Windows 10 and portable ZIP builds use DirectShow, which works in Zoom, Discord, OBS, Telegram Desktop, Chrome, Edge, Firefox and Google Meet.'],
      ['Why does Discord see my camera but pick up no sound from the phone?', 'The phone microphone is off by default. Turn on the microphone button in Plugcam, and in Discord choose CABLE Output (Windows with VB-CABLE) or Plugcam Microphone (Linux) as your input device.'],
      ['Why does v4l2loopback fail to load on Ubuntu or Fedora?', 'Most often Secure Boot is blocking the unsigned DKMS module. Complete the MOK enrollment screen after installing v4l2loopback-dkms, and make sure your user is in the video group.'],
      ['How do I report a phone or app compatibility bug?', 'In Plugcam open Settings → Diagnostics → Save report and attach the file to a GitHub issue together with your phone model, Android version, OS and target video app.'],
    ],
  },
];
