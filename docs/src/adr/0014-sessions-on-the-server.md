# ADR 0014: A session is a record on the server, found by a keyed digest of its token

**Status.** Accepted
**Date.** 2026-12-30
**Decides.** Architect. The project owner approved it on 2026-12-30 with
[RFC 002](https://github.com/nabbisen/bevaring/blob/main/rfcs/accepted/002-changing-state-safely.md),
because it changes the security boundary, and decided point 6.

## Context

[ADR 0007](0007-authentication-by-openid-connect.md) decided that a
session is a record on the server, and that it is built in milestone
0.2.0 with the first request that changes something. It left open how a
request finds its session, what the database holds, and what development
sign-in becomes.

In version 0.1.0 the cookie of development sign-in holds the key of the
run itself. Such a cookie cannot be ended, and a browser sends it to
every server on the same host.

## Decision

1. **A session is a row** of the control plane. It names a person, how
   they signed in, when it started and when it expires, and, once it is
   ended, when and why.
2. **The browser holds a session token**: 32 bytes from the random source
   of the runtime, in a cookie that is `HttpOnly` and `SameSite=Lax`.
   Nothing else holds it: no database, no log, no page.
3. **The database holds a digest of the token, computed with a key:**
   `HMAC-SHA-256(key: the session key, message: "bevaring.session.v1" ‖
   0x00 ‖ session token)`. A request is looked up by that digest. A copy
   of the database finds no session.
4. **In the local environment the session key is the key of the run.** A
   session therefore lives no longer than the run of the server that
   started it. A hosted environment gets a session key of its own, as a
   secret of the environment; real sign-in decides it.
5. **One statement decides who is asking**: a session with that digest
   that has not ended, has not expired at the instant of the request,
   and belongs to an active user. Anything else is nobody.
6. **A session has a fixed lifetime**, twelve hours from sign-in, held by
   the server. **A limit for the time a session is not used is built
   with real sign-in, in milestone 0.4.0**, by the project owner's
   decision of 2026-12-30.
7. **A session ends** when its person signs out, when the same browser
   signs in again, and when its lifetime passes. The first two are
   changes with an audit event
   ([ADR 0015](0015-a-change-and-its-audit-event-are-one-batch.md)).
   Ending a session by an administrator comes with the administration of
   a tenant.
8. **Development sign-in starts such a session, by a form.** The link
   that the tool prints opens a page that names the person and offers a
   button. The button posts the key. Nothing is changed by opening a
   link. The three conditions that do not concern the cookie are
   unchanged: the environment is `local`, development sign-in is
   configured, and the request was sent to a loopback host.
9. **The addresses that are answered without a session are a closed
   list**, kept in the
   [security design](../design/security.md): the page that offers to
   sign in and the form behind it, signing out, and the page that says
   that nobody is signed in. Every other address gives the one refusal
   of ADR 0007, point 7.

RFC 002 carries the detail: the columns, the cookie's name, each address
and each refusal.

## What this record supersedes

Of [ADR 0007](0007-authentication-by-openid-connect.md):

- **Where the limit for an unused session is built.** ADR 0007 said
  milestone 0.2.0. It is milestone 0.4.0 (point 6).
- **Point 5, from the unit of RFC 002 that builds sessions on.** Opening
  the link no longer exchanges the key for a cookie, and the fourth
  condition is no longer "the request presents the key, in that cookie"
  but "the request presents the token of a living session, which only
  the key could start" (points 2, 5 and 8).
- **Point 7, in its last sentence but one.** More than one address is
  answered before anybody is signed in (point 9).

Everything else of ADR 0007 stands. Until that unit is on `main`, the
product is as ADR 0007 describes it.

## Consequences

- A session can be ended, and an ended one opens nothing. The key leaves
  the browser's cookies.
- A request costs one more statement than in 0.1.0: the lookup of the
  session.
- A session that was left open in a browser stays usable for up to
  twelve hours, on that machine, until the limit of point 6 exists. No
  environment is hosted before then.
- Another local server that the browser visits still receives the
  cookie: a browser keeps cookies by host and not by port. It now
  receives a session token and not the key. The token ends with signing
  out, with the next sign-in, with the lifetime and with the run, and it
  cannot start a session. The rule that bounds this stays: a local
  database holds fictional data only.
- The Worker gains two cryptographic functions, SHA-256 and HMAC.
- When the server is started again, everybody signs in again.

## Alternatives considered

- **Keep the key in the cookie.** It cannot be ended, and the key goes
  to every server on the host.
- **A signed cookie that holds the session itself.** The server cannot
  end it.
- **A plain hash of the token as the digest.** A session would outlive
  the run that started it, and the promise of 0.1.0, that whoever has no
  key of this run is nobody, would be lost.
- **A link that starts the session when it is opened.** A request that
  reads would change something, and a program that follows links would
  start sessions.
- **A lifetime in the cookie.** The cookie would stay on disk when the
  browser closes. The cookie of 0.1.0 does not.
- **The limit for an unused session now.** Every request that reads
  would write when the session was last used. The rule that only a
  `POST` changes anything, and the rule of ADR 0015, would carry an
  exception from their first day.
- **Leave the older session alive when the browser signs in again.** A
  copied token would survive.
