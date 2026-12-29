# Quality requirements

## Quality attributes

The numbers in this table are **provisional engineering targets**, not
service guarantees. Each is confirmed with a defined workload, geography,
plan and measurement method during the pilot
([DEC-09](./open-decisions.md)).

| ID | Area | Requirement or provisional target |
|---|---|---|
| NFR-PERF-01 | Interactive performance | 95th percentile response time of account list and account detail at most 2.5 seconds on the pilot reference data set, excluding third-party latency. |
| NFR-PERF-02 | Data query | 95th percentile of a typical indexed query at most 300 ms under the agreed workload. The query plan and scanned rows are reviewed for every new high-volume query. |
| NFR-INGEST-01 | Ingestion freshness | 95th percentile of accepted provider events visible in the timeline within 5 minutes of receipt, under the pilot workload. |
| NFR-REL-01 | Delivery correctness | An accepted provider event is not lost. Delivery may repeat; the creation of logical records and side effects is idempotent. |
| NFR-AVAIL-01 | Availability | Target of 99.5% per month for the pilot, subject to the hosting plan and a written definition of the service level. |
| NFR-DR-01 | Recovery | Planning targets: recovery time at most 8 hours, recovery point at most 24 hours. Verified by actual restore tests. |
| NFR-SEC-01 | Tenant isolation | No known cross-tenant access path. Every tenant boundary test passes before a release. |
| NFR-A11Y-01 | Accessibility | WCAG 2.2 AA for all core pages and journeys, verified manually in addition to automated checks. |
| NFR-I18N-01 | Localization | Japanese and English for the core workflows, with the correct language tag and locale-correct formatting. |
| NFR-MAINT-01 | Maintainability | Domain rules are testable without the hosting runtime. Migrations and configuration are under version control. |
| NFR-OPS-01 | Observability | Every ingestion job, external action and privileged administrative operation has a correlation identifier and a recorded outcome. |
| NFR-PRIV-01 | Data minimization | No customer content is used outside the documented tenant purpose without separate authorization and contract controls. |

## Operations

| ID | Priority | Requirement |
|---|---:|---|
| OPS-01 | P0 | Logs shall be structured, with correlation identifiers, the operation, the outcome and the latency. The tenant identifier is logged only where that is safe. |
| OPS-02 | P1 | Metrics shall cover request latency and errors, queue depth and age, ingestion lag, duplicate and rejected events, connector health, query duration and rows scanned, storage growth, and action outcomes. |
| OPS-03 | P1 | A health view shall show the state of the service without disclosing tenant content. |
| OPS-04 | P1 | Alerts shall exist for sustained queue backlog, growth of the dead-letter queue, repeated connector authorization failure, migration failure, storage thresholds and unusual permission-denied rates. |
| OPS-05 | P1 | Backup, restore and disaster recovery procedures shall be defined and tested for structured data and for objects. Recoverability is not inferred from the name of a platform feature. |
| OPS-06 | P1 | Runbooks shall exist for release, rollback, credential rotation, tenant provisioning and offboarding. |
| OPS-07 | P0 | Local development, continuous integration, staging and production shall be isolated environments with separate resources, domains, provider applications and secrets. Local and CI use synthetic data only. |

## Distribution and release

| ID | Priority | Requirement |
|---|---:|---|
| DIST-01 | P0 | The first distribution model is hosted software as a service. A user needs a browser and nothing else. |
| DIST-02 | P1 | Tenant provisioning shall be repeatable and idempotent: it creates the directory record, the storage resources, default roles, the retention configuration, service identities and the first administrator invitation, and is safe to retry after a partial failure. |
| DIST-03 | P1 | A tenant shall not become active before its isolation configuration is verified. |
| DIST-04 | P1 | Offboarding shall revoke credentials, stop ingestion, export on request, delete or anonymize according to policy, and record completion. |
| DIST-05 | P1 | Tenant-level quotas shall exist for ingestion, storage, connector calls and concurrent work. |
| DIST-06 | P0 | Wrangler configuration and migrations shall be checked in. A manual change in a provider dashboard is documented and reconciled with the repository. |
| DIST-07 | P0 | The exact artifact that was tested is the artifact that is deployed. |
| DIST-08 | P1 | Migrations shall run through a controlled job with progress per database, retries and failure reporting, using expand-and-contract when two application versions may run at once. |
| DIST-09 | P1 | A rollback plan shall be tested. An application rollback is used only when the earlier version is compatible with the current schema; otherwise the fix goes forward or data is restored from a tested backup. |
| DIST-10 | P0 | The local quick start shall show the application, apply the baseline migration, and load synthetic data without any production credential. The selected environment is explicit in the startup output. |
| DIST-11 | P0 | A release shall be usable in its declared scope. Unfinished functionality is not shown behind partly wired controls. |
| DIST-12 | P1 | A release shall contain a tag, release notes (features, limitations, breaking changes, migrations, upgrade steps), checksums of published archives, a software bill of materials where practical, the tested tool and dependency versions, a configuration template without secrets, and documentation for operators and users. |

## Definition of done

A feature is complete when:

1. it satisfies an approved requirement and its acceptance test;
2. tenant scope and authorization are enforced on the server;
3. its errors, retries and observability are defined;
4. its effect on provenance, correction and data lifecycle is understood;
5. its interaction is accessible, and its text exists in Japanese and
   English;
6. automated tests pass and the applicable manual checks are recorded;
7. documentation, configuration, migrations and release notes are updated;
8. no P0 security, data-integrity or cross-tenant issue is open.

## Acceptance criteria

### The first pilot

The pilot is not judged by the number of screens or connectors. It is
accepted when:

1. an administrator can create a tenant, invite an operator and a CSM, and
   configure one validated source;
2. a provider event or a sample import is ingested, deduplicated,
   normalized and linked to an account, with its source reference
   available;
3. a CSM can view an account timeline and understand which evidence is
   present, missing, stale or uncertain;
4. a deterministic signal is generated by a versioned rule, with explicit
   evidence links;
5. a person can assess the signal, and review, edit or dismiss a
   recommendation;
6. an authorized user can confirm an action, and its result, or a clear
   failure or retry state, is recorded;
7. a second user in another role can review the account without gaining an
   unauthorized capability;
8. an operator can recover a failed or duplicated ingestion without
   duplicate domain records or repeated side effects;
9. the cross-tenant adversarial tests, the core accessibility tests and the
   migration and restore tests pass;
10. export, deletion, secret revocation and offboarding are documented and
    shown to work.

### Launch

These are gates, not aspirations.

**Product**

- A user can work with demonstration data without connecting a production
  system.
- A connector or a controlled import produces account-linked timeline
  records.
- Every timeline item shows its source, its event time, its receipt and
  processing context, and the state of its account association.
- The first signal has a precise definition, a version, a time window and
  evidence links.
- Missing or stale data is not presented as confirmed inactivity.
- A user can assess the signal and create a tracked recommendation and
  action.
- No consequential external action happens without a permission and an
  explicit confirmation.
- Signal history and action history are distinguishable and auditable.

**Security and privacy**

- Tenant identity comes from the authenticated membership, never from a
  request field alone.
- Cross-tenant read, write, export and delete tests pass for the database,
  object storage, queue jobs, caches, reports, audit screens and AI
  retrieval.
- No credential appears in source, logs or release archives.
- Connector scopes and data categories are disclosed.
- Data inventory, retention, export and deletion procedures are
  documented.
- APPI and cross-border data-flow questions have been reviewed by qualified
  people for the pilot arrangement.
- A security incident runbook exists and has been exercised.

**Reliability**

- Replayed events create no duplicate logical records.
- Cursor advancement cannot lose events after a recoverable failure.
- Retry exhaustion is visible and reaches a review or dead-letter process.
- A revoked or expired credential produces a visible, actionable connector
  state.
- Migrations work from a clean installation and from an existing fixture.
- Tenant-scoped backup and restore, or a documented equivalent, has been
  exercised.

**Accessibility and localization**

- The core workflow can be completed with a keyboard only.
- The main routes pass automated WCAG 2.2 AA checks.
- Focus, dialogs, target size, zoom, screen-reader use and chart
  alternatives have been reviewed manually.
- No status is communicated by colour alone.
- Japanese and English are correct for interface text, document language,
  dates and numbers.
- Essential navigation and forms work without client-side script.

**Operations**

- Logs, metrics and traces are available without exposing customer
  content.
- Connector freshness, queue backlog, failed jobs and database errors are
  monitored.
- Runbooks exist for release, rollback, credential rotation, provisioning
  and offboarding.
- A support contact path and an incident escalation path are defined.
- The release archive, changelog, checksum and deployed version are
  recorded.
