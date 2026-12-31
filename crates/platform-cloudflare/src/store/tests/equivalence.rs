//! The in-memory store that other crates test against behaves like the
//! real adapter: for the same records, every port returns the same result,
//! and the same changes give the same outcomes.

use bevaring_backend::accounts::{account_detail, list_accounts};
use bevaring_backend::ports::{
    AccountStore, ChangeOutcome, ChangeStamp, Directory, DirectoryChanges, EvidenceStore,
    PortError, Replacement, SessionEnd, SessionStart,
};
use bevaring_backend::testing::{MemoryStore, block_on};
use bevaring_core::access::Principal;
use bevaring_core::id::UserId;
use bevaring_core::session::{SignInMethod, TokenDigest};
use bevaring_core::time::Timestamp;

use crate::store::SqlStore;
use crate::test_support::{
    NOW, Sequence, Sqlite, Tenants, World, ago, alpha, beta, digest_of, every_account, insert_user,
    numbered, open, scopes, world,
};

#[test]
fn every_port_returns_what_the_in_memory_store_returns() {
    let World { sqlite, memory } = world(Tenants::Both);
    let sql = SqlStore::new(sqlite);
    let instants = [
        ago(100_000),
        ago(100),
        ago(14),
        ago(4),
        ago(3),
        ago(0),
        ago(-100_000),
    ];
    let mut compared = 0;

    for tenant in [alpha(), beta()] {
        for scope in scopes(&tenant) {
            let context = format!("{} {:?}", tenant.slug.as_str(), scope.account_scope());

            assert_eq!(
                block_on(sql.list(&scope)).unwrap(),
                block_on(memory.list(&scope)).unwrap(),
                "list, {context}"
            );
            assert_eq!(
                block_on(sql.sources(&scope)).unwrap(),
                block_on(memory.sources(&scope)).unwrap(),
                "sources, {context}"
            );
            assert_eq!(
                block_on(sql.unlinked_ticket_count(&scope)).unwrap(),
                block_on(memory.unlinked_ticket_count(&scope)).unwrap(),
                "unlinked_ticket_count, {context}"
            );
            for since in instants {
                assert_eq!(
                    block_on(sql.high_priority_tickets(&scope, since)).unwrap(),
                    block_on(memory.high_priority_tickets(&scope, since)).unwrap(),
                    "high_priority_tickets, {context}, {since:?}"
                );
                compared += 1;
            }
            for account in every_account() {
                assert_eq!(
                    block_on(sql.find(&scope, account)).unwrap(),
                    block_on(memory.find(&scope, account)).unwrap(),
                    "find, {context}, {account}"
                );
                for since in instants {
                    assert_eq!(
                        block_on(sql.high_priority_tickets_of(&scope, account, since)).unwrap(),
                        block_on(memory.high_priority_tickets_of(&scope, account, since)).unwrap(),
                        "high_priority_tickets_of, {context}, {account}, {since:?}"
                    );
                    compared += 1;
                }
                for limit in [0, 1, 2, 1000] {
                    assert_eq!(
                        block_on(sql.touchpoints_of(&scope, account, limit)).unwrap(),
                        block_on(memory.touchpoints_of(&scope, account, limit)).unwrap(),
                        "touchpoints_of, {context}, {account}, {limit}"
                    );
                    compared += 1;
                }
            }
        }
    }
    assert!(compared > 300, "only {compared} comparisons were made");
}

#[test]
fn the_use_cases_return_the_same_through_both_stores() {
    let World { sqlite, memory } = world(Tenants::Both);
    let sql = SqlStore::new(sqlite);
    let now = Timestamp::from_unix_millis(NOW);

    for tenant in [alpha(), beta()] {
        for scope in scopes(&tenant) {
            let through_sql = block_on(list_accounts(&scope, &sql, &sql, now)).unwrap();
            let through_memory = block_on(list_accounts(&scope, &memory, &memory, now)).unwrap();
            assert_eq!(through_sql, through_memory);
            assert!(!through_sql.accounts.is_empty());

            for account in every_account() {
                let through_sql = block_on(account_detail(&scope, &sql, &sql, account, now));
                let through_memory =
                    block_on(account_detail(&scope, &memory, &memory, account, now));
                match (through_sql, through_memory) {
                    (Ok(a), Ok(b)) => assert_eq!(a, b),
                    (Err(a), Err(b)) => assert_eq!(a.to_string(), b.to_string()),
                    (a, b) => panic!("{account}: {a:?} differs from {b:?}"),
                }
            }
        }
    }
}

#[test]
fn the_first_signal_is_raised_for_the_account_with_the_growing_backlog() {
    let World { sqlite, .. } = world(Tenants::Both);
    let sql = SqlStore::new(sqlite);
    let now = Timestamp::from_unix_millis(NOW);
    let list = block_on(list_accounts(&scopes(&alpha())[0], &sql, &sql, now)).unwrap();
    let raised: Vec<(&str, bool)> = list
        .accounts
        .iter()
        .map(|overview| {
            (
                overview.account.name.as_str(),
                overview.evaluation.is_raised(),
            )
        })
        .collect();
    // Kita Robotics: two high-priority tickets were open at the start of
    // the window, four at its end.
    assert_eq!(
        raised,
        [
            ("Aozora Logistics", false),
            ("Kita Robotics", true),
            ("Minato Retail", false),
            ("Sakura Shared", false)
        ]
    );
    assert_eq!(list.unlinked_tickets, 1);
}

/// One change, or one deactivation, of a generated sequence.
enum Step {
    Start(SessionStart),
    End(SessionEnd),
    Deactivate(UserId),
}

/// The sequences of a test run, their length, and the lifetime of a session
/// in them: short, so that sessions expire within a sequence.
const SEQUENCES: u64 = 200;
const STEPS: u64 = 30;
const LIFETIME: i64 = 120;

/// Says whether the two stores answered alike: the same outcome, or both an
/// error, whose words are each store's own.
fn alike(
    sql: &Result<ChangeOutcome, PortError>,
    memory: &Result<ChangeOutcome, PortError>,
) -> bool {
    match (sql, memory) {
        (Ok(sql), Ok(memory)) => sql == memory,
        (Err(_), Err(_)) => true,
        _ => false,
    }
}

#[test]
fn the_changes_of_the_two_stores_give_the_same_outcomes_and_the_same_users() {
    let users: [UserId; 4] = [1, 2, 3, 4].map(|number| numbered(0x0000_0001, number));
    let (mut applied, mut nothing, mut failed, mut found) = (0, 0, 0, 0);
    for number in 0..SEQUENCES {
        let mut sequence = Sequence::new(number + 7);
        let connection = open();
        let mut memory = MemoryStore::new();
        // The last user does not exist, and the one before is not active.
        for (index, user) in users.iter().take(3).enumerate() {
            let active = index < 2;
            let status = if active { "active" } else { "inactive" };
            insert_user(&connection, *user, "Someone", status);
            if active {
                memory.add_principal(Principal::from_directory(
                    *user,
                    "Someone".to_owned(),
                    Vec::new(),
                ));
            }
        }
        let sqlite = Sqlite { connection };
        let sql = SqlStore::new(&sqlite);

        let mut digests: Vec<TokenDigest> = vec![digest_of(0xffff)];
        let mut at = NOW;
        let mut ids = 0x100;
        for _ in 0..STEPS {
            at += i64::try_from(sequence.below(20)).unwrap();
            ids += 10;
            let stamp = ChangeStamp {
                at: Timestamp::from_unix_millis(at),
                event: numbered(0x0000_0003, ids),
                reference: numbered(0x0000_0004, ids),
            };
            let any_digest = |sequence: &mut Sequence, digests: &[TokenDigest]| {
                digests[sequence.below(digests.len())].clone()
            };
            let step = match sequence.below(8) {
                0..=4 => {
                    // Now and then a digest that was used, a lifetime that
                    // ends at its start, or one identifier for two events.
                    let digest = if sequence.chance(12) {
                        any_digest(&mut sequence, &digests)
                    } else {
                        digest_of(ids)
                    };
                    let expires_at = if sequence.chance(15) {
                        at
                    } else {
                        at + LIFETIME
                    };
                    let replaces = sequence.chance(2).then(|| Replacement {
                        digest: any_digest(&mut sequence, &digests),
                        event: if sequence.chance(10) {
                            stamp.event
                        } else {
                            numbered(0x0000_0003, ids + 1)
                        },
                    });
                    Step::Start(SessionStart {
                        user: users[sequence.below(users.len())],
                        method: SignInMethod::Development,
                        session: numbered(0x0000_0002, ids),
                        digest,
                        expires_at: Timestamp::from_unix_millis(expires_at),
                        stamp,
                        replaces,
                    })
                }
                5 | 6 => Step::End(SessionEnd {
                    digest: any_digest(&mut sequence, &digests),
                    stamp,
                }),
                _ => Step::Deactivate(users[sequence.below(2)]),
            };

            let outcome = match &step {
                Step::Start(start) => {
                    let outcome = block_on(sql.start_session(start));
                    let other = block_on(memory.start_session(start));
                    assert!(alike(&outcome, &other), "{number}: {outcome:?} {other:?}");
                    if outcome == Ok(ChangeOutcome::Applied) {
                        digests.push(start.digest.clone());
                    }
                    Some(outcome)
                }
                Step::End(end) => {
                    let outcome = block_on(sql.end_session(end));
                    let other = block_on(memory.end_session(end));
                    assert!(alike(&outcome, &other), "{number}: {outcome:?} {other:?}");
                    Some(outcome)
                }
                Step::Deactivate(user) => {
                    sqlite
                        .connection
                        .execute(
                            "UPDATE app_user SET status = 'inactive' WHERE user_id = ?1",
                            [user.to_string()],
                        )
                        .unwrap();
                    memory.remove_principal(*user);
                    None
                }
            };
            match outcome {
                Some(Ok(ChangeOutcome::Applied)) => applied += 1,
                Some(Ok(ChangeOutcome::NothingChanged)) => nothing += 1,
                Some(Err(_)) => failed += 1,
                None => {}
            }

            for digest in &digests {
                for instant in [at, at + LIFETIME - 1, at + LIFETIME] {
                    let instant = Timestamp::from_unix_millis(instant);
                    let user = block_on(sql.session_user(digest, instant)).unwrap();
                    assert_eq!(
                        block_on(memory.session_user(digest, instant)).unwrap(),
                        user,
                        "{number}: {digest}"
                    );
                    found += usize::from(user.is_some());
                }
            }
        }
    }
    // The comparison is meaningful only when every answer occurs.
    assert!(
        applied > 500 && nothing > 500 && failed > 100 && found > 1000,
        "{applied} applied, {nothing} changed nothing, {failed} failed, {found} found"
    );
}
