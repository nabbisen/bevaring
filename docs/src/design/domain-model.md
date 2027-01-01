# Domain model

The domain model is the vocabulary of the product, as types and rules in
`bevaring-core`. This page is a logical model. It does not order one table
per entity; storage follows access patterns and retention rules.

## Five domains

| Domain | Question it answers | Entities |
|---|---|---|
| **Organization** | Who may act, and for which tenant? | Tenant, User, Membership, Role, Permission |
| **Customer context** | Which customer is this about? | Account, Contact, AccountContact, SubscriptionContract |
| **Evidence** | What happened, according to which source? | Source, ExternalIdentity, IngestionJob, SyncCursor, RawPayloadReference, Touchpoint, SupportTicket, ProductUsageObservation, Association |
| **Intelligence** | What does the evidence suggest, and what does a person make of it? | SignalDefinition, Signal, SignalEvidence, HealthSnapshot, Assessment |
| **Execution** | What will be done, by whom, and what came of it? | Recommendation, RecommendationEvidence, ActionItem, ActionExecution, DepartmentHandoff |

Two more entities serve governance across all domains: **AuditEvent** and
**LifecycleRequest** (export, correction, deletion, retention hold,
offboarding).

## What exists when

| Milestone | Entities introduced |
|---|---|
| 0.1.0 | Tenant, User, Membership, Role, Permission; Account; Source, Touchpoint, SupportTicket; the first signal rule, evaluated on read |
| 0.2.0 | Session, AuditEvent; IngestionJob, RawPayloadReference, ExternalIdentity, Association |
| 0.3.0 | SignalDefinition, Signal, SignalEvidence, Assessment, Recommendation, RecommendationEvidence, ActionItem |
| 0.4.0 and later | Invitation, LifecycleRequest; Contact, SubscriptionContract, SyncCursor, ActionExecution, HealthSnapshot, DepartmentHandoff — each with the workflow that needs it |

Of milestone 0.2.0, sessions and the audit events of the control plane
exist as tables and changes of the store, with types for their identifiers
and for the digest of a token. No request starts or ends a session yet.

## The chain

```text
source delivery ─► raw evidence ─► normalized event ─► association
                                                           │
     outcome ◄─ action ◄─ recommendation ◄─ assessment ◄─ signal
        │
        └─► new evidence ─► …
```

Rules of the chain ([DATA-EVD](../requirements/functional.md)):

1. Each step is its own record. No step is stored as a field of another,
   and there is no single mutable "health" record.
2. A later step refers to the earlier ones; it never changes them. An
   assessment leaves its signal untouched. A correction creates a new
   record that supersedes the old one.
3. A derived record names the rule and the version that produced it, and
   the evidence it used.
4. Nothing moves from signal to action by itself. A person stands between
   interpretation and execution.

## Identifiers

- Records created by Bevaring are identified by a UUID of version 7
  (RFC 9562), written in lowercase canonical form. Version 7 sorts by
  creation time, which suits timelines and indexes.
- Each kind of record has its own identifier type. An account identifier
  cannot be passed where a ticket identifier is expected.
- An identifier from a source system is an **external reference**. It is
  meaningful only together with its tenant and its source
  ([DATA-ID-01](../requirements/functional.md)), and is never used as a
  Bevaring identifier.
- A tenant is addressed in URLs by a **slug**: 3 to 40 characters;
  lowercase letters, digits and hyphens; starting with a letter; with no
  two hyphens in a row and no hyphen at the end. The database holds the
  same rule as a constraint, so a slug the application would refuse
  cannot be stored.

## Time

A point in time is an instant in UTC with millisecond precision. There are
no local times in the model or in storage.

| Field | Meaning |
|---|---|
| `occurred_at` | When the event happened, according to the source |
| `source_updated_at` | When the source last changed the record |
| `received_at` | When Bevaring received it |
| `processed_at` | When Bevaring normalized it |
| `recorded_at` | When this record was written |

The difference between `occurred_at` and `received_at` is what makes it
possible to say "this is what we knew then". A time is shown with an
explicit time zone ([UX-I18N-03](../requirements/functional.md)).

## Organization

**Roles.** Customer Success Manager, CS Manager, Integration Operator,
Tenant Admin, Read Only.

**Permissions** are atomic and separate from role names. A role is a named
set of permissions; a use case requires a permission, never a role. The
first permissions are:

| Permission | Allows | Roles that hold it by default |
|---|---|---|
| `account.read` | Listing and viewing accounts in scope | CSM, CS Manager, Read Only |
| `evidence.read` | Viewing touchpoints and tickets of accounts in scope | CSM, CS Manager, Read Only |
| `signal.read` | Viewing signals and their evidence | CSM, CS Manager, Read Only |

A Tenant Admin and an Integration Operator hold none of these by default:
administrative authority is not content access
([ACT-06](../requirements/functional.md)). Each later milestone adds the
permissions its workflow needs, and nothing more.

**Account scope** is part of a membership: `all` accounts of the tenant,
or the accounts `assigned` to the person. See [Tenancy](./tenancy.md).

## Sessions and their audit events

These belong to the control plane, with users and memberships.

**Session.** One sign-in of one person. It is found by the digest of its
token, 64 characters of `0` to `9` and `a` to `f`; the token itself is
stored nowhere. A digest is no secret: it does not lead back to the token.
A session records how the person signed in (`development` is the one
method), when it started, and when its lifetime ends.

A session **lives** at an instant when it has not been ended and its
lifetime has not passed. At the instant its lifetime ends it no longer
lives. It names its person to a request only while it lives **and** that
person is active. It is ended before its lifetime passes in one of two
ways, each written down with its time. Its person signs out, which works
also when that person is no longer active. Or somebody signs in with a
request that carries it, the same person or another one, and the new
session replaces it; that happens only when whoever signs in is active. A
session whose lifetime has passed is not marked. Whether a session has started is not asked: two machines have two
clocks, and signing out right after signing in must not fail for it.

**AuditEvent of the control plane.** The record of one change: when, what
(`session.started` or `session.ended`), who asked, the session, the
reference of the request, and the facts of the change. It belongs to no
tenant. It is never changed, removed or replaced. A change and its audit
event happen together or not at all
([ADR 0015](../adr/0015-a-change-and-its-audit-event-are-one-batch.md)).

A session, an audit event and a request each have their own identifier
type, because a change carries all three.

## Evidence

**Source.** Where evidence comes from: the demonstration data set, a CSV
import, later a connector installation. A source knows when it last
delivered data. That instant is the **evidence horizon**: nothing can be
said about the time after it.

In milestone 0.1.0 a tenant has one kind of source, the demonstration
data, and it delivers everything. The horizon of a tenant's support data
is therefore the latest delivery of any of its sources. With real sources
(0.2.0) a source says which kind of data it delivers, and the horizon is
kept per kind.

**SupportTicket.** The normalized state of one support issue: its
reference at the source, subject, priority (`low`, `normal`, `high`,
`urgent`), when it was opened, and when it was resolved, if it was.

**Touchpoint.** One interaction on the timeline: a ticket was opened or
resolved, a meeting took place, a usage observation was reported. A
touchpoint has a kind, a short summary, its source, and its times.

**Association.** A ticket or touchpoint is linked to an account, or it is
**unresolved**. Unresolved evidence is kept, shown as unresolved, and
counted nowhere. It is never attached by a guess
([DATA-ID-02](../requirements/functional.md)).

## The first signal

> **Working definition** ([DEC-13](../requirements/open-decisions.md)). It
> is precise so that it can be built, tested and discussed with a design
> partner. Its usefulness for predicting anything is not established.

**Key:** `support.unresolved_high_priority_increase` — **version 1**

**Meaning.** The number of unresolved high-priority support issues of an
account has grown over a recent window.

**Parameters**

| Parameter | Default | Meaning |
|---|---|---|
| `window` | 14 days | The period compared |
| `min_increase` | 2 | The smallest growth that counts |
| `min_open` | 3 | The smallest number of open issues that counts |
| `freshness_limit` | 3 days | Beyond this age of the evidence horizon, the data is stale |

**Definitions.** Let `T` be the instant of evaluation, `H` the evidence
horizon of the tenant's support data, and `W` the window.

- The data is **observed at** `O = min(T, H)`: the latest instant the data
  says anything about. In ordinary operation that is `H`, the moment
  support data was last received. The **window** is the period from
  `O − W` to `O`.
- A ticket is **high-priority** when its recorded priority is `high` or
  `urgent`.
- A ticket is **open at** an instant `t` when it was opened at or before
  `t` and is not resolved, or was resolved after `t`.
- `open_at_end` is the number of high-priority tickets of the account
  open at `O`. `open_at_start` is the number open at `O − W`.

**Outcome**

| Outcome | Condition |
|---|---|
| **Not evaluable** | The tenant has no support source, or the source has never delivered data. Nothing is claimed. |
| **Raised** | `open_at_end − open_at_start ≥ min_increase` and `open_at_end ≥ min_open` |
| **Not raised** | Otherwise |

**A result depends on the data and not on the clock.** The window ends
where the data ends. As long as no data arrives, an evaluation gives the
same outcome and the same numbers however much later it is made: a signal
does not lapse because a source stopped delivering, and none appears.
The pages name the end of the window and never say "now".

A horizon later than the evaluation would be a claim about the future.
The rule observes no later than `T`, and such a horizon counts as fresh.

**Freshness.** The evaluation is **fresh** when `T − H ≤ freshness_limit`,
and **stale** otherwise. Freshness is the only part of a result that
changes with time alone. A stale evaluation keeps its outcome and always
carries the warning. A stale "not raised" is never presented as "healthy".

**Evidence.** The evaluation lists every ticket it counted, with its role:

| Role | The ticket… | Counts in |
|---|---|---|
| `opened_in_window` | was opened after `O − W` and is open at `O` | `open_at_end` |
| `open_before_window` | was open at `O − W` and is open at `O` | `open_at_end` and `open_at_start` |
| `resolved_in_window` | was open at `O − W` and is resolved at `O` | `open_at_start` |

So `open_at_end = opened_in_window + open_before_window` and
`open_at_start = open_before_window + resolved_in_window`. The evaluation
states both identities and the tests hold it to them.

**Known limits** — shown with the signal, not hidden in documentation:

- The rule uses the latest priority recorded for a ticket. A source that
  does not report priority history makes a ticket that was escalated later
  count as high-priority from the day it was opened.
- A ticket that is not linked to an account is not counted for any
  account. The number of such tickets is shown wherever the signal is
  listed.
- The rule observes support demand. It does not measure the customer's
  satisfaction, and it does not predict a renewal.

In milestone 0.1.0 the rule is evaluated when a page is requested. From
milestone 0.3.0 its results are stored as signals with their history; the
rule function stays the same.

## Intelligence and execution, as designed

These are the intended state machines. Each is specified in full by the
RFC that implements it.

**Assessment** — a person's judgment of one signal: `confirmed`,
`rejected`, `deferred`, each with an optional note; `rejected` requires a
reason. A new assessment supersedes the previous one; all are kept.

**Recommendation** — `proposed` → `edited` → `accepted` or `dismissed`
(with a reason). It records the template and its version, and the evidence
it refers to.

**ActionItem** — `open` → `in progress` → `done` or `cancelled`, with an
owner and an optional due date. It is created only by a person's
confirmation, and that confirmation is recorded.

**ActionExecution** — the record of one attempt at an external side
effect: `pending` → `succeeded`, `failed`, or `unknown` (a timeout that
must be reconciled before any retry). It carries an idempotency key.

## What the model refuses to do

- It does not merge accounts or contacts on similar names.
- It does not store an interpretation without its evidence and rule
  version.
- It does not treat the absence of data as an observation.
- It does not let a role name stand in for a permission.
