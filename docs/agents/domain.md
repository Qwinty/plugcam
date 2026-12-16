# Plugcam domain guide

Read [the README](../../README.md) for the user flow and [ADRs](../adr/README.md) when a change touches a recorded decision. Use the [canonical module map](../../AGENTS.md#canonical-modules-extend-the-owner) to follow the implementation.

- A **phone** is the Android device providing the camera. **ADB** handles device discovery and transport over USB or Wi-Fi. Pairing authorizes the computer, and connecting establishes the ADB transport for streaming.
- The **scrcpy server** runs on the phone and sends its camera stream to Plugcam. The **stream pipeline** decodes and transforms the frames and reconnects when the source becomes unavailable.
- The **virtual camera** presents the processed frames to desktop apps. The **virtual microphone** exposes the processed phone microphone audio to desktop apps (`CABLE Output` or another chosen virtual cable on Windows, `Plugcam Microphone` on Linux). The **preview** is a smaller view for the open Plugcam window. Closing the window to the tray ends the preview and audio level metering, and leaves the camera/microphone running.

- A **Windows 11 virtual camera** is Plugcam's Media Foundation camera for installed Windows 11. A **classic camera** is the existing DirectShow camera path used on Windows 10, portable ZIP builds, and the v1 default.
- **Camera mode** is the machine-wide mode determined by the 64-bit HKLM registry. Media Foundation is active when its CLSID is registered and the DirectShow CLSID is unregistered.
- A **parked camera** is the app-lifetime Media Foundation camera held while Plugcam is minimized to the tray, publishing a black idle frame while the phone camera is off.
- A **Frame Server locked DLL** is a Media Foundation COM DLL still held by Windows Frame Server during an upgrade. Versioned filenames, `InprocServer32`, and `Delete /REBOOTOK` allow the active file to stay loaded while superseded files are replaced.

Use these terms in issues, tests, and PR briefs. When a change needs a new shared term or conflicts with an ADR, use `domain-modeling` and record the resolution beside the existing terms or decision.
