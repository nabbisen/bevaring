# Process

Bevaring is **schedule-first, design-first and RFC-compliant**. This page
says who does what, in which order, and what "ready" and "done" mean.

## Roles

| Role | Does | Decides |
|---|---|---|
| **Project owner** | Reviews and authorizes. Sets goals and priorities. | The roadmap and its milestones; the start and the release of a milestone; scope, risk and every decision marked "Owner" in the [register](../requirements/open-decisions.md) |
| **Architect** | Proposes the roadmap. Writes requirements, designs, decision records, RFCs and handoffs. Reviews the implementation. | Technical design, recorded as decision records and reported to the owner |
| **Development team** | Implements handoffs. Tests, documents and gives evidence. Reports what is unclear or wrong in a design. | How to implement inside the boundaries of a handoff |

## From an idea to a release

```text
roadmap ──► RFC ──► handoffs ──► implementation ──► review ──► release
 (owner       (architect      (architect)   (team, on a      (architect)   (owner
 authorizes)   designs;                      branch)                       authorizes)
               accepted when
               the milestone is
               authorized)
```

1. **Roadmap.** The architect proposes an ordered list of milestones, each
   with exit criteria and without dates
   ([ADR 0010](../adr/0010-versioning-and-releases.md)). The owner reviews
   and authorizes. Work on a milestone starts only then.
2. **RFC.** For each piece of work of an authorized milestone the
   architect writes an RFC in `rfcs/proposed/`. It scopes the work, states
   the design and its invariants, and names the requirements it serves.
   When its design review is complete it moves to `rfcs/accepted/`. Only
   an accepted RFC is implemented.
3. **Handoffs.** The architect splits an accepted RFC into units of work
   and writes one handoff per unit in `rfcs/handoffs/NNN-slug/`. A handoff
   is what a developer builds from.
4. **Implementation.** The team implements one unit on one branch and
   opens a pull request.
5. **Review.** The architect reviews the pull request against the handoff.
   Continuous integration must pass.
6. **Release.** When the exit criteria of the milestone are met, the
   architect prepares the release and the owner authorizes it.

The lifecycle of an RFC, and the folders that express it, are defined by
[RFC 000](https://github.com/nabbisen/bevaring/blob/main/rfcs/done/000-rfc-lifecycle-policy.md).
The index of all RFCs is
[rfcs/README.md](https://github.com/nabbisen/bevaring/blob/main/rfcs/README.md).

## A handoff is ready when

- its RFC is in `rfcs/accepted/`;
- it states its purpose, the requirements it serves, what changes and
  what must not change;
- its acceptance criteria are numbered, observable, and have one answer
  each;
- it names the tests to write and the documents to update;
- it names the units it depends on, and they are merged.

## Working on a unit

- Build what the handoff says, inside the boundaries it names. The
  conventions are in the [development guide](./development.md).
- **When the handoff is unclear, incomplete or wrong, stop and ask.** Do
  not guess, and do not quietly build something else. A handoff that
  turns out wrong is corrected by the architect, in the handoff, before
  the work continues.
- **When you see a better design, say so.** It may become an amendment of
  the RFC. It does not become a surprise in a pull request.
- Do not widen the scope. A problem found on the way that is not part of
  the unit is reported, not fixed in passing.
- Every prohibited shortcut of the handoff stays prohibited, even when it
  would make a test pass.

## A unit is done when

1. every acceptance criterion of the handoff is met, with a test or an
   observation that proves it;
2. `python3 -B tools/gate.py` passes on the branch;
3. the documents the handoff names are updated in the same pull request;
4. `CHANGELOG.md` has an entry when the change is visible to a user or an
   operator;
5. the pull request carries its evidence (below);
6. the architect has approved it and continuous integration has passed.

## The review request

A pull request for a unit contains:

- the handoff it implements;
- for each acceptance criterion, the test or observation that proves it;
- the summary lines of the gates, and the guard's report of duration and
  peak temperature for the heavy ones when run on a shared machine;
- the tests that were added, and how each new check was shown to fail on
  a deliberate violation;
- anything that deviates from the handoff, with the reason and the
  architect's agreement;
- what a reviewer should look at first.

## What needs whose word

| Act | Needs |
|---|---|
| Starting a milestone | The owner's authorization of the roadmap entry |
| Accepting an RFC | The architect's design review, for an authorized milestone |
| Merging a unit | The architect's approval, and passing gates |
| Changing a requirement | A change of the requirements baseline first, with its reason; the owner for anything marked Baseline |
| Changing an accepted decision | A new decision record that supersedes the old one |
| Closing an open decision | The person named in the register, recorded with date and evidence |
| Releasing | The exit criteria, passing gates on the commit to be tagged, and the owner's authorization |

## Where each kind of statement lives

| Statement | Place |
|---|---|
| What the product must do | [Requirements](../requirements/index.md) |
| Why the system is built this way | [Decision records](../adr/index.md) |
| How the system is built | Design pages of this book |
| What is built next, and in which order | `ROADMAP.md` |
| What one piece of work is, in detail | An RFC and its handoffs |
| What changed for users and operators | `CHANGELOG.md` |
