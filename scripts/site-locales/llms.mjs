export function llmsTxt({ release: r, locales, pageUrl }) {
  const pages = locales.map(l => {
    const note = l.slug ? `the same page in ${l.english}` : 'features, comparison with other apps, FAQ';
    return `- [Website, ${l.endonym}](${pageUrl(l)}): ${note}`;
  });
  const names = locales.map(l => l.english);
  const languages = `${names.slice(0, -1).join(', ')} and ${names.at(-1)}`;
  return `# Plugcam

> Plugcam turns an Android phone into a Windows or Linux webcam and microphone over USB or Wi-Fi. Nothing is installed on the phone (it runs scrcpy-server over adb while streaming), no OBS is needed, and there are no watermarks. Free and open source under Apache-2.0.

- Latest version: ${r.version} (released ${r.updated}).
- Platforms: Windows 10 and 11 (64-bit) and Linux (64-bit, \`.deb\` and AppImage, since 0.3.0); Android 12 or newer for the camera (Android 11 or newer for microphone-only mode), with USB debugging.
- Connection: USB cable or Wi-Fi (since 0.2.0). Wi-Fi pairing by QR code or six-digit code (Wireless debugging), or one click to move a cable-connected phone to Wi-Fi; paired phones reconnect by themselves, a picked phone stays pinned instead of switching to another ADB device, and the delay is kept under about half a second.
- Picture: up to 4K (depending on what the phone's camera captures) at 30 fps, or 60 fps on phones that support it, with 16:9, 4:3, 1:1 and 9:16 output aspect ratios, private crop editing, zoom, rotation, mirror and color controls. H.264 encoded on the phone; decoded on the GPU on Windows (Media Foundation) and on the CPU on Linux (OpenH264).
- Camera: named "Plugcam Camera". On Windows, a DirectShow virtual camera (Softcam fork) seen by Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox and web calls such as Google Meet; Microsoft Store apps (Windows Camera) don't see it yet. On Linux, a V4L2 device via \`v4l2loopback\`.
- Microphone (since 0.4.0): the phone's microphone can be sent with the camera or on its own, over USB or Wi-Fi, with a gain control and a soft limiter; it is off by default. On Windows it plays into a virtual cable you already have (VB-CABLE, Voicemeeter, Steam Streaming Microphone) or into the official VB-CABLE (1.3 MB), which Plugcam installs on request after checking its signature and keeping your default audio devices (pick that cable's output as the microphone — for VB-CABLE, "CABLE Output"). On Linux it appears as "Plugcam Microphone" through PipeWire or PulseAudio, with no root or DKMS.
- Not yet: a Media Foundation camera on Windows. iPhone and macOS are not supported.
- Size: ${r.windowsInstallerMB} MB Windows installer (${r.portableZipMB} MB portable zip), ${r.debMB} MB Linux \`.deb\` (${r.appImageMB} MB AppImage). On Windows, about 7 MB of memory in the tray and under 1% CPU while streaming from the tray.
- Website languages: ${languages}; every page is a full translation and the language is chosen by link, never by redirect.

## Links

${pages.join('\n')}
- [README](https://github.com/Qwinty/plugcam/blob/main/README.md): features, Windows and Linux setup, comparison with DroidCam, Iriun, iVCam, Camo, Phone Link and open-source projects, FAQ, build instructions
- [Latest release](https://github.com/Qwinty/plugcam/releases/latest): Windows installer (\`Plugcam_x.y.z_x64-setup.exe\`), Windows portable zip, Linux \`.deb\` and Linux AppImage
- [Source code](https://github.com/Qwinty/plugcam): Rust, Tauri, Svelte, C++ virtual camera
- [Issues](https://github.com/Qwinty/plugcam/issues)
`;
}
