# Plugcam: notes for agents

## Release (manual flow; Actions build.yml works again since 2026-11-06, release.yml on a tag is untested)
- Bump version in package.json (CRLF: no plain `sed -i`), tauri.conf.json, Cargo.toml. Set TAURI_SIGNING_PRIVATE_KEY and _PASSWORD from `~/.tauri/plugcam.key` / `plugcam.key.password`.
- `cargo test --release`, `pnpm tauri build`, `scripts/portable.ps1`, `pwsh scripts/update-manifest.ps1 -Tag vX.Y.Z` (Windows PowerShell 5.1 serializes the notes in latest.json as an object: use pwsh 7).
- PR and merge; compare `git diff --stat HEAD origin/main` first (squash can pull in other PRs). Then `gh release create vX.Y.Z --draft --target <full SHA>` titled "Plugcam vX.Y.Z" with exe, zip, `.sha256` (sha256sum format, LF, made by hand) and latest.json. Check latest.json URLs and key ID against `plugins.updater.pubkey`, publish.
- Then bump the site: docs/index.html version and size (installer MiB, 1 decimal), JSON-LD, llms.txt, sitemap.
- A fresh worktree lacks the gitignored adb/camera binaries: copy `src-tauri/resources` (adb*, plugcam_cam.dll, x86/, licenses/platform-tools-NOTICE.txt) from the main checkout, then `pnpm install`.
- Local PR merge: amend the single commit to end with `(#N)`, force-push the branch, fast-forward main, push; GitHub marks the PR MERGED.

## Phone tests
- Test phone: OnePlus 11R (USB serial `834ee2d7`), runs a VPN so it does not announce `_adb-tls-connect` over mDNS. While on USB, drive it with `adb exec-out uiautomator dump /dev/tty` + `adb shell input tap`. QR pairing cannot be automated. Never unlock it (PIN): ask Maxim. Soak tests <= 5 min.
- UI screenshots and clicking: scripts/screenshots/README.md.

## AlternativeTo listing
- https://alternativeto.net/software/plugcam/about/ , edit via Contribute -> Edit (`/manage-item/?id=75b61949-8cc0-48d7-9be9-00d65b2b84ce`), admin-approved. CSP blocks fetching local files, `window.open` wipes the unsent form, the file picker cannot be driven: Maxim uploads screenshots himself; fill text by script (React setter + input event), languages by typing into the react-select. Prepare framed shots in `.claude/alternativeto-shots`.
