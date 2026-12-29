# Business requirements

This page states what the business needs from Bevaring, before any system
design. The [system requirements](../requirements/index.md) derive from it.

## The problem

In the organizations Bevaring is for, these problems are expected. They are
**hypotheses to validate** with each customer, not universal facts.

- Account context is assembled manually and inconsistently.
- Important changes in usage, support demand or commercial status are
  noticed late or missed.
- A health score is visible without a clear explanation.
- What a Customer Success Manager observes never reaches Product or
  Engineering in a structured form.
- A team identifies an issue and then fails to agree on ownership and
  follow-up.
- The outcome of an action is not connected to the evidence that prompted
  it.

## Who uses it

| Role | Objective | Starts at |
|---|---|---|
| **Customer Success Manager (CSM)** | Protect renewals and move assigned accounts toward their outcomes. | Recommended actions, filtered to their own accounts |
| **CS Manager** | Manage portfolio health, team execution and escalation. | Health and risk list |
| **Integration Operator** | Keep connected sources and ingestion reliable. | Integration settings |
| **Tenant Admin** | Manage the organization's tenant: people, roles, settings. | Administration |
| **Read Only** | Understand account status without changing anything. | Account list |

Two rules about these roles are business requirements, not implementation
details:

- **Administrative authority is not content access.** A Tenant Admin manages
  membership and settings; reading customer communication is a separate
  permission.
- **High-risk permissions are separable from role names.** Whether a CSM may
  send an e-mail, or who approves an escalation, is a tenant policy.

Other actors are not people: the external providers, the connector identity
that acts for one tenant against one provider, the background worker, and
the platform operator who maintains the hosted service and has no routine
access to tenant content.

## Business requirements

| ID | Requirement |
|---|---|
| BR-01 | A team completes the whole loop for one account: evidence, association, timeline, signal, assessment, recommendation, action, outcome. |
| BR-02 | Evidence arrives with as little manual entry as the sources allow: a demonstration tenant, a validated CSV import, and connectors chosen from customer discovery. |
| BR-03 | Every signal shows the evidence, the rule and its version, the period, the freshness of the data, and what is uncertain. No status is shown without its explanation. |
| BR-04 | A person reviews every signal that leads to action. The person's judgment is recorded beside the system's result and never replaces it. |
| BR-05 | No consequential external action happens without a permission and an explicit confirmation by a person. |
| BR-06 | Records from different systems are attached to the right customer account. Uncertain matches stay visible and are corrected by a person; a correction can be undone. |
| BR-07 | Another department receives a structured, reviewed handoff with references to the evidence, without gaining access to the whole customer record. |
| BR-08 | A new team sees a timeline, an explained signal and a reviewable recommendation before it connects a production system. |
| BR-09 | Each role sees the work that is relevant to it, and nothing it must not see or do. |
| BR-10 | The history of who saw what change, decided what, and did what is auditable. |
| BR-11 | A customer organization's data is isolated from every other organization's, can be exported, corrected and deleted, and is kept no longer than agreed. |
| BR-12 | The product describes its data locations and processors truthfully. It makes no residency or compliance claim that the infrastructure or a legal review does not support. |
| BR-13 | The product is usable in Japanese and English, and accessible to people who use a keyboard, magnification or a screen reader. |
| BR-14 | The service is offered as hosted software: a customer installs nothing. |
| BR-15 | Adoption is measurable: time to first value, data quality, workflow use, and — separately — the customer's own outcome. |
| BR-16 | AI assistance, when it is added, can be switched off per tenant, and every workflow still works without it. |

## Workflows

### A — First-time onboarding

1. A tenant administrator is created or invited.
2. The team opens a prepared demonstration tenant, or uploads a validated
   CSV sample.
3. It sees an account, a timeline, an explained signal and a proposed
   action.
4. It chooses one production source, grants the minimum scopes, and selects
   the data categories to ingest.
5. It reviews account matching and resolves ambiguous associations.
6. It invites a second person in another role.
7. It completes the first human-confirmed action and records the result.

### B — A CSM handles a renewal-risk signal

1. The CSM opens the recommended actions for their accounts.
2. They read a plain-language summary of the strongest contributing
   factors.
3. They open the linked evidence: source, event time, time of receipt,
   account association, and any uncertainty.
4. They confirm, edit or dismiss the assessment, with a reason where it
   matters.
5. They review the proposed next step and its draft, and confirm what
   policy permits.
6. Bevaring records the actor, the version of the recommendation, the
   evidence references, a summary of the action, the external result and
   the outcome.

### C — Support-to-Product escalation

1. People notice several touchpoints that seem to concern one product
   issue.
2. Bevaring groups the evidence as a candidate theme. It does not claim a
   cause because records correlate.
3. An authorized person reviews the group, edits a short summary and
   confirms a handoff.
4. Bevaring creates or updates an issue in the chosen external system and
   keeps the reference.
5. The issue's status comes back, within the permissions of the connector.

### D — Identity correction

1. A record is matched to no account, or to the wrong one.
2. An authorized person sees the unresolved or doubtful association with
   its matching method and source.
3. They confirm, reject, or change it, with a reason.
4. Derived signals that depended on the old association are marked for
   re-evaluation. The original source record is unchanged.
5. The correction can be reversed and is in the audit trail.

### E — Recovering a failed synchronization

1. The operator opens the connection and sees the last success, the
   cursor, the failing job, the error category and the affected period.
2. They inspect a redacted diagnostic view, correct the configuration or
   credential, and retry.
3. Replayed data is deduplicated: no duplicate touchpoints, no repeated
   actions.
4. The result and the operator's action are in the audit trail.

## Screens

The product starts with ten screens. The daily path through them is
**list → detail → history → action**.

1. Sign-in
2. Tenant selection and initial setup
3. Account list
4. Account detail
5. Touchpoint timeline
6. Health and risk list
7. Recommended actions
8. Integration settings
9. Administration
10. Audit log

## Customer discovery

Engineering does not decide the following from desk research. The project
owner leads discovery with potential users in at least five roles — CSM, CS
Manager, Support lead, Product Manager, and the buyer or administrator —
and the answers enter the project as recorded decisions.

- Which customer situation is most costly when it is missed?
- What does the team do today between the first evidence and an action?
- Which system holds the authoritative account identity?
- Which integration permissions can the buyer realistically grant?
- Which data may not leave the organization?
- What makes a recommendation useful?
- Who may approve a customer-facing action?
- What evidence would convince the buyer to continue a pilot?

The questions are asked about recent, concrete cases: a churn risk, an
expansion, a delayed escalation, a manual reconciliation.
