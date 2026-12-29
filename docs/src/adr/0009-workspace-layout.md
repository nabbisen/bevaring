# ADR 0009: Six crates with one direction of dependency

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect

## Context

Bevaring is one deployable unit. Inside it, the boundaries that matter
are: the domain must not know the platform; pages must not reach the
database; and SQL must be in one reviewable place. Boundaries that are
only conventions erode. Crate boundaries are checked by the compiler.

## Decision

| Crate | Responsibility | May depend on |
|---|---|---|
| `bevaring-core` | The domain: identifiers, time, access types, evidence, the signal rules. Values and pure functions. | no crate of the workspace |
| `bevaring-i18n` | The message catalogue and locale negotiation. | nothing at all |
| `bevaring-backend` | Use cases, and the ports they need from the outside world. | `core` |
| `bevaring-ui` | Pages: functions from a page model and a locale to an HTML document. | `core`, `i18n` |
| `bevaring-platform-cloudflare` | The adapters that implement the ports on Cloudflare, and the SQL statement catalogue. | `core`, `backend` |
| `bevaring-gateway` | The Worker: the request pipeline, and the composition of all of the above. | all of the above |

Rules that follow, each checked by a gate
([ADR 0012](0012-quality-gates-as-code.md)):

1. **Dependencies point inward**, as in the table. A crate that is not in
   the table fails the check: a new crate is a decision.
2. **Only `ui` depends on Leptos.** Only `gateway` depends on an HTTP
   library. Only `platform-cloudflare` and `gateway` depend on the
   `worker` crate.
3. **`ui` does not depend on `backend`.** A page receives values of the
   domain and cannot call a use case or a port.
4. **SQL text exists only in the statement catalogue** of
   `platform-cloudflare`.
5. **The inner crates use only the libraries listed for them.** `core`,
   `i18n` and `backend` do no input or output; the gate holds the short
   list of external libraries each may use, so that a library entering
   the domain is a decision.
6. Every version of a dependency is decided once, in the workspace
   manifest. Every crate inherits the lints of the workspace.

The code that depends on the platform is kept as small as it can be. The
request pipeline of `gateway` is written against plain HTTP types and is
tested natively; only the entry point and the database binder are
compiled for the Worker alone.

## Consequences

- `core`, `i18n`, `backend` and `ui` compile and are tested on a
  developer's machine without the Workers runtime.
- A boundary cannot be crossed by accident: the dependency is missing and
  the code does not compile.
- Six crates are more files than one. The cost is paid once.

**Departures from the input materials.** The suggested layout put
rendering into `gateway`; a separate `ui` crate keeps Leptos and HTML away
from routing and authorization, and makes pages testable as pure
functions. The suggested crates `shared` (types shared with client-side
code) and `connectors` do not exist: there is no client-side code and no
connector yet. Each is added when its boundary appears.

## Alternatives considered

- **One crate with modules.** Module boundaries cannot forbid a
  dependency on the platform, and they erode under deadline.
- **Crates per layer and per feature from the start.** It would guess at
  boundaries before the features exist.
