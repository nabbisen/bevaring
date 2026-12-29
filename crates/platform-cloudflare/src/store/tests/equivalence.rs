//! The in-memory store that other crates test against behaves like the
//! real adapter: for the same records, every port returns the same result.

use bevaring_backend::accounts::{account_detail, list_accounts};
use bevaring_backend::ports::{AccountStore, EvidenceStore};
use bevaring_backend::testing::block_on;
use bevaring_core::time::Timestamp;

use crate::store::SqlStore;
use crate::test_support::{NOW, Tenants, World, ago, alpha, beta, every_account, scopes, world};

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
