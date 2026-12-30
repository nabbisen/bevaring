# Handoff 002-01 — The notice of the environment

**RFC.** [RFC 002, Changing state safely](../../accepted/002-changing-state-safely.md).
**Unit.** `002-01`: unit U1 of the RFC.
**Depends on.** None. The release `0.1.0` is the state it starts from.

## Purpose

Every page that the Worker renders says, as its first line, that the
environment is for demonstration and must not hold real customer data.
From the next units on a person can sign in by a form and, later in the
milestone, put a file of their own into Bevaring. Nobody may take a local
demonstration for a place for real data. The notice comes first so that
every page that follows is born with it.

## Background

- **Read first**: the RFC, sections "What a person sees" and "The notice
  of the environment"; the
  [interface design](../../../docs/src/design/ui.md), sections "The frame
  of every page" and "Narrow windows and large text"; the
  [development guide](../../../docs/src/project/development.md).
- **Every page goes through one function**, `render` in
  `crates/ui/src/document.rs`. A page is a page model with a `render`
  method that calls it. The error pages do too
  (`crates/ui/src/error.rs`), also the page for a configuration that
  cannot be used and the refusal for a request without sign-in.
- **There is a notice already**, and it is another one: "Demonstration
  data. Every company and person shown here is fictional." It stands
  after the header, only on the pages of a tenant that holds
  demonstration data (`Frame::demonstration`, the class
  `demonstration`). It says what is *shown*. The new notice says what
  may be *entered*, and it is true of every page.
- **Every text comes from the catalogue**
  (`crates/i18n/src/catalogue.rs`): one line in the table `texts!`, with
  both languages. Its tests hold the content rules.
- **Two sentences on one line are joined differently in the two
  languages**: by a space in English, by nothing in Japanese, where the
  full stop `。` carries its own space. Nothing in the catalogue says so
  yet; this unit adds it.
- **The end-to-end gate has one place that every answer passes**:
  `Server.counted` in `tools/e2e.py`, which counts an answer as a page of
  the Worker when it carries a content security policy.
  `check_page_headers` is called for some pages only, all of them
  English, and it asserts things that are not true of every page.
- **The answers that are not pages** stay as they are: a static file,
  and what the local runtime answers by itself
  ([security design](../../../docs/src/design/security.md), "What the
  runtime answers by itself"). The Worker does not make them.

## Requirements served

- Exit criterion 10 of milestone 0.2.0 in the
  [roadmap](../../../ROADMAP.md), its first sentence. Its second
  sentence, about the page that takes a file, belongs to the import.
- [UX-A11Y-02, UX-A11Y-05, UX-A11Y-09](../../../docs/src/requirements/functional.md):
  contrast, landmarks, large text.
- [UX-I18N-01, UX-I18N-05](../../../docs/src/requirements/functional.md):
  both languages, no layout in a text.

## Change scope

| Where | What |
|---|---|
| `crates/i18n/src/catalogue.rs`, `en.rs`, `ja.rs`, `catalogue/tests.rs` | Two fixed texts; what stands between two sentences; their tests |
| `crates/ui/src/document.rs`, `crates/ui/src/document/tests.rs` | The notice in the frame; its tests |
| `crates/ui/src/test_support.rs` | The check that every rendered page passes learns the notice |
| `crates/gateway/src/handler/tests.rs` | Assertions that the Worker's answers carry the notice. Tests only: no product file of the gateway changes |
| `public/assets/app.css` | The style of the notice, on screen, with forced colours and on paper; where the focused skip link stands |
| `tools/e2e.py` | Every answer of the Worker is checked for the notice, at the place every answer passes; three pages are read in Japanese as well |
| Documents | See "Documentation updates" |

## Non-change scope

- `Frame` gets **no new field**, and no caller of `render` changes. The
  notice has no condition (RFC, "The notice of the environment").
- The notice of demonstration data: its text, its place after the
  header, its condition and its class stay.
- The response headers, the addresses, the pipeline, the configuration,
  the schema. No statement, no migration.
- No script, no way to close the notice, no cookie that remembers it.
- In `tools/e2e.py`: `check_page_headers` and its callers stay as they
  are, and no existing check is changed or removed.
- `tools/gate.py`, `tools/checks/` and `.github/`: nothing changes
  there. If a check refuses what this handoff asks for, stop and ask;
  see "Prohibited shortcuts".

## Required implementation

**1. The texts.** Two entries of the catalogue, with exactly these
words:

| Name | English | Japanese |
|---|---|---|
| `environment_notice_title` | `Demonstration environment.` | `デモ用の環境です。` |
| `environment_notice` | `Sign-in here is for demonstration and does not protect data like a real service. Do not enter real customer data.` | `ここでのサインインはデモ用であり、実際のサービスのようにはデータを保護しません。実際の顧客データを入力しないでください。` |

**2. What stands between two sentences.** The trait `Catalogue` gets one
method, implemented for both languages, with a test:

```rust
/// What stands between two sentences that follow each other on one
/// line: a space in English, nothing in Japanese, where the full stop
/// carries its own space.
fn between_sentences(&self) -> &'static str;
```

It is not an entry of the table `texts!`: the content rules ask every
entry to be a text, and one of the two values is empty.

**3. The markup.** `render` puts the notice into every document, as the
**first element of `body`**, before the link that skips to the main
content:

```html
<section class="environment" aria-labelledby="environment-notice">
  <p><strong id="environment-notice">Demonstration environment.</strong> Sign-in here is for … real customer data.</p>
</section>
```

- A `section` with a name is a region landmark. It has no `role`
  attribute and no `tabindex`: it does not scroll and holds nothing that
  takes focus.
- The title and the sentence are one paragraph. Between them stands what
  `between_sentences` gives, and nothing else: one space in English, as
  above, and nothing in Japanese.
- The notice holds nothing that takes focus, so the first stop of the
  keyboard stays the link that skips to the main content.
- The language of the notice is the language of the page.

**4. The style.** In `public/assets/app.css`, with the custom properties
that exist; no new colour:

- on screen: the notice spans the width of the page, with the background
  `var(--fg)` and the text `var(--bg)`, in both colour schemes. That is
  the pair the contrast check holds already, reversed. It must not look
  like the notice of demonstration data, which keeps its colours;
- the text wraps like running text. Nothing is fixed in height, nothing
  is clipped, the notice does not stick to the window when the page
  scrolls;
- with forced colours: a visible border separates it from the header;
- on paper: **it is printed**, as text in `var(--fg)` with a border,
  because a printer leaves backgrounds out;
- **the focused skip link covers no part of the notice.** Today the link
  is laid over the top of the page while it has focus, and there it
  would hide the first words of the notice. While it has focus it now
  stands in the flow of the page, after the notice and before the
  header. Its border and its outline then lie on `var(--bg)`, a pair the
  contrast check holds.

**5. The check of every page.** `check` in
`crates/ui/src/test_support.rs` is what every page test runs, through
`check_both`. It learns: the document has exactly one
`section.environment`; it is the first element child of `body`; it is
named by an element inside it; and its text is the title, what stands
between two sentences, and the sentence, from the catalogue of the
page's language. **The text is compared as the text nodes joined with
nothing.** The helper `text` puts a space between text nodes by itself
and would hide a missing space; it stays as it is and is not used for
this comparison.

**6. The end-to-end gate.** Every answer that `Server.counted` counts as
a page of the Worker, and that has a body, is checked there for the
notice: in the language the answer declares in `Content-Language`, with
the same comparison as in point 5. An answer without it is recorded with
its address, and the gate fails for that run of a server; every run is
covered, also the one whose configuration cannot be used. The answers of
the runtime itself are not counted and not checked.

The gate also reads three pages in Japanese that it reads in English
only today, in the way it already asks for a Japanese page: the refusal
without sign-in, a page that does not exist, and the page for a
configuration that cannot be used. Each gets the status check that its
English reading gets.

**7. Where the words are written out.** A check that takes both sides
from the catalogue cannot see a wrong word. So the two sentences are
written out, in both languages, as expected values in two places:
`crates/ui/src/document/tests.rs` and `tools/e2e.py`. `check` in
`test_support.rs` takes them from the catalogue: it proves that every
page has the notice, and the two places prove the words.

## Module boundaries and constraints

- `bevaring-i18n` owns the words; `bevaring-ui` owns the markup. The
  gateway does not learn that the notice exists.
- No new dependency, in Rust or in the tools.
- The texts are plain text. The `strong` element is made by the view.
- The size budget of the module holds
  (`python3 -B tools/gate.py wasm`).

## Tests

| Level | Test | Proves |
|---|---|---|
| `bevaring-i18n` | The existing content rules, which read every entry of the table; one test of `between_sentences` | The two texts keep the rules, in both languages; a space in English, nothing in Japanese |
| `bevaring-ui`, `document/tests.rs` | A page with nobody signed in, a signed-in page of a tenant, a tenant page with demonstration data, and an error page at no address, each in both languages, with the words written out | The notice is there, first, with the right words, on every kind of frame; with demonstration data both notices are there, the new one before the header and the old one after it |
| `bevaring-ui`, every page test | Through `check` | No page model can render without the notice |
| `bevaring-gateway`, handler tests | One assertion on an answer for each of: a configuration that cannot be used, a request without sign-in, a page of a tenant | The Worker's answers carry it without the gateway doing anything |
| End to end | Through point 6 | Every answer of the running Worker that has a body carries it, in the language it declares, in every run of a server |
| Planted defects, one at a time, each restored | (a) the notice conditional on `frame.signed_in_as`, so that the refusal loses it; (b) nothing between the two sentences in English; (c) a space between them in Japanese; (d) one word of a sentence changed in the catalogue | (a) a test of `bevaring-ui` and the `e2e` gate fail; (b) and (c) the check of point 5 and the `e2e` gate fail; (d) `document/tests.rs` and the `e2e` gate fail. Record the failing checks in the review request |
| By hand | Pictures of the start page, the account list, one account page and the refusal without sign-in; in both languages; at the widths 320, 640, 1024 and 1280 pixels; in the light and the dark scheme at 320 and 1280; and the print preview of one page | The page does not scroll sideways, no word of the notice is broken, the notice is readable, and paper carries it |

**Corrected after the review, on 2026-12-30.** The row of planted
defects above expects the check of point 5 to fail for (b) and (c).
It cannot: by points 5 and 7 that check takes what stands between two
sentences from the catalogue, so a wrong value there changes the page
and the expectation together. The team found it. What fails for (b)
and (c) in the catalogue is the test of `between_sentences`, the test
of `document/tests.rs` with the words written out, and the `e2e` gate;
the check of point 5 fails when the view joins the texts wrongly. Both
were planted and seen.

## Documentation updates

- `docs/src/design/ui.md`, "The frame of every page": the notice is
  the first item of the list, with one sentence on how it differs from
  the notice of demonstration data, and where the skip link stands when
  it has focus. "Narrow windows and large text": paper carries both
  notices. "How a page is built": the notice joins the list of what
  every page is checked for.
- `docs/src/design/security.md`: the row of the table of controls that
  names this notice as coming in 0.2.0 says that it is built, and where.
- `docs/src/guide/reading-the-pages.md`: what the line at the top of
  every page means.
- `CHANGELOG.md`, under "Unreleased", "Added": one entry, written for a
  person who uses Bevaring.

`ROADMAP.md`, the RFC and the decision records are the architect's and
are not changed by this unit.

## Acceptance criteria

1. Every document that `render` produces has exactly one element
   `section.environment`, and it is the first element child of `body`.
2. The element is a region named by its own title: `aria-labelledby`
   points to an `id` inside it, and it has no `role` and no `tabindex`.
3. Its text, as its text nodes joined with nothing, is in English
   `Demonstration environment. Sign-in here is for demonstration and
   does not protect data like a real service. Do not enter real customer
   data.`, with exactly one space after the first full stop, and in
   Japanese the two Japanese texts above with nothing between them.
4. `Frame` has the fields it had, and no call of `render` changed.
5. A tenant page with demonstration data carries both notices, the new
   one before `header` and the old one after it, with its old words.
6. In the end-to-end gate, every answer of the Worker that has a body
   carries the notice in the language of the answer, in every run of a
   server. The refusal without sign-in, a page that does not exist and
   the page for a configuration that cannot be used are among them in
   both languages.
7. With each planted defect of the table above, the checks named there
   fail; without it, none.
8. At 320 pixels, in both languages, the page does not scroll sideways
   and no word of the notice is broken.
9. The print preview shows the notice.
10. The first stop of the keyboard on every page is still the link that
    skips to the main content, and while it has focus it covers no part
    of the notice.
11. All eight gates pass in continuous integration on the commit that is
    handed in. Before each push the gates this unit touches passed on
    the developer's machine: `policy`, `fmt`, `lint`, `test`, `docs`,
    `wasm` and `e2e`.
12. The documents named above say what is built.

## Prohibited shortcuts

- Do not change a check, a content rule or a gate so that this unit
  passes. If the content rules refuse one of the texts, stop and ask the
  architect: the words are fixed by the RFC, and so are the rules.
- Do not write the words into product code: not into the view and not
  into the stylesheet (`content:`). There they come from the catalogue.
  The two places of point 7 hold them as expected values, and no other
  test does.
- Do not add a condition "for now": no environment, no page and no
  state of sign-in is without the notice.
- Do not hide the notice at any width, in any colour scheme or on paper.
- Do not replace the notice of demonstration data by the new one, or
  merge the two.
- Do not add a role, a live region or `tabindex` to the notice. It is
  static text.

## Risks

| Risk | What to do |
|---|---|
| The notice pushes the content down in a narrow window: three or four lines at 320 pixels in English | Accepted by the RFC. Do not shorten the words and do not shrink the text below the size of the other notice. Show the pictures |
| The end-to-end gate reads a page that this handoff did not foresee, and its check fails | That is the check working. If the answer is a page of the Worker, it must carry the notice. If it is an answer of the runtime, it is not checked by this function; say which it was in the review request |
| An existing test compares a whole document or its first bytes | Change the expectation to the new document, and name each such test in the review request |
| A second region landmark makes a page test about landmarks fail | The region is named, and no other region shares its name. If a check counts regions, tell the architect before changing it |

## Evidence for the review request

The form is `rfcs/templates/review-request.md`. It contains:

- the summary lines of the gates that were run before the push, with
  the guard's report, and the run of continuous integration on the
  commit that is handed in; the number of checks of the `e2e` gate
  before and after, and the number of answers it checked for the notice;
- the list of tests added and changed, and each existing expectation
  that had to change, with the reason;
- for the planted defect: what was changed, the tests and checks that
  failed, and that the file was restored (its checksum before and
  after);
- the pictures of the table above, and for each width and language the
  measured width of the document against the width of the window;
- for each acceptance criterion, the test, the check or the picture that
  shows it;
- every decision that this handoff left open, and how it was taken.

## Corrections

- **2026-12-30, before the unit was started**, after the questions of
  the team that builds it. The handoff had said that one function of the
  end-to-end gate sees every page; it sees fewer than a third, in
  English only. The check now sits where every answer passes, and three
  pages are read in Japanese too. The handler tests were missing from
  the change scope. "Joined by one space" was wrong for Japanese, and no
  existing helper could have seen a missing space: the catalogue now
  says what stands between two sentences, and the comparison is stated.
  The words may be written out as expected values in two named places.
  The focused skip link would have covered the start of the notice; it
  now stands in the flow. Criterion 11 follows
  [ADR 0016](../../../docs/src/adr/0016-which-gates-run-where.md).
