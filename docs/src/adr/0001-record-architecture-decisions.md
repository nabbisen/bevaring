# ADR 0001: Record architecture decisions

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect

## Context

Bevaring is design-first. The architect designs, a development team
implements from handoffs, and the project owner reviews and authorizes.
People who did not take a decision must be able to find it, with its
reasons, long after it was taken. A decision that lives only in a
conversation is lost, and is then taken again, differently.

## Decision

Decisions that constrain many later changes are written as architecture
decision records in `docs/src/adr/`.

- A record is named `NNNN-words.md`. Numbers start at 0001, increase by
  one, and are never reused.
- A record has a title `# ADR NNNN: …`, a **Status**, a **Date**, who
  **Decides**, and the sections Context, Decision, Consequences and
  Alternatives considered.
- The status is one of `Proposed`, `Accepted`, `Superseded by ADR NNNN`,
  `Deprecated`.
- An accepted record is not rewritten. When the decision changes, a new
  record supersedes it and the old one says by which. Corrections of
  wording and links are allowed.
- Every record is listed in the [index](index.md).

A gate checks the numbering, the title, the status and the index
([ADR 0012](0012-quality-gates-as-code.md)).

**ADR or RFC?** An ADR records a decision and its reasons. An RFC scopes
one piece of work so that it can be reviewed and built. An RFC may lead to
an ADR, and names the ADRs it relies on. The roadmap decides what is built
and in which order; neither an ADR nor an RFC is a commitment to a date.

## Consequences

- The reasons for the architecture can be read in an hour.
- Changing a decision costs a new record. That cost is intended: it makes
  the change visible.
- The records must be kept true. A record that no longer describes the
  system is superseded, not left to mislead.

## Alternatives considered

- **Decisions inside RFCs only.** An RFC is about one piece of work and
  moves to `done/` with it. A decision that outlives the work would be
  hard to find there.
- **A wiki outside the repository.** It would not change in the same
  commit as the code it describes.
