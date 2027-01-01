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

Run 6 looked for more of them and
[lists what it found](#what-the-runtime-answers-by-itself-1).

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

   This was half of the truth. The runtime has a second such interface,
   a debugger, and it had stayed on:
   [Run 6](#run-6--the-security-audit-before-the-first-release-2026-12-30).
6. **A browser keeps cookies by host, not by port.** Two local servers
   would sign each other out with a cookie of one name, so the cookie is
   named after the port. The same fact sets a limit that no cookie can
   lift: every server on the same host is sent the cookie, and with it
   the key. The security design states it.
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

## Run 5 — are the pages readable where a browser lays them out? (2026-12-30)

### Question

Can the pages be read in a narrow window, at four times the size of their
text, with the text spacing a reader sets, with long names, and on paper?

### Why this run exists

No gate lays a page out. The tests read the HTML of a page; whether its
parts fit shows only in a browser. The first look at rendered pages was
taken on 2026-12-29, after the foundation had been published. It found
defects that no test had seen. They are listed below with what was
changed, and the pages were measured again on 2026-12-30.

### Method

The built Worker ran under the local Workers runtime with the
demonstration data, signed in as the team manager. A script drove a
headless Chromium 159 and measured, for every view:

- the width of the page against the width of the window;
- every element that lies outside the window, except what is inside the
  scrolling region of a table;
- every run of letters or digits that lies on more than one line, which
  is a word that was broken inside;
- for every table, the width of the table and of its region, the right
  edge of its caption against the right edge of its region, and the
  number of lines of its row of headings.

A view is one page in one language at one width. The pages were the
start page, the account list, an account page, and the page for an
address that leads nowhere. The widths were 1280, 640, 400 and 320 CSS
pixels; 320 is what a window of 1280 shows at four times the size. Three
sets of views were measured:

- 32 views as they are;
- 32 views in which the names of a person, an organization and an
  account were replaced by names of 60 to 70 letters without a space, and
  the title of a ticket by an address of 100 characters;
- 12 views with the text spacing that a reader may set: line height 1.5,
  letter spacing 0.12 em, word spacing 0.16 em, and twice the space after
  a paragraph, at 1280 and at 320.

Pictures were looked at: every page at three widths in both languages,
and an account page in the dark colour scheme, with forced colours, and
as it prints.

### Results

| # | Claim | Result |
|---|---|---|
| 38 | No page scrolls sideways and nothing lies outside the window, in any of the 76 views. | **Proven** |
| 39 | No word is broken inside, in the 32 views as they are and in the 12 views with text spacing. Before the change, 16 of the 32 views broke words between their letters: three words at 1280 already, and 107 on the account page in English at 320. | **Proven** |
| 40 | What is longer than its line is broken, and nothing else is. Of the 32 views with long names, 18 break a substituted name or the substituted address, and no other word. | **Proven** |
| 41 | A table that does not fit scrolls inside its region. At 320 the account list is 580 wide in a region of 280, and the table of evidence 599, in Japanese 818. Before the change no region scrolled at any width: the cells shrank instead. | **Proven** |
| 42 | The caption of a table is as wide as its region and not as the table: in every view its right edge is the right edge of the region. | **Proven** |
| 43 | The row of headings is at most three lines high in the views as they are, and four with text spacing. Before the change it was six lines high in the account list at 400 and at 320. | **Proven** |
| 44 | A printed page keeps the organization, the person and the notice of demonstration data, and leaves out the navigation. Before the change the notice was not printed. | **Proven**, by looking at one page |
| 45 | In the dark colour scheme and with forced colours, the states of a signal are told apart by their words and their shapes. | **Proven**, by looking at one page each |

### Findings

1. **A rule for breaking words was on the wrong element.** The whole
   page was allowed to break a word anywhere when space was short. In a
   table and in a row of links, space is short as soon as the window is
   narrow, so the browser made the cells narrower than their words
   instead of letting the table scroll. A word is now broken only when it
   is longer than its line; a cell keeps a minimum width; and a value in
   a cell is not broken inside a phrase.
2. **The design page said what no browser did.** It said that a table
   scrolls inside its region. No region scrolled at any width. The
   sentence is true now, and this run is what says so.
3. **A caption was as wide as its table.** With a table that scrolls, a
   part of the caption would have been out of view. It is as wide as the
   region now.
4. **Paper did not say that the data is fictional.** The print rules hid
   the notice of demonstration data together with the navigation.
5. **A row of headings was as high as its longest heading in its
   narrowest column.** Headings that are phrases get room for a few words
   in a line, and headings stand on the line above the values.
6. **On the start page, what is said about a role stood before the
   role.** An organization whose pages a role cannot open now names the
   role first.

The rules that came out of this run are on the
[interface design page](./ui.md#narrow-windows-and-large-text).

### What this run does not show

- **One engine.** Chromium 159 and no other. Firefox and Safari were not
  tried, and no device was.
- **No person and no assistive technology.** Nobody read the pages with a
  screen reader or a magnifier.
- **The pages that were measured.** The pages for an error of the server
  and for a refusal have the same frame and less in it. They were not
  among the 76 views.
- **No gate holds it.** The script of this run is not part of the
  repository, and a change of the stylesheet can undo a result without a
  failing check. Until a gate lays the pages out, they are measured and
  looked at before every release, and the result is recorded here.
- **Words of Latin letters only.** The measure of claim 39 reads runs of
  Latin letters and digits. Japanese text breaks between characters, and
  the measure does not see it: in the narrowest window the Japanese pages
  break inside a word written in katakana. (Added on 2027-01-01. A
  picture of unit 002-03 showed it, and the development team named it;
  the [interface design](./ui.md#narrow-windows-and-large-text) is
  corrected.)

## Run 6 — the security audit before the first release (2026-12-30)

### Question

Is every sentence of the [security design](./security.md) true of what
is to be released, and what can somebody do who tries?

### Method

The published foundation was audited before its release: by an automated
reader that the architect started, which had no part in writing it and
could change nothing. It read the code, the tools and the installed
runtime in the pinned versions, with the security design beside them,
and ran nothing. It was not a review by a person.

It reported no way for a request to get anything of a tenant without the
key, and no difference between the Worker's refusals that tells whether
something exists. It reported one finding of medium severity, six of low
severity and nine notes. They lie around the Worker: in what the local
runtime opens, in how the tool stops, and in sentences of the security
design that said more than the code did.

The architect then reproduced each finding in a run, changed what was
wrong, and held each change by a check of the end-to-end gate or by a
test. For eight of the changes the defect was put back, to see the check
fail.

This audit does not replace the independent security review that is due
before the pilot.

### What was found and what was done

| Finding | Severity | What was done |
|---|---|---|
| The runtime's own command starts a debugger. It accepted a client without sign-in, on a port of its own and through the port of the application. A client of the debugger is inside the Worker. Run 3 had switched off one inspection interface, the explorer, and not this one. | Medium | The tools start the runtime through its interface for programs, with the debugger off ([ADR 0013](../adr/0013-local-server-through-the-runtimes-interface.md)) |
| The sign-in link named `localhost`, and the server listens on `127.0.0.1`. The name also stands for another address of the machine, where another program could listen and receive the key. | Low | The link names `127.0.0.1` |
| The platform crate's conversion of a request stops at a protocol name it does not know. Under the local runtime a client can choose that name. The Worker failed, and the runtime answered 500 without the headers of a page. | Low | The Worker reads the method, the address and the header fields itself |
| A tool that was ended by force left its server running, with a valid key. A second interrupt while the tool was stopping could leave processes behind. | Low | The server ends when the pipe to its tool ends; the tool ignores further signals while it stops |
| The key was held as plain text in two types that can be printed for debugging. | Low | A type of its own, whose debug form does not show the text |
| "The key is in no log" was not established. The runtime's tool keeps a log file of its own outside the working copy, and a message about a request it could not deliver names the address of that request. | Low | The log file is switched off, and the gate looks for one |
| The runtime answers some addresses by itself, without the headers of a page and without a record. | Low | Listed [below](#what-the-runtime-answers-by-itself-1) and in the security design; the gate asks each of them and compares the answer |
| A request that cannot be read was answered before the configuration was looked at. A Worker with an unusable configuration answered it with 400 and not with 500. | Note | The configuration is looked at first |
| Cookies in more than one `Cookie` field are not found. | Note | Kept: a client that sends two fields may find itself not signed in. Held by tests and stated in the security design |
| A cookie name without a port exists, for a server that is addressed without one. The security design did not list it. | Note | Listed |
| The reason in the record of a failed request is the text of the database driver. | Note | Stated in the security design, with what the statements bind |
| `.env` files, which the runtime's tool reads as local secrets when it is started by hand, were not ignored by Git. | Note | Ignored |
| The tool took any answer on the port as its server being ready. Two starts on one port at the same moment share one file name. | Note | The server says that it is ready on a descriptor of its own. The file has a name of its run alone; see [below](#what-reading-the-corrections-found) |
| The runtime's tool takes settings from its environment that change what the Worker receives. | Note | The tools pin them |
| "A deployed Worker is never local" is a rule of the project and nothing the Worker can check. | Note | Said so; the checked-in configuration gives a Worker no public address |
| The file with the key is protected by its mode only, and the tool did not look at the mode. | Note | The tool refuses to write the key into a file that others can read |

### Results

| # | Claim | Result |
|---|---|---|
| 46 | Started by the runtime's own command, the local server accepts a debugger client without sign-in: the request to become one is answered with `101 Switching Protocols`, on port 9229 and, with a header of the runtime, on the port of the application. | **Proven**, before the change |
| 47 | Started through the interface for programs with the debugger off, no listener of the server's processes accepts a debugger client or lists anything to debug, and the port of the application leads to no debugger. | **Proven** |
| 48 | Every listener of the server's processes is on the loopback address `127.0.0.1`: the port of the application and three ports of the runtime's own parts. Before the change there were seven. | **Proven** |
| 49 | The server ends with the tool that started it. After an interrupt, after interrupts repeated every 5 ms, after a termination signal and after a forced end of the tool, no process of the server is left and nothing listens on its port. | **Proven** for a server that has started. For one that cannot start it was not so: see claim 59 |
| 50 | The key is in no argument of a process. The file that carries it can be read by its owner only. | **Proven**. When the file is removed has changed since: see claim 66 |
| 51 | Told to keep no log file, the runtime's tool keeps none: with its log directory pointed into the working copy, that directory stays empty through ten servers. Without the setting a file appears there. | **Proven** |
| 52 | A request with a protocol name that the platform crate does not know is answered by the Worker, with the headers of a page. | **Proven** |
| 53 | A Worker whose configuration cannot be used answers every request with 500, also one that cannot be read, with the reason in the record and not on the page. A Worker with a usable configuration answers a request that cannot be read with 400. | **Proven** |
| 54 | One `Cookie` field with several cookies signs in. Two `Cookie` fields, each with one cookie, do not, in either order: the runtime joins them with a comma. Of two cookies of one name the first counts. | **Proven**. A first field that ends with a semicolon would still be read; that was derived and not tried |
| 55 | The stylesheet and the icon are served without sign-in, with the headers of `public/_headers`. The runtime answers a `POST`, a `DELETE` or a `PUT` for them with 405. An address below `/assets/` that is no file, and the file `_headers` itself, are answered by the Worker like every other address. | **Proven** |
| 56 | No answer of the runtime itself gives anything of a tenant or the key, with or without sign-in, for the addresses and header fields in the table below, and each has the status the table names. | **Proven** |
| 57 | A server whose database cannot answer shows a page with a reference and nothing else of the failure; the record of that request carries the same reference and the reason. | **Proven** |
| 58 | A browser sends a cookie to every server on the same host, whatever the port. | **Verified in documentation**: RFC 6265, section 8.5. Not exercised in a browser |

Each check behind claims 47 to 53 was seen to fail with its defect put
back:

| Defect put back | Checks of the end-to-end gate that failed |
|---|---|
| The debugger is left on | 9 |
| The server does not end with its tool | 2 |
| The runtime's tool keeps its log file | 1 |
| The link names `localhost` | 12 |
| The key is passed in an argument of a process | 4 |
| The tool does not ignore signals while it stops | 1 |
| The Worker hands the request to the platform crate's conversion | 44, together with the next |
| A request that cannot be read is answered before the configuration is looked at | 6 |

### What the runtime answers by itself

These answers were observed with Wrangler 4.177.0. They are the
runtime's, and no code of Bevaring decides them:

| Request | Answer of the local runtime |
|---|---|
| `/cdn-cgi/local/scheduled`, `/cdn-cgi/handler/scheduled`, `/cdn-cgi/mf/scheduled` | 500. The runtime starts a scheduled event, which this Worker does not handle. The pinned version has no setting that switches this off; that was read in its code |
| `/cdn-cgi/local/email`, `/cdn-cgi/handler/email` | 400 |
| `/cdn-cgi/local/platform-proxy` | 400. The address leads to a proxy for the Worker's bindings; the runtime guards it with a secret of its own, which was read in its code and not tried |
| `/cdn-cgi/image/…` | 404 |
| The header `MF-Route-Override` with a name that is no part of the runtime | 404 |
| The header `MF-Proxy-Shared-Secret` with a value that is not the runtime's | 400. The answer repeats the value that was sent |
| The header `MF-CF-Blob` with a value that is not JSON, or `MF-Original-URL` with a value that is no address | 500, with an error text of the runtime |
| A `Host` header whose port is not a number | 500 |
| A static file, asked for with `POST` or `DELETE` | 405 |

### What reading the corrections found

The corrections above were read once more before they were pushed, by a
second automated reader of the same kind: it had no part in writing
them, could change nothing and ran nothing. It was not a review by a
person either.

It reported no way for a request to sign in, or to get anything of a
tenant, without the key, and no finding of high or medium severity. It
found the debugger closed. What it found lies around that, and most of
it is the architect's own doing in the first round of corrections: four
findings of low severity, ten notes, twenty sentences that said more
than the code or the gate held, and twelve checks of the gate that could
pass for the wrong reason.

The architect reproduced the two main findings in a run, read the cited
places of the pinned runtime, changed what was wrong, and held each
change by a check. Thirteen defects were then put back, one at a time.

| Finding | What was done |
|---|---|
| "Ready" meant that the port was open, and not that the Worker answers. A start that failed, on a port that another program took just after the tool looked, said nothing: the tool waited two minutes and then pointed at an output that held no reason. | The server asks the Worker for one page, and is ready when the Worker has answered. A start that fails says why and ends, and the tool says which of the two happened |
| A tool that was ended by force while its server could not start left the server behind: three processes were still there after 30 seconds, with the file of the key. The stop waited for the end of a start that had failed. | The ways to end are in place before anything is started; a start that failed is not waited for; the stop has a limit of ten seconds |
| The gate did not hold three settings that the pages said it held (the registry, the store of captured requests, variables from the file of the run only), and did not count the listeners. | The gate starts every server from a shell that asks for the opposite, counts the listeners and looks for what must not be there |
| At its first start the runtime asked the platform, over the network, for a description of the client, and kept it in a file. The quick start said that nothing is sent anywhere. | Switched off. The gate removes such a file before its runs and fails if a start writes one |
| A setting in the developer's own shell reached the runtime's tools. One of them opens a debugger in the server's own process; another writes the runtime's whole configuration, the key included, to a file. | The tools hand none of them on |
| The runtime watched the files of the Worker and loaded them again. A server that loads again after the file with the key is gone is a Worker without sign-in. | Switched off. The server serves what was built when it started |
| The address where the runtime tells a page to load itself again answers a client that names the runtime's protocol, also a page of another local server. It was not listed. | Listed. Nothing is said there, because nothing is loaded again; the gate listens for it |
| The debug form of a request shows its address and its cookies. Nothing printed one. | Product code formats no value in its debug form; the `policy` gate reads the sources for it. A lint was tried first and does not look at `format!` |
| Two starts on one port shared the name of the file with the key, and a tool ended by force at the wrong moment left a file under a second name. | Every run has a file of its own, which is removed when the server is ready. A later start removes what was left behind long ago |
| The tool said "not ready within two minutes" of a server that had ended at once. | The tool tells the three outcomes apart |
| A function of the tools had no caller left, and a comment of the start script described a stop that the runtime's tool performs by itself. | Removed, and corrected |
| Twenty sentences in the security design, the decision record, this record, the changelog and the guides said more than the code or the gate held. Among them: "however the tool ends", "the gate asserts each of these", "nothing is sent anywhere", "all three" for four conditions, and "every response" for what is true of every page. | Each was made true or changed |
| Twelve checks could pass for the wrong reason. Among them: a listener that did not answer counted as "no debugger"; any status from 400 on counted as the runtime's own answer; the output of the tool was read up to the link and not to its end. | Each asks for the answer it expects now |

Three things were found that the tools cannot close. They are stated as
limits in the [security design](./security.md#what-the-tools-cannot-do):
a forced end of the tool together with the server's own main process;
the file with a random identifier that the runtime's tool keeps in the
developer's home directory; and the error page that the runtime shows
when the Worker itself stops with an error.

| # | Claim | Result |
|---|---|---|
| 59 | On a port that another program holds, the server as first corrected printed nothing about the failure and never became ready; after a forced end of the tool, three of its processes were alive 30 seconds later. Now the server names the cause and ends within a second, the tool ends with status 1, and no process is left. | **Proven**, before and after |
| 60 | The server says that it is ready only after the Worker has answered: the first record of every run is the server's own question, a `GET` that is refused with 403, or answered with 500 by a Worker whose configuration cannot be used. | **Proven** |
| 61 | The server watches no file: none of its processes holds a descriptor for watching. With watching left on, the main process holds one, with six watches. | **Proven** |
| 62 | From a shell that sets `NODE_OPTIONS` to open a debugger, and names a file for the runtime's configuration, a server whose tools hand the settings on has a fifth listener that lists what can be debugged, and writes that file. With the tools as they are it has four listeners, none lists anything, and no file is written. | **Proven**, both ways |
| 63 | With the setting for the store of captured requests handed on, a directory for it appears beside the local database. With the tools as they are, the runtime keeps the database and nothing else. | **Proven**, both ways |
| 64 | With the setting handed on that lets the Worker take variables from the environment, a Worker without sign-in accepts a key from the developer's shell, and receives the whole environment. With the tools as they are it refuses that key. | **Proven**, both ways |
| 65 | Without the setting that forbids it, a start writes the description of the client that it fetched. With the setting, no start writes it. | **Proven**, both ways, on a machine with a network |
| 66 | The file with the key has a name of its run alone and can be read by its owner only. While the server runs, and after every stop of a server that had started, no file of its directory holds the key. A file that was left behind more than ten minutes ago is removed by the next start; a newer one, which another start may be using, is left alone. | **Proven** |
| 67 | `tools/dev.py serve` ends its server in nine situations: an interrupt, interrupts repeated every 5 ms, a request to end, the loss of its terminal and a forced end, each after the link; a request to end and a forced end while the server starts; and a start on a port that is taken, seen by the tool and seen only by the server. After each, no process is left and nothing of the server listens. In everything the tool and the server printed, the key stands once: in the link. | **Proven** |
| 68 | The server has four listeners, all on `127.0.0.1`, and no UDP socket. Each of the four refuses the start page and a page of a tenant without the key with 403, accepts no debugger client at three addresses, and lists nothing to debug. | **Proven** |
| 69 | The address for loading again answers a client that names the runtime's protocol with `101 Switching Protocols`. Nothing is said on it within a second and a half. Asked as a page, it is answered by the Worker: 404 to a signed-in person and 403 to anybody else, with the headers of a page. | **Proven** |
| 70 | The runtime's own line about a request holds the method, the concrete path and the status, and no query. | **Proven** for the requests of the gate |
| 71 | No process of the server has the key in its environment, or a setting of the runtime's tools that the project did not set. | **Proven** |
| 72 | The runtime's tool creates a file with a random identifier of the installation in its configuration directory, also when its usage reports are off, and sends it nowhere then. | **Verified in the code** of the pinned version. The directory was not looked into |
| 73 | When the Worker stops with an error, the runtime answers with an error page of its own that shows the request and its header fields. | **Verified in the code** of the pinned runtime. Not seen in a run: no request of the gate makes the Worker stop |
| 74 | With `.dev.vars` or `.env` in the working copy, the server still takes the variables of the Worker from the file of the run only. | **Verified in the code** of the pinned version. Not tried: the gate writes no file into the working copy |

Thirteen defects were put back, one at a time. Twelve were seen:

| Defect put back | Checks that failed |
|---|---|
| The server watches files again | 6 |
| The settings of the developer's shell are handed on | 185 |
| The store of captured requests is not switched off, and the shell's settings are handed on | the same, and the one that looks beside the database |
| Variables of the Worker are taken from the environment | 411, among them five of the six for a key from the shell |
| The description of the client is fetched | 1 |
| The server says "ready" before the Worker has answered | 26 |
| The file with the key is kept while the server runs | 21 |
| The file with the key is named after the port | 2 |
| The tool prints the key once more when it stops | 4 |
| The stop waits for a start that failed, without a limit | 6 |
| The server does not hear what the runtime reports | 7 |
| A value is formatted in its debug form | 1, of the `policy` gate |
| **The ways to end are put in place after the start, as they were** | **none** |

The last one is not seen by any check, and this is why: with the other
corrections in place, such a server still ends in every situation of
claim 67, only later. The order would matter for a start that neither
fails nor finishes, and no such start could be made. The order is kept,
and it is held by reading and by no check.

Two more things came out of putting defects back. One new check was
empty: it looked for a mark in the output that the runtime never prints.
Its planted defect passed, and the check was replaced by the marks that
were then seen. And the lint that was first chosen against debug forms
did not fire on the planted line; a check of the sources took its place.

No planted defect has reached these checks: that the runtime's line about
a request holds no query; that the server holds no UDP socket; that
nothing is said on the address for loading again; and the statuses of
the runtime's own answers, which are plain comparisons with the table.

### Findings that shape the design

1. **Switching off what is known is not the same as knowing what is
   on.** Run 3 switched off the explorer, and the security design called
   the runtime's inspection interface closed. A second such interface was
   open. The gate now asks the operating system which addresses the
   processes of the server listen on, counts them, and tries each of
   them.
2. **A command that cannot switch something off is the wrong
   interface.** The tools use the one that can
   ([ADR 0013](../adr/0013-local-server-through-the-runtimes-interface.md)).
3. **A sentence of a security design is a claim, and a claim needs a
   check.** This record said after the first round that every statement
   of the security design about the local server was asserted in a run
   or marked as a limit. That was not so, and a second reader found it.
   The statements are held now as the security design says, with what
   the gate cannot hold listed beside them.
4. **A correction is new work, and is read like new work.** The first
   round closed what it was aimed at and opened smaller things beside
   it. Reading it again before it was pushed cost one more round and
   kept them out of the trunk.
5. **A check proves something only when it has been seen to fail.** One
   new check and one lint were empty, and only their planted defects
   showed it.
6. **The tools decide what the local server is, and its surroundings do
   not.** A setting in a developer's shell is an input like any other,
   and the gate now starts every server from a shell that sets the worst
   of them.
7. **A cookie on a loopback address is shared with every other local
   server.** No name of a cookie changes that. It is a stated limit, and
   it will hold for the session cookie of milestone 0.2.0 on a local
   server as well.

### Limits of this run

- One machine, with Linux. The runtime's own binary was not read; what
  it answers was observed and not derived.
- Both readers were automated. Neither is a review by a person, and
  neither replaces the independent security review that is due before
  the pilot.
- The table of the runtime's own answers lists what was found by reading
  the pinned version. A later version may answer more. It is read again
  with every upgrade of the platform unit; the gate fails when a listed
  answer or the number of listeners changes, and not when a new address
  appears.
- The gate cannot see a request that leaves the machine. It sees the file
  that one such request would write.
- A file system that keeps no access modes was not tried. The tool
  refuses to write the key there.
- The limits of the tools themselves are in the
  [security design](./security.md#what-the-tools-cannot-do).
- Nothing here says what a hosted environment answers.

## Run 7 — what the first changes can rest on (2026-12-29 and 2026-12-30)

### Question

[RFC 002](https://github.com/nabbisen/bevaring/blob/main/rfcs/accepted/002-changing-state-safely.md)
designs the first requests that change something. Its design rests on
what a browser sends with a form, on what the local runtime hands to the
Worker, and on what the local database does with a batch and with a
trigger. Which of these are facts?

### Method

Three probes, none of which is part of the product. Each was thrown away
afterwards; what it showed is below.

- **The database, by its command-line tool** (2026-12-29): a migration
  with triggers, and statements run one at a time, on a local database
  of its own.
- **A Worker written for the probe** (2026-12-30), started in the pinned
  local runtime the way the tools start the product: it answers with the
  head of the request it received, and runs batches on a local database
  of its own.
- **Two browsers** (2026-12-30), Chromium 159 and LibreWolf 162, each
  without a window and with a new profile for every case. Two servers on
  the loopback address served a page with a form that sends itself, and
  wrote down the head of what arrived.

### Results

| # | Claim | Result |
|---|---|---|
| 75 | The local database accepts a migration that creates triggers. A trigger before `UPDATE` and one before `DELETE` refuse the statement, and the row is as it was. | **Proven** |
| 76 | A batch returns one result for each of its statements, with the rows of the last. With an event that is inserted under the condition of its change, and a change that requires the event: for a record that can change, both happen and the last statement says 1; for the same request again, for a record that was changed already and for a record that does not exist, neither happens and it says 0. | **Proven**, through the runtime's interface for JavaScript |
| 77 | A batch whose third statement breaks a rule of the schema fails as a whole: the row that its first statement inserted is not there. | **Proven**; claim 8 said the same of another batch |
| 78 | `INSERT OR REPLACE` replaces a row in spite of a trigger that refuses `DELETE`. With a third trigger, before `INSERT`, that refuses an identifier which exists, the replacement is refused and the row is as it was. | **Proven**, both |
| 79 | The local runtime hands the Worker the fields `Sec-Fetch-Site`, `Sec-Fetch-Mode`, `Sec-Fetch-Dest`, `Origin`, `Content-Type` and `Content-Length` as they were sent. A body that is sent in chunks arrives whole, and without a stated length. | **Proven** |
| 80 | A form on a page that says `Referrer-Policy: no-referrer` posts to its own origin with `Origin: null` and without a referrer, and with `Sec-Fetch-Site: same-origin`. Without that policy, `Origin` names the origin. | **Proven**, in both browsers |
| 81 | A form on a page of another port of the same host posts with `Sec-Fetch-Site: same-site`, and the browser sends a `SameSite=Lax` cookie of the server it posts to. A form on a page of another site (`localhost` posting to `127.0.0.1`) posts with `cross-site`, and without the cookie. | **Proven**, in both browsers |

### Findings that shape the design

1. **The `Origin` field cannot defend our forms.** The pages forbid a
   referrer, and a browser then sends `Origin: null` with a form, also to
   the page's own server. What the browser does say is
   `Sec-Fetch-Site`.
2. **A cookie is no proof of where a request comes from, on a loopback
   address.** A page of another local server makes the browser post here
   with the cookie. The cookie rule protects against another site and
   not against another port.
3. **Triggers against `UPDATE` and `DELETE` do not make a record
   append-only.** A replacement goes past them. It takes a third
   trigger, and a rule of the statement catalogue.
4. **The outcome of a change can be read from the batch itself**, as its
   last statement. No second request to the database is needed to know
   whether a change happened.
5. **A stated length is not there for every body.** A limit on the size
   of a request has to count what is read.

### Limits of this run

- The local runtime and the local database only. Nothing here says what
  a hosted database or the platform's network in front of a hosted
  Worker does.
- The batches ran through the runtime's interface for JavaScript. That
  the interface for Rust returns the same is shown by the first unit of
  RFC 002 that reaches the runtime.
- Two browser engines, without a window, over plain HTTP on a loopback
  address. WebKit was not observed. A form sent by a person's click
  carries one more field, `Sec-Fetch-User`, which the forms of the probe
  did not.

## Run 8 — the batches of the first changes, as texts (2026-12-30)

### Question

The handoff of the second unit of
[RFC 002](https://github.com/nabbisen/bevaring/blob/main/rfcs/accepted/002-changing-state-safely.md)
gives the statements of signing in and signing out. One list of
parameters serves a whole batch, and a statement binds the first values
of it, as many as the highest number it names. Does the local database
take that, and do the texts do there what they did on SQLite?

### Method

A Worker written for the probe, started in the pinned local runtime the
way the tools start the product, with a local database of its own. It
created the tables and triggers of the proposed migration one statement
at a time, and a table of users of its own with two rows, and ran the
proposed texts as batches. It was thrown away afterwards. The versions
are those of Run 1.

### Results

| # | Claim | Result |
|---|---|---|
| 82 | A statement that names `?3` and no lower number takes three values and uses the third. A statement that is given fewer values than its highest number, or more, is refused. | **Proven** |
| 83 | A batch whose statements each bind the first values of one list returns one result for each statement: seven for signing in, four for signing out. With the texts of the handoff: signing in as a user who is not active changes nothing and says 0; as an active user it says 1 and the session is found; signing in again with that session ends it and starts another; signing out says 1, and 0 the second time; a session that ended is not found. The rows of the two tables afterwards are the expected ones. | **Proven**, through the runtime's interface for JavaScript |
| 84 | A number that holds a whole value is stored as an integer in an `INTEGER` column of a `STRICT` table. | **Proven**, for instants in milliseconds |
| 85 | The database has `json_object`, `json_valid`, `json_type` and `json`. A `CHECK` that asks for a JSON object equal to its own shortest form refuses a text that is no JSON, and an object with a zero byte and more after it. | **Proven** |
| 86 | A parameter that is bound to nothing equals nothing: signing in without a session ends none. | **Proven** |
| 87 | With the three triggers of the proposed migration, an `UPDATE`, a `DELETE` and an `INSERT OR REPLACE` of an audit event are refused and the events are as they were. | **Proven** |
| 88 | A statement that selects an event by its identifier and inserts it again does nothing when there is none, and fails the whole batch when there is one. So a batch that begins with it fails for an identifier that is not new, also when its own event would not have been inserted: signing out with the identifier of an old event and a digest that no session has; signing in with one identifier for both of its events. And a token digest of 64 digits, a zero byte and more is refused by a `CHECK` that counts bytes. | **Proven** |

### Limits of this run

- The local runtime and the local database only, through the interface
  for JavaScript. The interface for Rust is shown by the unit that lets
  a request reach a batch.
- The tables were created by single statements, not by the tool that
  applies migrations. That the tool takes a migration with triggers is
  claim 75.
- The table of users was the probe's own, not that of migration `0001`.
  The contract tests of the unit run the texts on both real migrations,
  on SQLite.

## Run 9 — when the log of the local server is complete (2026-12-30)

### Question

The end-to-end gate failed twice in CI on a commit that changed
documents only: the log of one server held one record less than the
requests it had answered. The gate stopped a server as soon as its last
answer had arrived and read the log then. Is the record of a request in
the log when its answer arrives?

### Method

The gate's own run of a Worker with an unusable configuration, started
again and again with the gate's own code, on all cores and on one core.
Then the whole gate, repaired, on one core. The versions are those of
Run 1.

### Results

| # | Claim | Result |
|---|---|---|
| 89 | The record of a request is in the log of the local server when its answer has arrived. | **Disproven.** The Worker writes the record, the runtime hands it to its tool, and the tool writes it. On one core the record of the last request was not in the log yet in 25 of 25 starts. It arrived within 13 ms. A server that was stopped with the last answer lost it in 16 of 25 starts. On all cores none of 12 was lost, which is why the gate passed here and failed on a smaller machine. |
| 90 | The line the runtime's tool writes about a request can be lost the same way. | **Proven.** The number of checks of the whole gate moved between runs of the same code, by the checks of one such line or of many. No check had failed on it. |
| 91 | A server that is asked for one last page, and stopped when its log holds the record and the tool's line of that page, has lost nothing. | **Proven as far as it was tried.** On one core: none lost in 25 starts, and 19 runs of the whole gate with the same number of checks. Three planted defects, one at a time, each failed the gate: the record never comes, the line never comes, the last page is not asked for. |

### Limits of this run

- One machine, pinned to one core; CI is another machine. What CI says
  of the repair is its own run.
- That the server writes about its requests in their order is taken from
  these runs. It was not read in the runtime's code.
- **2027-01-01.** How the repair of this run knew the record of the last
  page was wrong, and the development team found it:
  [Run 10](#run-10--two-clocks-in-the-end-to-end-gate-2027-01-01).

## Run 10 — two clocks in the end-to-end gate (2027-01-01)

### Question

A record of the Worker names nothing of its request, so the gate of Run 9
knew the record of its last page by the time its reference begins with:
the record had to be no older than the gate's own clock, read just before
the request was sent. The development team saw the gate fail twice on a
record that was in the log, and measured that a reference can be a
millisecond older than that reading. How often, and what holds instead?

### Method

The gate's own server class, asked for the last page again and again, on
all cores and on one core; then the whole gate, as it was and corrected.
The machine was quiet; in Run 9 it was loaded. Then a second reader, who
had not written the correction, was asked to break it, by reading and by
runs of their own, also on one core that a busy program shared. The
versions are those of Run 1.

### Results

| # | Claim | Result |
|---|---|---|
| 92 | The time a reference begins with is never earlier than the clock of the gate, read before the request is sent. | **Disproven.** It was one millisecond earlier in 48 of 400 requests on all cores and in 43 of 400 on one core; the team measured 8 of 400. The two are two clocks: the Worker's is the runtime's, and it was up to a millisecond behind. The gate of Run 9 failed 3 of 6 whole runs here, each time on a record that was in the log. |
| 93 | After a pause of 0.2 s in which nothing is asked of the server, the reference of the next request is younger than the middle of the pause, and every reference before is older. | **Proven as far as it was tried.** Over 119 requests on one core the reference lay between 0 and 4 ms after the clock read at the end of the pause; the boundary is 100 ms before it. (A 120th comparison met the record of the server's own first request: a slip of the measuring script.) The corrected gate: 20 whole runs (12 on all cores, 8 on one), none failed, 6,136 checks each time, and in every server exactly one record was younger than the boundary. The second reader: 30 more servers, each with exactly one such record; on a core shared with a busy program the reference of 100 requests lay 1 to 86 ms after the clock and never before it, so load moves a reference away from the boundary. A request planted 160 ms into the pause, or between the reading of the clock and the last page, failed the new check with 2 for 1. One planted 40 ms into the pause did not, and need not: its record is older than the boundary and is not taken for the last. |
| 94 | The corrected gate fails when the record of the last page cannot be known. | **Proven** by four planted defects, one at a time: the boundary in the future, the boundary an hour back (every record counts: the new check fails with 9 for 1), the tool's line never comes, the last page is not asked for. |
| 95 | A process that was killed shows the mark of its run for as long as it holds its port. | **Disproven**, and this is why another check of the gate fails now and then (see the limits). The gate knows the processes of a run by a variable of their environment and asks the port once, when none shows it. A process that is ending shows no environment before its sockets are closed: of 120 processes that listened on a port and were killed, 116 still accepted a connection at the moment their mark was gone, whether they held 16 MiB or 1 GiB. |
| 96 | The gate waits for the port of a stopped tool, for five seconds at most, and still fails when something is left listening. | **Proven as far as it was tried.** With the gate's own search for the processes of a run before it, a port that a killed process of 1 GiB had held accepted a connection in 160 of 160 cases when asked once, and in none after the wait, which was 51 ms at its longest. Six whole runs, three of them on a core shared with a busy program, did not fail. A listener planted on the port of each stopped tool failed the check in 7 of 7. The first form of the wait did not: it took every connection that was not made for a closed port, and a listener that accepts nobody takes one connection and leaves the next waiting. Only a refused connection counts now. |

### Limits of this run

- The rule rests on the Worker's clock and the gate's being less than
  100 ms apart, in either direction. The Worker's was seen behind by one
  millisecond at most, in 2,800 requests of which the second reader sent
  2,000. A reference that is later than the gate's reading says nothing of
  the clocks: the request was still on its way. It is an assumption with a
  wide margin and a check behind it, not a proof, and it was tried on one
  machine.
- A clock that is set back while the gate runs makes the gate fail and
  never pass: by 100 ms or more during the pause, the record before counts
  as young, and between the two readings the last record counts as old.
  Read, not tried.
- It also rests on the gate sending nothing during the pause, and on
  whatever it sent before having reached the Worker by then. Every request
  of a scenario is answered before the next is sent, but for two that are
  given up after seconds, long before the scenario ends.
- Exactly one young record does not prove that the wait ended on the
  record of the last page: a request that nothing counts, arriving in that
  time while the true record is lost, would look the same. Nothing but the
  gate asks the server: in 50 s of waiting no record appeared by itself.
- A line of the log that cannot be read ends the gate with a trace and not
  with a failed check. That was so before this run.
- Why Run 9 did not see claim 92 fail is a guess and not shown: the
  machine was loaded then, a request took longer to arrive, and a clock
  that is a millisecond behind no longer mattered. Continuous integration
  runs on a slower machine and passed for the same reason, as far as can
  be told.
- Another check failed twice: once in 26 runs on the quiet machine, and in
  the second reader's one run on a shared core. After the tool was killed
  while its server started, something listened on its port, and no
  process of the run was left. Claim 95 is the cause, and claim 96 the
  repair. That the two failures were this cause is concluded and not
  shown: neither was caught while it happened.
- The wait was tried with a process that holds memory and a port, not
  with the runtime itself, and on one machine.

## Run 11 — the first change in the local runtime (2027-01-01)

### Question

[RFC 002](https://github.com/nabbisen/bevaring/blob/main/rfcs/accepted/002-changing-state-safely.md)
assumed two things until its third unit: that the database's interface
for Rust returns for a batch what its interface for JavaScript returned
in Run 7, and that the module keeps within its budget with SHA-256 and
HMAC in it. The unit also reads a body in pieces for the first time. Do
they hold?

### Method

The product itself, as unit 002-03 built it, at commit `5768095`: its
end-to-end gate, run by the development team and again by the architect;
the team's planted defects; 79 requests of the architect's own to a
running server on a database of its own; and a browser without a window
that the team drove by keys. The versions are those of Run 1, with
`sha2` 0.11.3, `hmac` 0.13.0 and `getrandom` 0.4.4.

### Results

| # | Claim | Result |
|---|---|---|
| 97 | Through the interface for Rust a batch returns one result for each statement, with the rows of the last, and the outcome reads as the number 1 or 0. | **Proven.** A sign-in wrote a session and its event and read 1; a sign-in of a user who is not active wrote nothing and read 0. |
| 98 | A batch that fails through that interface is an error of the call and leaves nothing: what an earlier statement of it inserted is not there. | **Proven** for one place of failure. With a trigger that refuses every new session, the event that the batch had inserted before was gone and the database was what it had been. With the statements run one after the other, planted, the event stayed and the gate failed. |
| 99 | The module keeps within its budget. | **Proven.** 206,258 bytes compressed of 1,000,000; it was 182,942. |
| 100 | A body can be read in pieces from Rust, and the reading can stop. | **Proven.** A body in chunks that passes 16,384 bytes and is not ended is answered 413 while it is still open. |
| 101 | A refusal that is decided from the head of a request reaches the client before its body has arrived. | **Disproven** for the local runtime, by the team: with a stated length and nothing or half of the body sent, 403, 413 and 415 gave no answer in three seconds, and at once when all of it had arrived. The Worker has answered; the runtime waits. |
| 102 | The runtime hands the Worker repeated fields of a head as one value, joined with a comma and a space. | **Proven** for `Sec-Fetch-Site` and `Content-Type`: two fields `same-origin` are refused, and a second `Content-Type` behind a parameter of the first is not seen. |
| 103 | Sign-ins at the same time keep the record whole. | **Proven as far as it was tried.** Twenty at once with one cookie: twenty sessions, each with its event, the session of the cookie ended once with one event, and twenty-one different tokens. |
| 104 | A browser sends for the form of sign-in one field, `key`, as `application/x-www-form-urlencoded`, with `Sec-Fetch-Site: same-origin`, and nothing more. | **Proven** in Chromium, by the team. |

### Limits of this run

- The local runtime and the local database only. Claim 101 says nothing
  of the platform, where it matters more: see "Not validated yet".
- Claim 98 fails the batch at one statement. That a batch leaves nothing
  wherever it fails rests on claims 8 and 77 and on the tests on SQLite,
  and no run loses the answer of a batch that applied.
- One browser engine, without a window, driven by a script. Nobody sat
  at a keyboard, and no screen reader was used.
- The pictures of this unit showed what Run 5 could not: its measure of
  broken words reads runs of Latin letters and digits, and Japanese text
  breaks between characters. Run 5 says so now.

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
| When a refusal that is decided from the head of a `POST` reaches the client, and how much of a body the platform takes in before the Worker is asked. Locally the runtime waits for the whole stated body (claim 101). | The limit of 16 KiB protects the Worker, not what stands in front of it | First staging deployment (milestone 0.4.0) |
| D1 latency from the Worker's location to the database's location | Page response time; session lookups | First staging deployment |
| D1 behaviour at a realistic evidence volume: query plans, rows scanned | Tenant size limits, index design | Before the pilot (milestone 0.5.0) |
| Queue retry, dead-letter and replay behaviour on the real platform | Ingestion reliability | Milestone 0.2.0, then staging |
| Object storage and a queue in the product itself. Run 1 proved both in a throwaway Worker, locally. | Ingestion | Milestone 0.2.0 |
| A run of the Worker on a schedule. It has not been tried at all, not even locally. | The stored signals of milestone 0.3.0 run on a schedule | Before the RFC of stored signals is accepted |
| The session cookie in its hosted form (`Secure`, with the `__Host-` prefix). A local server speaks plain HTTP. | Sessions are built in milestone 0.2.0 and used on a hosted environment from 0.4.0 on | First staging deployment (milestone 0.4.0) |
| Moving one tenant between databases (cells) | The exit path of ADR 0006 | Before the placement is decided again (milestone 0.5.0) |
| Backup, restore and tenant deletion on D1 and R2 | Recovery objectives, offboarding | Before the pilot |
| `leptos_i18n` on Workers | Not needed; see [ADR 0005](../adr/0005-typed-message-catalogue.md) | Only if that decision is reopened |
| The layout of the pages in Firefox and Safari, and on a device. Run 5 used one engine. | The pages are read in whatever browser a customer has | Before the pilot (milestone 0.5.0) |
| The pages read with a screen reader or a magnifier, by a person | The accessibility requirements | Before the pilot |
| What a hosted environment answers by itself, before the Worker is asked, and how it hands over the cookies of a client that sends them in several fields. Run 6 saw the local runtime only. | Every answer is meant to carry the headers of a page and leave a record; a signed-in person must stay signed in | First staging deployment (milestone 0.4.0) |
| A second platform, or self-hosting. Nothing but Cloudflare has been built or tried. | [DEC-20](../requirements/open-decisions.md) | When that decision is taken up |
