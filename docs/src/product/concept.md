# Concept

## What Bevaring is

Bevaring is a **customer touchpoint intelligence and execution platform**
for B2B SaaS organizations that want to improve Net Revenue Retention (NRR).

Customer-facing information is spread over a CRM, a support desk, e-mail,
chat, calendars, product analytics, billing and issue trackers. A team that
wants to know how a customer is doing has to assemble that picture by hand,
and usually does so late. Bevaring collects selected touchpoints, attaches
them to the right customer account, explains what changed, and helps the
team decide and follow through.

It works **beside** the existing systems of record. The CRM stays the
authority for the account, the billing system for the contract, the support
desk for the ticket. Bevaring keeps a traceable operational view with links
back to the source.

## The core concept: one loop

Everything Bevaring does is a step in one loop:

```text
capture evidence
  → resolve customer identity
    → organize context
      → detect signals
        → review and assess
          → recommend an action
            → confirm and execute
              → record outcomes
                → (new evidence)
```

A feature belongs in the product when it makes a step of this loop more
reliable, faster, or easier to trust. That is the scope filter for every
later decision.

The loop only earns trust if its steps stay distinguishable. Bevaring
therefore keeps six kinds of record strictly apart, in the model, in storage
and on the screen:

| Record | What it is | Who produces it |
|---|---|---|
| **Evidence** | Something that happened, as a source reported it: a ticket, a meeting, a usage observation. | A source system or an import |
| **Signal** | An observation derived from evidence by a versioned rule, valid for a period. | The system |
| **Assessment** | A person's judgment of a signal: confirmed, rejected, annotated, deferred. | A person |
| **Recommendation** | A proposed next step, with its reasons and its evidence. | The system, edited by a person |
| **Action item** | Work a person has agreed to do, with an owner and a state. | A person |
| **Action execution** | The record of an attempted or completed side effect in another system. | The system, after a person confirmed |

A raw event is not a signal. A signal is not a human assessment. A
recommendation is not an executed action. And two events that happened one
after the other are not proof that the first caused the second.

## Four pillars

1. **Zero-entry.** Reduce repetitive manual entry by collecting authorized
   touchpoints from the systems a team already uses. The goal is minimal
   manual work, not the promise that every useful fact can be captured
   without a person.
2. **Evidence-based explanation.** Show the observations and the reasoning
   behind a signal: which evidence, from which period, how fresh, under
   which rule version, and what is uncertain or missing. Bevaring says
   "associated with" and "contributed to this signal"; it says "caused" only
   when a defensible causal method supports it.
3. **Cross-departmental bridging.** Let Customer Success, Support, Sales,
   Product and Engineering share relevant customer evidence and structured
   follow-up, without a new CRM and without giving every user every
   communication.
4. **Human-confirmed playbooks.** Prepare prioritized next steps and drafts,
   and keep consequential decisions and external actions under explicit
   human control.

## Principles

These principles decide between alternatives when requirements do not.

1. **Evidence before interpretation; interpretation before recommendation;
   confirmation before execution.**
2. **Explainability over unexplained scores.** A status without its evidence,
   rule version, period and limitations is not shown.
3. **Missing is not inactive.** Absent, stale or conflicting data is shown
   as such. It is never turned into a confident statement.
4. **Tenant isolation from the first line of code.** Every request, record,
   object, job and audit event is tenant-scoped. This is a foundation, not a
   later maturity phase.
5. **Deterministic rules before models.** AI is an assistant that may be
   added later. It is never a prerequisite, never an authority on facts,
   identity or permissions, and never executes anything by itself.
6. **Customer value before feature breadth.** One complete workflow is worth
   more than many partial ones.
7. **Useful density without sacrificing accessibility.** Business users need
   efficient daily screens; that never reduces target sizes, readability,
   keyboard access or screen-reader use.
8. **Minimal irreversibility.** Avoid premature generalization, and avoid
   structures that make later correction, integration or tenant separation
   hard.
9. **Portable domain logic.** The business model and its rules do not depend
   on one cloud vendor's types.

## What Bevaring is not

Bevaring is not a CRM, a billing or contract system of record, a support
desk, a product analytics suite, or a general reporting tool. It does not
send customer communication or make commercial decisions on its own.
[Goals and non-goals](./goals.md) lists the boundaries precisely.

## The first workflow

The first usable release proves the loop once, end to end, on a small scale.
The working title of that workflow is **renewal-risk review**:

1. A team starts with a demonstration tenant that holds synthetic accounts
   and support data, or imports its own accounts and dated support and
   usage events from CSV files.
2. Each imported record is matched to an account by deterministic keys.
   Ambiguous records stay unresolved and visible.
3. The account page shows a timeline with the source, the time of the event
   and the state of ingestion for every item.
4. One deterministic signal is evaluated: an increase in unresolved
   high-priority support issues over a defined window.
5. The signal shows its exact evidence and rule conditions, and warns when
   the data is stale or incomplete.
6. A Customer Success Manager confirms, rejects or annotates the signal.
7. Bevaring proposes a templated next step that the person can edit.
8. The person confirms an action item; the confirmation is recorded.
9. The action shows its state, and later evidence updates the picture.

This workflow does not pretend to predict churn, to establish causation, or
to automate customer operations. It shows that evidence, interpretation and
action stay connected and auditable.

The signal in step 4 is a working hypothesis. It is precise enough to build
and test; whether it is useful enough for a pilot is decided with a design
partner ([open decision DEC-13](../requirements/open-decisions.md)).
