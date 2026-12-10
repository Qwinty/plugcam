---
status: accepted
decided-by: Maxim, 2026-12-10
---

# Capture phone microphone via raw PCM over the existing scrcpy session and platform-native virtual microphones

Plugcam adds optional phone microphone forwarding on Windows and Linux without a phone APK, FFmpeg, or installer bloat (base Windows installer stays ~7.2 MB, well under the 12 MiB CI budget).

We capture audio inside the single already-bundled `scrcpy-server` 4.1 session using uncompressed `audio_codec=raw` (48 kHz 16-bit LE stereo PCM) for both USB and Wi-Fi, process it in a shared Rust audio core (`src-tauri/src/audio.rs`) pulled by the output device clock, and expose it through a unified `vmic` / `vmic_linux` platform contract: WASAPI render into a user-selected virtual audio cable (with on-demand official VB-CABLE download, Authenticode verification, and silent default-endpoint preservation) on Windows, and a zero-root, zero-link-dependency user-space `"Plugcam Microphone"` (runtime `dlopen` PipeWire `Audio/Source` with pure-Rust PulseAudio native Unix-socket fallback) on Linux.

## Considered options

- **Custom signed Windows kernel audio driver (`.sys` / SysVAD):** Gives a built-in `"Plugcam Microphone"` name on Windows without third-party drivers, but requires an EV code-signing certificate and Microsoft WHCP/HLK attestation (too costly and slow for an independent app). Deferred until free signing or a legal-entity EV cert is available.
- **Bundling VB-CABLE inside the Plugcam installer:** Violates VB-Audio's donationware redistribution terms, adds bloat for camera-only users, and alters Windows Sound settings unnecessarily. Instead, Plugcam auto-detects existing virtual cables and downloads official VB-CABLE on demand with calm `vb-cable.com` attribution.
- **Two parallel `scrcpy-server` sessions (one for video, one for audio):** Allows toggling mic without restarting video, but doubles phone ART VM memory/heat and conflicts with stale-server cleanup (`pkill`). One session is restarted cleanly (~1 s) while the virtual camera holds the last frame.
- **Opus/AAC audio codec over Wi-Fi:** Reduces audio bandwidth (~1.5 Mbps raw PCM vs ~64 kbps Opus), but adds native codec binaries/dependencies and decode CPU. Deferred unless field testing shows raw PCM saturates weak Wi-Fi.
- **Linking `libpipewire` / `libpulse` on Linux:** Breaks `.deb` / `.AppImage` portability across distros. Runtime `dlopen` + pure-Rust Unix-socket fallback keeps zero new shared-library dependencies.

## Consequences

- Windows users who want phone audio need either an existing virtual audio cable (VB-CABLE, Voicemeeter, Steam Streaming Microphone) or one-click on-demand installation of official VB-CABLE (optional Step 4 in Windows onboarding or on first click of `[🎙]`); apps select `"CABLE Output"` (or the chosen cable's paired mic).
- Windows `vmic` strictly opens the saved cable endpoint ID via `IMMDeviceEnumerator::GetDevice` and never falls back to the default playback device, preventing phone mic audio from ever playing out of PC speakers.
- Turning the microphone off stops capture on the phone (extinguishing Android's green mic dot) while keeping the virtual microphone device alive with silence on Linux (and during Wi-Fi reconnects) so calls do not drop.
- Phone mic source defaults to `auto` (`mic-camcorder` with camera on, `mic` in mic-only mode) and never exposes `mic-voice-communication` (whose phone-side AEC references the phone speaker and conflicts with Zoom/Discord DSP).
