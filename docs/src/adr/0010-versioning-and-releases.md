# ADR 0010: Versions, releases and the schedule without a calendar

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect, within the process the project owner set

## Context

The project is schedule-first: the roadmap is made before the work. The
project owner reviews and authorizes it. The schedule does not need a
calendar; a date is given only where it is necessary and reasonable.

## Decision

**Schedule**

1. The roadmap is an **ordered list of milestones**. A milestone has a
   purpose, a scope, what it leaves out, and **exit criteria** that can be
   observed. It has no date.
2. The architect proposes the roadmap. **A milestone starts when the
   owner has authorized it**, and it is finished when its exit criteria
   are met, not when time has passed.
3. A date appears only for a reason outside the project, for example an
   agreed pilot start, and is then written with that reason.

**Versions**

4. Versions follow Semantic Versioning. Before 1.0, **a milestone is a
   minor version** (0.1.0, 0.2.0, …) and a correction is a patch version.
5. The whole workspace has one version.
6. **Tags have no prefix**: `0.1.0`, not `v0.1.0`.
7. Before 1.0 no interface is promised to stay. One thing is promised
   from the first release: **a released migration is never edited**; the
   schema changes only by new migrations.

**Releases**

8. A release is prepared by one commit that sets the version, completes
   `CHANGELOG.md`, and moves the RFCs that ship to `rfcs/done/`.
9. A release is tagged when the exit criteria of its milestone are met,
   **every gate passes on the commit to be tagged**, and the owner has
   authorized the release.
10. `CHANGELOG.md` is written for a reader who uses or operates Bevaring.
    It follows the form of "Keep a Changelog".

**The step to 1.0.0** (the project owner's rule, stated on 2027-01-02)

11. The minor version counts on beyond nine: 0.10.0 follows 0.9.0. A
    version is three numbers, compared number by number and never as
    text.
12. **1.0.0 is never the next number.** It is released when the project
    owner decides so, clearly and as a decision of its own. No count of
    milestones, no exit criterion and no report of readiness stands for
    that decision.
13. What the architect owes to it is a report of readiness: the launch
    criteria with their evidence, what is open, and what the first
    promise of compatibility would name. The
    [roadmap](https://github.com/nabbisen/bevaring/blob/main/ROADMAP.md#the-decision-for-100)
    places it.

## Consequences

- Progress is measured by what works, with evidence, instead of by time.
- The owner has two decision points per milestone: its start and its
  release.
- Without dates, nobody outside the project can plan against it. When
  that is needed, the date is added with its reason.
- The promise of point 7 is held by a gate. The commit that prepares a
  release records the checksum of every migration it ships, in
  `tools/released-migrations.toml`, and from then on the `policy` gate
  refuses a released migration that has changed.

## Alternatives considered

- **Calendar versioning.** It says when something was released, not what
  it means for compatibility.
- **Time-boxed iterations.** They would add a calendar that the owner
  explicitly does not want.

## Corrections

- **2026-12-29.** The last consequence was added when the gate for
  point 7 was built, before the first release. The decision is unchanged.
- **2027-01-02.** Points 11 to 13 were added. Until then this record
  said only that a milestone is a minor version before 1.0, which left
  open what follows 0.9.0 and who decides the step to 1.0.0. The project
  owner stated the rule.
