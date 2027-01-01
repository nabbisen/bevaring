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
| Somebody without an account | Read any page; learn which tenants or pages exist | No page is served without a signed-in person, and the refusal is the same for every address. Only the stylesheet and the icon, which hold nothing of a tenant, are served to everybody |
| A member of tenant A | Read tenant B by changing an address or an identifier | A tenant scope exists only for an active membership; every statement is keyed by the tenant; the refusal is the same "not found" as for something that does not exist |
| A member with a narrow account scope | Read an account that is not theirs | The account scope is applied in the same statements as the tenant key |
| A member whose role lacks a permission | Open a page of that permission | The use case requires the permission; the refusal names what is missing |
| A web page on another site, open in the developer's browser | Read the local demonstration through that browser, or make it act | A session needs a key to be started, and its cookie is one that the browser does not send with a request another site makes by itself; a `POST` that a browser says comes from elsewhere is refused before its body is read; the local server offers such a page no debugger and no data explorer. See [The local development server](#the-local-development-server) |
| A page of another server on the same host, open in the developer's browser | Make the browser post here, with the cookie | The browser says that the request comes from another origin, and the `POST` is refused. The one form that exists, that of sign-in, needs the key |
| A body that is large, or is no form | Fill the Worker's memory, or have it read as something else | The count while the body is read, and one strict grammar. There is no rate limit yet |
| Another program, another local server or another user on the developer's machine | Read the local demonstration | Not defended, and said so: see [the limits of the local server](#what-the-key-does-not-do) |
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
| 2. Method | Only `GET`, `HEAD` and `POST` reach the next step | 405, with the header `Allow: GET, HEAD, POST` |
| 2a. The head of a `POST` | A browser does not say that the request comes from another origin; the body is named as a form; its stated length is not above 16 KiB. Nothing of the body is read before | 403, 415, 413 or 400 |
| 2b. The body of a `POST` | At most 16 KiB are taken, counted while they arrive, and read as a form by one grammar | 413, or 400 |
| 3. Authentication | A signed-in person exists | 403 "Sign-in required", identical for every address |
| 4. Route | The address is the one canonical address of a page | 404 |
| 5. Authorization | The person has an active membership in the tenant the address names; the result is a tenant scope | 404, the same as for a tenant that does not exist |
| 6. Use case | The role holds the permission; the data is read through the scope | 403 naming the permission; 404 for a record outside the scope; 503 when the database fails |
| 7. Rendering | The page is escaped, localized HTML | — |
| 8. Response | The security headers are on every response, also on every refusal | — |

Authentication comes before the route on purpose: a request without a
signed-in person is answered identically for every address, and so cannot
find out which addresses exist.

**The addresses that are answered without a session** are a list, and it
has one entry: the address of sign-in, `/auth/development`, for a `GET`,
`HEAD` or `POST` that presents the key, at a loopback host, in the local
environment with development sign-in configured. Without one of these it is
refused like every other address.

A `GET` or `HEAD` takes the steps from 3 on with the ports that read and
has no way to change anything. A `POST` takes them with the ports that
change. No address but that of sign-in takes a form yet.

Two answers are given before the steps begin. The same code builds them,
with the same headers and a log record:

- **Every request of a Worker whose configuration is not usable** gets
  500, with the reason in the log and not on the page. The configuration
  is looked at first: such a Worker serves nothing, whatever is asked of
  it. The page is in the language the request asks for, or in the default
  language when the request cannot be read.
- **A request that cannot be read** — a method, an address or a header
  field that is not what HTTP allows — gets 400. Nothing of it is used
  except its method.

The Worker reads the method, the address and the header fields of a
request itself. It hands the request to no library that stops at a value
it does not know, and the lints of the workspace forbid the constructs
that panic ([ADR 0012](../adr/0012-quality-gates-as-code.md)).

These steps are what the Worker does. On a developer's machine the
platform's development runtime stands in front of the Worker and answers
a few requests by itself:
[what the runtime answers by itself](#what-the-runtime-answers-by-itself).

## Authentication

Decided in [ADR 0007](../adr/0007-authentication-by-openid-connect.md).

- **Built:** development sign-in, for the local environment only. The
  tool that starts the local server chooses a demonstration user and
  makes a key for that one run; the link it prints opens a page whose
  button sends the key and starts a session on the server. A request is
  signed in only when all of these hold:

  1. the environment is `local`;
  2. development sign-in is configured, with a user and a key;
  3. the request was sent to a loopback host; and
  4. the request holds the cookie of a session that was started with that
     key, has not ended and has not expired, of a user who is active.

  [The local development server](#the-local-development-server) says what
  this protects against and what it does not.
- **Built:** a configuration that could sign somebody in by mistake is
  refused as a whole. A development user or key in any other environment,
  a user without a key, a key without a user, a key that is too short:
  each makes the Worker answer every request with 500.
- **Built:** sessions on the server
  ([ADR 0014](../adr/0014-sessions-on-the-server.md)). The token of a
  session is 256 bits from the random source of the runtime. The cookie
  holds it, and the database holds only an HMAC-SHA-256 of it under the key
  of the run, so that a token of another run opens nothing. A session lives
  twelve hours from its start. Signing in again ends the session the
  browser came with, in the same batch. The person of a session is looked
  up in the directory on every request; a user who is not active there is
  not signed in, and no session is started for them. The page of the link
  says so to the holder of the key and to nobody else.
- **Not built yet:** signing out. It comes next. Until then a session ends
  by its lifetime, by the next sign-in of that browser, when the
  demonstration data is loaded again, or when the server stops.
- **Built**, for milestone 0.2.0: every page says first that the
  environment is for demonstration, that sign-in here does not protect
  data as a real service does, and that real customer data must not be
  entered. The function that renders every page in `bevaring-ui` puts
  the notice there without a condition; its page tests and the `e2e`
  gate hold that no page is without it. It stays for as long as an
  environment has no real sign-in.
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

Static files are served by the platform without running the Worker, to
everybody, signed in or not. They are the stylesheet and the icon, which
hold nothing of a tenant; nothing that is not public belongs in `public/`.
Their headers are in `public/_headers`.

## Input

- **Built.** One request changes something on the server: the form of
  sign-in, by `POST`, which starts a session. `GET` and `HEAD` change
  nothing there. What a request can change in the browser is two cookies.
  `lang` with a supported language is remembered there, also when another
  site links to such an address; it chooses the language of the pages and
  nothing else. The form of sign-in sets the cookie of the session.
- **Built.** A `POST` is refused from its head before anything of its body
  is read: a browser says it comes from another origin
  (`Sec-Fetch-Site`), the `Content-Type` does not name a form, or the
  stated length is above 16 KiB. The body is counted while it is read, so
  that a length that was not stated, or stated falsely, does not decide.
  The form is read by one grammar, without repair: bytes that are not
  UTF-8, a field twice, an incomplete escape are refused. A form holds the
  fields of its address and no other.
- **Built.** A path is parsed into a typed route. A page has exactly one
  address; a trailing slash, another letter case or an extra segment is
  not that page. Identifiers must be canonical UUIDs; slugs must be valid
  slugs.
- **Built.** Two query parameters are read, and of a repeated parameter
  the first one. `lang` is accepted only when it names a supported
  language. `key` is used at the address of development sign-in and
  nowhere else: the key in the address of a page signs nobody in.
- **Built.** Two cookies exist, both `HttpOnly` and `SameSite=Lax`:

| Cookie | Holds | Where |
|---|---|---|
| `bevaring_locale` | A language tag | Every environment; `Secure` outside the local one |
| `bevaring_session_PORT` | The token of a session of the local server on that port, 64 characters of `0` to `9` and `a` to `f`. A server that is addressed without a port uses the name without the port, `bevaring_session` | The local environment only; it lasts as long as the browser session. It opens nothing once the session has ended or expired, or the server stops |

- **Built.** A header that is not text, or a cookie of another
  application on the same host, never costs a request its own values:
  cookies are read as bytes, one by one, and of two cookies of one name
  the first counts. The cookies are read from one `Cookie` field, which
  is what a browser sends to the local server. When a client sends two
  fields, the runtime joins them with a comma, and a cookie next to the
  comma is no longer read as it was sent: such a client may find itself
  not signed in. It is never signed in without the token of a session.
- **Milestone 0.2.0, with the first form of a signed-in page:**
  anti-forgery tokens bound to the session, and typed validation with errors
  shown next to their fields.

## Errors and logs

- **Built.** A page of the Worker never shows an internal detail. An
  error page shows a **reference**; the log entry of that request carries
  the same reference and the reason.
- **Built.** The Worker writes one structured record per request: the
  reference, the method, the **pattern** of the route (never the concrete
  address), the status, an outcome label and the duration. A record
  contains no tenant, no identifier, no name, no query and no text from
  the request. The record of a request that failed also carries the
  reason: the Worker's own words, or the message of the database driver.
  The statements bind identifiers and slugs in their checked form and no
  other value of a request.
- **Built.** The end-to-end gate reads the whole output of every server
  it starts, to its end. It fails if a record holds anything else, and if
  the key or the user of development sign-in appears anywhere in that
  output. Of `tools/dev.py serve` it reads everything the tool and its
  server print, and the key is there once: in the link. It also starts a
  server whose database cannot answer, and compares the reference on the
  page with the reference in the record.
- **Built, on a developer's machine only.** The local runtime prints a
  line of its own for every request, next to the Worker's record: the
  method, the path and the status. The path is the concrete one, with
  the short name of an organization and the identifier of an account,
  and without the query. The line goes to the terminal that started the
  server and into no file. The gate fails if such a line holds a query.
- **Built**, for sessions: audit events, written in the same atomic batch
  as the change they describe ([SEC-AUD](../requirements/security.md)),
  with the reference of the request that made them.
- **Milestone 0.2.0:** audit events of the changes of a tenant's records.

## Configuration and secrets

- **Built.** Configuration is read into a typed value and validated on
  every request. An unknown environment name, a missing database binding
  or a malformed value is an error with status 500 and a logged reason,
  never a silent default. Without a known environment the response is as
  strict as a hosted one.
- **Built.** The repository contains no secret, and the checked-in
  Wrangler configuration describes the local environment only. It names
  no development user and no key: both are handed to the runtime for one
  run, in a file that only the developer can read. The tool checks that
  before it writes the key, and removes the file as soon as the server
  has started. Files that hold secrets by convention are ignored by Git
  and refused by the `policy` gate.
- **Built.** The checked-in configuration gives a Worker no public
  address. That the environment `local` exists on a developer's machine
  only is a rule of the project, and nothing the Worker can check; this
  keeps one mistaken command from publishing the configuration.
- **Built.** A value of the configuration is never printed. A text that
  is the key or a session token, or may be one, is held in a type of its
  own, whose debug form never shows it: the key of the configuration, what
  a request presents as the key, the token of a request, the cookie that
  carries a new one, and the form that is read from a body. A request as a
  whole has a debug form that would show its address and its cookies, so
  product code formats no value in its debug form at all. The `policy`
  gate reads the sources for it.
- **Built.** What is built is checked like what is committed. A compiler
  writes the paths of its sources into a module, and with them the home
  directory of whoever built it. A release build trims those paths, and
  the `wasm` gate fails when the built module names the home directory
  or the working copy of the machine that built it.
- **Milestone 0.4.0:** hosted environments with their own resources and
  secrets, with nothing inherited between them.

## The local development server

The demonstration runs on the developer's own machine and holds fictional,
generated data. No real data belongs in a local database.

**The local server is a development tool on a machine its developer
trusts.** It keeps a web page of another site away from the
demonstration. It is not a boundary between the programs, the servers or
the users of that machine, and it is not meant to be reached from another
one. The sections below say where the line is.

### What the tools start

`python3 -B tools/dev.py serve` starts the platform's development runtime
through `tools/serve.mjs`, and not through the runtime's own command,
because that command cannot switch off everything that has to be off:

| The runtime offers | Why the tools switch it off |
|---|---|
| A debugger, on a port of its own and behind the port of the application | A client of the debugger is inside the Worker without sign-in, where the key and the database are. Every program of the machine, and a page of any other local server, could be that client |
| An explorer of the local database and a store of captured requests, on the port of the application | A second way to the local data that does not pass sign-in |
| A registry that announces the server to other local servers | One more open port, for something that is not used |
| A log file of its own, kept for 30 days outside the working copy | A message about a request that failed names the address of the request, and the address of the page of sign-in carries the key |
| Watching the files of the Worker, and loading them again when one changes | A server that changes under a running session is harder to reason about than one that does not, and the file with the key is gone by then. The server serves what was built when it started |
| A request to the platform, at the first start, for a description of the client, kept in a file | No page uses the description. Starting the local server sends nothing anywhere |

The runtime's tools also take settings from the environment of whoever
starts them: a debugger in the server's own process, a file with the
runtime's whole configuration, a log of every step, variables of the
Worker. **The project's tools hand none of these on.** A variable of the
developer's shell whose name marks it as a setting of the runtime's
tools, or of Node.js, does not reach the server; the list is in
`tools/common.py`. What the server is, is decided by the tools and by
nothing around them.

What the server is, then:

- It listens on `127.0.0.1` and on no other address, with four listeners:
  the port of the application, and three that the runtime keeps for its
  own parts on ports it chooses. None of the four serves a page of a
  tenant to a request without a session of the run, which only the key can
  start, and none accepts a debugger.
- It says that it is ready when the Worker has answered a request, and
  the tool prints the sign-in link only then. For that, the server asks
  the Worker for one page, as nobody. It is the first record of every
  run.
- A server that cannot start says why, and ends. The tool ends with a
  failure then, and prints no link.
- It ends with the tool that started it: when the tool is interrupted,
  asked to end, loses its terminal, or is ended by force, before or
  after the link is printed. No server stays behind with a valid key.
  Its end does not wait for the runtime without a limit.

**The end-to-end gate holds every statement of this section in a run.**
It starts each of its servers from a shell that sets the settings named
above, and fails if one of them arrives. It counts the listeners and
compares their address; asks each of them the way a debugger client
asks; looks for a descriptor that watches a file; looks for the files
that must not be written; and stops `tools/dev.py serve` in each of the
ways named, and on a port that is taken, and looks for a process that is
left. What it cannot hold is said below, in
[What the tools cannot do](#what-the-tools-cannot-do).

Start the local server with the tools. A runtime started by hand has its
own defaults, the debugger among them, and no development sign-in.

### What the tools cannot do

- **Two processes ended by force at once.** The server notices that the
  tool is gone, and the tool stops everything the server started. When
  the tool and the server's own main process are both ended by force,
  or the server's main process is frozen, nobody is left to end the
  runtime below them: it goes on serving, with the key of that run,
  until it is ended by hand.
- **A tool that is suspended is not gone.** Its server goes on serving.
- **The runtime's tool keeps one file outside the working copy**: a
  random identifier of the installation, in its configuration directory
  under the developer's home directory. It is created at the first
  start. The tools switch the usage reports off, so the identifier is
  sent nowhere. This was read in the code of the pinned version; the
  gate does not look into that directory.
- **A file named `.env` in the working copy** is read by the runtime's
  command line tool, which `tools/dev.py` runs to prepare the local
  database. Neither it nor a file named `.dev.vars` reaches the server:
  the server takes the variables of the Worker from the file of the run
  and from nowhere else. For the environment the gate holds that in a
  run; for these two files it was read in the code of the pinned
  version.

### Sign-in by a form

`python3 -B tools/dev.py serve` makes a random key for that one run and
prints a link that carries it. Opening the link shows a page that says as
whom the browser would sign in, with one button. Opening it changes
nothing. The button sends the key in the body of a `POST`; the server
starts a session, answers with a redirect to the start page and sets a
cookie that holds the token of that session. From then on that browser is
signed in as the chosen demonstration user, until the session ends or
expires or the server stops.

The link names the address the server listens on, `127.0.0.1`, and not
`localhost`. That name also stands for another address of the machine,
where the server does not listen and another program could.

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
| A page on another site, by itself: a script, an image, a frame | No. The cookie is `SameSite=Lax`. | 403, the same for every address |
| A page on another site whose form posts | No. The cookie is `SameSite=Lax`, and the browser says where the request comes from | 403: refused by the head of the request, before the body is read |
| A site that makes its own name point to the loopback address | No. The browser holds no cookie for that name. | 403; a loopback host is required as well |
| The developer's browser, led to an address of the local server by a link, a redirect or a form on another site that opens the address as a page | Yes | The page is shown to the developer. The other site cannot read it: a browser keeps the documents of different origins apart, and the response headers forbid framing and loading from another origin. |

### What the key does not do

**It does not keep a session from another server on the same machine.** A
browser keeps cookies by host and not by port. It sends the cookie of a
session to every server on `127.0.0.1` that it visits, whatever the port:
to the development server of another project, for example. Whoever runs
such a server receives the token of a session, and no longer the key. The
token opens the pages of that person while the session lives; it cannot
start a session, which needs the key. A page of such a server can make the
browser send a request to Bevaring with the cookie; a `POST` of it is
refused, because the browser says that it comes from another origin, and no
form of a signed-in page exists yet. A local database holds fictional data
only; that is the rule that bounds this.

Such a server can also plant a cookie of its own in the browser, under the
same name and a longer path, which the browser sends first. It opens
nothing, and the person is then signed out. Signing in again does not help
until the cookies of `127.0.0.1` are cleared. It is a nuisance and no way
in.

**It does not separate the programs or the users of one machine.** A
program that runs with the developer's rights can read the local database
file directly, with or without a key. So can another user of the machine
who may read the working copy: the local database is an ordinary file in
it.

**Forms of signed-in pages arrive next.** They need an anti-forgery token
bound to the session before the first of them exists; see [Input](#input).

### Where the key can be seen

- In the terminal that started the server: the link. The runtime's tool
  may also print there the address of a request that it could not
  deliver.
- In the history of the browser that opened the link.
- In the page that the link opens: in the field of its form that is not
  shown, and in the links that change the language. The page is not stored
  (`no-store`). The key stays in the address bar until the button is
  pressed.
- In the body of the form that the button sends. No body is logged.
- In the private file that hands the key to the runtime, while the
  server starts. The file belongs to one run, and the tool removes it
  when the server is ready. A tool that is ended by force during the
  start cannot remove it. The server ends with the tool all the same,
  and the key in the file then opens nothing. A later start removes a
  file that was left behind.
- In the memory of the server's processes.

It is in no cookie, in no argument of a process, in no environment of a
process and in no log. The Worker records the pattern of a route and never a query, the
runtime's own line about a request holds no query, the runtime's tool
keeps no log file, and the end-to-end gate fails if any of that is not
so.

The cookie of a session is named after the port, so that a browser stays
signed in to several local servers at once.

### What the runtime answers by itself

On a developer's machine the platform's development runtime stands in
front of the Worker and answers some requests without asking it:

| A request | The runtime answers |
|---|---|
| `/cdn-cgi/local/scheduled`, `/cdn-cgi/handler/scheduled`, `/cdn-cgi/mf/scheduled`: start a scheduled event, which this Worker does not handle | 500 |
| `/cdn-cgi/local/email`, `/cdn-cgi/handler/email`: start an e-mail event, which this Worker does not handle | 400 |
| `/cdn-cgi/local/platform-proxy`: a proxy for the Worker's bindings, which the runtime guards with a secret of its own | 400 |
| `/cdn-cgi/image/…`: a tool of the runtime that is not configured | 404 |
| A header field of the runtime's own (`MF-…`) with a value it does not accept, or a `Host` whose port is no number | 400, 404 or 500, with an error text of the runtime |
| `/cdn-cgi/live-reload`, asked the way the runtime's own page asks: the channel on which the runtime tells a page to load itself again | The channel opens, also for a page of another local server. Nothing is ever said on it: the server loads nothing again. Asked as a page, the address is the Worker's, like any other |
| A static file | The file, to everybody; 405 to a method that does not read |

These answers are the runtime's and not the Worker's. They are no pages,
they do not carry the [headers of a page](#output), and the Worker
writes no record of them. None of them holds anything of a tenant, with
or without the key. The end-to-end gate asks each of them, with and
without the key, and compares the status with this table; when an
upgrade of the runtime changes one, the gate fails and the table is read
again.

One more answer is the runtime's, and no run of the gate shows it. When
the Worker itself stops with an error, the runtime answers with an error
page of its own, which shows the request and its header fields to
whoever sent it. The lints that forbid a panic
([ADR 0012](../adr/0012-quality-gates-as-code.md)) are there so that this
does not happen. This was read in the code of the pinned runtime.

A hosted environment has no development runtime in front of the Worker.
What the platform itself answers there is looked at when the first hosted
environment is built (milestone 0.4.0).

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
| Signing out, anti-forgery tokens, validation of the fields of a signed-in person's forms | 0.2.0 |
| Audit events of the changes of a tenant's records | 0.2.0 |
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
