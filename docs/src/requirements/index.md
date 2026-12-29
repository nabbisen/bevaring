# System requirements

This is the requirements baseline of Bevaring. It derives from the
[business requirements](../product/business-requirements.md) and is the
reference for design, tests and reviews.

| Page | Content |
|---|---|
| [Functional requirements](./functional.md) | Workflows, screens, interaction, accessibility, localization, data and its lifecycle |
| [Security and privacy requirements](./security.md) | Authentication, authorization, tenant isolation, audit, privacy, AI governance |
| [Quality requirements](./quality.md) | Performance, reliability, operations, distribution, and the acceptance criteria |
| [Open decisions](./open-decisions.md) | What is not decided, who decides it, and what it blocks |

## How to read a requirement

Every requirement has a stable identifier. Identifiers are never reused and
never renumbered; a withdrawn requirement keeps its number and says so.

**Priority**

| Priority | Meaning |
|---|---|
| **P0** | Required before a safe pilot or the core workflow. A P0 requirement is often invisible: tenant isolation is P0. |
| **P1** | Required for a production-ready first release. |
| **P2** | A later capability. |

**Origin**

| Origin | Meaning |
|---|---|
| **Baseline** | Established by the product concept. Changed only by the project owner. |
| **Derived** | Follows from the baseline and from technical, security or accessibility analysis. |
| **Provisional** | A working value that a pilot or a decision must confirm. |

**Identifier families**

| Family | Subject |
|---|---|
| `ACT` | Actors and workflows |
| `UX-UI`, `UX-A11Y`, `UX-I18N` | Interface, accessibility, localization |
| `DATA-MOD`, `DATA-ID`, `DATA-EVD`, `DATA-REL`, `DATA-LIFE` | Data model, identity, evidence chain, reliability, lifecycle |
| `SEC-AUTH`, `SEC-AUTHZ`, `SEC-TEN`, `SEC-NET`, `SEC-AUD`, `SEC-PRIV`, `SEC-AI` | Security and privacy |
| `NFR` | Quality attributes |
| `OPS`, `DIST` | Operations, distribution and release |
| `DEC` | Open decisions |

## How requirements are used

- A design document, an RFC and a handoff name the requirements they serve.
- A change request names the requirements it addresses, the behaviour that
  changes, the migration impact, the security and accessibility impact, and
  the evidence from tests.
- A test that exists because of a requirement names it.
- A requirement is changed in this baseline first, with its reason, and
  only then in design and code.

## Invariants

These hold from the first line of code and are not traded against schedule:

1. Strict tenant isolation and server-side authorization.
2. Separate, auditable records for raw evidence, derived signals, human
   assessments, recommendations and actions.
3. Reliable, idempotent ingestion with visible failure recovery.
4. Secure handling of credentials, and isolated environments.
5. Human confirmation before consequential customer-facing actions.
6. Accessible Japanese and English workflows that work without client-side
   script.
7. Retention, export, deletion and data-flow documentation before
   production data is ingested.
8. Tested migration, backup, recovery and release procedures before a
   production commitment.
