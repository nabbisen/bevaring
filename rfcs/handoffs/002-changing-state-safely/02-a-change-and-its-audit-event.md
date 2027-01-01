# Handoff 002-02 — A change and its audit event

**RFC.** [RFC 002, Changing state safely](../../accepted/002-changing-state-safely.md).
**Unit.** `002-02`: U2 of the RFC.
**Depends on.** Unit 003-01. The reader of a statement's key, which it
built, is extended here and not loosened.
**Builds on.** The correction of
[ADR 0015](../../../docs/src/adr/0015-a-change-and-its-audit-event-are-one-batch.md#corrections)
of 2026-12-30, which the owner confirmed on that day: part 4.

## Purpose

After this unit the database can hold sessions and the audit record of
the control plane, and the store can apply a change together with its
audit event as one atomic batch, on SQLite. No address uses it yet: the
Worker that this unit leaves behind answers every request as the Worker
of today does. What can be shown is shown by tests on SQLite, with the
same migration files that the Worker's database gets.

## Background

**The form of a change** is in the RFC, under
[A change and its audit event](../../accepted/002-changing-state-safely.md#a-change-and-its-audit-event):
the event first, as one `INSERT … SELECT` whose condition is the
condition of the change; then statements that change rows only where
that event exists; then one statement that says whether it does. This
handoff gives the statements, the grammar that holds them to that form,
and the tests.

**Signing in can end a session**, the one the request came with. So the
batch of signing in has two events, and the second waits for the first:
when the person may not sign in, nothing is ended. This handoff calls an
event with the statement that changes under it a **step**. Signing out
has one step, signing in has two.

**One list of parameters serves a whole batch.** A statement binds the
first *k* values of it, where *k* is the highest number the statement
names. The identifier of the first event is `?3` in every statement of
every change, so that a reader of the text can see that two statements
speak of the same event. Every change begins with the same four:

| | Holds |
|---|---|
| `?1` | The key: what the first event is looked up by. Here a user or a token digest. In the data plane it will be the tenant |
| `?2` | The instant of the request |
| `?3` | The identifier of the first event |
| `?4` | The reference of the request |

**What was tried before this handoff was written**, by the architect, on
2026-12-30. None of it is part of the product.

- *On SQLite*, with migration `0001` and the migration below: the two
  batches and the reading statement of this handoff, over 6,000
  generated states with users that are active and not, sessions that
  live, ended or expired, and events of earlier requests. Signing out
  applied in 1,076 of them and signing in in 2,360, of which 257 ended
  another session; 2,911 batches were given an identifier that existed
  and failed as a whole. In every state the events and the rows were
  exactly the expected ones; each statement that changes, run alone,
  changed nothing.
- *In the pinned local runtime*, through its interface for JavaScript:
  the same texts as batches. The results are claims 82 to 88 of the
  [validation record](../../../docs/src/design/validation.md). What
  matters for you: a statement that names `?3` and no lower number takes
  three values, and the database refuses a statement that is given
  fewer or more values than its highest number.
- *A reader of the grammar below*, written as a prototype: it passed the
  two changes and refused 111 changes made for it, each for the rule
  it was made for. Two of them the types of part 4 exclude: a step
  without a statement that changes, and a step with two.
- *Two independent readings* of the migration, the statements and the
  reader, by a reader that did not write them. What they found and what
  was changed is under [What the readings found](#what-the-readings-found).

That the interface for Rust does what the interface for JavaScript did
is shown by unit 002-03, where a request reaches a batch. **This unit
adds nothing that the Worker runs.**

## Requirements served

- [SEC-AUD-01](../../../docs/src/requirements/security.md): an audit
  event for every change, in the same transaction.
- [SEC-AUTH-03](../../../docs/src/requirements/security.md): sessions
  that the server can end. This unit builds the table and the
  statements; units 002-03 and 002-04 build what uses them.
- Exit criterion 8 of milestone 0.2.0, for the part that is the
  database.

## Change scope

- `migrations/0002_sessions.sql`: new.
- `bevaring-core`: three identifiers in `id.rs`; a new module `session`.
- `bevaring-backend`: `ports.rs`, `testing.rs` and their tests.
- `bevaring-platform-cloudflare`: `sql.rs`, `row.rs`, `store.rs`,
  `test_support.rs`, and the tests under `sql/` and `store/`.
- `tools/seed.py`.
- The documents named under [Documentation updates](#documentation-updates).

## Non-change scope

- `bevaring-gateway`, `bevaring-ui`, `bevaring-i18n`: nothing. No
  address, no page, no cookie, no word.
- `crates/platform-cloudflare/src/d1.rs`: nothing. The binder learns to
  run a batch in unit 002-03, where the end-to-end gate runs it. Code
  for the platform that no test can run is not written here.
- The nine statements of today and the reader of their key: no text and
  no rule changes. The grammar of reading statements gets no new form.
- `migrations/0001_foundation.sql`: frozen.
- No dependency is added, in Rust or in the tools.

## Required implementation

### Part 1. Migration `0002`

The file is `migrations/0002_sessions.sql`, with this content. The
comments may be reworded; the statements may not, without asking.

```sql
-- Bevaring schema, migration 0002: sessions and the audit record of the
-- control plane.
--
-- The planes and the rules of migration 0001 hold here as well.
--
-- An audit event is never changed, removed or replaced. No statement of
-- the catalogue does it, and the three triggers below refuse it. They stop
-- a mistake of the application, and not a person with the database's own
-- console (docs/src/design/security.md).

-- plane: reference
CREATE TABLE sign_in_method (
    method TEXT NOT NULL PRIMARY KEY
) STRICT, WITHOUT ROWID;

INSERT INTO sign_in_method (method) VALUES ('development');

-- plane: reference
CREATE TABLE session_end_reason (
    reason TEXT NOT NULL PRIMARY KEY
) STRICT, WITHOUT ROWID;

INSERT INTO session_end_reason (reason) VALUES
    ('signed_out'),
    ('replaced');

-- plane: reference
CREATE TABLE directory_event_type (
    event_type TEXT NOT NULL PRIMARY KEY
) STRICT, WITHOUT ROWID;

INSERT INTO directory_event_type (event_type) VALUES
    ('session.started'),
    ('session.ended');

-- plane: directory
-- A session of one person. The session token itself is stored nowhere:
-- token_digest is what a request is looked up by. A session whose
-- lifetime has passed is not marked; ended_at and end_reason are set
-- together, when the session is ended before that.
CREATE TABLE session (
    session_id     TEXT    NOT NULL PRIMARY KEY,
    -- 64 characters and 64 bytes: the functions for text stop at a zero
    -- byte, and the length in bytes does not.
    token_digest   TEXT    NOT NULL UNIQUE CHECK (
                       length(token_digest) = 64
                       AND length(CAST(token_digest AS BLOB)) = 64
                       AND token_digest NOT GLOB '*[^0-9a-f]*'),
    user_id        TEXT    NOT NULL REFERENCES app_user (user_id),
    sign_in_method TEXT    NOT NULL REFERENCES sign_in_method (method),
    started_at     INTEGER NOT NULL,
    expires_at     INTEGER NOT NULL,
    ended_at       INTEGER,
    end_reason     TEXT    REFERENCES session_end_reason (reason),
    CHECK (expires_at > started_at),
    CHECK ((ended_at IS NULL) = (end_reason IS NULL)),
    CHECK (ended_at IS NULL OR ended_at < expires_at)
) STRICT, WITHOUT ROWID;

-- plane: directory
-- The audit record of the control plane. No column but event_type is a
-- foreign key: an event outlives the person and the thing it names.
-- detail is a JSON object with no white space between its parts, as
-- json() writes it, and nothing after it.
CREATE TABLE directory_audit_event (
    event_id          TEXT    NOT NULL PRIMARY KEY,
    occurred_at       INTEGER NOT NULL,
    event_type        TEXT    NOT NULL REFERENCES directory_event_type (event_type),
    actor_user_id     TEXT    NOT NULL,
    target_id         TEXT    NOT NULL,
    request_reference TEXT    NOT NULL,
    detail            TEXT    NOT NULL CHECK (
                          json_valid(detail) AND json_type(detail) = 'object'
                          AND detail = json(detail))
) STRICT, WITHOUT ROWID;

CREATE TRIGGER directory_audit_event_is_not_changed
BEFORE UPDATE ON directory_audit_event
BEGIN
    SELECT RAISE(ABORT, 'an audit event is never changed');
END;

CREATE TRIGGER directory_audit_event_is_not_removed
BEFORE DELETE ON directory_audit_event
BEGIN
    SELECT RAISE(ABORT, 'an audit event is never removed');
END;

-- INSERT OR REPLACE removes a row without running the trigger above.
CREATE TRIGGER directory_audit_event_is_not_replaced
BEFORE INSERT ON directory_audit_event
WHEN EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = NEW.event_id)
BEGIN
    SELECT RAISE(ABORT, 'an audit event is never replaced');
END;
```

What follows from it, each held by a test of part 7:

- The three vocabularies are tables, as in `0001`. A value that is not
  in its table is refused by the foreign key.
- A token digest is 64 characters of `0` to `9` and `a` to `f`, **and 64
  bytes**. The functions for text stop at a zero byte, so the length in
  characters alone would accept a digest with a zero byte and anything
  after it. `TokenDigest` of part 2 accepts exactly the same texts.
- A session is ended with a time and a reason, or with neither, and
  before its lifetime has passed: afterwards it is over by the time.
- **An end may lie before the start**, and that is on purpose. Two
  machines have two clocks, some milliseconds apart, and signing out
  right after signing in must not fail for it. For the same reason the
  reading statement of part 4 does not ask whether a session has
  started.
- A detail is a JSON object with no white space between its parts, and
  nothing after it: what `json_object` gives. A text with a zero byte
  and more after it is refused. The check does not make the object
  unique: a number may be written in two ways, and a name may stand
  twice.
- The third trigger also refuses an `INSERT` that would have been
  ignored, and an identifier that a batch uses twice. Both end the batch
  with an error. Part 4 uses this on purpose, once: for an identifier
  that is not new.

`tools/seed.py` removes the rows of `session` before those of
`app_user`. It does not name the audit record, and cannot empty it.
`tools/dev.py reset` removes the whole local database, as today.

### Part 2. The words of the domain

In `bevaring-core`:

- `id.rs`, by the macro that is there: `SessionId`, `AuditEventId` and
  `RequestReference`. The three are kept apart by their types because
  a change carries all three, and each is a UUID.
- A new module `session`:
  - `TokenDigest`: 64 characters of `0` to `9` and `a` to `f`. It is
    made from a text and refuses every other text; it gives its text
    back. It is not a secret and may be printed: it does not lead back
    to a session token.
  - `SignInMethod`, with the one value `Development`, its stored name
    `development`, and the list of all values.

The reasons of an end and the types of an event are not types of the
domain yet. They are written in the statements, and the vocabulary
tables refuse a misspelling when the statement runs. They become types
with the first code that reads them.

Nothing here computes a digest or makes a session token. That is unit
002-03.

### Part 3. The ports

In `bevaring-backend`, `ports.rs`:

```rust
/// What the application knows after it asked for a change.
///
/// There is a third case, and it is the error: then it is not known
/// whether the change happened.
#[must_use]
pub enum ChangeOutcome {
    /// The change and its audit event exist.
    Applied,
    /// Nothing was changed, and there is no audit event.
    NothingChanged,
}

/// What every change carries of the request that asked for it.
pub struct ChangeStamp {
    /// The instant of the request.
    pub at: Timestamp,
    /// The identifier of the audit event, made new for this request.
    pub event: AuditEventId,
    /// The reference of the request.
    pub reference: RequestReference,
}

/// A session to start.
pub struct SessionStart {
    pub user: UserId,
    pub method: SignInMethod,
    pub session: SessionId,
    pub digest: TokenDigest,
    pub expires_at: Timestamp,
    pub stamp: ChangeStamp,
    /// The session the request came with, if it came with one.
    pub replaces: Option<Replacement>,
}

/// A session that ends because another starts in its place.
pub struct Replacement {
    pub digest: TokenDigest,
    /// The identifier of the audit event of that end.
    pub event: AuditEventId,
}

/// A session to end.
pub struct SessionEnd {
    pub digest: TokenDigest,
    pub stamp: ChangeStamp,
}
```

`Directory` gets one method, which reads:

```rust
/// The user of the session with this token digest, when the session
/// lives at `at`: it has not ended, it has not expired, and its user is
/// active. `None` for every other digest.
fn session_user(&self, digest: &TokenDigest, at: Timestamp)
-> impl Future<Output = Result<Option<UserId>, PortError>>;
```

**Corrected after the review, on 2027-01-01.** The comment above reads
as if a session lived only while its user is active. The two are two
conditions, as contract point 3 has them. A session **lives** when it has
not been ended and its lifetime has not passed. `session_user` asks in
addition whether its user is active; signing out does not, so the session
of a person who is no longer active can still be ended. The development
team saw the difference and wrote the comments of `ports.rs` this way.

A new trait holds what changes:

```rust
/// The changes of the control plane. Each is one atomic batch with its
/// audit event.
pub trait DirectoryChanges {
    /// Starts a session for a user who is active. When the request came
    /// with a session that lives, that session ends, with the reason
    /// `replaced` and an event of its own.
    /// `NothingChanged`: the user does not exist or is not active.
    fn start_session(&self, start: &SessionStart)
    -> impl Future<Output = Result<ChangeOutcome, PortError>>;

    /// Ends a session that lives, with the reason `signed_out`.
    /// `NothingChanged`: no session with this digest lives.
    fn end_session(&self, end: &SessionEnd)
    -> impl Future<Output = Result<ChangeOutcome, PortError>>;
}
```

Why two traits: the code that answers `GET` and `HEAD` is bound to the
reading traits, as `handler::handle` is today, and so has no way to
change anything (invariant 1 of the RFC). Unit 002-03 relies on it.

The derives and the documentation of the fields are yours. A name that
reads badly in the code is yours to change; say so in the review
request.

`MemoryStore` of `testing.rs` implements both. It holds sessions, and no
audit events: no port reads an event. It gets what a test needs to
arrange a state: a session that ended, one that expired.

### Part 4. The catalogue

**A text that changes is never a `Statement`.** `Statement` stays the
type of a reading statement, and `Query` stays what is built from one.
A change is another type, so that a text that changes cannot become a
query:

```rust
/// One step of a change.
pub(crate) struct Step {
    /// Fails the batch when the identifier of the event is not new.
    pub(crate) new: Bound,
    /// The audit event, inserted under the condition of the change.
    pub(crate) event: Bound,
    /// The statement that changes, where the event exists.
    pub(crate) change: Bound,
}

/// A text with the number of parameters it binds: the highest number it
/// names.
pub(crate) struct Bound {
    pub(crate) sql: &'static str,
    pub(crate) parameters: usize,
}

/// A named change: its steps, in the order of the batch.
pub(crate) struct ChangeForm {
    pub(crate) name: &'static str,
    pub(crate) plane: Plane,
    pub(crate) steps: &'static [Step],
}

/// A change of the catalogue with its parameters, ready to be applied.
pub struct Change { /* a form and its parameters */ }
```

A step has one statement that changes, by its type. A change that needs
two under one event asks for it, with the reason.

- `Change` gives its name, its plane, and the texts of its batch in
  order, each with the parameters it binds: for every step its three
  texts, and at the end the outcome of its plane.
- A `Change` is built only by a function of the catalogue, as a `Query`
  is. The two of this unit are `session_start(&SessionStart)` and
  `session_end(&SessionEnd)`.
- The number in a `Bound` is written down and not computed: the product
  does not read SQL. A test compares it with the text.
- The list of all changes stands beside `ALL`.

**The reading statement**, `session_user`, of the directory. `?1` is the
token digest and `?2` the instant:

```sql
SELECT s.user_id AS user_id FROM session AS s JOIN app_user AS u ON u.user_id = s.user_id WHERE s.token_digest = ?1 AND s.ended_at IS NULL AND s.expires_at > ?2 AND u.status = 'active'
```

It is a sentence of the grammar of unit 003-01 as it stands. Its key is
`token_digest`, and its tie is the user.

**The outcome of the directory**, one constant, the last text of every
change of the plane:

```sql
SELECT EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3) AS applied
```

**"The identifier is new"**, the first text of every step. It selects
the event with the identifier of its step and inserts it again, which
the database refuses. So it does nothing when the identifier is new, and
**fails the whole batch** when an event with it exists already: from an
earlier request, or from an earlier step of the same batch. For the
event `?3`:

```sql
INSERT INTO directory_audit_event (event_id, occurred_at, event_type, actor_user_id, target_id, request_reference, detail) SELECT e.event_id, e.occurred_at, e.event_type, e.actor_user_id, e.target_id, e.request_reference, e.detail FROM directory_audit_event AS e WHERE e.event_id = ?3
```

and the same text with `?9` for the second step of signing in.

Why it is there: a guard asks whether an event with an identifier
exists. Without this text, an identifier that was used before would
satisfy the guard of a batch whose own event was not inserted, and the
statement would change a row with no event of its batch. The first
reading of this design did exactly that, by signing out twice with one
identifier. An identifier is made new for every request, so this text
fails only when something is broken; then the batch fails, and the
person is told that it is not known whether it was done.

**The change `session_end`.** `?1` the token digest, `?2` the instant,
`?3` the event, `?4` the reference. One step: the text above, then

```sql
-- the event
INSERT INTO directory_audit_event (event_id, occurred_at, event_type, actor_user_id, target_id, request_reference, detail) SELECT ?3, ?2, 'session.ended', s.user_id, s.session_id, ?4, json_object('reason', 'signed_out') FROM session AS s WHERE s.token_digest = ?1 AND s.ended_at IS NULL AND s.expires_at > ?2

-- the change
UPDATE session SET ended_at = ?2, end_reason = 'signed_out' WHERE token_digest = ?1 AND EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3)
```

**The change `session_start`.** `?1` the user, `?2` the instant, `?3`
the event of the start, `?4` the reference, `?5` the session, `?6` its
token digest, `?7` its end, `?8` the method of sign-in, `?9` the event
of the replacement, `?10` the token digest the request came with. `?9`
and `?10` are `NULL` when the request came with none. Two steps, each
after its "the identifier is new":

```sql
-- step 1, the event
INSERT INTO directory_audit_event (event_id, occurred_at, event_type, actor_user_id, target_id, request_reference, detail) SELECT ?3, ?2, 'session.started', u.user_id, ?5, ?4, json_object('method', ?8) FROM app_user AS u WHERE u.user_id = ?1 AND u.status = 'active'

-- step 1, the change
INSERT INTO session (session_id, token_digest, user_id, sign_in_method, started_at, expires_at) SELECT ?5, ?6, ?1, ?8, ?2, ?7 WHERE EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3)

-- step 2, the event
INSERT INTO directory_audit_event (event_id, occurred_at, event_type, actor_user_id, target_id, request_reference, detail) SELECT ?9, ?2, 'session.ended', ?1, s.session_id, ?4, json_object('reason', 'replaced') FROM session AS s WHERE s.token_digest = ?10 AND s.ended_at IS NULL AND s.expires_at > ?2 AND (s.session_id > ?5 OR ?5 > s.session_id) AND EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?3)

-- step 2, the change
UPDATE session SET ended_at = ?2, end_reason = 'replaced' WHERE token_digest = ?10 AND EXISTS (SELECT 1 FROM directory_audit_event WHERE event_id = ?9)
```

So the batch of signing in is seven texts: new `?3`, event, change, new
`?9`, event, change, outcome. The second "new" stands after the first
event, so that two identifiers that are one are found as well.

The test `(s.session_id > ?5 OR ?5 > s.session_id)` of the second event
says that the session to replace is not the one just started. It is
written with the two forms the grammar has. Without it, a request that
came with the very token the server is about to make would end its own
new session.

Each text is one line in the catalogue, as the statements of today are;
the comments above are not part of it.

**The actor of both events of signing in is the person who signs in.**
The session that is replaced is the one whose token the request holds;
whose it is, the statement does not ask. In this milestone it is always
the same person's: a run has one development user, and a session does
not outlive its run. Real sign-in decides again what is recorded when it
is not.

### Part 5. The reader of a text that changes

The reader of unit 003-01 reads reading statements. A second reader, in
the tests of the catalogue, reads every change. It knows the forms
below and refuses every other text, **before** any rule is asked.

```text
new     = "INSERT" "INTO" table "(" name { "," name } ")"
          "SELECT" reference { "," reference }
          "FROM" table "AS" alias
          "WHERE" alias "." "event_id" "=" parameter
event   = "INSERT" "INTO" table "(" name { "," name } ")"
          "SELECT" item { "," item }
          "FROM" table "AS" alias
          "WHERE" condition [ "AND" guard ]
change  = "UPDATE" table "SET" name "=" plain { "," name "=" plain }
          "WHERE" name "=" parameter "AND" guard
        | "INSERT" "INTO" table "(" name { "," name } ")"
          "SELECT" plain { "," plain }
          "WHERE" guard
outcome = "SELECT" guard "AS" "applied"
guard   = "EXISTS" "(" "SELECT" "1" "FROM" table
          "WHERE" "event_id" "=" parameter ")"
item    = reference | parameter | type
        | "json_object" "(" text "," plain ")"
plain   = parameter | text
```

`condition`, `reference`, `table`, `alias`, `name`, `parameter` and
`text` are those of the grammar of unit 003-01, with its notes on where
a piece ends and what a space is. Two things are new:

- A `type` is `'`, a name, `.`, a name, `'`: the type of an event. The
  reader of reading statements does not know this piece and goes on
  refusing it.
- In an event, the `condition` ends before an `AND` that is followed by
  `EXISTS`. So a guard stands only at the very end of an event, and
  never inside parentheses or beside an `OR`.

**The reader reads what is run.** It takes the texts that a `Change`
gives, in their order: the same list that the store hands to the
database. It cuts that list into steps of three and the outcome, and a
list that cannot be cut so is refused for Grammar. It does not reach the
texts of a `ChangeForm` by a way of its own. The prototype of this
handoff did, and the second reading ran a text through it that the
reader had never seen.

The rules, in this order. The reader names the first one a change
breaks.

1. **Grammar.** Every text of the change is a sentence of its form, and
   a change has at least one step. Two texts are held to the letter: the
   outcome is the constant of its plane, and a "new" is the text of
   part 4 with a parameter in the place of `?3`.
2. **Names.**
   - An event inserts into the audit record of its plane and names every
     column of it, once; it has as many items as names. A `type` stands
     where the name is `event_type`, and `json_object` where it is
     `detail`, and neither stands anywhere else.
   - The table an event reads is a table of the schema and no audit
     record. Its alias is no table and no key word. Every reference of
     the event is `alias.column`, with a column of that table.
   - The table of a statement that changes is a table of the schema and
     **no audit record**. The names it sets or inserts are columns of
     it, each once, and it has as many values as names. The key of an
     `UPDATE` is a column of it.
   - The table of every guard is the audit record of the plane.
3. **Key.** The first test of an event's condition is
   `alias.column = parameter`, and the key of an `UPDATE` is a column,
   where the column is **a key of its table by itself**: its primary key
   or a `UNIQUE` column, alone. So an event inserts one row or none, and
   an `UPDATE` changes one row or none. An `UPDATE` does not set the
   column it is keyed by.
4. **Batch.**
   - The "new" of a step names the parameter that its event inserts as
     `event_id`.
   - The first event has no guard. It inserts `?3` as `event_id`, and
     its key is compared with `?1`.
   - Every event inserts `?2` as `occurred_at` and `?4` as
     `request_reference`, and a parameter as `event_id` that no other
     event of the change inserts.
   - Every event after the first ends with the guard of `?3`: it waits
     for the first.
   - The guard of the statement that changes names the event of its own
     step.
   - An `UPDATE` has the table, the key column and the key parameter of
     the event of its step: it changes the row the event was decided on.

**Why this holds the invariant.** A statement that changes has one
`WHERE`, and it ends with `AND guard` or is the guard: no `OR` and no
parentheses can stand beside it, so the statement touches nothing unless
an event with the identifier of its step exists. That event is the one
this batch inserted: had one existed before the step, its "new" would
have failed the batch. An event is an `INSERT` with no clause for
a conflict, and `UPDATE`, `DELETE`, `REPLACE` and `ON CONFLICT` are no
words of a form that may name an audit record. As for reading
statements, this is an argument about how SQLite reads these sentences,
and not a proof; the contract tests of part 7 stay.

**Refused, each for the rule it stands under.** `E` and `C` are the
event and the change of `session_end`; `E1`, `C1`, `E2`, `C2` those of
`session_start`; `G3` is the guard of `?3`. Each line is one example;
"→" reads "replaced by".

*Grammar*

| In | The text |
|---|---|
| `C` | without ` AND G3` |
| `C` | `AND G3` → `OR G3`; → `AND (G3 OR ?2 IS NULL)`; → `AND NOT G3`; → `AND G3 OR ?1 IS NULL`; → `AND G3 AND ended_at IS NULL` |
| `C` | without `token_digest = ?1 AND ` |
| `C` | `token_digest = ?1` → `token_digest > ?1`; → `token_digest = token_digest`; → `?1 = ?1`; → `token_digest IN ('a', 'b')` |
| `C` | inside the guard: `event_id = ?3` → `event_id = ?3 OR ?3 IS NULL`; → `event_id > ?3`; → `event_id = event_id`; → `request_reference = ?3` |
| `C` | the guard reads `directory_audit_event AS e`; the guard is `EXISTS (SELECT 1)`; `EXISTS (` → `NOT EXISTS (` |
| `C` | `UPDATE session` → `UPDATE OR REPLACE session`; → `UPDATE session AS s`; a `FROM app_user AS u` before `WHERE` |
| `C` | `ended_at = ?2` → `ended_at = started_at`; → `ended_at = (SELECT 1)` |
| `C` | with ` RETURNING session_id` at the end; with `; DELETE FROM session` at the end; in lower case |
| a change | `DELETE FROM session WHERE token_digest = ?1 AND G3` |
| a change | `REPLACE INTO session (session_id) SELECT ?5 WHERE G3`; the same with `INSERT OR REPLACE INTO` |
| a change | `INSERT INTO session (session_id) VALUES (?5)`; `… SELECT ?5` with no `WHERE`; `… SELECT ?5 WHERE G3 ON CONFLICT (session_id) DO NOTHING` |
| a change | `INSERT INTO session (session_id) SELECT s.session_id FROM session AS s WHERE G3`; `INSERT INTO session SELECT ?5 WHERE G3` |
| `E` | `INSERT INTO` → `INSERT OR REPLACE INTO`; → `REPLACE INTO` |
| `E` | with ` ON CONFLICT (event_id) DO UPDATE SET detail = '{}'` at the end; with ` ON CONFLICT DO NOTHING` |
| `E` | without `FROM` and `WHERE`; without `WHERE` |
| `E` | a `JOIN app_user AS u ON u.user_id = s.user_id`; `FROM session AS s, app_user AS u`; `FROM session s` |
| `E` | `SELECT ?3,` → `SELECT DISTINCT ?3,`; an item `(SELECT user_id FROM app_user)` |
| `E` | `json_object('reason', 'signed_out')` → the same object written as a text in quotes; → `json_object('reason', s.token_digest)`; → `json_object(?1, 'signed_out')`; → `json_group_array(s.token_digest)` |
| `E` | `'session.ended'` → `'session ended'` |
| `E` | with ` UNION SELECT …` at the end; with ` LIMIT ?5` |
| `E` | the guard at the start of the condition; a test after the guard |
| `E2` | `(s.session_id > ?5 OR ?5 > s.session_id)` → `s.session_id <> ?5` |
| the outcome | `SELECT 1 AS applied`; `?3` → `?1`; `EXISTS` → `NOT EXISTS`; `AS applied` → `AS done` |
| a "new" | `INSERT INTO` → `INSERT OR IGNORE INTO`; with ` AND e.occurred_at = ?2` at the end; `e.event_id = ?3` → `e.event_id > ?3`; it reads `session AS e`; the event in its place |
| the batch | no step at all |

*Names*

| In | The text |
|---|---|
| `E` | inserts into `session`; one column of the audit record and its item left out |
| `E` | reads `directory_audit_event` |
| `E` | `s.user_id` → `s.token_digest_x`; → `u.user_id`; → `user_id` |
| `E` | the type and the actor change places |
| `E` | `s.ended_at IS NULL` → `s.ended IS NULL` |
| `C` | `UPDATE directory_audit_event SET occurred_at = ?2 WHERE event_id = ?1 AND G3` |
| a change | `INSERT INTO directory_audit_event (event_id) SELECT ?1 WHERE G3` |
| `C` | `ended_at = ?2` → `ended = ?2`; `ended_at` set twice; `UPDATE sessions` |
| `C` | the guard reads `session` |
| a change | two names and one value |

*Key*

| In | The text |
|---|---|
| `E` | the key is the second test; `s.token_digest = ?1` → `s.user_id = ?1` (many sessions of one person) |
| `E` | `s.token_digest = ?1` → `s.token_digest > ?1`; → `s.token_digest = s.token_digest`; → `s.token_digest = 'abc'`; → `?1 = s.token_digest`; → `(s.token_digest = ?1 OR s.ended_at IS NULL)` |
| `C` | `token_digest = ?1` → `user_id = ?1` (every session of the person); → `sign_in_method = ?1` |
| `C` | `ended_at = ?2` → `token_digest = ?2`: it sets the column it is keyed by |

*Batch*

| In | The text |
|---|---|
| `session_end` | its "new" names `?4` |
| `session_start` | the "new" of step 2 names `?3`; the two change places |
| `C` | the guard names `?4` |
| `C` | `token_digest = ?1` → `token_digest = ?4`; → `session_id = ?1` |
| `E` | inserts `?4` as `event_id`; `?4` as `occurred_at`; `?3` as `request_reference`; `s.session_id` as `event_id` |
| `E` and `C` | both keyed by `?4` |
| `E` | with ` AND G3` at the end: the first event waits for itself |
| `E2` | without its guard; with the guard of `?9` |
| `E2` | inserts `?3` as `event_id` |
| `C2` | the guard names `?3` |
| `C1` | the guard names `?9` |
| `C2` | `token_digest = ?10` → `token_digest = ?6`: it would end the session that was just started |
| `E1` | `u.user_id = ?1` → `u.user_id = ?5` |

An example is refused for the rule it stands under, and for no earlier
one. When the reader as you build it names another rule for an example,
that is a question to the architect, not a reason to move the example.

**The tests of today that speak of every statement** speak of every text
of a change too: the names are unique over both lists; both lists are
complete; every change has a function that builds it; a text is one
plain statement; no text names a table of the other plane, and every
table a text names is one of its plane or of the reference; **the table
a statement changes is one of its plane and none of the reference**
(a vocabulary changes by a migration; refused, for example: an
`INSERT INTO session_end_reason` under the guard); over the texts of a
change the numbers of the parameters are 1 to the number of
values without a gap, and the number in each `Bound` is the highest
number of its text.

**Every reading statement of the directory names its key.** The test
that holds the directory to the user holds `session_user` to the token
digest, and names it, as the test of the account scope names the
statements of the whole tenant. Its first value is the digest that was
given.

The first comment of `sql/tests.rs` says that no database is involved in
that file. The reader of unit 003-01 made that untrue: it reads the
schema from a migrated database. Correct the comment.

The readers may each live in a file of their own under `sql/tests/`. If
you move the reader of unit 003-01, move it without changing it.

### Part 6. The store

- A second trait beside `Database`, for a database that can apply a
  change: it runs the texts of the change in order as **one atomic
  unit**, all or none, and returns the rows of the last. The name is
  yours.
- In this unit it is implemented for the SQLite database of the tests
  only: one transaction, each text bound with the values the `Change`
  gives for it, and every error undoes the whole.
- `SqlStore` implements `session_user` on a `Database`, and
  `DirectoryChanges` on a database that can apply a change. It builds
  the `Change`, hands it over, and reads the outcome: **exactly one row,
  whose `applied` is 1 or 0**. Everything else is an error, and so is
  every failure of the database. An error means that the outcome is not
  known.
- `SqlStore` still holds no SQL and makes no decision.

### Part 7. The tests

| Level | Where | Proves |
|---|---|---|
| The reader | `sql/tests`, part 5 | The two changes pass. Every example of part 5 is refused for its rule |
| The catalogue | `sql/tests` | The tests of today over both lists, as part 5 says |
| The schema | `store/tests/schema.rs` | See below |
| Contract | `store/tests`, a new file | See below |
| The directory with other people in it | `store/tests`, a new file | See below |
| The two stores | `store/tests/equivalence.rs` | Over generated sequences of starting, ending and looking up: `MemoryStore` and `SqlStore` give the same outcomes and the same users |
| The domain | `core`, `session/tests.rs` | What `TokenDigest` accepts and refuses; the stored name of the method |

**The schema.** The tests of today over every table hold for the new
ones (plane, `STRICT`). New:

- Each of the three triggers refuses, and the row is as it was: an
  `UPDATE`; a `DELETE`; and, each alone, `INSERT OR REPLACE`,
  `REPLACE`, an `INSERT` with `ON CONFLICT … DO UPDATE`, and
  `INSERT OR IGNORE`, of an identifier that exists.
- The database accepts exactly the token digests that `TokenDigest`
  accepts, by the method of the test for slugs. Among the candidates:
  64 digits, a zero byte and more after it; 64 bytes with a zero byte
  among them; 64 characters that are not 64 bytes; 63 and 65 digits; an
  upper-case letter.
- Refused: a session with an end and no reason; with a reason and no
  end; with a lifetime that does not end after its start; with an end
  at or after the end of its lifetime. Accepted: a session that ended
  at its start, and one that ended before it.
- A method, a reason and an event type that are not in their tables are
  refused, and so is a session of a user who does not exist.
- Refused as a `detail`: a text that is no JSON; a JSON array; an object
  with spaces in it; an object, a zero byte and more after it.
  Accepted: an object with two facts and no white space.
- The stored names of the methods are the names of the domain.

**The contract**, over generated states: users that are active and not;
for each, any number of sessions that live, that ended for each reason,
and that expired; an instant that lies before, at and after the end of a
lifetime. For signing out, for signing in without a session, and for
signing in with a session that lives, that does not, and that is
somebody else's:

1. The outcome is `Applied` exactly when the handoff's condition holds:
   for signing out, the session lives; for signing in, the user is
   active.
2. With `Applied`, the audit record has exactly the new events that
   belong to it, with every column as specified, and the rows of
   `session` differ from before in exactly the rows that belong to it.
   With `NothingChanged`, the whole database is as it was.
3. A session that was ended is not found by `session_user`; the new one
   is. `session_user` finds a session exactly when it lives and its user
   is active, and gives that user. **At the instant of its end a session
   no longer lives.**
4. The same change again, with a new event identifier, at a later
   instant: `NothingChanged` for signing out. For signing in, a second
   session; say so in the test, it is the stated exception of the RFC.
5. **Each text that changes, run alone** with the values of its change,
   on every generated state: nothing is changed. The second event of
   signing in, run alone: nothing is inserted.
6. **An identifier that is not new fails the batch, whatever the state
   is**, and the database is as it was. The generated states hold events
   of earlier requests for this. For signing out: the identifier of any
   event that exists, also when no session with the digest lives, and at
   another instant than that event's. For signing in: the same for the
   first identifier, and for the second also when the user is not
   active or the request came with no session that lives; and the two
   identifiers being one, for a user who is active.
7. A batch that fails for another reason leaves nothing: a token digest
   that exists already; a method that is not in its table.
8. A request that comes with the very digest that is to be stored: the
   person is signed in, the new session lives, and there is one event.
9. A database that answers the outcome with no row, with two rows, or
   with a value that is neither 0 nor 1, is an error and not an outcome.
   A double of the database is enough for this.

**The directory with other people in it.** This is the decision that the
review of unit 003-01 left to this handoff: the directory gets a proof
by non-interference, as the data plane has with two tenants. Every
reading statement of the directory and every change, for one person,
gives the same rows and the same outcome, and leaves the same rows of
that person, **whether or not other people exist in the same database**:
other users, their memberships in the same organizations and in others,
and their sessions. After a change, every row of the other people is as
it was. A test holds that the probes cover every reading statement and
every change of the directory, as the test of the data plane does.

**Added after the review, on 2027-01-01.** The changes of the proof come
with the person's own tokens, and with one that no session has. A sign-in
that comes with another person's token ends that person's session, on
purpose (see [What the readings found](#what-the-readings-found)); "every
row of the other people is as it was" is not said of it, and no probe
asks it.

The reason to build it now, although both planted defects of unit 003-01
were caught by tests of meaning: those tests hold the statements that
somebody thought of. This one holds every statement that is added later,
without anybody remembering it.

**Planted defects.** Each is put into the real file, alone; the tests
are run and seen to fail; the file is restored, with its checksum before
and after. None is ever committed.

| | Planted | Must fail |
|---|---|---|
| a | In `session_end`, the change without ` AND EXISTS (…)` | The reader, for Grammar. Contract point 5 |
| b | In `session_end`, the event without `AND s.ended_at IS NULL` | Contract points 1 and 2. Say whether the reader passes it: it should, the condition of an event is its meaning |
| c | In `session_start`, the second event without its guard | The reader, for Batch. Contract point 2, for a user who is not active and a request that came with a session that lives |
| d | In `session_start`, the second change keyed by `?6` | The reader, for Batch. Contract points 2 and 3 |
| e | In `session_user`, each alone: without `AND u.status = 'active'`; without `AND s.ended_at IS NULL`; without `AND s.expires_at > ?2` | Contract point 3, each time |
| f | In `session_user`, the tie → `u.status = 'active'` | The reader of unit 003-01, for Tie. The directory with other people in it |
| g | In the migration, each trigger removed, one at a time | The schema test of that trigger |
| h | In the migration, the `CHECK` of the token digest removed; then, alone, the `CHECK` of the end inside the lifetime | The schema test of each |
| i | In `SqlStore`, an `applied` of 2 read as `Applied` | Contract point 9 |
| j | In the SQLite database of the tests, the batch without its transaction | Contract points 6 and 7 |
| k | In `session_end`, the "new" with `e.event_id = ?4` | The reader, for Batch. Contract point 6 |
| l | In `session_start`, the second "new" with `?3` | The reader, for Batch. Contract point 6, for the two identifiers being one |
| m | In `session_start`, the second event without `(s.session_id > ?5 OR ?5 > s.session_id)` | Contract point 8. The reader passes it |
| n | In the migration, the `CHECK` of the token digest without the length in bytes; then, alone, the `CHECK` of the detail without `detail = json(detail)` | The schema test of each |

**Corrected after the review, on 2027-01-01.** Row `l` named the wrong
case of point 6, and the development team found it. With `?3` in the
second "new", every sign-in of an active user fails, whatever its
identifiers are: the first event has just been written, and the second
"new" tries to write it again. So the case of the two identifiers being
one cannot tell the defect from the text as it should be. The case that
does is a second identifier that exists already, for a user who is not
active: the batch must fail and, with the defect, changes nothing and
says so. The defect fails the reader for Batch, and point 6 by that case.

## Module boundaries and constraints

- `bevaring-core` owns the words; `bevaring-backend` the ports;
  `bevaring-platform-cloudflare` every text of SQL and what runs it.
- The product reads no SQL: no code outside the tests looks into a text
  of the catalogue.
- No new dependency. No lint exception.
- The Worker of this unit runs nothing new. The `wasm` gate passes with
  its budget as it is.

## Tests

Part 7. The `test` gate runs them; nothing of them needs the local
runtime.

## Documentation updates

| Document | Change |
|---|---|
| `docs/src/design/domain-model.md` | Sessions and the audit events of the control plane: what they are, their identifiers, what a session's life is. What exists when |
| `docs/src/design/tenancy.md` | "What is built": the store can apply a change; no request does yet. Layer 3: a change is another type than a statement; the second reader, its forms and its four rules, in the words of part 5; the audit events of the control plane belong to no tenant |
| `docs/src/design/architecture.md` | The picture and the list under it: a change, the second trait of a database, and that D1 runs none until unit 002-03 |
| `docs/src/design/testing.md` | The levels: the contract of a change, the directory with other people in it. Under "What is not proven yet": the row on the directory changes to what is held now and what is not; a row for the second reader, as the first has; a row that the batch has run on SQLite only |
| `docs/src/design/security.md` | Under "What is not built yet", only what this unit makes untrue. Sign-in is as it is until unit 002-03 |
| `docs/src/project/development.md` | The row of `tools/dev.py seed`: it removes the sessions too. Nobody can be signed in by a session before unit 002-03, so the guides for a reader say nothing of it yet |

The validation record is the architect's: claims 82 to 88 are in it.

## Acceptance criteria

1. `migrations/0002_sessions.sql` has the statements of part 1. A
   database with both migrations passes every schema test, the new ones
   among them.
2. `python3 -B tools/dev.py seed` succeeds on a local database that
   holds a session of a demonstration user, and the session is gone
   afterwards. No request can start a session yet, so the row is
   inserted by hand, through the database's own command-line tool, and
   the review request shows the run. Without the change of the tool the
   same run fails at the foreign key; show that once, too.
3. The three identifiers, `TokenDigest` and `SignInMethod` exist, with
   their tests.
4. `Directory` has `session_user`; `DirectoryChanges` exists; both
   stores implement both.
5. The catalogue holds `session_user`, `session_start` and
   `session_end` with the texts of part 4, to the letter, and the
   outcome of the directory.
6. The reader of part 5 passes the two changes and refuses every example
   of part 5 for its rule.
7. The nine statements of today, and the tests that read them, are
   unchanged, except where part 5 says that a test speaks of both lists.
8. Every point of the contract is a test that passes, over generated
   states.
9. The directory has its proof by non-interference, and a test that its
   probes are complete.
10. Each planted defect failed what the table names.
11. No file of the gateway, of the interface, of the words, and not
    `d1.rs`, has changed.
12. The documents of the table above say what is built.
13. Continuous integration passes all eight gates on the commit that is
    handed in.

## Prohibited shortcuts

- Do not change a text of part 4 so that the reader or a test passes. A
  text that the reader refuses, or a state in which a contract point
  fails, is a finding for the architect.
- Do not add a form to either grammar, and do not let the reader of
  reading statements learn the `type` of an event.
- Do not let a text that changes become a `Statement`, and do not give
  `Database` a way to run one.
- Do not implement the batch for D1 here.
- Do not compute the number of a `Bound` in the product.
- Do not read an outcome leniently: a row that is not exactly as
  specified is an error.
- Do not commit a planted defect.

## Risks

| Risk | What to do |
|---|---|
| The SQLite of the tests refuses a statement that is given three values and names only `?3`, or accepts more values than the highest number | The local runtime's database takes the first and refuses fewer and more (claim 82). If the two differ, stop and ask: the store must not hide a difference between them |
| The tool that applies migrations in the local runtime splits a trigger at its inner `;` | Claim 75 says it does not. The `e2e` gate applies `0002` on every run; if it fails there, stop and ask |
| `session_user` is refused by the reader of unit 003-01 | It should not be. Do not change either; ask |
| A lint refuses a type as written here | Stop and ask; no exception |
| Generated states make the tests slow | Fewer states with the same kinds is fine. Say the number |
| The second reader grows into a parser | It is the seven forms above and one function for each. What it cannot read it refuses |

## What the readings found

The design was read twice by a reader that did not write it, and that
was asked to break it by runs. Each finding was run again by the
architect before anything was changed.

**The first reading** broke the first form of this design in four
places.

| Found | What it showed | What was changed |
|---|---|---|
| **An identifier that is not new.** Signing out twice with one identifier, at two instants: the second batch inserted no event, its guard was satisfied by the first event, and the end of the session was written again. With the identifier of any old event, a batch ended a session that had expired, or started a session for a user who is not active | A guard asks whether an event with an identifier exists, not whether this batch inserted it. Over 30,000 generated states the reader counted breaches of this kind in the thousands | Every step begins with "the identifier is new", which fails the batch. Part 4 |
| **A request that came with the token it is about to get** got a session that was born ended | The second event found the session of its own batch | The test that the session to replace is not the new one. Part 4 |
| **A step with three statements that change** passed the reader, changed the key of the row the event was decided on, and ended another | "An `UPDATE` has the key of its event" does not hold a row once the key itself can be set | A step has one statement that changes, by its type. An `UPDATE` does not set its key. Part 5 |
| **A token digest of 64 digits, a zero byte and more after it** was accepted, and so was a detail that is an object, a zero byte and more | The functions for text stop at a zero byte | The digest is counted in bytes; a detail equals its own shortest form. Part 1 |

It also found that the released migration has the same weakness for
the short name of an organization. That is recorded under
[what is not proven yet](../../../docs/src/design/testing.md#what-is-not-proven-yet),
and is not part of this unit.

Read and left as it is, on purpose:

- **An end before the start** is accepted, and a session is found before
  its start. Two clocks. Part 1 says why.
- **A token digest can be written into an event** as its target or its
  actor; the reader does not refuse it. A digest is no secret, and the
  contract compares every column of every event.
- **A statement that changes may name any table of its plane.** The
  reader holds the form of a change, not its meaning. The contract and
  the proof with other people hold what the reader cannot.
- **Signing in with somebody else's session ends it.** Whoever holds a
  session token may end that session. The actor that is recorded is the
  person who signs in.
- **The foreign keys are enforced by the database**, not by the tables:
  a database that does not enforce them accepts a value that is in no
  vocabulary. The platform's database enforces them, and the tests
  switch them on.

What held in the first reading: no way past the three triggers, in 47
statements under four settings; no text that the reader passes and
SQLite reads otherwise, in 449,000 comparisons; no event that inserted
two rows.

**The second reading** read the corrected design and found no breach
in it.

- The two batches, over 40,000 generated states with events of earlier
  requests, and identifiers that were new, that existed, that equalled
  each other, and that were no text at all: every batch that had to fail
  failed and changed nothing (8,207), and no batch changed a row without
  an event of its own.
- "The identifier is new", alone, with 3,358 pairs of a stored
  identifier and a value: it failed exactly when the value was that
  identifier, byte for byte, and never changed anything.
- The check of the token digest, with 53,099 candidates: the 1,389 it
  accepted were exactly those of 64 bytes, all of them digits of the
  digest.
- The check of the detail, against what `json_object` gives for 172,034
  values of the method: none was refused. A sign-in does not fail on it.
- The reader, with some two and a half million texts that were made
  from the real ones, of which 67,000 passed it and were run: none changed a row
  without its event, touched the audit record, or was read by SQLite in
  another way than by the reader.

It found one thing, in the prototype and not in the design: the
prototype's reader was given the texts of a step by another way than the
batch was, so a text could be run that was never read. Part 5 now says
that the reader reads what is run.

What the readings did not cover: the local runtime, which the architect
ran separately (claims 82 to 88); more than one batch at the same time;
other versions of SQLite than 3.55.

## Evidence for the review request

The form is `rfcs/templates/review-request.md`. It contains:

- the summary lines of the gates that were run before the pushes, with
  the guard's report, and the run of continuous integration on the
  commit that is handed in; the number of tests and of checks of the
  `e2e` gate, before and after;
- the list of tests added, and each existing expectation that had to
  change, with the reason;
- the number of generated states and the kinds they hold;
- for each planted defect: what was changed, every test that failed,
  with the line of the output that says so, and the checksum of the file
  before and after;
- for each acceptance criterion, the test or the check that shows it;
- for criterion 11, the output of `git diff --stat` over the unit;
- every name of this handoff that you changed, and every decision it
  left open, with how it was taken.
