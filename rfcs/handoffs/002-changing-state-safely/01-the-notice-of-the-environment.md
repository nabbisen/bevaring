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
| `crates/i18n/src/catalogue.rs` | Two fixed texts |
| `crates/ui/src/document.rs`, `crates/ui/src/document/tests.rs` | The notice in the frame; its tests |
| `crates/ui/src/test_support.rs` | The check that every rendered page passes learns the notice |
| `public/assets/app.css` | The style of the notice, on screen, with forced colours and on paper |
| `tools/e2e.py` | Every page the gate reads is checked for the notice |
| Documents | See "Documentation updates" |

## Non-change scope

- `Frame` gets **no new field**, and no caller of `render` changes. The
  notice has no condition (RFC, "The notice of the environment").
- The notice of demonstration data: its text, its place after the
  header, its condition and its class stay.
- The response headers, the addresses, the pipeline, the configuration,
  the schema. No statement, no migration.
- No script, no way to close the notice, no cookie that remembers it.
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

**2. The markup.** `render` puts the notice into every document, as the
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
- The title and the sentence are one paragraph, separated by one space.
- The notice holds nothing that takes focus, so the first stop of the
  keyboard stays the link that skips to the main content.
- The language of the notice is the language of the page.

**3. The style.** In `public/assets/app.css`, with the custom properties
that exist; no new colour:

- on screen: the notice spans the width of the page, with the background
  `var(--fg)` and the text `var(--bg)`, in both colour schemes. That is
  the pair the contrast check holds already, reversed. It must not look
  like the notice of demonstration data, which keeps its colours;
- the text wraps like running text. Nothing is fixed in height, nothing
  is clipped, the notice does not stick to the window when the page
  scrolls;
- with forced colours: a visible border separates it from the header;
- on paper: **it is printed**, as text with a border, because a printer
  leaves backgrounds out.

**4. The check of every page.** `check` in
`crates/ui/src/test_support.rs` is what every page test runs. It learns:
the document has exactly one `section.environment`; it is the first
element child of `body`; it is named by an element inside it; its text
is the two catalogue texts of the page's language, joined by one space.

**5. The end-to-end gate.** `check_page_headers` in `tools/e2e.py` is
called for every page the gate reads. It learns: the body contains the
notice, in the language the response declares in `Content-Language`.
Give the function a name that fits what it then checks, if the old one
no longer does. The answers of the runtime itself are not pages of the
Worker and are not checked for it.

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
| `bevaring-i18n` | The existing content rules, which read every entry of the table | The two texts keep the rules, in both languages |
| `bevaring-ui`, `document/tests.rs` | A page with nobody signed in, a signed-in page of a tenant, a tenant page with demonstration data, and an error page at no address, each in both languages | The notice is there, first, with the right words, on every kind of frame; with demonstration data both notices are there, the new one before the header and the old one after it |
| `bevaring-ui`, every page test | Through `check` | No page model can render without the notice |
| `bevaring-gateway`, handler tests | One assertion on an answer for each of: a configuration that cannot be used, a request without sign-in, a page of a tenant | The Worker's answers carry it without the gateway doing anything |
| End to end | Through the function of point 5 | Every page of the running Worker carries it, in the language it declares |
| Planted defect | Make the notice conditional on `frame.signed_in_as` (so that the refusal loses it), run the tests and the `e2e` gate, and restore | Both are seen to fail. Record the failing checks in the review request |
| By hand | Pictures of the start page, the account list, one account page and the refusal without sign-in; in both languages; at the widths 320, 640, 1024 and 1280 pixels; in the light and the dark scheme at 320 and 1280; and the print preview of one page | The page does not scroll sideways, no word of the notice is broken, the notice is readable, and paper carries it |

## Documentation updates

- `docs/src/design/ui.md`, "The frame of every page": the notice is
  the first item of the list, with one sentence on how it differs from
  the notice of demonstration data. "Narrow windows and large text":
  paper carries both notices.
- `docs/src/design/security.md`: the row of the table of controls that
  names this notice as coming in 0.2.0 says that it is built, and where.
- `docs/src/guide/reading-the-pages.md`: what the line at the top of
  every page means.
- `CHANGELOG.md`, under "Unreleased", "Added": one entry, written for a
  person who uses Bevaring.
- `docs/src/design/testing.md`, if it lists what every page is checked
  for.

`ROADMAP.md`, the RFC and the decision records are the architect's and
are not changed by this unit.

## Acceptance criteria

1. Every document that `render` produces has exactly one element
   `section.environment`, and it is the first element child of `body`.
2. The element is a region named by its own title: `aria-labelledby`
   points to an `id` inside it, and it has no `role` and no `tabindex`.
3. Its text is, in English, `Demonstration environment. Sign-in here is
   for demonstration and does not protect data like a real service. Do
   not enter real customer data.` and in Japanese the two Japanese texts
   above, joined by one space.
4. `Frame` has the fields it had, and no call of `render` changed.
5. A tenant page with demonstration data carries both notices, the new
   one before `header` and the old one after it, with its old words.
6. The refusal without sign-in, the page for a configuration that cannot
   be used, a page that does not exist and a signed-in page each carry
   the notice in the end-to-end gate, in the language of the response.
7. With the planted defect of the table above, at least one test of
   `bevaring-ui` and at least one check of the `e2e` gate fail; without
   it, none.
8. At 320 pixels, in both languages, the page does not scroll sideways
   and no word of the notice is broken.
9. The print preview shows the notice.
10. The first stop of the keyboard on every page is still the link that
    skips to the main content.
11. `python3 -B tools/gate.py` passes: all eight gates.
12. The documents named above say what is built.

## Prohibited shortcuts

- Do not change a check, a content rule or a gate so that this unit
  passes. If the content rules refuse one of the texts, stop and ask the
  architect: the words are fixed by the RFC, and so are the rules.
- Do not write the words into the view, a test helper or the stylesheet
  (`content:`). They come from the catalogue.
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

- the output of `python3 -B tools/gate.py` on the commit that is handed
  in, with the number of checks of the `e2e` gate before and after;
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
