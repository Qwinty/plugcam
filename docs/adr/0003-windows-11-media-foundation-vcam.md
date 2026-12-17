---
status: superseded by 0004
decided-by: Maxim, 2026-12-17
---

# Use an opt-in Media Foundation virtual camera on installed Windows 11

Windows 11 UWP and Store apps including Windows Camera, the Windows Settings preview, and new Microsoft Teams do not reliably enumerate or stream from DirectShow-only virtual cameras. The spike on `spike/win11-mf-vcam` at commit `aa23404` proved that a clean-room MIT Media Foundation implementation works end to end, including New Teams remote-participant video at 1080p30 NV12 with 0.623% combined CPU, 13.4 MB private RAM, and a 251 KiB COM DLL. It also exposed Frame Server locked-DLL upgrade behavior and the unsigned-DLL Smart App Control caveat tracked by SignPath issue #77.

## Decision

- Opt in to Media Foundation only on installed Windows 11 with `build >= 22000` in per-machine `Program Files`. The v1 default remains DirectShow for existing and new installs, Windows 10, and portable ZIP builds. Linux continues to use v4l2loopback.
- Treat the machine-wide 64-bit HKLM registry as the camera-mode truth. Media Foundation is active exactly when `CLSID_PlugcamMfSource` (`{95018EAA-ABD3-4664-B473-F11857C814B6}`) is registered and the DirectShow CLSID (`{518D4949-2206-4A92-B74A-6CF1C7348605}`) is unregistered. Every Windows user sees the same mode, and NSIS upgrades read that truth without touching `%APPDATA%`.
- Keep exactly one `Plugcam Camera`. A mode toggle invokes one elevated UAC helper with `--camera use-mf` or `--camera use-directshow`, atomically swaps registration without restarting Plugcam, and rolls back on UAC cancellation or failure.
- Use `MFVirtualCameraLifetime_Session` for the app-lifetime session. The virtual camera stays active while Plugcam runs, including when minimized to the tray. It publishes pure black NV12 `(Y=16, UV=128)` while the phone camera is off, preserves the dimmed last frame during Wi-Fi reconnect, and publishes a neutral slate while video is paused under #89.
- Keep the implementation clean-room MIT x64 C++ in `vcam/mf/` with no GPL-2.0 `BestCam` code. Late-bind `mfsensorgroup.dll` with `LoadLibraryExW` and `GetProcAddress` so Windows 10 startup remains intact. Prefer NV12 BT.709 media types and fall back to RGB32. Defer the Session-1 in-process `Start()` probe until fail-closed attribute, SID, nonce, and ABI validation succeeds. Protect `Global\\PlugcamMf_<sha256(nonce)>` shared memory (where the suffix is the lowercase hex SHA-256 digest of the 32 ASCII nonce bytes, verified in constant time so another local user listing `\BaseNamedObjects` cannot derive the activation nonce) with a DACL granting `SY` and `LS` generic-all access and the owner SID `GRGW` generic read/write access. Use no separate `Global\\` event and use a demand-zero, 4K-capable (`max_width = 3840`, `max_height = 3840` for landscape and portrait 4K) two-slot ring. The COM source never scales. Rust `FrameConverter` renders and letterboxes to the consumer's negotiated `active_*` size.
- Handle Frame Server locked DLLs with versioned `resources/plugcam_mf_<version>.dll` filenames. Update `InprocServer32`, then schedule superseded DLLs for deletion with `Delete /REBOOTOK`. Preserve active Media Foundation mode during installer upgrades by skipping DirectShow re-registration when Media Foundation is active. Unregister both CLSIDs on uninstall. Exclude the Media Foundation DLL from portable ZIP builds.
- Surface explicit errors without silent fallback. A privacy denial reported as `E_ACCESSDENIED` with ConsentStore `Deny` links to `ms-settings:privacy-webcam`. COM activation or Smart App Control failures offer a one-click fallback to classic DirectShow.

## Considered options

- **Keep DirectShow only:** Preserves the existing installer path, but Windows 11 UWP and Store apps continue to miss or fail to stream from the camera.
- **Make Media Foundation the default immediately:** Improves first-run compatibility for affected apps, but the unsigned-DLL Smart App Control caveat and the locked-DLL upgrade path need field validation first.
- **Per-user settings toggle:** Fits the existing settings model, but camera registration is machine-wide and would let users see conflicting modes on one PC. HKLM registration keeps the operating-system truth singular.

## Consequences

Installed Windows 11 users can opt into a camera path that works in Windows Camera, Settings, New Teams, Zoom, Discord, and OBS while the existing DirectShow path remains the v1 default elsewhere. The mode is shared by all users on a machine, toggling requires one UAC elevation, and upgrades retain the selected mode. The Media Foundation path adds a versioned signed DLL and installer registration work, and it remains opt-in until field testing covers Teams, Zoom, Discord, OBS, and Smart App Control Enforcement mode.

## Revisit triggers

Promote Media Foundation to the Windows 11 default after SignPath issue #77 delivers code signing and opt-in field testing confirms stability across Teams, Zoom, Discord, OBS, and Smart App Control Enforcement mode.
