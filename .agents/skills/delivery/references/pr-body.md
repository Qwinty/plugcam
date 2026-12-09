# PR body

The implementer writes this durable record of Standard work. Adapted from Matt Pocock's pr format.

```markdown
## Brief
<final brief: Goal, Acceptance, Non-goals, Data shape, Allowed paths, Verification, Mode>

## Summary
<one smallest useful view: call tree, file tree, diff sketch, pseudocode or Mermaid>

## Evidence
- **Before:** <failing test, output, screenshot or measurement>
- **After:** <the same check passing>
- `verify` passed at `<sha>` (tree `<tree>`).

## Review
- Actual writer(s): `<model>@<effort>` (include fallbacks and fixes)
- review-level: verify | review; triggers: <ids or none>; merge: agent | maxim
- Reviewed head: `<sha>` by `<model>@<effort>` (or "none: level verify")
- Routing: <requested/actual reviewer and fallback reason, or default route>
- Result: accepted | <blocking findings and their fixes>
- Notes: <remaining nonblocking findings, or none>

## Merge danger
**Door:** one-way | two-way  **Blast radius:** <one word>
<what could break, how it would show, what makes it safe>
```

Evidence is execution: name the command or artifact and the result. A one-way door includes
persisted formats, deleting data/evidence, public contracts and releases.
For changes under `app/src/**`, record the `pnpm ui:visual` result in `## Evidence`. Attach and embed
the rendered JPEGs (quality 92) showing the change, with before and after views where comparison applies.
Keep the labeled JPEG contact sheets available to the independent reviewer. Record the locales and screens
examined with vision during implementation and independent review, including German, Russian, and Japanese.
Reviewed head equals the merge candidate; after a rebase record both SHAs and identical `git patch-id --verbatim` values (whitespace counts).
Record actual authorship and reviewer changes; apply delivery's routing pointer and fallback.
