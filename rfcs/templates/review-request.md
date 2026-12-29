# Review request NNN-UU, round N

A review request hands one unit of work to the architect. Whoever
implemented the unit writes it. It is not changed after it is handed
over: a further round is a new request.

**Handoff.** The handoff this request answers, `rfcs/handoffs/NNN-slug/UU-title.md`.
**Commit.** The full hash of the commit that is handed in. Everything
below was observed on this commit.
**Round.** 1, or the round and the review that this request answers.

## Summary

What was built, in a few sentences, so that the reviewer does not have to
reconstruct it from the changes alone.

## Requirements served

The requirement IDs of the handoff, and for each what now meets it.

## Changed files

Every file that changed, grouped by crate or directory, with one line on
why. Name separately each change under `tools/`, `.github/` and
`migrations/`, and each change of the workspace settings: these change
what judges the work, or what a release freezes.

## Decisions made while implementing

What the handoff left open, and how it was decided.

## Deviations from the handoff or the RFC

Each deviation, its reason, and where the architect agreed to it. "None"
when there is none.

## Acceptance criteria

| # | Criterion | Proven by |
|---|---|---|
| 1 | The criterion, as the handoff states it | The test, or the observation and how to repeat it |

## Tests

The tests that were added or changed, at which level, and for each new
check how it was seen to fail on a deliberate violation.

## Commands and results

Each command that was run, and its result: the summary line of every
gate, with the duration and the peak temperature that the guard reports
for the heavy ones, and the result of continuous integration on the
commit.

## Not run, skipped or failed

Every check that was not executed on the commit above, and why. Nothing
is reported as passed that was not run on this commit.

## Known limits and open issues

What does not work yet, what is uncertain, and what was found on the way
and is not part of this unit.

## Security, tenancy and compatibility

What changed for a trust boundary, for tenant isolation, for stored data
or for a public interface. "Nothing" when nothing did, with the reason.

## What to look at first

Where a reviewer's attention is best spent.

## Evidence

Where the evidence lies that this request cites.
