## Choose the Windows build path

SignPath signs only binaries that `release.yml` builds on GitHub Actions, so a local build is always unsigned. Production signing needs the `release-signing` policy with the production certificate in SignPath ([#77](https://github.com/Qwinty/plugcam/issues/77)). As of 2026-12-30 SignPath is still reviewing the setup, and tag runs fail at "Sign payload binaries with SignPath" with "The selected signing policy is not valid" (v0.6.0).

- Certificate not issued: use the manual flow below. The failed tag run leaves the published release unchanged.
- Certificate issued: use the signed flow for the Windows files. The version bump, release notes, publishing checks and copy sync from the manual flow still apply.

## Signed Windows release (needs the production certificate)

1. Merge the version bump and `docs/releases/vX.Y.Z.md`, then push the tag `vX.Y.Z` on that `main` commit. Let the workflow create the release: if one already exists for the tag, the workflow leaves its files alone and the signed build is not attached.
2. Tell Maxim before pushing the tag that two approvals are coming. Only Maxim approves, under Signing Requests at https://app.signpath.io. The link in the step log is broken because GitHub masks the organization ID, so match the request by the ID at its end:
   - "Sign payload binaries with SignPath" (`plugcam-binaries`): `plugcam.exe` and the camera DLLs, 12 to 19 minutes after the start in past runs.
   - "Sign NSIS installer with SignPath" (`plugcam-installer`): `Plugcam_X.Y.Z_x64-setup.exe`, submitted only after the first approval.
3. Before each approval, check that the request shows `Qwinty/plugcam`, the tagged commit and the expected `release.yml` run. Deny anything else.
4. Each step waits 2 hours. After a timeout or denial the run fails: deny the leftover request and re-run the job. It rebuilds from the start and needs both approvals again.
5. The run ends with a draft release holding the signed installer, portable ZIP, `SHA256SUMS` and the update manifests. Download the installer and ZIP from the draft, and use those exact files as the Windows `--asset` values in `scripts/release-notes.mjs` together with the Linux packages. Then run `gh release upload vX.Y.Z <linux packages> SHA256SUMS --clobber` and `gh release edit vX.Y.Z --notes-file release-body.md`. Keep the manifests from the run, because their signatures match the signed files.
6. Run `scripts/check-authenticode.ps1 -Policy release-signing -Paths <installer>,<Plugcam.exe from the ZIP>` on the downloaded files; it requires a `Valid` status and an RFC 3161 timestamp. Then publish the draft.
7. With the first signed release, remove the unsigned-build caveats from `SECURITY.md`, `README.md`, `docs/readme/` and `scripts/site-locales/`, then close #77.

## Release (manual flow, unsigned Windows build)
- Bump version in package.json (CRLF: no plain `sed -i`), tauri.conf.json, Cargo.toml. Set TAURI_SIGNING_PRIVATE_KEY and _PASSWORD from `~/.tauri/plugcam.key` / `plugcam.key.password`.
- `stage-resources.ps1` stages the versioned `plugcam_mf_<version>.dll`; `portable.ps1` intentionally excludes it.
- `cargo test --release`, `pnpm tauri build`, `scripts/portable.ps1`, `pwsh scripts/update-manifest.ps1 -Tag vX.Y.Z` (Windows PowerShell 5.1 serializes the notes in the manifests as an object: use pwsh 7; writes `latest.json`, `latest-windows.json`, `latest-windows-portable.json`, `latest-linux.json`). Keep `docs/releases/vX.Y.Z.md` plain changelog only (no `## Install`, tables, HTML or alerts: installed v0.2.x updaters read it via `latest.json`).
- Generate the GitHub release body and `SHA256SUMS` from the built binaries (add Linux `--asset` flags for `.deb` and `.AppImage` when shipping Linux too):
  `node scripts/release-notes.mjs --tag vX.Y.Z --asset <setup.exe> --asset <portable.zip> --out release-body.md --checksums SHA256SUMS`
- PR and merge; compare `git diff --stat HEAD origin/main` first (squash can pull in other PRs). Then `gh release create vX.Y.Z <artifacts...> SHA256SUMS latest.json latest-windows.json latest-windows-portable.json latest-linux.json --draft --target <full SHA> --title "Plugcam vX.Y.Z" --notes-file release-body.md`. Check the manifest URLs and key ID against `plugins.updater.pubkey`, publish.
- After publishing, close user-reported GitHub issues fixed in this release and link the release tag in each closing comment.
- Then sync public copy and the website against `docs/releases/vX.Y.Z.md` and the changes since the previous tag:
  - **Website** (never edit generated `docs/**/index.html`, `docs/sitemap.xml`, or `docs/llms.txt` by hand): update `release` in `scripts/site-locales/shared.mjs` (`version`, `windowsInstallerMB`, `portableZipMB`, `debMB`, `appImageMB`, 1 decimal, and `updated` as an ISO date), review user-facing copy (features, platforms, comparison tables, FAQ) across all 11 locale modules in `scripts/site-locales/` plus `scripts/site-locales/llms.mjs`, run `node scripts/build-site.mjs`, and confirm with `node scripts/build-site.mjs --check` (`pnpm verify` runs that check and fails on drift). Refresh screenshots via `scripts/screenshots/README.md` if the UI visibly changed.
  - **Search-engine indexing (IndexNow)**: automatic. A 6-hour systemd timer on VPS `maxim` runs `webmaster indexnow-sync` on changed sitemap URLs using the root host key at `https://qwinty.github.io/738431be1a01ec3d0afdf69cb4107edb.txt`. Do not manually resubmit sitemaps to GSC, do not re-submit unchanged URLs, and do not add a second IndexNow key file under `docs/`. Manual trigger after a release/deploy: `ssh maxim 'webmaster indexnow-sync plugcam'`.
  - **Copy boundary**: keep website and README copy concise and user-facing; put detailed verification mechanics and technical edge cases in `SECURITY.md` and `docs/llms.txt`, and do not add prose regex tests in `scripts/build-site.test.mjs`.
  - **README & package metadata**: update `README.md` and all 7 translations in `docs/readme/` (platforms, key features, package sizes, requirements, FAQ), and update `package.json` `description` if platforms or headline scope changed.
  - After syncing public copy, run `rg -n -i '<previous values and changed terms>' README.md docs/readme/ scripts/site-locales/` with patterns from the release diff. Check versions, package sizes, Android and platform requirements, feature support, and links across locales for stale claims.
  - **External listings**: update [AlternativeTo](alternativeto.md) when platforms, languages, or headline features change.
- A fresh worktree lacks the gitignored adb/camera binaries: copy `src-tauri/resources` (adb*, plugcam_cam.dll, x86/, licenses/platform-tools-NOTICE.txt) from the main checkout, then `pnpm install`.
- Local PR merge: amend the single commit to end with `(#N)`, force-push the branch, fast-forward main, push; GitHub marks the PR MERGED.
