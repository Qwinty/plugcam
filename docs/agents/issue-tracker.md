# Issue tracker: GitHub

Use `gh` inside the clone to work with [Plugcam issues](https://github.com/Qwinty/plugcam/issues).
Adapted from mattpocock/skills; tickets hold the work, PR briefs extend them.

- Create: `gh issue create --title "..." --body-file <file>`; write multiline text to that file first.
- Read: `gh issue view <number> --json number,title,body,labels,comments`.
- List: `gh issue list --state open --json number,title,body,labels`.
- Comment: `gh issue comment <number> --body-file <file>`.
- Label: `gh issue edit <number> --add-label "..."` or `--remove-label "..."`.
- Close: `gh issue close <number> --comment "<validated outcome>"`.

"Publish to the issue tracker" means create an issue; "fetch the ticket" means read it.
For tracer-bullet slices, record `Part of #parent` and `Blocked by: #number` in the body,
or use native sub-issues/dependencies when supported by the installed gh and repository.
A new issue starts in the inbox state. Use [triage labels](triage-labels.md) as they become available.
Claim unblocked work with `gh issue edit <number> --add-assignee @me`.
An issue is unblocked only when every blocker is closed. Resolve with evidence, then close it.
