//! The contract of a change, over generated states.
//!
//! A state holds users who are active and users who are not; for each, any
//! number of sessions that live, that ended for each reason, and that
//! expired; and events of earlier requests. Every change is asked at
//! instants before, at and after the end of a lifetime.

use std::collections::BTreeMap;

use bevaring_backend::ports::{
    ChangeOutcome, ChangeStamp, Directory, DirectoryChanges, PortError, Replacement, SessionEnd,
    SessionStart,
};
use bevaring_backend::testing::block_on;
use bevaring_core::id::{AuditEventId, RequestReference, SessionId, UserId};
use bevaring_core::session::{SignInMethod, TokenDigest};
use bevaring_core::time::Timestamp;
use rusqlite::Connection;
use rusqlite::types::Value;
use serde::de::DeserializeOwned;

use crate::sql::{self, Change};
use crate::store::{ChangeDatabase, SqlStore};
use crate::test_support::{
    NOW, Sequence, Sqlite, digest_of, insert_user, numbered, open, run, table_planes, typed,
};

/// How many states are generated. Each is asked every change in every
/// shape, so the number is one of seconds and not of kinds.
const STATES: u64 = 120;

/// The lifetime of a session that is started.
const LIFETIME: i64 = 43_200_000;

const USER: u32 = 0x0000_0001;
const SESSION: u32 = 0x0000_0002;
const EVENT: u32 = 0x0000_0003;
const REFERENCE: u32 = 0x0000_0004;

/// The digest that no generated session has.
const UNKNOWN: u64 = 0xffff;

#[derive(Debug, Clone, Copy)]
struct User {
    id: UserId,
    active: bool,
}

#[derive(Debug, Clone)]
struct Held {
    id: SessionId,
    digest: TokenDigest,
    user: usize,
    expires_at: i64,
    ended: Option<(i64, &'static str)>,
}

struct State {
    users: Vec<User>,
    sessions: Vec<Held>,
    /// The identifiers of the events of earlier requests.
    earlier: Vec<AuditEventId>,
    sqlite: Sqlite,
    tables: Vec<String>,
}

impl State {
    /// The state of a number: the same in every run.
    fn generate(number: u64) -> Self {
        let mut sequence = Sequence::new(number.wrapping_mul(0x2545_f491_4f6c_dd1d) + 1);
        let connection = open();
        let users: Vec<User> = (0..3)
            .map(|index| User {
                id: numbered(USER, index),
                // One active, one not, and one either way.
                active: match index {
                    0 => true,
                    1 => false,
                    _ => sequence.chance(2),
                },
            })
            .collect();
        for (index, user) in users.iter().enumerate() {
            let status = if user.active { "active" } else { "inactive" };
            insert_user(&connection, user.id, &format!("User {index}"), status);
        }

        let sessions: Vec<Held> = (0..sequence.below(6))
            .map(|index| {
                // Lifetimes end close to the instant the requests are made.
                let near = i64::try_from(sequence.below(5)).unwrap() - 2;
                let (expires_at, ended) = match sequence.below(4) {
                    // Lives.
                    0 => (NOW + 1000 + near, None),
                    // Ended for each reason; also before it started.
                    1 => (NOW + 1000 + near, Some((NOW - 500 + near, "signed_out"))),
                    2 => (NOW + 1000 + near, Some((NOW - 5000 + near, "replaced"))),
                    // Expired, or at the end of its lifetime.
                    _ => (NOW + near, None),
                };
                Held {
                    id: numbered(SESSION, index as u64),
                    digest: digest_of(index as u64),
                    user: sequence.below(users.len()),
                    expires_at,
                    ended,
                }
            })
            .collect();
        for session in &sessions {
            connection
                .execute(
                    "INSERT INTO session (session_id, token_digest, user_id, sign_in_method, \
                     started_at, expires_at, ended_at, end_reason) \
                     VALUES (?1, ?2, ?3, 'development', ?4, ?5, ?6, ?7)",
                    rusqlite::params![
                        session.id.to_string(),
                        session.digest.to_string(),
                        users[session.user].id.to_string(),
                        NOW - 4000,
                        session.expires_at,
                        session.ended.map(|(at, _)| at),
                        session.ended.map(|(_, reason)| reason),
                    ],
                )
                .unwrap();
        }

        let earlier: Vec<AuditEventId> = (0..1 + sequence.below(3))
            .map(|index| numbered(EVENT, 0x1000 + index as u64))
            .collect();
        for (index, event) in earlier.iter().enumerate() {
            let event_type = ["session.started", "session.ended"][sequence.below(2)];
            connection
                .execute(
                    "INSERT INTO directory_audit_event (event_id, occurred_at, event_type, \
                     actor_user_id, target_id, request_reference, detail) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, '{}')",
                    rusqlite::params![
                        event.to_string(),
                        NOW - 1_000_000 - i64::try_from(index).unwrap(),
                        event_type,
                        users[0].id.to_string(),
                        numbered::<SessionId>(SESSION, 0x900).to_string(),
                        numbered::<RequestReference>(REFERENCE, 0x900).to_string(),
                    ],
                )
                .unwrap();
        }

        Self {
            users,
            sessions,
            earlier,
            sqlite: Sqlite { connection },
            tables: table_planes().into_keys().collect(),
        }
    }

    fn store(&self) -> SqlStore<&Sqlite> {
        SqlStore::new(&self.sqlite)
    }

    fn connection(&self) -> &Connection {
        &self.sqlite.connection
    }

    /// The digests a request may come with: every session's, and one that
    /// no session has.
    fn digests(&self) -> Vec<TokenDigest> {
        self.sessions
            .iter()
            .map(|session| session.digest.clone())
            .chain([digest_of(UNKNOWN)])
            .collect()
    }

    /// The instants before, at and after the end of a session's lifetime,
    /// and the instant of the requests.
    fn instants(&self, digest: &TokenDigest) -> Vec<i64> {
        let mut instants = vec![NOW];
        for session in self.sessions.iter().filter(|s| s.digest == *digest) {
            let end = session.expires_at;
            instants.extend([end - 1, end, end + 1]);
        }
        instants
    }

    /// The users who may ask to sign in: those of the state, and one the
    /// directory does not know.
    fn askers(&self) -> Vec<UserId> {
        self.users
            .iter()
            .map(|user| user.id)
            .chain([numbered(USER, 0xff)])
            .collect()
    }

    fn is_active(&self, user: UserId) -> bool {
        self.users.iter().any(|u| u.id == user && u.active)
    }

    fn snapshot(&self) -> Snapshot {
        self.tables
            .iter()
            .map(|table| (table.clone(), rows_of(self.connection(), table)))
            .collect()
    }

    /// Runs `work` on the state and leaves the state as it was.
    fn undone<T>(&self, work: impl FnOnce() -> T) -> T {
        self.connection().execute_batch("SAVEPOINT test").unwrap();
        let result = work();
        self.connection()
            .execute_batch("ROLLBACK TO test; RELEASE test")
            .unwrap();
        result
    }
}

type Row = Vec<Value>;
type Snapshot = BTreeMap<String, Vec<Row>>;

fn sorted(mut rows: Vec<Row>) -> Vec<Row> {
    rows.sort_by_key(|row| format!("{row:?}"));
    rows
}

fn rows_of(connection: &Connection, table: &str) -> Vec<Row> {
    let mut statement = connection
        .prepare_cached(&format!("SELECT * FROM {table}"))
        .unwrap();
    let columns = statement.column_count();
    let rows = statement.query_map([], |row| {
        (0..columns)
            .map(|column| row.get::<_, Value>(column))
            .collect()
    });
    sorted(rows.unwrap().map(Result::unwrap).collect())
}

fn text(value: impl ToString) -> Value {
    Value::Text(value.to_string())
}

/// A row of `session`, with its columns in the order of the table.
fn session_row(start: &SessionStart) -> Row {
    vec![
        text(start.session),
        text(&start.digest),
        text(start.user),
        text(start.method.key()),
        Value::Integer(start.stamp.at.unix_millis()),
        Value::Integer(start.expires_at.unix_millis()),
        Value::Null,
        Value::Null,
    ]
}

/// A row of `directory_audit_event`.
struct Event<'a> {
    id: AuditEventId,
    event_type: &'a str,
    actor: UserId,
    target: SessionId,
    detail: &'a str,
}

fn event_row(stamp: &ChangeStamp, event: &Event<'_>) -> Row {
    vec![
        text(event.id),
        Value::Integer(stamp.at.unix_millis()),
        text(event.event_type),
        text(event.actor),
        text(event.target),
        text(stamp.reference),
        text(event.detail),
    ]
}

/// Ends the row of the session with this digest.
fn end_row(snapshot: &mut Snapshot, digest: &TokenDigest, at: Timestamp, reason: &str) {
    let rows = snapshot.get_mut("session").unwrap();
    for row in rows.iter_mut().filter(|row| row[1] == text(digest)) {
        row[6] = Value::Integer(at.unix_millis());
        row[7] = text(reason);
    }
}

fn add_row(snapshot: &mut Snapshot, table: &str, row: Row) {
    let rows = snapshot.get_mut(table).unwrap();
    rows.push(row);
    *rows = sorted(core::mem::take(rows));
}

/// The session with this digest that lives at `at`, read from the rows.
fn living<'a>(snapshot: &'a Snapshot, digest: &TokenDigest, at: i64) -> Option<&'a Row> {
    snapshot["session"].iter().find(|row| {
        row[1] == text(digest)
            && row[6] == Value::Null
            && matches!(row[5], Value::Integer(end) if end > at)
    })
}

/// What `session_user` should answer, read from the rows.
fn holder(state: &State, snapshot: &Snapshot, digest: &TokenDigest, at: i64) -> Option<UserId> {
    let row = living(snapshot, digest, at)?;
    state
        .users
        .iter()
        .find(|user| user.active && text(user.id) == row[2])
        .map(|user| user.id)
}

fn assert_holders(state: &State, snapshot: &Snapshot, digests: &[TokenDigest], at: &[i64]) {
    for digest in digests {
        for at in at {
            let found = block_on(
                state
                    .store()
                    .session_user(digest, Timestamp::from_unix_millis(*at)),
            )
            .unwrap();
            assert_eq!(
                found,
                holder(state, snapshot, digest, *at),
                "{digest} at {at}"
            );
        }
    }
}

/// The identifiers of one request, made new for it.
struct Ids(u64);

impl Ids {
    fn next(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }

    fn event(&mut self) -> AuditEventId {
        numbered(EVENT, self.next())
    }

    fn stamp(&mut self, at: i64) -> ChangeStamp {
        ChangeStamp {
            at: Timestamp::from_unix_millis(at),
            event: self.event(),
            reference: numbered(REFERENCE, self.next()),
        }
    }

    fn start(&mut self, user: UserId, at: i64, came_with: Option<&TokenDigest>) -> SessionStart {
        let number = self.next();
        SessionStart {
            user,
            method: SignInMethod::Development,
            session: numbered(SESSION, number),
            digest: digest_of(number),
            expires_at: Timestamp::from_unix_millis(at + LIFETIME),
            stamp: self.stamp(at),
            replaces: came_with.map(|digest| Replacement {
                digest: digest.clone(),
                event: self.event(),
            }),
        }
    }

    fn end(&mut self, digest: &TokenDigest, at: i64) -> SessionEnd {
        SessionEnd {
            digest: digest.clone(),
            stamp: self.stamp(at),
        }
    }
}

/// What signing out should do.
fn expect_end(state: &State, before: &Snapshot, end: &SessionEnd) -> (ChangeOutcome, Snapshot) {
    let mut after = before.clone();
    let Some(row) = living(before, &end.digest, end.stamp.at.unix_millis()) else {
        return (ChangeOutcome::NothingChanged, after);
    };
    let session = state
        .sessions
        .iter()
        .find(|session| session.digest == end.digest)
        .unwrap();
    assert_eq!(row[0], text(session.id));
    end_row(&mut after, &end.digest, end.stamp.at, "signed_out");
    add_row(
        &mut after,
        "directory_audit_event",
        event_row(
            &end.stamp,
            &Event {
                id: end.stamp.event,
                event_type: "session.ended",
                actor: state.users[session.user].id,
                target: session.id,
                detail: r#"{"reason":"signed_out"}"#,
            },
        ),
    );
    (ChangeOutcome::Applied, after)
}

/// What signing in should do.
fn expect_start(
    state: &State,
    before: &Snapshot,
    start: &SessionStart,
) -> (ChangeOutcome, Snapshot) {
    let mut after = before.clone();
    if !state.is_active(start.user) {
        return (ChangeOutcome::NothingChanged, after);
    }
    add_row(&mut after, "session", session_row(start));
    add_row(
        &mut after,
        "directory_audit_event",
        event_row(
            &start.stamp,
            &Event {
                id: start.stamp.event,
                event_type: "session.started",
                actor: start.user,
                target: start.session,
                detail: r#"{"method":"development"}"#,
            },
        ),
    );
    if let Some(replaced) = &start.replaces
        && let Some(row) = living(before, &replaced.digest, start.stamp.at.unix_millis())
    {
        let Value::Text(id) = &row[0] else {
            panic!("a session id is a text")
        };
        let id: SessionId = id.parse().unwrap();
        end_row(&mut after, &replaced.digest, start.stamp.at, "replaced");
        add_row(
            &mut after,
            "directory_audit_event",
            event_row(
                &start.stamp,
                &Event {
                    id: replaced.event,
                    event_type: "session.ended",
                    actor: start.user,
                    target: id,
                    detail: r#"{"reason":"replaced"}"#,
                },
            ),
        );
    }
    (ChangeOutcome::Applied, after)
}

/// Contract point 5: each text that changes, run alone with the values of
/// its change, changes nothing. Only the event of the first step does, by
/// its purpose.
fn assert_no_text_changes_alone(state: &State, change: &Change) {
    let before = state.snapshot();
    let texts: Vec<_> = change.texts().collect();
    let outcome = texts.len() - 1;
    for (position, (sql, parameters)) in texts.into_iter().enumerate() {
        if position == 1 || position == outcome {
            continue;
        }
        state.undone(|| {
            run(state.connection(), change.name(), sql, parameters)
                .unwrap_or_else(|error| panic!("{}: {sql}: {error}", change.name()));
            assert_eq!(state.snapshot(), before, "{}: {sql}", change.name());
        });
    }
}

/// Every request a state is asked, with its identifiers.
#[derive(Debug)]
enum Request {
    End(SessionEnd),
    Start(SessionStart),
}

fn requests(state: &State, ids: &mut Ids) -> Vec<Request> {
    let mut requests = Vec::new();
    for digest in state.digests() {
        for at in state.instants(&digest) {
            requests.push(Request::End(ids.end(&digest, at)));
        }
    }
    for user in state.askers() {
        requests.push(Request::Start(ids.start(user, NOW, None)));
        for digest in state.digests() {
            for at in state.instants(&digest) {
                requests.push(Request::Start(ids.start(user, at, Some(&digest))));
            }
        }
    }
    requests
}

fn ask(state: &State, request: &Request) -> Result<ChangeOutcome, PortError> {
    match request {
        Request::End(end) => block_on(state.store().end_session(end)),
        Request::Start(start) => block_on(state.store().start_session(start)),
    }
}

/// What one request should do on one state, before it is asked.
struct Case<'a> {
    state: &'a State,
    number: u64,
    request: &'a Request,
    expected: ChangeOutcome,
    /// The database as the request should leave it.
    after: Snapshot,
}

/// Runs `check` for every request of every state, each on the state as it
/// was generated.
fn for_every_request(mut check: impl FnMut(&Case<'_>, &mut Ids)) {
    let mut applied = 0;
    let mut nothing = 0;
    let mut replaced = 0;
    for number in 0..STATES {
        let state = State::generate(number);
        let before = state.snapshot();
        let mut ids = Ids(0x100);
        for request in requests(&state, &mut ids) {
            let (expected, after) = match &request {
                Request::End(end) => expect_end(&state, &before, end),
                Request::Start(start) => expect_start(&state, &before, start),
            };
            if expected == ChangeOutcome::Applied {
                applied += 1;
                // The start, and the end of the session it replaces.
                replaced += usize::from(
                    matches!(request, Request::Start(_))
                        && after["directory_audit_event"].len()
                            == before["directory_audit_event"].len() + 2,
                );
            } else {
                nothing += 1;
            }
            let case = Case {
                state: &state,
                number,
                request: &request,
                expected,
                after,
            };
            state.undone(|| check(&case, &mut ids));
        }
    }
    // A point is proven only when every case occurs.
    assert!(applied > 500, "{applied} applied");
    assert!(nothing > 500, "{nothing} changed nothing");
    assert!(replaced > 100, "{replaced} replaced a session");
}

/// Contract point 1.
#[test]
fn a_change_is_applied_exactly_when_its_condition_holds() {
    for_every_request(|case, _| {
        assert_eq!(
            ask(case.state, case.request).unwrap(),
            case.expected,
            "state {}: {:?}",
            case.number,
            case.request
        );
    });
}

/// Contract point 2. With `NothingChanged`, what the request should leave is
/// the whole database as it was.
#[test]
fn a_change_writes_what_belongs_to_it_and_nothing_else() {
    for_every_request(|case, _| {
        let _ = ask(case.state, case.request).unwrap();
        assert_eq!(
            case.state.snapshot(),
            case.after,
            "state {}: {:?}",
            case.number,
            case.request
        );
    });
}

/// Contract point 3, on every state and after every request.
#[test]
fn a_session_is_found_exactly_when_it_lives_and_its_user_is_active() {
    for number in 0..STATES {
        let state = State::generate(number);
        let before = state.snapshot();
        for digest in state.digests() {
            let at = state.instants(&digest);
            assert_holders(&state, &before, std::slice::from_ref(&digest), &at);
        }
    }
    for_every_request(|case, _| {
        let _ = ask(case.state, case.request).unwrap();
        let (mut digests, at) = match case.request {
            Request::End(end) => (vec![end.digest.clone()], end.stamp.at),
            Request::Start(start) => (vec![start.digest.clone()], start.stamp.at),
        };
        if let Request::Start(SessionStart {
            replaces: Some(old),
            ..
        }) = case.request
        {
            digests.push(old.digest.clone());
        }
        let at = at.unix_millis();
        assert_holders(case.state, &case.after, &digests, &[at, at + LIFETIME]);
    });
}

/// Contract point 4: the same change again, with new identifiers of its
/// events, at a later instant.
#[test]
fn a_change_that_was_applied_is_asked_again() {
    for_every_request(|case, ids| {
        let _ = ask(case.state, case.request).unwrap();
        if case.expected == ChangeOutcome::Applied {
            repeat(case.state, case.request, &case.after, ids);
        }
    });
}

/// Contract point 5.
#[test]
fn a_text_that_changes_changes_nothing_when_it_is_run_alone() {
    for_every_request(|case, _| {
        let change = match case.request {
            Request::End(end) => sql::session_end(end),
            Request::Start(start) => sql::session_start(start),
        };
        assert_no_text_changes_alone(case.state, &change);
    });
}

/// Contract point 4.
fn repeat(state: &State, request: &Request, after: &Snapshot, ids: &mut Ids) {
    match request {
        Request::End(end) => {
            let again = ids.end(&end.digest, end.stamp.at.unix_millis() + 1);
            assert_eq!(
                block_on(state.store().end_session(&again)).unwrap(),
                ChangeOutcome::NothingChanged
            );
            assert_eq!(state.snapshot(), *after);
        }
        // Signing in twice makes a second session: the form of sign-in is
        // the stated exception of RFC 002, whose repeat is not caught. A
        // second request has a session and a token of its own.
        Request::Start(start) => {
            let came_with = start.replaces.as_ref().map(|old| &old.digest);
            let again = ids.start(start.user, start.stamp.at.unix_millis() + 1, came_with);
            let (expected, second) = expect_start(state, after, &again);
            assert_eq!(expected, ChangeOutcome::Applied);
            assert_eq!(
                block_on(state.store().start_session(&again)).unwrap(),
                expected
            );
            assert_eq!(state.snapshot(), second);
            assert_eq!(second["session"].len(), after["session"].len() + 1);
        }
    }
}

/// The request fails, and the database is as it was.
fn assert_fails_and_leaves_nothing(state: &State, request: &Request) {
    let before = state.snapshot();
    state.undone(|| {
        let outcome = ask(state, request);
        assert!(outcome.is_err(), "accepted: {outcome:?}");
        assert_eq!(state.snapshot(), before);
    });
}

/// Contract point 6.
#[test]
fn an_identifier_that_is_not_new_fails_the_batch_whatever_the_state_is() {
    let mut failed = 0;
    for number in 0..STATES {
        let state = State::generate(number);
        let mut ids = Ids(0x100);
        for &event in &state.earlier {
            for digest in state.digests() {
                // The instant differs from that of the earlier event.
                let mut end = ids.end(&digest, NOW);
                end.stamp.event = event;
                assert_fails_and_leaves_nothing(&state, &Request::End(end));
                failed += 1;
            }
            for user in state.askers() {
                for digest in state.digests() {
                    // The identifier of the start.
                    let mut start = ids.start(user, NOW, Some(&digest));
                    start.stamp.event = event;
                    assert_fails_and_leaves_nothing(&state, &Request::Start(start));
                    // That of the replacement, whoever asks and whether or
                    // not the session the request came with lives.
                    let mut start = ids.start(user, NOW, Some(&digest));
                    start.replaces.as_mut().unwrap().event = event;
                    assert_fails_and_leaves_nothing(&state, &Request::Start(start));
                    failed += 2;
                }
                let mut start = ids.start(user, NOW, None);
                start.stamp.event = event;
                assert_fails_and_leaves_nothing(&state, &Request::Start(start));
                failed += 1;
            }
        }
    }
    assert!(failed > 1000, "{failed}");
}

/// Contract point 6, for the two identifiers of a sign-in being one.
#[test]
fn two_identifiers_of_one_change_that_are_the_same_fail_the_batch() {
    let mut failed = 0;
    for number in 0..STATES {
        let state = State::generate(number);
        let mut ids = Ids(0x100);
        for user in state.users.iter().filter(|user| user.active) {
            for digest in state.digests() {
                let mut start = ids.start(user.id, NOW, Some(&digest));
                start.replaces.as_mut().unwrap().event = start.stamp.event;
                assert_fails_and_leaves_nothing(&state, &Request::Start(start));
                failed += 1;
            }
        }
    }
    assert!(failed > 100, "{failed}");
}

/// Contract point 7.
#[test]
fn a_batch_that_fails_for_another_reason_leaves_nothing() {
    let mut failed = 0;
    for number in 0..STATES {
        let state = State::generate(number);
        let mut ids = Ids(0x100);
        let active = state.users[0].id;
        // A token digest that exists already.
        for session in &state.sessions {
            for came_with in [None, Some(&session.digest)] {
                let mut start = ids.start(active, NOW, came_with);
                start.digest = session.digest.clone();
                assert_fails_and_leaves_nothing(&state, &Request::Start(start));
                failed += 1;
            }
        }
        // A lifetime that does not end after its start.
        let mut start = ids.start(active, NOW, None);
        start.expires_at = start.stamp.at;
        assert_fails_and_leaves_nothing(&state, &Request::Start(start));
    }
    assert!(failed > 100, "{failed}");

    // A method that is not in its table. No session refers to it in a
    // database without sessions.
    let state = State::generate(0);
    state
        .connection()
        .execute("DELETE FROM session", [])
        .unwrap();
    state
        .connection()
        .execute("DELETE FROM sign_in_method", [])
        .unwrap();
    let start = Ids(0x100).start(state.users[0].id, NOW, None);
    assert_fails_and_leaves_nothing(&state, &Request::Start(start));
}

/// Contract point 8.
#[test]
fn a_request_that_comes_with_the_digest_to_be_stored_signs_in() {
    for number in 0..STATES {
        let state = State::generate(number);
        let before = state.snapshot();
        let mut ids = Ids(0x100);
        let user = state.users[0].id;
        let mut start = ids.start(user, NOW, None);
        start.replaces = Some(Replacement {
            digest: start.digest.clone(),
            event: ids.event(),
        });
        state.undone(|| {
            assert_eq!(
                block_on(state.store().start_session(&start)).unwrap(),
                ChangeOutcome::Applied
            );
            let after = state.snapshot();
            assert_eq!(
                after["directory_audit_event"].len(),
                before["directory_audit_event"].len() + 1
            );
            assert_holders(&state, &after, std::slice::from_ref(&start.digest), &[NOW]);
            assert_eq!(
                block_on(state.store().session_user(&start.digest, start.stamp.at)).unwrap(),
                Some(user)
            );
        });
    }
}

/// A database that answers a change with the rows it was given.
struct Answers(Result<&'static str, ()>);

impl ChangeDatabase for Answers {
    async fn apply<R: DeserializeOwned>(&self, change: &Change) -> Result<Vec<R>, PortError> {
        let rows = self
            .0
            .map_err(|()| PortError::Unavailable("the database failed".to_owned()))?;
        typed(change.name(), serde_json::from_str(rows).unwrap())
    }
}

/// Contract point 9.
#[test]
fn an_answer_that_is_not_one_row_of_one_or_zero_is_an_error_and_not_an_outcome() {
    let mut ids = Ids(0x100);
    let start = ids.start(numbered(USER, 0), NOW, None);
    let end = ids.end(&digest_of(1), NOW);
    let asked = |answer| {
        let store = SqlStore::new(Answers(answer));
        [
            block_on(store.start_session(&start)),
            block_on(store.end_session(&end)),
        ]
    };
    assert_eq!(
        asked(Ok(r#"[{"applied":1}]"#)),
        [Ok(ChangeOutcome::Applied), Ok(ChangeOutcome::Applied)]
    );
    assert_eq!(
        asked(Ok(r#"[{"applied":0}]"#)),
        [
            Ok(ChangeOutcome::NothingChanged),
            Ok(ChangeOutcome::NothingChanged)
        ]
    );
    for answer in [
        "[]",
        r#"[{"applied":1},{"applied":1}]"#,
        r#"[{"applied":1},{"applied":0}]"#,
        r#"[{"applied":2}]"#,
        r#"[{"applied":-1}]"#,
        r#"[{"applied":1.0}]"#,
        r#"[{"applied":"1"}]"#,
        r#"[{"applied":true}]"#,
        r#"[{"applied":null}]"#,
        r#"[{"applied":1,"more":0}]"#,
        r#"[{}]"#,
    ] {
        for outcome in asked(Ok(answer)) {
            assert!(
                matches!(outcome, Err(PortError::InvalidRecord(_))),
                "{answer}: {outcome:?}"
            );
        }
    }
    for outcome in asked(Err(())) {
        assert!(
            matches!(outcome, Err(PortError::Unavailable(_))),
            "{outcome:?}"
        );
    }
}
