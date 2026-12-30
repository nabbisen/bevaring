# Roadmap

> **State of this document.** The architect proposes the roadmap, and the
> project owner reviews and authorizes it. On 2026-12-29 the owner decided
> the order of the milestones, authorized milestone 0.2.0, and agreed to
> the release of 0.1.0 after the owner's review. On 2026-12-30 the owner
> authorized that release and confirmed the amendments to milestone
> 0.2.0, its exit criteria 7 to 12. The milestones after 0.2.0 are
> proposals: until a milestone is marked *Authorized*, no work on it
> starts.

Bevaring is schedule-first. This roadmap is the schedule: an **ordered
list of milestones**. Each milestone has a purpose, a scope, what it
leaves out, and **exit criteria that can be observed**. There are no
dates. A milestone is finished when its exit criteria are met
([ADR 0010](./docs/src/adr/0010-versioning-and-releases.md)).

## Overview

| Milestone | Name | What a person can do when it is finished | Built by | State |
|---|---|---|---|---|
| **0.1.0** | Foundation | Run the product locally and see one explained signal on demonstration data, in Japanese and English | Architect | **Released** on 2026-12-30, as the tag `0.1.0`, with the owner's authorization |
| **0.2.0** | Evidence in | Import accounts and support tickets, see them on the timeline with their origin, and correct what could not be matched | Development team | **Authorized** on 2026-12-29. Its first RFC is accepted and handed to the team; the others are being written. |
| **0.3.0** | Decide and act | Assess a signal, accept a recommendation, and track the action that follows | Development team | Proposed |
| **0.4.0** | Real users | Sign in with an identity provider, invite colleagues, and use a hosted environment | Development team | Proposed |
| **0.5.0** | Pilot readiness | Run a pilot with a design partner on their real data, under agreed rules | Development team | Proposed |
| later | After the pilot | Hand work to other departments; optional AI assistance; growth | — | Outline only |

**States:** *Proposed* → *Authorized* (the owner has agreed; RFCs and
handoffs are written; work may start) → *In progress* → *Built* (exit
criteria met, with evidence) → *Released* (tagged with the owner's
authorization).

## The order

The milestones after the foundation could be ordered in two ways
([DEC-18](./docs/src/requirements/open-decisions.md)):

- **Workflow first.** 0.2.0 and 0.3.0 complete the loop from evidence to
  a tracked action, on imported and demonstration data, on a developer's
  machine. Real sign-in and hosting follow in 0.4.0.
- **Hosting first.** Real sign-in and a hosted environment come directly
  after the foundation; the workflow follows. Inviting people and
  assigning roles change state, so this order would have needed the
  first part of 0.2.0 before it as well.

**The project owner decided on 2026-12-29: workflow first**, as the
roadmap had proposed, for three reasons:

1. **The largest uncertainty is the product, not the platform.** Whether
   the signal is useful and whether the workflow fits real work can be
   shown to a design partner with a complete loop on sample data. A
   hosted sign-in page shows nothing of that.
2. **The platform risk is already reduced.** The foundation runs in the
   real local runtime, and the validation record lists what was proven.
   What only a hosted environment can prove is listed too, and is checked
   in 0.4.0.
3. **Little has to be redone.** Sessions, forms and audit are built in
   0.2.0 as they will stay. 0.4.0 adds how a session begins for real
   users, and the session cookie in the form that only a hosted
   environment can use.

The cost of this order: **until 0.4.0 the product cannot hold real data**
and cannot be used outside a developer's machine. The recommendation
assumed that no design partner needs to see their own data on a hosted
system before 0.4.0.

**What this order requires.** Each of these is written into the milestone
that carries it. For milestone 0.2.0, which was already authorized, they
were proposed as amendments, and the owner confirmed them on 2026-12-30:

- *The product itself says that it must not hold real data.* From 0.2.0
  on a person can put a file of their own into Bevaring. Until real
  sign-in exists, every page says that the environment is for
  demonstration. The RFC of the import says how this is kept at the
  place where a file enters (0.2.0).
- *A session is built once.* The record of a session, its limits, the
  protection of forms and the audit record are built in 0.2.0 and stay.
  Development sign-in begins a session there.
- *What only a hosted environment can prove stays an assumption until it
  is measured*: response times, the latency of the database, the limits
  of the platform, the behaviour of queues and schedules. The
  [validation record](./docs/src/design/validation.md) lists them. An RFC
  of 0.2.0 or 0.3.0 that rests on one of them names it, and keeps what
  depends on it small enough to change.

## The discovery track

Some questions cannot be answered by building. They belong to the project
owner, run beside the milestones, and each is needed by a certain point.
The numbers refer to the
[register of open decisions](./docs/src/requirements/open-decisions.md).

| Question | Decision | Needed before |
|---|---|---|
| Is the first signal useful to a real Customer Success team? | DEC-13 | The end of 0.3.0, for a first recorded judgment (its exit criterion 4); the pilot, for the decision |
| Which identity provider serves tenants that bring none? | DEC-05 | 0.4.0 |
| Which customer segment and workflow come first, and who is the design partner? | DEC-01 | 0.5.0 is planned in detail |
| Which source system is the first production connector? | DEC-02, DEC-14 | 0.5.0 |
| Does a target customer require storage in Japan only? | DEC-04 | Any hosted environment holds customer data |
| Retention periods and the rules for export and deletion | DEC-07 | 0.5.0 |
| Performance, availability and recovery targets | DEC-09 | 0.5.0 |
| Does Bevaring stay on one platform, or is a second platform or self-hosting needed? | DEC-20, DEC-10 | A customer or a design partner requires it; at the latest 0.5.0, when the placement of tenant data is decided again |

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

**Scope** — [RFC 001](./rfcs/done/001-foundation-and-walking-skeleton.md)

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
| 5 | Every gate passes locally and in continuous integration | Met: on the commit that is tagged, in both places. The badge of the [README](./README.md) shows the state of the trunk. |
| 6 | The documentation lets a new developer build, run, test and extend the product | Met: [development guide](./docs/src/project/development.md) |
| 7 | The foundation has been read independently of its author, and what was found is fixed | Met: an automated second reading before the first publication (Run 3 of the [validation record](./docs/src/design/validation.md)), and an automated security audit before the release (Run 6). Each lists its findings with what was done. Neither is a review by a person, and neither replaces the independent security review that is due before the pilot. |
| 8 | The owner has reviewed the foundation | Met: the owner authorized the release on 2026-12-30, on the architect's report of readiness |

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
   [RFC 002](./rfcs/accepted/002-changing-state-safely.md), accepted on
   2026-12-30 with the owner's approval.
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
6. **Corrections of the foundation** that its first reading by the
   development team found: four checks that hold less than they say,
   and one page that says a thing twice. Added on 2026-12-30 and
   confirmed by the owner on the same day.
   [RFC 003](./rfcs/accepted/003-the-foundation-after-its-first-reading.md),
   one unit, built after the first unit of RFC 002 and before its
   second.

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

**Amendments, proposed on 2026-12-29 and 2026-12-30 after the
authorization, and confirmed by the owner on 2026-12-30.** They are exit
criteria like the six above. The first three
make requirements of the baseline observable in the milestone that first
needs them. The fourth is new. The fifth places what the owner decided
on 2026-12-29. The sixth comes from the first look at the pages in a
browser.

7. A request that changes something is refused when it
   carries no session of a signed-in person, when it comes from another
   origin, and when it lacks the anti-forgery token of that session.
   The one exception is the request that signs in, which carries the key
   of the run in place of a session and a token. A session ends when the
   person signs out, when the same browser signs in again, and when its
   lifetime passes. Tests show each
   ([SEC-AUTH-03](./docs/src/requirements/security.md)). A limit for the
   time a session is not used is built with real sign-in, in milestone
   0.4.0: the owner's decision of 2026-12-30
   ([ADR 0014](./docs/src/adr/0014-sessions-on-the-server.md)).
8. A person without the permission cannot change anything by
   sending requests directly; tests show it.
9. A file has a largest size and a largest number of rows. A
   file beyond them, or one that is not what the import accepts, is
   refused before anything is stored
   ([SEC-NET-02](./docs/src/requirements/security.md)).
10. Every page says that the environment is for
    demonstration and must not hold real customer data, for as long as
    the environment has no real sign-in. The page that takes a file says
    it where the file is chosen.
11. The documentation is published as a site from `main`.
    The site says which state of the product it describes, and the
    README links to it. The owner decided the publication on 2026-12-29.
    It needs a setting of the repository that only the owner can change.
    The workflow that publishes is held to the same rules as the one
    that tests: its actions are pinned, and it has no permission beyond
    publishing.
12. A gate lays out every page in a browser, in both
    languages and at the widths of the
    [interface design](./docs/src/design/ui.md#narrow-windows-and-large-text),
    and fails when a page scrolls sideways or breaks a word. Until it
    exists, the pages are measured by hand before each release; the
    first such look found defects that no test had seen
    ([validation record](./docs/src/design/validation.md), Run 5). The
    gate needs a browser where the gates run, which is a new
    dependency of continuous integration.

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
   Development sign-in stays possible on a developer's machine only. A
   session then also ends when it is not used for a set time
   ([ADR 0014](./docs/src/adr/0014-sessions-on-the-server.md)).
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

**Not in scope.** Real customer data. The first hosted environment holds
fictional data; real data waits for the decisions of 0.5.0.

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
7. **The placement of tenant data, decided again**
   ([DEC-03](./docs/src/requirements/open-decisions.md)). The owner
   accepted one shared database for the milestones before the pilot.
   Before real customer data is first stored, the owner decides again,
   with this evidence: the
   isolation tests run on the hosted environment, the measurements of
   0.4.0, the security review, a rehearsed export and deletion of one
   tenant, a rehearsed move of one tenant to a database of its own, and
   a way to notice a read across tenants in operation. The architect
   proposes as the starting point what the project plan recommended: the
   pilot tenant has a database of its own.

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
- **Quotas per tenant**
  ([DEC-09](./docs/src/requirements/open-decisions.md)), before a second
  tenant with real data shares a database.
- **Cells or dedicated databases**, when one of the triggers of
  [ADR 0006](./docs/src/adr/0006-tenant-data-placement.md) is reached.
- **1.0**: the launch criteria of the quality requirements; the first
  promise of compatibility.

## What the owner is asked to decide now

Milestone 0.1.0 is released. Milestone 0.2.0 is authorized, and its
first two RFCs are accepted. One thing waits for the owner now:

**A measurement on the real platform before 0.4.0.** With workflow
first, two milestones are designed on platform behaviour that only a
hosted environment can show. A small probe would measure it while it
can still shape the design of ingestion: a program of its own, not the
product, with fictional data, run on the owner's account and removed
afterwards. The architect recommends it. It needs the owner's account,
and so the owner's decision.

The questions of the discovery track, above, are needed by the points
named there.

## History of this roadmap

| Date | Change | Authorized by |
|---|---|---|
| 2026-12-29 | First proposal, with milestone 0.1.0 built | Proposal; not yet authorized |
| 2026-12-29 | The order of the milestones is decided: workflow first (DEC-18). Milestone 0.2.0 is authorized. The release of 0.1.0 is agreed, after review. One shared database is accepted for the milestones before the pilot (DEC-03). The documentation is published as a site from 0.2.0 on. | The project owner |
| 2026-12-29 | The decisions were checked against the project's rules, and what they need was written into the milestones. 0.2.0, which is authorized: exit criteria 7 to 11 as proposed amendments (the controls of requests that change something, the limits of an import, the notice of an environment without real sign-in, the documentation site). The proposed milestones: 0.4.0 holds no real customer data; 0.5.0 decides the placement of tenant data again, with its evidence; quotas per tenant after the pilot. | Proposed by the architect. Not authorized yet. |
| 2026-12-30 | Before the release of 0.1.0, the foundation was audited for security and its pages were looked at in a browser; what was found is corrected and recorded as Runs 5 and 6 of the validation record. 0.2.0: exit criterion 12 as a proposed amendment (a gate that lays the pages out). The owner raised whether Bevaring should run on a second platform or be self-hosted; it is recorded as DEC-20, with the point at which it has to be decided. | The corrections are the architect's. The amendment is proposed and not authorized yet. |
| 2026-12-30 | RFC 002 is proposed for scope item 1 of 0.2.0. Its design was read by an automated reader that did not write it, and what the design rests on was measured (validation record, Run 7). It waits for the owner's approval | Proposal; not yet authorized |
| 2026-12-30 | Milestone 0.1.0 is released as the tag `0.1.0` | The project owner |
| 2026-12-30 | RFC 002 is accepted. The limit for the time a session is not used moves from 0.2.0 to 0.4.0, with real sign-in (ADR 0014). Exit criterion 7 of 0.2.0, then still a proposed amendment, is worded accordingly and names its one exception | The project owner approved the RFC and decided the limit |
| 2026-12-30 | The amendments to milestone 0.2.0 are confirmed: exit criteria 7 to 12 | The project owner |
| 2026-12-30 | The development team read the foundation before building on it and found five things to correct. They are proposed as scope item 6 of 0.2.0 (RFC 003). Which gates run before a push was decided again (ADR 0016) | Proposal; not yet authorized |
| 2026-12-30 | Scope item 6 of 0.2.0, the corrections of the foundation, is confirmed. RFC 003 is accepted, after each of its rules was tried on the files and the design was read by a reader that did not write it. The trial and the readings changed every one of the five corrections; the rule for the key of a statement was written four times, and is a grammar now | The project owner confirmed the scope item. The architect approved the design |
