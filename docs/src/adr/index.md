# Architecture decision records

An architecture decision record (ADR) keeps one decision that constrains
many later changes, together with its reasons. A reader who asks "why is it
built this way?" finds the answer here, and finds what was considered and
not chosen.

How records are written and changed is itself a decision:
[ADR 0001](0001-record-architecture-decisions.md).

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-record-architecture-decisions.md) | Record architecture decisions | Accepted |
| [0002](0002-architect-builds-the-foundation.md) | The architect builds the foundation; the development team builds everything after it | Accepted |
| [0003](0003-platform-and-stack-baseline.md) | Platform and stack baseline: Rust on Cloudflare Workers, with pinned versions | Accepted |
| [0004](0004-server-rendered-html.md) | Pages are HTML rendered on the server, without client-side script | Accepted |
| [0005](0005-typed-message-catalogue.md) | Japanese and English texts live in a typed message catalogue | Accepted |
| [0006](0006-tenant-data-placement.md) | Tenant data is placed in one shared database with structural tenant keys | Accepted |
| [0007](0007-authentication-by-openid-connect.md) | People sign in through OpenID Connect; Bevaring stores no credentials | Accepted; superseded in part by 0014 |
| [0008](0008-separate-records-for-the-evidence-chain.md) | Evidence, signal, assessment, recommendation and action are separate records | Accepted |
| [0009](0009-workspace-layout.md) | Six crates with one direction of dependency | Accepted |
| [0010](0010-versioning-and-releases.md) | Versions, releases and the schedule without a calendar | Accepted |
| [0011](0011-identifiers-and-time.md) | Identifiers are UUIDs of version 7; time is an instant in UTC | Accepted |
| [0012](0012-quality-gates-as-code.md) | The quality gates are code, and the same code runs everywhere | Accepted; superseded in part by 0016 |
| [0013](0013-local-server-through-the-runtimes-interface.md) | The tools start the local server through the runtime's interface for programs | Accepted |
| [0014](0014-sessions-on-the-server.md) | A session is a record on the server, found by a keyed digest of its token | Accepted |
| [0015](0015-a-change-and-its-audit-event-are-one-batch.md) | A change and its audit event are one atomic batch, the event first | Accepted |
| [0016](0016-which-gates-run-where.md) | Before a push, the gates a change touches; continuous integration runs all of them | Accepted |

## Who decides

A technical decision is the architect's. It is recorded here and reported
to the project owner. Where a decision leaves a risk that only the owner
can accept, the record says so, and the
[register of open decisions](../requirements/open-decisions.md) carries it.
