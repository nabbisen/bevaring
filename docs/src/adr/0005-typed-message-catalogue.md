# ADR 0005: Japanese and English texts live in a typed message catalogue

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect

## Context

Every text a person reads exists in Japanese and English
([UX-I18N](../requirements/functional.md)). A missing translation, a
message with the wrong parameter, or a key that fails at run time is a
defect that tests find late.

The input materials name `leptos_i18n`. It is built around Leptos'
reactive context and client-side language switching, neither of which
Bevaring uses ([ADR 0004](0004-server-rendered-html.md)), it generates
code at build time, and it was not proven on Workers. Texts are also
needed outside of pages: in error responses now, and in exports and
notifications later.

## Decision

Texts are Rust code in the crate `bevaring-i18n`, which has no
dependency.

- **Fixed texts** are one table. Each row has a name, the English text
  and the Japanese text, side by side. The table generates a trait with
  one method per text. A row without both languages does not compile.
- **Texts with parameters** are methods of a second trait, implemented
  once per language. Parameters are typed: a count is a number, a date is
  a date. Word order, counters and plural forms are decided inside each
  language's implementation.
- A **catalogue** is both traits for one locale. A page receives the
  catalogue of the request's locale and can only ask for texts that
  exist.
- **The locale of a request** is the first that applies: the `lang` query
  parameter, the cookie that remembers an explicit choice, the browser's
  `Accept-Language`, English.

## Consequences

- A missing or misspelled text is a compile error, in both languages.
- Adding a language means implementing the two traits; the compiler lists
  what is missing.
- The texts are in source files. That suits two languages maintained by
  the team. If professional translators need a file format, an export and
  import step is added, or this decision is reopened.
- There are no general plural rules. English singular and plural are
  written out where a count appears; Japanese needs none. A language with
  richer plural rules would reopen this decision.

## Alternatives considered

- **`leptos_i18n`.** See the context. It would add coupling and build
  steps for features that are not used.
- **Fluent or gettext with message files.** Messages are resolved at run
  time, so a missing key or parameter is found by a person, not by the
  compiler. Parsing message files costs Worker start-up time.
