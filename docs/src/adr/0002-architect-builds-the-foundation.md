# ADR 0002: The architect builds the foundation; the development team builds everything after it

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect, within the process the project owner set

## Context

The process of the project is: the architect designs and writes an RFC and
its handoffs; a development team implements them; the architect reviews.

At the start of the project there was no code, no convention, and several
unproven assumptions about the platform. The first milestone is different
in kind from the ones after it:

- Its content is the architecture itself: the crate boundaries, the way a
  tenant scope reaches every query, the statement catalogue and its
  isolation tests, the way a page is rendered and tested, the gates.
- A handoff says "follow the pattern of …". For the first milestone there
  is no pattern to point at yet.
- The assumptions had to be validated by running code before anything was
  designed on top of them.

## Decision

1. **Milestone 0.1.0 is designed and built by the architect**, as one
   piece: [RFC 001](https://github.com/nabbisen/bevaring/blob/main/rfcs/accepted/001-foundation-and-walking-skeleton.md).
   It has no handoff documents.
2. **From milestone 0.2.0 on, every RFC is implemented by the development
   team from handoffs.** The architect designs, answers questions and
   reviews. The architect does not implement product code after 0.1.0,
   except to repair a defect of the foundation that blocks the team.
3. The foundation contains **one worked example of every pattern** the
   team will repeat: a port and its adapter, a statement with its
   isolation test, a use case with its permission, a page with its tests,
   a text in two languages, a route, a policy check, an end-to-end check.

## Consequences

- The team starts from working code and from gates that already hold,
  instead of from a description of them.
- The foundation has one author. The gates, the tests, this documentation
  and the owner's review stand in for a second pair of eyes. The team's
  first task includes reading the foundation and reporting what is unclear
  or wrong.
- After 0.1.0 the architect's time goes to design and review, which is
  where the process needs it.

## Alternatives considered

- **Handoffs from the first line.** The architect would have written
  handoffs for conventions that did not exist, and the team would have had
  to invent them. The result would have been reviewed against nothing.
- **The architect implements permanently.** It does not scale, and it
  removes the review between design and implementation.
