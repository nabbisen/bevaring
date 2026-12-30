# ADR 0012: The quality gates are code, and the same code runs everywhere

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect

## Context

Rules that are only written down are followed until the first deadline. A
development team that implements from handoffs needs to know, without
asking, whether a change is acceptable. And a check that means one thing
on a developer's machine and another in continuous integration is trusted
by nobody.

## Decision

1. **One program defines the gates**: `tools/gate.py`. A change is ready
   to be pushed when every gate passes.

   | Gate | Proves |
   |---|---|
   | `policy` | Project rules a compiler cannot see: layout, crate dependencies, where SQL and capabilities may appear, no value printed in its debug form, pinned versions, nothing private in the repository, colour contrast, the order of the documents |
   | `fmt` | The code is formatted |
   | `lint` | Clippy has no finding, natively and for the Worker's target |
   | `test` | Every unit, property and contract test passes |
   | `docs` | The book builds with every link resolved; the API documentation builds without warning |
   | `deny` | No dependency with a known vulnerability, an unlisted licence or an unknown source |
   | `wasm` | The Worker builds for release within its size budget, and the built module names no path of the machine that built it |
   | `e2e` | The built Worker, and the local server that the tools start, keep their promises in the local Workers runtime |

2. **Continuous integration runs the same program.** It adds nothing and
   leaves nothing out.
3. **Warnings are errors.** The workspace forbids `unsafe`, requires
   documentation of every public item, and denies the constructs that can
   panic on input: `unwrap`, `expect`, `panic!`, `todo!`,
   `unimplemented!`, `unreachable!` and unchecked indexing. Tests may use
   them.
4. **The checks are tested.** The policy checks have tests of their own
   that feed each one the violation it exists for.
5. **A rule that matters gets a gate.** When a review finds the same kind
   of mistake twice, the answer is a check, not a reminder.
6. On a developer's machine the heavy gates run under a guard
   (`tools/heavy.py`): at low priority, on at most half of the cores, and
   paused while the machine is hot. Continuous integration does not use
   the guard.

## Consequences

- "Is this acceptable?" has one answer, and a machine gives it.
- A review can spend its attention on design and meaning.
- The tools need Python 3.11 or later, and nothing but its standard
  library.
- The set of gates grows with the product: automated accessibility
  checks, migration tests against a copy of real schema history, and load
  tests are added by the milestones that need them.

## Superseded in part

[ADR 0016](0016-which-gates-run-where.md), of 2026-12-30, supersedes the
second sentence of point 1. Before a push, a developer runs the gates
that the change touches; continuous integration runs all of them on
every push. Everything else of this record stands.

## Alternatives considered

- **Gates defined in the continuous integration configuration.** They
  cannot be run locally in the same way, and they drift.
- **Shell scripts.** They are hard to test and behave differently between
  shells and systems.
- **A build tool with plugins.** One more tool to install and pin, for
  what one file of Python does.
