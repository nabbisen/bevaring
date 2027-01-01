# Handoff 002-03 — Sessions and sign-in by a form

**RFC.** [RFC 002, Changing state safely](../../accepted/002-changing-state-safely.md).
**Unit.** `002-03`: U3 of the RFC.
**Depends on.** Units 002-01 and 002-02. The store, the two changes and
the port `DirectoryChanges` of unit 002-02 are used here as they are.
**Decided by.**
[ADR 0014](../../../docs/src/adr/0014-sessions-on-the-server.md) and
[ADR 0015](../../../docs/src/adr/0015-a-change-and-its-audit-event-are-one-batch.md).

## Purpose

After this unit a person signs in by a form and is signed in by a
session. The link that the tool prints opens a page with one button; the
button posts the key; the answer sets a cookie that holds a session
token, and the key is in no cookie any more. The Worker answers `POST`
for the first time, through every check of the pipeline but the
anti-forgery token, and the database adapter runs a batch on D1 for the
first time.

Nobody can sign out yet. That is unit 002-04, and no release lies
between the two.

## Background

**What a person sees** is in the RFC, under
[What a person sees](../../accepted/002-changing-state-safely.md#what-a-person-sees),
and the rules of a session under
[Sessions](../../accepted/002-changing-state-safely.md#sessions). The
order of the checks is under
[The pipeline](../../accepted/002-changing-state-safely.md#the-pipeline).
This handoff does not repeat them. It says what of them this unit
builds, and it decides what they left to a handoff.

**What this unit builds of the pipeline**, and what it leaves:

| Check | This unit |
|---|---|
| 0, 1 | Built. `POST` joins the methods |
| 2 | Built |
| 3 | Built, with the reader of a form |
| 4 | Built: by a session, for every address. The address of sign-in is answered here |
| 5, the anti-forgery token | **Unit 002-04.** Nothing of it is built here |
| 6 | Built. No page takes `POST` yet, so a `POST` that reaches this check is refused by it |
| 7 | As it is. No `POST` reaches it |
| 8 | Built for the one form that exists, the form of sign-in |
| 9 | Built for sign-in |

Until check 5 exists, the only `POST` that changes anything is sign-in,
and the key stands in the place of the token there. So no request of
this unit can be forged.

**Two facts are still assumed**, and this unit shows them or stops:

1. The interface of the database for Rust returns for a batch what the
   interface for JavaScript returned
   ([validation record](../../../docs/src/design/validation.md), claims
   76, 77 and 82 to 88).
2. The module stays within its size budget with SHA-256 and HMAC in it.

You tried both before unit 002-01 and found them to hold. Here they
become part of the product and of the gates: part 2 and part 9.

**Nothing was tried by the architect for this handoff** beyond the known
answers of part 3, which were computed with another implementation of
HMAC. What the local runtime does with a body that is read in pieces
from Rust is not known: see [Risks](#risks).

### One change of the RFC, and three readings

**Changed by the owner's decision of 2027-01-01**, and written into the
RFC on that day: a request for the address of sign-in that does not
present the key is answered like a request for any other address.
Nobody is told that sign-in is required, as in 0.1.0. **A person who is
signed in is told "Not found"**, because for them there is no page at
that address; in 0.1.0 they were told that they are not signed in,
which was not true. An old sign-in link in the history of a browser is
the case that meets this.

**Three readings.** Each is a reading of the RFC and not a change; if
you think one of them is wrong, ask before you build.

1. **The `POST` of sign-in does not read the user first.** The batch
   decides: its first statement inserts the event only for an active
   user. The three answers of the RFC's table follow from the three
   outcomes of the batch (part 6). A directory that cannot answer is
   then an outcome that is not known, with the label `unconfirmed`.
2. **The message of the digest holds the 32 bytes of the session
   token**, not the 64 characters that the cookie writes them with.
3. **The reader of a form is strict.** A body that a browser does not
   send for a form is refused, and not repaired (part 5).

## Requirements served

- [SEC-AUTH-03](../../../docs/src/requirements/security.md): a session
  that the server holds and can end; a new session token at every
  sign-in; the lifetime; `HttpOnly` and `SameSite`.
- [SEC-AUTH-01](../../../docs/src/requirements/security.md): who may
  send a request that changes something.
- [SEC-AUD-01](../../../docs/src/requirements/security.md): the audit
  event of signing in, and of the end of the session it replaces, in the
  batch of the change.
- Exit criteria 7 and 8 of milestone 0.2.0, as far as sign-in goes.

## Change scope

- `bevaring-core`: the lifetime of a session, in `session.rs`.
- `bevaring-i18n`: the three texts of part 7.
- `bevaring-ui`: the page that offers to sign in; the place of that
  page, for its language links; and the rule of
  `crates/ui/src/test_support.rs` that no page holds a form (part 7).
- `public/assets/app.css`: the rules of the button, if it needs any. The
  checks of contrast, of layout and of printing hold for them as for
  every rule.
- `bevaring-gateway`: the pipeline, the request, the response, sign-in,
  the entry point; two new modules, for the session token and for the
  form. Three dependencies (part 3).
- `bevaring-platform-cloudflare`: `d1.rs`, and the three small items of
  part 1.
- `tools/e2e.py`, and what it needs of `tools/common.py` and
  `tools/dev.py`. In `tools/dev.py` also the two sentences of part 7.
- `README.md`: the one sentence of part 7.
- The documents named under [Documentation updates](#documentation-updates).

## Non-change scope

- The migrations. `0002` holds everything this unit needs.
- The statement catalogue, its two readers, the store, the ports and the
  store in memory: no text, no rule and no signature changes, beyond the
  three items of part 1 and the one sentence of part 2. If this unit
  seems to need another statement or another port, stop and ask.
- Signing out, the page "You are signed out", the button in the header,
  the anti-forgery token, the pages of the refusals and the two closing
  sentences: unit 002-04.
- The three variables of the configuration, the form of the sign-in
  link, and the words the tool prints with it when the server is ready.
- `tools/serve.mjs`, `tools/heavy.py`, the gates other than `e2e`, and
  the workflow of continuous integration.
- The size budget. It is measured, not raised.

## Required implementation

### Part 1. Three small items of the review of unit 002-02

They are the first commit, and nothing else is in it.

1. In `crates/platform-cloudflare/src/sql.rs`, `SESSION_USER` and
   `session_user` stand under the heading `// --- data ---`. They belong
   under `// --- directory ---`. The changes get a heading of their own.
2. The first comment of
   `crates/platform-cloudflare/src/store/tests/others.rs` says what the
   proof does not cover: no change of it comes with another person's
   token.
3. One line of `docs/src/design/domain-model.md` is longer than the
   others of its paragraph. Wrap it.

### Part 2. The database adapter runs a batch on D1

`crates/platform-cloudflare/src/d1.rs` implements `ChangeDatabase` for
`D1`, and nothing else in the crate changes for it.

- Each text of `Change::texts()` becomes one prepared statement, with
  the values that `texts()` gives for it, in that order. The values are
  bound as a query's are.
- The statements run as **one call of the platform's `batch`**. Never
  one after the other.
- The answer must hold one result for each statement. The rows of the
  last result are returned. Fewer or more results, a result that does
  not report success, and an error of the call are all
  `PortError::Unavailable` with the name of the change. Rows that do not
  fit the row type are `PortError::InvalidRecord` with the name of the
  change and the words that a query's mismatch has. If `row_mismatch`
  of `store.rs` has to take a name for that, it may.
- No error message holds a value that was bound.

`SqlStore<D1>` implements `DirectoryChanges` by this, without a line of
its own. The first sentence of `store.rs` that says "D1 runs no change
yet" is corrected.

**This code cannot run in a test of Rust.** The end-to-end gate is what
runs it, and part 9 says what the gate must see: a batch that applies, a
batch that applies nothing, and a batch that fails and leaves nothing
behind.

### Part 3. The session token and its digest

A new module of the gateway, `session`. Three dependencies of the
gateway, each pinned as the workspace pins: `sha2` and `hmac` of the
RustCrypto project, in their current releases, and `getrandom`, which
the lock file holds already. The `deny` gate must pass. If a dependency
needs a flag of the compiler or a setting outside `Cargo.toml`, stop and
ask.

**The session token** is 32 bytes.

- Its type shows nothing of itself: its `Debug` form is a fixed text, as
  that of `Secret` is, and it has no `Display`.
- The cookie writes it as 64 characters of `0` to `9` and `a` to `f`.
  Reading a cookie accepts exactly that and nothing else: 63 or 65
  characters, a capital letter, a space or any other byte make the
  cookie worth nothing. One session token has one text.
- The 32 bytes come from the random source of the runtime, through
  `getrandom`, at the entry point (part 8). A source that fails is a
  failure of the service: status 500, the label `error`, the route
  `unmatched`, a detail that names the source, and nothing is changed.

**The token digest**:

```text
token digest = HMAC-SHA-256(key:     the key of the run, as the bytes of its text
                            message: "bevaring.session.v1" ‖ 0x00 ‖ the 32 bytes of the session token)
```

written as 64 characters of `0` to `9` and `a` to `f`: a `TokenDigest`.
The function takes the key of the run. No type for a session key of
another environment is invented now; real sign-in decides it.

Known answers, computed with another implementation:

| The key of the run | The session token | The token digest |
|---|---|---|
| `0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKL` | The bytes `00` to `1f` | `14a541328f144fb66c700acddd8d2d7d2ed2ace2968d8502427baefd52d5b15c` |
| `AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA` (32 times `A`) | 32 bytes `ff` | `1722b88f78dcfb4dc06dba75bcb31963b297fc098ac8e89911b12af7ababd3e5` |

Two answers that a defect gives for the first row, so that a test can
name the defect it met:

| The defect | Gives |
|---|---|
| The message holds the 64 characters in place of the 32 bytes | `52a4577e729f650af976220ee958e523d376b65bb64af369ad1a446e9ded8009` |
| SHA-256 of the message, without the key | `74e88b5e75e28fd10473df62372fe9cadc32713ef2fb2e60f8850c44d6080188` |

**The lifetime** is twelve hours: a constant of `bevaring_core::session`,
with the reason in its comment. A session that starts at the instant of
a request expires twelve hours after that instant.

**The cookie.**

- Its name is `bevaring_session_{port}`, or `bevaring_session` when the
  address of the request names no port. It is the rule of the cookie of
  0.1.0, for the same reason, and the port is the one the request names.
- What the response sets is exactly
  `{name}={64 characters}; Path=/; HttpOnly; SameSite=Lax`. No lifetime,
  no `Secure`, no `Domain`.
- The header field that sets it is marked as sensitive, as the one of
  0.1.0 is.
- The cookie `bevaring_dev_key`, with and without a port, is no longer
  set and no longer read. The constant, the function of its name, the
  field `session_key` of the request and `auth::exchange` go. A request
  that holds the key in such a cookie is nobody.

### Part 4. Who is asking

For every request that reaches check 4 and is not answered by the rules
of sign-in (part 6), `GET`, `HEAD` and `POST` alike:

1. The three conditions of development sign-in hold, unchanged: the
   environment is `local`, development sign-in is configured, the
   request was sent to a loopback host.
2. The cookie of this port holds a session token (part 3). The cookie
   is found as today: the first pair of that name whose value is text.
   When that value is no session token, nobody is asking, whatever
   comes after it.
3. `Directory::session_user`, with the digest of that token and the
   instant of the request, finds a user.
4. `Directory::principal` finds that user with their memberships.

Where one of them does not hold, nobody is asking: status 403, the page
"Sign-in required" with the help it gives today. Where the directory
cannot answer in step 3 or 4: status 503, as today.

`Authentication::DevelopmentUserMissing` is no longer an answer here. A
session of a user who is no longer active is nobody, and the page tells
the person to open the sign-in link, which tells them the rest.

**Nothing is looked up for a request without a well-formed cookie**, and
nothing for a request where a condition of step 1 fails. Tests hold
both, with a directory that fails when it is asked.

**Check 6 for a `POST`.** Somebody is signed in, and the address is not
answered by the rules of sign-in. An address that is a page takes `GET`
and `HEAD`: 405, `Allow: GET, HEAD`, label `method_not_allowed`, and
the route of that page. An address that is no page: 404, as today, with
the route `unmatched`. Whether the tenant of the address is one of the
person's is not asked for a `POST`: check 7 comes after check 6.

**A refusal of a `POST` is at no address.** Its language links lead to
the start page, because the address of a `POST` is no page. From check 4
on it names the person in the header, as a page does.

### Part 5. The head of a `POST`, and the reader of a form

The pipeline stays plain functions that a test calls with fixed values.
It becomes two steps, because nothing of a body may be read before
check 2.

**Admit** decides from the head of the request alone, in this order:

| | Holds | Otherwise |
|---|---|---|
| 0 | The configuration can be used; the request can be read | As today |
| 1 | The method is `GET`, `HEAD` or `POST` | 405, `Allow: GET, HEAD, POST`, label `method_not_allowed` |
| | **For `POST` only:** | |
| 2 | The request has no field `Sec-Fetch-Site`, or exactly one, whose value is exactly `same-origin` | 403, label `cross_site` |
| 3a | The field `Content-Type` names `application/x-www-form-urlencoded`: the value up to its first `;`, without spaces around it, compared without regard to the case of ASCII letters. A parameter after the `;` is not read | 415, label `unsupported_media_type` |
| 3b | No length is stated, or the stated length is a number that is not above 16,384. A number is one or more of the digits `0` to `9` and nothing else; zeros in front count for nothing | 413 for a number above it, however long, label `too_large`. 400 for a value that is no number, label `bad_request` |

Its answer is one of three: the response of a refusal; "go on without
the body", for `GET` and `HEAD`; "read the body and go on".

A `GET` or a `HEAD` that comes with a body is answered as today: the
body is not read.

**The entry point reads the body** when it is told to, piece by piece,
and asks for no further piece once it holds more than 16,384 bytes. A
body that cannot be read to its end is a request that cannot be read:
400, `bad_request`. Nothing else is done with a request whose body was
not read to its end or to that count.

What counts the pieces and says "enough" is a plain type that a test
of Rust feeds with pieces. The entry point holds only the loop that
asks the runtime for the next piece.

**Handle** gets the bytes, and begins with the rest of check 3:

| | Holds | Otherwise |
|---|---|---|
| 3c | The body is at most 16,384 bytes, by count. The stated length is a claim and is not asked again | 413, `too_large` |
| 3d | The body is a form by the grammar below | 400, `bad_request` |

**The grammar of a form.** The body is empty, or it is pairs with one
`&` between two of them. A pair is a name, one `=`, and a value. The
name is not empty; the value may be. Neither holds a `&` or a `=` as it
is written: a browser writes them as `%26` and `%3D`. In a name and in a
value, `+` is a space and `%` with two hexadecimal digits is the byte
they name. After that decoding each name and each value is UTF-8. No
name comes twice, compared after decoding.

Everything else is refused: a pair without `=`, a pair with two (`a=b=c`),
an empty pair (`&&`, or `&` at either end), an empty name, a `%` that
two hexadecimal digits do not follow, bytes that are not UTF-8 once
decoded, a name twice. The
reader replaces nothing and drops nothing. It is the gateway's own
function on bytes; `form_urlencoded::parse` replaces what it cannot
read and is not used for a body.

**The form, as a type.** Its `Debug` form shows the number of its fields
and no name and no value: a value may be the key. It gives a field by
its name, and it says whether it holds a field outside a given list of
names, which is what check 8 asks.

**The labels of the log** are final with this unit: `cross_site`,
`unsupported_media_type`, `too_large`, `bad_request`. The method of a
record is `POST` for a `POST`; every other method is `OTHER` as today.

**The pages of these refusals are not final.** Unit 002-04 gives each
its title, its words in both languages and its closing sentence. Until
then:

| Refusal | Page in this unit |
|---|---|
| 405 | "Method not allowed", as today |
| 403 `cross_site`, 415, 413, 400 | "Bad request", the page that 400 has today |
| 503 of part 6 | "Temporarily unavailable", as today, with the reference |

The 405 of check 1 and the refusals of checks 2 and 3 are answered
before anybody is known, and are rendered as for nobody. The 405 of
check 6 names the person. No new text is written for these pages, and
no test of this unit holds their words, only the status, the label, the
route and the headers of a page.

### Part 6. Sign-in

The address is `/auth/development`, as today. **It is answered by the
rules below only for a request that presents the key**, and the three
conditions of development sign-in hold. For `GET` and `HEAD` the key is
the first parameter `key` of the address, as today. For `POST` it is the
field `key` of the form, and the address of a `POST` is not read for a
key. Either is compared with `DevelopmentKey::matches`, as today.

A request for the address that does not present the key, or for which a
condition does not hold, goes on through the pipeline as for every
other address: part 4 decides who is asking. Nobody: 403 "Sign-in
required". A person who is signed in: 404 "Not found", by check 6, for
every method.

**`GET` and `HEAD`, with the key:**

| `Directory::principal` of the development user | Answer | Label |
|---|---|---|
| Cannot answer | What a page gives for it: 503, or 500 for a record that cannot be read. In 0.1.0 the link asked the directory nothing | `unavailable`, `error` |
| Nobody: the user does not exist or is not active | 403, the page of today that explains it. No button | `unauthenticated` |
| A person | 200, the page that offers to sign in (part 7) | `ok` |

The page is rendered as for nobody: no session is looked up for it, and
it is the same for a browser that is signed in already. **Nothing is
changed by it.**

**The route of a record** is `/auth/development` for every answer to a
request that presented the key, by either method, and `unmatched` for a
request that did not, as today.

**`POST`, with the key**, after checks 1 to 3:

1. Check 8: the form holds the field `key` and no other. Otherwise 400,
   `bad_request`.
2. A `SessionStart` is built from what the entry point made (part 8):
   - `user`: the development user of the configuration;
   - `method`: `SignInMethod::Development`;
   - `session`, `stamp.event`: the new identifiers;
   - `digest`: the digest of the new session token;
   - `expires_at`: the instant of the request and the lifetime;
   - `stamp.at`, `stamp.reference`: the instant and the reference of the
     request, the same that its log record carries;
   - `replaces`: when the cookie of this port holds a session token, the
     digest of **that** token and the second new identifier. Otherwise
     nothing. Whether that session lives is not asked: the batch asks.
3. `DirectoryChanges::start_session`, once. Its outcome is the answer:

| Outcome | Answer | Label |
|---|---|---|
| `Applied` | 303 to the start page, with the cookie of the new session token. The body is the note of today | `signed_in` |
| `NothingChanged` | 403, the page that explains that the development user is not an active user. No cookie | `unauthenticated` |
| An error, whatever its kind | 503 (part 5). No cookie. The detail goes to the log | `unconfirmed` |

The user is not read before the batch. The address of the redirect is
made by the server. A cookie that the request came with is never
removed by sign-in: on `Applied` the new one takes its place, and
otherwise it is what it was.

**What the order means.** A request without the key learns nothing of
this address, also by `POST`: it is refused at check 2 or 3 like every
`POST`, or answered as nobody. Only a request with the key is told that
its form has a field too many.

### Part 7. The page that offers to sign in

One heading, one sentence, one button, and nothing else in the main
region.

| | English | Japanese |
|---|---|---|
| The heading and the title | Sign in to this demonstration | このデモ環境にサインイン |
| The sentence | You will be signed in as {name}. | {name} としてサインインします。 |
| The button | Sign in | サインイン |

- `{name}` is the display name of the person, as the header writes it
  after sign-in.
- The button is the submit button of a form with the method `post` and
  the address `/auth/development`, without a query. The form holds one
  hidden field, `key`, with the key of the run.
- **The language links of this page keep the key**: they lead to
  `/auth/development?key=…&lang=…`. Every other link of the frame is as
  on a page for nobody.
- The key that is written into the page is the key of the configuration,
  not the text the request sent.
- The key reaches `bevaring-ui` in a value whose `Debug` form does not
  show it. The frame, the place and the value the page is rendered from
  stay printable, and printed they hold no key. A test holds that.
- **The rendered page holds the key, by design.** So a `Document` of
  this page, and a `Reply`, a response and a `Handled` that hold it,
  show the key in their `Debug` form. They keep that form: tests print
  them. Product code prints none of them, and the `policy` gate's check
  of printing holds that.
- **The rule that no page holds a form** is in
  `crates/ui/src/test_support.rs`, in the check that every page test
  calls. It becomes: no page holds a form, except this one, which holds
  exactly one; that form has the method `post`, the address
  `/auth/development`, one hidden field named `key` and one submit
  button, and nothing else. Every other page is still checked for
  having none.
- The page has the headers of every page, and the notice of the
  environment as every page.

The words are given here and are not reworded. The texts "Signed in",
"You are signed in on this development server." and "Continue to the
start page" stay, for the note of the redirect.

**Three sentences outside the pages** become untrue and get these words:

| Where | Today | From this unit on |
|---|---|---|
| `tools/dev.py`, the help at its top | print a link. Opening it signs the browser in, until the server stops. | print a link. It opens a page with a button that signs the browser in, until the server stops. |
| `tools/dev.py`, the comment of `sign_in_link` | The address that signs a browser in. | The address of the page that offers to sign a browser in. |
| `README.md` | Open it in your browser: you are signed in as a fictional team manager. | Open it in your browser and press "Sign in": you are signed in as a fictional team manager. |

### Part 8. The entry point

It stays glue. In this order:

1. The instant, the reference and the configuration, as today. The
   reference is made once and is the same value in the log record, on an
   error page and in `ChangeStamp::reference`.
2. *Admit* (part 5). A refusal is answered and logged as every answer.
3. For a `POST` that is admitted: the body is read with the count; then
   what a change needs is made new: the session token from the random
   source, and three identifiers of version 7, for the session and for
   two events.
4. *Handle*, with the bytes and those values. For `GET` and `HEAD`,
   *handle* is what it is today.
5. The log record, as today.

**The function that answers `GET` and `HEAD` is bound to the reading
ports only**: `Directory`, `AccountStore`, `EvidenceStore`. It has no
way to change anything, and a test calls it with a store that
implements no port that changes. Only the function that answers `POST`
is bound to `DirectoryChanges` too.

### Part 9. The end-to-end gate

The gate signs in as a browser does from now on: it opens the link,
reads the form out of the page, posts it, and keeps the cookie. What it
must show, each as checks of its own:

**Signing in.**

1. The page of the link: status 200, the headers of a page, the notice,
   the heading, the name of the person, one form with one hidden field
   and one button; in both languages; the language links hold the key.
   The answer sets no cookie, and the database is what it was.
2. The answer to the form: 303 to the start page, and the cookie exactly
   as part 3 writes it. The cookie holds no key. The start page then
   names the person.
3. The inactive demonstration user: the link gives 403 with the
   explanation and no form. A `POST` with the key gives 403, sets no
   cookie and changes nothing.
4. **The key opens nothing by itself**: in a cookie of either old name,
   and in the cookie of the session, every page answers 403.

**The database after a sign-in**, read by the gate before and after.
Several runs share one database, and loading the demonstration data
does not empty the audit record, so each point speaks of what is new:

5. One session more: its user, its method, its lifetime of twelve hours
   from its start, not ended. Its `token_digest` equals the digest that
   the gate computes itself from the key and the cookie, by the formula
   of part 3.
6. One event more, `session.started`: its actor is the user, its target
   the session, its detail the method, and **its reference is the
   reference of the log record of that request**.
7. Signing in again with the cookie: the first session is ended with the
   reason `replaced`, one session more lives, and the audit record holds
   two events more, a `session.started` and a `session.ended`. The first
   cookie opens nothing; the second opens the pages.
8. **The session token is nowhere but in the cookie**: not in anything
   the server printed, and in no column of any table.

**What ends a session without signing out.**

9. Loading the demonstration data again: the cookie opens nothing, and
   signing in again works.
10. A session that has expired opens nothing: the gate moves the start
    and the expiry of one session into the past in its own database, so
    that the rules of the table still hold for the row, while another
    session of the same run, which the gate did not move, still opens
    the pages.
11. The cookie of one run opens nothing in the next run on the same
    database.
12. The cookie of one port is not read at another port: a session
    token that lives opens nothing under the name of another port, and
    nothing under the name without a port.

**Refusals.** For each of these the gate shows the status and the label
of the record, and that **the database is what it was**:

13. A method that is none of the three.
14. `POST` with `Sec-Fetch-Site` of `same-site`, `cross-site`, `none`,
    an empty value, and the field twice. With `same-origin` and without
    the field, the same form signs in.
15. `POST` with another kind of body (`text/plain`,
    `multipart/form-data`, `application/json`), and without the field
    `Content-Type`.
16. `POST` with a stated length above the limit, and with a body above
    the limit that is sent in chunks and states no length: 413. A form
    of exactly 16,384 bytes is read: with a wrong key in it the answer
    is 403, and with the key 400, for its second field. The same two
    forms with one byte more: 413. And a body that is sent in chunks,
    passes the limit and is **not ended**: the 413 arrives while the
    body is still open. If the runtime answers only when a body has
    ended, say so; the test of the type that counts is then what shows
    that the reading stops.
17. `POST` with a body that is no form, one case for each rule of the
    grammar.
18. `POST` of the form of sign-in, as nobody: without the key, with a
    wrong key, and with the key in the address only: 403. With the key
    and a second field: 400.
19. `POST` to a page, to an address that is no page, and to the address
    of sign-in without the key: as somebody signed in, 405 with
    `Allow: GET, HEAD`, 404 and 404; as nobody, 403 each time.
20. **A batch that fails.** In a database of its own the gate plants a
    trigger that refuses every new session. The form of sign-in then
    gives 503 with the label `unconfirmed`, sets no cookie, and **the
    audit record is empty afterwards**: the event that the batch had
    inserted before it failed is not there.

**Reading changes nothing.**

21. The gate compares its database before and after it has read every
    page as each user: nothing differs.

How the gate reads and changes its own database is yours. Where reading
the database of a server that is running is not safe, the comparison is
made between two stops of the server, over a run as a whole; say which
it is. The checks of the gate that held the key in a cookie are rewritten
for the session and not dropped: the review request lists each check of
today that changed its meaning.

### Part 10. The tests of the pipeline

In the gateway, with the store in memory of the backend.

- **The order**: one request for each row of the tables of parts 5 and
  6, with its status, its label, its route and the headers of a page;
  and for each pair of neighbouring checks one request that fails both,
  which is answered by the earlier one.
- **Check 2**: the values of point 14 above; a value that is no text.
- **The reader of a form**: each rule of the grammar, accepted and
  refused; a body of 16,384 and of 16,385 bytes; a stated length that is
  smaller than the body that arrives.
- **The session token**: the known answers of part 3; every text that is
  not 64 of the 16 characters is no token; the `Debug` form of the
  token, of the form and of what carries the key into a page.
- **Who is asking**: a session that lives; one that ended, one that
  expired, one of a user who is not active, one of another port; each
  condition of development sign-in taken away; a directory that fails.
- **Sign-in**: the three outcomes. For the error, **a store that applies
  the change and then fails**: the answer is 503 `unconfirmed`, and no
  cookie is set. The request that comes with a cookie; with a cookie
  that is no token; with the token of a session that ended.
- **The type that counts a body**: pieces that end below the limit, at
  it and above it; after "enough" it takes no further piece.
- **`GET` changes nothing**: the store in memory is compared before and
  after every request of these tests that is no `POST`, by its `Debug`
  form. It holds sessions and no events.

### Part 11. Planted defects

Each is put in once, the checks are seen to fail, and the file is
restored.

| | The defect | Must fail |
|---|---|---|
| a | Check 2 is not made | Tests of the pipeline; the gate, point 14 |
| b | The body is not counted: the stated length is believed | Tests of the reader; the gate, point 16, by the body in chunks |
| c | The digest is computed without the key | The known answers; the gate, point 5 |
| d | The message of the digest holds the 64 characters | The known answers; the gate, point 5 |
| e | The cookie is set without `HttpOnly` | Tests of the response; the gate, point 2 |
| f | The cookie of the key is still accepted | Tests of who is asking; the gate, point 4 |
| g | The cookie is read by the name without the port, whatever port the request names | The gate, points 2 and 12; a test |
| h | Sign-in does not say which session it replaces | The gate, point 7; a test |
| i | The statements of a change are run one after the other, not as a batch | The gate, point 20 |
| j | `GET` of the link starts a session | The gate, point 1; a test |
| k | The reader of a form replaces what is not UTF-8 | Tests of the reader; the gate, point 17 |
| l | A person who is signed in is told "Sign-in required" at the address of sign-in without the key | A test; the gate, point 19 |

## Module boundaries and constraints

- The gateway computes the digest and reads the cookie. The store gets a
  `TokenDigest` and never a session token: no port and no statement
  knows a token.
- `bevaring-ui` renders the key into one page and keeps it nowhere.
- `d1.rs` stays the only file that names the platform's database.
- The product reads no SQL.
- No lint exception. No dependency beyond the three of part 3.
- Nothing a request wrote reaches the log: no field of a form, no value
  of a header, no length.

## Tests

Parts 9 to 11. The `test` gate runs the tests of part 10; the `e2e` gate
is part 9; the `wasm` gate measures the module.

## Documentation updates

Each document says what is built after this unit, and that signing out
comes with the next.

| Document | Change |
|---|---|
| `docs/src/design/architecture.md` | "A page request" and "A state-changing request": the three methods, the two steps and what is read when. "The database adapter": D1 runs a batch. "Errors": the new statuses and labels |
| `docs/src/design/security.md` | "The request pipeline", "Authentication", "Input". Under "The local development server": sign-in by a key becomes sign-in by a form; what the key does and does not do; where the key can be seen, with the page and the body of the form; the cookie; the list of addresses answered without a session, which has one entry until unit 002-04. The threat model as the RFC's table of [security](../../accepted/002-changing-state-safely.md#security-privacy-and-tenancy) has it for what is built: another server on the same host receives a session token and no longer the key, and can plant a cookie that opens nothing, which signs the person out until the cookies of the host are cleared. "What is not built yet": only what this unit makes untrue |
| `docs/src/design/ui.md` | "Addresses" and "The pages": the page that offers to sign in, and that a form posts |
| `docs/src/design/tenancy.md` | "What is built": a request applies a change |
| `docs/src/design/domain-model.md` | What exists when: a session exists after sign-in |
| `docs/src/design/testing.md` | The levels. Under "What is not proven yet": the row that the batch has run on SQLite only changes to what the gate shows now and what it does not |
| `docs/src/guide/quick-start.md` | Step 2: the link opens a page with a button. Loading the demonstration data again signs everybody out. "If something does not work": nobody can sign out yet |
| `docs/src/project/development.md` | What the tools do, where this unit changes it |
| `docs/src/reference/glossary.md` | Session token, token digest, if they are not there |

The decision records, the RFC and the validation record are the
architect's. ADR 0007 and ADR 0014 say already what holds from this unit
on.

## Acceptance criteria

1. The link that the tool prints opens the page of part 7, in both
   languages, and its button signs the person in.
2. No response sets a cookie that holds the key, and no request is
   served for a cookie that holds it.
3. The token digest is the one of part 3, for both known answers.
4. A session that ended, that expired, of another run, of another port
   or of a user who is not active opens nothing.
5. Signing in again ends the session the browser came with, in the same
   batch, with an event of its own.
6. Every row of the tables of parts 5 and 6 is a test, and the order is
   tested.
7. Every point of part 9 is shown by the gate.
8. A batch that fails on D1 leaves nothing behind, and the person is not
   signed in.
9. The function that answers `GET` and `HEAD` cannot change anything, by
   its bounds.
10. Each planted defect failed what the table names.
11. The module is within the budget. The review request says its size
    before and after.
12. The migrations, the catalogue, the readers, the store, the ports and
    the store in memory are unchanged, except for part 1 and for what
    part 2 allows in `store.rs`.
13. The documents of the table say what is built.
14. Continuous integration passes all eight gates on the commit that is
    handed in.

## Prohibited shortcuts

- Do not read a body before check 2, and do not read one to its end
  without the count.
- Do not accept a form that the grammar refuses, and do not use a reader
  that replaces bytes.
- Do not keep the key in a cookie "for the transition". A browser that
  was signed in signs in again.
- Do not look up the user before the batch of sign-in, and do not read
  the database again after it to learn the outcome.
- Do not run the statements of a change one by one on D1.
- Do not let a `GET` start, end or touch a session.
- Do not write a session token, a key or a field of a form into a log,
  an error message or a `Debug` form. The one exception is the rendered
  page of part 7, which holds the key by design.
- Do not take the address of a redirect, or anything written into a
  page, from the request. The name of the person comes from the
  directory, the key from the configuration.
- Do not build a part of unit 002-04 because it is near: no button to
  sign out, no closing sentence, no new page of a refusal.
- Do not raise the budget, and do not commit a planted defect.

## Risks

| Risk | What to do |
|---|---|
| The interface for Rust returns something else for a batch than claims 76 and 77 say: another number of results, no rows for the last, or no error for a batch that failed | Stop and ask, with what it returned. The design of a change rests on it |
| The runtime gives the Worker no way to stop reading a body after a count | Stop and ask. Do not read the body whole and measure it afterwards |
| The random source needs a setting outside `Cargo.toml` | Stop and ask |
| The module is above the budget | Stop and ask, with the sizes of the parts |
| Reading or changing the local database while the server runs disturbs the server | Arrange the gate so that it does so between two stops, with the same key for both starts where point 10 needs it. Say so |
| A test or a gate other than the rule of part 7 refuses `POST`, a form, a hidden field or a button | Stop and ask. Do not loosen a rule |
| A browser adds a field to the form, or sends a `Content-Type` with a parameter | The reader ignores the parameter. A field that a browser adds is a finding: ask |
| The interim pages of part 5 tempt a test to hold their words | Hold the status and the label. Unit 002-04 changes the words |

## What the reading found

This handoff was read once by a reader that did not write it, against
the RFC, the decision records and the code, before it was handed over.
It changed in these places:

| Found | What was changed |
|---|---|
| The answer "Not found" for a person who is signed in was written as a reading of the RFC, and was a change of it: the RFC said 403, and a test of 0.1.0 holds 403 on purpose | The owner decided it on 2027-01-01, and the RFC says so |
| A test that every page test calls refuses a form on any page, and its file was outside the change scope | Part 7 says what the rule becomes |
| Three planted defects named a check that could pass with the defect in: the name of the cookie without its port, a `GET` that starts a session, a body that is not counted | Points 1, 12 and 16 of part 9, and the type that counts |
| Points of part 9 counted sessions and events absolutely, in a database that several runs share | They speak of what is new |
| "No `Debug` form holds the key" cannot hold for the rendered page | Part 7 says which values show it and why they may |
| The grammar left `a=b=c` and a stated length like `+5` open | Part 5 |
| Three sentences outside the pages become untrue | Part 7 gives their words |

The reader computed the four digests of part 3 again and found them
equal, and found that point 20 follows from the order of the texts of a
change. It did not run anything: what the runtime does with a body in
pieces, and what a batch returns to Rust, are this unit's to show.

## Evidence for the review request

The form is `rfcs/templates/review-request.md`. It contains:

- the summary lines of the gates that were run before the pushes, with
  the guard's report, and the run of continuous integration on the
  commit that is handed in; the number of tests and of checks of the
  `e2e` gate, before and after;
- what the platform's `batch` returned from Rust, as the gate saw it:
  for a batch that applied, for one that applied nothing, and for one
  that failed;
- the size of the module before and after, and the versions of the three
  dependencies;
- the list of tests added, and each existing expectation and each check
  of the gate that had to change, with the reason;
- for each planted defect: what was changed, every test and check that
  failed, with the line of the output that says so, and the checksum of
  the file before and after;
- by hand: signing in with the keyboard only, in both languages; and
  pictures of the page that offers to sign in, in both languages, at the
  widths 320, 640, 1024 and 1280 pixels, in the light and the dark
  scheme at 320 and 1280, with the measured width of the document
  against the width of the window;
- for each acceptance criterion, the test, the check or the picture that
  shows it;
- for criterion 12, the output of `git diff --stat` over the unit;
- every name of this handoff that you changed, and every decision it
  left open, with how it was taken.
