# ADR 0003: Platform and stack baseline: Rust on Cloudflare Workers, with pinned versions

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect

## Context

The input materials name the direction: Rust 2024, Cloudflare Workers, D1,
R2, Leptos, a Cargo workspace. They also say that the combination must be
proven before it is relied on. It was proven by running it; see the
[validation record](../design/validation.md).

## Decision

**Runtime and storage**

| Concern | Choice |
|---|---|
| Language | Rust, edition 2024 |
| Runtime | One Cloudflare Worker, compiled to `wasm32-unknown-unknown` |
| Structured data | Cloudflare D1 |
| Raw payloads and files | Cloudflare R2 (from milestone 0.2.0) |
| Asynchronous work | Cloudflare Queues (from milestone 0.2.0) |
| Static files | Workers Static Assets |
| Rendering | Leptos, server-side only ([ADR 0004](0004-server-rendered-html.md)) |

**Pinned versions.** `tools/versions.toml` is the one place where a
version is decided. The files that must repeat a version are compared with
it by a gate.

| Component | Version |
|---|---|
| Rust toolchain | 1.101.0 |
| `worker` crate (workers-rs) | 0.10.0, exact |
| `worker-build` | 0.10.0 |
| Wrangler | 4.177.0, exact |
| Compatibility date | 2026-12-01 |
| `leptos` | 0.8.23, exact |

The `worker` crate, `worker-build`, Wrangler and the compatibility date
form one unit. They are upgraded **together, in one change of their own**,
and the end-to-end gate is the proof that the upgrade works.

**Tools.** Development tools are Python 3 programs that use the standard
library only (`tools/`). Node.js is needed only to run Wrangler and the
local Workers runtime. Neither is part of the product. One tool is a
Node.js script, for the reason given in
[ADR 0013](0013-local-server-through-the-runtimes-interface.md).

**Release profile.** `opt-level = "z"`, link-time optimization, one
codegen unit, `panic = "abort"`, and no `strip` (it removes a section that
`wasm-bindgen` needs).

## Consequences

- Everything that knows Cloudflare is in two crates
  ([ADR 0009](0009-workspace-layout.md)). The domain, the use cases, the
  texts and the pages are plain Rust and are tested without the runtime.
- The platform's limits are accepted and recorded: 10 GB per D1 database,
  one query at a time per database, no interactive transactions, and no
  jurisdiction for Japan. The last one is an open decision of the owner
  ([DEC-04](../requirements/open-decisions.md)).
- A panic ends the isolate and every request in flight on it. Request
  handling therefore must not panic; lints make that a compile error
  ([ADR 0012](0012-quality-gates-as-code.md)).
- The input materials named the 0.8 line of workers-rs. The current line
  is 0.10 and is the one that was proven, so it is the one that is pinned.
- Wrangler 4.177.0 announces a newer command-line tool, `cf`, as
  Cloudflare's recommended default. It is not adopted now: the pinned set
  was proven with Wrangler. It is looked at with the next upgrade of the
  platform unit.

## Alternatives considered

- **A container service with an ordinary Rust web framework.** More
  portable and with fewer runtime limits, but it brings servers, scaling
  and patching to operate. It is not the direction of the project. The
  crate boundaries keep it possible.
- **Several Workers from the start** (interface, ingestion, dispatch).
  There is no scaling, ownership or trust boundary yet that would justify
  the extra deployments and the contracts between them.
- **Following the newest versions without pinning.** A build that changes
  without a commit cannot be reproduced or bisected.
