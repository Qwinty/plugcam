---
name: delivery
description: 'Run a non-Fast change from intent to merge in this repo: brief, implement in a worktree, verify, review-level, fresh review, PR body, merge. «сделай», «реализуй», «доведи до PR».'
---

# Delivery

## Modes and roles
Fast: a local fix with no behavior or boundary change; edit, run the narrowest check, done.
Standard: everything else. Project-defined risky modes use AGENTS.md's extra evidence gates.
The orchestrator owns intent, briefs and the merge call; it reads reports, not diffs.
The implementer writes within allowed paths in its own worktree. A fresh reviewer edits nothing.
Without orchestration tools one session plays orchestrator and implementer; review remains a fresh session.

## Routing
When coding delegation or independent review is needed, read the available global `model-routing` skill.
If unavailable, use a fresh reviewer from another model family than the actual writer.
If that reviewer cannot be started, report the blocked review gate; the writer never supplies its verdict.

## Intent and batches
Work that needs more than one ticket starts from AGENTS.md's How work runs flow (grilling, to-spec, to-tickets).
A single task resolves acceptance with Maxim directly; use domain-modeling for new terms or a hard-to-reverse trade-off.
Write one [brief](references/brief.md) per task: it extends the ticket, or stands alone for a task without one.
Disjoint allowed paths may run in parallel; overlapping paths run in sequence. Wide refactors expand–contract.
Each task starts from current main with a branch, worktree, base SHA and relevant GLOSSARY terms.

## Implementer
1. Add a failing behavior test first where cheap, then build thin slices inside the allowed paths.
   Run targeted tests and affected typechecks while iterating.
   For any change under `app/src/**`, run `pnpm ui:visual` and capture the screenshots described in [PR evidence](references/pr-body.md).
   Use a vision-capable agent to open and inspect the rendered JPEGs and contact sheets, including German, Russian, and Japanese.
   Fix visual findings and rerun the check. Carry the JPEG paths and inspection findings into review.
2. Commit, then run the repo's `verify` entrypoint. Every gate must pass and cache the clean candidate.
3. Run `review-level <base> <candidate>` through the repo's entrypoint; the script chooses the level.
   Report a mismatch with the brief's risk mode before continuing.
4. At level `review`, open one fresh reviewer with the brief, pinned diff range, allowed paths,
   full classifier output and focus, actual writer(s)/effort, and instructions to edit nothing.
   For `ui-visual`, the independent reviewer runs `pnpm ui:visual`, opens the rendered JPEGs with vision
   including German, Russian, and Japanese, and checks that the PR evidence shows the change.
   Apply global code-review if available (one fresh reviewer reporting the Spec and Standards axes in separate sections); otherwise use
   CODING_STANDARDS plus the final brief. Report an accepted/blocking verdict pinned to the candidate SHA.
5. Fix the whole blocking list in one round, commit, verify, classify, and start a fresh reviewer.
   Carry the original brief, findings, responses, unresolved objections and fix delta into each round.
   At most two fix rounds per gate; if the second fails, name the shared premise, check it and report `stopped`.
6. Fill [the PR body](references/pr-body.md) and report:
```text
task: <name>  branch: <branch>  pr: <url or local>
candidate: <sha>  base: <sha>
writer: <actual model>@<effort> (all writers, including fixes)
verify: pass (skills:check, diff:check: pass)
review-level: verify | review  triggers: <ids or none>  merge: agent | maxim
review: none | accepted at <sha> by <model>@<effort> | stopped: <reason>
routing: <fallback reason and any exception, or none>
notes: <limitation or none>
```

## Merge and lessons
The orchestrator re-runs review-level on the exact branch head and checks AGENTS.md Merging conditions.
Merge one at a time locally only for `merge: agent`; leave Maxim-only paths for Maxim.
After a merge, rebase the next branch and rerun verify and review-level.
A verdict survives only when `git patch-id --verbatim` (fed raw patch bytes, never decoded text) matches the reviewed change;
record both SHAs and the evidence in the PR body, otherwise obtain a fresh review.
Run global retro after two fix rounds, an escaped defect or cost far above the task.
A lesson becomes a review-level trigger with a test, another mechanical check, or lastly a judgement line
in CODING_STANDARDS. Finish with the PR link, validation, review route and merge danger.
