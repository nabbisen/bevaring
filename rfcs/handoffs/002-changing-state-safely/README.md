# Handoffs of RFC 002 — Changing state safely

This is the entry point for whoever builds
[RFC 002](../../accepted/002-changing-state-safely.md). The RFC is the
design and is binding. A handoff is one unit of it, written so that it
can be built and reviewed alone.

## The units

| Unit | Handoff | Depends on | State |
|---|---|---|---|
| 002-01 | [The notice of the environment](./01-the-notice-of-the-environment.md) | — | **Approved** on 2026-12-30 in its first round, as built at `ccdefe2` |
| 002-02 | [A change and its audit event](./02-a-change-and-its-audit-event.md): migration `0002`, the statements that change, the batch and the rules of the catalogue | [003-01](../003-the-foundation-after-its-first-reading/README.md) | **Approved** on 2027-01-01 in its first round, as built at `78a9b1d` |
| 002-03 | [Sessions and sign-in by a form](./03-sessions-and-sign-in-by-a-form.md): the pipeline for `POST` up to check 4, the reader of a form, sessions and their cookie, sign-in. The binder for D1 runs a batch here, where the end-to-end gate runs it | 002-01, 002-02 | **Approved** on 2027-01-01 in its first round, as built at `5768095` |
| [002-04](./04-signing-out-and-the-anti-forgery-token.md) | The anti-forgery token, signing out, the pages of every refusal | 002-03 | Written on 2027-01-02; to be built |

Unit 003-01 is the one unit of
[RFC 003](../../accepted/003-the-foundation-after-its-first-reading.md):
it corrects checks of the foundation, and it is built after 002-01 and
before 002-02, which adds rules to the tests that it rewrites.

A handoff is written when the units it depends on are on `main`, so that
it can name what is there. The architect records the outcome of each
review in this table.

## What holds for every unit

- **The order of authority**: the requirements, then the decision
  records, then the RFC, then the handoff. Where two of them disagree,
  that is a question to the architect and not a choice.
- **A unit changes what its handoff names**, and nothing else. A defect
  found on the way that is not part of the unit is reported.
- **The trunk passes every gate after every push**, in continuous
  integration. Before a push, the gates that the change touches are run
  on the developer's machine; the
  [development guide](../../../docs/src/project/development.md#the-gates)
  says which they are.
- **A new check is shown to fail.** For each test or check that a unit
  adds, the defect it guards against is put back once, the check is seen
  to fail, and the file is restored. The review request says which.
- **Nothing of the design is changed to fit the code.** The RFC, the
  decision records, the requirements and the roadmap are the
  architect's. A sentence there that turns out wrong is reported, and
  the architect corrects it before the work goes on.
- **A released migration is never edited.** `0001_foundation.sql` is
  frozen, and the `policy` gate refuses a change of it.
- **The words a person reads are given by the handoff**, in both
  languages. They are not reworded while building.
- **A local database holds fictional data only.**

## When to stop and ask

Stop that part of the work, and ask the architect, when:

- the handoff is unclear, contradicts the RFC, or cannot be built as
  written;
- a gate, a check or a lint refuses what the handoff asks for;
- the unit seems to need a change outside its change scope, a new
  dependency, a new address, a new column or a new text;
- a test that existed before the unit fails and the reason is not the
  change the handoff describes;
- something that touches sign-in, sessions, the tenant boundary or the
  audit record behaves otherwise than the RFC says;
- an acceptance criterion cannot be observed as it is written.

Work that does not depend on the answer goes on.

## The review

A unit is handed in as a review request in the form of
[`templates/review-request.md`](../../templates/review-request.md), for
one commit. The architect answers in the form of
[`templates/review.md`](../../templates/review.md), with one of the six
outcomes of the
[process](../../../docs/src/project/process.md#the-review). A further
round is a new request.
