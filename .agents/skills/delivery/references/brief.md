# Brief

The brief is the first PR-body section and the contract shared by implementer and reviewer.
Keep it to one screen and name observable behavior. For a ticket, link it and take Goal and Acceptance from it
(its scenarios and their evidence included); add only what the ticket leaves out.

```markdown
## Brief
**Goal:** <what changes for whom>
**Acceptance:**
- <observable outcome, checked by a named command, behavior test or artifact>
**Non-goals:** <scope boundaries>
**Data shape:** <type, table, state machine or registry; n/a for a pure fix>
**Allowed paths:** <files or directories the implementer may change>
**Verification:** <targeted tests, full verify entrypoint and any risk-mode evidence>
**Mode:** Fast | Standard | <project risky mode> — <reason>
```

Use GLOSSARY.md vocabulary; capture a newly resolved term there immediately.
A lasting hard-to-reverse trade-off goes into an ADR. When scope changes, update the brief;
the reviewer uses its final version. Every acceptance line must be independently checkable.
