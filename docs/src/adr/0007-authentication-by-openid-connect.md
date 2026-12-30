# ADR 0007: People sign in through OpenID Connect; Bevaring stores no credentials

**Status.** Accepted
**Date.** 2026-12-29
**Decides.** Architect. Which identity provider serves tenants that bring
none is the project owner's decision
([DEC-05](../requirements/open-decisions.md)).

## Context

Bevaring will hold customer evidence of several organizations. Its
sign-in must be at least as strong as the customers' own. Storing
passwords would make Bevaring responsible for hashing, reset flows,
breach handling and multi-factor authentication, none of which is the
product ([SEC-AUTH](../requirements/security.md)).

## Decision

**The design**

1. Bevaring is an **OpenID Connect relying party**. It uses the
   authorization code flow with PKCE, validates the identity token, and
   stores no password.
2. A person is identified by the pair **issuer and subject** of the
   identity provider, never by an e-mail address alone.
3. A **session** is a record on the server. The browser holds an opaque,
   random reference to it in a cookie that is `HttpOnly`, `Secure`,
   `SameSite=Lax`, host-only (`__Host-` prefix). A session has a fixed
   lifetime and an idle limit, and can be ended by the person and by an
   administrator.
4. Signing in proves who a person is. **What they may do comes only from
   an active membership** in a tenant ([Tenancy](../design/tenancy.md)).
   A person joins a tenant by invitation.

Sign-in through an identity provider and invitations (points 1, 2 and 4)
are built in milestone 0.4.0. The session of point 3 is built earlier, in
milestone 0.2.0, with the first request that changes something: the
record on the server, its lifetime and its idle limit, and how a person
ends it. Development sign-in then begins such a session. Milestone 0.4.0
adds the rest: the identity provider as the way a session begins; the
ending of a session by an administrator, which belongs to the workflow of
the organization administrator; and the cookie in its hosted form. A
local server speaks plain HTTP, and a cookie that is `Secure` and carries
the `__Host-` prefix cannot be relied on there.

**Until then: development sign-in, and nothing else**

5. In milestone 0.1.0 there is one way to be signed in, for development
   and demonstration on one's own machine. The tool that starts the local
   server makes a random **key** for that one run, and prints a link that
   carries it. Opening the link exchanges the key for a cookie. The
   Worker signs in the configured demonstration user when, and only when,
   **all** of these hold:

   1. the environment is `local`;
   2. development sign-in is configured, with a user and a key;
   3. the request was sent to a loopback host (`localhost`,
      `127.0.0.0/8`, `::1`); and
   4. the request presents the key, in that cookie.

   No condition alone grants anything.
6. A configuration that could sign somebody in by mistake is an error,
   and the Worker refuses every request: a development user or key in an
   environment other than `local`, one of the two without the other, or a
   key shorter than 32 characters.
7. A request without a signed-in person is refused with status **403**
   and a page that says that sign-in is required. The refusal is
   **identical for every address**, so that the request learns nothing,
   not even whether a page exists. The one address that is answered
   before anybody is signed in is the address of sign-in itself, and only
   to a request that presents the key. When real sign-in exists, the
   refusal becomes a redirect to it.

Status 401 is not used for point 7: HTTP requires a 401 response to carry
a challenge the client can answer, and there is none yet.

**Why a key, and not the host name alone.** The first design of point 5
had two conditions, the environment and the loopback host. A review
before the first publication showed that this is no control: a page of
any website can make the developer's browser send requests to a server
on the loopback address, and under the local runtime a request can name
the address and the host that the Worker is to see. Both were observed in
a run ([validation record](../design/validation.md), Run 3). A cookie is
what such a page cannot supply. The check of the host stays, as a guard
against publishing a local server under another name.

## Superseded in part

[ADR 0014](0014-sessions-on-the-server.md), of 2026-12-30, supersedes
three things of this record. Everything else stands.

- **Where the limit for an unused session is built**: with real sign-in,
  in milestone 0.4.0, and not in milestone 0.2.0 as the paragraph after
  point 4 says. The project owner decided it on 2026-12-30.
- **Point 5**, from the unit that builds sessions on: opening the link
  no longer exchanges the key for a cookie. It opens a page whose button
  starts a session.
- **Point 7**, in the sentence about the one address that is answered
  before anybody is signed in: there are several, a closed list.

Until that unit is on `main`, the product is as this record describes
it.

## Consequences

- No credential is stored, so none can leak from Bevaring.
- Bevaring depends on an identity provider being available.
- **No hosted environment can hold real data before milestone 0.4.0**,
  because there is no real sign-in before it. The roadmap says so.
- The key protects a developer against pages of other sites and against
  a site that points its own name at the loopback address: neither can
  present the cookie. It does not separate the servers, the programs or
  the users of one machine: a browser keeps cookies by host and not by
  port, and sends the cookie, and with it the key, to every local server
  it visits. The
  [security design](../design/security.md#the-local-development-server)
  states exactly what is protected and what is not.
- The cookie of development sign-in is not the session of point 3. It
  holds the key itself, exists in the local environment only, and is
  replaced, not extended, by the session of point 3 in milestone 0.2.0.
- **Requests that change something need an anti-forgery token before the
  first of them exists** (milestone 0.2.0). Until then the Worker accepts
  `GET` and `HEAD` only, so a request that carries the cookie without the
  developer's intent can read a page for the developer and change
  nothing.

## Alternatives considered

- **Passwords stored by Bevaring.** Rejected for the reasons in the
  context.
- **An access proxy of the platform in front of the application.** Useful
  to close a staging environment to the public. It cannot express tenant
  membership, and it would tie the identity of customers' users to one
  vendor. It may be used in addition, not instead.
- **Sign-in links by e-mail.** It needs outbound mail and makes the
  mailbox the only factor.

## Corrections

- **2026-12-29.** This record said that sessions on the server are built
  in milestone 0.4.0, together with sign-in through an identity provider.
  The roadmap had them in milestone 0.2.0, with the first request that
  changes something, and the project owner decided that order on this
  date ([DEC-18](../requirements/open-decisions.md)). The roadmap decides
  what is built when; the wording here was corrected in three places to
  agree with it. What is decided, points 1 to 7, is unchanged.
- **2026-12-30.** This record said that the key does not separate the
  programs of one machine. The audit before the first release showed
  what that means in full: another local server that the browser visits
  receives the key
  ([validation record](../design/validation.md#run-6--the-security-audit-before-the-first-release-2026-12-30)).
  The consequence was reworded to say so. What is decided is unchanged.
  How the tools start the local server, so that the key stays the only
  way in, is
  [ADR 0013](0013-local-server-through-the-runtimes-interface.md).
