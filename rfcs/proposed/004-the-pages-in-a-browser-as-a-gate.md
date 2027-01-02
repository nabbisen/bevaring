# RFC 004 — The pages in a browser, as a gate

**Status.** Proposed. It is not ready to be approved: see
"[What is tried before this RFC is accepted](#what-is-tried-before-this-rfc-is-accepted)".
**Tracks.** Milestone 0.2.0 of the [roadmap](../../ROADMAP.md), exit
criterion 12. Requirements
[UX-A11Y-09](../../docs/src/requirements/functional.md) (zoom and text
spacing) and
[UX-I18N-05](../../docs/src/requirements/functional.md) (a translated
text makes no assumption about layout).
**Touches.** The tools: a ninth gate, `pages` (`tools/gate.py`, a new
`tools/pages.py`), one list that it shares with the end-to-end gate
(`tools/e2e.py`), what `tools/dev.py setup` installs,
`tools/versions.toml`, and one more rule of the `policy` gate
(`tools/checks/hygiene.py`). The documents that describe the gates. No
crate and no schema. The stylesheet and the message catalogue only
where the gate finds a defect in them
("[Rollout](#rollout-and-compatibility)").
**Approval.** The project owner. The gate brings a browser and three
fonts to every place where the gates run: files that are not ours, that
are downloaded and not committed. The roadmap names this as a new
dependency of continuous integration. The browser is used under the
terms of its maker, which is a decision for the owner
("[Open questions](#open-questions)").

## Summary

A ninth gate, `pages`, lays out every page of the product in a browser,
in both languages and at four widths. It fails when a page scrolls or is
cut sideways, when a word is broken that fits its line, or when a
Japanese heading is broken inside a phrase. It also fails when what it
measured was not the page it asked for. It runs with one build of one
browser and one set of fonts, both pinned, because the lines of a page
depend on both.

## Motivation

The rules of the
[interface design](../../docs/src/design/ui.md#narrow-windows-and-large-text)
for narrow windows live in the stylesheet, and whether a page keeps
them shows only where a browser lays it out. No gate does that. Twice a
look in a browser found what every test had passed:

- before the release of 0.1.0, words broken between their letters in 16
  of 32 views, and tables that shrank where they should scroll
  ([validation record](../../docs/src/design/validation.md), Run 5);
- in unit 002-03, a Japanese heading broken inside a word, and a notice
  that had been broken so since unit 002-01 without anybody seeing it.

Each was found by a person who happened to look. The import of 0.2.0
adds the first pages with forms that a person fills in, and with them
the first answers to a form that holds mistakes. They should be born
under a gate.

## Scope

1. The gate `pages`: its rules, its measures, and the views it lays out.
2. A pinned browser and pinned fonts, installed by `tools/dev.py setup`
   under `.tools/`, each with a checksum.
3. Documents of the gate's own, by which every measure is seen to find
   its defect **at every run**.
4. One list of what the Worker can be made to answer, shared by this
   gate and the end-to-end gate, so that an answer that no view shows is
   noticed.
5. A rule of the `policy` gate against committing a downloaded file.
6. The documents ("[Rollout](#rollout-and-compatibility)").

## Non-scope

- **A second browser engine, and a device.** Before the pilot, where the
  validation record has them.
- **A person, and assistive technology.** Milestone 0.5.0.
- **Pictures compared with pictures.** See the alternatives.
- **Colour.** The `policy` gate holds the contrast of the stylesheet.
- **Paper.** A printed page is looked at before a release, with the
  other things that
  [ADR 0016](../../docs/src/adr/0016-which-gates-run-where.md) leaves to
  a look in a browser; nothing of it is measured by this gate.
- **The size of a button and other targets.** The third thing that a
  look in a browser found (unit 002-03: a button smaller than the text
  around it). A rule for it belongs in this gate and is proposed with
  the first form that a person fills in. Until then it is looked at.

## Design

### What the gate holds

Four rules. Each is stated first as a person would say it, and then as
the quantities that the gate compares, so that the measure can be built
from this text.

**Two words that the measures share.**

- *The block* of a text is its nearest ancestor that is not laid out in
  a line: not an inline element. *The room* of a block is the width of
  its content box, in fractions of a pixel.
- *A character begins a line* when its middle lies below the bottom of
  the character before it. This sentence is here because both errors
  that the trial found in the measures were errors of it
  ("[What was tried](#what-was-tried)", row 21).

#### L1. Nothing scrolls or is cut sideways, except a region that is made for it

1. The document is not wider than the window.
2. No box holds content wider than itself (its scroll width against its
   own width), whether it scrolls, cuts, or lets the content stick out.
   Two exceptions:
   - a field of a form (`input`, `textarea`, `select`), which scrolls
     its own value;
   - a region as the interface design describes it: an element with
     `role="region"` and `tabindex="0"`, a name that exists
     (`aria-label`, or `aria-labelledby` that points at an element with
     text), and a horizontal overflow that scrolls.
3. No text lies outside the window, unless it is inside one of the two.

#### L2. A line ends inside a word only where the word does not fit its line

A "word" is not decided by the gate. It is whatever the rules of the
language and the stylesheet keep whole: a word of Latin letters, also
with accents and across two elements; a number with its separators; an
identifier with its underscores; a date or a Japanese phrase in a cell
of a table, which the stylesheet keeps whole. The gate asks the browser
twice.

1. **Where may a line end?** For each block, the gate lays out a copy of
   the block's own inline content in a box of no width, in which the
   browser may not break inside a word (`overflow-wrap: normal`; a
   `word-break` that breaks everywhere is set back to `normal`). Every
   place where a line may end then ends one. A line of the real page
   that ends at another place ends inside a word. If the copy does not
   hold the same text as the block, the gate fails and says that it
   cannot read the block.
2. **Did the word fit?** For each such place, the gate lays out the
   whole page once more with the same two permissions taken away. If the
   word then reaches beyond the room of its block, it did not fit its
   line: it is *excused*. If it does not, it was broken although it
   fits: a finding.

The second layout is of the whole page because a column of a table can
shrink to fit a broken word. That is how the defect of Run 5 looked: no
box was too narrow for its word, because every box had shrunk.

**What is excused is part of the result.** A box that is narrow for
another reason, a fixed width or a part of a row that may shrink to
nothing, excuses every word in it. So each row of the table of views
names the texts that may be excused in it: today the identifier of a
rule at 320, and the long names of the rows with long names. A word
that is excused and not named fails the view.

Running Japanese text may end a line between any two characters. L2
finds nothing there; that is L3.

Exit criterion 12 says "when a word of Latin letters or digits is
broken", without the exception for a word that does not fit. The
exception is the rule of the interface design. The criterion is to say
so ("[Open questions](#open-questions)").

#### L3. A Japanese heading is not broken inside a phrase

Keeping a phrase whole is something this browser engine can be asked to
do (`word-break: auto-phrase`). When a phrase is longer than its line,
the engine gives up and breaks the line as it breaks any Japanese text.
The lines alone do not show that: the break can fall where a dictionary
has a word. One number shows it.

1. **Every heading asks for phrases.** Each `h1` to `h6`, and every
   element inside it, computes `word-break: auto-phrase`. This is asked
   of every heading in both languages: a heading of an English page can
   hold a Japanese name.
2. **Every phrase fits.** For each outermost element that asks for
   phrases and holds Japanese text, the gate lays out a copy that is as
   narrow as its content allows with phrases whole. That width is the
   width of its longest phrase. It is not above the room of the
   element's block.

- The second half is measured with the spacing of the stylesheet, and
  not in the views with wider text spacing. Wider spacing may break a
  phrase; it loses no content.
- A heading that a row of the table marks as a name of the
  demonstration data is asked for the first half only. Nobody can
  reword a name.
- When the copy cannot be as narrow as the room even without phrases,
  because a word of Latin letters is wider, L3 does not judge the
  element. L2 does.
- L3 holds wherever the stylesheet asks for phrases. Today that is the
  headings and, with unit 002-04 of RFC 002, the notice of the
  environment. The criterion names headings; the gate holds what the
  stylesheet promises.
- "Heading" means `h1` to `h6` here. The heading of a column of a table
  is judged by L2.
- The exit criterion says "in the browser that the gate runs". To the
  architect's knowledge the other two engines cannot keep phrases yet;
  this was not tried.

#### L4. What was measured was the page, drawn with the pinned fonts

1. Each view is answered with the status that its row names, and its
   document declares the language that was asked for.
2. The stylesheet of the local server was applied to it.
3. The Worker logged the request with the route and the outcome that the
   row names. The gate reads the log after a server has stopped and
   matches its records to its requests by their order.
4. Once per run, a document of the gate's own holds one known text for
   each pinned font. Each is as wide as the gate knows it to be with
   that font, and the browser names that font for it. The width decides,
   and not the name: the browser gives the same name to another file of
   the same family.

### What the gate does not hold

| Not held | Why | Where it is held |
|---|---|---|
| The lines of a page in another engine, and with other fonts than the pinned ones. A reader's machine has its own | One engine and one set of fonts is what can be the same in two places | A second engine and a device, before the pilot |
| A character that none of the pinned fonts has | It is drawn as a box and measured as one. The second reader found every character of the catalogue, the pages and the demonstration data in the pinned fonts | A name from a customer's system can hold one |
| A name from a customer's system that is longer than its line | It is broken as the interface design says. The gate sees the demonstration data only | The rows with long names show that such a name breaks and nothing scrolls |
| Content that is cut at the start of a box, and a cut of less than a pixel | L1 reads how far content reaches beyond the end of a box | Looked at |
| Text that is hidden from sight and left for a screen reader | The product has none. L1 would report the usual way to do it | The unit that adds such text adds the exception, with a document of the gate's own |
| Japanese text that is no heading and is broken inside a phrase: running text, the heading of a column | Japanese text breaks between characters in every browser; the stylesheet asks for phrases in headings and in the notice | The interface design says so |
| A variant of a page that depends on data and is in no row of the table | The gate lays out what its table asks for | The review of the unit that builds the variant asks for the row |
| An outcome that no request can cause: today `error`, the answer to a defect | No run can make the Worker log it | Its page is built by the tests of the crate that renders it |
| The same verdict on every day | The demonstration data is dated from the day of the run, and a date is text with a width | The gate's own documents are the same on every day |
| A page at a width between the four | | Looked at before a release |
| Anything that is not the place of a line: colour, focus, the order of reading, paper, the size of a target | | Non-scope, above |

### Which views

A view is a row of a table, a language, a width and a spacing.

**The table** is part of the gate. A row is one page as a client gets
it:

- the server it needs: which demonstration user, on which database,
  with which configuration. The end-to-end gate names these already
  (its runs); the gate uses the same ones and starts each once;
- the request: the method, the address, the fields, signed in or not. A
  row may take fields from a form of an earlier answer of the same
  server, as the end-to-end gate does. The anti-forgery token of unit
  002-04 is such a field;
- what is expected: the status, the route and the outcome of the log,
  which heading is a name, and which texts may be excused by L2.

The gate sends the request as a client, as the end-to-end gate does,
and hands the answered document to the browser
("[How a page reaches the browser](#how-a-page-reaches-the-browser)").
So a view can be the answer to a form, a refusal, or the page of an
error, and not only what a link leads to. The browser sends no form.

**An answer that redirects has no view.** A browser never shows its
document. Every answer to a `POST` that does not redirect says that
nothing was changed, or that it could not be confirmed
([RFC 002](../accepted/002-changing-state-safely.md)). So asking for a
row once in each language changes nothing that a later row reads.

**Both languages.** Every row is asked for in Japanese and in English.

**Four widths.** 1280, 640, 400 and 320 CSS pixels, as Run 5 measured.
320 is also what a window of 1280 shows at four times the size of its
text. The interface design names no widths today; it is to name these.

**Spacing.** As the stylesheet says; and, at 320 and at 1280, with the
text spacing of WCAG 1.4.12.

**Long names.** Some rows run on a copy of the demonstration database
with long names, as Run 5 had them: names of 60 to 70 letters without a
space, and a long address. A Japanese name that is longer than a line
of a heading is added.

**That the table is complete** is held by one list and two gates.

- The list holds every pair of a route and an outcome that a server of
  a run can be made to log. Each pair is marked: it has a view, or it
  redirects. The list lives in the tools, and both gates read it.
- The end-to-end gate fails when a server of any of its runs logs a
  pair that is not in the list. So a unit that adds a page or an answer
  must add it to the list.
- The `pages` gate fails when a pair that has a view was not laid out,
  and when one of its own servers logs a pair that the list does not
  hold. So an entry of the list needs a row.

A page that no scenario of the end-to-end gate ever asks for is in
neither. That is a hole of the end-to-end gate, and reviews ask for its
scenarios already.

### How a page reaches the browser

The browser is asked to open the address of the view. The gate answers
that one request itself, through the debugging protocol, with the
status, the document and the header fields that the Worker gave the
client. Four fields are not handed on: `Set-Cookie`, `Content-Length`,
`Transfer-Encoding` and `Connection`. The stylesheet is then fetched
from the local server by the browser. So the page is laid out at its
own address, under its own content security policy, whatever request
produced it, and the browser holds no session.

### The browser and the fonts

**One build of one browser, and one set of fonts, everywhere.**

- The browser is the headless shell of Chrome for Testing for 64-bit
  Linux on x86, by its exact version. `tools/versions.toml` holds the
  version, the SHA-256 of the archive, and one digest over every file of
  the unpacked directory.
- The fonts are Noto Sans, Noto Sans JP and Noto Sans Mono, under the
  SIL Open Font License: one file each, at an address that names one
  revision, each with its SHA-256. One font for each kind of text that
  the stylesheet asks for: Latin, Japanese, and the monospaced face, in
  which the stylesheet sets the reference of an error.
- The gate starts the browser with a font configuration of its own. It
  names the directory of the three fonts and no other, and it names the
  font for each generic name that the stylesheet uses. Naming the
  directory is not enough: with a monospaced font in the directory and
  no such line, a monospaced text was still drawn with the Latin font.
- Nothing of this is committed, and nothing of it is part of the
  product. The product names no font file; it asks the reader's system
  for its own.

Why pinned: the trial gave other lines for the same page with the fonts
of the machine than with the pinned ones, and two builds of the same
version chose different fonts of the machine for Japanese text
("[What was tried](#what-was-tried)", rows 11 and 12). The runner of
continuous integration brings a browser of its own that changes from
week to week, and no Japanese font that anybody chose.

**Upgrading** the browser or a font is one change of
`tools/versions.toml`, made in the upkeep at the start of a milestone,
with this gate as its proof.

### Installing, and what is checked at every run

- **One platform.** The gate runs on 64-bit Linux on x86: what
  continuous integration runs, and where its maker's build and the font
  configuration exist. On another system, `tools/dev.py setup` installs
  the rest and says that this gate cannot run there, and
  `tools/gate.py pages` fails with the same sentence. It never prints
  that it passed. A run of every gate cannot succeed on such a system;
  continuous integration is the full matrix, as it is for every gate.
- **Downloading.** `setup` fetches each file with the standard library
  from the address in `tools/versions.toml`, and refuses a file with
  another checksum. Without a network, or when a maker's address does
  not answer, `setup` fails and names the file and the address. In
  continuous integration that fails every gate of that push, on a run
  that finds no cache. The gate itself never downloads.
- **Unpacking.** Into a new directory beside the target, which is moved
  into place when it is complete. An entry of the archive with a path
  that leaves the directory, or a link, is refused. `setup` sets the
  modes: the standard library does not apply the ones that the archive
  records. The archive is not kept.
- **What is present.** The rule of the development guide that a tool on
  the path in the pinned version is used as it is does not hold for the
  browser and the fonts. Only the files under `.tools/` are used. At the
  start of every run the gate computes the digest over every file of
  the browser's directory and the SHA-256 of each font, and fails when
  one differs from `tools/versions.toml`. So a directory restored from
  a cache is compared, too.
- **Libraries of the machine.** The build needs libraries that a
  desktop system has. `setup` starts the browser once. When it does not
  start, `setup` fails and names the libraries that are missing. It
  installs nothing with the rights of an administrator.
- **The cache** of the workflow is keyed by `tools/versions.toml`
  already, so a new pin is a new cache. The directory grows by about
  300 MB.
- **The checksum of the archive.** Its maker publishes none. The value
  in the table below is of the file as it arrived at the architect's
  machine; the download on the runner, before acceptance, is the second
  witness.
- **Not committed.** `.gitignore` ignores `.tools/`. Because care is not
  a rule, the `policy` gate refuses a tracked file under `.tools/`, and
  a tracked file anywhere that begins as a program, an archive or a
  font does. It reads the first bytes, not the name. What it does not
  see: a data file of the browser that is copied elsewhere.

### The sandbox of the browser

The gate starts the browser with its sandbox, and has no switch to
start it without. Where the system refuses the sandbox, the gate fails
and says so.

A runner of the kind that continuous integration uses is known to
refuse the sandbox to a program that the system did not install.
Whether this one does is not known, and the architect's machine is not
of that kind. It is tried before this RFC is accepted.

If the runner refuses, this RFC decides nothing in advance. There are
three ways, and the owner chooses with the result of the trial in hand:

| Way | What it costs |
|---|---|
| A step of the workflow lifts the restriction of the runner for its job | It needs the rights of an administrator on the runner, holds for every step of the job, and the workflow says of itself that it decides nothing |
| A step of the workflow permits the one program, by its path | The same rights, for the browser alone |
| The browser runs without its sandbox on the runner | The gate means one thing on a developer's machine and another in continuous integration, which [ADR 0012](../../docs/src/adr/0012-quality-gates-as-code.md) exists to prevent |

A developer's machine that refuses the sandbox cannot run this gate.
Continuous integration runs it.

### How the browser is driven

By its debugging protocol over a pipe that only the gate holds, with
the standard library of Python. No port is opened. The profile of the
browser is a directory of the run and is removed.

Every name is made unresolvable on the command line of the browser, the
loopback address excepted. The pages hold no script, and the gate runs
its measures through the protocol, which the content security policy of
the pages does not concern.

The gate stops what it started, as the end-to-end gate does, and checks
that nothing of it is left.

### The measures prove themselves at every run

Before it reads a page of the product, the gate lays out small
documents of its own, which carry the product's stylesheet. Some are
sound, and no measure may find anything in them. Each of the others has
one defect, and the measure for it, and no other, must find it. The
trial has 32 such documents; they are listed in
"[Tests and evidence](#tests-and-evidence)".

For the fonts, the gate starts the browser a second time with a
configuration that lacks the Japanese font, and must then fail its own
document.

So a new version of the browser that lays out or measures differently
fails the gate by the gate's own documents, and the failure says which
measure no longer sees its defect.

The documents are no proof that a measure is right. Two errors of the
measures passed every document that existed then, and were found by the
product and by a reader. Each error that is found becomes a document.

### What a failure says

The name of the row, the language, the width and the spacing; the rule;
and the place: the box, the word with the place of the break, or the
heading with its width and its room. The gate prints texts of the
demonstration data, which is fictional and committed. It prints the
path of an address and never what follows the question mark: the
address of the page that offers to sign in holds the key of the run.

### Where it runs, and how long

`tools/gate.py pages`, after `e2e`, on the Worker that `wasm` built. The
development guide gets a row: whoever changes what the Worker serves, or
the gate itself, runs it before the push.

In the trial, one server, 14 rows in two languages and 168 views took
between 1.6 and 1.8 seconds beside the start of the server: the
requests of the client, the layouts and the measures. The gate will
start a server for each configuration of its table; the end-to-end gate
starts fifteen. The second unit reports the time of the whole gate.

### What was tried

Two trials, on 2027-01-02, both driven over a pipe with the standard
library. The programs of the trials and their outputs are not in the
repository.

**The first trial**, with Chromium 159 and the fonts of the architect's
machine, on the product at commit `2644a62`, with a first form of the
measures:

| | Tried | Result |
|---|---|---|
| 1 | Seven pages, two languages, four widths, three times over: 168 views | 3.3 seconds. This is not a time of the gate |
| 2 | The product as it is, for Japanese text | 18 findings: the heading of the page that offers to sign in, the heading of the signal on the account page, and the notice of the environment on every page, at 320 and at 640 |
| 3 | The same with the rule for phrases that unit 002-04 of RFC 002 adds | No finding |
| 4 | Reading the phrases of a heading from a copy that is one pixel wide | **Does not work.** In a box that narrow the browser gives up phrases and breaks between characters |

**The second trial**, with the pinned build and the pinned fonts,
downloaded with the owner's permission. The design was read twice by
readers that did not write it; what they ran themselves is named as
theirs.

| | Tried | Result |
|---|---|---|
| 5 | The headless shell of Chrome for Testing 159.0.8154.112 | It runs from a directory of the working copy, with no right of an administrator, and no library was missing on this machine. Fourteen documents, from the start of the browser to its end: 0.2 seconds, and about 1 second with the Chromium of the machine |
| 6 | Its sandbox on this machine | The process that renders a page runs under the system-call filter; the first reader found it in namespaces of its own as well. This machine is not of the kind that refuses the sandbox, so this says nothing about the runner |
| 7 | Fonts from one named directory only | Five generic names and a font that this machine has, asked for by its name, were drawn by the pinned fonts. The build is linked to no font library of the machine |
| 8 | A monospaced font in the directory | Found by the first reader: not drawn until the configuration names it for the generic names (a monospaced text is 214 pixels wide without that line and 248 with it). Tried with the monospaced Noto font of this machine; the pinned file was not downloaded yet |
| 9 | A font taken away, and an empty directory | Without the Japanese font: the browser names the Latin font for the Japanese text, and a line of seven characters is 70 pixels wide where it should be 112. With no font: it names no font and every text is 0 pixels wide |
| 10 | The weights of the variable fonts | Applied: a Latin text is 98, 110 and 117 pixels wide at the weights 100, 400 and 700. The browser names the Japanese font by its lightest style at every weight |
| 11 | Do fonts change the lines? | Yes. The same build gives other lines for the same documents with the fonts of this machine than with the pinned ones: the identifier of a rule is broken at 320 with the pinned Latin font and fits with the one of this machine, and the browser names both "Noto Sans" |
| 12 | Do two builds agree? | With the pinned fonts, the headless shell and the Chromium of this machine, of the same version, gave the same lines in 12 views. With the fonts of this machine they chose different fonts for Japanese text |
| 13 | A name outside | The browser refused it and named the reason: the name is not resolved. The first reader found the same for four other ways to write an address of the machine, that the loopback address opens, and that a file of the machine opens when the browser is asked for one. An address of another machine by its number was not tried. The gate asks for addresses of the local server only |
| 14 | L1, L2 and L3 on 32 documents | Each of the 20 defects was found by its rule and by no other; nothing was found in the 12 sound documents. The measures of the trial lack three things that this RFC states: the names of what may be excused, the exception of L3 for a name, and L4 |
| 15 | The narrowest width with phrases whole, against the room | Right for ten headings: three do not fit at 320, seven do |
| 16 | Asking the browser, place by place, whether a place lies between two phrases | **Does not work.** As soon as a phrase cannot fit, the browser breaks anywhere |
| 17 | A page handed to the browser at its own address, as the Worker answered a client | Done for 14 rows, among them three answers to a form (403, 415, 405), a page that does not exist and the page of somebody who is not signed in. The trial did not check that the stylesheet was applied; it follows from the results of rows 18 and 19 only |
| 18 | The product at commit `773044b`, one server and one user: 14 rows, two languages, the four widths, and the spacing views at 320 and 1280: 168 views | As it is: a finding in every view, 696 in all, each of one kind: a heading does not ask for phrases. With the one rule that unit 002-04 adds to the stylesheet: no finding in 168 views. L2 excused one text, the identifier of a rule at 320. The monospaced font was the one of this machine (row 8). The rows with long names, and the servers of the other users, were not laid out |
| 19 | A defect planted in the product's stylesheet, beside that rule | Breaking anywhere, on the whole page (the defect of Run 5): 636 findings, all of L2, in 36 views; and L2 excused three words that no row would name. The region of a table made not to scroll: 518 findings, all of L1, in 38 views |
| 20 | Unpacking the archive with the standard library, as the design says | 287 files, no entry refused; with the modes set, the program starts and names its version |
| 21 | Errors of the measures themselves | Two, both in how the start of a line is found. The first was found by the product (row 18): sound texts were reported, each after a line of one character. The second by the second reader: after the correction, a word broken in a first heading was not seen at all. The readers found four more: a row with words of its own beside an element was reported; a word a fraction of a pixel wider than its line was reported; a Japanese table whose columns shrink was not seen; a part of a line that asks for phrases was not judged. Each is corrected and is one of the 32 documents, except the fraction of a pixel, for which the trial has none |

The files of the second trial, so that another trial uses the same:

| File | From | Bytes | SHA-256 |
|---|---|---|---|
| `chrome-headless-shell-linux64.zip`, 159.0.8154.112 | The maker's storage for Chrome for Testing | 131,970,436 | `698e182d4e1144476a76e1453057a7cd8b4a5532270ff8813942df620b02a802` |
| The 287 files of that archive, as one digest: the SHA-256 over each path and the SHA-256 of its file, in the order of the paths | | | `935bdb025df33bb4e3ac34104f82e0a7005059926bf7923f068006e366726890` |
| `NotoSansJP[wght].ttf` | The repository google/fonts, revision `66a36c8c94b1a5d992ee4e7f392fccfe4945767c` | 9,589,900 | `c2f3b4d463500a2ddcd3849cded1fceeb9fd6d1c32e6cbecd568453ba50fc68f` |
| `NotoSans[wdth,wght].ttf` | The same revision | 2,049,096 | `bfb7bb691513f12e734dc346c03a03f784912432d7e3fa8e56efcf906fe86b3d` |
| `NotoSansMono[wdth,wght].ttf` | The same revision | 1,708,408, as the repository lists it | Not downloaded |

### What is tried before this RFC is accepted

The roadmap's standard is that an RFC rests on what was tried, as RFC
002 does. This one does not yet. Open, in this order:

| | To try | Needs |
|---|---|---|
| 1 | The pinned monospaced font: row 8 with the pinned file, and its checksum | The owner's permission to download one file |
| 2 | The rows with long names, and the exception of L3 for a name | Nothing |
| 3 | L4 as stated: the records of the log matched to the requests by their order, the known widths of the fonts, and that the stylesheet was applied | Nothing |
| 4 | The names of what L2 may excuse, on the product | Nothing |
| 5 | On the runner of continuous integration: that the four files arrive there with these checksums; that the pinned build starts with its sandbox; and that the gate's own documents give the same lines there, character for character | The owner's consent to a branch of the trial and a pull request that is closed without being merged. The team shares one trunk, and a trial that fails must not be on it |
| 6 | A third reading by a reader that did not write the design | Nothing |

### Alternatives that were considered

| Alternative | Why not |
|---|---|
| The browser that the machine happens to have | Two machines, two answers. The runner's browser changes without a commit |
| A library that drives browsers, with its own downloader | A tree of packages for what a pipe and the standard library do, and a download that the project does not check |
| The whole browser of the same maker in the place of its headless shell | A larger archive and more libraries of the machine, for the same engine. Not tried |
| A container image, pinned by its digest, that holds browser and fonts | Every developer's machine would need a container runtime, and installing one needs the rights of an administrator |
| Pictures compared with stored pictures | A picture changes with every pixel and says nothing about words. It fails for reasons that are no defect, and people learn to approve the new picture |
| Measuring the stylesheet without a browser | That is what the project had. Every finding of the motivation came from a browser |
| The gate follows the links of the pages in the browser | It reaches no answer to a form, no refusal and no error, and a link that disappears takes its page out of the gate without a failure |
| The end-to-end gate keeps the documents it reads, and this gate lays them out | Its scenarios ask in one language mostly, and asking again in the other changes what they count |
| Two engines now | The second engine cannot keep phrases, so L3 would hold in one only; and the pilot is the point at which a second engine is owed |
| The fonts of the machine, with a list of those that are accepted | A list of fonts is a list of layouts. One set is one answer |

## Security, privacy and tenancy

The gate adds no flow of data to the product. The threat model of the
product does not change. Two things are added to the places where the
gates run:

- **Files that are downloaded.** Each is taken from its maker's own
  address and refused unless its checksum is the one in
  `tools/versions.toml`. A change of a checksum is a change of that
  file, in a commit, read by a reviewer. Every file that the browser
  runs or reads of its own, and each font, is compared again at every
  run.
- **A browser that runs.** It is given the pages of the local server
  and nothing else, holds no session, and is gone with the run. It keeps
  its sandbox.

The workflow of continuous integration is given no secret and no
permission by this RFC. Whether a setting of the runner is changed for
the sandbox is not decided here
("[The sandbox of the browser](#the-sandbox-of-the-browser)").

The key of a run is never printed: see
"[What a failure says](#what-a-failure-says)".

## Accessibility and localization

The gate holds, for every page and from now on, three of the rules that
make a page readable in a narrow window, with wider text spacing, and
in Japanese. It does not say that a page is accessible. What a person
with a screen reader meets, and what a second engine shows, stay owed
where the roadmap has them.

L3 has a consequence for the message catalogue. A Japanese heading must
be worded so that each of its phrases fits the room that a heading has
in a window of 320 pixels: 280 pixels, which is ten characters of a
first heading. Unit 002-04 met this already: 「サインアウトしています」
does not fit, and the page says 「サインアウト済みです」.

## Tests and evidence

| Level | Proves |
|---|---|
| The gate's own documents, at every run | Each measure finds its defect and no other, and finds nothing in a sound document |
| The gate on the product | Every view keeps L1 to L4 |
| The list, in both gates | A pair of a route and an outcome that has a view and is shown by none fails a gate |
| Planted by the second unit, once, and shown to the reviewer | In the stylesheet: a rule taken away for each of L1, L2 and L3, and the gate fails. In the table: a row taken away, and the gate fails. In the list: an entry taken away, and the end-to-end gate fails. Under `.tools/`: a file forced into git, and the `policy` gate fails |
| Two places | The gate's own documents give the same lines on a developer's machine and in continuous integration. For the product, the numbers of rows and views are the same; its verdict can differ with the day ("[What the gate does not hold](#what-the-gate-does-not-hold)") |

The gate's own documents hold at least the 32 of the trial.

- **Sound (12).** An English page with a table in its region. A
  Japanese page. A Japanese table in its region. The identifier of a
  rule that is longer than its line. A monospaced reference with wider
  spacing. A number longer than its line. A long name in a heading. A
  heading with a smaller part. A heading in a row with another thing. A
  line of one letter between two lines. A label that is a row, with
  words of its own beside an element. A field with a value longer than
  the field, and a text area.
- **L1 (6).** An element wider than the window. A text cut by its box. A
  wide box inside a box that hides it. A table without its region. A
  region without a name. A bar that is fixed and wider than the window.
- **L2 (8).** Words broken between letters. Columns that shrink and
  break their headings. The same in a Japanese table. A word with an
  accent. A word of two elements. A number. A word broken in a first
  heading, and in a second heading.
- **L3 (6).** A heading without the rule. The same where it fits in one
  line. A part of a heading without the rule. A phrase longer than its
  line. The same where the break falls on a word of the dictionary. A
  part of a line that asks for phrases and holds one that is too long.

A reviewer is shown the output of the gate in both places, the planted
defects with what failed, and the time the gate takes.

## Rollout and compatibility

- **Order.** The gate needs the rule for phrases that unit 002-04 of
  RFC 002 adds to the stylesheet. Without it L3 fails on every page of
  the product. This RFC is built after that unit.
- **Two units.** The first brings the browser and the fonts to both
  places, with the gate's own documents and no page of the product. The
  second holds the table and the list and lays out the product.
- **When the gate finds a defect in the product.** The second unit
  corrects it where the correction is a rule of the stylesheet or a
  wording of the catalogue, and shows each to the reviewer. Anything
  else it reports. In the trial, the product with the rule of unit
  002-04 had no finding (row 18).
- **`tools/dev.py setup`** installs the browser and the fonts as well. A
  developer who has set up before runs it once again.
- **Before a release**, the pages are no longer measured by hand for
  what the gate holds. They are still looked at, and paper is.
- **Documents.** The testing page gets a ninth gate and what it does
  not hold. The interface design names the four widths and says which of
  its rules a gate holds. The development guide gets the platform, the
  new row of "You changed / Run before the push", and how a row and an
  entry of the list are added. ADR 0012 gets the ninth gate, and says
  that this one gate runs on one platform and uses two things that are
  not the standard library: a browser and fonts. ADR 0016 says that a
  gate now does what its point 4 left to a look. The validation record
  gets a run. The exit criterion gets its exception.

## Open questions

| Question | Who decides | What it blocks | State |
|---|---|---|---|
| The approval of this RFC | The project owner | Both units | Not asked yet: the trials above come first |
| The terms of the browser. The build is Google's, and its own note says: "See the Terms of Service". The project would download and run it, on developers' machines and in continuous integration, and would not pass it on. The alternative is a build of the open-source engine from another maker, which was not looked at | The project owner | The trial on the runner, and the first unit | Open |
| Consent to try on the runner with a branch and a pull request that is closed without being merged | The project owner | Point 5 of what is tried before acceptance | Open |
| Permission to download the monospaced font | The project owner | Point 1 of what is tried before acceptance | Open |
| What is done if the runner refuses the sandbox | The project owner, with the result of the trial | The first unit | Open; three ways are named |
| Exit criterion 12 gets the exception of the interface design: "a word … is broken although it fits its line" | The project owner, who confirmed its wording | Nothing: the gate holds the rule of the interface design either way | Open |
| A rule for the size of buttons and other targets | The architect proposes | Nothing of this RFC | With the first form that a person fills in |
