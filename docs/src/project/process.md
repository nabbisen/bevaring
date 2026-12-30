# Process

Bevaring is **schedule-first, design-first and RFC-compliant**. This page
says who does what, in which order, and what "ready" and "done" mean.

## Roles

| Role | Does | Decides |
|---|---|---|
| **Project owner** | Reviews and authorizes. Sets goals and priorities. | The roadmap and its milestones; the start and the release of a milestone; scope, risk and every decision marked "Owner" in the [register](../requirements/open-decisions.md); every design that changes a security boundary, breaks compatibility or changes the architecture in a major way |
| **Architect** | Proposes the roadmap. Writes requirements, designs, decision records, RFCs and handoffs. Reviews the implementation. | Technical design, recorded as decision records and reported to the owner |
| **Development team** | Implements handoffs. Tests, documents and gives evidence. Reports what is unclear or wrong in a design. | How to implement inside the boundaries of a handoff |

## From an idea to a release

```text
roadmap ──► RFC ──► handoffs ──► implementation ──► review ──► release
 (owner       (architect      (architect)   (team; handed    (architect)   (owner
 authorizes)   designs and                   in with a                     authorizes)
               reviews; the                  review request)
               owner approves
               what changes a
               security boundary)
```

1. **Roadmap.** The architect proposes an ordered list of milestones, each
   with exit criteria and without dates
   ([ADR 0010](../adr/0010-versioning-and-releases.md)). The owner reviews
   and authorizes. Work on a milestone starts only then.
2. **RFC.** For each piece of work of an authorized milestone the
   architect writes an RFC in `rfcs/proposed/`. It scopes the work, states
   the design and its invariants, and names the requirements it serves.
   It moves to `rfcs/accepted/` when the architect's design review is
   complete. An RFC that changes a security boundary, breaks
   compatibility or changes the architecture in a major way needs the
   owner's approval as well, and says so in its header. Only an accepted
   RFC is implemented.
3. **Handoffs.** The architect splits an accepted RFC into units of work
   and writes one handoff per unit in `rfcs/handoffs/NNN-slug/`. A handoff
   is what a developer builds from. A `README.md` beside the handoffs is
   their entry point: it lists the units and their order, says what holds
   for all of them, and records the outcome of each review.
4. **Implementation.** The team implements one unit at a time and hands
   it in with a review request: the commit, and the evidence for it.
5. **Review.** The architect reviews the unit against its handoff, on the
   commit the request names, and records the outcome. Continuous
   integration must have passed on that commit.
6. **Release.** When the exit criteria of the milestone are met, the
   architect prepares the release and the owner authorizes it. The
   section [Before a release](#before-a-release) says what preparing
   includes.

This page describes what is handed over, by whom, and what it must
contain. It does not say how the members of the team share the repository
among themselves; that is their own working agreement. **People outside
the team** contribute through pull requests, as
[CONTRIBUTING.md](https://github.com/nabbisen/bevaring/blob/main/CONTRIBUTING.md)
describes.

The lifecycle of an RFC, and the folders that express it, are defined by
[RFC 000](https://github.com/nabbisen/bevaring/blob/main/rfcs/done/000-rfc-lifecycle-policy.md).
The index of all RFCs is
[rfcs/README.md](https://github.com/nabbisen/bevaring/blob/main/rfcs/README.md).

## Before a release

Passing gates are necessary and not enough. On the state that is to be
released, the architect also sees to this, and records each result:

1. **A security audit**, by a reader who did not write what is audited.
   Every finding is reproduced before it is fixed, every fix is held by
   a check, and the findings with what was done about them are a run of
   the [validation record](../design/validation.md). When the release
   brings a new flow of data, a new integration or a change of sign-in
   or authorization, the threat model of the
   [security design](../design/security.md) is brought up to date.
2. **A look at the pages in a browser**, in both languages, in a narrow
   window and at the size of a desk, until a gate does that. The result
   is a run of the validation record as well.
3. **Every document read against what is built.** A page says "built"
   only for what is built.
4. **A report of readiness for the owner.** It names the version and the
   commit; what is in the release and what is not; which gates and
   checks ran on that commit, where, and with what result; the supported
   environments; what is known to be wrong; what a migration means for
   existing data; how to go back; and the architect's recommendation.

The owner authorizes one named commit. The release commit and the tag
follow [ADR 0010](../adr/0010-versioning-and-releases.md): every gate
passes on the commit that is tagged.

## A handoff is ready when

- its RFC is in `rfcs/accepted/`;
- it states its purpose, the requirements it serves, what changes and
  what must not change;
- its acceptance criteria are numbered, observable, and have one answer
  each;
- it names the tests to write and the documents to update;
- it names the units it depends on, and they are on `main`.

## Working on a unit

- Build what the handoff says, inside the boundaries it names. The
  conventions are in the [development guide](./development.md).
- **When the handoff is unclear, incomplete or wrong, stop and ask.** Do
  not guess, and do not quietly build something else. A handoff that
  turns out wrong is corrected by the architect, in the handoff, before
  the work continues.
- **When you see a better design, say so.** It may become an amendment of
  the RFC. It does not become a surprise in a review request.
- Do not widen the scope. A problem found on the way that is not part of
  the unit is reported, not fixed in passing.
- Every prohibited shortcut of the handoff stays prohibited, even when it
  would make a test pass.

## A unit is done when

1. every acceptance criterion of the handoff is met, with a test or an
   observation that proves it;
2. every gate passes in continuous integration on the commit that is
   handed in; before the push, the gates the change touches passed on
   the developer's machine
   ([ADR 0016](../adr/0016-which-gates-run-where.md));
3. the documents the handoff names are updated in the same unit;
4. `CHANGELOG.md` has an entry when the change is visible to a user or an
   operator;
5. the review request carries its evidence (below);
6. the architect has approved it and continuous integration has passed on
   that commit.

## The review request

A review request for a unit contains:

- the handoff it implements, and the commit that is handed in;
- for each acceptance criterion, the test or observation that proves it;
- the summary lines of the gates, and the guard's report of duration and
  peak temperature for the heavy ones when run on a shared machine;
- the tests that were added, and how each new check was shown to fail on
  a deliberate violation;
- anything that deviates from the handoff, with the reason and the
  architect's agreement;
- every check that was not run on that commit, and what is known not to
  work;
- what a reviewer should look at first.

Its fixed form is
[rfcs/templates/review-request.md](https://github.com/nabbisen/bevaring/blob/main/rfcs/templates/review-request.md).
Nothing is reported as passed that was not run on the commit the request
names.

## The review

The architect reviews a unit against its handoff, its RFC and the
requirements they serve: whether it is correct and complete, whether it
stays inside its scope and its boundaries, whether its tests would notice
a defect, and whether its evidence holds. A review does not approve work
because its tests pass, and does not refuse work because it was built
differently than the reviewer would have built it.

A review ends with one of six outcomes:

| Outcome | Means |
|---|---|
| **Approved** | The unit is done. |
| **Conditionally approved** | The unit is done when the conditions named in the review are met. They are small enough to be seen without a further round. |
| **Corrections required** | The unit comes back for a further round, with the corrections the review names. |
| **Design reconsideration required** | The design cannot stay as it is. The architect changes the RFC or the handoff first. |
| **Requirements clarification required** | A requirement is unclear or contradicts another. It is clarified first. |
| **Awaiting the owner's decision** | The review found something that is the owner's to decide. |

The fixed form of a review is
[rfcs/templates/review.md](https://github.com/nabbisen/bevaring/blob/main/rfcs/templates/review.md).
The outcome of each review is recorded in the `README.md` of the
handoffs.

## What needs whose word

| Act | Needs |
|---|---|
| Starting a milestone | The owner's authorization of the roadmap entry |
| Accepting an RFC | The architect's design review, for an authorized milestone. The owner's approval as well, when the RFC changes a security boundary, breaks compatibility or changes the architecture in a major way |
| A unit counting as done | The architect's approval of its review request, and passing gates |
| Changing a requirement | A change of the requirements baseline first, with its reason; the owner for anything marked Baseline |
| Changing an accepted decision | A new decision record that supersedes the old one |
| Closing an open decision | The person named in the register, recorded with date and evidence |
| Releasing | The exit criteria, what [Before a release](#before-a-release) asks, passing gates on the commit to be tagged, and the owner's authorization of that commit |

## Where each kind of statement lives

| Statement | Place |
|---|---|
| What the product must do | [Requirements](../requirements/index.md) |
| Why the system is built this way | [Decision records](../adr/index.md) |
| How the system is built | Design pages of this book |
| What is built next, and in which order | `ROADMAP.md` |
| What one piece of work is, in detail | An RFC and its handoffs |
| What changed for users and operators | `CHANGELOG.md` |
