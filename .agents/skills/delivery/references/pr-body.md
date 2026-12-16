# PR body

The implementer writes this durable record of Standard work. Lead with what a human needs to scan quickly; keep the full brief and review audit in collapsed `<details>` blocks so they stay searchable via `gh pr view` without burying the summary.

```markdown
## What changed
<2–4 plain sentences for a human, plus one smallest useful view when it helps: file tree, call tree, diff sketch or Mermaid>

## Evidence
- **Before:** <failing test, output, measurement or uploaded screenshot>
- **After:** <the same check passing or uploaded screenshot>
- `verify` passed at `<sha>` (tree `<tree>`).

## Merge danger
**Door:** one-way | two-way  **Blast radius:** <one word>
<what could break, how it would show, what makes it safe>

<details>
<summary>Brief</summary>

<final brief: Goal, Acceptance, Non-goals, Data shape, Allowed paths, Verification, Mode>
</details>

<details>
<summary>Review</summary>

- Actual writer(s): `<model>@<effort>` (include fallbacks and fixes)
- review-level: verify | review; triggers: <ids or none>; merge: agent | maxim
- Reviewed head: `<sha>` by `<model>@<effort>` (or "none: level verify")
- Routing: <requested/actual reviewer and fallback reason, or default route>
- Result: accepted | <blocking findings and their fixes>
- Notes: <remaining nonblocking findings, or none>
</details>
```

Evidence is execution: name the command or artifact and the result. A one-way door includes
persisted formats, deleting data/evidence, public contracts and releases.
Reviewed head equals the merge candidate; after a rebase record both SHAs and identical `git patch-id --verbatim` values (whitespace counts).
Record actual authorship and reviewer changes; apply delivery's routing pointer and fallback.

## Visual evidence (`app/src/**`)

- Run `pnpm ui:visual`, keep the labeled JPEG contact sheets locally for the independent reviewer, and record the locales and screens examined with vision during implementation and review (including `de`, `ru`, and `ja`).
- Select 2–6 fixture-rendered JPEGs (quality 92) that directly show the change (before/after pairs where comparison applies). Upload only fixture renders from `ui:visual`; exclude real-phone captures (serial numbers, IPs, pairing codes) because uploaded images on a public repo are permanent.
- Publish the selected images with `gh pr-artifact` as one Markdown artifact named `visual-evidence` (`--attach`, `--commit ""`), read back the rewritten `user-attachments` URLs, and embed those URLs directly in `## Evidence` so every reader sees them without opting into Feature Preview:
  ```sh
  gh pr-artifact publish <PR-NUMBER> --name visual-evidence --commit "" --body-file evidence.md --attach ./before.jpg --attach ./after.jpg
  gh pr-artifact view <PR-NUMBER> <ARTIFACT-NUMBER> --json body --jq .body
  ```
- Keep the PR body self-contained: embed the uploaded URLs in `## Evidence` without directing readers to the preview Artifacts tab. If upload fails, write `images unavailable: <reason>` instead of local paths such as `.cache/...`.
- Limit artifacts to Markdown + `--attach` on visual PRs (skip HTML artifacts, full contact-sheet dumps, and non-UI artifacts).
