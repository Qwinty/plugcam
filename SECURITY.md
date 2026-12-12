# Security policy

## Supported versions

| Version | Supported |
|---|---|
| 0.4.x (latest release) | yes |
| < 0.4.0 | no |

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
- Windows SmartScreen may show "Windows protected your PC". Plugcam's Windows installer and program
  are unsigned for now (there is no Windows code-signing certificate), and SmartScreen warns about
  unsigned or newly published apps that have no established reputation.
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
