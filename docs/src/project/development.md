# Development guide

This page is for people who change Bevaring. To only run the
demonstration, the [quick start](../guide/quick-start.md) is enough.

## What you need

| Tool | Version | For |
|---|---|---|
| Rust, through `rustup` | chosen by `rust-toolchain.toml` | Everything. `rustup` installs the pinned toolchain and the WebAssembly target on first use. |
| Python | 3.11 or later | The project's tools. They use the standard library only. |
| Node.js and npm | Node 22.19 or later; continuous integration uses the version in `tools/versions.toml` | Wrangler and the local Workers runtime |
| A C compiler | any recent | Building the pinned tools and SQLite for the tests |
| Git | any recent | |

Nothing is installed system-wide and nothing needs administrator rights.
The pinned tools go into `.tools/` and `node_modules/` of the working
copy:

```sh
python3 -B tools/dev.py setup
```

`setup` installs Wrangler, `worker-build`, mdBook with its link checker,
and `cargo-deny`, each in the version of `tools/versions.toml`. A tool
that is already on your path in exactly that version is used as it is.

## Everyday commands

| Command | Does |
|---|---|
| `python3 -B tools/dev.py demo` | Builds the Worker, creates the local database, loads the demonstration data, serves it and prints the sign-in link |
| `python3 -B tools/dev.py build` | Builds the Worker (`--dev` for a debug build) |
| `python3 -B tools/dev.py migrate` | Applies the migrations to the local database |
| `python3 -B tools/dev.py seed` | Replaces the local data with the demonstration data, and removes the sessions. The audit record of the control plane cannot be emptied, and stays |
| `python3 -B tools/dev.py serve --as csm` | Serves the built Worker for a demonstration user and prints the sign-in link (`--port` for another port than 8787) |
| `python3 -B tools/dev.py reset` | Deletes the local database |
| `python3 -B tools/gate.py` | Runs every quality gate |
| `python3 -B tools/gate.py test lint` | Runs the named gates |
| `python3 -B tools/gate.py --list` | Lists the gates |

`cargo test`, `cargo clippy` and `cargo fmt` work as usual for a quick
loop on one crate. The gates are what counts before a push.

**Demonstration users** for `--as`:

| Name | Person | Role | Sees |
|---|---|---|---|
| `manager` | Mika Sato | Customer Success team manager at Sorano Systems | every account of Sorano |
| `csm` | Kenji Mori | Customer Success Manager at Sorano Systems | the accounts assigned to him |
| `viewer` | Aya Ito | Read-only member of Sorano Systems | every account of Sorano |
| `admin` | Ren Abe | Organization administrator of Sorano Systems | no customer content |
| `other` | Noa Kato | Team manager at Kumori Analytics and Hoshi Works | stale data, and data that never arrived |
| `inactive` | Taro Endo | An inactive user | nothing: sign-in is refused, and the page says why |

**Signing in.** When the server is ready, it prints a link. Open it in
your browser and press **Sign in**: that signs the browser in and leads to
the start page. The browser then holds the token of a session in a cookie.

- The link carries a key that is made for that one run. It works until
  the server stops; the next start prints another link.
- A session lives twelve hours. It also ends when the same browser signs in
  again, when the demonstration data is loaded again, and when the server
  stops. There is no button to sign out yet.
- The server signs in one user for its whole run. To change the user,
  stop it and start it with another `--as`.
- To see two users side by side, start a second server with `--port` and
  open its link in the same browser. Each server has a cookie of its own.
- Without a session the application shows no page: it answers "Sign-in
  required" at every address, and only the key starts a session. The stylesheet and the icon are public
  files. The
  [security design](../design/security.md#the-local-development-server)
  says what the key protects against and what it does not.

**What the local server is.** The tools start the local runtime on the
loopback address `127.0.0.1`, without its debugger, its explorer of local
data, its own log file and its usage reporting, and the server ends with
the tool that started it
([ADR 0013](../adr/0013-local-server-through-the-runtimes-interface.md)).
Four things follow that differ from the runtime's own command:

- **The server serves what was built when it started.** It watches no
  file. After `build`, stop the server and start it again.
- **A setting in your shell does not reach it.** Variables that configure
  Wrangler, the local runtime or Node.js (`WRANGLER_…`, `MINIFLARE_…`,
  `CLOUDFLARE_…`, `NODE_OPTIONS`, `DEBUG` and the like) are not handed on
  by the tools. What the server is, is decided in `tools/` and nowhere
  else.
- **The terminal shows two lines for a request**: the Worker's record,
  which holds the pattern of the route, and a line of the runtime, which
  holds the method, the path and the status. Neither holds a query.
- **The server makes no request to another machine.** The runtime's tool
  keeps one file outside the working copy all the same: a random
  identifier of the installation, in its configuration directory under
  your home directory. With the usage reports off, it is sent nowhere.

Start the server with the tools, not with Wrangler by hand: the runtime's
own command opens a debugger that lets every program of the machine into
the Worker without sign-in.

The tools offer no debugger for a running Worker. The request pipeline is
plain Rust; debug it natively, in a test.

## The gates

Continuous integration runs every gate on every push, with the same
program ([ADR 0012](../adr/0012-quality-gates-as-code.md)). Its result on
a commit is what counts.

**Before a push, run the gates that your change touches**, and read the
run of continuous integration to its end afterwards
([ADR 0016](../adr/0016-which-gates-run-where.md)):

| You changed | Run before the push |
|---|---|
| Anything | `policy` and `fmt`. They need no build |
| Rust code of a crate | `lint` and `test`. For a quick loop on one crate, `cargo clippy -p` and `cargo test -p` |
| What the Worker serves: a crate, `public/`, `migrations/`, `wrangler.jsonc` | `wasm` and `e2e` as well |
| The tools that start or test the local server: `tools/dev.py`, `tools/serve.mjs`, `tools/common.py`, `tools/e2e.py` | `e2e` |
| A check of the `policy` gate, under `tools/checks/` | `policy`, and the checks' own tests: `python3 -B -m unittest tools/checks/selftest.py` |
| A document: `docs/`, `rfcs/`, a Markdown file at the root, or the documentation of a public item | `docs` |
| A dependency: a `Cargo.toml`, `Cargo.lock`, `deny.toml` | `deny`, and what the first rows say for the crates concerned |
| A pinned version, in `tools/versions.toml` | Every gate |

A gate that is not in your row runs in continuous integration, on the
commit you pushed.

On your machine, the gates that compile run under a guard
(`tools/heavy.py`): at the lowest priority, on at most half of the cores,
and paused while the processor is hot. The guard prints how long the run
took and how hot the machine became. To use fewer cores for one run:

```sh
BEVARING_HEAVY_JOBS=4 python3 -B tools/gate.py
```

## Where things are

```text
crates/
  core/                 the domain: values and pure functions
  i18n/                 texts in Japanese and English
  backend/              use cases and the ports they need
  ui/                   pages
  platform-cloudflare/  the SQL statement catalogue and the D1 adapter
  gateway/              the Worker: request pipeline and entry point
migrations/             the database schema, one file per change
public/                 static files: stylesheet, icon
tools/                  development tools and the quality gates
docs/                   this book
rfcs/                   designs of the work, and the handoffs to build them
```

The rules between the crates are in
[ADR 0009](../adr/0009-workspace-layout.md), and a gate enforces them.

## Conventions

**Rust**

- Edition 2024. No `mod.rs`: the module `a` is `a.rs`, its children are
  in `a/`.
- Tests are in `a/tests.rs`, never in `a.rs`.
- No `unsafe`. No `unwrap`, `expect`, `panic!`, `todo!` or unchecked
  indexing outside tests: a function that can fail returns a `Result`.
- Every public item has documentation that says what it means, not what
  its name already says.
- Code does not read the clock or generate identifiers by itself; both
  are passed in.
- Formatting is `cargo fmt` with its defaults.

**SQL**

- Every statement is a named constant in the statement catalogue. A
  data-plane statement binds the tenant as its first parameter and
  restricts every table it touches by it.
- A new statement comes with its two-tenant isolation test.
- A released migration is never edited. The schema changes by a new file.
  The `policy` gate holds every released migration to the checksum in
  `tools/released-migrations.toml`.

**Texts and pages**

- A text a person reads comes from the catalogue, in both languages.
- A page is a page model and a render function, and passes the common
  document checks in every state.
- An address is built by the `links` module and nowhere else.

**The repository is public**

- Never commit a secret, a private path, the name or address of a real
  machine, or the e-mail address of a real person. Examples use the
  reserved names and address ranges (`example`, `192.0.2.0/24`). The
  `policy` gate checks this.
- Scratch files stay out of the repository. `target/` and `.wrangler/`
  are ignored by Git.

**Commits and changes**

- One purpose per commit. The message says what changes and why, in the
  imperative: "Add the account scope to the ticket query".
- Work for an RFC is handed in as a review request with its evidence;
  see [Process](./process.md). A contribution from outside the team
  arrives as a pull request; see
  [CONTRIBUTING.md](https://github.com/nabbisen/bevaring/blob/main/CONTRIBUTING.md).

## Recipes

**Add a page**

1. `gateway`: add the route to the route type, with its parser, its
   address and its pattern, and extend the route tests.
2. `backend`: add the use case. It takes the tenant scope and requires
   its permission first.
3. `platform-cloudflare`: add the statements it needs to the catalogue,
   with their isolation and meaning tests.
4. `i18n`: add the texts, in both languages.
5. `ui`: add the page model and its render function; run it through the
   document checks in every state.
6. `gateway`: connect route, use case and page in the handler; add
   pipeline tests for the page and for each refusal.
7. `tools/e2e.py`: add what only the real runtime can show.

**Change the schema**

1. Add `migrations/NNNN_words.sql` with the next number. Declare the
   plane of every new table in a comment before it. A file that has been
   released stays as it is.
2. Extend the statement catalogue and its tests. A statement holds its
   key if it is a sentence of the grammar written above the reader in
   `crates/platform-cloudflare/src/sql/tests.rs` and passes the three
   rules there. A form that the grammar does not have is added to it
   with the reason why the key still holds, by a handoff that says so.
3. Extend the demonstration data in `tools/seed.py` if the new records
   should be seen.

**Upgrade a pinned version**

1. Change `tools/versions.toml` and the files that repeat the version;
   the `policy` gate lists any that disagree.
2. Run every gate. For the platform unit (the `worker` crate,
   `worker-build`, Wrangler, the compatibility date) the end-to-end gate
   is the proof.
3. With the platform unit, read again what the new runtime opens, what
   it answers by itself, and which settings it takes from its
   environment. Bring `tools/serve.mjs`, the settings that
   `tools/common.py` pins and keeps out, the lists of the end-to-end
   gate (the number of listeners among them) and the
   [security design](../design/security.md#the-local-development-server)
   up to date. The gate fails when a listed answer or the number of
   listeners changes; it cannot see a setting or an address that is new.
   The script uses an interface of Wrangler that may change with any
   version
   ([ADR 0013](../adr/0013-local-server-through-the-runtimes-interface.md)).
   Read again, too, the ways in which the platform library hands out a
   database: in the pinned version they are two functions named `d1`, the
   general `get_binding` and the macro `query!`. The `policy` gate
   (`tools/checks/sql.py`) knows them by these names.
4. One upgrade per change, with what was observed.

**Add or change a workflow of the forge**

1. Pin every action by its full commit hash, and name the release it
   belongs to in a comment.
2. State the permissions once, for the whole workflow, and enter them in
   the list in `tools/checks/workflows.py` in the same change. The
   `policy` gate refuses a workflow that is not listed, and one that
   states anything else.
3. No workflow runs on `pull_request_target` or `workflow_run`.

## Troubleshooting

| Symptom | Cause and remedy |
|---|---|
| `… is not installed. Run: python3 -B tools/dev.py setup` | A pinned tool is missing or has another version. Run the command. |
| The build of `worker-build` fails in a cryptography crate | A system copy of that library in another version is being picked up. `setup` already builds the bundled sources; run it instead of `cargo install` by hand. |
| `dev: the Worker is not built` | Run `python3 -B tools/dev.py build`, or use `demo`. |
| The server does not start: the port is in use | Another server is running. Stop it, or pass `--port`. |
| A page shows "Sign-in required" locally | The browser is not signed in to this run of the server, or its session has ended. Open the sign-in link that the server printed when it started and press **Sign in**; a link of an earlier run no longer works. Stay at the address of the link, `127.0.0.1`: a browser that is signed in there is not signed in at `localhost`. |
| "The development user is not an active user in this database" | The local database is empty or was replaced. Run `python3 -B tools/dev.py seed`. With `--as inactive` this answer is the demonstration. |
| The server prints no sign-in link | It could not start. The server says why, and the tool ends with a failure at once. A server that says nothing for two minutes is stopped by the tool. |
| A change to the code does not show in the browser | The server serves what was built when it started. Run `python3 -B tools/dev.py build`, then start the server again and open the new link. |
| A gate waits a long time before it starts | The guard waits until the machine is cool and not busy. It says so while it waits. On a machine that other work keeps hot this can take many minutes. Run only the gates your change touches ([The gates](#the-gates)). |
| `setup` warns that the install scripts of `esbuild` and `workerd` were not run | Seen with npm 12. The pinned tools work without those scripts: the gates pass. Nothing needs to be done. |
| Every result says "Data may be out of date" | The demonstration data was loaded more than three days ago. The results show the state at that time, as they would for a source that stopped delivering. `python3 -B tools/dev.py seed` loads fresh data; `reset` deletes the database. |
