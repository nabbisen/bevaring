# ADR 0016: Before a push, the gates a change touches; continuous integration runs all of them

**Status.** Accepted
**Date.** 2026-12-30
**Decides.** Architect, following the project owner's rule for machines
that developers share.

## Context

[ADR 0012](0012-quality-gates-as-code.md) made the gates one program and
said: "A change is ready to be pushed when every gate passes." The
process page and the first handoff repeated it as "run all eight gates
before each push".

Two things speak against that sentence as it was read.

- The project owner's rule for a machine that several projects and
  workers share: where continuous integration exists, it is the full
  matrix. Before a push, a developer runs what the change touches, and
  does not run locally what continuous integration runs on the same
  commit anyway. The rule keeps a shared machine cool and usable.
- The first run of the development team, on such a machine: a gate
  waited 25 minutes for the processor to cool down, behind the builds of
  other projects, and did not start.

The architect had written the sentence without checking it against that
rule. The team's first reading of the foundation found the
contradiction.

## Decision

1. **Continuous integration runs every gate on every push**, and its
   result on a commit is the statement that the gates pass on that
   commit. A unit is handed in, and a release is tagged, on a commit for
   which that run has passed.
2. **Before a push, a developer runs the gates that the change touches**,
   and no others. Which gates a change touches is a table in the
   [development guide](../project/development.md#the-gates). `policy`
   and `fmt` need no build and run before every push.
3. **Whoever pushes reads the run of continuous integration to its
   end.** A failed run on the trunk is that person's only work until it
   passes.
4. **What continuous integration cannot run stays local**, and is run
   when the code it covers changed: today the look at the pages in a
   browser.
5. The gates stay one program, and continuous integration runs the same
   program. That part of ADR 0012 is unchanged.

## What this record supersedes

Of [ADR 0012](0012-quality-gates-as-code.md), the second sentence of
point 1: "A change is ready to be pushed when every gate passes."
Everything else of it stands.

## Consequences

- A push costs the machine what the change needs, and not a build of
  everything.
- The trunk can be red for the time of one run, for a reason that the
  local gates of a change did not cover: a new advisory against a
  dependency, for example. Point 3 bounds that.
- Evidence names where a gate ran. A review request quotes the gates
  that ran locally, and the run of continuous integration on the commit
  it hands in.
- The table of the development guide is kept by hand. A change that the
  table places wrongly is caught one run later, by continuous
  integration.

## Alternatives considered

- **Every gate locally before every push**, as it was written. It
  repeats on a shared machine what continuous integration does on the
  same commit, against the owner's rule.
- **No gate locally.** Formatting and the project rules cost nothing to
  run, and a mistake there should not reach the trunk.
- **A program that chooses the gates from the changed files.** It would
  put the table into code. It is worth considering when the table has
  been wrong in practice; it is not built now.
