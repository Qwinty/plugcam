# Architecture decisions
Write an ADR only when all three hold: hard to reverse; surprising without context; a real trade-off.
Task intent (goal, acceptance, scope) lives in the PR brief. Process lives in `.agents/skills` and `scripts/`.

File `NNNN-kebab-title.md`, next free number, never reused. Minimum body:
    # <Decision as a sentence>
    <1–3 sentences: context, decision, why>
Optional only when useful: frontmatter `status: proposed | accepted | superseded by NNNN`,
`## Considered options`, `## Consequences`.
An accepted ADR is never rewritten: write a new one and mark the old `superseded by NNNN`.
A change that contradicts an ADR names it and either changes course or supersedes it.
An intent decision (what the product promises or does) carries `status` and `decided-by`; an agent writes it as
`proposed`, and only Maxim's yes makes it `accepted`. Full rules: the global `domain-modeling` skill, `ADR-FORMAT.md`.

## Index
- [0001](0001-local-gates-and-lean-delivery.md) Local gates and lean delivery
- [0002](0002-phone-microphone-audio.md) Phone microphone audio capture and virtual microphones
- [0003](0003-windows-11-media-foundation-vcam.md) Windows 11 Media Foundation virtual camera (superseded by 0004 on `vcam/mf/` license)
- [0004](0004-mf-vcam-apache-2-0-license.md) License first-party `vcam/mf/` under Apache-2.0
