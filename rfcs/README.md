# Bevaring RFCs

An RFC scopes one piece of work in enough detail that it can be reviewed
without a second design pass, and no more than that. RFCs are design notes,
not commitments: the [roadmap](../ROADMAP.md) decides which of them ship and
in what order.

## How this directory works

The lifecycle follows
[RFC 000 — RFC lifecycle policy](./done/000-rfc-lifecycle-policy.md), in its
5-folder variant. The folder an RFC is in is the source of truth for its
state.

| Folder | State | Meaning |
|---|---|---|
| `proposed/` | Proposed | Open for review. Nobody implements it yet; the design may change. |
| `accepted/` | Accepted | The design review is complete and the approval is recorded in the RFC. This is the only state in which implementation may start. |
| `done/` | Implemented | The work has shipped in a release. The RFC is a historical record. |
| `archive/` | Withdrawn or superseded | Kept as evidence that the design was considered. |
| `handoffs/NNN-slug/` | (none of its own) | Companion documents that tell the development team how to implement an accepted RFC: one handoff for each unit of work, and a `README.md` as their entry point. Their state is the state of their RFC. |

Rules that hold for every RFC:

- The file name is `NNN-slug.md`. Numbers start at 001, increase by one, and
  are never reused, even when an RFC is withdrawn.
- The header carries `**Status.**`, `**Tracks.**`, `**Touches.**` and
  `**Approval.**`.
- An RFC moves to `accepted/` only when it records who approved it and for
  which milestone. The project owner approves the roadmap and its
  milestones. The architect conducts the design review and approves the
  design. An RFC that changes a security boundary, breaks compatibility
  or changes the architecture in a major way needs the project owner's
  approval as well; its header says from the first draft on that it does.
- An RFC moves to `done/` in the commit that prepares the release that ships
  it.
- This index changes in the same commit as any move.
- RFCs are never deleted.

The fixed forms of an RFC, a handoff, a review request and a review are in
[`templates/`](./templates/).

## Index

The next free number is **005**.

### Accepted

| RFC | Title | Milestone | Implementation |
|---|---|---|---|
| [002](./accepted/002-changing-state-safely.md) | Changing state safely | 0.2.0 | By the development team, in four units: [the handoffs](./handoffs/002-changing-state-safely/README.md) |
| [003](./accepted/003-the-foundation-after-its-first-reading.md) | The foundation after its first reading | 0.2.0 | Built by the development team in one unit, approved on 2026-12-30; it moves to `done/` with the release that ships it: [the handoff](./handoffs/003-the-foundation-after-its-first-reading/README.md) |

### Proposed

| RFC | Title | Milestone | Waits for |
|---|---|---|---|
| [004](./proposed/004-the-pages-in-a-browser-as-a-gate.md) | The pages in a browser, as a gate | 0.2.0 | The trial of what it assumes, and the project owner's approval |

The roadmap lists the RFCs that are planned for the next milestones;
each is written when its milestone is next.

### Done

| RFC | Title | Shipped in |
|---|---|---|
| [000](./done/000-rfc-lifecycle-policy.md) | RFC lifecycle policy | Adopted at project start |
| [001](./done/001-foundation-and-walking-skeleton.md) | Foundation and walking skeleton | 0.1.0. Built by the architect; see [ADR 0002](../docs/src/adr/0002-architect-builds-the-foundation.md) |

### Archive

None.
