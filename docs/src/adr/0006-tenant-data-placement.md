# ADR 0006: Tenant data is placed in one shared database with structural tenant keys

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect. The remaining risk is the project owner's to
accept ([DEC-03](../requirements/open-decisions.md)). The owner accepted
it on 2026-12-29 for the milestones before the pilot; see
[The owner's acceptance, and its limit](#the-owners-acceptance-and-its-limit).

## Context

Tenant isolation is the first invariant of the system. Where tenant data
is stored is the decision with the largest effect on it, and on operations.

Facts, verified on the date above
([validation record](../design/validation.md)):

- A Worker can open only the D1 databases its configuration declares. A
  database that is created at run time cannot be reached until the Worker
  is deployed again.
- A Worker can choose among its declared databases at run time. This was
  proven.
- A D1 database holds at most 10 GB and runs one query at a time.
- D1 enforces composite foreign keys. This was proven.

The input materials recommend to begin with one pilot tenant in a
database of its own, to build every tenant key and check from the first
day all the same, and to decide between a database per tenant and "cells"
before the service is opened to many tenants. This decision departs from
the first part of that recommendation, and the
[page of departures](../project/departures.md) says so.

## Decision

1. **The first releases use one D1 database for all tenants.**
2. **Isolation is structural, in layers**, and does not rest on every
   developer remembering it. The layers are described in
   [Tenancy](../design/tenancy.md): a scope type without which no data can
   be read; tenant keys in every primary key, foreign key and index; one
   catalogue of statements that all bind the tenant first; and tests that
   attack the boundary with two tenants.
3. **The directory and the tenant data are two planes.** The directory
   (tenants, users, memberships) says who may enter which tenant. The data
   plane holds what belongs to a tenant. No foreign key and no statement
   crosses from one plane to the other. Each table of a migration declares
   its plane, and a test holds the schema to it.
4. **The path to more databases is kept open and is not built yet.** A
   *cell* is one declared database that holds the data plane of a group of
   tenants. The directory would record the cell of each tenant, and the
   scope would select the binding. A dedicated database for one customer
   is a cell with one tenant.

**A second cell is designed when one of these becomes true:** the database
reaches half of its size limit; a customer contract requires separate
storage; or write contention shows in measurements.

## The owner's acceptance, and its limit

The project owner accepted the remaining risk of this decision on
2026-12-29, **for the milestones before the pilot**.

The architect holds that acceptance to one sentence, and the
[roadmap](../project/roadmap.md) proposes it for the milestones
concerned: **the shared database holds no real customer data until the
placement has been decided again.** Milestones 0.1.0 to 0.3.0 run on a
developer's machine. The hosted environment of milestone 0.4.0 is
proposed to hold fictional data only. Real data is first stored for the
pilot, and the roadmap lists the evidence for the new decision in
milestone 0.5.0.

What was accepted, said as a risk:

| | |
|---|---|
| The risk | A defect lets a person of one tenant read or change records of another. |
| How likely | Low for what exists. A statement can come only from the catalogue, and the controls of the catalogue were seen to refuse eight planted defects of this kind ([validation record](../design/validation.md), Run 4). Not known for what does not exist yet: statements that change something, object storage, queues and background jobs. |
| What it would cost | Nothing while the data is fictional. With real data: a breach of confidentiality between customers, which is the worst failure this product can have. |
| How it would be noticed | Before a release, by the tests and the gates. In operation, by nothing yet: a log record names no tenant. A way to notice it in operation is part of the evidence for the next decision. |
| What remains | A defect that both the reading of the statements and the tests with two tenants miss. And the layers that are designed and not built, until each is built with its tests. |

Of the layers of [Tenancy](../design/tenancy.md), four are built, for
reading through a request: the scope type, the schema, the statement
catalogue and the adversarial tests. The fourth layer, everything that is
not the database, is designed and not built, because 0.1.0 has no object
storage, no queue and no background job.

## Consequences

- One database to migrate, back up and observe. A new tenant is a row,
  not a deployment.
- A defective statement could, in principle, read across tenants. The
  layers above exist to make that defect impossible to write unnoticed:
  such a statement has no place to come from but the catalogue, and the
  catalogue's tests run every statement against two tenants.
- Tenants share one database's capacity. A heavy tenant can slow the
  others. Milestone 0.2.0 limits what one import may bring. Quotas per
  tenant are an open decision
  ([DEC-09](../requirements/open-decisions.md)) and are needed before a
  second tenant with real data shares a database.
- Restoring or deleting one tenant is an export and a keyed delete, not a
  database operation: the platform restores a database only as a whole,
  to an earlier state of all its tenants. The procedure must be rehearsed
  before a pilot.
- The platform's own history of a database keeps a deleted record
  restorable for up to 30 days on the paid plan, and its documentation
  names no way to remove a record from that history. What a customer is
  told about it is part of [DEC-07](../requirements/open-decisions.md).
- Moving a tenant between databases is not proven. It is rehearsed
  before the placement is decided again, and so before a second cell is
  needed.

## Alternatives considered

- **One database per tenant from the start.** The strongest physical
  separation, and the simplest deletion. But a new tenant would need a new
  binding and therefore a deployment, every migration would run once per
  tenant, and the directory would still be shared. It is the right answer
  for some customers and remains reachable as a cell of one.
- **A Durable Object with SQLite storage per tenant.** Objects are created
  at run time by name, which removes the deployment problem. The
  programming model, the tooling and the backup story differ from D1, and
  the pattern is not proven with the Rust runtime. It is the first
  candidate to examine when cells are designed.
- **Separate Workers per tenant.** It multiplies deployments and solves a
  problem nobody has yet.

## Corrections

- **2026-12-29.** The context had said that the input materials recommend
  to begin with one database. They recommend one pilot tenant in a
  database of its own; the sentence was corrected. The consequences had
  promised quotas for milestone 0.2.0, which the roadmap does not
  contain; they now say what 0.2.0 limits and where quotas are decided.
  Two facts of the platform's point-in-time recovery, read in its
  documentation on this date, were added to the consequences. The owner's
  acceptance and its limit have a section of their own. The decision,
  points 1 to 4, is unchanged.
