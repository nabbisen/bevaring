# Tenancy

A **tenant** is one customer organization of Bevaring. Tenant isolation is
the first invariant of the system ([SEC-TEN](../requirements/security.md)).
This page describes how it is made structural, so that it does not depend
on every developer remembering it on every line.

**What is built.** Version 0.1.0 reads a tenant's data through requests
and does nothing else with it: no statement changes anything, and there
is no object storage, no queue and no background job. Layers 1, 2, 3 and
5 are built for exactly that. Each layer says below what is still
designed and not built.

## The model

- A **user** is a person's identity in Bevaring. It is global: one person
  may belong to more than one tenant.
- A **membership** joins a user to a tenant. It carries the role, the
  account scope and the state. All access to a tenant goes through an
  active membership.
- Everything else — accounts, evidence, signals, actions, audit events —
  belongs to exactly one tenant.

The tenant directory (tenants, users, memberships) is the **control
plane**. The records of a tenant are the **data plane**. The two are
separate in the code from the first day, although they share one database
for now ([ADR 0006](../adr/0006-tenant-data-placement.md)).

## Layer 1 — the type system

A tenant's data can be reached only with a `TenantScope`.

```text
request ──► Principal            who is asking (from authentication)
        ──► tenant selector      which tenant the URL names (untrusted)

Principal::scope_for(selector) ──► TenantScope   only for an active membership
                               ──► refusal       otherwise

TenantScope { tenant, user, role, account scope }
   ├─ require(permission)        the use case states what it needs
   └─ passed to every port       a repository cannot be called without one
```

- `TenantScope` has no public constructor. The only way to obtain one is
  to ask a `Principal` for the scope of a tenant in which it has an active
  membership.
- Every port of the data plane takes a `&TenantScope`. A use case cannot
  pass a tenant identifier it read from a request, because no port accepts
  a bare identifier.
- **Not built yet.** A background job has no principal. It will obtain
  a `TenantScope` for a service identity from the directory, by the
  tenant recorded in trusted job metadata, and with the permissions of
  that service identity only
  ([SEC-AUTHZ-03](../requirements/security.md)). It arrives with the
  first job, in milestone 0.2.0.

## Layer 2 — the schema

Every table of the data plane follows these rules. Tests apply the
migration files to a database and hold its schema to rules 1 to 4; rule 5
is held by a test of the statement catalogue.

1. The first column of the primary key is `tenant_id`.
2. Every foreign key between two tenant tables is **composite** and
   includes `tenant_id`. A row cannot reference a row of another tenant;
   the database refuses it. This was observed on D1
   ([validation record](./validation.md), claim 7).
3. Every unique constraint and every index starts with `tenant_id`.
4. Tables are `STRICT`, so a column keeps its declared type.
5. A data-plane statement never joins a directory table, and a directory
   statement never joins a data-plane table. The two planes may be moved
   apart without rewriting a query.

## Layer 3 — the statement catalogue

All SQL lives in one catalogue of named statements in
`bevaring-platform-cloudflare`. Nothing else in the workspace contains
SQL, and one file, the D1 binder of that crate, reaches the database: it
asks the environment for it by its name and hands it to nobody. The
`policy` gate holds that no other product file mentions a way to the
database, and searches every file but the catalogue for SQL text, in any
case of the letters and over several lines. That search is a net and not
a proof ([what is not proven yet](./testing.md#what-is-not-proven-yet)).

- Every data-plane statement binds the tenant as parameter `?1` and
  restricts every table it touches by it.
- A test reads every statement of the catalogue with a **grammar**: the
  one form that the statements have, a `SELECT` of named columns from
  tables joined by `JOIN … ON`, a `WHERE`, and at most an order and a
  limit. A text that is not a sentence of the grammar is refused,
  whatever it holds. Three rules follow, for the key of a statement,
  which is `tenant_id` in the data plane and `user_id` in the directory:
  - every table and column is one of the schema, a result has the name
    of its column, and no alias is declared twice;
  - the first test of `WHERE` is the key of the first table equal to
    `?1`;
  - the first test of every `ON` ties the joined table to the first
    table, by a column of the same name on both sides that ends in
    `_id`. In the data plane that column is the tenant.
- A test has one operator, and `OR` stands only inside parentheses, so
  nothing widens the key or a tie. That is an argument about how SQLite
  reads such a sentence, not a proof; the tests with two tenants, below,
  stay. For the directory the reader holds less: the rows are those of
  the user and what is tied to them, and a person reads whether the user
  may see all of that.
- The same statements run in two places: on D1 inside the Worker, and on
  SQLite in native tests, against the same migration files. The native
  tests fill **two tenants**, which share identifiers on purpose, and
  prove for every statement that the result for one tenant is the same
  with and without the records of the other.
- A new statement without its probe against two tenants fails a test:
  the probes are compared with the list of all statements.
- **Not built yet.** A statement that changes something. Every statement
  of 0.1.0 reads. The first one that writes arrives in milestone 0.2.0,
  with the proof that a change for one tenant never changes a record of
  another.

The controls of this layer and of layer 2 were seen to refuse eight
planted defects, one at a time
([validation record](./validation.md), Run 4).

## Layer 4 — everything that is not the database

This layer is a design. Of its surfaces only the log exists in 0.1.0.
Where the objects and the messages of a tenant are placed, in a store and
a queue that all tenants share or in several, is not decided by any
record yet. The RFC that brings the first of them decides it, with a
decision record.

| Surface | Rule | State |
|---|---|---|
| Object storage | Keys start with the tenant, as a convention. The server derives the key from the `TenantScope`; a key from a request is never used. A prefix is not an authorization boundary. | Not built; milestone 0.2.0 |
| Queue messages | The envelope carries the tenant. The consumer re-establishes the scope from the directory and refuses a message whose tenant is unknown or inactive. | Not built; milestone 0.2.0 |
| Caches | Keys will carry the tenant. | Not used |
| Logs and metrics | The tenant identifier appears only where it is safe; content never does. | Built for the log: a record holds no content of a request, and no tenant identifier either. There are no metrics yet. |
| Exports and signed URLs | Produced only by a use case that holds a `TenantScope`; short-lived. | Not built; milestone 0.5.0 |
| AI retrieval | Retrieval will run through the same ports, and so through the same scope. | Not used |

## Layer 5 — adversarial tests

Isolation has tests of its own, beyond the ordinary tests of each role
([SEC-TEN-09](../requirements/security.md)):

- **Statement level** — the two-tenant tests of the catalogue, above.
- **Use-case level** — a principal of tenant A asks for a record of tenant
  B by its identifier and receives "not found", indistinguishable from a
  record that does not exist.
- **Request level** — the end-to-end suite repeats this through HTTP,
  for the identifiers in a path. Form bodies, pagination cursors, object
  keys and job metadata follow with the features that bring them.

A cross-tenant result in any of them blocks a release.

## Addresses

A tenant is addressed by a short, stable **slug** in the path:
`/t/{tenant}/…`. The slug is a public selector; knowing it grants nothing.
A request for a tenant the principal has no membership in, and a request
for a tenant that does not exist, receive the same "not found": the same
status, the same headers and the same page. The page repeats one thing
of the request, the address it named, in the links that change the
language. Nothing on it depends on whether the tenant exists.

Tenant-specific host names may be added later for customers that want
them. The path form stays valid.

## Account scope inside a tenant

Tenant isolation separates organizations. Inside one organization, the
**account scope** of a membership separates what a person sees:

| Account scope | Sees |
|---|---|
| `all` | Every account of the tenant |
| `assigned` | The accounts the person owns, and later the accounts shared with them |

The scope is part of the `TenantScope` and is applied in the same
statements as the tenant key, so a list and a detail view cannot disagree.

## Operators of the platform

The people who run the hosted service are not members of customer tenants
and have no routine access to tenant content. Exceptional support access
is time-bound, recorded with a reason, visible to the tenant where agreed,
and ends by itself ([SEC-AUTHZ-06](../requirements/security.md)). It is
designed with the first hosted environment.
