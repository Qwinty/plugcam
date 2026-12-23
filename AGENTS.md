# Plugcam agent map

Plugcam turns an Android phone into a webcam on Windows and Linux without a phone app. Read [coding standards](CODING_STANDARDS.md) when changing or reviewing code and [ADRs](docs/adr/README.md) when revisiting a decision.

## Priorities & invariants

- Keep latency and resource use low. The Windows installer is about 7–8 MB, with a 12 MiB limit in `.github/workflows/build.yml`. On the README's test machine, tray idle is about 7 MB RAM and 0% CPU, and 1080p30 tray streaming stays below 1% CPU. Measure RAM and CPU with `scripts/measure.ps1`.
- Use the small native H.264 path, Media Foundation on Windows and OpenH264 on Linux. Keep FFmpeg, Electron, and a phone APK out of the bundle.
- Keep video in Rust. Decode, scale, crop, color, and virtual camera output stay outside the WebView, which gets a downscaled preview only while open. Closing to the tray destroys WebView2. Keep its `--disable-gpu` flag.
- Keep the one-button main flow, native system look, and minimal controls.
- Keep versions equal in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`, and keep `package.json` in CRLF. `version:check` enforces both.
- Preserve matching Windows and Linux module contracts for `decode*`, `vcam*`, `vmic*`, `platform*`, and `portable*`. Verify Linux changes in WSL using the [Linux runbook](docs/agents/linux-wsl.md).

## Canonical modules (extend the owner)

- Stream pipeline & reconnect → `src-tauri/src/pipeline.rs`
- App controller → `src-tauri/src/app/controller.rs`
- Tauri commands and window lifecycle → `src-tauri/src/app/mod.rs`
- Tray → `src-tauri/src/app/tray.rs`
- ADB & device discovery → `src-tauri/src/adb.rs`
- Wi-Fi pairing & mDNS → `src-tauri/src/wifi.rs`
- scrcpy server & wire protocol → `src-tauri/src/scrcpy`
- H.264 decode (Windows) → `src-tauri/src/decode.rs`
- H.264 decode (Linux) → `src-tauri/src/decode_linux.rs`
- Frame convert, scale, crop & color → `src-tauri/src/frame.rs`
- Virtual camera (Windows) → `src-tauri/src/vcam.rs`
- Virtual camera Media Foundation backend (Windows 11) → `src-tauri/src/vcam_mf.rs`
- Virtual camera Media Foundation COM DLL (C++, x64) → `vcam/mf`
- Virtual camera (Linux) → `src-tauri/src/vcam_linux.rs`
- Virtual camera DirectShow DLL (C++) → `vcam`
- Phone PCM buffering and output clock → `src-tauri/src/audio.rs`
- Virtual microphone output via WASAPI (Windows) → `src-tauri/src/vmic.rs`
- VB-CABLE installer download and verification → `src-tauri/src/vmic/vbcable.rs`
- User-space virtual microphone (Linux) → `src-tauri/src/vmic_linux.rs`
- Settings persistence → `src-tauri/src/settings.rs`
- Frontend IPC bridge → `app/src/lib/api.ts`
- Frontend locales → `app/src/lib/locales`
- Website sources → `scripts/site-locales`
- Website generator → `scripts/build-site.mjs`
- README → `README.md`
- README translations → `docs/readme`

## Runbooks (read only when on that branch)

- [Release](docs/agents/release.md) for signing, installer, portable ZIP, manifest, and public copy/site sync.
- [Linux and WSL](docs/agents/linux-wsl.md) for Linux builds, package inspection, and hardware verification.
- [Phone tests](docs/agents/phone-tests.md) for the USB test phone, Wi-Fi pairing, and soak limits.
- [Screenshots](scripts/screenshots/README.md) for driving and capturing the app UI.
- [AlternativeTo](docs/agents/alternativeto.md) for editing the listing and preparing screenshots.

## How work runs

- Read the matching `SKILL.md` before using a skill and name it to Maxim. The repo vendors [delivery](.agents/skills/delivery/SKILL.md). The other skills live in `~/.agents/skills/`.
- Fast changes are local fixes that preserve behavior and boundaries. Edit and run the narrowest relevant check.
- For work that needs multiple tickets, use `grilling` with `domain-modeling` to resolve intent before writing the spec and slicing it with `to-tickets`.
- For each ticket and any other non-Fast change, follow `delivery` from brief through verified PR. Attach evidence from a real run for each scenario the change advances. Follow delivery's model-routing pointer for writers and reviewers.
- Capture new external feedback or findings that change the plan in an inbox issue with the verbatim quote, then triage it. Do small direct requests from Maxim immediately. Use [the issue tracker](docs/agents/issue-tracker.md) and its [triage states](docs/agents/triage-labels.md).
- Read the [domain guide](docs/agents/domain.md) for new terms or decisions. Turn recurring mistakes into checks. Use `ketchup` at the end of a batch.
- Sync public copy (`README.md`, `docs/readme/`, website locales, and `package.json` description) on release per [the release runbook](docs/agents/release.md), leaving feature PRs focused on code and app locales.
- Write agent-facing text in English and text for Maxim in Russian. Preserve quoted wording.

## Checks

- In a fresh Windows worktree, copy the ignored ADB and camera resources from the main checkout as listed in the [release runbook](docs/agents/release.md). Run `pnpm install` and `pnpm skills:sync` to prepare dependencies and the Claude skill mirror.
- While iterating, use `pnpm check` for the frontend and `cargo test --manifest-path src-tauri/Cargo.toml --profile release-fast <filter>` for Rust behavior. The gate uses the same profile: `release` optimization without LTO. `build.yml` and the release runbook test the shipping `release` profile.
- Run `pnpm verify` on a clean candidate commit, then `pnpm verify:status HEAD` to confirm its cached tree pass. A tree that already passed returns at once. Each `scope` group in `verify.config.json` (clippy with `cargo test`, and `typecheck`) is reused from the `origin/main` merge-base when that has a pass and every changed path matches the group's `unaffectedBy`. The receipt names the tree where the steps ran. `--all` or `--force` runs every step. A `warn ... over budget` line never fails the run. `pnpm verify:stats [N]` shows step timings and reuse over the latest receipts. GitHub Actions `build.yml` builds the Windows installers and enforces the size budget. Local `pnpm verify` is the merge gate.

## Merging

Run `pnpm review:level origin/main HEAD` on the candidate. An agent merges only when the classifier reports `merge: agent`, the candidate contains current `origin/main`, and the tree has a verify pass. At level `review`, the PR must also record independent acceptance at the candidate SHA or document an unchanged raw `git patch-id --verbatim` from the reviewed SHA.

Use the [local PR merge flow](docs/agents/release.md). Amend the single commit to end with `(#N)`, then fast-forward and push locally. The pre-push hook requires a verify pass for the tree pushed to `main`. Keep the hook in the push path and leave `merge: maxim` PRs for Maxim.
