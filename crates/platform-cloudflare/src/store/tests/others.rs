//! The directory with other people in it.
//!
//! The proof is by non-interference: every reading statement of the
//! directory and every change, for one person, gives the same rows and the
//! same outcome, and leaves the same rows of that person, whether or not
//! other people exist in the same database. After a change, every row of
//! the other people is as it was.
//!
//! What the proof does not cover: no change of it comes with another
//! person's token. A sign-in that does ends that person's session, on
//! purpose.

use std::collections::{BTreeMap, BTreeSet};

use bevaring_backend::ports::{ChangeStamp, Replacement, SessionEnd, SessionStart};
use bevaring_backend::testing::block_on;
use bevaring_core::id::{AuditEventId, UserId};
use bevaring_core::session::{SignInMethod, TokenDigest};
use bevaring_core::time::Timestamp;
use rusqlite::Connection;
use rusqlite::types::Value;

use crate::sql::{self, Change, Plane, Query};
use crate::store::ChangeDatabase;
use crate::test_support::{
    NOW, Sqlite, alpha, beta, digest_of, insert_membership, insert_tenant, insert_user, numbered,
    open, table_planes,
};

const PERSON_SESSIONS: u64 = 0x10;
const OTHER_SESSIONS: u64 = 0x100;
const LIFETIME: i64 = 43_200_000;

fn person() -> UserId {
    numbered(0x0000_0001, 1)
}

fn others() -> [(UserId, &'static str); 3] {
    [
        (numbered(0x0000_0001, 2), "active"),
        (numbered(0x0000_0001, 3), "inactive"),
        (numbered(0x0000_0001, 4), "active"),
    ]
}

fn event(number: u64) -> AuditEventId {
    numbered(0x0000_0003, number)
}

/// The sessions one person is given: one that lives, one that ended for
/// each reason, one that expired, and one that ends at the instant asked
/// about.
const SESSIONS: [(i64, Option<(i64, &str)>); 5] = [
    (NOW + 1000, None),
    (NOW + 1000, Some((NOW - 10, "signed_out"))),
    (NOW + 1000, Some((NOW - 20, "replaced"))),
    (NOW - 1000, None),
    (NOW, None),
];

/// Gives a user sessions and events of earlier requests, numbered from
/// `first`.
fn give_sessions(connection: &Connection, user: UserId, first: u64) {
    for (index, (expires_at, ended)) in SESSIONS.iter().enumerate() {
        let number = first + index as u64;
        connection
            .execute(
                "INSERT INTO session (session_id, token_digest, user_id, sign_in_method, \
                 started_at, expires_at, ended_at, end_reason) \
                 VALUES (?1, ?2, ?3, 'development', ?4, ?5, ?6, ?7)",
                rusqlite::params![
                    numbered::<bevaring_core::id::SessionId>(0x0000_0002, number).to_string(),
                    digest_of(number).to_string(),
                    user.to_string(),
                    NOW - 5000,
                    expires_at,
                    ended.map(|(at, _)| at),
                    ended.map(|(_, reason)| reason),
                ],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO directory_audit_event (event_id, occurred_at, event_type, \
                 actor_user_id, target_id, request_reference, detail) \
                 VALUES (?1, ?2, 'session.started', ?3, ?4, ?5, '{}')",
                rusqlite::params![
                    event(0x1000 + number).to_string(),
                    NOW - 5000,
                    user.to_string(),
                    numbered::<bevaring_core::id::SessionId>(0x0000_0002, number).to_string(),
                    numbered::<bevaring_core::id::RequestReference>(0x0000_0004, number)
                        .to_string(),
                ],
            )
            .unwrap();
    }
}

/// A database with the person, and, when asked, with other people.
fn database(person_status: &str, with_others: bool) -> Sqlite {
    let connection = open();
    let gamma = {
        let mut gamma = beta();
        gamma.id = numbered(0x0000_0005, 1);
        gamma.slug = "gamma".parse().unwrap();
        gamma
    };
    for tenant in [alpha(), beta(), gamma.clone()] {
        insert_tenant(&connection, &tenant, "active");
    }
    let membership = |tenant: &bevaring_core::access::TenantRef, user: UserId| {
        insert_membership(&connection, tenant.id, user, "csm", "assigned", "active").unwrap();
    };

    if with_others {
        // Before the person, so that whatever takes the first row takes one
        // of theirs.
        for (index, (user, status)) in others().into_iter().enumerate() {
            insert_user(&connection, user, "Somebody else", status);
            for tenant in [alpha(), gamma.clone()] {
                membership(&tenant, user);
            }
            give_sessions(&connection, user, OTHER_SESSIONS * (index as u64 + 1));
        }
    }
    insert_user(&connection, person(), "Person", person_status);
    for tenant in [alpha(), beta()] {
        membership(&tenant, person());
    }
    give_sessions(&connection, person(), PERSON_SESSIONS);
    Sqlite { connection }
}

/// The digests of the person's sessions, and one that no session has.
fn digests() -> Vec<TokenDigest> {
    (0..SESSIONS.len() as u64)
        .map(|index| digest_of(PERSON_SESSIONS + index))
        .chain([digest_of(0xffff_ffff)])
        .collect()
}

/// The reading statements of the directory, asked about the person.
fn queries() -> Vec<Query> {
    let mut queries = vec![
        sql::user_active(person()),
        sql::memberships_active(person()),
    ];
    for digest in digests() {
        for at in [NOW - 2000, NOW - 1, NOW, NOW + 1, NOW + 1000] {
            queries.push(sql::session_user(&digest, Timestamp::from_unix_millis(at)));
        }
    }
    queries
}

/// Every change of the directory, asked for the person.
fn changes() -> Vec<Change> {
    let mut number = 0x2000;
    let mut next = || {
        number += 1;
        number
    };
    let mut changes = Vec::new();
    for at in [NOW - 2000, NOW, NOW + 1000] {
        let mut stamp = || ChangeStamp {
            at: Timestamp::from_unix_millis(at),
            event: event(next()),
            reference: numbered(0x0000_0004, next()),
        };
        for digest in digests() {
            changes.push(sql::session_end(&SessionEnd {
                digest,
                stamp: stamp(),
            }));
        }
        let came_with = std::iter::once(None).chain(digests().into_iter().map(Some));
        for came_with in came_with {
            let number = next();
            changes.push(sql::session_start(&SessionStart {
                user: person(),
                method: SignInMethod::Development,
                session: numbered(0x0000_0002, number),
                digest: digest_of(number),
                expires_at: Timestamp::from_unix_millis(at + LIFETIME),
                stamp: ChangeStamp {
                    at: Timestamp::from_unix_millis(at),
                    event: event(next()),
                    reference: numbered(0x0000_0004, next()),
                },
                replaces: came_with.map(|digest| Replacement {
                    digest,
                    event: event(next()),
                }),
            }));
        }
    }
    changes
}

/// The rows of every table, split into the person's and everybody else's.
/// A row that names no person, as that of an organization, is with everybody
/// else's. The tables are those of the schema, so that one added later is
/// compared without anybody remembering it.
fn rows(connection: &Connection) -> (BTreeMap<String, Vec<String>>, BTreeMap<String, Vec<String>>) {
    let mut person_rows = BTreeMap::new();
    let mut other_rows = BTreeMap::new();
    for table in table_planes().into_keys() {
        let mut statement = connection
            .prepare_cached(&format!("SELECT * FROM {table}"))
            .unwrap();
        let columns = statement.column_count();
        let owner = ["user_id", "actor_user_id"]
            .into_iter()
            .find_map(|column| statement.column_index(column).ok());
        let mut mine = Vec::new();
        let mut theirs = Vec::new();
        let mut all = statement.query([]).unwrap();
        while let Some(row) = all.next().unwrap() {
            let values: Vec<Value> = (0..columns).map(|c| row.get(c).unwrap()).collect();
            if owner.is_some_and(|owner| values[owner] == Value::Text(person().to_string())) {
                mine.push(format!("{values:?}"));
            } else {
                theirs.push(format!("{values:?}"));
            }
        }
        mine.sort();
        theirs.sort();
        person_rows.insert(table.clone(), mine);
        other_rows.insert(table, theirs);
    }
    (person_rows, other_rows)
}

#[test]
fn the_probes_cover_every_statement_and_change_of_the_directory() {
    let probed: BTreeSet<&str> = queries()
        .iter()
        .map(Query::name)
        .chain(changes().iter().map(Change::name))
        .collect();
    let all: BTreeSet<&str> = sql::ALL
        .iter()
        .filter(|statement| statement.plane == Plane::Directory)
        .map(|statement| statement.name)
        .chain(
            sql::ALL_CHANGES
                .iter()
                .filter(|change| change.plane == Plane::Directory)
                .map(|change| change.name),
        )
        .collect();
    assert_eq!(probed, all);
}

#[test]
fn a_reading_statement_of_the_directory_returns_the_same_with_other_people() {
    for status in ["active", "inactive"] {
        let alone = database(status, false);
        let crowded = database(status, true);
        let mut returned = 0;
        for query in queries() {
            let rows = alone.json_rows(&query);
            assert_eq!(
                crowded.json_rows(&query),
                rows,
                "{status}: {}",
                query.name()
            );
            returned += rows.len();
        }
        // The comparison is meaningful only when rows are returned.
        assert!(returned > 0 || status == "inactive");
    }
}

#[test]
fn a_change_of_the_directory_does_the_same_with_other_people() {
    for status in ["active", "inactive"] {
        let alone = database(status, false);
        let crowded = database(status, true);
        let mut changed = 0;
        for change in changes() {
            let apply = |database: &Sqlite| {
                database.connection.execute_batch("SAVEPOINT test").unwrap();
                let before = rows(&database.connection);
                let outcome: Vec<serde_json::Value> =
                    block_on(ChangeDatabase::apply(database, &change)).unwrap();
                let after = rows(&database.connection);
                database
                    .connection
                    .execute_batch("ROLLBACK TO test; RELEASE test")
                    .unwrap();
                (before, outcome, after)
            };
            let (before, outcome, after) = apply(&alone);
            let (crowded_before, crowded_outcome, crowded_after) = apply(&crowded);
            assert_eq!(crowded_outcome, outcome, "{status}: {}", change.name());
            assert_eq!(crowded_after.0, after.0, "{status}: {}", change.name());
            assert_eq!(
                crowded_after.1,
                crowded_before.1,
                "{status}: {}: a row of somebody else changed",
                change.name()
            );
            changed += usize::from(after.0 != before.0);
        }
        assert!(changed > 0 || status == "inactive");
    }
}
