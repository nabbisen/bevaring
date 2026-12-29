# Security and privacy requirements

Security is designed around confidentiality, integrity, availability,
tenant separation, accountability and recovery.

The verifiable baselines are the OWASP Application Security Verification
Standard 5.0, the OWASP Top 10 and API Security Top 10 (broken object-level
authorization in particular), the OWASP Multi-Tenant Security Cheat Sheet,
RFC 9700 for OAuth 2.0, the NIST Secure Software Development Framework
(SP 800-218), and the NIST AI Risk Management Framework where AI is
involved.

The design that meets these requirements is in
[Security and privacy](../design/security.md).

## Authentication

| ID | Priority | Requirement |
|---|---:|---|
| SEC-AUTH-01 | P0 | Every non-public request shall be authenticated. Public routes (sign-in, invitation acceptance, verified provider webhooks) are listed explicitly. |
| SEC-AUTH-02 | P0 | Authentication shall use a well-maintained identity provider or a carefully reviewed standard implementation. The system is compatible with OpenID Connect; SAML federation may be added on customer demand. A proprietary password or identity platform is not built. |
| SEC-AUTH-03 | P0 | A browser session shall use secure cookie attributes (`Secure`, `HttpOnly`, a suitable `SameSite`), rotation, expiry, server-side invalidation on sign-out and revocation, and protection against cross-site request forgery for every state-changing request. |
| SEC-AUTH-04 | P0 | An OpenID Connect flow shall validate issuer, audience, signature, state, nonce, redirect URI, expiry and the relevant claims. An OAuth authorization requests the minimum scopes and supports revocation. |
| SEC-AUTH-05 | P1 | Passkeys or another phishing-resistant method, password-manager use, and single sign-on shall be supported where feasible. A multi-factor policy is available for privileged roles. |

## Authorization

The policy is: deny by default; grant explicitly; least privilege;
separation of duties; check again at execution time. Authorization is
checked on the server for every request, data access, export, background
job and external side effect. It combines roles with account and team
scope.

| Capability | CSM | CS Manager | Integration Operator | Tenant Admin | Read Only |
|---|---|---|---|---|---|
| View account data | Assigned or shared | Authorized scope | Minimum for diagnostics | Not implied; separate grant | Explicit read scope |
| View touchpoint evidence | Assigned or shared | Authorized scope | Redacted diagnostic view | Not implied | Explicit read scope |
| Add notes and assessments | Yes, in scope | Yes, in scope | Operational notes only | No by default | No |
| Create and edit recommendations | In scope | In scope | No | No by default | No |
| Confirm customer actions | Permitted low-risk actions | By tenant approval policy | No | No by default | No |
| Manage account assignment | No by default | Yes, in scope | No | Optional policy | No |
| Configure integrations | No | Optional view | Yes, approved connectors | Grants tenant-level approval | No |
| Invite users, assign roles | No | No by default | No | Yes, membership only | No |
| Change retention and settings | No | No by default | No | Yes, audited | No |
| View audit events | Relevant business events | Relevant team events | Integration events | Tenant audit view | No, unless granted |
| Export customer data | Explicit scoped grant | Explicit scoped grant | Operational, if approved | Separate permission and confirmation | No by default |

The matrix is the starting point. The exact permissions per role are a
tenant policy ([DEC-06](./open-decisions.md)).

| ID | Priority | Requirement |
|---|---:|---|
| SEC-AUTHZ-01 | P0 | The tenant context shall be derived from a verified, authenticated membership and from server-side routing state. A tenant identifier supplied by a browser, a webhook or a job payload is a selector only; it never proves authorization. |
| SEC-AUTHZ-02 | P0 | Every repository query and mutation shall be scoped to the trusted tenant context. Tenant-aware foreign keys or equivalent constraints prevent accidental cross-tenant joins. |
| SEC-AUTHZ-03 | P0 | Authorization shall be evaluated again for asynchronous jobs and outbound actions. A queued message does not preserve a permission that has since been revoked. |
| SEC-AUTHZ-04 | P0 | Caches, object storage, queue messages, search indexes, exports, logs and signed URLs shall all include and enforce tenant scope. An object key prefix alone is not sufficient. |
| SEC-AUTHZ-05 | P1 | High-risk actions (identity merge and unmerge, role changes, data export, external communication, bulk deletion, credential changes) shall require stronger confirmation or approval according to tenant policy. |
| SEC-AUTHZ-06 | P1 | Exceptional support access shall be time-bound and reason-recorded. It generates an audit event, notifies tenant contacts where agreed, and expires automatically. |

## Tenant isolation

Tenant isolation is a P0 invariant, independent of the storage topology.

| ID | Priority | Requirement |
|---|---:|---|
| SEC-TEN-01 | P0 | Tenant scope shall be enforced on routes, page data loading and form handling. |
| SEC-TEN-02 | P0 | Tenant scope shall be enforced in database queries, joins, foreign keys and migration scripts. In shared storage, the tenant identifier is part of unique keys, foreign keys and the relevant indexes. |
| SEC-TEN-03 | P0 | Tenant scope shall be enforced on object reads, writes, listings, signed URLs and deletions. |
| SEC-TEN-04 | P0 | Tenant scope shall be enforced on queue messages, retries, dead-letter access, scheduled tasks and replays. A background job re-establishes its tenant context from trusted metadata. |
| SEC-TEN-05 | P0 | Tenant scope shall be enforced on cache keys, search indexes, metric labels and exported files. |
| SEC-TEN-06 | P0 | Tenant scope shall be enforced on integration credentials, external identifiers, OAuth callbacks and webhook verification. A webhook's tenant is derived from the registered connection, not from the payload. |
| SEC-TEN-07 | P0 | Tenant scope shall be enforced on AI retrieval context, prompts, embeddings, summaries and provider requests. |
| SEC-TEN-08 | P0 | Tenant scope shall be enforced on audit events, support tools, logs and internal operations. |
| SEC-TEN-09 | P0 | Every tenant-scoped entity shall have adversarial tests: a user of tenant A cannot read, change, infer, export or delete tenant B's data by changing path identifiers, query parameters, request bodies, external identifiers, object keys, cache keys, pagination cursors or job metadata. Any cross-tenant access blocks a release. |

## Network and integration

| ID | Priority | Requirement |
|---|---:|---|
| SEC-NET-01 | P0 | All browser and provider traffic shall use TLS. Database and object storage are reached through bindings or authenticated server-side interfaces, never directly from the public network. |
| SEC-NET-02 | P0 | Public routes shall have rate limits, request-size limits, content-type validation and abuse controls. Webhook endpoints are separated from browser session routes where practical. |
| SEC-NET-03 | P0 | A provider webhook shall be verified with the provider's documented signature and secret, with timestamp, nonce or event-identifier checks against replay where the provider supports them. |
| SEC-NET-04 | P0 | Outbound requests shall go only to expected provider endpoints or validated allowlists. No user-controlled URL may create a server-side request forgery path. |
| SEC-NET-05 | P0 | Outbound calls shall have bounded timeouts, retries with backoff and jitter, rate-limit handling and backpressure. A failing provider shall not exhaust the capacity of the service. |
| SEC-NET-06 | P0 | Provider access tokens and other secrets shall never appear in logs, query strings, client-visible data or plain configuration values. They are kept in the platform's secret facility. |
| SEC-NET-07 | P0 | All provider data shall be treated as untrusted input: text, file names, URLs, HTML, Markdown and attachment metadata. |
| SEC-NET-08 | P0 | Configuration shall be typed, validated at start or deployment, and separated by environment. Deployment fails safely when a required secret, binding, database identifier or migration is missing. A local profile shall never connect to production. |

## Audit

| ID | Priority | Requirement |
|---|---:|---|
| SEC-AUD-01 | P0 | Security-relevant and business-relevant operations shall produce audit events: tenant, actor or service identity, event type, target reference, time, outcome, reason where required, correlation identifier, source integration, and safe before-and-after metadata. |
| SEC-AUD-02 | P0 | An audit event shall not contain passwords, access tokens or unnecessary customer content. |
| SEC-AUD-03 | P0 | The audit record shall be append-oriented: the application has no path that changes or removes an audit event outside the retention process. It is never the source of truth for mutable business state. |
| SEC-AUD-04 | P1 | The audit record shall be tamper-evident (for example by hash chaining or periodic external checkpoints). The product does not call a database table "immutable" unless a control enforces that property. |
| SEC-AUD-05 | P1 | An incident response runbook shall cover detection, containment, credential revocation, tenant isolation, evidence preservation, the notification decision, recovery and review. It is rehearsed before a production launch. |

## Privacy

Bevaring processes customer communication, contact details, support
content and usage records, which may be personal information. The Japanese
Act on the Protection of Personal Information (APPI) does not require that
all data be stored in Japan, but provision to foreign third parties, the
relationship between controller and processor, security measures, and
knowledge of foreign legal systems need a careful assessment for each
arrangement. This section states system requirements. It is not a legal
determination.

| ID | Priority | Requirement |
|---|---:|---|
| SEC-PRIV-01 | P0 | A data-flow and subprocessor inventory shall show which data goes to the hosting platform and to every external provider, for what purpose, and under what contract. |
| SEC-PRIV-02 | P0 | The product shall not claim storage or processing in Japan only while it runs on infrastructure whose location controls do not offer Japan as a jurisdiction. |
| SEC-PRIV-03 | P0 | Personal data shall be minimized. References and structured summaries are preferred over whole message bodies when the full content is not needed. |
| SEC-PRIV-04 | P0 | Customer content shall not be used for cross-tenant model training, product analytics or benchmarking without a separate purpose, contractual authority, and opt-in controls. |
| SEC-PRIV-05 | P0 | Data shall be encrypted in transit and protected at rest by the platform. Customer-managed keys are evaluated when a contract or a risk assessment requires them. Encryption is never presented as a substitute for authorization or residency. |
| SEC-PRIV-06 | P1 | For each target customer, data categories, purpose, legal basis, cross-border handling, retention, data-subject rights and breach response shall be assessed with qualified counsel before production data is processed. |
| SEC-PRIV-07 | P1 | Customer-facing terms shall state subprocessors, data location, deletion commitments, incident notification and support access. |

## AI governance

AI features are introduced only after the evidence model and the human
review workflow work reliably. The first releases use deterministic rules
and templates.

| ID | Priority | Requirement |
|---|---:|---|
| SEC-AI-01 | P0 | No workflow shall depend on AI. Every tenant can disable AI features and fall back to deterministic workflows. |
| SEC-AI-02 | P1 | Ingested text shall be treated as untrusted input that may contain instructions. A model has no tool that executes an action, changes a role, or retrieves a record outside the caller's permission. |
| SEC-AI-03 | P1 | Retrieval for a model shall apply the same tenant and user permissions as an ordinary query. |
| SEC-AI-04 | P1 | Personal data shall be minimized and redacted before it is sent to a third-party model. Provider, model and version, purpose and retention settings are recorded. |
| SEC-AI-05 | P1 | Model output shall be constrained to a typed schema and validated before it is rendered or used. Generated SQL, URLs, code and tool calls are not executed. |
| SEC-AI-06 | P1 | A person shall review and confirm every customer-impacting recommendation and external action, with the evidence, the limitations and a clear way to edit or dismiss. |
| SEC-AI-07 | P1 | False positives and negatives, drift, bias, hallucination, resistance to prompt injection and reviewer overrides shall be evaluated before the scope of AI is extended. |
