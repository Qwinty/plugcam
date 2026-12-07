## Release (manual flow; Actions build.yml works again since 2026-11-06, release.yml on a tag is untested)
- Bump version in package.json (CRLF: no plain `sed -i`), tauri.conf.json, Cargo.toml. Set TAURI_SIGNING_PRIVATE_KEY and _PASSWORD from `~/.tauri/plugcam.key` / `plugcam.key.password`.
- `cargo test --release`, `pnpm tauri build`, `scripts/portable.ps1`, `pwsh scripts/update-manifest.ps1 -Tag vX.Y.Z` (Windows PowerShell 5.1 serializes the notes in latest.json as an object: use pwsh 7).
- PR and merge; compare `git diff --stat HEAD origin/main` first (squash can pull in other PRs). Then `gh release create vX.Y.Z --draft --target <full SHA>` titled "Plugcam vX.Y.Z" with exe, zip, `.sha256` (sha256sum format, LF, made by hand) and latest.json. Check latest.json URLs and key ID against `plugins.updater.pubkey`, publish.
- Then bump the site: docs/index.html version and size (installer MiB, 1 decimal), JSON-LD, llms.txt, sitemap.
- A fresh worktree lacks the gitignored adb/camera binaries: copy `src-tauri/resources` (adb*, plugcam_cam.dll, x86/, licenses/platform-tools-NOTICE.txt) from the main checkout, then `pnpm install`.
- Local PR merge: amend the single commit to end with `(#N)`, force-push the branch, fast-forward main, push; GitHub marks the PR MERGED.
