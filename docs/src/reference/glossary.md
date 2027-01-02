# Glossary

One word means one thing in Bevaring: in the interface, in the
documentation and in the code. The Japanese column gives the word the
interface uses.

## The product

| Term | Japanese | Meaning |
|---|---|---|
| **Organization**, tenant | 組織 | One customer organization of Bevaring. The interface says "organization"; the design and the code say "tenant". Everything a tenant owns is separated from every other tenant. |
| **Account** | アカウント | A customer of the tenant: a company the tenant sells to and looks after. |
| **Source** | データ元 | Where evidence comes from: the demonstration data set, an import, later a connected system. |
| **Evidence** | 根拠 | What a source reported: tickets, touchpoints, usage observations. Evidence is what happened according to a source, not an interpretation. |
| **Touchpoint** | タッチポイント | One interaction with an account on its timeline: a ticket was opened or resolved, a meeting took place, usage was observed. |
| **Support ticket** | サポートチケット | The state of one support issue, as the source records it. |
| **Timeline** | タイムライン | The touchpoints of one account, newest first, grouped by day. |
| **Signal** | シグナル | What a rule derives from evidence: a time-bounded observation with its reasons and its evidence. A signal is not a verdict on the customer. |
| **Rule** | ルール | The versioned function that produces a signal. Its name and version are shown with the signal. |
| **Window** | 期間 | The period a rule compares, for example 14 days. It ends when the data it uses was last received, not at the moment a page is opened. |
| **Signal raised** | シグナルあり | The rule's conditions are met. |
| **No signal** | シグナルなし | The rule could be evaluated and its conditions are not met. |
| **Cannot be evaluated** | 評価できません | The rule lacks the data it needs. Nothing is claimed. This is not "no signal". |
| **Evidence horizon** | — | The instant a source last delivered data. Nothing can be said about the time after it. |
| **Stale** | データが古い可能性があります | The evidence horizon is older than the rule's freshness limit. The result shows the state at the horizon and carries a warning. |
| **Unlinked** | 紐付いていない | Evidence that is not associated with an account. It is kept, shown as unlinked, and counted for no account. |
| **Assessment** | — | A person's recorded judgment of a signal. From milestone 0.3.0. |
| **Recommendation** | — | A proposed response to an assessed signal, with its reasons. From milestone 0.3.0. |
| **Action** | — | Something a person has decided to do, with an owner. An action is created only by a person's confirmation. From milestone 0.3.0. |
| **Demonstration data** | デモ用データ | Generated, fictional data for showing and testing the product. |

## Access

| Term | Japanese | Meaning |
|---|---|---|
| **User** | — | A person's identity in Bevaring. One person may belong to several organizations. |
| **Membership** | — | What joins a user to a tenant. It carries the role and the account scope. All access to a tenant goes through an active membership. |
| **Role** | — | A named set of permissions: Customer Success Manager, Customer Success team manager, Integration operator, Organization administrator, Read-only member. |
| **Permission** | — | One thing a role allows, for example viewing accounts. Code asks for a permission, never for a role. |
| **Account scope** | — | Which accounts of a tenant a membership covers: all, or the assigned ones. |
| **Principal** | — | In the code: who is asking, with their memberships. |
| **Tenant scope** | — | In the code: the proof that a principal may act in one tenant. No tenant data can be read without it. |
| **Directory**, control plane | — | The records that say who may enter which tenant: tenants, users, memberships. |
| **Data plane** | — | The records that belong to a tenant. |
| **Cell** | — | One database that holds the data plane of a group of tenants. Designed, not built. |
| **Development sign-in** | — | The only way to be signed in before milestone 0.4.0. It works on a developer's own machine only, for the browser that opened the sign-in link of the running server. |
| **Sign-in link** | — | The link the local server prints when it starts. It carries a key that is made for that one run, and opens the page whose button signs the browser in. |
| **Session** | — | One sign-in of one person, kept on the server. It ends when it is ended or when its lifetime has passed. |
| **Session token** | — | The 256 random bits that name a session to the server. The cookie of the browser holds them, and nothing else does. |
| **Token digest** | — | An HMAC-SHA-256 of a session token under the key of the run: what the database holds instead of the token. |

## The project

| Term | Meaning |
|---|---|
| **Milestone** | A step of the roadmap with exit criteria. Before 1.0, a milestone is a minor version, and 0.10.0 follows 0.9.0. Version 1.0.0 follows no number: the project owner decides it. |
| **RFC** | The design of one piece of work, detailed enough to review and build. |
| **Handoff** | One unit of work of an accepted RFC, written for the developer who builds it. |
| **Decision record**, ADR | One decision that constrains many later changes, with its reasons. |
| **Gate** | An automatic check a change must pass. |
| **Requirement identifier** | The stable name of a requirement, for example `SEC-TEN-09`. |
| **NRR**, net revenue retention | The revenue kept from existing customers over a period, including expansion and after contraction and churn. Improving it is the business goal of Bevaring's customers. Bevaring does not promise it. |
| **GRR**, gross revenue retention | The revenue kept from existing customers over a period, without expansion. |
