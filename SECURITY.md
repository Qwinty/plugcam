# Security policy

## Supported versions

| Version | Supported |
|---|---|
| 0.5.x (latest release) | yes |
| < 0.5.0 | no |

Please update to the [latest release](https://github.com/Qwinty/plugcam/releases/latest) before reporting.

## Reporting a vulnerability

GitHub private vulnerability reporting is not enabled on this repository at the moment, so please
**do not** post exploit details, proof-of-concept payloads, or sensitive logs in a public issue.

Instead, open a minimal issue titled `[Security] Private contact request` with no details, or reach
out through the maintainer's profile, [github.com/Qwinty](https://github.com/Qwinty). We will then
arrange a private channel for the details.

## Verifying releases and network activity

- Every [GitHub release](https://github.com/Qwinty/plugcam/releases) publishes checksums for its
  downloads: `SHA256SUMS` on v0.3.0 and later, and a `.sha256` file per download on older releases.
  Compare your download with the checksum from the same release you downloaded it from, before
  running it. You can also inspect the source or build Plugcam yourself
  ([Build from source](README.md#build-from-source)).
- Windows SmartScreen may show "Windows protected your PC". Plugcam's existing Windows releases
  up through v0.5.0 are unsigned until SignPath Foundation production certificate issuance is
  completed and the first signed release is published, and SmartScreen warns about unsigned or
  newly published apps without established reputation.
- Plugcam has no servers. Video and audio go only between your phone and your PC, over USB or your
  local Wi-Fi.
- The only requests to the internet are:
  1. An optional daily check of the GitHub releases (`latest-windows.json`,
     `latest-windows-portable.json`, or `latest-linux.json`, with `latest.json` fallback) for
     updates, which you can turn off in Settings. On Windows, when you click Update, Plugcam also
     downloads the new installer or portable ZIP from GitHub and verifies its updater signature
     before installing it.
  2. On Windows only, when you ask Plugcam to install a virtual cable, the official VB-CABLE ZIP
     package from VB-Audio. Plugcam extracts it and verifies the extracted installer's Authenticode
     signature and VB-Audio publisher before running it.

## Code signing policy

Free code signing provided by [SignPath.io](https://signpath.io), certificate by
[SignPath Foundation](https://signpath.org) *(onboarding in progress with test certificate;
existing releases up through v0.5.0 remain unsigned until the production certificate is issued and
the first signed release is published and announced in release notes)*.

### Scope and build origin

- Only official Windows release binaries built automatically from tagged commits in
  [`Qwinty/plugcam`](https://github.com/Qwinty/plugcam) on GitHub-hosted GitHub Actions runners
  (`.github/workflows/release.yml`) are submitted for signing (`Plugcam_*_x64-setup.exe`,
  `Plugcam.exe`, `plugcam_cam.dll`, and `plugcam_mf_*.dll`).
- Upstream third-party binaries bundled alongside Plugcam (such as `adb` from Android
  platform-tools) are never signed with the project certificate.

### Team roles

All project members with repository or signing access enforce multi-factor authentication (MFA) on
both GitHub and SignPath:

- **Committers and reviewers:** Maxim Esipov ([@Qwinty](https://github.com/Qwinty))
- **Approvers:** Maxim Esipov ([@Qwinty](https://github.com/Qwinty))

### Privacy policy

Plugcam has no servers and collects no analytics, crash reports, or telemetry. Video and audio stay
strictly between your phone and your PC over USB or your local Wi-Fi network.

Network requests made by Plugcam:

1. **GitHub update checks (enabled by default, toggleable off in Settings):** about 10 seconds after
   startup and once every 24 hours, Plugcam fetches the public release manifest JSON from GitHub
   (`github.com/Qwinty/plugcam/releases/latest/download/...`) to check whether a newer version is
   available. Plugcam does not attach device identifiers, user accounts, or telemetry to this
   request; GitHub receives only standard HTTPS connection metadata such as your IP address and
   User-Agent (see
   [GitHub Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement)).
   Update downloads happen only when you click **Update** (or on Linux, clicking **Download** opens
   GitHub Releases in your browser).
2. **Optional VB-CABLE download (Windows only, on explicit user request):** only if you click to
   install the virtual audio cable, Plugcam downloads the official VB-CABLE ZIP from VB-Audio and
   verifies its Authenticode signature before running it.
