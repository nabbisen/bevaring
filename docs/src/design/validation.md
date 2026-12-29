# Technical validation record

The architecture rests on a combination that documentation alone does not
prove: a Rust Worker that renders pages with Leptos, reads and writes D1,
stores objects in R2, and consumes a queue. This page records what was
proven by running it, what the run showed, and what is still unproven.

A claim on this page is one of three kinds:

- **Proven** — observed in a run of the stated versions.
- **Verified in documentation** — read in the provider's current
  documentation on the stated date; not exercised.
- **Not validated** — still an assumption.

## Run 1 — runtime feasibility (2026-12-29)

### Question

Can one Rust Worker, built for `wasm32-unknown-unknown`, serve
server-rendered Leptos pages in Japanese and English, accept a plain HTML
form, and use D1, R2 and Queues, with the local Wrangler workflow?

### Versions

| Component | Version |
|---|---|
| Rust | 1.101.0 (stable), target `wasm32-unknown-unknown` |
| `worker` (workers-rs) | 0.10.0, features `http`, `d1`, `queue` |
| `worker-build` | 0.10.0 |
| `wasm-bindgen` | 0.2.131 |
| `wasm-opt` (Binaryen) | 134 |
| `leptos` | 0.8.23, feature `ssr` only, no default features |
| `uuid` | 1.30.0, features `v7`, `js` |
| Wrangler | 4.177.0 |
| workerd | 1.20261217.1 |
| Compatibility date | 2026-12-01 |

### Method

A throwaway Worker with one tenant-keyed table, one page, one form, and a
set of probe routes was built in release mode and run under
`wrangler dev --local`. Every result below was observed by an HTTP request
against that process.

### Results

| # | Claim | Result |
|---|---|---|
| 1 | Leptos 0.8 renders a view to an HTML string inside the Worker, with no client-side script or WebAssembly in the response. | **Proven** |
| 2 | The response carries the correct `<html lang>` for Japanese and English. | **Proven** |
| 3 | Text and attribute values from user input are escaped by the renderer (`<`, `>`, `&`, `"`). | **Proven** |
| 4 | A plain HTML form (`application/x-www-form-urlencoded`, UTF-8) is received, bounded in size, and answered with `303 See Other`. | **Proven** |
| 5 | Query parameters drive a server-rendered search. | **Proven** |
| 6 | D1 reads and writes work through the binding, with typed rows. | **Proven** |
| 7 | D1 enforces a **composite foreign key** `(tenant_id, id)`: a child row that names another tenant's parent is rejected. | **Proven** |
| 8 | `batch()` is atomic: when the second statement fails, the first is rolled back. | **Proven** |
| 9 | R2 stores and returns an object through the binding. | **Proven** |
| 10 | A Worker selects one of several **declared** D1 bindings by a name computed at run time. Two bindings reached two separate databases. | **Proven** |
| 11 | A queue producer and a Rust queue consumer work locally; the consumer writes to D1 and acknowledges the message. | **Proven** |
| 12 | UUID version 7 values are generated inside the runtime (random source and clock are available). | **Proven** |
| 13 | With `panic = "abort"`, a panic fails the request with status 500 and the next request is served by a new isolate. | **Proven** |

### Measurements

| Measure | Value | Note |
|---|---|---|
| Release Wasm module | 316 KB (121 KB gzip) | With Leptos SSR, D1, R2, queue consumer and UUID generation. The Worker size limit is far away. |
| Local response time of the page with one D1 query | 10–16 ms | Local only. It says nothing about production latency. |

### Findings that shape the design

1. **Server-side rendering with Leptos is practical on Workers when the
   Worker only renders strings.** No Leptos server integration (Axum, server
   functions, hydration) is needed, and none was used. This is the basis of
   [ADR 0004](../adr/0004-server-rendered-html.md).
2. **Leptos writes `<!>` marker comments** after rendered lists. They are
   harmless to browsers and are a parse error in strict HTML. Because the
   renderer escapes `<` in text and attribute values, a `<!>` in the output
   can only be such a marker, so the page renderer removes them. The UI
   tests assert that no marker remains.
3. **A panic costs every request in flight on that isolate.** Request
   handling code therefore does not panic on input: `unwrap`, `expect`,
   `panic!` and unchecked indexing are compile errors outside tests.
4. **The release profile must not set `strip = true`.** It removes the
   section `wasm-bindgen` uses to detect Wasm features. `wasm-opt` does the
   size reduction instead.
5. **`worker-build` 0.10 leaves bundling to Wrangler**, and its shim needs
   workerd 1.20260429.1 or later. Wrangler, `worker` and `worker-build`
   versions are pinned together and upgraded together.
6. **`npm` 12 does not run install scripts by default.** Wrangler still
   works, because the workerd and esbuild binaries arrive as optional
   dependencies. No install script is approved in this repository.

### Run-time database selection

Claim 10 matters for tenant placement. A Worker cannot open a D1 database
that its configuration does not declare (verified in documentation,
2026-12-29), but it can choose among the declared ones at run time. A
"cell" topology, in which a tenant directory maps each tenant to one of a
small number of declared databases, is therefore feasible without a
platform API token in the request path. See
[ADR 0006](../adr/0006-tenant-data-placement.md).

## Run 2 — the foundation itself (2026-12-29)

### Question

Does the real product, as built for milestone 0.1.0, keep its promises in
the Workers runtime: the six crates as one Worker, the statement
catalogue on D1, static files beside the Worker, development sign-in, and
tenant isolation as seen through HTTP?

### Method

The release build of the Worker ran under the local Workers runtime with
a database created from the migration and filled with the demonstration
data. The end-to-end gate (`tools/e2e.py`) started the Worker once per
demonstration user and made its assertions through HTTP. The versions
are those of Run 1.

### Results

| # | Claim | Result |
|---|---|---|
| 14 | The Worker built from the six crates starts and serves every page, in Japanese and English. | **Proven** |
| 15 | Rows from D1 arrive with the column names the statements give them and deserialize into the strict row types that the native tests use. | **Proven** |
| 16 | Static files are served from `public/` without running the Worker; a path that is no static file reaches the Worker. The headers of `public/_headers` are applied. | **Proven** |
| 17 | The Worker sees the host name of the request's `Host` header. | **Proven**, and **not sufficient**: Run 3 showed that a client can replace what the Worker sees (claim 21). The conclusion first drawn here, that the host name tells where a request comes from, was wrong. |
| 18 | A variable given when the server starts overrides the configured one, so one build serves different demonstration users. | **Proven** |
| 19 | A member of one tenant receives, for an address in another tenant, the response of an address in a tenant that does not exist: the same status, the same headers, and the same page except for the address the request itself named, which the links that change the language repeat. | **Proven** |
| 20 | The Worker's log lines are complete JSON records and contain nothing of a request's content. | **Proven** |

The run made 795 assertions as six users; all held. Run 3 corrected
claims 17 and 19 to the wording above.

### Measurements

| Measure | Value | Note |
|---|---|---|
| Release Wasm module | 731 KB (182 KB gzip) | More than twice the spike, with the real pages, texts and date formatting. The gate `wasm` holds the compressed size under a budget of 1,000 KB. |
| Time inside the Worker for a page with its queries | 0–6 ms, typically 2 ms | As the Worker measures it, locally; 9 ms for the first request after a start. |
| Local response time, as the development server reports it | 14–23 ms | Local only; 64–95 ms for the first request after a start. |

### Findings

1. **The first build needs the network.** `worker-build` downloads the
   `wasm-bindgen` tool that matches the lock file, and a fixed version of
   `wasm-opt`, into the user's cache directory. Both versions follow from
   pinned inputs.
2. **The local development server has an inspection interface of its
   own**, on the same address, that can read the local database. It is a
   development aid of the platform's tooling. Run 3 examined it and
   switched it off (claim 24).
3. **Wrangler 4.177.0 recommends a newer command-line tool, `cf`.** It is
   not adopted in this milestone; see
   [ADR 0003](../adr/0003-platform-and-stack-baseline.md).

## Run 3 — the security review (2026-12-29)

### Question

Does the foundation hold against somebody who tries to break it, and does
every sentence of its pages stay true when nothing but time passes?

### Method

Before the first publication, the foundation was read a second time,
independently of its author: by an automated reader that the architect
started, which had no part in writing the foundation and could change
nothing. It was not a review by a person. Each of its findings was
reproduced before it was fixed. Each fix is held by a test, and each such
test was seen to fail with the defect put back.

Probes against the built Worker ran under the local Workers runtime,
through HTTP, also with requests that no browser and no client library
sends. The versions are those of Run 1.

This review does not replace the independent security review that is due
before the pilot.

### Results

| # | Claim | Result |
|---|---|---|
| 21 | Under the local runtime, a request can name the address and the host that the Worker is to see, in the header `MF-Original-URL`. A request sent with `Host: bevaring.example` and that header arrived at the Worker as a request to `localhost`. | **Proven** |
| 22 | With sign-in by key, the request of claim 21 is refused: 403, the same as for every request without the key. | **Proven** |
| 23 | Values handed to the runtime in a file when the server starts reach the Worker as bindings. The runtime lists them as hidden and prints none of them. The configured variables remain. | **Proven** |
| 24 | By default the local runtime serves an explorer of the local database and a store of captured requests on the port of the Worker. It refuses a request for them whose host is not a loopback name or whose origin is foreign. With both switched off, their addresses reach the Worker. | **Proven** |
| 25 | A request with a header field that is not what HTTP allows cannot be turned into the typed request of the platform crate. When the Worker takes the request as the runtime holds it and converts it itself, it answers such a request: 400, with the headers of every response. Before, the framework answered 500 without them. | **Proven** |
| 26 | The key of a sign-in link appears nowhere in the output of the server: the runtime prints the path of a request without its query, and the Worker records the pattern of a route. | **Proven** |
| 27 | The Worker sees the port a request was sent to, so each local server can name its sign-in cookie after its own port. Two servers, started from one local database on two ports as two users, kept one browser signed in to both; each refused the key of the other. | **Proven** |
| 28 | A server that the tools started is stopped completely: no process of the runtime remains, the port is free, and the file with the key is gone. This holds for an interrupt from the keyboard and for a termination signal. | **Proven** |
| 29 | Five days after the data of an organization was last received, its pages show the same states and the same numbers as on the day itself, each with the staleness warning. | **Proven** |

### What the runtime answers by itself

Some requests never reach the Worker, so no code of Bevaring decides
their answer. They are recorded here so that nobody looks for that code:

| Request | Answer of the local runtime |
|---|---|
| A `Host` header whose port is not a number | 500 |
| A request for the explorer from another host or origin, when the explorer is on | 403 |

### Findings that shape the design

1. **Under the local runtime, the host name proves nothing.** Any program
   that can reach the port can make the Worker see a loopback address.
   Development sign-in therefore rests on a key that is made for each run
   and held in a cookie; the check of the host stays as a second guard
   against publishing a local server under another name. See the
   [security design](./security.md#the-local-development-server).
2. **Every answer has to come from the pipeline.** An answer of the
   framework carries no security header and leaves no record. The entry
   point takes the request as the runtime holds it, so that also a
   request that cannot be read gets its answer from the pipeline.
3. **A result must change only when its data changes.** The first signal
   compared two instants that moved with the clock. When a source stopped
   delivering, a raised signal lapsed after some days, and the page said
   that the conditions had not been met when data was last received,
   which was false. The rule now observes the data at the moment it was
   last received; see the
   [domain model](./domain-model.md#the-first-signal). Nothing was
   released under the old meaning.
4. **A gate has to match what it guards, not one spelling of it.** The
   gate that restricts where a principal is built looked for one way to
   write the call. It now counts every mention of the constructor and
   checks how the access module itself builds its two capabilities.

   A gap of the same kind showed when the gates ran in a second working
   copy at another place: three checks looked at the whole path of a
   file on the machine. In a working copy below a directory named
   `tests`, every file would have counted as test code, and the checks
   of product code would have passed without looking at anything. A
   check now judges a file by its place in the repository only.
5. **The inspection interface of the runtime is a second door.** It has
   a guard of its own, and Bevaring does not need it. Every tool of this
   repository starts the runtime without it.
6. **A browser keeps cookies by host, not by port.** Two local servers
   would sign each other out with a cookie of one name, so the cookie is
   named after the port. The same fact sets a limit that no cookie can
   lift: every server on `localhost` is sent the cookie. The security
   design states it.
7. **A built module names the machine that built it, unless it is told
   not to.** The first run of continuous integration built the same
   commit to 751,184 bytes, where the machine of this record built
   751,956. The difference was the length of the paths of the
   dependencies' sources, which the compiler writes into the module: 48
   of them held the home directory of whoever built it. A deployed module
   would have carried that. Release builds now trim their paths, and the
   `wasm` gate reads the built module and fails when it names the home
   directory or the working copy. The gate was seen to fail without the
   setting.

### Measurements

| Measure | Value | Note |
|---|---|---|
| Release Wasm module | 743 KB (185 KB gzip) | With trimmed paths. Before the paths were trimmed it was 752 KB (187 KB gzip) on the machine of this record: 21 KB more than in Run 2, for sign-in by key and the answers to requests that cannot be read. The gate `wasm` holds the compressed size under a budget of 1,000 KB. |
| End-to-end assertions | 1,584 in seven runs | Six users, and one of them a second time on data that was received five days ago. Run 2 made 795. |

## Run 4 — do the isolation controls refuse a defect? (2026-12-29)

### Question

The decision to keep all tenants in one database
([ADR 0006](../adr/0006-tenant-data-placement.md)) rests on controls that
are meant to make a statement that reads across tenants impossible to
write unnoticed. A control that cannot fail protects nothing. Does each
of them fail when the defect it exists for is planted?

### Method

In a second working copy of commit `5de1ceb`, eight defects were planted, one
at a time. After each, the tests of the platform crate ran, or the
`policy` gate for the defect that needs no build. The working copy was
restored after each, and the unchanged tree passed before and after.

### Results

| # | Planted defect | Refused by | Result |
|---|---|---|---|
| 30 | A new statement of the data plane without any restriction by the tenant, registered everywhere | The test that reads every statement, and three tests with two tenants | **Proven** |
| 31 | A restriction by the tenant that is there and does not restrict: one `AND` became `OR` | Three tests with two tenants and five tests of results. The test that reads the statements passed, as expected: it reads text and does not run it. | **Proven** |
| 32 | A statement that is missing from the list of all statements | The test that compares the list with the catalogue | **Proven** |
| 33 | A statement of the data plane without a probe against two tenants | The test that compares the probes with the list | **Proven** |
| 34 | A statement of the data plane declared as a statement of the directory | Four tests, among them the one that allows a statement only the tables of its plane | **Proven** |
| 35 | A migration with a data table whose key does not start with the tenant and which references the directory | Three tests of the schema | **Proven** |
| 36 | SQL text outside the catalogue, in a use case | The `policy` gate | **Proven** |
| 37 | A join that matches the other table without the tenant | The test that reads every statement, two tests with two tenants and two tests of results | **Proven** |

### Findings

1. **Reading a statement and running it against two tenants are two
   controls, and each is needed.** Defect 31 satisfies every rule that
   can be read from the text; only running it shows it. Defects 32 and 33
   read and run correctly; only the comparison of lists shows them.
2. **The run says nothing about what does not exist.** No statement of
   0.1.0 changes anything, and there is no object storage, no queue and
   no background job. Each of them arrives with controls and tests of its
   own, and those are to be seen to fail in the same way.

## Platform facts verified in documentation (2026-12-29)

These are read from Cloudflare's documentation on the stated date. Limits
and plan conditions change; they are checked again before each release that
depends on them.

| Fact | Value |
|---|---|
| D1 maximum database size (paid plan) | 10 GB; cannot be raised |
| D1 databases per account (paid plan) | 1,000,000; the first 100,000 included |
| D1 bindings per Worker | approximately 5,000 |
| D1 maximum row, string or BLOB size | 2 MB |
| D1 bound parameters per query | 100 |
| D1 maximum SQL statement length | 100 KB |
| D1 maximum query duration | 30 seconds, also for a whole batch |
| D1 concurrency | one query at a time per database |
| D1 transactions | `batch()` runs in one transaction; SQL transaction control statements are rejected |
| D1 point-in-time recovery | Always on; the documentation describes no way to switch it off. An earlier state can be restored for up to 30 days on the paid plan, 7 days on the free plan. A restore replaces the whole database in place; the documentation describes no restore of a part of it, and no way to remove a record from this history. |
| D1 access from a Worker | only through a binding declared in the Worker's configuration |
| D1 read replication | sequential consistency through the Sessions API |
| D1, R2 and Durable Objects jurisdictions | EU, US, FedRAMP. **Japan is not a jurisdiction.** |
| Location hints (D1, R2, Durable Objects) | best effort, not a guarantee |
| Durable Object with SQLite storage | 10 GB per object; created at run time by name; soft limit 1,000 requests per second per object |

## Not validated yet

| Assumption | Why it matters | When it is validated |
|---|---|---|
| Production CPU time and cold-start time of the Worker | Interactive performance targets | First staging deployment (milestone 0.4.0) |
| D1 latency from the Worker's location to the database's location | Page response time; session lookups | First staging deployment |
| D1 behaviour at a realistic evidence volume: query plans, rows scanned | Tenant size limits, index design | Before the pilot (milestone 0.5.0) |
| Queue retry, dead-letter and replay behaviour on the real platform | Ingestion reliability | Milestone 0.2.0, then staging |
| Object storage and a queue in the product itself. Run 1 proved both in a throwaway Worker, locally. | Ingestion | Milestone 0.2.0 |
| A run of the Worker on a schedule. It has not been tried at all, not even locally. | The stored signals of milestone 0.3.0 run on a schedule | Before the RFC of stored signals is accepted |
| The session cookie in its hosted form (`Secure`, with the `__Host-` prefix). A local server speaks plain HTTP. | Sessions are built in milestone 0.2.0 and used on a hosted environment from 0.4.0 on | First staging deployment (milestone 0.4.0) |
| Moving one tenant between databases (cells) | The exit path of ADR 0006 | Before the placement is decided again (milestone 0.5.0) |
| Backup, restore and tenant deletion on D1 and R2 | Recovery objectives, offboarding | Before the pilot |
| `leptos_i18n` on Workers | Not needed; see [ADR 0005](../adr/0005-typed-message-catalogue.md) | Only if that decision is reopened |
