---
status: accepted
decided-by: Maxim, 2026-12-17
---

# License the first-party Windows 11 Media Foundation camera source under Apache-2.0

Supersedes [ADR-0003](0003-windows-11-media-foundation-vcam.md) solely on the license of `vcam/mf/`; all technical, product, security, and packaging decisions in ADR-0003 remain in force unchanged.

## Decision

- License the first-party clean-room Windows 11 Media Foundation COM source in `vcam/mf/` (`plugcam_mf_<version>.dll`) under the repository's root **Apache License 2.0** (`LICENSE`), not MIT.
- Keep `vcam/LICENSE` (MIT) and the bundled `licenses/softcam-LICENSE.txt` notice scoped strictly to the third-party Softcam DirectShow fork (`vcam/src/`, `plugcam_cam.dll`).
- Keep `vcam/mf/` strictly clean-room with no GPL-2.0 `BestCam` code.

## Consequences

- Source headers (`vcam/mf/include/plugcam_mf_abi.h`), the root `LICENSE`, `THIRD_PARTY_NOTICES.md`, and the Windows installer license/notices all agree on Apache-2.0 for first-party Plugcam binaries without requiring a separate MIT notice for `plugcam_mf_<version>.dll`.
- All other ADR-0003 terms (opt-in on installed Windows 11 in `Program Files`, HKLM registry truth, single `Plugcam Camera` UAC switch, app-lifetime session, fail-closed Session-0 shared-memory security, versioned locked-DLL upgrades, and explicit error UX) carry forward unchanged.
