# RFC 002 — Changing state safely

**Status.** Accepted.
**Tracks.** Milestone 0.2.0 of the [roadmap](../../ROADMAP.md), scope
item 1. Exit criterion 7, as far as milestone 0.2.0 builds it:
the limit for the time a session is not used comes with real sign-in, in
milestone 0.4.0, by [the owner's decision](#open-questions). Exit
criterion 4 for the control plane. The ground for
exit criterion 5 and criterion 8, which the first change of a
tenant's records completes. The first half of criterion 10.
Requirements SEC-AUTH-01; SEC-AUTH-03 in the part a local server can
meet; SEC-NET-02 for the size and the kind of a request; SEC-AUD-01 to
SEC-AUD-03 for changes.
**Touches.** `bevaring-core` (the identifier of a session, the audit
event), `bevaring-backend` (the port and the use cases of sessions),
`bevaring-platform-cloudflare` (statements that change, the store, the
rules of the catalogue), `bevaring-gateway` (the pipeline for `POST`,
sessions, the anti-forgery token), `bevaring-ui` and `bevaring-i18n`
(two pages, the form in the header, the refusals, the notice of the
environment), migration `0002`, `tools/seed.py`, the end-to-end gate, the
design pages for architecture, security, tenancy, the interface, testing
and the domain model, ADR 0007, and two new decision records.
**Approval.** This RFC changes the security boundary, and so needed the
project owner's approval: it brings the first requests that change
something, sessions, a new cookie and the audit record. **The project
owner approved it on 2026-12-30**, and decided with it that the limit
for the time a session is not used is built with real sign-in, in
milestone 0.4.0. Design: the architect, after the draft was read by an
automated reader that did not write it
([validation record](../../docs/src/design/validation.md), Run 7). The
decisions are recorded as
[ADR 0014](../../docs/src/adr/0014-sessions-on-the-server.md) and
[ADR 0015](../../docs/src/adr/0015-a-change-and-its-audit-event-are-one-batch.md).

## Summary

From this RFC on, a person can change something in Bevaring, and the way
every later change is made is fixed: a form that posts, checked in one
order, and applied in one atomic batch that also writes its audit event.
Sign-in becomes a session on the server, which the person can end. The
first two changes are signing in and signing out.

## Motivation

Version 0.1.0 reads and changes nothing. Every other part of milestone
0.2.0 changes something: an import stores a file and records, a person
links evidence to an account. Each of them needs the same four answers,
and the answers must not be invented four times:

1. Who may send a request that changes something
   ([SEC-AUTH-01](../../docs/src/requirements/security.md)).
2. How a request that another site forged is refused, and how a session
   ends (SEC-AUTH-03).
3. How a change and the record of who made it stay together, so that
   neither exists without the other (SEC-AUD-01 to SEC-AUD-03).
4. What a person is told when a change is refused, so that nobody has to
   guess whether it happened.

There is a second reason. The sign-in cookie of 0.1.0 holds the key of
the run itself. It cannot be ended, and a browser sends it to every
server on the same host. A session can be ended, and the key leaves the
browser's cookies.

## Scope

1. **The notice of the environment** on every page (exit
   criterion 10).
2. **A change and its audit event as one batch**, with the audit record
   of the control plane as its first use.
3. **Sessions on the server**, begun by development sign-in and ended by
   signing out, by signing in again, or by their lifetime.
4. **The pipeline for a request that changes something**: the checks, in
   one order, each with its refusal.
5. **The defence against forged requests**: two controls.
6. **The form pattern**: check, change, record, redirect.

It is delivered in four units, each a handoff of its own, in
`rfcs/handoffs/002-changing-state-safely/`. A handoff is written when
the units it depends on are on `main`. The trunk passes every gate after
each.

| Unit | Delivers | Can be shown |
|---|---|---|
| U1 | The notice of the environment on every page | Every page, also every refusal, carries it, in both languages |
| U2 | Migration `0002`: sessions, the audit record of the control plane, their vocabularies and the triggers. The statements of the changes; the batch that binds a change to its event; the store that applies it; the rules of the catalogue for statements that change. `tools/seed.py` knows the new tables | Contract tests on SQLite with the same migration files. No address changes yet, so nothing runs in the local runtime |
| U3 | The pipeline for `POST` up to check 4; the reader of a form; sessions and their cookie; the two addresses of sign-in and the page between them; the end-to-end gate signs in the new way | Open the link, confirm, be signed in by a session. The key is in no cookie. The batch is seen to work in the local runtime, through the gate |
| U4 | The anti-forgery token; signing out; the page "You are signed out"; the pages of every refusal that a request of this RFC can be given; the documents of all units read once more against what was built | Sign out. The cookie of the ended session opens nothing. A forged request is refused. Every refusal says what it must |

The store of U2 applies a batch on SQLite, in the contract tests. The
binder for D1 learns to run one in U3, where a request reaches it and
the end-to-end gate runs it: code for the platform that no test can run
is not written. (Added on 2026-12-30, with the handoff of U2.)

U1 depends on nothing and comes first, so that every page that follows is
born with the notice. Between U3 and U4 a session cannot be ended by its
person; no release lies between them.

## Non-scope

- **A change of a tenant's records**, and with it the audit record of the
  data plane. The first RFC that changes such a record builds both, by
  the rules of this RFC ("What the next RFCs inherit"). Nothing is built
  here that has no user.
- **A form whose fields a person fills in.** Its pattern is stated here
  and built with the first such form.
- **Real sign-in**, the form of the cookie in a hosted environment with
  `Secure` and the `__Host-` prefix, ending every session of a person,
  and a list of a person's sessions: milestone 0.4.0.
- **A page that shows audit events.** Tests read them. A page comes with
  the administration of a tenant.
- **An audit event for an attempt that was refused.** A refused request
  is in the log. Whether a failed sign-in becomes an event is decided
  with real sign-in, where it means something.
- **Evidence of tampering** with the audit record (SEC-AUD-04), and the
  removal of old sessions and events: with the retention rules, before
  the pilot.
- **Rate limits** (the rest of SEC-NET-02): with the first hosted
  environment.
- **Files in a request**: the RFC of the import.
- **A rule for requests that read**, by where they come from: a subject
  for the security review before the pilot.

## Design

### What a person sees

**The notice.** Every page begins with one line, before everything else:

> **Demonstration environment.** Sign-in here is for demonstration and
> does not protect data like a real service. Do not enter real customer
> data.
>
> **デモ用の環境です。** ここでのサインインはデモ用であり、実際のサービスのよう
> にはデータを保護しません。実際の顧客データを入力しないでください。

**Signing in.** The tool that starts the local server prints a link, as
it does today. The link opens a page and no longer signs anybody in by
itself:

> **Sign in to this demonstration**
> You will be signed in as *Mika Sato*.
> \[Sign in\]

The button posts a form. The answer sends the browser to the start page,
signed in. A link that carries no key or a wrong one is refused as it is
today, for a browser that is not signed in. A person who is signed in is
told that there is no such page. (The second sentence was added on
2027-01-01, by the owner's decision: see the table of addresses under
[Sessions](#sessions).)

**Being signed in.** Every page names the person, as today, and has a
button "Sign out" next to the name.

**Signing out.** The button posts a form. The answer sends the browser to
a page that says so:

> **You are signed out**
> To sign in again, open the sign-in link that the development server
> printed when it started. The link works until that server stops.

(Until 2027-01-01 the text named "the tool" and not "the development
server". The page "Sign-in required" calls the same link by the second
name, and the owner decided that both pages use it.)

The page states a fact and not an event, because anybody who is not
signed in can open it. Its last sentence is there because the link stays
in the history of the browser.

**When a change is refused.** The page says what was wrong in general
terms, and then one of two sentences, never neither:

- ***Nothing was changed.*** — when that is known.
- ***We could not confirm whether this was done.*** *Open the page again
  to see its state before you repeat it.* — when the database failed
  while the change was being applied.

The first sentence is a promise the tests hold. The second exists because
the first would otherwise be a guess: see
[the outcome](#a-change-and-its-audit-event).

### The facts this design rests on

Each is a claim of the
[validation record](../../docs/src/design/validation.md), Run 7, unless
another place is named.

| Fact | Known by |
|---|---|
| A batch is atomic: when one statement fails, none has changed anything | Claims 8 and 77 |
| The runtime has a random source and a clock | Claim 12 |
| The local database accepts a migration that creates triggers, and a trigger refuses `UPDATE` and `DELETE` | Claim 75 |
| A batch returns one result for each statement, with the rows of the last. An event that is inserted under the condition of its change exists exactly when the change happened: for a record that can change, for the same request again, for a record already changed, for one that does not exist | Claim 76 |
| `INSERT OR REPLACE` replaces a row **in spite of** a trigger that refuses `DELETE`. A trigger before `INSERT` that refuses an identifier which exists closes that | Claim 78 |
| The local runtime hands the Worker the fields `Sec-Fetch-Site`, `Origin`, `Content-Type` and `Content-Length` as they were sent. A body sent in chunks arrives without a stated length | Claim 79 |
| A form of our own pages posts with `Origin: null`, because the pages say `Referrer-Policy: no-referrer`. It posts with `Sec-Fetch-Site: same-origin` | Claim 80, two browser engines |
| A page of another server on the same host, on another port, posts here **with** a `SameSite=Lax` cookie of this server, and with `Sec-Fetch-Site: same-site`. A page of another site posts without the cookie, and with `cross-site` | Claim 81, two browser engines |
| The Rust interface to the database returns what the runtime's own interface returned in claim 76, and a batch that fails through it leaves nothing | Claims 97 and 98, Run 11. (Assumed until unit U3 showed it, on 2027-01-01) |
| The module stays within its size budget with SHA-256 and HMAC in it: 206,258 of 1,000,000 bytes, compressed | Claim 99, Run 11. (Assumed until unit U3 measured it, on 2027-01-01) |
| **Not known.** That a hosted database behaves like the local one in each of these. That a third browser engine, WebKit, sends what the two engines sent | Not validated. Nothing of 0.2.0 is hosted |

### The words

Three things are called "token" or "reference" in everyday speech. This
RFC, the code and the pages use one name for each, in full:

| Name | Is |
|---|---|
| **Session token** | The secret that proves a session. In the cookie only |
| **Token digest** | What the database holds in place of the session token. Column `token_digest` |
| **Anti-forgery token** | The hidden field of a form |
| **Reference** | As in 0.1.0, and only that: the identifier of one request, which an error page shows and the log carries |

### A change and its audit event

A change is one batch of statements, in this order:

1. **The event.** One `INSERT … SELECT` into the audit record. Its
   `WHERE` is the condition under which the change may happen. It
   inserts one row or none.
2. **The change.** Each statement changes rows only `WHERE EXISTS` the
   event of this batch. It has no other condition than the key of its
   rows.
3. **The outcome.** One `SELECT` with one column, `applied`: whether the
   event exists.

The batch is atomic. So the database is in one of two states afterwards
and in no third: the event with everything it records, or nothing.

**What the Worker knows afterwards is three things, not two:**

| The batch | The Worker knows | The person is told |
|---|---|---|
| Returns `applied = 1` | The change and its event exist | The page that shows the result |
| Returns `applied = 0` | Nothing was changed | What the action says for a record that is no longer as the form saw it; and *Nothing was changed* |
| Fails, or its answer cannot be read | **Nothing.** A batch that failed has changed nothing; an answer that was lost may belong to a batch that did | *We could not confirm whether this was done* |

| Could go wrong | What excludes it | The test |
|---|---|---|
| A change without its event | The statement cannot change a row unless the event exists | Each changing statement is run alone: nothing changes |
| An event without its change | The event's condition implies that every statement after it changes what it should | For generated states: after the batch, the event exists exactly when the state changed as specified |
| A statement that changes something outside a batch | A statement that changes cannot become a query. The store runs it only as part of a change, and a change is built only from an event | The types; a test that reads the catalogue |
| A changed, removed or replaced event | No statement names the audit record in an `UPDATE`, a `DELETE` or a `REPLACE`, or resolves a conflict on it. Three triggers refuse all three | A test that reads the catalogue; a test that tries each |
| "Nothing was changed" on a page after a change | The sentence is chosen from the outcome, and an outcome that is not known has its own sentence | A store that applies the change and then fails: the page must not say it |

Signing out, as the example:

```sql
-- 1. the event, if the session lives
INSERT INTO directory_audit_event (event_id, occurred_at, event_type, actor_user_id, target_id, request_reference, detail)
SELECT ?3, ?2, 'session.ended', s.user_id, s.session_id, ?4, '{"reason":"signed_out"}'
FROM session AS s
WHERE s.token_digest = ?1 AND s.ended_at IS NULL AND s.expires_at > ?2;

-- 2. the change, if the event exists
UPDATE session SET ended_at = ?2, end_reason = 'signed_out'
WHERE token_digest = ?1
  AND EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3);

-- 3. the outcome
SELECT EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3) AS applied;
```

The handoff of unit U2 gives the statements as they are built. They
differ from the example in two places. (Added on 2026-12-30, with that
handoff.)

- The detail is made by `json_object('reason', 'signed_out')` and not
  written as a text, so that no statement holds a text with quotes
  inside it, which the reader of the catalogue would have to learn.
- **Every event is preceded by a statement that fails the whole batch
  when an event with its identifier exists already.** Without it the
  guard of the example is satisfied by an event of an earlier request
  that had the same identifier, and a batch changes a row with no event
  of its own; an independent reading of the design did so. This is a
  correction of
  [ADR 0015](../../docs/src/adr/0015-a-change-and-its-audit-event-are-one-batch.md),
  which the owner confirmed on 2026-12-30. A fifth kind of statement
  joins the four of the rules below: *new*.

**The audit record of the control plane**, `directory_audit_event`:

| Column | Holds |
|---|---|
| `event_id` | A UUID of version 7 |
| `occurred_at` | The instant of the request |
| `event_type` | `session.started` or `session.ended`. A reference to the table of event types |
| `actor_user_id` | Who did it |
| `target_id` | What it was done to. The event type says what kind of thing that is: here a session |
| `request_reference` | The reference of the request, which its log entry carries too |
| `detail` | A JSON object of safe facts: the method of sign-in, the reason of an end. Never a session token, a key or content |

- **No column of the audit record is a foreign key**, except the event
  type. An event outlives the person and the thing it names.
- **Vocabularies are tables**, as in migration `0001`: the event types,
  the methods of sign-in, the reasons of an end. A new value is a new row
  in a new migration. A `CHECK` would need the table to be built again
  for every new value, and a released migration is never edited.
- **Three triggers**: before `UPDATE`, before `DELETE`, and before an
  `INSERT` whose identifier exists.
- An event exists only for a change that happened. That is why it has no
  column for an outcome.

**What "cannot" means.** No path of the application writes a change
without its event or alters an event. A person with the database's own
console can do both; the triggers stop a mistake and not that person.
The record is not evidence against tampering yet (SEC-AUD-04).

**The rules of the catalogue grow; none is loosened.** The tests that
read the statement catalogue hold every reading statement to its form
today. Statements that change get rules of their own:

- A statement is of one kind: *reading*, *event*, *change* or *outcome*.
  Only a reading statement can be run as a query.
- An *event* is one `INSERT … SELECT` into an audit record. A *change*
  holds `EXISTS (SELECT 1 FROM` that audit record `WHERE event_id =`. An
  *outcome* is exactly the statement above.
- A reading statement of the directory is keyed by the user, as today, or
  by a token digest. These are the two keys, and each statement names
  its own.
- No statement contains `REPLACE` or `ON CONFLICT` for an audit record.

### What the next RFCs inherit

The first change of a tenant's records adds the audit record of the data
plane. These rules are decided here, so that it is not designed twice:

1. **The invariant holds for every change**: one atomic batch, the event
   first, and no statement that changes unless the event exists.
2. **The form of three statements is for a change of a few known records
   by one person.** A change that does not fit it, an import above all,
   states its own form under the same invariant in its own RFC: how
   records that exist already are met, what the event can know before
   the rows are written, and what happens when the change does not fit
   one batch.
3. The table is a table of the data plane: its key starts with the
   tenant, and it references no table of the directory.
4. A change of the data plane is built from a `TenantScope` and an event.
   Parameter `?1` is the tenant, as for every statement of the plane.
   The event and every statement of the change are restricted by it.
5. The proof with two tenants covers changes: a change for one tenant
   leaves every row of the other as it was.
6. A change that needs a permission asks the scope for it before the
   batch is built, as reading does. Exit criterion 8 is shown there.
   **Membership and permission are read before the batch, and the batch
   does not read them again**: a statement of the data plane may not
   name the directory. A membership that is taken away while a request
   is under way stops the next request and not that one.

### Sessions

A session is a row of the control plane, in the table `session`.

| Column | Holds |
|---|---|
| `session_id` | The identifier, a UUID of version 7. Audit events name a session by it |
| `token_digest` | What a request is looked up by. Unique |
| `user_id` | The person. A foreign key |
| `sign_in_method` | `development`. Real sign-in adds its own |
| `started_at`, `expires_at` | The lifetime. It is fixed when the session starts |
| `ended_at`, `end_reason` | Both empty until the session is ended; then both set. The reasons are `signed_out` and `replaced` |

A session whose lifetime has passed is not marked. It is over because of
the time, and its two columns stay empty.

**The session token** is 32 bytes from the random source of the runtime.
The browser holds it in a cookie, as 64 hexadecimal digits, and nothing
else holds it. The database holds the **token digest**, as 64
hexadecimal digits:

```text
token digest = HMAC-SHA-256(key:     the session key,
                            message: "bevaring.session.v1" ‖ 0x00 ‖ session token)
```

In the local environment the session key is the key of the run, as the
bytes of its text. Two things follow, and both are wanted:

- A copy of the database finds no session. It holds digests, and a
  digest does not lead back to a session token.
- **A session lives no longer than the run that started it.** The next
  run has another key and computes another digest for the same token.
  This keeps what 0.1.0 promised: whoever has no key of this run is
  nobody.

A hosted environment will have a session key of its own, as a secret of
the environment. Real sign-in decides it.

**The lifetime** is twelve hours from sign-in: a working day without
signing in twice, and an end by the next morning for a session that was
forgotten. The server holds the lifetime; the cookie does not state one.

**The cookie.** `bevaring_session_{port}`, or `bevaring_session` when the
address names no port: the rule of the cookie it replaces, for the same
reason. `Path=/; HttpOnly; SameSite=Lax`, and no lifetime of its own, so
that it ends with the browser session as the cookie of 0.1.0 does. It is
not `Secure`, because the local server speaks plain HTTP on a loopback
address, as today. Signing out removes it. The cookie `bevaring_dev_key`
of 0.1.0 is no longer set and no longer read.

**Who is asking.** For every request, reading or changing:

1. The cookie of this port holds 64 hexadecimal digits.
2. The three conditions of development sign-in hold, unchanged: the
   environment is `local`, development sign-in is configured, the request
   was sent to a loopback host.
3. One statement of the directory finds the session by its token digest:
   not ended, not expired at this instant, and of an **active** user.
4. The memberships of the person are read, as today.

Anything else is nobody. Making a user inactive ends what their sessions
can do at the next request, without a statement that names sessions.

**The addresses answered without a session.** The list is complete. The
conditions of point 2 hold for each of them as for every address; where
they do not, the answer is the refusal that every address gives.

| Address | The request | Answer |
|---|---|---|
| `GET /auth/development?key=…` | No key, or not the key of the run | As every address. Nobody is signed in: 403 "Sign-in required". Somebody is: 404 "Not found" |
| | The key; the development user is not an active user | 403 with the explanation that 0.1.0 gives for it. No button |
| | The key; the directory cannot answer | 503 |
| | The key; an active user | The page that offers to sign in, naming the person. Also for a browser that is signed in already |
| `POST /auth/development` | Checks 1 to 3 of the pipeline first. Then as above, with the key in the field `key` of the form | The same refusals |
| | The key; an active user | A session starts. If the cookie of the request names a session that lives, that session ends in the same batch, with the reason `replaced` and an event of its own. 303 to the start page, with the new cookie |
| `POST /auth/sign-out` | Checks 1 to 3 first. Nobody is signed in: the session ended, expired, or never was, or its user is no longer active | The session of the cookie's token is ended if it still lives, which is the last case; otherwise nothing is changed on the server. The cookie is removed if the request held a session token. 303 to `/auth/signed-out` |
| | Somebody is signed in | Check 5, then the batch. Whether the batch applied or another request ended the session a moment before: the cookie is removed, 303 to `/auth/signed-out` |
| `GET /auth/signed-out` | Nobody is signed in | The page "You are signed out" |
| | Somebody is signed in | 303 to the start page: the page would not be true |

**Without the key the address of sign-in is an address like every
other**, for `GET` and for `POST`. (Decided by the project owner on
2027-01-01, with the handoff of U3. Until then the table said 403 for
everybody, as 0.1.0 answers, and a person who was signed in and opened
an old link was told "You are not signed in", which was not true.)

**Signing out ends a session that opens nothing, too.** A user who was
made inactive is nobody, and their session is still a row that lives: it
would open the pages again if the user were made active within its
lifetime. Signing out ends it, with its event, and needs no anti-forgery
token for it, because such a session opens nothing. (Decided by the
project owner on 2027-01-02, with the handoff of U4. Until then the
table said that signing out as nobody changes nothing on the server.)

Static files are served by the runtime, to everybody, as today.

What follows from the table for a person:

- **Pressing "Sign out" twice, or in a tab that is a day old, ends at
  "You are signed out"** and not at a refusal. Being signed out is the
  state that was asked for. The one exception is a tab that was opened
  before the same browser signed in again: its form holds the token of
  the session that was replaced, and it is refused with "This form is
  out of date", as the table of refusals says. (The exception was added
  on 2027-01-02, by the owner's decision: this sentence and that table
  disagreed, and the table holds.)
- **Signing in while signed in leaves one session**, the new one. A copy
  of the older session token is worth nothing from then on.
- **The form of sign-in sent twice at the same instant starts two
  sessions.** Neither request carries the cookie of the other. The
  browser keeps one session token; the other is held by nobody and ends
  with its lifetime or with the run. This is the one form whose repeat
  is not caught, and it is stated here and not hidden.
- **The language links of the sign-in page keep the key.** The page holds
  it already, and without it a reader who changes the language would
  land on a refusal.

### The pipeline

A request passes these checks in this order. The first that fails
answers.

| | Check | Refused with |
|---|---|---|
| 0 | The configuration can be used; the request can be read | 500; 400 (unchanged) |
| 1 | The method is `GET`, `HEAD` or `POST` | 405, `Allow: GET, HEAD, POST` |
| | **For `POST` only:** | |
| 2 | The browser does not say that the request comes from elsewhere: the field `Sec-Fetch-Site` is absent, or is exactly `same-origin`. Every other value is refused, `none` and a value that is no text among them | 403 |
| 3 | The body is a form (`application/x-www-form-urlencoded`) of at most 16 KiB. Decoded, it is UTF-8 and names no field twice | 415, 413, 400 |
| | **For every request:** | |
| 4 | Somebody is signed in. The addresses answered without a session are answered here | 403; 503 when the directory cannot answer |
| 5 | **`POST`:** the form holds the anti-forgery token of this session | 403 |
| 6 | The address exists, and takes this method | 404; 405 with the methods of that address in `Allow` |
| 7 | The tenant in the address is one of the person's; the person has the permission | 404, 403 (unchanged) |
| 8 | **`POST`:** the form holds the fields of this address and no other, and they are valid | 400 for a field the address does not know; 422 and the form again for a value that is not valid |
| 9 | **`POST`:** the change is applied | 409 when the record is no longer as the form saw it; 503 when the outcome is not known |
| | | 303 to the page that shows the result |

What the order protects:

- **Nobody learns an address without a session**, also by `POST`: check
  4 comes before check 6, as in 0.1.0.
- **Nothing of a forged request is read**: check 2 comes before the body.
- **A `GET` changes nothing.** Only the branch for `POST` reaches a
  change, and the code that answers `GET` and `HEAD` is given a store
  that cannot change anything.
- **A person is told the true obstacle first**: the permission is asked
  before the fields are judged. The gateway asks the scope for it before
  it reads the fields, and the use case requires it again, because the
  use case is where it is enforced.

Check 2 accepts a request without the field. The two engines that were
observed send it, and a page cannot remove it. A program that is not a
browser sends what it likes; it has no session of somebody else to
abuse, and check 5 stands either way.

**The body.** The pipeline stays plain functions that a test calls with
fixed values, in two steps, because the body must not be read before
check 2:

1. *Admit*: from the head of the request alone, checks 0 to 2 and the
   kind of the body. A stated length above the limit is refused here.
2. The entry point reads the body and stops after 16 KiB and one byte.
   A stated length is a claim; the count is the control. A body sent in
   chunks states no length and is read the same way.
3. *Handle*: everything else, with the bytes of the body.

The reader of a form decodes the bytes and then requires UTF-8. It does
not replace what it cannot read.

The time, the identifiers and the random bytes of a request are made at
the entry point and handed to the pipeline, as the time and the
reference are today.

**The refusals of a `POST`.** Each is a page with the headers of a page,
the notice, a title, and one of the two closing sentences. Its language
links lead to the start page, because the address of a `POST` is no
page.

| Refused because | Status | Title | Then | In the log |
|---|---|---|---|---|
| The request comes from elsewhere (check 2) | 403 | This request did not come from a page of Bevaring | Open the page again and use its button. *Nothing was changed.* | `cross_site` |
| The body is no form | 415 | This kind of request is not accepted | *Nothing was changed.* | `unsupported_media_type` |
| The body is too large | 413 | The request is too large | *Nothing was changed.* | `too_large` |
| The form cannot be read, or holds a field the address does not know | 400 | The request could not be read | *Nothing was changed.* | `bad_request` |
| Nobody is signed in | 403 | Sign-in required | As today. *Nothing was changed.* | `unauthenticated` |
| The anti-forgery token is missing or of another session | 403 | This form is out of date | You signed out or signed in again after this page was opened. Open the page again and repeat what you did. *Nothing was changed.* | `stale_form` |
| The record is no longer as the form saw it. (Not built by U4: see below) | 409 | This was changed in the meantime | The page shows its state now. *Nothing was changed.* | `conflict` |
| The outcome is not known | 503 | We could not confirm whether this was done | Open the page again to see its state before you repeat it. | `unconfirmed` |

**The page of 409 is built with the first form that changes a record.**
It shows that record as it is now, and no address of this RFC can answer
it. (Decided by the project owner on 2027-01-01, with the handoff of U4.
Until then it was among the pages of U4.)

The refusals that exist today (404, 405, the permission, the directory
that cannot answer) keep their pages and add *Nothing was changed* when
they answer a `POST`. The log names the method `POST` from now on, and
still nothing a request wrote. The texts above are the English ones; the
handoff of U4 carries the Japanese ones, and the architect reviews both.

### The anti-forgery token

The anti-forgery token is not stored. It is computed from the session
token, with the session key:

```text
secret = HMAC-SHA-256(key:     the session key,
                      message: "bevaring.anti-forgery.v1" ‖ 0x00 ‖ session token)
field  = hexadecimal(mask ‖ (mask XOR secret))      mask: 32 random bytes
```

Every form of a signed-in person carries `field` in a hidden input,
`anti_forgery_token`. The mask is new for every response, so that the
same secret never appears as the same text twice: a page that is
compressed and repeats something of its request would otherwise leak it
by its length. The check undoes the mask and compares in constant time.

The form of sign-in is the one form without it: there is no session yet.
The key of the run stands in its place, and no other site has it.

### The form pattern

1. **Check.** The pipeline, above.
2. **Change and record.** One batch.
3. **Redirect.** `303` to an address that the server made. No address of
   a redirect is taken from a request. A reload repeats nothing.

The confirmation of a change is the changed state on the page the person
is sent to. There are no messages that appear once and vanish.

A form that is sent twice changes something once. The second finds the
record changed and is answered with 409, or with the same redirect when
the action says that being in the state it asked for is success. Each
action states which. Signing out states the second. The form of sign-in
is the stated exception, above.

For a form whose fields a person fills in (not built here): on 422 the
page is the form again with what was entered, a summary of what is wrong
as the first thing in the main region with links to the fields, the
message next to each field and bound to it, and a title that begins with
the word for "error".

### The notice of the environment

Every page that the Worker renders carries the notice, with the words
given under [What a person sees](#what-a-person-sees). There is no
condition: no environment has real sign-in before milestone 0.4.0, and a
rule without a condition cannot be wrong for a Worker whose
configuration cannot be used, where the environment is not even known.
Real sign-in decides where the notice ends.

The notice is a region with a name, before the header. It cannot be
closed, and it is printed.

It is not the notice that a tenant's data is fictional. That one stays,
after the header, and says what it says today for the tenants it is true
of: "Demonstration data. Every company and person shown here is
fictional." After an import it will no longer be true of every tenant;
the notice of the environment is true of all of them. The two say
different things in different words: one is about what may be entered,
the other about what is shown.

### The invariants

| | Invariant | Held by |
|---|---|---|
| 1 | Only a `POST` changes anything | The store given to `GET` and `HEAD` has no way to change; the end-to-end gate compares the database before and after reading every page |
| 2 | Every change is one batch with its event | The types; the catalogue test; the contract tests |
| 3 | A request without a session learns no address beyond the listed ones | Pipeline tests; the end-to-end gate, with `POST` to addresses that exist and that do not |
| 4 | A `POST` that a page of another origin forged is refused by two controls, each alone | Tests that take away one control at a time |
| 5 | A session token is in the cookie and nowhere else: not in the database, not in a log, not in a page | The type that does not print; the end-to-end gate reads the whole output of the server and the database for it |
| 6 | A session is honoured only by the run that started it, in the local environment, at a loopback host | Tests; the end-to-end gate starts two runs |
| 7 | A session that ended, that expired, or whose user is not active is nobody | One statement; contract tests; the end-to-end gate, which moves the end of a session into the past in its own database |
| 8 | An audit event is never changed, removed or replaced by the application | The catalogue test; the triggers |
| 9 | A page says "nothing was changed" only when that is known | The end-to-end gate compares the database before and after every refusal it can cause; a test with a store that applies and then fails |

### Alternatives that were considered

| Alternative | Why not |
|---|---|
| Keep the key in the cookie | It cannot be ended, and the browser sends the key to every server on the host |
| A signed cookie that holds the session itself | The server cannot end it (SEC-AUTH-03) |
| A plain hash of the session token as the digest | A session would outlive its run |
| A link that starts the session by `GET` | A `GET` would change something; a program that follows links would start sessions |
| Compare the `Origin` field | Measured: our own forms send `null` |
| Send a referrer to our own origin, so that `Origin` is usable | It would add nothing: `Sec-Fetch-Site` says what `Origin` would say, and the same browser says both. `no-referrer` keeps an address out of every request |
| The check of `Sec-Fetch-Site` alone | One control. A browser that does not send it would be unprotected |
| The anti-forgery token alone | One control. Two survive a mistake in one |
| The anti-forgery secret derived from the session token alone | A server that holds the cookie could compute the field. With the session key it cannot |
| A token in a second cookie, compared with the form | Another server on the same host can set cookies for the host |
| A token for each form or each request | Breaks the back button and a second tab; no gain over a masked token of the session |
| The anti-forgery secret stored with the session | A second secret at rest; the derived one needs none |
| No mask | The pages of 0.2.0 would not need it. It is cheap, and the form of the field would have to change later, when a hosted environment compresses pages |
| Triggers that write the audit record | A trigger does not know who acted or why |
| The event written after the change | A failure between the two leaves a change without a record |
| A statement that fails on purpose to undo the batch | An error as the normal path. The shared condition needs none |
| A `CHECK` for the vocabularies | A new value would rebuild the table |
| Leave the older session alive at a new sign-in | A copied session token would survive signing out |
| A lifetime in the cookie | The cookie would stay on disk when the browser closes. The cookie of 0.1.0 does not |
| The fields judged before the permission | A person without the permission would correct a form and be refused afterwards |
| The audit record of the data plane, now | A table without a writer |

## Security, privacy and tenancy

The threat model changes. Until now there was nothing to forge and
nothing to end.

| New | Control | What stays |
|---|---|---|
| A page of another site makes the browser post here | The cookie is not sent (measured); check 2; check 5 | — |
| A page of **another server on the same host** makes the browser post here. The cookie **is** sent (measured) | Check 2: the browser says `same-site`. Check 5: that page cannot read ours, and its server cannot compute the field without the session key | — |
| The other server itself, which the browser visited, has received the cookie: a browser sends cookies to a host and not to a port | **None, and neither check counts against it.** It can ask for a page with the cookie, read the form, and act as the person | **The stated limit of 0.1.0, narrower.** It now holds a session and not the key: it ends with sign-out, with the next sign-in, with the lifetime and with the run, and it cannot start a session. The rule that bounds it stays: a local database holds fictional data only |
| That server plants a session cookie in the browser | It can plant only a session it started, and starting one needs the key | It can plant a cookie that opens nothing, with a longer path, which a browser sends first: the person is then signed out, and signing in again does not help until the cookies of `127.0.0.1` are cleared. A nuisance, stated in the security design |
| A stolen session token is used after sign-out, or after the next sign-in | The lookup requires a session that has not ended | — |
| The anti-forgery secret leaks through the length of compressed pages | The mask | — |
| Sign-in is forged, so that a person works in a session of somebody else | The form of sign-in needs the key | — |
| A body that is large, or not a form | Check 3, with a count while reading | No rate limit yet |
| The key is in a page, in its language links and in a form body | Responses are not stored; no body is logged; the key is held in the type that does not print | The key is in the address of the link, as today. It now stays in the address bar while the sign-in page is open; in 0.1.0 a redirect replaced it at once |
| A redirect to another site | Every address of a redirect is made by the server | — |

**The requirements, as far as they are met.** SEC-AUTH-03 asks for
`Secure`, which a local server on plain HTTP cannot use; for rotation,
which is a new session token at every sign-in and the end of the session
it replaces; for expiry, which is the lifetime; for invalidation on the
server; and for the defence against forgery. A limit for the time a
session is not used is built with real sign-in, in milestone 0.4.0, by
[the owner's decision](#open-questions). SEC-AUD-01
is met for changes: an attempt that was refused is in the log and not in
the audit record.

**Privacy.** A session and its events record who signed in and when. No
address of a network and no description of a browser is recorded.

**Tenancy.** A session belongs to a person, not to a tenant, and so do
its events: they are the first audit events that belong to no tenant,
and the tenancy design will say so. This RFC adds no statement of the
data plane. Layer 3 of the
[tenancy design](../../docs/src/design/tenancy.md) gets its first
statement that changes something, in the control plane; the proof with
two tenants for a change of the data plane stays owed by the first such
change.

## Accessibility and localization

Every new text exists in Japanese and English: two pages, the button,
the refusals, the two closing sentences, the notice.

"Sign out" is a button in a form, in the header, directly after the
name of the person and outside the navigation of links. It is not a
link: a link would be a `GET`. It is not printed. (Until 2027-01-02 this
sentence said "in the navigation region of the header". The navigation
holds links only, and the owner decided the place.) It is reached and used with
the keyboard like every button. The page of sign-in has one heading, one
sentence and one button. The notice of the environment is a region with
a name, before the header, so that a screen reader meets it first and
can skip it.

The header gets a button and the page a line above it. The layout is
measured at the four widths of the interface design, in both languages,
by the method of validation Run 5, until a gate does it (exit
criterion 12).

A manual evaluation with assistive technology is not part of this RFC.
It stays where the roadmap has it.

## Tests and evidence

| Level | Proves |
|---|---|
| Unit and property (gateway) | The order of the pipeline, one planted request for each refusal, with its status, its closing sentence and its label in the log. The mask: every masked form of a secret is accepted, one changed bit is not, the token of another session is not. The reader of a form: a field twice, not UTF-8, too long, a stated length that lies. The attributes of the cookie. A store that applies and then fails |
| SQL contract (SQLite, the same migration files) | For signing in, signing in again and signing out, over generated states: the event exists exactly when the change does. Each changing statement alone changes nothing. The three triggers refuse. The rules of the catalogue, the old ones unchanged |
| End to end (the local runtime) | Sign in by the form and sign out, as each demonstration user who is active; the user who is not gets the explanation and no button. Sign in, load the demonstration data again, sign in. Sign out twice. The cookie of an ended session, of a replaced one, of an expired one and of an earlier run opens nothing. Each refusal of a `POST` with its status, and the database unchanged after it. A `GET` of every page changes nothing. No session token in the output of the server or in the database |
| Planted defects | The defect is put back and the checks are seen to fail, one at a time: check 2 removed; check 5 removed; the guard of a statement removed; each trigger removed; the condition of an event removed; the digest computed without the key; the cookie without `HttpOnly`; the count of the body removed; "nothing was changed" said for an outcome that is not known |
| By hand | Sign-in and sign-out with the keyboard only, in both languages. The new pages looked at in a browser at four widths |

A reviewer is shown the output of each level, the list of planted
defects with the check that caught each, and the pictures.

## Rollout and compatibility

- **Migration `0002`** adds the tables of sessions and of the audit
  record, three tables of vocabulary with their rows, and three
  triggers. `0001` is not touched; it is frozen with the release of
  0.1.0.
- **The demonstration data.** `tools/seed.py` removes every user before
  it loads them again, and a session names a user. From U2 on it removes
  the sessions first. A browser that was signed in signs in again after
  the data was loaded again; the guides say so. The audit record is not
  emptied by it and cannot be: `tools/dev.py reset` removes the whole
  local database.
- **Configuration** does not change: the same three variables.
- **The sign-in link** keeps its form. What it opens changes: a page
  with a button. A browser that was signed in to 0.1.0 signs in again.
- **Documents**, changed by the unit that makes them untrue:
  - the architecture page: which methods continue, the order of the
    steps for a request that changes something, the table of errors;
  - the security design: the threat model, the list of addresses
    answered without a session, every sentence that says nothing is
    changed, the cookie, the limit of the planted cookie;
  - the tenancy design: audit events that belong to no tenant;
  - the interface design: forms, and the sentence that no address
    redirects to another;
  - the domain model, the testing page, the guides.
  The validation record gets a run for what the units prove.
- **Decision records.** Two were written with the acceptance:
  [ADR 0014](../../docs/src/adr/0014-sessions-on-the-server.md), sessions
  on the server and how a request finds one, and
  [ADR 0015](../../docs/src/adr/0015-a-change-and-its-audit-event-are-one-batch.md),
  a change and its event as one batch.
  [ADR 0007](../../docs/src/adr/0007-authentication-by-openid-connect.md)
  says which of its parts ADR 0014 supersedes: its point 5 says that
  opening the link sets the cookie, and its point 7 that one address is
  answered before sign-in. Both become untrue with unit U3, and stay
  true until then.
- **Dependencies.** SHA-256 and HMAC from the RustCrypto project, in the
  gateway. Hexadecimal text needs no library. The random bytes come from
  the source the runtime already gives the identifiers. To call it, the
  gateway depends on `getrandom` directly; the library is in the lock
  file already, through the identifiers. No service of the platform is
  added. (The sentence on `getrandom` was added on 2026-12-30: the team
  tried the two assumed facts of this RFC before the first unit, found
  both to hold in the local runtime, and found this dependency
  missing from the list.)

## Open questions

| Question | Who decides | State |
|---|---|---|
| The approval of this RFC | The project owner | **Decided on 2026-12-30:** approved |
| **A limit for the time a session is not used.** [ADR 0007](../../docs/src/adr/0007-authentication-by-openid-connect.md) placed it in milestone 0.2.0 | The project owner | **Decided on 2026-12-30:** with real sign-in, in milestone 0.4.0. See below, and [ADR 0014](../../docs/src/adr/0014-sessions-on-the-server.md) |
| Exit criteria 7, 8 and 10 of the milestone were proposals when this RFC was written. Criterion 7 names its one exception: the request that signs in carries the key in place of a session and a token | The project owner | **Decided on 2026-12-30:** the owner confirmed criteria 7 to 12 |
| Who implements, and whether the team first reads the foundation critically | The project owner | Open. The handoffs are written for whoever the owner names |
| Twelve hours as the lifetime | The architect; the owner may object. Decided again with real sign-in | Decided by the architect |
| Whether a hosted database behaves like the local one for triggers and batches | Nobody yet: it needs a hosted environment. A probe is proposed to the owner | Open. It blocks nothing in 0.2.0; it matters for milestone 0.4.0 |

**The limit for an unused session, as it was decided.** The project
owner chose option A on 2026-12-30.

- *What it is.* A session that is not used for some time ends, however
  long its lifetime still is.
- *Option A, chosen: with real sign-in, in 0.4.0.* A session of 0.2.0
  exists on a developer's machine only, lasts twelve hours at most, and
  ends with the run of the server.
  *Drawback:* a decision record changed one day after it was accepted.
  *Risk:* small while no environment is hosted. A session that was left
  open in a browser stays usable for up to twelve hours, on that
  machine.
- *Option B, not chosen: now.* Every request of a session would write
  when it was last used, or do so at most once in some minutes.
  *Drawback:* a request that reads would then change something.
  Invariant 1, "only a `POST` changes anything", would get an exception,
  and so would invariant 2, because such a write has no audit event.
- *What the choice leaves for 0.4.0.* The limit is one column and one
  condition of the lookup. Real sign-in decides how the time of the last
  use is written without breaking the two invariants, or states the
  exception and what holds it.
