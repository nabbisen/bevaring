# RFC 004 — The pages in a browser, as a gate

**Status.** Proposed.
**Tracks.** Milestone 0.2.0 of the [roadmap](../../ROADMAP.md), exit
criterion 12. Requirements
[UX-A11Y-09](../../docs/src/requirements/functional.md) (zoom and text
spacing) and
[UX-I18N-05](../../docs/src/requirements/functional.md) (a translated
text makes no assumption about layout).
**Touches.** The tools: a ninth gate (`tools/gate.py`, a new
`tools/layout.py`), what `tools/dev.py setup` installs,
`tools/versions.toml` and the check of the `policy` gate that compares
with it. The documents that describe the gates. No crate, no schema and
no page of the product.
**Approval.** The project owner. The gate brings a browser and two
fonts to every place where the gates run: files that are not ours, that
are downloaded and not committed. The roadmap names this as a new
dependency of continuous integration.

## Summary

A ninth gate, `layout`, opens every page of the product in a browser, in
both languages and at the four widths of the interface design, and
fails when a page scrolls sideways, when a word of Latin letters or
digits is broken, or when a Japanese heading is broken inside a phrase.
It runs with one browser build and one set of fonts that are pinned, so
that it says the same on a developer's machine and in continuous
integration.

## Motivation

The rules of the
[interface design](../../docs/src/design/ui.md#narrow-windows-and-large-text)
for narrow windows live in the stylesheet, and whether a page keeps
them shows only where a browser lays it out. No gate does that. Three
times a look in a browser found what every test had passed:

- before the release of 0.1.0, words broken between their letters in 16
  of 32 views, and tables that shrank where they should scroll
  ([validation record](../../docs/src/design/validation.md), Run 5);
- in unit 002-03, a Japanese heading broken inside a word, and a notice
  that had been broken so since unit 002-01 without anybody seeing it;
- in the same unit, a button that is smaller than the text around it.

Each was found by a person who happened to look. The import of 0.2.0
adds the first pages with forms that a person fills in. They should be
born under a gate.

## Scope

1. The gate `layout`, with its rules and the views it lays out.
2. A pinned browser and pinned fonts, installed by `tools/dev.py setup`
   under `.tools/`, each with a checksum.
3. The measures of the gate, each shown to fail on a defect, **at every
   run**.
4. The documents: the testing page, the interface design, the
   development guide; a run of the validation record.

## Non-scope

- **A second browser engine, and a device.** They stay where the
  validation record has them: before the pilot.
- **A person, and assistive technology.** Milestone 0.5.0.
- **Pictures compared with pictures.** See the alternatives.
- **Colour.** The `policy` gate holds the contrast of the stylesheet.
- **Paper.**
- **The size of a button and other targets.** A rule for it is a small
  addition to this gate, once it exists. It is proposed with the first
  form that a person fills in.

## Design

### What the gate holds

| | Rule | How it is measured |
|---|---|---|
| L1 | **A page does not scroll sideways** | The width of the document is not above the width of the window |
| L2 | **A word of Latin letters or digits is whole**, unless it is longer than the line it stands on | Every run of such characters lies on one line, or is wider than the box that holds it |
| L3 | **A Japanese heading, and the notice of the environment, is not broken inside a phrase** | Two measures, and both must hold. (a) Its lines are the lines that the browser makes of the same element when it is told to keep phrases whole. (b) No line ends inside a word, as the browser's own word segmenter for Japanese divides the text |
| L4 | **What was measured was a page** | The document declares the language that was asked for; the page was answered by the Worker with the status that the view expects; and the glyphs of its heading were drawn from the pinned fonts and from no other |

L3 says "in the browser that the gate runs", as the exit criterion
does. Keeping a phrase whole is something this browser engine can do
and others cannot yet. Where an engine cannot, Japanese text breaks
between characters, and the stylesheet can do nothing about it.

L3 needs both measures. (a) alone passes a heading whose phrase is
longer than its line: the browser breaks it inside, and does the same
in the comparison. (b) alone passes「サイン / イン」: the segmenter
takes the two halves for words. Both were seen in the trial below.

L4 is there because a gate that measures an empty page, a page of
another language or a page drawn with boxes in the place of letters
passes everything.

### Which views

A view is a page, a language, a width and a spacing.

- **Pages.** The gate starts the local server as the end-to-end gate
  does, signs in as the demonstration user who sees most, and **follows
  every link of every page it reads** that leads to the server itself,
  once per pattern of address. To these it adds a list of the pages
  that no link leads to: the page that offers to sign in, "You are
  signed out", each refusal and each error that the end-to-end gate can
  cause. The list is in the gate, next to the reason for each entry.
- **Languages.** Japanese and English.
- **Widths.** 320, 640, 1024 and 1280 CSS pixels. 320 is also what a
  window of 1280 shows at four times the size of its text.
- **Spacing.** As the stylesheet says; and, at 320 and 1280, with the
  text spacing of WCAG 1.4.12, as Run 5 measured it.

The gate prints how many pages, and how many views, it laid out. A run
that laid out fewer pages than its list holds fails.

**What this does not hold:** a page that is reachable by no link and is
in no list. The development guide says that such a page is added to the
list by the unit that builds it, and the review of that unit asks for
it.

### The browser and the fonts

**One build of one browser, and one set of fonts, everywhere.**

- The browser is the headless build of Chrome that its maker publishes
  for automated testing, by its exact version, as an archive for one
  platform. `tools/versions.toml` holds the version and the SHA-256 of
  the archive. `tools/dev.py setup` downloads it from the maker's own
  address with the standard library, refuses an archive with another
  checksum, and unpacks it under `.tools/`.
- The fonts are Noto Sans and Noto Sans JP, under the SIL Open Font
  License, each one file at an address that names one revision, with its
  checksum, installed the same way.
- The gate starts the browser with a font configuration that names the
  directory of those two fonts and no other. Fonts of the machine are
  not seen.
- Nothing of this is committed, and nothing of it is part of the
  product. The product names no font file; it asks the reader's system
  for its own.

Why pinned: a layout is the product of an engine and a font. The runner
of continuous integration brings a browser of its own that changes from
week to week, and no Japanese font that anybody chose. A gate that says
"passed" on one machine and "failed" on another for the same commit is
worse than none.

**Upgrading** the browser or a font is one change of
`tools/versions.toml`, made in the upkeep at the start of a milestone,
with this gate as its proof.

### How the browser is driven

By its debugging protocol over a pipe that only the gate holds, with
the standard library of Python. No port is opened. The profile of the
browser is a directory of the run and is removed.

The browser is given no address but that of the local server: every
other name is made unresolvable on its command line, and its own
background traffic is switched off. The pages hold no script, and the
gate runs its measures through the protocol, which the content
security policy of the pages does not concern.

The gate stops what it started, as the end-to-end gate does, and checks
that nothing of it is left.

### The measures prove themselves at every run

Before it reads a page of the product, the gate lays out small
documents of its own, each with one defect: an element wider than the
window; a Latin word that is broken; a Japanese heading without the
rule for phrases; a Japanese heading whose phrase is longer than its
line; a page whose text is drawn from no pinned font. Each measure must
find its defect, and must find none in a document without one.

So a new version of the browser that lays out differently, or measures
differently, fails the gate by its own documents and says which measure
no longer sees its defect. Nobody has to remember to plant anything.

### What a failure says

The view (the pattern of the address, the language, the width, the
spacing), the rule, and the place: the word that is broken, or the
heading with the place of the break. No name and no address of a tenant
is printed that the log of the Worker would not print.

### Where it runs

`tools/gate.py layout`, after `e2e`, on the Worker that `wasm` built. In
the trial, 168 views took 3.3 seconds, beside the start of the server.

### What was tried

On 2027-01-02, with the product at commit `2644a62`, in Chromium 159 as
this machine has it, driven over a pipe with the standard library:

| | Tried | Result |
|---|---|---|
| 1 | Seven pages, two languages, four widths, three times over: 168 views | 3.3 seconds |
| 2 | L1 and L2 on the product | No finding |
| 3 | L3 on the product as it is | 18 findings: the heading of the page that offers to sign in, the heading of the signal on the account page, and the notice of the environment on every page, at 320 and at 640 |
| 4 | L3 with the rule for phrases that unit 002-04 of RFC 002 adds | No finding |
| 5 | L3 with a heading planted that is too long for its line | Found by measure (b) only |
| 6 | A first form of measure (a): the phrases of a heading read from a copy that is one pixel wide | **Does not work.** In a box that narrow the browser gives up phrases and breaks between characters. Measure (a) compares with a copy of the same width |
| 7 | Whether the browser takes its fonts from one named directory only | Not finished when this was written: the guard of the machine made the trial wait for other work. It is repeated before acceptance |

### What is assumed until it is tried

Each is tried before this RFC is accepted, or is the first step of its
first unit, which stops and reports if it does not hold:

1. The pinned headless build runs on a developer's machine without
   anything that needs the rights of an administrator.
2. It starts on the runner of continuous integration. Runners of this
   kind are known to refuse the browser's own sandbox. If this one
   does, the gate runs the browser without it there: the browser is
   given nothing to load but the pages of the local server, which hold
   no script. This is a decision of this RFC and not a surprise of the
   unit.
3. With the pinned fonts, the same commit gives the same lines on a
   developer's machine and on the runner.
4. The archive and the fonts can be downloaded where the tools are
   installed, in the time the workflow has.

The first three need the archive and the fonts. Downloading them for the
trial needs the owner's permission, as every download does.

### Alternatives that were considered

| Alternative | Why not |
|---|---|
| The browser that the machine happens to have | Two machines, two answers. The runner's browser changes without a commit |
| A library that drives browsers, with its own downloader | A tree of packages for what a pipe and the standard library do, and a download that the project does not check |
| Pictures compared with stored pictures | A picture changes with every pixel and says nothing about words. It fails for reasons that are no defect, and people learn to approve the new picture |
| Measuring the stylesheet without a browser | That is what the project had. Three findings came from a browser |
| Two engines now | The second engine cannot keep phrases, so L3 would hold in one only; and the pilot is the point at which a second engine is owed |
| The fonts of the machine, with a list of those that are accepted | A list of fonts is a list of layouts. One set is one answer |

## Security, privacy and tenancy

The gate adds no flow of data to the product. It adds two things to the
places where the gates run:

- **Files that are downloaded.** Each is taken from its maker's own
  address and refused unless its checksum is the one in
  `tools/versions.toml`. A change of a checksum is a change of that
  file, in a commit, read by a reviewer.
- **A browser that runs.** It loads pages of the local server and
  nothing else, holds the session of a demonstration user of fictional
  data, and is gone with the run. Where it runs without its sandbox
  (point 2 above), what it renders is the project's own pages.

The workflow of continuous integration is not given a secret or a
permission by this RFC.

## Accessibility and localization

The gate holds, for every page and from now on, three of the rules that
make a page readable in a narrow window and in Japanese. It does not
say that a page is accessible. What a person with a screen reader
meets, and what a second engine shows, stay owed where the roadmap has
them.

## Tests and evidence

| Level | Proves |
|---|---|
| The gate's own documents | Each measure finds its defect and no other, at every run |
| The gate on the product | Every view keeps L1 to L4 |
| Planted in the product, once, by the unit | A rule of the stylesheet is taken away for each of L1 to L3, and the gate is seen to fail; the list of pages loses an entry, and the gate is seen to fail |
| Two places | The same commit gives the same result on a developer's machine and in continuous integration: the numbers of pages and views, and for a planted defect the same findings |

A reviewer is shown the output of the gate in both places, the planted
defects with what failed, and the time the gate takes.

## Rollout and compatibility

- **Order.** The gate needs the rule for phrases that unit 002-04 of
  RFC 002 adds to the stylesheet. Without it, L3 fails on the product
  as it is (row 3 of the trial). This RFC is built after that unit.
- **Two units.** The first brings the browser and the fonts to both
  places and shows the four assumptions, with the gate's own documents
  and no page of the product. The second lays out the product.
- **`tools/dev.py setup`** installs two things more. A developer who
  has set up before runs it once again.
- **The cache** of continuous integration holds `.tools/` already.
- **Before a release**, the pages are no longer measured by hand for
  what the gate holds. They are still looked at.
- **Documents.** The testing page gets a ninth gate and what it does not
  hold. The interface design says which of its rules a gate holds. The
  development guide says how a page that no link leads to is added.
  The validation record gets a run.

## Open questions

| Question | Who decides | State |
|---|---|---|
| The approval of this RFC | The project owner | Open |
| Permission to download the browser archive and the two fonts for the trial of assumptions 1 and 3 | The project owner | Open. Asked with this proposal |
| Whether the runner allows the browser's sandbox | Nobody: it is tried | Open. The RFC decides what follows from either answer |
| A rule for the size of buttons and other targets in this gate | The architect | Proposed for the first form that a person fills in |
