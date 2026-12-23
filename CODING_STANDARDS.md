# Coding standards
Read when writing, designing, or reviewing code. Judgement calls live here; anything a tool can check is a check
(table at the end). The reviewer also applies code-review's smell baseline; a rule here overrides it.

## Shape
- Use the terms in the Plugcam domain guide. Resolve unfamiliar terms when they arise.
- Choose the data shape first (type, table, state machine, registry) over scattered conditionals.
- Deep modules: much behavior behind a small interface; code that changes together lives together,
  one folder per feature or tool, its test beside it.
- Single owner per shared domain calculation, client, or boundary adapter: search by concept and domain literal (`rg -i 'nominal.range|MFNominalRange'`) and extend the canonical module in `AGENTS.md` before writing a new helper or formula (only session scratch outside the repo and `docs/research/` are exempt; committed `scripts/` share canonical owners). When merging duplicates into a canonical owner, add the corresponding ban/boundary rule in the same change.
- Layer dependencies point inward (`ui/cli/scripts` → `domain/core`); encode mechanical boundary or single-owner rules in `lint` (`no-restricted-imports` or `ast-grep`) with an error message naming the canonical module to import instead.
- Validate unknown values once at the boundary that owns them (CLI, config, network, files, LLM output) and pass typed values inward; do not defensively re-validate internal types, constructors, or guaranteed runtime APIs.
- Keep flows in one function with the happy path at the top; extract a helper below it only when reused, hiding a genuinely complex boundary, or naming a real domain step (`requireConfig`), never as a single-use pass-through.

## Change
- Smallest change that solves the problem; delete what it makes obsolete in the same change.
- Do not silently expand scope for theoretical robustness or vanishingly unlikely race/security edge cases. Interactive sessions state the failure mode, likelihood, and complexity cost for buy-in; autonomous writers omit the guard and record `Not handled: failure — likelihood — cost` in the PR/handoff notes.
- Migrate callers, then delete the old API in the same wave; no compatibility shim without a dated reason.
- Fix root causes and let internal errors propagate; catch only at boundaries that recover, translate, or add context, and any guard that silences a crash needs a reason in the PR body.

## Tests
- Test real implementation behavior at the highest existing seam without mutating `globalThis` or duplicating production logic into tests; delete a test that passes when every import returns undefined or that only exercises an unreachable internal type violation.

## Comments
- Comment only a non-obvious why the code cannot show; no narration or commented-out code.

## Project-specific judgement calls

- Scrutinize new Rust crates and npm dependencies for impact on installer size, memory, and startup. Keep build tools in development dependencies.
- Keep the video pipeline in the Rust backend. Svelte renders settings, status, and a downscaled preview through the IPC bridge. Keep the WebView2 `--disable-gpu` flag and destroy the window on close-to-tray to release its processes.
- Preserve the module contracts that let Windows and Linux share the app and pipeline. Keep DirectShow registration and the virtual camera implementation in their platform owners, including the C++ DLL under `vcam/`.
- Protect the one-button main flow and native system look. Add controls only when the task needs the user to make a new decision.
- English (`app/src/lib/locales/en.ts`) is the primary UI language. In the other 12 locales, preserve the meaning within each control's length budget. Check the rendered UI for clipping and overflow.

## Enforced by checks (rule → check)

| Rule | Check |
| --- | --- |
| Changed lines are free of whitespace errors and conflict markers | `diff:check` runs `git diff --check` against the merge base with `origin/main`. |
| Vendored skill bytes agree with the lock and Claude mirror | `skills:check` runs `node scripts/skills-sync.mjs --check`. |
| Frontend lint warnings and unused disable directives fail the gate, and TypeScript suppression comments need descriptions | `lint` runs Oxlint with `--deny-warnings --report-unused-disable-directives` over `app/src` and enables `typescript/ban-ts-comment`. |
| Rust lint warnings fail the gate | `rust:lint` runs `cargo clippy --all-targets -- -D warnings` and builds dependencies unoptimized, since clippy never runs the app. |
| Svelte and TypeScript diagnostics pass | `typecheck` runs `pnpm check` with `svelte-check`. |
| All three manifest versions agree and `package.json` uses CRLF | `version:check` runs `node scripts/version-check.mjs`. |
| Rust behavior tests pass in the release profile | `test` runs `cargo test --profile release-fast`. |
| Frontend pure logic (status, crop geometry, markdown) stays covered | `app:test` runs `pnpm test` over every `app/src/**/*.test.mjs`. |
| Locale dictionaries match the frontend and backend registries, preserve English keys and placeholders, and fit compact copy budgets | `i18n:check` validates the TypeScript dictionaries and both locale registries. |
| UI changes fit across locales and window sizes and include reviewed screenshots | The `ui-visual` review-level trigger requires `pnpm ui:visual`, vision inspection, and screenshots in the PR evidence. |
| Gate cache, classifier, canonical paths, version check, updater-safe release notes, site generator, and i18n and visual check logic stay covered | `gate:test` runs the eight Node test suites. |
| New lint or type suppressions get review | The review-level `suppression` trigger flags added directives including Rust `#[allow(...)]` and `#![allow(...)]`. |
| Windows NSIS installer is at most 12 MiB | `.github/workflows/build.yml` prints each installer size in MiB and checks the byte limit after bundling. |
