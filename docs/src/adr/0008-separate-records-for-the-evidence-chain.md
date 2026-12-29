# ADR 0008: Evidence, signal, assessment, recommendation and action are separate records

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect

## Context

The value of Bevaring is that a person can trust what it shows: see what
happened, what the system derived from it, what a colleague concluded, and
what was done. The opposite design is common: one "health score" on the
account, overwritten daily, with no way to ask where it came from.

## Decision

The loop of the product is a chain of **separate kinds of records**:

```text
evidence ─► signal ─► assessment ─► recommendation ─► action ─► outcome
```

1. **Each kind is its own record with its own identifier.** None is
   stored as a field of another. There is no single mutable health record.
2. **A later record refers to earlier ones and never changes them.** A
   correction is a new record that supersedes the old one; both are kept.
3. **A derived record names what produced it**: the rule and its version,
   and the evidence it used.
4. **A person stands between interpretation and action.** No signal
   becomes an action by itself, and no recommendation is carried out
   without a recorded confirmation.
5. **Absence of data is not an observation.** A rule that cannot be
   evaluated says so, and data older than its freshness limit carries a
   warning wherever it is shown.

The full model is in the [domain model](../design/domain-model.md).

**What exists in 0.1.0.** Evidence (sources, support tickets,
touchpoints) and one rule. The rule is evaluated when a page is requested
and its result is a value, not a stored record. Stored signals,
assessments, recommendations and actions arrive in milestone 0.3.0, with
the same rule function.

## Consequences

- Every number on a page can be traced to the records behind it.
- History is kept, so "what did we know then" can be answered.
- There are more kinds of records and more joins than a score would need.
- Deleting a customer's data must follow the chain; the lifecycle design
  (before production data) has to cover every link.

## Alternatives considered

- **A health score per account.** Simple to show, impossible to explain,
  and it destroys its own history.
- **One generic "event" record for everything.** It moves the meaning
  from the schema into conventions that nothing checks.
