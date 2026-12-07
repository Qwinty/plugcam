---
status: accepted
---
# Local verification gates merges into main

Plugcam already builds Windows installers in Actions. Keep the merge gate local so developers can verify the exact candidate, including both Rust and frontend checks, from a worktree with its staged resources. `pnpm verify` records a clean tree pass that the pre-push hook checks when pushing `main`. CI separately enforces the 12 MiB Windows installer budget on the built NSIS artifact.

The PR brief records acceptance and evidence. `pnpm review:level` uses changed paths, size, and added lines to decide when independent review is required. Small changes can move with verification alone, while pipeline, persistence, release, and governance changes get explicit review or merge ownership.

A CI-only gate would depend on remote execution for every merge. Reviewing every change would also spend reviewer time on small, low-risk edits. The local gate and classifier preserve both paths and leave the evidence on the PR.
