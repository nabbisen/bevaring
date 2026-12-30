# Changelog

Changes that matter to a person who uses or operates Bevaring. The form
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the
versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
as described in
[ADR 0010](./docs/src/adr/0010-versioning-and-releases.md). Before 1.0, a
milestone of the [roadmap](./ROADMAP.md) is a minor version. Tags have no
prefix.

## [Unreleased]

### Added

- **Every page says that this is a demonstration environment.** A notice
  at the top, in both languages and also on paper, says that sign-in here
  does not protect data as a real service would, and that real customer
  data must not be entered. While the link that skips to the main content
  has focus, it now stands below this notice and not over the page.

### Changed

- **The account page says the rule on unlinked tickets once.** Under "What
  this signal does not tell you", when support tickets of your
  organization are linked to no account, the page now states the rule and
  then their number, where it said the rule twice. In Japanese, no space
  stands between the two sentences any more.

### Security

- **The checks of the repository hold more.** They now refuse a statement
  that does not hold its organization or its person, SQL or a way to the
  database outside its one place, an IPv6 address of a real machine, and a
  colour outside the variables of the stylesheet.

## [0.1.0] - 2026-12-30

**"Foundation"**, the first release. It runs on a developer's machine
with fictional demonstration data and must not hold real customer data.
It is built and tested with the versions pinned in `tools/versions.toml`,
`Cargo.lock` and `package-lock.json`.

### Added

- **Organizations and access.** Organizations (tenants), users,
  memberships, five roles, three permissions for reading, and an account
  scope per membership: all accounts, or the assigned ones.
- **Start page.** The organizations of the signed-in person, with their
  role in each.
- **Account list.** The accounts a person may see, with the state of the
  signal and the open high-priority tickets at the start and at the end
  of the window. Says when the window ends, and how many tickets are not
  linked to an account.
- **Account page.** The signal with its state, a sentence of what was
  observed, when it was evaluated, how fresh the data is, how the rule
  decides, every ticket it counted and why, and what it does not tell;
  then the timeline of touchpoints, grouped by day.
- **The first signal**, `support.unresolved_high_priority_increase`,
  version 1: an increase of unresolved high-priority support tickets over
  the 14 days before support data was last received. It reports "cannot
  be evaluated" when there is no support data, and marks results on data
  older than 3 days as possibly out of date. A result changes only when
  new data arrives, never because time passed.
- **Japanese and English** for every page. The language follows the
  `lang` parameter of the address, then a remembered choice, then the
  browser's preference.
- **Development sign-in** for the local environment. The local server
  prints a sign-in link when it starts; the link carries a key that is
  made for that one run and signs in a demonstration user in the browser
  that opens it.
- **Demonstration data**: three fictional organizations that show a
  raised signal, stale data, and data that never arrived.
- **Local workflow**: `tools/dev.py` with `setup`, `demo`, `build`,
  `migrate`, `seed`, `serve` and `reset`.
- **Quality gates**: `tools/gate.py` with `policy`, `fmt`, `lint`,
  `test`, `docs`, `deny`, `wasm` and `e2e`, run identically in continuous
  integration.
- **Documentation**: the book under `docs/`, with the concept, the
  requirements, the design, thirteen decision records, and guides.

### Security

- No page is served without a signed-in person, and a request without
  one cannot find out which pages exist. The stylesheet and the icon are
  public files.
- Development sign-in needs all of these: the local environment, a
  development user and a key in the configuration of the run, a loopback
  host, and that key in the request. A page of another website that is
  open in the same browser cannot read the demonstration.
- An organization, an account or a record outside one's membership or
  scope is answered like one that does not exist.
- Every page of the application carries a content security policy that
  allows no script, and is never stored by a cache. This includes the
  answer to a request that cannot be read, and every answer of a server
  whose configuration cannot be used. The stylesheet and the icon are
  public files, which a browser may keep for five minutes.
- Log records contain no content of a request, and the key of development
  sign-in is written to no log and passed in no argument of a process.
- The local server listens on the loopback address `127.0.0.1` only. It
  is started without the runtime's debugger, its explorer of local data
  and its own log file, takes no setting from the shell it is started
  from, makes no request to another machine, and ends with the tool that
  started it.
- The built module names no directory of the machine that built it.

### Known limits

- Nothing can be changed through the pages: every request reads.
- The signal is evaluated when a page is requested. No result is stored.
- There is one kind of source, the demonstration data. Nothing is
  imported yet.
- Every time is shown in UTC.
- Development sign-in protects against pages of other websites. It does
  not separate the servers, the programs or the users of one machine: a
  browser sends the sign-in cookie, and with it the key, to every server
  on `127.0.0.1` that it visits. A local database holds fictional data
  only.
- On a developer's machine the platform's runtime answers a few addresses
  of its own by itself, without the headers of a page. None of them gives
  anything of an organization.
- The local server serves what was built when it started. It does not
  load a change by itself: after a build it is started again.
- If the tool that started the local server and the server's own main
  process are both ended by force, the runtime below them goes on
  serving until it is ended by hand.
- The pages were measured and looked at in one browser engine, Chromium.
  No gate renders them, and other browsers have not been tried.
- Built and tested on Linux only: on a developer's machine and on the
  runner of continuous integration. Other systems have not been tried.
- Not proven yet: everything that needs a hosted environment, and use
  with a screen reader by a person. The
  [validation record](./docs/src/design/validation.md) lists what was
  proven and what was not.

### Migrations

- `0001_foundation` creates the schema. There is nothing to upgrade from.
  From this release on that file is never edited, and a gate holds it
  to its checksum.
- The local database is the only database there is, and it holds nothing
  that cannot be made again: `python3 -B tools/dev.py reset` removes it,
  and `python3 -B tools/dev.py demo` creates it.
