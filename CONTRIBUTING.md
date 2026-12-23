# Contributing to Plugcam

Bug reports, phone and app compatibility reports, translations and code pull requests are all welcome.

## Reporting bugs and compatibility

Use the [issue forms](https://github.com/Qwinty/plugcam/issues/new/choose). The quickest way to a fix
is a report file from Plugcam: **Settings → Diagnostics → Save report**. It saves a `.txt` to
Downloads, with phone serials and your user folder already hidden. For a problem that keeps coming
back, turn on **Detailed log** first, repeat the problem, then save the report and attach it.

For questions and ideas, use [Discussions](https://github.com/Qwinty/plugcam/discussions).
For security problems, read the [security policy](SECURITY.md) first.

## Development setup

- Build steps for Windows and Linux: [README.md#build-from-source](README.md#build-from-source).
- Project map, invariants and canonical modules: [AGENTS.md](AGENTS.md).
- Code style and review rules: [CODING_STANDARDS.md](CODING_STANDARDS.md).
- Linux changes are verified in WSL: [docs/agents/linux-wsl.md](docs/agents/linux-wsl.md).

## Before opening a pull request

- Keep the change focused, and extend the module that already owns the behavior (see the list in `AGENTS.md`).
- Run `pnpm verify`. It is the local merge gate: lint, Rust clippy, typecheck, version check, site
  check, i18n check, Rust tests and script tests. It stops at the first failure; `--no-fail-fast`
  reports them all, and `--all` runs every step even when an earlier pass covers it.
- Keep Plugcam light, native and one-button: no Electron, no FFmpeg, no phone APK, and video stays in Rust.
