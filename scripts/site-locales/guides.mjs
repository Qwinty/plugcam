// Standalone English guide pages. Strings marked "trusted inline HTML" may hold markup;
// everything else is plain text and escaped by the generator.
// Guides deliberately hold no release version or installer sizes, so a release bump cannot drift them.
// Internal links are relative to /<slug>/ ("../" is the homepage).
const RELEASES_LIST = 'https://github.com/Qwinty/plugcam/releases';
const RELEASES = `${RELEASES_LIST}/latest`;
const SECURITY = 'https://github.com/Qwinty/plugcam/blob/main/SECURITY.md';

export const guides = [
  {
    slug: 'android-microphone',
    updated: '2026-12-10',
    title: 'Use your Android phone as a PC microphone, no app needed',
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
  <li><a href="${RELEASES}">Install Plugcam</a> (<a href="${SECURITY}">verify download</a>) and connect the phone by USB or Wi-Fi.</li>
  <li>Click the microphone button. If you have VB-CABLE, Voicemeeter or Steam Streaming Microphone, Plugcam uses it. If not, it offers to install the free VB-CABLE driver. Your speakers and default mic stay as they are; Windows may ask for a restart.</li>
  <li>Leave the camera off for microphone only, or turn it on for both.</li>
  <li>In Zoom, Discord, OBS or your browser, pick <b>CABLE Output</b> (or your own cable) as the microphone.</li>
  <li>Speak and watch the level in Settings → Microphone. Adjust the gain if needed.</li>
</ol>
<p>If another app is using the cable, Plugcam warns you instead of playing your voice through your speakers. Microsoft Teams hasn't been checked yet.</p>`,
      },
      {
        id: 'linux',
        h2: 'Linux setup',
        html: `
<p>On Linux the microphone needs no <code>sudo</code> or DKMS: it appears as <code>Plugcam Microphone</code> through PipeWire or PulseAudio. Click the microphone button, then pick it in your call app.</p>
<p>For the <code>.deb</code> or AppImage setup, see the <a href="../linux/">Linux setup guide</a>.</p>`,
      },
      {
        id: 'connection',
        h2: 'USB or Wi-Fi',
        html: `
<ul>
  <li><b>USB cable.</b> Turn on Developer options → USB debugging on the phone, plug in a data cable and tap <b>Allow</b>.</li>
  <li><b>Wi-Fi.</b> With the phone on the same network, open <b>Phones and Wi-Fi</b> in Plugcam and pair once by QR code or six-digit code (Developer options → Wireless debugging). Paired phones reconnect on their own.</li>
</ul>
<p>USB is steadier for long recordings; Wi-Fi saves a cable for a quick call.</p>`,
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
<p class="note">Where the others are stronger: WO Mic works over Bluetooth and on older phones, and AudioRelay also plays your PC's sound on the phone and runs on macOS and Android 5+. Choose Plugcam if you want nothing installed on the phone, a microphone on Linux that needs no root, or the camera and microphone in one app.</p>`,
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
    updated: '2026-12-10',
    title: 'Plugcam on Linux: Android phone webcam and mic, setup guide',
    description: 'Set up Plugcam on Linux: .deb or AppImage, v4l2loopback virtual camera, Secure Boot, permissions and the PipeWire or PulseAudio phone microphone.',
    ogTitle: 'Plugcam on Linux: use an Android phone as a webcam and microphone',
    h1: 'Plugcam on Linux: Android phone as a webcam and microphone',
    lead: `Plugcam runs on 64-bit x86-64 Linux as a <code>.deb</code> package or an AppImage. The camera shows up as a <code>v4l2loopback</code> device and the microphone as <code>Plugcam Microphone</code>, with nothing installed on the phone.`,
    llmsSummary: 'Linux install and troubleshooting guide for Plugcam: .deb versus AppImage, v4l2loopback virtual camera, Secure Boot and MOK, permissions, and the PipeWire or PulseAudio phone microphone.',
    breadcrumb: 'Linux setup',
    sections: [
      {
        id: 'install',
        h2: 'Choose your package: .deb or AppImage',
        html: `
<p>Download an x86-64 package from the <a href="${RELEASES}">latest release</a> (<a href="${SECURITY}">verify download</a>).</p>
<ul>
  <li><b><code>.deb</code></b> is the light package for Debian, Ubuntu and related distros. Installing it pulls in <code>adb</code> and its udev rules:</li>
</ul>
<pre><code>sudo apt install ./Plugcam_*_amd64.deb</code></pre>
<ul>
  <li><b><code>.AppImage</code></b> bundles WebKitGTK and works on Fedora, Arch and other distros. Make it executable and open it:</li>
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
<p><b>Sharing with OBS Virtual Camera.</b> If <code>v4l2loopback</code> already has a device such as <code>OBS Virtual Camera</code>, Plugcam reuses it once it is free. Stop OBS's output first, then pick that device in your video app.</p>
<div class="callout">
<p><b>Secure Boot on?</b> A DKMS module has to be signed before the kernel will load it. When <code>apt</code> installs <code>v4l2loopback-dkms</code> it offers to enroll a key (MOK). Finish the enrollment at the next reboot, or <code>v4l2loopback</code> will refuse to load.</p>
</div>
<p>Once the virtual camera is ready, <a href="../">turn on USB debugging</a> on the phone, plug it in, tap <b>Allow</b> and press <b>Turn camera on</b>. Wi-Fi pairing works the same as on Windows.</p>`,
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
<p>On Linux, Plugcam only notifies you: <b>Download</b> opens the <a href="${RELEASES}">release page</a>. Install the new <code>.deb</code> with <code>apt</code> or replace the AppImage yourself.</p>
<p>After removing the AppImage, also remove the camera setup files it created:</p>
<pre><code>sudo rm -f /etc/modprobe.d/plugcam.conf /etc/modules-load.d/plugcam.conf</code></pre>
<p>Plugcam on Linux is newer than the Windows version. If something doesn't work, <a href="https://github.com/Qwinty/plugcam/issues">open an issue</a> with your distro and phone model; Settings → Diagnostics → Save report makes a file to attach.</p>`,
      },
    ],
    faq: [
      ['Does the phone microphone need PipeWire or PulseAudio?', 'One of them. Plugcam creates Plugcam Microphone through PipeWire, and falls back to PulseAudio if PipeWire isn\'t there. It needs no sudo and no DKMS.'],
      ['Is video decoded on the GPU on Linux?', 'No. On Linux, Plugcam decodes the phone\'s H.264 video on the CPU with OpenH264, not the GPU.'],
      ['Can Plugcam share the virtual camera with OBS Virtual Camera?', 'Yes. If v4l2loopback already has a device such as OBS Virtual Camera, Plugcam reuses it once it is free. Stop OBS Virtual Camera output first if OBS is streaming to it.'],
    ],
  },
];
