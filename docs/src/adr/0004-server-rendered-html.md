# ADR 0004: Pages are HTML rendered on the server, without client-side script

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect

## Context

The people who use Bevaring review evidence and decide what to do. The
interface is lists, tables, timelines and forms. The requirements ask for
workflows that work with a keyboard and assistive technology, in Japanese
and English, and that do not depend on client-side script
([UX-A11Y](../requirements/functional.md)).

The input materials propose Leptos with server-side rendering and
"hydration where useful", and require a proof that this runs on Workers.
The proof showed that rendering to a string works well, and that nothing
else of Leptos' server integration is needed
([validation record](../design/validation.md), finding 1).

## Decision

1. **Every page is a complete HTML document rendered in the Worker.**
   Leptos is used with its `ssr` feature only, as a typed template engine:
   a page is a function from a page model and a locale to a document.
2. **There is no client-side script and no WebAssembly in the browser.**
   No hydration, no server functions, no client-side routing.
3. **State lives in the address and in forms.** Filters and the language
   are query parameters. A change of state is an HTML form post that is
   answered with `303 See Other`, so that a reload never repeats it.
4. **The content security policy allows no script at all**
   (`default-src 'none'`, no `script-src`). Script that is injected by a
   defect cannot run.
5. Script may be added later **for one named need at a time**, by an RFC.
   It must then be an external file of the same origin, allowed by the
   policy by name, and the page must stay usable without it.

## Consequences

- Pages are accessible and robust by construction: links, headings,
  tables and forms that every browser and every assistive technology
  understands.
- The attack surface is small: no client-side state, no script injection
  that can execute, no API for the browser.
- Each interaction is a request. For review work this is acceptable; the
  response time is measured on the real platform in milestone 0.4.0.
- The `ui` crate is the only code that knows Leptos. Replacing the
  template engine would change that crate and nothing else.
- Some interface ideas need script to be good: a zoomable evidence chart,
  for example. They wait for a requirement
  ([DEC-11](../requirements/open-decisions.md)).

## Alternatives considered

- **Hydration from the start.** It needs a second build for the browser,
  a looser content security policy, and an integration that is not proven
  on Workers. It would buy interactivity that no current workflow needs.
- **A single-page application with an API.** It doubles the surface that
  must be authorized and tested, and makes script a condition of use.
- **String templates without a component model.** Leptos gives typed
  components and escapes text and attributes by default, and leaves the
  door to progressive enhancement open.
