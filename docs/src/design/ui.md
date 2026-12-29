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

1. a link that skips to the main content;
2. the header: the product name, the organization the page belongs to,
   the main navigation, who is signed in, and the language choice;
3. a notice when the organization holds demonstration data;
4. the main content, with exactly one top-level heading;
5. the footer, which says that all times are in UTC.

The organization is always visible on a page that shows its data, so that
somebody who works for two organizations cannot mistake one for the other.

## Addresses

- **A page has one address.** There are no aliases, and no address
  redirects to another.
- Addresses are built in one module of the `ui` crate and parsed in one
  module of the gateway. A test follows every link of every page back
  through the parser.
- The address carries the state of a view. The language choice is a
  query parameter; filters, sort order and pages will be.
- The language links of a page lead to the same page in the other
  language. This holds for a refusal too: it keeps the address that was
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
| Keyboard operation with a visible focus | Only links exist so far; the focus style is in the stylesheet |
| Contrast of text and of meaningful graphics | The `policy` gate computes the ratios of the stylesheet, in both colour schemes |
| No meaning by colour alone | States have a symbol and a text |
| Text can be enlarged and reflows | Relative units; tables scroll inside their own container |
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
| Signed in | `/auth/development` | In the local environment only, and only for a request that presents the key: says that the browser is signed in, and leads to the start page. A browser follows the redirect and does not show it. |
| Refusals and errors | any | Not found; sign-in required; access denied; method not allowed; bad request; temporarily unavailable; something went wrong |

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
  set of document checks: a valid document, the declared language, one
  top-level heading, the landmarks, the skip link, unique identifiers,
  labelled navigation, captioned tables with consistent cells, headings
  without gaps, machine-readable times, no empty list or paragraph, no
  script, no inline style, and no link that leaves the site.

## Not built yet

Forms and their error handling, filters, sorting and paging (0.2.0 and
0.3.0); the reader's time zone (DEC-19); visual presentation of evidence
(DEC-11).
