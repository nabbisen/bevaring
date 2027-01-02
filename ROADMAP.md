# Roadmap

> **State of this document.** The architect proposes the roadmap, and the
> project owner reviews and authorizes it. On 2026-12-29 the owner decided
> the order of the milestones, authorized milestone 0.2.0, and agreed to
> the release of 0.1.0 after the owner's review. On 2026-12-30 the owner
> authorized that release and confirmed the amendments to milestone
> 0.2.0, its exit criteria 7 to 12. On 2027-01-02 the owner asked for a
> more detailed schedule that reaches beyond 0.9.0, and stated that
> version 1.0.0 is released only by the owner's own clear decision.
>
> On the same day the owner reviewed that revision and authorized it as
> the schedule, authorized milestone 0.3.0, confirmed the wording of exit
> criterion 12 of milestone 0.2.0, and authorized a measurement on the
> real platform before milestone 0.4.0.
>
> **What is authorized to be worked on:** milestones 0.1.0, 0.2.0 and
> 0.3.0. **The milestones 0.4.0 to 0.12.0 are reviewed and not
> authorized**: until a milestone is marked *Authorized*, no work on it
> starts. The milestones after the pilot are outlines, and their order is
> decided again when the pilot has been evaluated.

Bevaring is schedule-first. This roadmap is the schedule: an **ordered
list of milestones**. Each milestone has a purpose, a scope, what it
leaves out, and **exit criteria that can be observed**. There are no
dates. A milestone is finished when its exit criteria are met
([ADR 0010](./docs/src/adr/0010-versioning-and-releases.md)).

The roadmap is read at three distances. **The milestone in progress**
has its work in order, piece by piece. **The milestones up to the
pilot** have their scope, their exit criteria and the order of their
work. **The milestones after the pilot** have a purpose, a scope and
exit criteria, so that what is built now is built toward them; their
order is decided again when the pilot has been evaluated.

## Overview

| Milestone | Name | What a person can do when it is finished | Built by | State |
|---|---|---|---|---|
| **0.1.0** | Foundation | Run the product locally and see one explained signal on demonstration data, in Japanese and English | Architect | **Released** on 2026-12-30, as the tag `0.1.0`, with the owner's authorization |
| **0.2.0** | Evidence in | Import accounts and support tickets, see them on the timeline with their origin, and correct what could not be matched | Development team | **Authorized** on 2026-12-29. In progress: its first two RFCs are accepted, and all of their units but the last are built. See [the order of its work](#020--evidence-in) |
| **0.3.0** | Decide and act | Assess a signal, accept a recommendation, and track the action that follows | Development team | **Authorized** on 2027-01-02. Its design begins while 0.2.0 is built; it is built after 0.2.0 |
| **0.4.0** | Real users | Sign in with an identity provider, invite colleagues, and use a hosted environment | Development team | Proposed |
| **0.5.0** | Pilot readiness | Run a pilot with a design partner on their real data, under agreed rules | Development team | Proposed |
| — | [The pilot](#the-pilot) | A design partner works with Bevaring, and its value is measured | The owner and the partner | Not a milestone of building |
| **0.6.0** | Signals that earn trust | Work with more than one signal, each with its history and its record of false alerts; correct who is who without losing history | Development team | Proposed, as an outline |
| **0.7.0** | Across departments | Hand a customer's problem to Product or Engineering with its evidence, and see what became of it | Development team | Proposed, as an outline |
| **0.8.0** | More sources | Connect further systems, each under one contract and visible to the administrator | Development team | Proposed, as an outline |
| **0.9.0** | Many tenants | Create, limit, move and remove an organization by a procedure, without a developer | Development team | Proposed, as an outline |
| **0.10.0** | Operated as a service | Rely on stated service levels, on recovery that was exercised, and on a release that can be reproduced | Development team | Proposed, as an outline |
| **0.11.0** | Assistance | Let an assistant summarize evidence and draft a response, for a person to confirm; or leave it switched off | Development team | Proposed, as an outline |
| **0.12.0** | Ready to promise | Read what the product promises to keep, and see each launch criterion shown | Development team | Proposed, as an outline |
| **1.0.0** | [The owner's decision](#the-decision-for-100) | — | — | Not planned by number. See its section |

0.10.0 follows 0.9.0. A version is three numbers, compared number by
number and never as text.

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
| 4 — Cross-departmental bridge and selective expansion | 0.6.0, 0.7.0 and 0.8.0 |
| 5 — Production maturity and multi-tenant growth | 0.9.0, 0.10.0 and 0.12.0; the decision for 1.0.0 |

## How the milestones realize the concept

The [concept](./docs/src/product/concept.md) rests on four pillars. Each
is built in steps, and no milestone may weaken one that stands.

| Pillar | Built by |
|---|---|
| **Zero-entry**: evidence arrives from the systems a team already uses | 0.2.0, an import that a person starts. 0.5.0, the first connector. 0.8.0, further sources under one contract |
| **Evidence-based explanation**: a signal shows its evidence, its rule and what is missing | 0.1.0, one explained signal. 0.2.0, the origin and both times of every piece of evidence. 0.3.0, signals as records with history. 0.6.0, a catalogue of rules, each with its record |
| **Cross-departmental bridging**: other departments get what they need, and no more | 0.1.0, roles and the account scope. 0.4.0, members and their roles. 0.7.0, the handoff |
| **Human-confirmed playbooks**: next steps are prepared, and a person decides | 0.3.0, recommendations from templates and actions by a person's confirmation. 0.7.0, the first effect outside Bevaring, confirmed. 0.11.0, templates per segment and optional assistance |

The business goal is net revenue retention of the organizations that
use Bevaring. No milestone can show it by building. It is shown by the
pilot and by what follows it, and the measures for it are prepared in
0.5.0 and read in the pilot.

## The cycle of a milestone

Every milestone runs through the same steps. The owner decides at two
of them, and at every point where the
[governance](./docs/src/project/process.md) reserves a decision.

| | Step | Who | What ends it |
|---|---|---|---|
| 1 | **Planning.** The scope and the exit criteria of the milestone are proposed in full, with the order of its work and the decisions it needs | Architect | The proposal is in this document |
| 2 | **Authorization** | **Owner** | The milestone is marked *Authorized* |
| 3 | **Upkeep.** The first unit of a milestone brings the toolchain, the dependencies and the platform versions up to date, and tries again what the validation record proved on the old versions | Development team | All gates pass on the new versions |
| 4 | **Design.** One RFC for each piece of work, in the order of the milestone. What an RFC rests on and has not been tried is tried before it is accepted | Architect; the owner approves what governance reserves | The RFC is accepted |
| 5 | **Building.** Handoffs, units, review requests and reviews | Development team; architect | Every unit is approved |
| 6 | **Evidence.** Each exit criterion is shown, with the test, the check or the record that shows it | Architect | The milestone is marked *Built* |
| 7 | **Preparing the release.** An audit for security flaws; the pages in a browser; the documents read against the product; the changelog; one commit that sets the version | Architect | Every gate passes on that commit |
| 8 | **Release** | **Owner** | The owner authorizes the named commit, and it is tagged |
| 9 | **Looking back.** What the milestone showed is written into the milestones that follow, and the next one is planned (step 1) | Architect | This document is revised, with a line in its history |

**Planning runs one milestone ahead.** When a milestone is authorized,
the next one is planned in full, so that the owner can authorize it
before the team is idle. The outlines of later milestones are revised at
every release.

**Corrections of a release** are patch versions: 0.2.1 follows 0.2.0.
They pass the same gates and need the same authorization of the owner as
a release.

**A number is a place in the order.** If the owner changes the order of
milestones that are not authorized yet, their numbers change with it. An
authorized milestone keeps its number.

## What is built to last

Bevaring is meant to be developed and operated for a long time. Some
structures are therefore built early and hardened in steps, and a
milestone that needs a shortcut through one of them is changed, not the
structure.

| Structure | Stands since | Hardened by |
|---|---|---|
| **Layers and crates**: the domain knows no platform, and a gate holds the direction of every dependency | 0.1.0 | A crate is added only by a decision record. 0.8.0 shows it: a connector is added without a change of the domain |
| **Tenancy by construction**: the scope type, the tenant in every key, the catalogue of statements with its two-tenant tests | 0.1.0 | 0.2.0, every new statement, object key and queue message. 0.4.0, the tests against the hosted environment. 0.5.0, the placement decided again. 0.9.0, the placement final |
| **The chain of evidence**: delivery, raw evidence, event, association, signal, assessment, recommendation, action and execution are separate records, and nothing derived overwrites its origin | 0.1.0 | Each milestone adds links to the chain and none merges two |
| **A change and its audit event are one batch** | 0.2.0 | 0.2.0, the first change of a tenant's record. 0.7.0, effects outside Bevaring, which cannot be in a batch and get a record of their own |
| **The schema changes only by new migrations**, and a released one is never edited | 0.1.0 | From 0.4.0, every release is tried as an upgrade of a database of the release before. 0.9.0, a controlled run over many databases |
| **The same gates locally and in continuous integration** | 0.1.0 | 0.2.0, the pages in a browser. 0.4.0, isolation on the hosted environment. 0.8.0, a conformance suite for connectors. 0.10.0, load and recovery. 0.12.0, the surfaces that are promised |
| **Security is read by somebody who did not write it** | 0.1.0, an automated audit before every release | 0.5.0, a review by people. 0.10.0, an independent penetration test |
| **Two languages and access for everyone**, from the first page | 0.1.0 | 0.2.0, a gate for layout. 0.5.0, an evaluation with assistive technology. 0.12.0, the evaluation repeated on the whole product |
| **The documentation describes the product as it is**, and says what is not built | 0.1.0 | 0.2.0, published as a site. Every release reads it against the product |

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
    and fails when a page scrolls sideways, when a word of Latin
    letters or digits is broken, and when a Japanese heading is broken
    inside a phrase in the browser that the gate runs. (Until 2027-01-02
    this said "or breaks a word". Japanese text is broken between
    characters by every browser, and only some can keep a phrase whole;
    the owner confirmed the wording that a gate can hold.) Until it
    exists, the pages are measured by hand before each release; the
    first such look found defects that no test had seen
    ([validation record](./docs/src/design/validation.md), Run 5). The
    gate needs a browser where the gates run, which is a new
    dependency of continuous integration.

**The order of work** (reviewed by the owner on 2027-01-02). An RFC gets
its number when it is written.

| | Work | Serves | State |
|---|---|---|---|
| 1 | [RFC 002](./rfcs/accepted/002-changing-state-safely.md), changing state safely, in four units | Scope 1; criteria 4 (for the control plane), 7 and 10 | Units 1 to 3 are approved. Unit 4 was handed over on 2027-01-02 |
| 2 | [RFC 003](./rfcs/accepted/003-the-foundation-after-its-first-reading.md), the corrections of the foundation, in one unit | Scope 6 | Approved |
| 3 | [RFC 004](./rfcs/proposed/004-the-pages-in-a-browser-as-a-gate.md), the pages in a browser, as a gate | Criterion 12 | Proposed on 2027-01-02; it waits for the trial of what it assumes and for the owner's approval. It comes before the pages of the import, so that every new page is born under it: the pictures of one unit of RFC 002 showed two things that no test had seen |
| 4 | **Sources, deliveries and freshness: the records.** What a source is, what a delivery is, the horizon per kind of data | Scope 3, its records | To be written. The import writes into these records |
| 5 | **Import from CSV** | Scope 2; criteria 1, 2, 5, 9 and 10 | To be written. It rests on object storage and on a queue, used from Rust in the local runtime. Both are tried before the RFC is accepted, as the facts of RFC 002 were |
| 6 | **Linking evidence to accounts** | Scope 4; criteria 3, 4 (for a tenant's records), 5 and 8 | To be written. It is the first change of a tenant's record, and owes the proof with two tenants |
| 7 | **The page of the integration operator** | Scope 3, its page | To be written |
| 8 | **Working with lists** | Scope 5 | To be written |
| 9 | **The documentation site** | Criterion 11 | To be written. It depends on nothing above and on a setting of the repository that only the owner can change, so it is built when the owner has changed it |
| 10 | **The release**: the audit, the import and the correction with a keyboard only in both languages, the evidence for each criterion | Criterion 6, and all | — |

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

**Depends on.** 0.2.0: imported evidence, sources, the form pattern and
the audit record.

**Decisions it needs.** DEC-11, how search and the visual explanation of
evidence are built, before the pages of a signal are designed. DEC-13, a
reviewer for exit criterion 4. DEC-06, the permissions of each role for
assessing and for confirming an action.

**The order of work** (reviewed by the owner on 2027-01-02)

| | Work | Serves |
|---|---|---|
| 1 | Upkeep | The cycle of a milestone |
| 2 | **Stored signals.** The run on a schedule is a fact of the platform that is tried before the RFC is accepted | Scope 1; criterion 3 |
| 3 | **Assessment** | Scope 2; criteria 1 and 2 |
| 4 | **Recommendations from templates** | Scope 3 |
| 5 | **Actions and their outcome** | Scope 4; criteria 1, 2 and 3 |
| 6 | **A place to start the day**, by role | Scope 5 |
| 7 | **The loop shown to a reviewer**, and their judgment recorded | Criterion 4 |
| 8 | The release | All |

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

**Depends on.** 0.3.0, so that what is hosted is the whole loop. The
session, the forms and the audit record of 0.2.0 stay as they are.

**Decisions it needs.** DEC-05, the identity provider for tenants that
bring none. The owner's account on the platform, and who may deploy.
DEC-09, the provisional targets that the measurements are compared with.
DEC-19, how times are shown in the reader's time zone.

**The order of work** (reviewed by the owner on 2027-01-02)

| | Work | Serves |
|---|---|---|
| 1 | Upkeep | The cycle of a milestone |
| 2 | **The first hosted environment**, with deployment and rollback by one command. It comes first, because everything after it is proven there | Scope 3; criterion 4 |
| 3 | **Measurement on the real platform**, and what it changes in the designs of 0.2.0 and 0.3.0 | Scope 5; criterion 5 |
| 4 | **Sign-in through OpenID Connect**: how a session begins, the limit for a session that is not used, the cookie in the form that only a hosted environment can use, and where the notice of the demonstration ends | Scope 1; criteria 1 and 3 |
| 5 | **Organizations and members** | Scope 2; criterion 1 |
| 6 | **Operations**: metrics, alerts, the first runbook, backup and restore rehearsed | Scope 4; criterion 4 |
| 7 | **Times in the reader's time zone** | Scope 6 |
| 8 | **The isolation tests against the hosted environment**, and every release from here on tried as an upgrade of the database of the release before | Criterion 2 |
| 9 | The release | All |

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

**Depends on.** 0.4.0: real sign-in, the hosted environment and its
measurements.

**Decisions it needs**, all of the discovery track: DEC-01, the segment,
the workflow and the design partner. DEC-02 and DEC-14, the first source
system and which system is the authority for who an account is. DEC-15,
whether content is read or only its description. DEC-07, the retention
periods. DEC-04, whether storage in one country is required. DEC-09, the
targets. DEC-03, the placement, decided again.

**The order of work** (reviewed by the owner on 2027-01-02)

| | Work | Serves |
|---|---|---|
| 1 | Upkeep | The cycle of a milestone |
| 2 | **The contract of a connector, and the first connector** | Scope 1 |
| 3 | **Recovery by the integration operator** | Scope 2 |
| 4 | **The life of data**: export, correction, deletion, retention | Scope 3 |
| 5 | **The placement of tenant data, decided again**, with its rehearsals | Scope 7 |
| 6 | **The documents a customer needs** | Scope 4 |
| 7 | **The reviews by people**, for accessibility and for security, and the correction of what they find | Scope 5 |
| 8 | **The baseline for measuring the pilot** | Scope 6 |
| 9 | The release | All |

---

## The pilot

The pilot is not a milestone of building. It is the first time that
Bevaring is judged by the people it is for, on their own data, and it
runs on the release 0.5.0 and its corrections.

- **Who.** The design partner and the owner, under the rules that were
  agreed before it starts. The team corrects what stops the pilot, as
  patch versions.
- **What is read.** The measures whose baseline 0.5.0 prepared: the time
  to the first value, the quality of the data, how useful the signals
  are and how many alerts were false, how many actions were completed.
- **What ends it.** An evaluation that the owner and the partner make
  together, recorded with the decisions that follow from it
  (DEC-13, DEC-01).
- **What it decides for this roadmap.** Whether the product goes on as
  planned; and the order of the milestones 0.6.0 to 0.11.0, which is
  proposed below as the architect sees it today and **is decided again
  after the pilot**.

## After the pilot

The milestones 0.6.0 to 0.12.0 are outlines. Each has what a milestone
needs to be judged: a purpose, a scope, what it leaves out, exit
criteria that can be observed, and what it depends on. Each is planned
in full, with the order of its work, when the milestone before it is
authorized.

They are written now, long before they are built, for one reason: what
is built in 0.2.0 to 0.5.0 must carry them. A design that one of them
would have to break is a finding today.

---

## 0.6.0 — Signals that earn trust

**Purpose.** What the pilot showed about the signal and the workflow
becomes part of the product, and Bevaring holds more than one signal
under a stated way of living with rules.

**Scope**

1. **What the pilot found.** The list is written when the pilot is
   evaluated, and it comes first.
2. **The life of a rule.** A rule is proposed, activated for a tenant,
   replaced by a new version and retired, and each step is recorded.
   Two versions can be compared on the same evidence before one
   replaces the other. A rule states the bounds within which a tenant
   may set its thresholds.
3. **The record of a rule.** The assessments of 0.3.0 are its data: for
   every rule and version, how often a person confirmed, rejected or
   deferred what it raised.
4. **A second and a third signal**, chosen with the design partner among
   the candidates of the concept, and only where the source data is
   reliable enough to say "not evaluable" honestly.
5. **Who is who, over time.** An authorized person confirms, rejects,
   merges and unmerges the association of evidence with accounts and
   contacts, with a reason. An association has a period in which it
   holds. What was derived from a corrected association is superseded
   and not rewritten.
6. **Measures of adoption** for the organization itself: the first core
   action, the first documented result, the people who are active.

**Not in scope.** A score without its reasons. A percentage of
confidence. A model that learns.

**Exit criteria**

1. Every finding of the pilot is corrected, or declined by the owner
   with a recorded reason.
2. Every rule of the catalogue has a definition, a version, a window,
   its known false cases and a person who answers for it.
3. A new version of a rule changes no record of the version before;
   tests show it.
4. For every active rule it can be read how often people rejected what
   it raised.
5. Two accounts that were merged by mistake are separated again, and
   every record is as it was before the merge; tests show it, with two
   tenants.

**Depends on.** The pilot. 0.3.0, stored signals and assessments.

---

## 0.7.0 — Across departments

**Purpose.** A customer's problem reaches the department that can solve
it, with its evidence and without more access than that department
needs, and the person who handed it over sees what became of it.

**Scope**

1. **The handoff**: a record with a summary a person wrote or edited,
   references to the evidence, a destination and a state.
2. **The receiving role**, and what it sees: the handoff and the
   evidence it names, and nothing else of the account.
3. **Preview and approval.** What will leave Bevaring is shown in full
   before a person confirms it.
4. **The first effect outside Bevaring**: an issue is created in the
   system of the other department, chosen by discovery. It is created
   once however often the request is repeated, and every attempt is a
   record.
5. **The state comes back**: what became of the issue is shown on the
   handoff.

**Not in scope.** Messages to customers. Patterns across the accounts
of several tenants. Anything that acts without a person.

**Exit criteria**

1. A receiving person sees a handoff that is enough to act on, and
   cannot reach other evidence of the account by changing an address;
   tests show it.
2. Nothing leaves Bevaring without a recorded confirmation by a person
   with the permission.
3. A request that is repeated or delivered twice creates one issue;
   tests show it.
4. A failure of the other system is visible on the handoff, and can be
   retried without a second issue.
5. The handoff is completed with a keyboard only, in both languages.

**Depends on.** 0.3.0, actions. 0.5.0, authorization toward another
system. **Decisions it needs:** DEC-06, who may approve what; the
destination system.

---

## 0.8.0 — More sources

**Purpose.** Evidence arrives from the systems a team really uses, and
adding a source is routine work that changes nothing else.

**Scope**

1. **One contract for every connector**, taken from the first connector
   and proven by the second: authorization, what it reads, cursors,
   retries, limits of the provider, and what it discloses.
2. **Two further sources**, chosen by demand, at least one of them a
   kind of data that is not a support ticket.
3. **What happens at the source afterwards**: a correction, a deletion
   and a withdrawn authorization each start a defined course, and what
   was derived is marked.
4. **The administrator's view**: which connectors are on, which
   categories of data and which scopes each uses, when each last
   delivered, and the retention that applies.
5. **History**: loading what a source held before it was connected,
   within the limits of the provider.

**Not in scope.** A marketplace of connectors. Connectors written by
customers.

**Exit criteria**

1. The third connector is added without a change of the domain, of the
   pipeline or of another connector.
2. Every connector passes one conformance suite: duplicates, repeated
   delivery, a lost cursor, exhausted retries, a withdrawn credential.
3. A withdrawn or expired credential shows a state that says what to
   do.
4. A signal whose source is late is "not evaluable", for every kind of
   data.

**Depends on.** 0.5.0, the first connector. **Decisions it needs:**
DEC-02, DEC-14, DEC-15.

---

## 0.9.0 — Many tenants

**Purpose.** An organization is created, limited, moved and removed by
procedures that can be repeated, so that the second customer costs no
more care than the first.

**Scope**

1. **Provisioning** that can be run again after it failed halfway, and
   a tenant that is not active before its isolation is verified.
2. **Quotas per tenant** for ingestion, storage, calls to providers and
   work at the same time (DEC-09).
3. **The placement, final**: cells or databases of their own, as the
   triggers of
   [ADR 0006](./docs/src/adr/0006-tenant-data-placement.md) and the
   decision of 0.5.0 say; migrations as a controlled run over many
   databases; moving a tenant.
4. **Leaving**: export, deletion of copies and of what was derived,
   expiry by retention, a hold that is explicit and visible, and the
   end of a tenant, each started by the administrator and recorded.
5. **Administration**: the permissions of each role, final (DEC-06);
   the audit record for the administrator; single sign-on per tenant
   where customers need it (DEC-05).

**Not in scope.** Deployments in a customer's own systems (see the
milestones that wait for a reason).

**Exit criteria**

1. A second organization with real data is brought in by the procedure,
   without a developer.
2. The tests for reading, writing, exporting and deleting across tenants
   pass on the hosted environment, for the database, the object storage
   and the queues.
3. A tenant that exceeds a quota is limited, and another tenant notices
   nothing; a test shows it.
4. A tenant is moved to another database and verified there.
5. The end of a tenant is rehearsed, and its completion is recorded.

**Depends on.** 0.5.0, the placement decided again and the life of
data. 0.4.0, organizations and members.

---

## 0.10.0 — Operated as a service

**Purpose.** The service is run to objectives that are stated, by
procedures that were exercised, and a release can be reproduced.

**Scope**

1. **Service levels**, ratified by the owner (DEC-09), measured, with
   alerts that follow from them.
2. **Load, failure and recovery**, tried: the limits of the platform
   under load, the loss of a queue or a database, restore of one tenant.
3. **The release**: the artifact that was tested is the one that is
   deployed; a rollback that was tried; checksums, a list of what the
   release is built from, and the steps of an upgrade.
4. **Security**: an independent penetration test; the runbook for an
   incident, exercised; the rotation of every secret.
5. **Support**: a path for a customer's question and a path for an
   incident.
6. **Published documents**: privacy, subprocessors, where data is
   stored. The questions of the law on personal data are reviewed by
   counsel, which the owner arranges.

**Not in scope.** New workflows.

**Exit criteria.** The launch criteria "Security and privacy",
"Reliability" and "Operations" of the
[quality requirements](./docs/src/requirements/quality.md) are met,
each with its evidence.

**Depends on.** 0.9.0.

---

## 0.11.0 — Assistance

**Purpose.** An assistant may prepare what a person then decides:
a summary of evidence, a draft of a response. Bevaring stays whole
without it.

**Before it starts.** DEC-08 is answered: the model, its provider, the
region, what is logged and kept, and that nothing is used for training.
DEC-12 and DEC-15 are answered for what may be sent.

**Scope**

1. **Playbook templates per customer segment**, written by people.
2. **Assisted summaries and drafts**, from the evidence of one account
   that the reader may see and from nothing else; marked as generated;
   with links to the evidence; always editable.
3. **Opt-in per tenant**, with a statement of what is sent where, and a
   record of every use without its content.
4. **Evaluation before use**: a set of cases and measures of quality,
   and a result that is recorded before a tenant can switch it on.
5. **Hostile content.** What a customer wrote is not an instruction:
   tests with evidence that tries to steer the assistant or to draw out
   other data.

**Not in scope.** An assistant that assesses a signal in a person's
place. Models that predict. Anything that acts by itself.

**Exit criteria**

1. With assistance off, every workflow can be completed; the tests run
   both ways.
2. A tenant that has not opted in sends nothing to a model; a test
   shows it.
3. Generated text becomes an action only by a person's recorded
   confirmation.
4. The requirements on AI governance of the
   [security requirements](./docs/src/requirements/security.md) are
   met.

**Depends on.** 0.3.0, recommendations. 0.10.0, because a new
subprocessor and a new flow of data are added to a service that is
already documented and reviewed. If the pilot shows that assistance is
needed earlier, the owner moves it.

---

## 0.12.0 — Ready to promise

**Purpose.** Everything that the launch criteria ask is shown, and what
version 1.0.0 would promise to keep is written down and held by tests,
so that the owner can decide on 1.0.0 with the facts in one place.

**Scope**

1. **The surfaces that would be promised**, each named, documented and
   held by a test that fails when it changes: the addresses of the
   pages; the format of an import and of an export; the configuration;
   the audit record; the path of migrations from every release that
   held real data.
2. **How a promise ends**: the rule for announcing and removing
   something that was promised.
3. **The launch criteria**, every one, with its evidence; what is open
   is closed or listed.
4. **What use is measured by** (DEC-17), and the cost of serving a
   tenant, measured.
5. **Help for users and operators**, complete, in both languages.
6. **The evaluation with assistive technology**, repeated on the whole
   product.
7. **The report of readiness** to the owner.

**Not in scope.** The decision itself.

**Exit criteria**

1. Every launch criterion of the
   [quality requirements](./docs/src/requirements/quality.md) is met
   with evidence, or is named as open in the report.
2. Every surface of point 1 has its document and its test.
3. A database of every release that held real data is upgraded to this
   one in a test.
4. The report is with the owner.

**Depends on.** 0.10.0. Whether 0.11.0 comes before it is the owner's
choice: the launch criteria do not ask for assistance.

---

## The decision for 1.0.0

**Version 1.0.0 is not the number that follows another.** It is released
when the project owner decides so, clearly and as a decision of its own.
This is the owner's rule, stated on 2027-01-02 and recorded in
[ADR 0010](./docs/src/adr/0010-versioning-and-releases.md).

- **No count leads to it.** After 0.9.0 comes 0.10.0, and after 0.12.0
  comes 0.13.0, for as long as the owner has not decided.
- **No criterion stands for it.** The exit criteria of 0.12.0 and the
  launch criteria say whether the product is ready to be promised. They
  do not say that it should be: that is a judgment about customers, the
  market and the responsibility of a promise, and it is the owner's.
- **What it means.** 1.0.0 is the first promise of compatibility: from
  then on, what the surfaces of 0.12.0 name is changed only by a new
  major version, announced as the rule of 0.12.0 says.
- **What the architect owes.** The report of readiness, with what is
  met, what is open and what the promise would cost to keep. The
  architect does not propose 1.0.0 as the next step of a sequence, and
  no release is named 1.0.0 without the owner's decision in words.

---

## Milestones that wait for a reason

Each of these is real work that is not placed in the order, because
only an event outside the project makes it right to build. When its
reason arrives, the owner decides, and it takes the next free number.

| Work | The reason it waits for |
|---|---|
| **Storage in one country, a second platform, or operation in a customer's own systems** | A customer or a design partner requires it (DEC-04, DEC-10, DEC-20). The layers of 0.1.0 keep the domain free of the platform, so that this stays a question of adapters and of operation |
| **A deployment of its own for one large tenant** | A contract that asks for it (DEC-10) |
| **Classification by a model, in a person's place** | An evaluated model reduces work measurably, after 0.11.0 |
| **Models that predict** | Enough recorded outcomes to train and to test one honestly |
| **Analysis across tenants** | A decision of product and of law (DEC-12). Assumed: never |
| **Actions without a person** | A decision of product and of risk of its own. Assumed: never in this line of versions |

## What the owner is asked to decide now

Milestone 0.1.0 is released. Milestones 0.2.0 and 0.3.0 are authorized.
Nothing blocks the work today. These wait for the owner, each at its
point:

1. **The measurement on the real platform**, which the owner authorized
   on 2027-01-02, needs the owner's account on the platform and the
   owner's own hands for signing in to it. The architect prepares the
   program and the steps; nothing is deployed before the owner has read
   them.
2. **A setting of the repository** for the documentation site (exit
   criterion 11 of 0.2.0), which only the owner can change. It is needed
   when that piece of work is reached.
3. **Three decisions that 0.3.0 needs** before the pages of a signal are
   designed: how search and the visual explanation of evidence are built
   (DEC-11, the architect proposes), the permissions for assessing and
   for confirming an action (DEC-06), and a reviewer for its exit
   criterion 4 (DEC-13).
4. **The authorization of milestone 0.4.0.** Planning runs one milestone
   ahead, and 0.4.0 is planned: its scope, its exit criteria, its order
   of work and the decisions it needs are above. It can be authorized
   whenever the owner has reviewed it; its work starts after 0.3.0.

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
| 2027-01-02 | The owner asked for a more detailed schedule that reaches beyond 0.9.0, and stated that 1.0.0 is released only by the owner's own clear decision. Added: the milestones 0.6.0 to 0.12.0 as outlines, the pilot as a step of its own, the milestones that wait for a reason, the cycle of a milestone, what is built to last, how the milestones realize the four pillars, and the order of work inside 0.2.0 to 0.5.0. The rule for 1.0.0 is recorded in ADR 0010 | The rule for 1.0.0 is the project owner's. Everything else is proposed by the architect and not authorized yet |
| 2027-01-02 | The revision of this day is reviewed and authorized as the schedule. Milestone 0.3.0 is authorized. Exit criterion 12 of 0.2.0 says what a gate can hold for Japanese text. A measurement on the real platform before 0.4.0 is authorized | The project owner |
