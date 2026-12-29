# Departures from the input materials

Bevaring started from a set of input materials: the original concept,
three reviews of it, two versions of a project plan, and a system
requirements specification. They are the foundation of the project. The
concept, the goals and non-goals, the business requirements and the
system requirements of this book restate them in the project's own
structure.

The materials asked for judgment: to refine proposals, to resolve
inconsistencies, and to separate established requirements from
assumptions. This page lists every place where the project **decided
differently** from what the materials proposed, or decided something they
left open, with the reason and the record.

Decisions on matters the materials did not address, such as the exact
answer to a request that is not signed in, are not departures. They are
in the [decision records](../adr/index.md) and the design pages.

## Technology

| The materials proposed | Bevaring does | Why | Record |
|---|---|---|---|
| The 0.8 line of the `worker` crate | Version 0.10.0, pinned exactly | 0.10 is the current line and the one that was proven by running it. Proving an old line and then upgrading would have proven nothing. | [ADR 0003](../adr/0003-platform-and-stack-baseline.md) |
| Leptos with server-side rendering and hydration where useful | Server-side rendering only; no script in the browser at all | The proof showed that rendering to a string is all the product needs. No current workflow needs client-side behaviour, and its absence makes the interface more robust, more accessible and safer. Script can be added for a named need. | [ADR 0004](../adr/0004-server-rendered-html.md) |
| `leptos_i18n` for the two languages | A typed message catalogue in a crate without dependencies | The library is built around features Bevaring does not use and was unproven on the platform. The catalogue makes a missing text a compile error and serves texts outside of pages too. | [ADR 0005](../adr/0005-typed-message-catalogue.md) |
| Rendering inside the `gateway` crate; crates `shared` and `connectors` | A separate `ui` crate; no `shared` and no `connectors` crate yet | A page that cannot reach routing or the database is easier to reason about and to test. The other two crates have nothing to hold yet. | [ADR 0009](../adr/0009-workspace-layout.md) |
| A `scripts/` directory | `tools/`, with programs in Python that use the standard library only | The gates are real programs with tests of their own. Shell scripts are hard to test and differ between systems. | [ADR 0012](../adr/0012-quality-gates-as-code.md) |


## Tenancy and security

| The materials proposed | Bevaring does | Why | Record |
|---|---|---|---|
| Begin with one tenant in a dedicated database; decide between a database per tenant and cells before opening to many tenants | One shared database from the start, built for many tenants in every layer, with the control plane and the data plane separated so that cells can follow. The project owner accepted it for the milestones before the pilot; the roadmap proposes that they hold no real customer data. The placement is decided again before the pilot, and the materials' recommendation, a database of its own for the pilot tenant, is the proposed starting point of that decision. | Before the pilot there is no real data to separate, and one database lets the isolation controls be built and attacked with two tenants from the first day. From the materials it keeps every tenant key and check from the first day, and the placement decision before growth. It adds what the proof showed: a Worker can choose among declared databases at run time, which makes cells reachable without building them now. What the recommendation protects, the physical separation of the first real data, is not given up: it is the question of the decision before the pilot. | [ADR 0006](../adr/0006-tenant-data-placement.md) |
| Authentication with an identity provider, compatible with OpenID Connect; details open | OpenID Connect relying party, no stored credentials, sessions on the server. Sessions are built in milestone 0.2.0, sign-in through an identity provider in milestone 0.4.0. Until then, development sign-in that needs the local environment, a loopback host and a key made for each run of the local server. | The direction is the materials'. The order is the project's, decided by the project owner ([DEC-18](../requirements/open-decisions.md)): the workflow is built and shown on synthetic data before the service is opened to real users. | [ADR 0007](../adr/0007-authentication-by-openid-connect.md) |

## Product and plan

| The materials proposed | Bevaring does | Why | Record |
|---|---|---|---|
| Phases 0 to 5 with month ranges as rough hypotheses | Milestones 0.1.0 and following, each with exit criteria and no dates | The owner's process is schedule-first without a calendar. The phases map onto the milestones; the roadmap shows how. | [ADR 0010](../adr/0010-versioning-and-releases.md), `ROADMAP.md` |
| Phase 0 ends when a design partner has validated the problem | Milestone 0.1.0 ends when the technical foundation is proven. Customer discovery runs beside the milestones and is the owner's. | The technical foundation does not depend on which customer comes first. Waiting for discovery would have delayed what could be proven now; building further than the foundation without it would not be justified, which is why the first signal is marked as a working definition. | `ROADMAP.md`, [DEC-01](../requirements/open-decisions.md), [DEC-13](../requirements/open-decisions.md) |
| "The first signal" to be defined with a design partner | A precise working definition, built and shown: an increase of unresolved high-priority support tickets | A definition that can be run can be discussed. Its usefulness is not established and the product says so. | [Domain model](../design/domain-model.md#the-first-signal), DEC-13 |
| The smallest vertical slice has one source path, one timeline, one signal, one human assessment and one action record | Milestone 0.1.0 has the source data, the timeline and the signal, read-only. Ingestion is milestone 0.2.0; assessment and action are milestone 0.3.0. | The first milestone proves the architecture end to end with the smallest workflow that touches every layer. The slice of the materials is complete with milestone 0.3.0, built on the foundation by the development team. | [ADR 0002](../adr/0002-architect-builds-the-foundation.md), `ROADMAP.md` |

## The process

One departure is from the project's own process and not from the
materials. The process is: the architect designs, and a development team
implements from handoffs. The architect built milestone 0.1.0, because
the first milestone is the architecture itself and had no pattern to hand
off. The team implements from milestone 0.2.0 on. The project owner
confirmed it on 2026-12-29; see
[ADR 0002](../adr/0002-architect-builds-the-foundation.md).

## Wording

Two expressions of the original concept were refined by its own reviews
and by the project plan, and the product follows the refinement:

- "Visualization of causality" became **evidence-based explanation**. The
  product shows what was observed and how a rule decided. It does not
  claim to know causes.
- "Zero entry" became **minimal repetitive manual entry**. Evidence is
  collected automatically where a source allows it; a person still
  corrects and confirms what the system cannot know.

The product makes **no promise about net revenue retention** and **no
claim that data stays in Japan**. The first is a goal that customers
measure; the second is not true of the platform today
([DEC-04](../requirements/open-decisions.md)).
