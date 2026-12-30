# ADR 0015: A change and its audit event are one atomic batch, the event first

**Status.** Accepted
**Date.** 2026-12-30
**Decides.** Architect. The project owner approved it on 2026-12-30 with
[RFC 002](https://github.com/nabbisen/bevaring/blob/main/rfcs/accepted/002-changing-state-safely.md),
because it changes the security boundary.

## Context

From milestone 0.2.0 on, people change things in Bevaring. The
requirements ask that every change is recorded with who made it, and
that the record cannot be altered by the application
([SEC-AUD-01 to SEC-AUD-03](../requirements/security.md)). The roadmap
asks that "a change without one cannot be committed".

A record that is written beside a change, by a second step, can be
missing: the step can fail, or be forgotten in a new piece of code. The
database of the platform has no transaction that spans several calls. It
has a **batch**: several statements that are applied together or not at
all. That was read in the documentation and tried in the local runtime
([validation record](../design/validation.md), claims 8 and 77).

## Decision

1. **Every change is one batch.** Nothing that changes a record is run
   outside one.
2. **The audit event comes first**, as one `INSERT … SELECT` whose
   condition is the condition under which the change may happen. It
   inserts one row or none.
3. **Every statement after it changes rows only where the event of this
   batch exists.** A statement that changes has no other way to run: the
   store accepts a change only together with its event, and a statement
   that changes cannot be run as a query.
4. **The batch ends with the outcome**: one statement that says whether
   the event exists.
5. **The application knows one of three things afterwards, and says
   which**: the change and its event exist; nothing was changed; or,
   when the batch failed or its answer was lost, that it does not know.
   A page says "nothing was changed" only in the second case.
6. **An audit event is never changed, removed or replaced.** No
   statement of the catalogue does it, and triggers refuse an `UPDATE`,
   a `DELETE` and an `INSERT` of an identifier that exists. The third is
   needed because `INSERT OR REPLACE` goes past a trigger on `DELETE`
   (validation record, claim 78).
7. **An audit event exists only for a change that happened.** A request
   that was refused is in the log.
8. **The plane of a change is the plane of its event.** A change of the
   control plane writes to the audit record of the control plane. The
   first change of a tenant's records adds the audit record of the data
   plane, keyed by the tenant, and its statements name no table of the
   directory.

The form of points 2 to 4 is for a change of a few known records by one
person. A change that does not fit it, an import above all, states its
own form in its own RFC, under points 1, 3 and 6.

## Consequences

- A change without its event, and an event without its change, are
  excluded by the form of the statements and not by the care of whoever
  writes the next one. Tests that read the statement catalogue hold the
  form.
- The triggers stop a mistake of the application. They do not stop a
  person with the database's own console. The record is not evidence
  against tampering; that is a later requirement (SEC-AUD-04).
- A change costs three statements in one call.
- Membership and permission are read before the batch and are not read
  again inside it. A membership that is taken away while a request is
  under way stops the next request and not that one.
- "We could not confirm whether this was done" is a sentence a person
  can meet. It is rare and it is true.

## Alternatives considered

- **The event written after the change.** A failure between the two
  leaves a change without a record.
- **Triggers that write the audit record.** A trigger does not know who
  acted or why.
- **A statement that fails on purpose to undo the batch.** It makes an
  error the normal path. The shared condition needs none.
- **One audit record for both planes.** A statement of the data plane
  would name a table of the directory, and the proof that one tenant
  cannot reach another would have an exception.
- **Two outcomes, applied or not.** "Nothing was changed" would then be
  said after a failure whose effect is not known.

## Corrections

- **2026-12-30. The project owner confirmed this correction on the same
  day**, before anything of it was built. Point
  3 says that a statement changes rows only where the event of this
  batch exists. As the statements were first written, they asked
  whether *an event with the identifier of this batch* exists. That is
  the same thing only while the identifier is new. An independent
  reading of the design, before anything was built, signed out twice
  with one identifier: the second batch inserted no event, found the
  first, and wrote the end of the session again.

  The correction: **every event of a batch is preceded by one statement
  that fails the whole batch when an event with its identifier exists
  already.** An identifier is made new for every request, so this
  statement fails only when something is broken, and then the
  application knows the third thing of point 5: that it does not know.
  It is not the rejected alternative of a statement that fails on
  purpose to undo a batch: nothing is undone by it on any path that is
  expected.

  With it, point 2 reads: the audit event comes first among the
  statements that write, after the statement that holds its identifier
  to be new. The statements, the grammar that holds them and what was
  tried are in the
  [handoff of the unit](https://github.com/nabbisen/bevaring/blob/main/rfcs/handoffs/002-changing-state-safely/02-a-change-and-its-audit-event.md);
  the runs in the local runtime are claims 82 to 88 of the
  [validation record](../design/validation.md).
