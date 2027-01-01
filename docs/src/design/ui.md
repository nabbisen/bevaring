# Interface design

The interface has one aim above the others: **a person must not be
confused by it or misunderstand it.** Someone who decides what to do about
a customer has to know what they are looking at, where it came from, and
what it does not say.

This page states the rules that follow from that aim, and how the code
holds itself to them. The requirements are in the
[functional requirements](../requirements/functional.md) (`UX-UI`,
`UX-A11Y`, `UX-I18N`).

## Rules of presentation

1. **Evidence before conclusion.** A page that shows a signal shows, in
   this order: the state, a stale-data warning if there is one, a sentence
   that says what was observed, when it was evaluated and how fresh the
   data is, how the rule decides, the evidence it counted, and what the
   signal does not tell.
2. **Words carry the meaning.** Every state is said in words, with a
   symbol, and only then with colour. Nothing is told by colour alone.
3. **Missing is not zero.** A rule that cannot be evaluated says "Cannot
   be evaluated" and shows no number. Data that is older than its
   freshness limit carries a warning wherever the result is shown. An
   absent signal on stale data is never presented as good news.
4. **No claim of cause, no promise.** The texts say what was counted.
   They do not say why a customer behaves as they do, and they do not
   predict a renewal.
5. **One name for one thing.** The words of the interface are the words
   of the [glossary](../reference/glossary.md), in both languages. A
   signal is not also called a risk, an alert and a score.
6. **What is left out is said.** Tickets that are not linked to an account
   are counted for no account, and every page that lists signals says how
   many there are.
7. **A refusal explains itself as far as it safely can.** "Not found"
   never reveals whether something exists elsewhere. "Access denied" names
   the missing permission. An error shows a reference to quote.

## The frame of every page

Every page has the same structure, in the same order:

1. the notice of the environment: this is a demonstration, and real
   customer data does not belong in it;
2. a link that skips to the main content;
3. the header: the product name, the organization the page belongs to,
   the main navigation, who is signed in, and the language choice;
4. a notice when the organization holds demonstration data;
5. the main content, with exactly one top-level heading;
6. the footer, which says that all times are in UTC.

The two notices say different things. The first says what may be entered,
and stands on every page, without a condition. The notice of demonstration
data says what is shown, and only where the organization holds such data.
The link that skips to the main content is still the first thing the
keyboard reaches; while it has focus it stands in the flow of the page,
between the notice of the environment and the header, and covers neither.

The organization is always visible on a page that shows its data, so that
somebody who works for two organizations cannot mistake one for the other.

## Narrow windows and large text

A page is read in a narrow window, on a small screen, and at four times
the size of its text. What holds then:

- **The page never scrolls sideways.** Its parts wrap. A table that does
  not fit scrolls inside its own region. The region carries the name of
  the table, and the keyboard reaches and scrolls it.
- **A word stays whole**, in a text whose words stand between spaces. A
  word is broken only when it is longer than the line it stands on. That
  happens to a long name or address from a customer's system and, in the
  narrowest window, to the identifier of a rule. It happens to nothing
  the catalogue says in English.
- **Japanese text breaks between characters**, as a browser breaks it,
  by the strict rules of the language for what may begin and end a line.
  A word written in katakana can therefore stand on two lines, in running
  text and in a heading. (This sentence was added on 2027-01-01. Until
  then the rule above claimed every language, which was not true: the
  notice of the environment breaks inside デモ in the narrowest window.
  A heading is to break between phrases where a browser can do that; it
  is built with the next unit of RFC 002.)
- **A cell keeps its natural units.** A column is never narrower than a
  short label. A value in a cell is not broken between the letters of a
  Japanese phrase or of a date. The cell that names a row holds a name
  from a customer's system and breaks as running text does. Long free
  text therefore names the row or stands outside the table; it is never a
  value in a cell.
- **A heading stays next to its column.** Headings stand on the line
  above the values. A heading that is a phrase is marked as one
  (`class="phrase"`) and gets room for a few words in a line, so that the
  row of headings stays a few lines high in the narrowest window.
- **A caption is read without scrolling.** It is as wide as the region
  and not as the table. What it says beyond the name of the table stands
  on a line of its own.
- **Paper says what the screen says.** A printed page leaves out the
  navigation and nothing else: the organization, the person and both
  notices are printed.

These rules live in the stylesheet. Whether a page keeps them shows only
where a browser lays it out, and no gate does that yet. Before a release
the pages are measured and looked at in a browser, and the result is
recorded:
[Run 5](./validation.md#run-5--are-the-pages-readable-where-a-browser-lays-them-out-2026-12-30).

## Addresses

- **A page has one address.** There are no aliases, and no page redirects
  to another. The one redirect answers the form of sign-in: it leads to the
  start page, so that a reload does not send the form again.
- Addresses are built in one module of the `ui` crate and parsed in one
  module of the gateway. A test follows every link of every page back
  through the parser.
- The address carries the state of a view. The language choice is a
  query parameter; filters, sort order and pages will be.
- The language links of a page lead to the same page in the other
  language. Those of the page that offers to sign in keep the key of its
  address. This holds for a refusal too: it keeps the address that was
  asked for. An answer that is at no address of the site, such as the
  one for an address that is no page, offers the start page in the other
  language.

## Language

- Every text exists in Japanese and English and comes from the typed
  catalogue ([ADR 0005](../adr/0005-typed-message-catalogue.md)).
- The document declares its language. A link to the other language is
  written in that language and marked with it.
- Dates are written the way each language writes them. Times are in UTC
  and say so ([DEC-19](../requirements/open-decisions.md)).
- Names and texts that come from a customer's systems are shown as they
  are; they are not translated.

## Accessibility

The baseline is WCAG 2.2, level AA.

| Rule | How it is held |
|---|---|
| Native HTML first: landmarks, headings in order, lists, tables with captions and header cells | The page tests check every page |
| Works without script | There is no script ([ADR 0004](../adr/0004-server-rendered-html.md)) |
| Keyboard operation with a visible focus | Links, and the region of a table that scrolls, take focus so far; the focus style is in the stylesheet |
| Contrast of text and of meaningful graphics | The `policy` gate computes the ratios of a list of pairs of the stylesheet's colours, in both colour schemes. It refuses every colour that is not one of these variables, however it is written, a property it knows to change a colour afterwards, and a rule that sets a text colour and a background whose pair is not in the list. Whether a text stands on the background it is paired with is read by a person ([what is not proven yet](./testing.md#what-is-not-proven-yet)) |
| No meaning by colour alone | States have a symbol and a text |
| Text can be enlarged, and the page does not scroll sideways | Relative units, and the rules of [narrow windows and large text](#narrow-windows-and-large-text). Measured in a browser before a release; no gate renders the pages yet |
| Respect for the reader's settings | Light and dark schemes, forced colours and print are styled |

Automatic checks do not prove that a page is usable with assistive
technology. A manual evaluation with a screen reader and with keyboard
only is part of the pilot preparation (milestone 0.5.0).

## The pages of 0.1.0

| Page | Address | Shows |
|---|---|---|
| Start | `/` | The organizations of the signed-in person, each with their role. An organization whose pages the role cannot open is listed without a link, and says so. |
| Accounts | `/t/{organization}/accounts` | The accounts in the person's scope, with the state of the signal and the two counts behind it |
| Account | `/t/{organization}/accounts/{account}` | The signal with its explanation and evidence, and the timeline of touchpoints grouped by day |
| Sign in | `/auth/development` | In the local environment only, and only for a request that presents the key: says as whom the browser would sign in, with one button. The button posts the form to the same address; the answer is a redirect to the start page, which a browser follows and does not show. |
| Refusals and errors | any | Not found; sign-in required; access denied; method not allowed; bad request; temporarily unavailable; something went wrong |

The page that offers to sign in is the one page with a form. The form
posts, holds one field that is not shown and one button, and needs no
script. Opening the page changes nothing; only the button does.

How to read them is described for users in
[Reading the pages](../guide/reading-the-pages.md).

## How a page is built

A page is a plain value, its **page model**, with one function that
renders it into a document:

```text
use case result ──► page model ──► render(frame) ──► document
                                      │
                                      └─ frame: language, address,
                                         signed-in person, organization
```

- A page model holds values of the domain. It cannot call a use case or a
  port: the `ui` crate does not depend on them.
- The frame is the same code for every page.
- Every page, in both languages and in every state, is run through one
  set of document checks: a valid document, the declared language, the
  notice of the environment first and in the words of that language, one
  top-level heading, the landmarks, the skip link, unique identifiers,
  labelled navigation, captioned tables with consistent cells, headings
  without gaps, machine-readable times, no empty list or paragraph, no
  script, no inline style, and no link that leaves the site.

## Not built yet

A button to sign out, forms that a person fills in and their error handling,
filters, sorting and paging (0.2.0 and 0.3.0); the reader's time zone (DEC-19); visual presentation of evidence
(DEC-11).
