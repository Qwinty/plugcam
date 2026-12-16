export function llmsTxt({ release: r, locales, origin, pageUrl, guides, localizedGuides = [] }) {
  const guideLines = guides.map(g => `- [${g.breadcrumb}](${origin}${g.slug}/): ${g.llmsSummary}`);
  const localizedGuideLines = localizedGuides.map(g => `- [${g.breadcrumb} (${g.english})](${origin}${g.path}): ${g.llmsSummary}`);
  const pages = locales.map(l => {
    const note = l.slug ? `the same page in ${l.english}` : 'features, comparison with other apps, FAQ';
    return `- [Website, ${l.endonym}](${pageUrl(l)}): ${note}`;
  });
  const names = locales.map(l => l.english);
  const languages = `${names.slice(0, -1).join(', ')} and ${names.at(-1)}`;
  return `# Plugcam

> Plugcam is a free, open-source (Apache-2.0) lightweight Rust graphical desktop app (GUI) that turns an Android phone into a Windows or Linux webcam and microphone over USB or Wi-Fi. An alternative to DroidCam, Iriun, iVCam and WO Mic: no command line or phone app is required for everyday use (it runs scrcpy-server over adb while streaming and removes it on stop), no OBS is needed, and there are no watermarks.

- Latest version: ${r.version} (released ${r.updated}).
- Interface: native-style graphical desktop application (GUI) with a live preview, one-button camera and microphone toggles, lens/zoom/crop/color controls, a first-run setup guide, Wi-Fi QR/code pairing, and a system tray icon — not a CLI tool.
- Platforms: Windows 10 and 11 (64-bit) and Linux (64-bit, \`.deb\` and AppImage, since 0.3.0); Android 12 or newer for the camera (Android 11 or newer for microphone-only mode), with USB debugging.
- Connection: USB cable or Wi-Fi (since 0.2.0). Wi-Fi pairing by QR code or six-digit code (Wireless debugging), or one click to move a cable-connected phone to Wi-Fi; paired phones reconnect by themselves, a picked phone stays pinned instead of switching to another ADB device, and the delay is kept under about half a second.
- Picture: up to 4K (depending on what the phone's camera captures) at 30 fps, or 60 fps on phones that support it, with 16:9, 4:3, 1:1 and 9:16 output aspect ratios, private crop editing, zoom, rotation, mirror and color controls. H.264 encoded on the phone; decoded on the GPU on Windows (Media Foundation) and on the CPU on Linux (OpenH264).
- Camera: named "Plugcam Camera". On Windows, a DirectShow virtual camera (Softcam fork) seen by Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox and web calls such as Google Meet; Microsoft Store apps (Windows Camera) don't see it yet. On Linux, a V4L2 device via \`v4l2loopback\`.
- Microphone (since 0.4.0): the phone's microphone can be sent with the camera or on its own, over USB or Wi-Fi, with a gain control and a soft limiter; it is off by default. On Windows it plays into a virtual cable you already have (VB-CABLE, Voicemeeter, Steam Streaming Microphone) or into the official VB-CABLE (1.3 MB), which Plugcam installs on request after checking its signature and keeping your default audio devices (pick that cable's output as the microphone — for VB-CABLE, "CABLE Output"). On Linux it appears as "Plugcam Microphone" through PipeWire or PulseAudio, with no root or DKMS.
- Not yet: a Media Foundation camera on Windows. iPhone and macOS are not supported.
- Size: ${r.windowsInstallerMB} MB Windows installer (${r.portableZipMB} MB portable zip), ${r.debMB} MB Linux \`.deb\` (${r.appImageMB} MB AppImage). On Windows, about 5 MB of memory in the tray and under 1% CPU while streaming from the tray.
- Website languages: ${languages}; every page is a full translation and the language is chosen by link, never by redirect.

## Guides

${guideLines.join('\n')}

## Security and verification

- SmartScreen and signing: the Windows installer and executable are currently unsigned (no Windows code-signing certificate), so SmartScreen warns based on reputation, not on a detected problem.
- Checksums: every release publishes SHA-256 checksums on the matching [GitHub release](https://github.com/Qwinty/plugcam/releases) page: \`SHA256SUMS\` from v0.3.0 onward, a per-file \`.sha256\` on v0.1.0 to v0.2.3.
- Source: the full source is on GitHub under Apache-2.0, so you can inspect it or build Plugcam from source. See [SECURITY.md](https://github.com/Qwinty/plugcam/blob/main/SECURITY.md).
- Network: no telemetry and no Plugcam servers. Update checks request a per-platform manifest from GitHub Releases (\`latest-windows.json\`, \`latest-windows-portable.json\`, or \`latest-linux.json\`, falling back to \`latest.json\` when per-platform manifests are not published on that release) at startup, daily while enabled, and on demand with Check now; they can be turned off in Settings.
- Updates on Windows: clicking Update downloads the installer or portable ZIP and verifies the package's Tauri updater signature (listed in the manifest) before installing. On Linux, an update only notifies and opens GitHub Releases.
- VB-CABLE installer (Windows): when no existing virtual cable is found, clicking the microphone button opens a setup card first; Plugcam downloads the official 1.3 MB VB-CABLE ZIP from VB-Audio only after the user clicks the install button on that card, extracts it, and verifies the extracted installer's Authenticode signature and the VB-Audio publisher before running it. Windows default speakers and microphone are preserved. If a cable is busy, Plugcam warns instead of falling back to the speakers.

## Technical details

- Audio processing (Rust, on the PC): mono downmix without comb filtering, adaptive clock-drift resampling, audio and video latency alignment when the camera is on, 0 to 200% gain (up to +18 dB) with a smooth soft limiter, and phone microphone presets (\`Auto\`, \`Main\`, \`Voice\`, \`Unprocessed\`). Only the phone's microphone is sent, not the sound the phone plays.
- Linux camera: \`v4l2loopback\` loaded with \`devices=1 card_label="Plugcam Camera" exclusive_caps=1\`. With Secure Boot, the DKMS module needs MOK enrollment. An existing \`v4l2loopback\` device (for example OBS Virtual Camera) is reused without unloading the module.
- Linux packaging: the \`.deb\` pulls in \`adb\`; the AppImage does not, so install \`adb\` separately. After removing an AppImage, delete \`/etc/modprobe.d/plugcam.conf\` and \`/etc/modules-load.d/plugcam.conf\` by hand.
- Linux desktop: GNOME needs the AppIndicator extension for the tray icon; AppImage autostart points at the file's current path. Video is decoded on the CPU with OpenH264. If Plugcam opens a blank window on NVIDIA with Wayland, try launching it with \`WEBKIT_DISABLE_DMABUF_RENDERER=1\`.
- Not yet tested: Microsoft Teams with the Windows virtual cable.

## Links

${pages.join('\n')}
${localizedGuideLines.join('\n')}
- [README](https://github.com/Qwinty/plugcam/blob/main/README.md): features, Windows and Linux setup, comparison with DroidCam, Iriun, iVCam, Camo, Phone Link and open-source projects, FAQ, build instructions
- [Latest release](https://github.com/Qwinty/plugcam/releases/latest): Windows installer (\`Plugcam_${r.version}_x64-setup.exe\`), Windows portable zip (\`Plugcam_${r.version}_x64-portable.zip\`), Linux \`.deb\` (\`Plugcam_${r.version}_amd64.deb\`) and Linux AppImage (\`Plugcam_${r.version}_amd64.AppImage\`)
- [Source code](https://github.com/Qwinty/plugcam): Rust, Tauri, Svelte, C++ virtual camera
- [Issues](https://github.com/Qwinty/plugcam/issues)
`;
}
