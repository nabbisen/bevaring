# Security design

This page describes how Bevaring meets its
[security and privacy requirements](../requirements/security.md): what is
built, what is designed and not built yet, and where each control lives.
Tenant isolation has a page of its own: [Tenancy](./tenancy.md).

Bevaring 0.1.0 is a foundation that runs on a developer's machine with
fictional data. **It has no real sign-in and must not hold real customer
data.** The controls below that are marked "built" exist and are tested
now; the others say which milestone brings them.

## What is protected, and from whom

**Assets:** the evidence of each tenant; the memberships that say who may
see it; later, the credentials of connected systems and the audit record.

| Who | What they might try | What stops it |
|---|---|---|
| Somebody without an account | Read any page; learn which tenants or pages exist | Nothing is served without a signed-in person, and the refusal is the same for every address |
| A member of tenant A | Read tenant B by changing an address or an identifier | A tenant scope exists only for an active membership; every statement is keyed by the tenant; the refusal is the same "not found" as for something that does not exist |
| A member with a narrow account scope | Read an account that is not theirs | The account scope is applied in the same statements as the tenant key |
| A member whose role lacks a permission | Open a page of that permission | The use case requires the permission; the refusal names what is missing |
| A web page on another site, open in the developer's browser | Read the local demonstration through that browser, or make it act | Development sign-in needs a key that only the developer's browser holds, in a cookie the browser does not send with a request another site makes by itself; there is no state-changing request yet. See [The local development server](#the-local-development-server) |
| Another program on the developer's machine | Read the local demonstration | Not defended, and said so: see [the limits of the local server](#what-the-key-does-not-do) |
| Text from a source system | Inject markup or script into a page | The renderer escapes text and attributes; the content security policy allows no script |
| A dependency | Bring in a vulnerability, a licence problem, or code from an unknown place | Lock files, pinned versions, the `deny` gate, checked registry sources |
| A contributor, by mistake | Commit a secret or a private path to this public repository | The `policy` gate scans every file that would be committed |

## The request pipeline

Every request passes the same steps in the same order. The order is part
of the design: each step may use only what the steps before it have
established.

| Step | What it guarantees | Refusal |
|---|---|---|
| 1. Language | The language of the response is known before anything can fail, so that every refusal is in the reader's language | never refuses |
| 2. Method | Only `GET` and `HEAD` reach the next step | 405, with the header `Allow: GET, HEAD` |
| 3. Authentication | A signed-in person exists | 403 "Sign-in required", identical for every address |
| 4. Route | The address is the one canonical address of a page | 404 |
| 5. Authorization | The person has an active membership in the tenant the address names; the result is a tenant scope | 404, the same as for a tenant that does not exist |
| 6. Use case | The role holds the permission; the data is read through the scope | 403 naming the permission; 404 for a record outside the scope; 503 when the database fails |
| 7. Rendering | The page is escaped, localized HTML | — |
| 8. Response | The security headers are on every response, also on every refusal | — |

Authentication comes before the route on purpose: a request without a
signed-in person is answered identically for every address, and so cannot
find out which addresses exist. One address is answered before anybody is
signed in: the address of sign-in itself. It is answered only to a request
that presents the key, and refused like every other address otherwise.

Two kinds of request never reach step 1, and are answered by the same
code with the same headers and a log record:

- **A request that cannot be read** — an address or a header field that
  is not what HTTP allows — gets 400. Nothing of it is used except its
  method.
- **Every request of a Worker whose configuration is not usable** gets
  500, with the reason in the log and not on the page.

## Authentication

Decided in [ADR 0007](../adr/0007-authentication-by-openid-connect.md).

- **Built:** development sign-in, for the local environment only. The
  tool that starts the local server chooses a demonstration user and
  makes a key for that one run; opening the link it prints signs the
  browser in. A request is signed in only when all of these hold:

  1. the environment is `local`;
  2. development sign-in is configured, with a user and a key;
  3. the request was sent to a loopback host; and
  4. the request presents the key, in the cookie that sign-in set.

  [The local development server](#the-local-development-server) says what
  this protects against and what it does not.
- **Built:** a configuration that could sign somebody in by mistake is
  refused as a whole. A development user or key in any other environment,
  a user without a key, a key without a user, a key that is too short:
  each makes the Worker answer every request with 500.
- **Built:** the user of development sign-in is looked up in the
  directory on every request. A user who is not active there is not
  signed in; the page says so to the holder of the key and to nobody
  else.
- **Milestone 0.2.0:** sessions on the server, begun by development
  sign-in, with the first request that changes something.
- **Milestone 0.4.0:** sign-in through OpenID Connect, which then begins
  a session everywhere but on a developer's machine, and the session
  cookie in its hosted form (`Secure`, the `__Host-` prefix).

## Authorization

- **Built.** A `Principal` (who is asking, with their memberships) comes
  from the directory, in one place of the code. A `TenantScope` can be
  obtained only from a principal, for a tenant in which it has an active
  membership. Every port of the data plane takes a scope, so tenant data
  cannot be read without one.
- **Built.** The compiler keeps other code from building either value,
  because their fields are private. The `policy` gate keeps the rest: the
  fields stay private, neither type gains a second constructor or derives
  one, and the constructor of a principal is named in exactly one place
  of the product code, whatever the spelling of the call.
- **Built.** A use case requires a **permission**, never a role. Roles are
  named sets of permissions; see the
  [domain model](./domain-model.md#organization).
- **Built.** An organization administrator has no access to customer
  content by default: administrative authority is not content access.
- **Two kinds of refusal, on purpose.** Somebody who is not a member of a
  tenant learns nothing about it: 404, identical to a tenant that does not
  exist. A member whose role lacks a permission is told so: 403, with the
  name of the missing permission, because that person may know the tenant
  exists and needs to know whom to ask.

## Output

- **Built.** Pages are produced by a renderer that escapes text and
  attribute values. There is no way in the `ui` crate to emit unescaped
  markup, and the page tests fail on any script, inline style or comment
  in a document.
- **Built.** These headers are on every response of the Worker:

| Header | Value | Purpose |
|---|---|---|
| `Content-Security-Policy` | `default-src 'none'; style-src 'self'; img-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'` | Nothing loads or runs except the site's own stylesheet and images. No script at all. |
| `Cache-Control` | `no-store` | A page with tenant data is never kept by a cache |
| `X-Content-Type-Options` | `nosniff` | The declared content type is final |
| `X-Frame-Options` | `DENY` | The page cannot be framed, also in browsers that ignore `frame-ancestors` |
| `Referrer-Policy` | `no-referrer` | An address, which contains a tenant slug, is never sent to another site |
| `Cross-Origin-Opener-Policy`, `Cross-Origin-Resource-Policy` | `same-origin` | Other origins cannot hold a reference to the page or load it |
| `Permissions-Policy` | every listed feature disabled | The page uses no device feature |
| `X-Robots-Tag` | `noindex, nofollow` | The application is not for search engines |
| `Vary` | `Accept-Language, Cookie` | The response depends on both |
| `Strict-Transport-Security` | `max-age=31536000` | Outside the local environment only, where the site is served over TLS |

Static files are served by the platform without running the Worker. Their
headers are in `public/_headers`.

## Input

- **Built.** There is no state-changing request. `POST` and every other
  method are refused before anything is read.
- **Built.** A path is parsed into a typed route. A page has exactly one
  address; a trailing slash, another letter case or an extra segment is
  not that page. Identifiers must be canonical UUIDs; slugs must be valid
  slugs.
- **Built.** Two query parameters are read. `lang` is accepted only when
  it names a supported language. `key` is read at the address of
  development sign-in and nowhere else: the key in the address of a page
  signs nobody in.
- **Built.** Two cookies exist, both `HttpOnly` and `SameSite=Lax`:

| Cookie | Holds | Where |
|---|---|---|
| `bevaring_locale` | A language tag | Every environment; `Secure` outside the local one |
| `bevaring_dev_key_PORT` | The key of development sign-in for the local server on that port | The local environment only; it lasts as long as the browser session, and is worth nothing once the server stops |

- **Built.** A header that is not text, or a cookie of another
  application on the same host, never costs a request its own values:
  cookies are read as bytes, one by one.
- **Milestone 0.2.0, before the first form:** anti-forgery tokens bound
  to the session, limits on size and content type, and typed validation
  with errors shown next to their fields.

## Errors and logs

- **Built.** A person never sees an internal detail. An error page shows
  a **reference**; the log entry of that request carries the same
  reference and the detail.
- **Built.** The Worker writes one structured record per request: the
  reference, the method, the **pattern** of the route (never the concrete
  address), the status, an outcome label and the duration. A record
  contains no tenant, no identifier, no name, no query and no text from
  the request. The end-to-end gate reads the real log and fails if one
  does, or if the key of development sign-in appears anywhere in the
  output of the server.
- **Milestone 0.2.0:** audit events, written in the same atomic batch as
  the change they describe ([SEC-AUD](../requirements/security.md)).

## Configuration and secrets

- **Built.** Configuration is read into a typed value and validated on
  every request. An unknown environment name, a missing database binding
  or a malformed value is an error with status 500 and a logged reason,
  never a silent default. Without a known environment the response is as
  strict as a hosted one.
- **Built.** The repository contains no secret, and the checked-in
  Wrangler configuration describes the local environment only. It names
  no development user and no key: both are handed to the runtime for one
  run, in a file that only the developer can read and that is removed
  when the server stops. Files that hold secrets by convention are
  ignored by Git and refused by the `policy` gate.
- **Built.** A value of the configuration is never printed. The types
  that hold the key show their kind and not their content, also in a
  debug dump.
- **Built.** What is built is checked like what is committed. A compiler
  writes the paths of its sources into a module, and with them the home
  directory of whoever built it. A release build trims those paths, and
  the `wasm` gate fails when the built module names the home directory
  or the working copy of the machine that built it.
- **Milestone 0.4.0:** hosted environments with their own resources and
  secrets, with nothing inherited between them.

## The local development server

The demonstration runs on the developer's own machine and holds fictional,
generated data. No real data belongs in a local database. The tools bind
the server to the loopback address only.

### Sign-in by a key

`python3 -B tools/dev.py serve` makes a random key for that one run and
prints a link that carries it. Opening the link answers with a redirect
to the start page and a cookie that holds the key. From then on that
browser is signed in as the chosen demonstration user, until the server
stops.

The key is the control, and the host name is not. Two facts, both
observed in a run and recorded in the
[validation record](./validation.md#run-3--the-security-review-2026-12-29),
make every check of an address worthless on its own:

- A page of any website that is open in the developer's browser can send
  requests to a server on the loopback address.
- Under the local runtime, a request can name the address and the host
  that the Worker is to see, in a header of its own.

### What the key does

| A request from | Carries the cookie? | Result |
|---|---|---|
| A page on another site, by itself: a script, an image, a frame, a form | No. The cookie is `SameSite=Lax`. | 403, the same for every address |
| A site that makes its own name point to the loopback address | No. The browser holds no cookie for that name. | 403; a loopback host is required as well |
| The developer, led to an address of the local server by a link or a redirect on another site | Yes | The page is shown to the developer. The other site cannot read it: a browser keeps the documents of different origins apart, and the response headers forbid framing and loading from another origin. |

### What the key does not do

**It does not separate the programs of one machine.** A browser keeps
cookies by host and not by port, so it sends the cookie to every server
on `localhost`. A page of such a server can make the browser send
requests to Bevaring that carry the cookie. It cannot read the answers,
and in this version there is nothing to forge, because no request changes
anything. A program that runs with the developer's rights can read the
local database file directly, with or without a key.

A local server is a development tool on a machine its developer trusts.
It is not a boundary between the programs of that machine, and it is not
meant to be reached from another one.

**Requests that change something arrive with milestone 0.2.0.** They need
an anti-forgery token bound to the session before the first of them
exists; see [Input](#input).

### Where the key can be seen

In the terminal that started the server, in the history of the browser
that opened the link, and in the cookie. It is in no log: the Worker
records the pattern of a route and never a query, and the end-to-end gate
reads the real output of a server and fails if the key appears in it.

The cookie is named after the port, so that a browser stays signed in to
several local servers at once.

### The runtime's own inspection interface is switched off

The local runtime of the platform can serve an explorer for the local
database, and a store of captured requests, on the same port as the
Worker. It guards them itself, by the host and the origin of a request.
Bevaring does not need them, and they are a second way to the local data
that does not pass sign-in. Every tool of this repository that starts the
runtime switches both off, and the end-to-end gate asserts that their
addresses are answered by the Worker, as addresses that are no page.

Start the local server with the tools. A runtime started by hand has its
own defaults, and no development sign-in.

## Supply chain

- **Built.** The Rust toolchain, the platform crates, the bundler and
  Wrangler are pinned ([ADR 0003](../adr/0003-platform-and-stack-baseline.md)).
  `Cargo.lock` and `package-lock.json` are committed.
- **Built.** The `deny` gate refuses a dependency with a known
  vulnerability, a licence outside the allowed list, or a source other
  than the public registry. Each exception is written down with its
  reason in `deny.toml`.
- **Built.** The `policy` gate checks that every locked package comes
  from the public registries.
- **Built.** No install script of an npm package is approved. Continuous
  integration uses actions pinned by full commit hash, with a read-only
  token. The `policy` gate holds every workflow to that: one that is not
  listed with its permissions, that states other permissions, or that
  runs on an event which hands a token of the repository to code from
  outside, fails.
- **Built.** A released migration is held to its checksum by the `policy`
  gate, so the schema of a release cannot change after the fact without
  being seen.

## What is not built yet

| Control | Arrives with |
|---|---|
| Sessions, anti-forgery tokens, input validation for forms | 0.2.0 |
| A notice on every page that the environment is for demonstration, for as long as it has no real sign-in | 0.2.0, as a proposed amendment of the roadmap |
| Audit events | 0.2.0 |
| Limits of an import: size, rows, kind of file | 0.2.0 |
| Webhook verification | the first connector (0.5.0) |
| Quotas per tenant | open ([DEC-09](../requirements/open-decisions.md)); before a second tenant with real data shares a database |
| Real sign-in, invitations, hosted environments, rate limits at the edge | 0.4.0 |
| The placement of tenant data, decided again ([ADR 0006](../adr/0006-tenant-data-placement.md)) | before real customer data is first stored |
| Data-flow inventory, retention, export and deletion | before production data ([SEC-PRIV](../requirements/security.md)) |
| Independent security review | before the pilot |

## Reporting a vulnerability

See [SECURITY.md](https://github.com/nabbisen/bevaring/blob/main/SECURITY.md)
in the repository.
