//! The rules every table follows (see `docs/src/design/tenancy.md`).

use std::collections::{BTreeMap, BTreeSet};

use bevaring_core::access::{AccountScope, Role};
use bevaring_core::evidence::{Priority, SourceKind, TouchpointKind};
use bevaring_core::id::{AccountId, TenantSlug};
use bevaring_core::session::{SignInMethod, TokenDigest};
use rusqlite::Connection;
use rusqlite::types::Value;

use crate::test_support::{
    Tenants, alpha, alpha_data, beta, beta_data, csm, insert_account, insert_membership,
    insert_source, insert_ticket, insert_touchpoint, insert_user, open, table_planes, tables_of,
    world,
};

fn strings(connection: &Connection, sql: &str, parameter: Option<&str>) -> Vec<String> {
    let mut statement = connection.prepare(sql).unwrap();
    let rows = statement.query_map(rusqlite::params_from_iter(parameter), |row| row.get(0));
    rows.unwrap().map(Result::unwrap).collect()
}

fn tables(connection: &Connection) -> Vec<String> {
    strings(
        connection,
        "SELECT name FROM pragma_table_list \
         WHERE schema = 'main' AND type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        None,
    )
}

/// The foreign keys of a table: the referenced table and the column pairs.
fn foreign_keys(connection: &Connection, table: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut statement = connection
        .prepare("SELECT id, \"table\", \"from\", \"to\" FROM pragma_foreign_key_list(?1) ORDER BY id, seq")
        .unwrap();
    let mut keys: BTreeMap<i64, (String, Vec<(String, String)>)> = BTreeMap::new();
    let rows = statement
        .query_map([table], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .unwrap();
    for row in rows {
        let (id, referenced, from, to) = row.unwrap();
        keys.entry(id)
            .or_insert_with(|| (referenced, Vec::new()))
            .1
            .push((from, to));
    }
    keys.into_values().collect()
}

#[test]
fn every_table_declares_its_plane() {
    let declared: BTreeSet<String> = table_planes().into_keys().collect();
    let existing: BTreeSet<String> = tables(&open()).into_iter().collect();
    assert_eq!(declared, existing);
    assert!(existing.len() >= 9);
}

#[test]
fn every_table_is_strict() {
    let connection = open();
    let lax = strings(
        &connection,
        "SELECT name FROM pragma_table_list \
         WHERE schema = 'main' AND type = 'table' AND name NOT LIKE 'sqlite_%' AND strict = 0",
        None,
    );
    assert!(lax.is_empty(), "not STRICT: {lax:?}");
}

#[test]
fn the_primary_key_of_a_data_table_starts_with_the_tenant() {
    let connection = open();
    for table in tables_of("data") {
        let first = strings(
            &connection,
            "SELECT name FROM pragma_table_info(?1) WHERE pk = 1",
            Some(&table),
        );
        assert_eq!(first, ["tenant_id"], "{table}");
    }
}

#[test]
fn every_index_of_a_data_table_starts_with_the_tenant() {
    let connection = open();
    let mut checked = 0;
    for table in tables_of("data") {
        for index in strings(
            &connection,
            "SELECT name FROM pragma_index_list(?1)",
            Some(&table),
        ) {
            let first = strings(
                &connection,
                "SELECT name FROM pragma_index_info(?1) WHERE seqno = 0",
                Some(&index),
            );
            assert_eq!(first, ["tenant_id"], "{table}: index {index}");
            checked += 1;
        }
    }
    assert!(checked >= 5, "only {checked} indexes were checked");
}

#[test]
fn a_data_table_references_data_tables_by_tenant_and_never_the_directory() {
    let connection = open();
    let planes = table_planes();
    let mut composite = 0;
    for table in tables_of("data") {
        for (referenced, columns) in foreign_keys(&connection, &table) {
            match planes[&referenced].as_str() {
                "data" => {
                    assert!(
                        columns.contains(&("tenant_id".to_owned(), "tenant_id".to_owned())),
                        "{table} references {referenced} without the tenant"
                    );
                    composite += 1;
                }
                "reference" => {}
                other => panic!("{table} references {referenced}, a table of the {other} plane"),
            }
        }
        if table != "tenant_space" {
            assert!(
                !foreign_keys(&connection, &table).is_empty(),
                "{table} is not anchored to a tenant by a foreign key"
            );
        }
    }
    assert!(
        composite >= 7,
        "only {composite} tenant-keyed references were found"
    );
}

#[test]
fn the_directory_and_the_reference_tables_reference_no_data_table() {
    let connection = open();
    let planes = table_planes();
    for table in tables_of("directory") {
        for (referenced, _) in foreign_keys(&connection, &table) {
            assert!(
                ["directory", "reference"].contains(&planes[&referenced].as_str()),
                "{table} references {referenced}"
            );
        }
    }
    for table in tables_of("reference") {
        assert!(foreign_keys(&connection, &table).is_empty(), "{table}");
    }
}

#[test]
fn a_row_cannot_reference_a_row_of_another_tenant() {
    let world = world(Tenants::Both);
    let connection = &world.sqlite.connection;
    let alpha = alpha().id;
    let beta_only: AccountId = beta_data()
        .accounts
        .iter()
        .find(|a| a.name == "BETA Hinode Foods")
        .unwrap()
        .id;

    // A ticket of alpha that points at an account of beta.
    let mut ticket = alpha_data().tickets[0].clone();
    ticket.id = "aaaaaaaa-0000-7000-8000-00000000ff01".parse().unwrap();
    ticket.external_ref = "REF-CROSS".to_owned();
    ticket.account = Some(beta_only);
    let error = insert_ticket(connection, alpha, &ticket).unwrap_err();
    assert!(error.to_string().contains("FOREIGN KEY"), "{error}");

    // The same ticket, unlinked, is accepted.
    ticket.account = None;
    insert_ticket(connection, alpha, &ticket).unwrap();

    // A touchpoint of alpha that points at an account of beta, and one that
    // points at a ticket only beta has.
    let mut touchpoint = alpha_data().touchpoints[0].clone();
    touchpoint.id = "aaaaaaaa-0000-7000-8000-00000000ff02".parse().unwrap();
    touchpoint.account = Some(beta_only);
    let error = insert_touchpoint(connection, alpha, &touchpoint).unwrap_err();
    assert!(error.to_string().contains("FOREIGN KEY"), "{error}");

    touchpoint.account = None;
    touchpoint.ticket = Some(
        beta_data()
            .tickets
            .iter()
            .find(|t| t.subject == "BETA one")
            .unwrap()
            .id,
    );
    let error = insert_touchpoint(connection, alpha, &touchpoint).unwrap_err();
    assert!(error.to_string().contains("FOREIGN KEY"), "{error}");
}

#[test]
fn a_record_needs_the_space_of_its_tenant() {
    let connection = open();
    let account = alpha_data().accounts[0].clone();
    let error = insert_account(&connection, alpha().id, &account).unwrap_err();
    assert!(error.to_string().contains("FOREIGN KEY"), "{error}");
    let source = alpha_data().sources[0].clone();
    let error = insert_source(&connection, alpha().id, &source).unwrap_err();
    assert!(error.to_string().contains("FOREIGN KEY"), "{error}");
}

#[test]
fn the_stored_names_are_the_names_of_the_domain() {
    let world = world(Tenants::Alpha);
    let connection = &world.sqlite.connection;

    let kinds = |table: &str| {
        strings(
            connection,
            &format!("SELECT kind FROM {table} ORDER BY kind"),
            None,
        )
    };
    let mut expected: Vec<&str> = SourceKind::ALL.iter().map(|kind| kind.key()).collect();
    expected.sort_unstable();
    assert_eq!(kinds("source_kind"), expected);
    let mut expected: Vec<&str> = TouchpointKind::ALL.iter().map(|kind| kind.key()).collect();
    expected.sort_unstable();
    assert_eq!(kinds("touchpoint_kind"), expected);

    // Every role and every account scope of the domain can be stored, and
    // nothing else can.
    for (index, role) in Role::ALL.iter().enumerate() {
        for (inner, account_scope) in AccountScope::ALL.iter().enumerate() {
            let user = format!("dddddddd-0000-7000-8000-0000000000{index}{inner}")
                .parse()
                .unwrap();
            insert_user(connection, user, "Someone", "active");
            insert_membership(
                connection,
                alpha().id,
                user,
                role.key(),
                account_scope.key(),
                "active",
            )
            .unwrap();
        }
    }
    let user = "dddddddd-0000-7000-8000-0000000000ff".parse().unwrap();
    insert_user(connection, user, "Someone", "active");
    for (role, account_scope) in [("owner", "all"), ("csm", "everything"), ("", "all")] {
        let error = insert_membership(connection, alpha().id, user, role, account_scope, "active")
            .unwrap_err();
        assert!(
            error.to_string().contains("CHECK"),
            "{role}/{account_scope}: {error}"
        );
    }

    // Every priority of the domain can be stored.
    for (index, priority) in Priority::ALL.iter().enumerate() {
        let mut ticket = alpha_data().tickets[0].clone();
        ticket.id = format!("aaaaaaaa-0000-7000-8000-00000000ee0{index}")
            .parse()
            .unwrap();
        ticket.external_ref = format!("REF-PRIORITY-{index}");
        ticket.priority = *priority;
        insert_ticket(connection, alpha().id, &ticket).unwrap();
    }
    let error = connection
        .execute("UPDATE support_ticket SET priority = 'critical'", [])
        .unwrap_err();
    assert!(error.to_string().contains("CHECK"), "{error}");

    // A kind that is not in the reference table cannot be stored.
    let error = connection
        .execute("UPDATE touchpoint SET kind = 'telepathy'", [])
        .unwrap_err();
    assert!(error.to_string().contains("FOREIGN KEY"), "{error}");
    let error = connection
        .execute("UPDATE source SET kind = 'rumour'", [])
        .unwrap_err();
    assert!(error.to_string().contains("FOREIGN KEY"), "{error}");
}

#[test]
fn a_strict_table_refuses_a_value_of_the_wrong_type() {
    let world = world(Tenants::Alpha);
    let connection = &world.sqlite.connection;
    let error = connection
        .execute("UPDATE support_ticket SET opened_at = 'yesterday'", [])
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("cannot store TEXT value in INTEGER column"),
        "{error}"
    );
    let error = connection
        .execute("UPDATE source SET last_received_at = 1.5", [])
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("cannot store REAL value in INTEGER column"),
        "{error}"
    );
}

#[test]
fn a_ticket_cannot_be_resolved_before_it_was_opened() {
    let world = world(Tenants::Alpha);
    let error = world
        .sqlite
        .connection
        .execute("UPDATE support_ticket SET resolved_at = opened_at - 1", [])
        .unwrap_err();
    assert!(error.to_string().contains("CHECK"), "{error}");
}

/// Texts that probe the rule of a slug: the boundaries of each condition,
/// and a few thousand more that a fixed sequence generates from the
/// characters that matter.
fn slug_candidates() -> Vec<String> {
    let mut candidates: Vec<String> = [
        "",
        "a",
        "ab",
        "abc",
        "a-b",
        "a--b",
        "abc-",
        "-abc",
        "0abc",
        "a0c",
        "abc0",
        "Abc",
        "aBc",
        "a_c",
        "a.c",
        "a c",
        "abc ",
        " abc",
        "a\u{e9}c",
        "abc\n",
        "a/c",
        "a%c",
        "a*c",
        "a?c",
        "a[c",
        "a]c",
        "a^c",
        "a-b-c",
        "a-b--c",
        "sorano",
        "kumori-analytics",
        "t-1",
        "t1-",
        "t--1",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for length in [39, 40, 41] {
        candidates.push("a".repeat(length));
    }
    let alphabet = [
        'a', 'z', '0', '9', '-', '-', 'A', '_', '*', '?', '[', ' ', '\u{e9}',
    ];
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = |bound: usize| {
        // A fixed linear congruential sequence: the same texts in every run.
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap() % bound
    };
    for _ in 0..4000 {
        let length = next(8);
        // Mostly valid characters, so that many texts come close to the rule.
        let text: String = (0..length)
            .map(|_| {
                alphabet[if next(4) == 0 {
                    next(alphabet.len())
                } else {
                    next(5)
                }]
            })
            .collect();
        candidates.push(text);
    }
    candidates
}

#[test]
fn the_database_accepts_exactly_the_slugs_the_domain_accepts() {
    let connection = open();
    let mut accepted = 0;
    for (index, candidate) in slug_candidates().into_iter().enumerate() {
        let by_domain = candidate.parse::<TenantSlug>().is_ok();
        let by_database = connection
            .execute(
                "INSERT INTO tenant (tenant_id, slug, display_name, default_locale, status, created_at) \
                 VALUES (?1, ?2, 'Probe', 'en', 'active', 0)",
                rusqlite::params![format!("probe-{index}"), candidate],
            )
            .is_ok();
        assert_eq!(by_database, by_domain, "{candidate:?}");
        if by_database {
            accepted += 1;
            // The slug is unique; remove the row so that a repeated
            // candidate is judged by the rule and not by uniqueness.
            connection
                .execute("DELETE FROM tenant WHERE slug = ?1", [&candidate])
                .unwrap();
        }
    }
    // The comparison is meaningful only when both answers occur.
    assert!(accepted > 100, "only {accepted} candidates were accepted");
}

#[test]
fn a_source_delivers_a_ticket_once() {
    let world = world(Tenants::Both);
    let connection = &world.sqlite.connection;
    let mut again = alpha_data().tickets[0].clone();
    again.id = "aaaaaaaa-0000-7000-8000-00000000ff03".parse().unwrap();
    let error = insert_ticket(connection, alpha().id, &again).unwrap_err();
    assert!(error.to_string().contains("UNIQUE"), "{error}");

    // The same reference in another tenant is another ticket.
    assert_eq!(
        alpha_data().tickets[0].external_ref,
        beta_data().tickets[0].external_ref
    );
    assert_ne!(alpha().id, beta().id);
}

#[test]
fn an_owner_is_a_user_of_the_directory_by_convention_only() {
    // The data plane holds no foreign key to the directory, so that the two
    // can live in different databases. An owner that the directory does not
    // know is therefore storable; it simply matches no scope.
    let world = world(Tenants::Alpha);
    let mut account = alpha_data().accounts[0].clone();
    account.id = "aaaaaaaa-0000-7000-8000-00000000ff04".parse().unwrap();
    account.owner = Some("eeeeeeee-0000-7000-8000-000000000001".parse().unwrap());
    insert_account(&world.sqlite.connection, alpha().id, &account).unwrap();
    assert_ne!(account.owner, Some(csm()));
}

// --- sessions --------------------------------------------------------------

const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The columns of one row of `session`.
#[derive(Debug, Clone, Copy)]
struct SessionColumns<'a> {
    id: &'a str,
    digest: &'a str,
    user: &'a str,
    method: &'a str,
    started_at: i64,
    expires_at: i64,
    ended_at: Option<i64>,
    end_reason: Option<&'a str>,
}

/// A session that lives, of the user of [`with_a_user`].
const SESSION: SessionColumns<'static> = SessionColumns {
    id: "session-1",
    digest: DIGEST,
    user: USER,
    method: "development",
    started_at: 100,
    expires_at: 200,
    ended_at: None,
    end_reason: None,
};

const USER: &str = "dddddddd-0000-7000-8000-000000000001";

/// A migrated database with one active user.
fn with_a_user() -> Connection {
    let connection = open();
    insert_user(&connection, USER.parse().unwrap(), "Someone", "active");
    connection
}

fn insert_session(connection: &Connection, session: SessionColumns<'_>) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO session (session_id, token_digest, user_id, sign_in_method, started_at, \
                              expires_at, ended_at, end_reason) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![
            session.id,
            session.digest,
            session.user,
            session.method,
            session.started_at,
            session.expires_at,
            session.ended_at,
            session.end_reason
        ],
    )
}

fn refuses(connection: &Connection, session: SessionColumns<'_>, rule: &str) {
    let error = insert_session(connection, session).unwrap_err();
    assert!(error.to_string().contains(rule), "{session:?}: {error}");
}

/// Texts that probe the rule of a token digest: the boundaries of each
/// condition, and a few thousand more that a fixed sequence generates.
fn digest_candidates() -> Vec<String> {
    let mut candidates: Vec<String> = [
        "",
        "0",
        DIGEST,
        &"0".repeat(64),
        &"f".repeat(64),
        &DIGEST[1..],
        &format!("{DIGEST}0"),
        &DIGEST.to_uppercase(),
        &format!("A{}", &DIGEST[1..]),
        &format!("g{}", &DIGEST[1..]),
        &format!(" {}", &DIGEST[1..]),
        // Zero bytes: the functions for text stop at the first one.
        &format!("{DIGEST}\0"),
        &format!("{DIGEST}\0and more"),
        &format!("{}\0{}", &DIGEST[..32], &DIGEST[..31]),
        &format!("\0{}", &DIGEST[1..]),
        // 64 characters that are 65 bytes, 63 that are 64, 32 that are 64.
        &format!("é{}", &DIGEST[1..]),
        &format!("é{}", &DIGEST[2..]),
        &"é".repeat(32),
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let good: Vec<char> = "0123456789abcdef".chars().collect();
    let bad = ['A', 'F', 'g', ' ', '\0', 'é', '*', '?', '['];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = |bound: usize| {
        // A fixed linear congruential sequence: the same texts in every run.
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap() % bound
    };
    for _ in 0..4000 {
        // Mostly the right length and mostly good characters, so that many
        // texts come close to the rule.
        let length = 62 + next(5);
        let text: String = (0..length)
            .map(|_| {
                if next(100) == 0 {
                    bad[next(bad.len())]
                } else {
                    good[next(good.len())]
                }
            })
            .collect();
        candidates.push(text);
    }
    candidates
}

#[test]
fn the_database_accepts_exactly_the_token_digests_the_domain_accepts() {
    let connection = with_a_user();
    let mut accepted = 0;
    for candidate in digest_candidates() {
        let by_domain = candidate.parse::<TokenDigest>().is_ok();
        let inserted = insert_session(
            &connection,
            SessionColumns {
                digest: &candidate,
                ..SESSION
            },
        );
        assert_eq!(inserted.is_ok(), by_domain, "{candidate:?}: {inserted:?}");
        if by_domain {
            accepted += 1;
            // The digest is unique; remove the row so that the next
            // candidate is judged by the rule and not by uniqueness.
            connection.execute("DELETE FROM session", []).unwrap();
        }
    }
    // The comparison is meaningful only when both answers occur.
    assert!(accepted > 100, "only {accepted} candidates were accepted");
}

#[test]
fn a_session_is_ended_with_a_time_and_a_reason_and_within_its_lifetime() {
    let connection = with_a_user();
    let ended = |ended_at, end_reason| SessionColumns {
        ended_at,
        end_reason,
        ..SESSION
    };
    refuses(&connection, ended(Some(150), None), "CHECK");
    refuses(&connection, ended(None, Some("signed_out")), "CHECK");
    refuses(&connection, ended(Some(200), Some("signed_out")), "CHECK");
    refuses(&connection, ended(Some(201), Some("replaced")), "CHECK");
    for expires_at in [100, 99] {
        refuses(
            &connection,
            SessionColumns {
                expires_at,
                ..SESSION
            },
            "CHECK",
        );
    }
    // An end at the start, and one before it: two machines have two clocks.
    for (number, ended_at) in [100, 99].into_iter().enumerate() {
        let id = format!("session-ended-{number}");
        let digest = format!("{number}{}", &DIGEST[1..]);
        let session = SessionColumns {
            id: &id,
            digest: &digest,
            ..ended(Some(ended_at), Some("signed_out"))
        };
        assert_eq!(insert_session(&connection, session), Ok(1), "{session:?}");
    }
}

#[test]
fn a_session_names_a_user_a_method_and_a_reason_that_exist() {
    let connection = with_a_user();
    refuses(
        &connection,
        SessionColumns {
            method: "password",
            ..SESSION
        },
        "FOREIGN KEY",
    );
    refuses(
        &connection,
        SessionColumns {
            ended_at: Some(150),
            end_reason: Some("forgotten"),
            ..SESSION
        },
        "FOREIGN KEY",
    );
    refuses(
        &connection,
        SessionColumns {
            user: "dddddddd-0000-7000-8000-000000000002",
            ..SESSION
        },
        "FOREIGN KEY",
    );
    assert_eq!(insert_session(&connection, SESSION), Ok(1));
}

#[test]
fn the_stored_names_of_the_sign_in_methods_are_those_of_the_domain() {
    let stored = strings(
        &open(),
        "SELECT method FROM sign_in_method ORDER BY method",
        None,
    );
    let mut expected: Vec<&str> = SignInMethod::ALL
        .iter()
        .map(|method| method.key())
        .collect();
    expected.sort_unstable();
    assert_eq!(stored, expected);
}

// --- the audit record of the control plane ---------------------------------

fn insert_event(
    connection: &Connection,
    id: &str,
    event_type: &str,
    detail: &str,
) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO directory_audit_event (event_id, occurred_at, event_type, actor_user_id, \
                                            target_id, request_reference, detail) \
         VALUES (?1, 100, ?2, 'actor', 'target', 'reference', ?3)",
        [id, event_type, detail],
    )
}

fn events(connection: &Connection) -> Vec<Vec<Value>> {
    let mut statement = connection
        .prepare("SELECT * FROM directory_audit_event ORDER BY event_id")
        .unwrap();
    let columns = statement.column_count();
    let rows = statement.query_map([], |row| {
        (0..columns)
            .map(|column| row.get::<_, Value>(column))
            .collect()
    });
    rows.unwrap().map(Result::unwrap).collect()
}

/// A migrated database whose audit record holds one event.
fn with_an_event() -> Connection {
    let connection = open();
    insert_event(&connection, "event-1", "session.started", "{}").unwrap();
    connection
}

/// The statement is refused by a trigger, and the record is as it was.
fn the_record_refuses(connection: &Connection, sql: &str, reason: &str) {
    let before = events(connection);
    assert_eq!(before.len(), 1);
    match connection.execute(sql, []) {
        Err(error) => assert!(error.to_string().contains(reason), "{sql}: {error}"),
        Ok(rows) => panic!("{sql}: accepted, {rows} rows"),
    }
    assert_eq!(events(connection), before, "{sql}");
}

#[test]
fn an_audit_event_is_never_changed() {
    let connection = with_an_event();
    the_record_refuses(
        &connection,
        "UPDATE directory_audit_event SET actor_user_id = 'somebody else'",
        "an audit event is never changed",
    );
}

#[test]
fn an_audit_event_is_never_removed() {
    let connection = with_an_event();
    the_record_refuses(
        &connection,
        "DELETE FROM directory_audit_event",
        "an audit event is never removed",
    );
}

#[test]
fn an_audit_event_is_never_replaced() {
    let connection = with_an_event();
    let row = "(event_id, occurred_at, event_type, actor_user_id, target_id, request_reference, \
               detail) VALUES ('event-1', 200, 'session.ended', 'another', 'another', 'another', \
               '{}')";
    for sql in [
        format!("INSERT OR REPLACE INTO directory_audit_event {row}"),
        format!("REPLACE INTO directory_audit_event {row}"),
        format!(
            "INSERT INTO directory_audit_event {row} \
             ON CONFLICT (event_id) DO UPDATE SET actor_user_id = 'somebody else'"
        ),
        format!("INSERT OR IGNORE INTO directory_audit_event {row}"),
    ] {
        the_record_refuses(&connection, &sql, "an audit event is never replaced");
    }
}

#[test]
fn an_event_has_a_type_of_the_vocabulary() {
    let connection = open();
    let error = insert_event(&connection, "event-1", "session.paused", "{}").unwrap_err();
    assert!(error.to_string().contains("FOREIGN KEY"), "{error}");
}

#[test]
fn a_detail_is_an_object_with_nothing_between_or_after_its_parts() {
    let connection = open();
    for (number, detail) in [
        "not JSON",
        "",
        "[1]",
        "1",
        "{\"a\": 1}",
        "{ }",
        "{\"a\":1}\0and more",
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("refused-{number}");
        let error = insert_event(&connection, &id, "session.started", detail)
            .expect_err(detail)
            .to_string();
        assert!(
            error.contains("CHECK") || error.contains("malformed JSON"),
            "{detail:?}: {error}"
        );
    }
    assert_eq!(
        insert_event(
            &connection,
            "accepted",
            "session.started",
            "{\"a\":1,\"b\":\"x\"}"
        ),
        Ok(1)
    );
}
