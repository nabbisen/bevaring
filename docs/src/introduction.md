# Bevaring

**Bevaring** is a customer touchpoint intelligence and execution platform
for B2B software companies. It collects the touchpoints a company has
with its customers, turns them into signals that explain themselves, and
helps the people responsible to decide, act and learn from the outcome.
Its purpose is to help its customers improve their net revenue retention.

The name is Norwegian for *preservation*: keeping what is valuable.

## The idea in one picture

```text
capture evidence ─► resolve identity ─► organize context ─► detect signals
                                                                  │
   record outcomes ◄─ confirm and act ◄─ recommend ◄─ review and assess
          │
          └────────────────────► new evidence ─► …
```

Four things set the direction:

- **Evidence comes in with little manual work**, and every piece of it
  keeps its source and its time.
- **A signal explains itself**: the rule, its version, and the evidence
  behind every number. Missing data is never shown as good news.
- **People decide.** Nothing moves from a signal to an action without a
  person, and the decision is recorded.
- **Each organization's data is its own**, by construction, from the
  first line of code.

## Where the project is

**Version 0.1.0 is the foundation.** It proves the architecture from end
to end with the smallest workflow that touches every layer: demonstration
data, an account list, one signal with its explanation and evidence, and
a timeline, in Japanese and English.

It runs on a developer's machine. It has no sign-in for real users, it
collects nothing from real systems, and **it must not hold real customer
data**. What comes next, and in which order, is in the
[roadmap](./project/roadmap.md).

## How this book is organized

The book is arranged by what a reader wants to do.

| You want to… | Read |
|---|---|
| **understand** what Bevaring is for | [Concept](./product/concept.md), [Goals and non-goals](./product/goals.md), [Business requirements](./product/business-requirements.md), [Glossary](./reference/glossary.md) |
| **try** it | [Quick start](./guide/quick-start.md), [Reading the pages](./guide/reading-the-pages.md) |
| know what it **must do** | [System requirements](./requirements/index.md), [Open decisions](./requirements/open-decisions.md) |
| know **how and why** it is built | [Architecture](./design/architecture.md), [Domain model](./design/domain-model.md), [Tenancy](./design/tenancy.md), [Security design](./design/security.md), [Interface design](./design/ui.md), [Testing](./design/testing.md), [Decision records](./adr/index.md) |
| **build** it | [Development guide](./project/development.md), [Process](./project/process.md), [Roadmap](./project/roadmap.md) |
| **review and steer** it | [Roadmap](./project/roadmap.md), [Open decisions](./requirements/open-decisions.md), [Departures from the input materials](./project/departures.md), [Technical validation record](./design/validation.md) |

## Licence

Bevaring is licensed under the Apache License, Version 2.0.
