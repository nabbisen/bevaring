# Goals and non-goals

## Goals

| ID | Goal |
|---|---|
| G-01 | A team sees a trustworthy, chronological picture of a customer account without assembling it by hand. |
| G-02 | A team notices a meaningful change in a customer's situation earlier than it does today, and sees why the system reports it. |
| G-03 | A person can judge every signal, and that judgment is kept beside the signal, never in place of it. |
| G-04 | A signal leads to a concrete, owned, tracked next step, confirmed by a person. |
| G-05 | The history of evidence, interpretation, decision and action stays connected and auditable. |
| G-06 | Customer evidence reaches another department in a structured, reviewed form, without widening access to the whole customer record. |
| G-07 | A new team reaches its first useful result with sample or imported data, before it connects a production system. |
| G-08 | A customer organization can trust the platform with its data: strict tenant isolation, least privilege, privacy by default, and an honest description of where data is and who can reach it. |
| G-09 | Every core workflow is usable in Japanese and English, with a keyboard, and with assistive technology. |

The commercial objective behind these goals is to help customers improve
retention and expansion. Bevaring **does not promise an NRR figure**.
Revenue retention depends on product fit, pricing, budgets, competition and
contracts, which no platform controls.

## Non-goals

These are boundaries for the initial releases. A non-goal is changed only by
a recorded decision of the project owner.

| ID | Bevaring does not… |
|---|---|
| NG-01 | replace a CRM, a billing or contract system, a support desk, marketing automation or product analytics. |
| NG-02 | provide a general-purpose BI or report designer. |
| NG-03 | send outbound sales or retention messages automatically. |
| NG-04 | make discount, pricing, renewal or contractual decisions. |
| NG-05 | act as a customer data lake that collects every source by default. |
| NG-06 | offer a large connector catalogue before demand is validated. |
| NG-07 | use predictive machine learning before reliable evidence and labels exist. |
| NG-08 | benchmark across tenants or train models on tenant data. |
| NG-09 | provide an identity-management product of its own. |
| NG-10 | guarantee a customer's NRR improvement. |
| NG-11 | guarantee Japan-only data residency on infrastructure that does not provide that guarantee. |
| NG-12 | ship as self-hosted or on-premises software in the initial releases. |

## How success is measured

Three layers are measured separately. An improvement in one is not proof of
an improvement in the next.

**1. Product delivery — does Bevaring collect and organize useful data
reliably?**

- ingestion success and retry rates per source;
- processing latency per source;
- duplicate rate after idempotent processing;
- share of unresolved or low-confidence account associations;
- share of signals with complete evidence provenance;
- age of the latest successful synchronization.

**2. Operational behaviour — does the team recognize, review and act
better?**

- time from tenant creation to the first useful account timeline;
- time from the first import or connection to the first evidence-linked
  signal;
- time to the first human-confirmed action, and to a second active user;
- time from signal detection to human review;
- share of reviewed signals confirmed, corrected, dismissed or deferred;
- share of recommendations that become actions; completion and overdue
  rates;
- reported usefulness and false-alert burden.

**3. Customer business outcome — does the customer see a better result
over a defensible period?**

- cohort NRR and GRR, where the customer can supply reliable figures;
- renewal rate, gross churn, expansion and contraction;
- customer-defined measures, such as fewer avoidable escalations.

NRR is computed for a starting cohort of existing customers:

```text
NRR = (starting recurring revenue + expansion − contraction − churn)
      / starting recurring revenue × 100
```

Gross Revenue Retention (GRR) leaves expansion out and is reported beside
NRR, because strong expansion can hide customer losses. For any outcome
study the cohort, the revenue basis, the period, and the treatment of
reactivation, plan changes, discounts and transfers are written down first.
There is no universal NRR target in this project; a baseline is agreed with
each design partner.

Early pilots are judged on layers 1 and 2. Layer 3 is a long-cycle measure.

## Who it is for first

> **Hypothesis, not a fact.** The first segment is growing to mid-market
> B2B SaaS organizations that already use a CRM, a support system and a
> collaboration or issue-tracking tool, have a working Customer Success
> team, and cannot justify the cost of a large enterprise customer-success
> suite.

This hypothesis is validated by interviews, by access to realistic data and
by pilot conversion, not by desk research
([open decision DEC-01](../requirements/open-decisions.md)).

## Assumptions that are not facts

Each of these is validated, limited to a segment, or removed from what the
product commits to:

- customers will grant access to CRM and support data;
- a particular pair of providers is common in the target market;
- any single health or risk rule predicts churn reliably;
- customers will accept external AI processing of communication content;
- one database per tenant is operationally simple at the intended scale;
- an Asia-Pacific location hint is enough for every Japanese customer;
- one NRR target fits every segment;
- a live integration can be onboarded in fifteen minutes;
- AI classification improves action quality without alert fatigue.
