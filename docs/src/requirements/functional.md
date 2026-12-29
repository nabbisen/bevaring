# Functional requirements

Unless a row says otherwise, the requirements on this page are **derived**:
they follow from the product concept and from the review of its business,
interface and system aspects. See [how to read a requirement](./index.md).

## Actors and workflows

| ID | Priority | Requirement |
|---|---:|---|
| ACT-01 | P0 | The system shall support the complete core workflow: capture a touchpoint → normalize it and associate it with an account or contact → present the evidence in a timeline → generate an evidence-linked signal → allow human assessment → create a recommendation → confirm and track an action → record the outcome and the history. |
| ACT-02 | P0 | Every user shall see a landing view and navigation appropriate to their role. No user shall have to navigate through integration or administration functions irrelevant to their role. |
| ACT-03 | P0 | A CSM shall be able to inspect their assigned accounts, review linked evidence, annotate or assess a signal, edit a proposed response, and create a follow-up action, within their permission scope. |
| ACT-04 | P0 | A CS Manager shall be able to review the authorized portfolio, inspect the rationale behind risk and expansion signals, assign or reassign account and action ownership where permitted, and review execution status. |
| ACT-05 | P0 | An Integration Operator shall be able to inspect connector status, job history, retryable failures and synchronization cursors, without general authority to execute customer-facing actions. |
| ACT-06 | P0 | A Tenant Admin shall be able to manage tenant membership and role assignments and to inspect security-relevant audit events. Administrative authority shall not confer access to all customer communication or content. |
| ACT-07 | P0 | A Read Only user shall have no server-side permission to mutate, import, manage connectors, approve, or execute actions. Hiding a control in the browser is not an authorization control. |
| ACT-08 | P1 | The system should support handoffs from Customer Success to Product or Engineering, with a reviewable summary, references to source evidence, a destination mapping, and a confirmation before an external issue or ticket is created. |
| ACT-09 | P1 | Onboarding should offer a prepared demonstration tenant, a sample CSV import, or both, so that a new team sees a timeline, an explainable signal and a reviewable recommendation before it connects a production system. |
| ACT-10 | P1 | The system should expose adoption measures such as time to first core action, first documented result, milestone completion and number of active users in a tenant. These stay distinct from the customer's actual NRR. |
| ACT-11 | P2 | The system may support standardized onboarding or playbook templates for customer segments, after discovery has established the segments and their workflows. |

## Screens and interaction

The ten initial screens are: sign-in; tenant selection and initial setup;
account list; account detail; touchpoint timeline; health and risk list;
recommended actions; integration settings; administration; audit log.

| ID | Priority | Requirement |
|---|---:|---|
| UX-UI-01 | P0 | Every screen shall have the same overall structure: a skip link, a semantic header and navigation, the tenant and account context where relevant, a breadcrumb trail, one meaningful page heading, a consistent place for help, and a main region. |
| UX-UI-02 | P0 | Read-heavy tabular data (account list, health and risk list, audit log) shall use native HTML tables. A custom grid is used only where an interaction truly requires one. |
| UX-UI-03 | P0 | Search, filters, sort order, tabs and pagination shall be part of the URL where practical, so that a view can be bookmarked, refreshed, shared within permissions, and rendered by the server. |
| UX-UI-04 | P0 | The account detail shall present the leading explanatory factors before secondary metrics. A user shall not have to infer from a score why an account is at risk. |
| UX-UI-05 | P0 | The touchpoint timeline shall be a chronological semantic list grouped by date, not only a visual chart. |
| UX-UI-06 | P0 | A recommendation shall have a consistent structure: an action headline; a compact rationale; links to the source evidence; an editable draft or action preview; and predictable controls to confirm, edit, or dismiss with a reason. |
| UX-UI-07 | P0 | An error shall stay visible in the context it belongs to. A transient notification shall never be the only place where a failure is reported. |
| UX-UI-08 | P0 | A destructive action or an external side effect shall require a clear confirmation, with accessible focus handling and a summary of what will happen. |
| UX-UI-09 | P0 | The interface shall distinguish, in words and in presentation, a source event, a derived signal, a human assessment, a recommendation and an executed action. |
| UX-UI-10 | P0 | Uncertain, missing, stale and conflicting data shall be shown as such. It shall never be converted silently into a confident value. |
| UX-UI-11 | P0 | Every list and detail view shall have defined states for loading, empty, partial data, stale data, permission denied, and recoverable error. |
| UX-UI-12 | P0 | The interface shall not describe a statistical association as a proven cause. It uses "associated evidence", "contributing factors" or "possible explanation" unless the method supports a causal claim. |
| UX-UI-13 | P0 | Essential navigation and forms shall work when client-side script is unavailable. |
| UX-UI-14 | P1 | Where a drag operation exists, an equivalent single-pointer operation (for example, "move up" and "move down") shall exist. |
| UX-UI-15 | P1 | An action shall be reversible where the domain permits it. Where it is not, the consequence is shown before confirmation and the execution record is kept. |

## Accessibility

The target is **WCAG 2.2 Level AA** for all core screens and workflows. The
Digital Agency Design System of Japan and the W3C guidance on cognitive
accessibility are practical references for Japanese interfaces.

| ID | Priority | Requirement |
|---|---:|---|
| UX-A11Y-01 | P0 | All core workflows shall be operable by keyboard without a pointer. Focus order shall be logical and visible, and never obscured by sticky headers, footers or dialogs. |
| UX-A11Y-02 | P0 | The product shall meet the WCAG 2.2 AA contrast and non-text contrast requirements. Colour alone shall never identify risk, health, expansion, severity or action state. |
| UX-A11Y-03 | P0 | Pointer targets shall be at least 24 × 24 CSS pixels where WCAG 2.2 AA applies. The design target for primary calls to action, navigation items and standalone icon buttons is 44 × 44 CSS pixels. |
| UX-A11Y-04 | P0 | Every form control shall have a programmatic label. A validation error shall be associated with its field and shown next to it, not only in a transient notification. |
| UX-A11Y-05 | P0 | Pages shall use semantic landmarks, headings, tables, lists, buttons and links. ARIA supplements native semantics and does not replace them unnecessarily. |
| UX-A11Y-06 | P0 | A dynamic status change shall be announced without moving focus unexpectedly. Non-urgent updates use a persistent, initially empty polite live region; assertive alerts are reserved for urgent conditions. |
| UX-A11Y-07 | P0 | A dialog shall have an accessible name, receive focus when it opens, contain focus while open, and return focus to the invoking control when it closes. |
| UX-A11Y-08 | P0 | Authentication shall allow password managers and copy and paste. It shall not rely on memory puzzles or inaccessible cognitive tests. |
| UX-A11Y-09 | P1 | Core views shall remain usable at 200% and 400% zoom and with increased text spacing. No fixed-width localized control may clip essential content. |
| UX-A11Y-10 | P1 | Every chart shall have a concise text explanation and an equivalent accessible data table or structured view. |
| UX-A11Y-11 | P1 | Manual accessibility checks shall include keyboard-only testing and representative screen-reader testing with NVDA and VoiceOver; TalkBack for supported mobile workflows. |
| UX-A11Y-12 | P1 | The design shall consider reduced motion, colour-vision diversity, low vision, motor impairments, cognitive and attention differences, and screen magnification. |

## Localization and content

| ID | Priority | Requirement |
|---|---:|---|
| UX-I18N-01 | P0 | Japanese and English shall be supported from the beginning. The architecture shall not assume one language's strings or layout. |
| UX-I18N-02 | P0 | Every server-rendered response shall set the correct `lang` attribute for the active locale. Mixed-language content should be marked where practical. |
| UX-I18N-03 | P0 | A timestamp shall be stored as an unambiguous instant in UTC and displayed with an explicit time zone. |
| UX-I18N-04 | P1 | Dates, times, numbers, currencies and time-zone labels shall be formatted according to the locale and the settings of the user or tenant. |
| UX-I18N-05 | P0 | A translated string shall contain no layout assumption and no manual line break. Containers and controls expand or wrap for longer text. |
| UX-I18N-06 | P1 | Fonts for Japanese and Latin text shall be chosen after testing readability, glyph coverage, licence and payload. |
| UX-I18N-07 | P1 | User-facing help shall be available in Japanese and English for the supported workflows. Developer documentation and code comments are in English. |

## Data model

| ID | Priority | Requirement |
|---|---:|---|
| DATA-MOD-01 | P0 | Reference records (accounts, contacts) shall be separate from event records (touchpoints, tickets, usage observations). |
| DATA-MOD-02 | P0 | Raw source material shall be separate from normalized records and from derived records. |
| DATA-MOD-03 | P0 | Provenance shall be preserved through every transformation: a derived record can be traced to the records and the rule version that produced it. |
| DATA-MOD-04 | P0 | History shall be kept, not overwritten: signals and health snapshots form a time series. |
| DATA-MOD-05 | P0 | Tenant identity shall be part of every data boundary and every relationship. |
| DATA-MOD-06 | P0 | Large payloads and attachments shall be kept in object storage; the relational store holds metadata, references, structured records and indexes. |
| DATA-MOD-07 | P0 | Every event shall carry its times separately: when it happened at the source, when the source last changed it, when Bevaring received it, when Bevaring processed it, and when the record was written. |

The conceptual entities and their relationships are in the
[domain model](../design/domain-model.md).

## Identity resolution

| ID | Priority | Requirement |
|---|---:|---|
| DATA-ID-01 | P0 | Every imported object shall keep its provider identity in an external-identity mapping scoped to the tenant and to the provider connection. An external identifier from one tenant or provider is never assumed to identify the same record in another. |
| DATA-ID-02 | P0 | The system shall match deterministically on trusted identifiers where they exist (an explicitly mapped CRM account identifier, a provider organization identifier, a verified domain association). Names and fuzzy text similarity alone shall never cause an automatic destructive merge. |
| DATA-ID-03 | P0 | An ambiguous match shall be marked unresolved or low-confidence and routed to an authorized review. The original source record and the match history are preserved. |
| DATA-ID-04 | P1 | An authorized user shall be able to confirm, reject, merge or unmerge identity associations. Each operation records its actor, time, reason, previous association and affected derived data. |
| DATA-ID-05 | P1 | Account and contact associations shall support validity intervals, so that a change of employer, of account ownership or of an external identifier does not corrupt the interpretation of historical touchpoints. |

The matching order is fixed: an explicit trusted external identifier; a
verified identifier; deterministic attributes such as a verified domain;
fuzzy similarity as a *candidate only*; human review. A match records its
method, its category or confidence, its source evidence and its review
state. Confidence is an operational aid, not a guarantee.

## The evidence chain

| ID | Priority | Requirement |
|---|---:|---|
| DATA-EVD-01 | P0 | The system shall keep these as separate concepts and records: source delivery; raw evidence; normalized event; association; signal; assessment; recommendation; action; outcome. |
| DATA-EVD-02 | P0 | A signal shall be produced by a versioned rule or model and shall be a time-bounded observation with its rationale and explicit links to its evidence. |
| DATA-EVD-03 | P0 | A human assessment shall never overwrite the evidence or the result it assesses. |
| DATA-EVD-04 | P0 | A signal shall not become an action automatically because a threshold was crossed. |
| DATA-EVD-05 | P0 | An action execution shall be idempotent and status-tracked. |
| DATA-EVD-06 | P0 | When new evidence, a corrected identity, a rule change or a source correction changes a derived record, the earlier record shall be superseded, not rewritten. Earlier decisions stay auditable. |
| DATA-EVD-07 | P0 | A signal that cannot be evaluated because data is missing shall be reported as not evaluable, with the reason. It shall not be reported as "no risk". |
| DATA-EVD-08 | P2 | Autonomous actions, if they are ever considered, require a separate product and risk decision, an opt-in per tenant, narrow allowlists, limits and an auditable emergency stop. |

## Reliability of ingestion

| ID | Priority | Requirement |
|---|---:|---|
| DATA-REL-01 | P0 | Ingestion shall be asynchronous and retryable where the provider permits. |
| DATA-REL-02 | P0 | Every provider event shall have a stable provider identifier, a source cursor, or a deterministic deduplication key. Where no stable identifier exists, the deduplication heuristic and its limits are documented. |
| DATA-REL-03 | P0 | Queue consumers shall be idempotent. Duplicate delivery shall not create duplicate domain records or repeated external actions. |
| DATA-REL-04 | P0 | Retries shall be bounded, and a message that cannot be processed shall reach a dead-letter queue that operators can inspect and replay safely. |
| DATA-REL-05 | P0 | A cursor shall advance only after the data it covers is durably processed. |
| DATA-REL-06 | P0 | A correction, a deletion or a revoked authorization at the provider shall start a defined workflow. Derived records based on the affected data are marked stale, recomputed or invalidated. |
| DATA-REL-07 | P0 | Parsing, authorization and provider errors shall not be suppressed. They are classified as retryable, permanent, configuration, authorization or data-quality failures. |

## Data lifecycle

The lifecycle stages are collection, transport, storage, use, correction,
retention, export, and deletion or offboarding.

| ID | Priority | Requirement |
|---|---:|---|
| DATA-LIFE-01 | P0 | Every stored data category shall have an owner, a purpose, a classification, a retention rule and a deletion behaviour, documented in a data inventory. |
| DATA-LIFE-02 | P0 | Tenant export and deletion workflows shall be designed before production onboarding, even if a self-service interface comes later. |
| DATA-LIFE-03 | P0 | Logs and traces shall not contain raw credentials, access tokens, full customer message bodies or unnecessary personal data. |
| DATA-LIFE-04 | P1 | A tenant administrator should be able to review the enabled connectors, the data categories collected, the last synchronization times and the retention settings. |
| DATA-LIFE-05 | P1 | A deletion workflow shall cover copies and derived records, not only the primary row. A legal retention hold is explicit, authorized and visible to the responsible operator. |
| DATA-LIFE-06 | P0 | Only source types, fields and purposes approved for a tenant shall be collected. A connector discloses the data categories and scopes it uses. |
| DATA-LIFE-07 | P1 | Raw payloads and other records shall expire automatically when their retention period ends, unless an approved hold applies. |
