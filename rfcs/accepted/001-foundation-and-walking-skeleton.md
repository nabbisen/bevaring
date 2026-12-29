# RFC 001 — Foundation and walking skeleton

**Status.** Accepted.
**Tracks.** Milestone 0.1.0 of the [roadmap](../../ROADMAP.md). The
requirements it serves are listed under [Requirements served](#requirements-served).
**Touches.** The whole repository: the workspace and its six crates, the
first migration, the static files, the tools and gates, the continuous
integration workflow, and the documentation.

**Approval.** Design: the architect, 2026-12-29. Milestone: 0.1.0 is the
kickoff of the project, which the project owner ordered. The owner's
review of the result is the authorization to release it.

**Implementation.** By the architect, as one piece, without handoff
documents. The reason is recorded in
[ADR 0002](../../docs/src/adr/0002-architect-builds-the-foundation.md).

## Summary

Milestone 0.1.0 establishes Bevaring as a software project. It proves the
architecture from end to end with the smallest workflow that touches
every layer: a signed-in person opens their organization, sees their
accounts with the state of one signal, and opens an account to read the
signal's explanation, its evidence and the timeline, in Japanese or
English. It fixes the conventions and the quality gates that all later
work follows.

## Motivation

The input materials describe a product and propose an architecture, and
they say which of their assumptions must be proven before they are relied
on. Before a development team can implement handoffs, three things must
exist: an architecture that has been run, not only drawn; one worked
example of every pattern the team will repeat; and gates that say,
without a person, whether a change is acceptable.

## Scope

1. **Requirements and design.** The requirements baseline, the
   architecture, the domain model, the tenancy design, the security and
   interface design, the testing strategy, and decision records 0001 to
   0012.
2. **Workspace.** Six crates with enforced dependency rules
   ([ADR 0009](../../docs/src/adr/0009-workspace-layout.md)).
3. **Domain** (`bevaring-core`). Typed identifiers, time, roles,
   permissions, the account scope, principal and tenant scope, evidence
   types, and the first signal rule.
4. **Use cases** (`bevaring-backend`). Listing the accounts of a tenant
   with their evaluations; one account with its evaluation, evidence and
   timeline. Ports for the directory, the accounts and the evidence. A
   store in memory for tests.
5. **Persistence** (`bevaring-platform-cloudflare`). The first migration;
   the statement catalogue; row conversions; one store, generic over the
   database, that runs on D1 in the Worker and on SQLite in tests.
6. **Texts** (`bevaring-i18n`). The typed catalogue in English and
   Japanese; locale negotiation.
7. **Pages** (`bevaring-ui`). The frame of every page; the start page,
   the account list, the account page; the refusal and error pages.
8. **Worker** (`bevaring-gateway`). The request pipeline; typed
   configuration; development sign-in; security headers; structured
   logging; the entry point.
9. **Static files.** One stylesheet with light and dark colour schemes,
   and an icon.
10. **Tools.** The local workflow, the demonstration data, the heavy-run
    guard, eight quality gates, and the continuous integration workflow.

## Non-scope

| Left out | Arrives with |
|---|---|
| Any change of state: forms, sessions, anti-forgery protection, audit events | 0.2.0 |
| Ingestion, imports, object storage, queues, identity matching | 0.2.0 |
| Filters, sort order and paging | 0.2.0 |
| Stored signals, assessment, recommendation, action | 0.3.0 |
| Real sign-in, invitations, a hosted environment | 0.4.0 |
| Connectors, data lifecycle, AI | 0.5.0 and later |

## Design

The design is described where it will be maintained, not here:

| Subject | Document |
|---|---|
| Crates, request flow, errors, configuration | [Architecture](../../docs/src/design/architecture.md) |
| Entities, the chain of records, the first signal | [Domain model](../../docs/src/design/domain-model.md) |
| The layers of tenant isolation | [Tenancy](../../docs/src/design/tenancy.md) |
| Threats, the pipeline, headers, logs | [Security design](../../docs/src/design/security.md) |
| Rules of presentation, pages, accessibility | [Interface design](../../docs/src/design/ui.md) |
| Test levels and what each proves | [Testing](../../docs/src/design/testing.md) |

**Invariants the implementation keeps**, each with the check that holds
it:

1. No tenant data is read without a `TenantScope`, and a scope exists
   only for an active membership. *Types with private fields; the
   `policy` gate checks that each capability is built in one place and
   that a principal is built from one place of the product code.*
2. Every data-plane statement binds the tenant first and restricts every
   table it touches. *A static test of the catalogue; two-tenant tests of
   every statement.*
3. No statement and no foreign key crosses between the directory and the
   data plane. *Schema tests.*
4. A refusal for something outside one's membership or scope is the
   answer for something that does not exist: the same status, headers
   and page, apart from the address the request itself named. *Pipeline
   and end-to-end tests compare the responses.*
5. A request without a signed-in person learns nothing, not even whether
   an address is a page. *Pipeline and end-to-end tests compare the
   refusals of different addresses.*
6. Development sign-in needs the local environment, a loopback host and
   the key of the running server, all three. *Tests of each condition
   alone, in the pipeline and end to end; each was seen to fail with its
   condition removed.*
7. A signal that cannot be evaluated shows no number, and stale data
   carries its warning wherever the result appears. *Domain, page and
   end-to-end tests.*
8. A result of the signal depends on the data and on the moment the data
   was last received, and on nothing else: it does not change because
   time passes. *Property tests; the end-to-end gate reads the pages of
   data that was received five days ago.*
9. The numbers of a signal equal the counts of its evidence by role.
   *Property tests.*
10. Every page is a valid, script-free document in the declared language.
    *The common document checks.*
11. Request handling does not panic on input. *Lints as errors.*
12. Every request is answered by the pipeline, with the security headers
    and a log record: also one that cannot be read, and every request of
    a Worker whose configuration is not usable. *Pipeline tests; the
    end-to-end gate sends requests that no client library sends.*
13. A log record holds no content of a request, and the key of
    development sign-in appears in no output of the server. *Pipeline
    tests; the end-to-end gate reads the real log.*
14. The built module names no directory of the machine that built it.
    *Release builds trim their paths; the `wasm` gate reads the module.*

**Known limits of 0.1.0**, deliberate and recorded:

- The signal is evaluated when a page is requested. The account list
  therefore reads the high-priority tickets of the whole tenant on every
  request. This is right for demonstration volumes and is replaced by
  stored signals in 0.3.0.
- A tenant's sources all count towards the horizon of its support data.
  There is one kind of source, the demonstration data. Freshness per kind
  of data arrives with real sources in 0.2.0.
- The timeline shows the 50 most recent touchpoints and has no paging.
- Every time is shown in UTC
  ([DEC-19](../../docs/src/requirements/open-decisions.md)).
- The default language of a tenant is stored and not used yet; without a
  choice or a browser preference the language is English.
- Development sign-in protects a developer against pages of other sites.
  It does not separate the servers, the programs or the users of one
  machine: a browser sends the cookie, and with it the key, to every
  server on `127.0.0.1` that it visits. The
  [security design](../../docs/src/design/security.md#the-local-development-server)
  states what is protected and what is not.
- The rule uses the latest priority recorded for a ticket, also for the
  start of the window.

## Security, privacy and tenancy

The security design page describes the controls. In short: no page is
served without a signed-in person; the only way to be signed in works on
a developer's own machine, for the browser that holds the key of the
running server; there is no state-changing request; pages cannot run
script; and no real data belongs in this version. The threat model
changes with every later milestone that adds an entry point, and each
such RFC says how.

Before the first publication the foundation was read a second time,
independently of its author, by an automated reader that the architect
started. It was not a review by a person. Its findings changed the
design in three places: development sign-in rests on a key and no longer
on the host name; every request is answered by the pipeline; and a
result of the signal no longer moves with the clock. The
[validation record](../../docs/src/design/validation.md), Run 3, lists
every finding with its fix.

Before the release the published foundation was audited for security in
the same way, and its pages were looked at in a browser for the first
time. The audit found no way to anything of a tenant without the key. It
found that the local runtime, as the tools started it, was open beside
the key: its debugger was on. The tools now start the runtime another
way ([ADR 0013](../../docs/src/adr/0013-local-server-through-the-runtimes-interface.md)).
The look at the pages found that they could not be read in a narrow
window. The corrections were read once more before they were pushed.
That reading found no way past the key either, and found that the
corrections had left smaller things open beside it: a start that failed
without a word, a server that stayed behind in that case, and sentences
that said more than the gate held. Runs 5 and 6 of the validation record
list every finding with what was done.

None of these readings is a review by a person, and none replaces the
independent security review that is due before the pilot.

## Accessibility and localization

Every page exists in Japanese and English, declares its language, and is
built from native HTML: landmarks, one top-level heading, ordered
headings, captioned tables, lists. Nothing depends on script or on
colour alone. The contrast of the stylesheet is computed by a gate. The
layout was measured in one browser engine, at four widths and with the
text spacing a reader may set (validation record, Run 5); no gate does
that yet. A manual evaluation with assistive technology has **not** been
done; it is part of milestone 0.5.0.

## Tests and evidence

Measured on 2026-12-30, on the last commit before the release was
prepared:

| Gate | Result |
|---|---|
| `policy` | 12 checks, no finding; their 77 self-tests pass |
| `fmt` | passes |
| `lint` | no finding, natively and for `wasm32-unknown-unknown` |
| `test` | 268 tests pass: core 61, backend 14, i18n 20, platform-cloudflare 52, ui 43, gateway 78 |
| `docs` | the book builds with every link resolved; the API documentation builds without warning |
| `deny` | passes, with two recorded exceptions for unmaintained crates that come with the pinned frameworks |
| `wasm` | release module 730,927 bytes, 180,808 bytes compressed; the budget is 1,000,000. The module names no path of the machine that built it |
| `e2e` | 5,794 checks against the built Worker in the local Workers runtime, all pass, in three runs of the gate one after another. 10 runs of a server: 6 demonstration users, one of them again on data received five days ago, a server without sign-in, one with a configuration that cannot be used, and one whose database has no schema. Every server is started from a shell that sets what the local server must not take from it. 9 runs of the tool that starts the server: stopped in five ways after it printed the link, stopped in two ways while the server starts, and started twice on a port that is taken |

A check that cannot fail protects nothing. Every policy check has
self-tests that feed it the violation it exists for, and the gate runs
them before the checks. The end-to-end gate was seen to fail before it
passed. For the controls of development sign-in, the window of the
signal and the capability gate, the defect was put back into the product
code, and the tests and the end-to-end gate were seen to fail. The same
was done for the isolation of tenants (validation record, Run 4) and for
what the tools promise about the local server (Run 6).

## Requirements served

"Met" means: for what exists in this version. Requirements about things
that do not exist yet are not listed.

| Requirement | State in 0.1.0 |
|---|---|
| ACT-02 role-appropriate landing view | Partly: the start page shows organizations and roles, and offers no link a role cannot use |
| ACT-06 administrative authority is not content access | Met for reading |
| ACT-07 read-only members cannot change anything | Met: nothing can be changed by anybody yet |
| UX-UI-01 one page structure | Met |
| UX-UI-02 native tables | Met |
| UX-UI-03 view state in the address | Partly: the language; filters arrive in 0.2.0 |
| UX-UI-04 explanation before metrics | Met |
| UX-UI-05 timeline as a list grouped by date | Met |
| UX-UI-09 kinds of records are distinguished | Partly: evidence and signal exist |
| UX-UI-10 missing and stale data shown as such | Met |
| UX-UI-11 defined states of a view | Met for empty, stale, not evaluable, denied and error |
| UX-UI-12 no claim of cause | Met |
| UX-UI-13 works without script | Met |
| UX-A11Y-01 keyboard operation | Met: the interface consists of links |
| UX-A11Y-02 contrast; no meaning by colour alone | Met; computed by a gate |
| UX-A11Y-05 semantic HTML | Met; checked for every page |
| UX-I18N-01, -02, -03, -05 two languages, language attribute, UTC with label, no layout assumptions | Met |
| DATA-MOD-01 reference and event records are separate | Met |
| DATA-MOD-05 tenant identity in every boundary | Met |
| DATA-MOD-07 separate times | Partly: when it happened and when it was received |
| DATA-ID-01 external identifiers scoped to tenant and source | Met for tickets |
| DATA-EVD-02 a signal names its rule, version and evidence | Met; not stored yet |
| DATA-EVD-07 "not evaluable" is reported | Met |
| SEC-AUTH-01 every non-public request is authenticated | Met; the public addresses are the static files |
| SEC-AUTHZ-01 tenant context from a verified membership | Met |
| SEC-AUTHZ-02 every query scoped; tenant-aware foreign keys | Met |
| SEC-TEN-01, -02 scope on routes, queries, keys and migrations | Met |
| SEC-TEN-08 scope in logs | Met: logs hold no tenant content |
| SEC-TEN-09 adversarial tests | Met for every entity that exists |
| SEC-NET-08 typed, validated configuration | Met |
| SEC-PRIV-02 no claim of storage in Japan only | Met |
| SEC-AI-01 no workflow depends on AI | Met |
| NFR-SEC-01, NFR-I18N-01, NFR-MAINT-01 | Met |
| NFR-A11Y-01 | Partly: automatic checks only |
| OPS-01 structured logs | Met |
| OPS-07 isolated environments; synthetic data locally | Met for the local environment, the only one |
| DIST-06 configuration and migrations checked in | Met |
| DIST-10 local quick start | Met |
| DIST-11 nothing unfinished is shown | Met |

## Rollout and compatibility

There is nothing to migrate from. The first migration creates the schema.
From the release of 0.1.0 on, that migration file is never edited
([ADR 0010](../../docs/src/adr/0010-versioning-and-releases.md)).

## Open questions

None that block this RFC. The questions it leaves to the project owner
are in the [roadmap](../../ROADMAP.md#what-the-owner-is-asked-to-decide-now).
