# ADR 0006: Tenant data is placed in one shared database with structural tenant keys

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect. The remaining risk is the project owner's to
accept ([DEC-03](../requirements/open-decisions.md)).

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

The input materials recommend to begin with one database, to build every
tenant key and check from the first day, and to decide between a database
per tenant and "cells" before the service is opened to many tenants.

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

## Consequences

- One database to migrate, back up and observe. A new tenant is a row,
  not a deployment.
- A defective statement could, in principle, read across tenants. The
  layers above exist to make that defect impossible to write unnoticed:
  such a statement has no place to come from but the catalogue, and the
  catalogue's tests run every statement against two tenants.
- Tenants share one database's capacity. A heavy tenant can slow the
  others. Quotas arrive with ingestion (milestone 0.2.0).
- Restoring or deleting one tenant is an export and a keyed delete, not a
  database operation. The procedure must be rehearsed before a pilot.
- Moving a tenant between databases is not proven. It is validated before
  a second cell is needed.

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
