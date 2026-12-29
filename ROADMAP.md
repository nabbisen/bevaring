# Roadmap

> **State of this document: proposal.** The architect proposes the
> roadmap. The project owner reviews and authorizes it. Until a milestone
> is marked *Authorized*, no work on it starts.

Bevaring is schedule-first. This roadmap is the schedule: an **ordered
list of milestones**. Each milestone has a purpose, a scope, what it
leaves out, and **exit criteria that can be observed**. There are no
dates. A milestone is finished when its exit criteria are met
([ADR 0010](./docs/src/adr/0010-versioning-and-releases.md)).

## Overview

| Milestone | Name | What a person can do when it is finished | Built by | State |
|---|---|---|---|---|
| **0.1.0** | Foundation | Run the product locally and see one explained signal on demonstration data, in Japanese and English | Architect | **Built.** Awaits the owner's review and the authorization to release. |
| **0.2.0** | Evidence in | Import accounts and support tickets, see them on the timeline with their origin, and correct what could not be matched | Development team | Proposed |
| **0.3.0** | Decide and act | Assess a signal, accept a recommendation, and track the action that follows | Development team | Proposed |
| **0.4.0** | Real users | Sign in with an identity provider, invite colleagues, and use a hosted environment | Development team | Proposed |
| **0.5.0** | Pilot readiness | Run a pilot with a design partner on their real data, under agreed rules | Development team | Proposed |
| later | After the pilot | Hand work to other departments; optional AI assistance; growth | — | Outline only |

**States:** *Proposed* → *Authorized* (the owner has agreed; RFCs and
handoffs are written; work may start) → *In progress* → *Built* (exit
criteria met, with evidence) → *Released* (tagged with the owner's
authorization).

## The order, and the decision it needs

The milestones after the foundation can be ordered in two ways
([DEC-18](./docs/src/requirements/open-decisions.md)):

- **Workflow first (proposed).** 0.2.0 and 0.3.0 complete the loop from
  evidence to a tracked action, on imported and demonstration data, on a
  developer's machine. Real sign-in and hosting follow in 0.4.0.
- **Hosting first.** Real sign-in and a hosted environment come directly
  after the foundation; the workflow follows.

The roadmap proposes **workflow first**, for three reasons:

1. **The largest uncertainty is the product, not the platform.** Whether
   the signal is useful and whether the workflow fits real work can be
   shown to a design partner with a complete loop on sample data. A
   hosted sign-in page shows nothing of that.
2. **The platform risk is already reduced.** The foundation runs in the
   real local runtime, and the validation record lists what was proven.
   What only a hosted environment can prove is listed too, and is checked
   in 0.4.0.
3. **Nothing has to be redone.** Sessions, forms and audit are built in
   0.2.0 in their final design; 0.4.0 changes how a session begins, not
   what a session is.

The cost of this order: **until 0.4.0 the product cannot hold real data**
and cannot be used outside a developer's machine. If a design partner
needs to see their own data on a hosted system early, the order should be
reversed.

## The discovery track

Some questions cannot be answered by building. They belong to the project
owner, run beside the milestones, and each is needed by a certain point.
The numbers refer to the
[register of open decisions](./docs/src/requirements/open-decisions.md).

| Question | Decision | Needed before |
|---|---|---|
| Which order: workflow first or hosting first? | DEC-18 | 0.2.0 is planned in detail |
| Is the first signal useful to a real Customer Success team? | DEC-13 | 0.3.0 hardens the signal workflow |
| Which identity provider serves tenants that bring none? | DEC-05 | 0.4.0 |
| Which customer segment and workflow come first, and who is the design partner? | DEC-01 | 0.5.0 is planned in detail |
| Which source system is the first production connector? | DEC-02, DEC-14 | 0.5.0 |
| Does a target customer require storage in Japan only? | DEC-04 | Any hosted environment holds customer data |
| Retention periods and the rules for export and deletion | DEC-07 | 0.5.0 |
| Performance, availability and recovery targets | DEC-09 | 0.5.0 |

## How the milestones relate to the phases of the project plan

The project plan among the input materials describes phases 0 to 5. The
milestones cover them as follows.

| Phase of the plan | Covered by |
|---|---|
| 0 — Validation and technical foundation | 0.1.0 (the technical part), and the discovery track (the commercial part) |
| 1 — First complete vertical slice | 0.1.0 (timeline, signal, two languages, tenancy) and 0.2.0 (ingestion, identity, audit) |
| 2 — Human assessment and action loop | 0.3.0 |
| 3 — Controlled design-partner pilot | 0.4.0 and 0.5.0 prepare it; the pilot follows 0.5.0 |
| 4 — Cross-departmental bridge and selective expansion | After the pilot |
| 5 — Production maturity and multi-tenant growth | After the pilot, toward 1.0 |

---

## 0.1.0 — Foundation

**Purpose.** Establish Bevaring as a real software project: prove the
architecture from end to end with the smallest workflow that touches
every layer, and fix the conventions and quality controls that all later
work follows.

**Scope** — [RFC 001](./rfcs/accepted/001-foundation-and-walking-skeleton.md)

- Requirements baseline, architecture, domain model and decision records.
- A workspace of six crates with enforced dependency rules.
- Tenancy from the first line: the scope type, tenant-keyed schema, the
  statement catalogue and its two-tenant tests.
- Roles, permissions and the account scope of a membership.
- The first signal, as a versioned rule with its evidence and its limits.
- Three pages in Japanese and English: organizations, accounts, account
  with signal and timeline; every refusal and error page.
- Development sign-in, demonstration data, and the local workflow.
- Eight quality gates, run identically in continuous integration.

**Not in scope.** Writing anything; ingestion; stored signals;
assessment and action; real sign-in; a hosted environment; AI.

**Exit criteria**

| # | Criterion | State |
|---|---|---|
| 1 | The combination of Rust, Workers, D1 and server-side rendering is proven by running it, and what is not proven is listed | Met: [validation record](./docs/src/design/validation.md) |
| 2 | A person can run the demonstration locally with two commands and read an explained signal in Japanese and English | Met: [quick start](./docs/src/guide/quick-start.md); `e2e` gate |
| 3 | A member of one tenant cannot read another tenant's data by changing an address, and the refusal reveals nothing | Met: statement, pipeline and end-to-end tests |
| 4 | Missing and stale data are shown as such, never as "no signal" | Met: domain, page and end-to-end tests; a result changes only when its data changes |
| 5 | Every gate passes locally and in continuous integration | Met: locally, and in continuous integration for the first commit of the milestone (2026-12-29). The badge of the [README](./README.md) shows the state of the trunk. |
| 6 | The documentation lets a new developer build, run, test and extend the product | Met: [development guide](./docs/src/project/development.md) |
| 7 | The foundation has been read by somebody who did not write it, and what was found is fixed | Met: a review before the first publication; its findings and their fixes are Run 3 of the [validation record](./docs/src/design/validation.md). It does not replace the independent security review before the pilot. |
| 8 | The owner has reviewed the foundation | **Open** |

---

## 0.2.0 — Evidence in

**Purpose.** Evidence reaches Bevaring through a real path, keeps its
origin, survives repetition and delay, and what cannot be matched to an
account is visible and correctable.

**Scope** — one RFC each, written when the milestone is authorized

1. **Changing state safely.** Sessions on the server, begun by
   development sign-in; anti-forgery protection; the pattern for forms
   (validate, change, record, redirect); audit events written in the same
   atomic batch as the change. Everything after this depends on it.
2. **Import of accounts and support tickets from CSV.** Upload, raw file
   kept in object storage, an ingestion job, asynchronous processing
   through a queue, normalization, deduplication, and a report of what
   was imported, skipped and rejected. Importing the same file twice
   changes nothing.
3. **Sources and freshness.** A source says what kind of data it
   delivers. The evidence horizon is kept per kind of data. A page for
   the integration operator shows each source's state, last delivery and
   failures.
4. **Linking evidence to accounts.** Deterministic matching on explicit
   keys; a list of unlinked evidence; linking and unlinking by an
   authorized person, with history. Nothing is ever linked by a guess.
5. **Working with lists.** Filter, sort order and paging of the account
   list and the timeline, as part of the address.

**Not in scope.** Connectors to external systems; stored signals;
assessment and action; real sign-in; AI.

**Exit criteria**

1. Imported evidence appears on the timeline with its source and both
   times: when it happened and when it was received.
2. Repeated and delayed deliveries do not create duplicates or change
   results; tests show it.
3. Evidence that cannot be matched is listed as unlinked, is counted for
   no account, and can be linked by a person; the link and its history
   are recorded.
4. Every change of state produces an audit event in the same batch, and
   a change without one cannot be committed.
5. The two-tenant tests cover every new statement, object key and queue
   message.
6. The import and the correction workflow can be completed with a
   keyboard only, in both languages.

---

## 0.3.0 — Decide and act

**Purpose.** Bevaring supports decisions and their follow-through, not
only the display of data.

**Scope**

1. **Stored signals.** The rule runs on a schedule and on new evidence;
   its results are records with history. The rule function of 0.1.0 is
   unchanged.
2. **Assessment.** A person confirms, rejects (with a reason) or defers
   a signal. An assessment never changes the signal or its evidence.
3. **Recommendations from templates.** A deterministic template proposes
   a response to an assessed signal, with its reasons and links to the
   evidence. A person may edit, accept or dismiss it.
4. **Actions.** An accepted recommendation becomes an action item with an
   owner, an optional due date and a state, only by a person's recorded
   confirmation. The outcome is noted when it is closed.
5. **A place to start the day.** A landing view by role: what awaits
   assessment, which actions are open.

**Not in scope.** Effects outside Bevaring: no message is sent and no
record is created in another system. AI.

**Exit criteria**

1. A Customer Success Manager can go from a raised signal through its
   evidence to an assessment and a tracked action, and later record the
   outcome, in one sitting and with a keyboard only.
2. A person without the permission cannot do any of this by sending
   requests directly; tests show it.
3. For every action it can be shown who confirmed it, on which
   recommendation, from which assessment, of which signal, with which
   evidence and rule version.
4. A design partner or a comparable reviewer has seen the loop, and their
   judgment of the signal's usefulness is recorded (DEC-13).

---

## 0.4.0 — Real users

**Purpose.** People outside the project can use Bevaring safely: they
sign in as themselves, belong to their organization, and reach a hosted
environment.

**Scope**

1. **Sign-in through OpenID Connect**, as designed in
   [ADR 0007](./docs/src/adr/0007-authentication-by-openid-connect.md).
   Development sign-in stays possible on a developer's machine only.
2. **Organizations and members.** Creating a tenant; invitations;
   assigning roles and account scopes; ending a membership. The workflow
   of the organization administrator.
3. **The first hosted environment** (staging), with its own database,
   storage, queues and secrets; deployment and rollback by one command;
   protection at the edge.
4. **Operations.** Metrics, alerts, a runbook for the first failures, and
   a rehearsed backup and restore.
5. **Measurement on the real platform** of what the validation record
   lists as not validated: response times, database latency, limits.
6. **Times in the reader's time zone** (DEC-19).

**Exit criteria**

1. An invited person signs in with their identity provider and sees only
   their organization, on the hosted environment.
2. The isolation tests pass against the hosted environment.
3. Development sign-in is proven impossible there.
4. Deployment, rollback and restore have each been carried out and
   recorded.
5. The measured response times are compared with the provisional targets,
   and the targets are confirmed or changed (DEC-09).

---

## 0.5.0 — Pilot readiness

**Purpose.** Everything a controlled pilot with a design partner needs is
in place and has been rehearsed.

**Scope**

1. **The first connector to a real system**, chosen by discovery
   (DEC-02): authorization with the least scope, incremental
   synchronization with a cursor, verification of incoming webhooks,
   retries, and a visible state.
2. **Recovery by the integration operator**: seeing what failed, why, and
   retrying it.
3. **The life of data**: export, correction, deletion and retention, per
   category of data, with the periods the owner decides (DEC-07).
4. **Documents a customer needs**: the inventory of data flows and
   subprocessors, the description of where data is stored, and a guide
   for onboarding.
5. **Reviews by people**: an accessibility evaluation with assistive
   technology, and a security review.
6. **The baseline for measuring the pilot**: time to first value, data
   quality, usefulness of signals, completion of actions.

**Exit criteria.** The acceptance criteria "The first pilot" of the
[quality requirements](./docs/src/requirements/quality.md) are met.

---

## After the pilot

In no fixed order yet; each becomes a milestone when the pilot shows that
it is needed.

- **Handing work to another department**: a structured handoff to Product
  or Engineering, with preview and approval, and creation of an issue in
  their system.
- **AI assistance**, opt-in per tenant, with a deterministic fallback for
  every workflow, after the questions of DEC-08 are answered.
- **More sources**, chosen by demand.
- **Cells or dedicated databases**, when one of the triggers of
  [ADR 0006](./docs/src/adr/0006-tenant-data-placement.md) is reached.
- **1.0**: the launch criteria of the quality requirements; the first
  promise of compatibility.

## What the owner is asked to decide now

1. **The order of the milestones** (DEC-18): workflow first, as proposed,
   or hosting first.
2. **Release 0.1.0**: after reviewing the foundation, authorize the tag
   `0.1.0`.
3. **Start of 0.2.0**: authorize it. The architect then writes its RFCs
   and handoffs for the development team.
4. **Publication of the documentation**: whether the book is published as
   a public site from the repository. It builds in continuous integration
   either way.

## History of this roadmap

| Date | Change | Authorized by |
|---|---|---|
| 2026-12-29 | First proposal, with milestone 0.1.0 built | Proposal; not yet authorized |
