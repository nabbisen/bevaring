# Handoff NNN-UU — Title

A handoff is the unit of work the architect gives to the development team.
It belongs to one accepted RFC and has no state of its own.

**RFC.** Link to the RFC in `accepted/`.
**Unit.** `NNN-UU`: the RFC number and the unit number inside it.
**Depends on.** Units that must be on `main` first, or "none".

## Purpose

What this unit achieves, in one paragraph.

## Background

What the implementer must know that is not in the RFC.

## Requirements served

The requirement IDs, with links.

## Change scope

The modules and files that change.

## Non-change scope

What must stay as it is, even when changing it looks convenient.

## Required implementation

The behaviour to build, stated so that it can be checked.

## Module boundaries and constraints

Which crate owns what, which dependencies are allowed, and the
compatibility and security constraints that apply.

## Tests

The tests to write, at which level, and what each must prove.

## Documentation updates

The documents that change with this unit.

## Acceptance criteria

A numbered list. Each item is observable and has one answer.

## Prohibited shortcuts

What must not be done to make the unit pass.

## Risks

What may go wrong, and what to do when it does.

## Evidence for the review request

What the review request must contain: the gates that were run and their
output, the tests added, and the evidence for each acceptance criterion.
