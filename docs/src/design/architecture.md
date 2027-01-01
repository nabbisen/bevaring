# Architecture

Bevaring is a **modular monolith**: one deployable Worker, built from a
small Cargo workspace whose crates have one responsibility each and one
allowed direction of dependency. It is offered as a hosted service.

The decisions behind this page are recorded as
[architecture decision records](../adr/index.md). What was proven by
running it is in the [validation record](./validation.md).

## System context

```text
 people (browser)                    external providers
      │  HTTPS                        │  webhooks / APIs      ▲ approved
      ▼                               ▼                       │ actions
┌──────────────────────────────────────────────────────────────────────┐
│ Cloudflare edge: TLS, rate limits, managed rules                     │
├──────────────────────────────────────────────────────────────────────┤
│ Bevaring Worker (one WebAssembly module)                             │
│                                                                      │
│   gateway ──► backend ──► core                                       │
│      │           ▲                                                   │
│      ├──► ui ────┼──────► core, i18n                                 │
│      │           │ implements ports                                  │
│      └──► platform-cloudflare                                        │
└───────┬───────────────┬───────────────────┬──────────────────────────┘
        ▼               ▼                   ▼
   D1 (records)    R2 (raw payloads)    Queues (ingestion, dispatch)
```

One Worker handles browser requests, queue messages and scheduled work.
A second Worker is introduced only when independent deployment, scaling or
a trust boundary requires it; the adapters are already a separate crate so
that this is a packaging change.

## Crates and their rules

| Crate | Responsibility | May depend on |
|---|---|---|
| `bevaring-core` | The domain: identifiers, time, tenancy and permission types, evidence, the signal rules, the state machines of assessment, recommendation and action. Pure functions and values. | Small, platform-neutral libraries only |
| `bevaring-backend` | Application use cases and the **ports** they need from the outside world. Today: the directory, the account store and the evidence store. Later: object store and queue. | `core` |
| `bevaring-i18n` | The typed message catalogue for Japanese and English, and locale negotiation. | nothing |
| `bevaring-ui` | Server-rendered views: functions from a page model and a locale to an HTML document. The only crate that knows Leptos. | `core`, `i18n` |
| `bevaring-platform-cloudflare` | The SQL statement catalogue, and the adapters that implement the ports: on D1 today, on R2 and Queues later. | `backend`, `core`, `worker` |
| `bevaring-gateway` | The Worker entry point: routing, authentication, tenant resolution, authorization, request validation, security headers, error mapping, and the composition of everything above. | all of the above, `worker` |

The rules are checked by a gate on every change, not left to review:

1. `core`, `i18n` and `backend` do no input or output. Each may use only
   the external libraries that the gate lists for it: today `thiserror`,
   `time` and `uuid` in `core`, `thiserror` in `backend`, and none in
   `i18n`. A library that enters them is a decision.
2. `backend` depends on `core` only. It reaches the outside world through
   its ports.
3. Only `ui` depends on Leptos. Only `gateway` depends on an HTTP library.
   Only `platform-cloudflare` and `gateway` depend on `worker`.
4. SQL text exists only in the statement catalogue of
   `platform-cloudflare`.
5. Dependencies point inward: `gateway` → `backend` → `core`. Nothing in
   `core` or `backend` names an outer crate.

One more rule is kept by design and review: `core` has no asynchronous
code. Its functions take everything they need as values, including the
current time, and return values.

A crate is added when a real dependency or ownership boundary appears. A
`shared` crate for types shared with client-side code, and one crate per
connector, are expected later and do not exist yet
([ADR 0009](../adr/0009-workspace-layout.md)).

## A page request

```text
browser ── GET /t/{tenant}/accounts/{id}?lang=ja ──► gateway
  1. locale: query parameter, then cookie, then Accept-Language, then English
  2. method: GET and HEAD continue here, POST takes the two steps below,
     and anything else ends here
  3. authenticate: resolve the principal (who is asking), or refuse;
     only the address of sign-in is answered before, to the holder of the key
  4. route: parse the path into a typed route; unknown paths end here
  5. authorize: principal + tenant selector ──► TenantScope, or refuse
  6. use case (backend): needs a TenantScope and a permission
       └─ ports ──► platform-cloudflare ──► D1 (a data statement is keyed by tenant)
       └─ core: evaluate the signal rules on the loaded evidence
  7. page model ──► ui ──► HTML document (escaped, localized)
  8. response: status, security headers, no-store
```

The order is deliberate. The language is decided first, so that every
refusal is in the reader's language. Authentication comes before the
route, so that a request without a signed-in person is answered the same
for every address and cannot find out which addresses exist. The
[security design](./security.md#the-request-pipeline) lists what each
step guarantees.

**Every answer comes from this pipeline.** The entry point of the Worker
takes a request as the runtime holds it and converts it itself. A request
that cannot be read, and every request of a Worker whose configuration is
not usable, is therefore answered by the same code as a page: with the
security headers and a log record, and never by the framework.

Three properties of this flow are structural:

- **The tenant in the URL is a selector, never a proof.** Step 5 turns it
  into a `TenantScope` only when the principal has an active membership in
  that tenant. Without a `TenantScope` no repository can be called, because
  every port requires one. See [Tenancy](./tenancy.md).
- **Authorization happens before data access and again inside the use
  case.** The gateway refuses early; the use case requires the permission
  it needs, so a new route cannot forget it.
- **The interface is HTML from the server.** There is no client-side
  application. Pages work without script ([ADR 0004](../adr/0004-server-rendered-html.md)).

## A state-changing request

State changes arrive as HTML form posts. One is built: sign-in by the form
of the page that the sign-in link opens. It starts a session. Signing out
comes next.

A `POST` is decided in two steps, and a body is read only after the first
has admitted it:

```text
browser ── POST /auth/development ──► gateway
  from the head, before anything of the body is read:
    1. method: GET, HEAD or POST
    2. origin: the browser does not say that the request comes from another
       one (no Sec-Fetch-Site, or exactly "same-origin")
    3. body: named as a form, and its stated length is not above 16 KiB
  from the body, counted while it is read and refused above 16 KiB:
    4. form: read strictly; what it cannot read is refused, not repaired
    5. who: the holder of the key, at the address of sign-in; otherwise the
       person of the session, or refuse
    6. fields: the key and nothing else. No other address takes a form yet:
       405 for a page, 404 for no page
    7. change: one atomic batch with its audit events. It starts a session
       and ends the one the browser came with
    8. answer: 303 to the start page, with the cookie of the new session
```

Each step gives the next a value that only it can make, so that no request
is answered, and no body read, without the steps before. The function that
answers `GET` and `HEAD` is bound to the ports that read and has no way to
change anything.

The changes of a signed-in person follow one pattern, from signing out on:

1. The form carries an anti-forgery token bound to the session.
2. The gateway validates every field and builds a typed command.
3. The use case checks the permission, applies the domain transition in
   `core`, and writes the new records **and the audit event in one atomic
   batch**. A change without its audit event cannot be committed.
4. The response is `303 See Other` to the page that shows the result, so
   that a reload never repeats the change.
5. A command that causes an external side effect carries an idempotency
   key.

## Ingestion

Ingestion is asynchronous. It is planned for milestone 0.2.0:

```text
import or webhook ──► gateway: verify, bound, classify
   └─► raw payload ──► R2 (checksum, tenant-keyed, retention class)
   └─► receipt + job record ──► D1
   └─► message {tenant, job, payload reference} ──► queue
queue ──► consumer (same Worker)
   1. re-establish the tenant context from the directory, not from the message alone
   2. deduplicate by the provider's identifier or a documented key
   3. normalize into touchpoints, tickets, usage observations
   4. associate with an account: deterministic keys first; unresolved stays unresolved
   5. advance the cursor only after the records are durable
   6. on failure: classify, retry within bounds, then dead-letter
```

Queues deliver at least once. Every step is idempotent by construction: a
repeated message finds its deduplication key and changes nothing.

## The database adapter

The adapter is built so that as little as possible exists only inside the
Worker, where it is hardest to test.

```text
use case ──► port (trait; of the data plane, takes a TenantScope)
                │ implemented by
                ▼
            SqlStore<D>                    one implementation of the ports
                │ builds a Query or a Change from the catalogue
                │ converts rows, and the outcome, into values of the domain
                ▼
            Database (trait: run a Query, return rows)
              ├─ D1       in the Worker: binds parameters, calls D1
              └─ SQLite   in native tests: the same statements, the same rows
            ChangeDatabase (trait: apply a Change as one atomic unit)
              ├─ D1       in the Worker: one call of D1's batch
              └─ SQLite   in native tests: the same statements in one transaction
```

- A **statement** is a named constant in the catalogue, and only reads. A
  **query** is a statement with its parameters, and can be built only by the
  catalogue's own functions. A function for the data plane takes a
  `TenantScope` and binds the tenant as the first parameter, in one place.
- A **change** is what writes: the steps of one atomic batch, each with its
  audit event, and the outcome ([Tenancy](./tenancy.md), layer 3). It is
  another type than a query, and a `Database` cannot run it. The port that
  asks for one, `DirectoryChanges`, is another trait than those that read,
  so that code bound to the reading ones has no way to change anything.
- Rows are read **by column name** into strict row types. A statement
  whose columns and row type disagree fails its test, not in production.
- A conversion error names the column, never the value.
- The two `Database` implementations are a few lines each. Everything
  else is shared, and is tested natively against the real migrations.

## Data stores

| Store | Holds | Notes |
|---|---|---|
| D1 | The tenant directory and all structured tenant records | One database for the first releases; see [ADR 0006](../adr/0006-tenant-data-placement.md). SQLite semantics; one query at a time per database; atomic batches, no interactive transactions. |
| R2 | Raw payloads and attachments | A key prefix is a naming convention, not an authorization boundary. Every access is checked on the server. |
| Queues | Ingestion and, later, action dispatch | At least once; bounded retries; a dead-letter queue. |
| Workers Static Assets | The stylesheet and other static files, from `public/` | Served without running the Worker's code. A path that is no static file reaches the Worker, which answers "not found". |

No cache store is used in the first releases. When one is added, its keys
carry the tenant, like everything else ([SEC-TEN-05](../requirements/security.md)).

## Configuration and environments

- The checked-in Wrangler configuration describes the **local** environment
  only, until the first hosted environment is introduced in milestone
  0.4.0. Staging and production then get their own resources, domains and
  secrets, and nothing is inherited between them.
- Configuration is read once per request into a typed value and validated.
  A missing binding or variable is an error with a clear message, never a
  silent default.
- The environment has a name: `local`, `staging` or `production`.
  Continuous integration runs the `local` environment. Behaviour that
  exists for development only is refused unless the environment is
  `local`, the request arrives on a loopback host, **and** the request
  presents the key that was made for that run of the server. All three
  must hold ([ADR 0007](../adr/0007-authentication-by-openid-connect.md)).
  A configuration that asks for development behaviour in another
  environment is an error, and the Worker then refuses every request.
- The user and the key of development sign-in are in no configuration
  file. The tool that starts the local server hands them to the runtime
  for that one run.
- Secrets live in the platform's secret store. The repository contains
  none, and no committed configuration value is a secret.

## Errors

Every layer has typed errors. The gateway maps them to a status code and a
localized page, and never shows an internal detail:

| Situation | Status | The person sees |
|---|---|---|
| Not signed in | 403 | That sign-in is required. The answer is the same for every address. When sign-in exists (0.4.0), this becomes a redirect to it. |
| A method other than `GET`, `HEAD` or `POST` | 405 | That the method is not allowed; the header `Allow` names the three that are |
| A `POST` of a signed-in person to a page, which takes no form | 405 | The same, with `Allow: GET, HEAD` |
| A request that cannot be read, a body that cannot be read, or a form that the reader refuses | 400 | That the request could not be understood |
| A `POST` that a browser says comes from another origin | 403 | The same |
| A body of a `POST` that is not named as a form | 415 | The same |
| A body of a `POST` above 16 KiB, by its stated length or by count | 413 | The same |
| Unknown route, unknown tenant, or a record outside one's tenant or account scope | 404 | "Not found". The cases are indistinguishable on purpose. |
| A member's role lacks the permission | 403 | Which permission is missing, in plain words |
| Invalid input (from 0.2.0) | 422 | The form again, with the error next to its field |
| A dependency failed | 503 | That the service is unavailable, with a reference |
| A change whose outcome is not known, because the database did not answer it | 503 | The same. No cookie is set |
| A defect, or an unusable configuration | 500 | An apology, with a reference |

The reference is the correlation identifier of the request. It is in the
log entry and on the error page, and it is the only thing a person needs to
quote.

Request handling does not panic on input. A panic ends the isolate and with
it every request in flight, so `unwrap`, `expect`, `panic!` and unchecked
indexing are compile errors outside tests
([ADR 0012](../adr/0012-quality-gates-as-code.md)).

## Observability

Logs are structured, one JSON object per event, with the correlation
identifier, the route pattern (not the concrete path), the outcome and the
duration. They never contain customer content, credentials, or free text
from a request. Metrics, traces and alerts are added with the first hosted
environment ([OPS-02](../requirements/quality.md)).

## Portability

`core`, `backend`, `i18n` and `ui` are plain Rust. They compile and are
tested on the developer's machine without the Workers runtime. Everything
that is specific to Cloudflare is in two crates. This keeps the domain
testable and keeps other hosting options possible, without promising a
portability that nobody has tested.

**Bevaring runs on one platform, and that is a decision with a price.**
Self-hosting is not offered ([NG-12](../product/goals.md)), and whether
that stays so is an open decision of the project owner
([DEC-20](../requirements/open-decisions.md)).

What the one platform costs:

- **Where data is stored is the platform's to offer.** The database has
  no location restricted to Japan
  ([DEC-04](../requirements/open-decisions.md)). A customer who requires
  that, or operation on their own systems, cannot be served by a setting.
- **One supplier.** Its outage is ours. Its limits, its prices and the
  pace of its tools are not ours to decide.
- **Leaving gets dearer with every platform service that is used**:
  queues and object storage from milestone 0.2.0 on.
- **Nobody can run this public repository in production without an
  account at that supplier.** Local development needs none.

What keeps the decision open:

- The platform is reached through the ports of `backend`, and only two
  crates may depend on the platform's library; a gate holds that
  ([ADR 0009](../adr/0009-workspace-layout.md)). A new platform service
  therefore enters behind a port, like the database did.
- The request pipeline is written against plain HTTP types. Another host
  would need adapters for the ports and an entry point that calls the
  same pipeline.
- The data is in SQLite's format and its dialect.

What is not proven: no second platform has been built or tried. Until one
is, "possible" is a judgment about the structure, and not a tested fact.

## What is deliberately absent

- No client-side application, no hydration, no WebAssembly in the browser.
- No plugin system, no event framework, no rule language. The first rule is
  a function.
- No search index, no cache, no workflow engine.
- No AI.

Each returns only with a requirement that needs it and an RFC that designs
it.
