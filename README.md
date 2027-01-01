# Bevaring

*retention reward of success*

[![CI](https://github.com/nabbisen/bevaring/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/nabbisen/bevaring/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](./LICENSE)
[![Rust 2024](https://img.shields.io/badge/rust-2024%20edition-orange.svg)](./rust-toolchain.toml)

**Customer touchpoint intelligence and execution for B2B software
companies.** Bevaring collects the touchpoints a company has with its
customers, turns them into signals that explain themselves, and helps the
people responsible to decide, act and learn from the outcome. Its purpose
is to help its customers improve their net revenue retention.

> **Status: 0.1.0, the foundation.** It runs on your own machine with
> fictional demonstration data. It has no sign-in for real users yet and
> **must not hold real customer data**. See the [roadmap](./ROADMAP.md).

## Overview

```text
capture evidence ─► resolve identity ─► organize context ─► detect signals
                                                                  │
   record outcomes ◄─ confirm and act ◄─ recommend ◄─ review and assess
```

Bevaring is built around this loop. Today the first part of it works from
end to end:

- **Organizations, members and roles**, with each organization's data
  separated from every other by construction.
- **An account list** that shows, for every account a person may see, the
  state of one signal and the two numbers behind it.
- **An account page** that explains the signal: what was counted, how the
  rule decides, every ticket behind the numbers, and what the signal does
  *not* tell you. Below it, the timeline of the account's touchpoints.
- **Japanese and English**, for every text.

The loop continues with ingestion (0.2.0), assessment and action (0.3.0),
real sign-in and hosting (0.4.0), and readiness for a pilot (0.5.0).

## Why, and when

**Why.** A Customer Success team sees its customers through many tools: a
support desk, a CRM, a calendar, product usage. Warnings are scattered,
and a single "health score" hides its reasons, so nobody can check it or
act on it with confidence. Bevaring keeps what happened (evidence), what
follows from it (signals), what a person concluded (assessments) and what
was done (actions) as separate, linked records, so that every number can
be traced to its source and every decision to a person.

**When to use it now.** To evaluate the concept and the design, to see
the foundation run, and to contribute to it.

**When not to use it yet.** For real customers or real data. Real sign-in
arrives with milestone 0.4.0, and the first real data with the pilot that
milestone 0.5.0 prepares.

## Quick start

You need Rust (through `rustup`), Python 3.11 or later, Node.js 22.19 or
later, a C compiler and Git. Nothing is installed system-wide.

```sh
python3 -B tools/dev.py setup    # install the pinned tools into this working copy
python3 -B tools/dev.py demo     # build, create the local database, load the data, serve
```

When the server is ready, it prints a sign-in link. Open it in your
browser and press "Sign in": you are signed in as a fictional team manager.
The link carries a key that is made for that one run, so that nothing else
in your browser can read the demonstration. `python3 -B tools/dev.py serve --as csm`
shows the same data as a colleague who sees only their own accounts. The
[quick start](./docs/src/guide/quick-start.md) walks through it.

## Features and design notes

- **A signal explains itself.** It names its rule and version, lists its
  evidence, and states its limits. A rule is a function that can be read
  and tested, not a score.
- **Missing data is never good news.** A signal that cannot be evaluated
  says so and shows no number. Data that is out of date carries a warning
  wherever its result appears.
- **A result changes only when its data changes.** A signal is about the
  period before data was last received, and the pages name that moment.
  It neither lapses nor appears because time passed.
- **People decide.** Nothing moves from a signal to an action without a
  person, and the design keeps a record of who decided what.
- **Tenant isolation is structural.** No data can be read without a
  scope that only an active membership yields; every statement and every
  key carries the tenant; tests attack the boundary with two tenants.
- **Pages are HTML from the server.** No script runs in the browser, and
  the content security policy allows none. Pages are built from native
  HTML, work with a keyboard, and are checked automatically for their
  structure and their colour contrast.
- **The quality gates are code.** One program defines them, and
  continuous integration runs that same program.

| | |
|---|---|
| Language | Rust, edition 2024 |
| Runtime | One Cloudflare Worker (WebAssembly) |
| Data | Cloudflare D1; R2 and Queues from 0.2.0 |
| Rendering | Leptos, on the server only |
| Tools | Python 3, standard library only; Wrangler for the local runtime |

## More detail

| | |
|---|---|
| The documentation, as a book | [`docs/src/`](./docs/src/introduction.md): concept, requirements, design, decision records, guides |
| What is built next | [ROADMAP.md](./ROADMAP.md) |
| Designs of the work | [`rfcs/`](./rfcs/README.md) |
| Changing Bevaring | [CONTRIBUTING.md](./CONTRIBUTING.md), the [development guide](./docs/src/project/development.md) |
| What changed | [CHANGELOG.md](./CHANGELOG.md) |
| Reporting a vulnerability | [SECURITY.md](./SECURITY.md) |

## Licence

Bevaring is licensed under the [Apache License, Version 2.0](./LICENSE).
See [NOTICE](./NOTICE).

Author: nabbisen
