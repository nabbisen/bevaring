# Open decisions

A decision is open when it needs customer discovery, a proof, a legal
review, or the project owner's choice. Until it is closed, the design keeps
both answers possible and says which one it currently assumes.

**Who decides**

- **Owner** — the project owner: goals, priorities, scope, risk acceptance.
- **Owner + counsel** — the owner, with qualified legal advice.
- **Owner + partner** — the owner, with a design partner's evidence.
- **Architect** — a technical decision, recorded as an ADR and reported to
  the owner.

## Register

| ID | Decision | Decides | Needed before | State and current assumption |
|---|---|---|---|---|
| DEC-01 | Which customer segment and which workflow form the first beachhead? | Owner + partner | Connector scope is fixed | **Open.** Assumed: growing to mid-market B2B SaaS; renewal-risk review. |
| DEC-02 | Which source system is the first production connector? | Owner + partner | Milestone 0.5.0 | **Open.** No connector is assumed. CSV import and demonstration data carry the earlier milestones. |
| DEC-03 | Tenant data placement: one database per tenant, shared databases, or separate Workers? | Architect; owner accepts the risk | Any tenant data is stored; again before real customer data is first stored | **Decided for the milestones before the pilot** by [ADR 0006](../adr/0006-tenant-data-placement.md): one shared database with structural tenant keys, and a path to cells that is kept open. The project owner accepted the remaining risk on 2026-12-29 for these milestones. The [roadmap](../project/roadmap.md) proposes that no real customer data is stored in them. **Decided again** before real customer data is first stored, with the evidence the roadmap lists for milestone 0.5.0. |
| DEC-04 | Does a target customer require storage or processing in Japan only? | Owner + partner + counsel | Production customer data | **Open.** Assumed: no. The product makes no such claim ([SEC-PRIV-02](./security.md)). A "yes" changes the hosting decision. |
| DEC-05 | Which identity provider signs users in, and is single sign-on required at the pilot? | Owner | Milestone 0.4.0 | **Direction decided** by [ADR 0007](../adr/0007-authentication-by-openid-connect.md): Bevaring is an OpenID Connect relying party and stores no credentials. **Open:** which provider serves tenants that bring none. |
| DEC-06 | Exact permissions per role, and the approval thresholds for actions. | Owner + partner | Action execution is enabled | **Open.** Assumed: the matrix in the [security requirements](./security.md). |
| DEC-07 | Retention periods, legal holds, and the service levels for export and deletion. | Owner + counsel | Production ingestion | **Open.** No period is assumed; the model carries a retention class on every category. To be answered with it: the platform keeps a history of every database, from which an earlier state can be restored for up to 30 days ([validation record](../design/validation.md#platform-facts-verified-in-documentation-2026-12-29)). What a customer is told about a deleted record during that time is part of this decision. |
| DEC-08 | AI model and provider, region, logging, retention and no-training terms. | Owner + counsel | External AI receives real data | **Open.** Assumed: no AI in the first releases. |
| DEC-09 | Performance, availability, recovery objectives and tenant quotas. | Owner | A production commitment | **Open.** Assumed: the provisional targets in the [quality requirements](./quality.md). |
| DEC-10 | Hosted service only, or also dedicated deployments for larger tenants? | Owner | An enterprise distribution promise | **Open.** Assumed: hosted only. |
| DEC-11 | How are search and the visual explanation of evidence implemented? | Architect | The signal interface hardens (0.3.0) | **Open.** Assumed: server-rendered lists and tables with URL state; no search index yet. |
| DEC-12 | May customer content be used for product analytics or cross-tenant aggregation? | Owner + counsel | Any such processing | **Open.** Assumed: no ([SEC-PRIV-04](./security.md)). |
| DEC-13 | What exactly is the first signal, and is it useful enough for a pilot? | Owner + partner | The end of milestone 0.3.0, for a first recorded judgment (its exit criterion 4); the pilot, for the decision | **Working definition** in the [domain model](../design/domain-model.md#the-first-signal): an increase in unresolved high-priority support issues over a window. Its usefulness is unvalidated. |
| DEC-14 | Which system is authoritative for account and contact identity at a customer? | Owner + partner | The first production connector | **Open.** Assumed: the customer's CRM account identifier, supplied as an explicit key in imports. |
| DEC-15 | Does a pilot need raw message content, or only metadata and summaries? | Owner + partner + counsel | A connector that can read content | **Open.** Assumed: metadata and short summaries only. |
| DEC-16 | Can Leptos render maintainably inside a Worker? | Architect | Interface work starts | **Closed.** Yes, as server-side rendering to a string. See the [validation record](../design/validation.md) and [ADR 0004](../adr/0004-server-rendered-html.md). |
| DEC-17 | Which pricing axis fits value and cost: ingestion volume, accounts, integrations or seats? | Owner | A commercial offer | **Open.** The system records what each axis would need; no axis is built in. |
| DEC-18 | Which comes first after the foundation: the complete workflow on synthetic data, or real sign-in and a hosted environment? | Owner | Milestone 0.2.0 is planned in detail | **Closed.** The project owner decided on 2026-12-29: the complete workflow first; real sign-in and a hosted environment follow in milestone 0.4.0. The evidence was the comparison in the [roadmap](../project/roadmap.md), which also says what this order requires. |
| DEC-19 | How are times shown in a user's time zone? | Architect | Milestone 0.4.0, which builds it | **Open.** Until then every time is shown in UTC with an explicit label, which meets [UX-I18N-03](./functional.md). |
| DEC-20 | Does Bevaring run on Cloudflare only, or is a second platform or self-hosting needed? | Owner | A customer or a design partner requires operation on their own systems, or storage that the platform cannot give; at the latest when the placement of tenant data is decided again, before real customer data is first stored | **Open.** Raised by the project owner on 2026-12-30. Assumed: Cloudflare only, operated by us ([ADR 0003](../adr/0003-platform-and-stack-baseline.md), [NG-12](../product/goals.md)). What is given up and what keeps the question answerable is on the [architecture page](../design/architecture.md#portability). Related: DEC-04, DEC-10. |

## Closing a decision

A decision is closed by a recorded act: an ADR for a technical decision, or
a dated entry in this register that names who decided and on what
evidence. The assumption column is then replaced by the outcome, and the
documents that carried the assumption are updated in the same change.
