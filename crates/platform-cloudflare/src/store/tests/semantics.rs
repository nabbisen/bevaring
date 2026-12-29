//! What each port returns, stated example by example.

use bevaring_backend::ports::{AccountStore, Directory, EvidenceStore, PortError};
use bevaring_backend::testing::block_on;
use bevaring_core::access::{AccountScope, Role};
use bevaring_core::id::{AccountId, UserId};

use crate::store::SqlStore;
use crate::test_support::{
    Sqlite, Tenants, World, ago, alpha, alpha_data, beta, csm, manager, scopes, world,
};

fn store(tenants: Tenants) -> SqlStore<Sqlite> {
    SqlStore::new(world(tenants).sqlite)
}

fn account_named(name: &str) -> AccountId {
    alpha_data()
        .accounts
        .iter()
        .find(|account| account.name == name)
        .unwrap()
        .id
}

#[test]
fn accounts_are_listed_by_name() {
    let store = store(Tenants::Both);
    let scope = &scopes(&alpha())[0];
    let names: Vec<String> = block_on(store.list(scope))
        .unwrap()
        .into_iter()
        .map(|account| account.name)
        .collect();
    assert_eq!(
        names,
        [
            "Aozora Logistics",
            "Kita Robotics",
            "Minato Retail",
            "Sakura Shared"
        ]
    );
}

#[test]
fn an_assigned_scope_covers_only_the_accounts_the_person_owns() {
    let store = store(Tenants::Both);
    let assigned = &scopes(&alpha())[1];
    let names: Vec<String> = block_on(store.list(assigned))
        .unwrap()
        .into_iter()
        .map(|account| account.name)
        .collect();
    assert_eq!(names, ["Kita Robotics", "Sakura Shared"]);

    let other = account_named("Aozora Logistics");
    assert_eq!(block_on(store.find(assigned, other)).unwrap(), None);
    assert!(
        block_on(store.high_priority_tickets_of(assigned, other, ago(14)))
            .unwrap()
            .is_empty()
    );
    assert!(
        block_on(store.touchpoints_of(assigned, other, 10))
            .unwrap()
            .is_empty()
    );

    let everything = &scopes(&alpha())[0];
    assert_eq!(
        block_on(store.find(everything, other))
            .unwrap()
            .unwrap()
            .name,
        "Aozora Logistics"
    );
    assert_eq!(
        block_on(store.touchpoints_of(everything, other, 10))
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn high_priority_tickets_leave_out_normal_resolved_and_unlinked_ones() {
    let store = store(Tenants::Both);
    let subjects = |scope_index: usize| -> Vec<String> {
        let scope = &scopes(&alpha())[scope_index];
        block_on(store.high_priority_tickets(scope, ago(14)))
            .unwrap()
            .into_iter()
            .map(|ticket| ticket.subject)
            .collect()
    };
    // Ordered by opening time. "Old outage" was resolved before the
    // instant, "Question" has normal priority, "Unknown sender" is linked
    // to no account.
    assert_eq!(
        subjects(0),
        [
            "Login fails",
            "Report broken",
            "Recent outage",
            "Export is slow",
            "Sync stopped",
            "Shared account issue",
            "Invoice wrong"
        ]
    );
    // The assigned scope does not contain the account of "Report broken".
    assert_eq!(
        subjects(1),
        [
            "Login fails",
            "Recent outage",
            "Export is slow",
            "Sync stopped",
            "Shared account issue",
            "Invoice wrong"
        ]
    );
}

#[test]
fn the_instant_decides_which_resolved_tickets_are_included() {
    let store = store(Tenants::Alpha);
    let scope = &scopes(&alpha())[0];
    let kita = account_named("Kita Robotics");
    let subjects = |days: i64| -> Vec<String> {
        block_on(store.high_priority_tickets_of(scope, kita, ago(days)))
            .unwrap()
            .into_iter()
            .map(|ticket| ticket.subject)
            .collect()
    };
    assert_eq!(
        subjects(14),
        [
            "Login fails",
            "Recent outage",
            "Export is slow",
            "Sync stopped",
            "Invoice wrong"
        ]
    );
    // Seen from long ago, the old outage was not yet resolved.
    assert_eq!(subjects(100)[0], "Old outage");
    assert_eq!(subjects(100).len(), 6);
    // A ticket resolved exactly at the instant counts as resolved by then.
    assert!(!subjects(3).contains(&"Recent outage".to_owned()));
    assert!(subjects(4).contains(&"Recent outage".to_owned()));
}

#[test]
fn a_ticket_is_returned_with_every_field() {
    let store = store(Tenants::Alpha);
    let scope = &scopes(&alpha())[0];
    let kita = account_named("Kita Robotics");
    let returned = block_on(store.high_priority_tickets_of(scope, kita, ago(14))).unwrap();
    let expected: Vec<_> = alpha_data()
        .tickets
        .into_iter()
        .filter(|ticket| returned.iter().any(|candidate| candidate.id == ticket.id))
        .collect();
    assert_eq!(returned.len(), 5);
    for ticket in &expected {
        assert!(returned.contains(ticket), "{ticket:?}");
    }
}

#[test]
fn touchpoints_are_newest_first_and_limited() {
    let store = store(Tenants::Both);
    let scope = &scopes(&alpha())[0];
    let kita = account_named("Kita Robotics");
    let summaries = |limit: u32| -> Vec<String> {
        block_on(store.touchpoints_of(scope, kita, limit))
            .unwrap()
            .into_iter()
            .map(|touchpoint| touchpoint.summary)
            .collect()
    };
    assert_eq!(summaries(10), ["Escalation call", "Quarterly review"]);
    assert_eq!(summaries(1), ["Escalation call"]);
    assert!(summaries(0).is_empty());
}

#[test]
fn unlinked_tickets_are_counted_for_the_tenant() {
    let store = store(Tenants::Both);
    for scope in scopes(&alpha()) {
        assert_eq!(block_on(store.unlinked_ticket_count(&scope)).unwrap(), 1);
    }
    assert_eq!(
        block_on(store.unlinked_ticket_count(&scopes(&beta())[0])).unwrap(),
        2
    );
}

#[test]
fn sources_are_listed_by_name_with_their_horizon() {
    let store = store(Tenants::Both);
    let sources = block_on(store.sources(&scopes(&alpha())[0])).unwrap();
    let listed: Vec<(&str, bool)> = sources
        .iter()
        .map(|source| {
            (
                source.display_name.as_str(),
                source.last_received_at.is_some(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        [("Alpha archive", false), ("Alpha support desk", true)]
    );
    assert_eq!(sources[1].last_received_at, Some(ago(1)));
}

#[test]
fn a_principal_has_its_active_memberships_in_active_tenants() {
    let World { sqlite, .. } = world(Tenants::Both);
    let store = SqlStore::new(sqlite);
    let memberships = |user: UserId| -> Option<Vec<(String, Role, AccountScope)>> {
        block_on(store.principal(user)).unwrap().map(|principal| {
            principal
                .memberships()
                .iter()
                .map(|m| (m.tenant.slug.as_str().to_owned(), m.role, m.account_scope))
                .collect()
        })
    };

    assert_eq!(
        memberships(manager()).unwrap(),
        [
            ("alpha".to_owned(), Role::CsManager, AccountScope::All),
            ("beta".to_owned(), Role::CsManager, AccountScope::All)
        ]
    );
    assert_eq!(
        memberships(csm()).unwrap(),
        [
            ("alpha".to_owned(), Role::Csm, AccountScope::Assigned),
            ("beta".to_owned(), Role::Csm, AccountScope::Assigned)
        ]
    );
    let principal = block_on(store.principal(manager())).unwrap().unwrap();
    assert_eq!(principal.display_name(), "Manager");
    assert_eq!(principal.user(), manager());

    // A user the directory does not know.
    let stranger: UserId = "eeeeeeee-0000-7000-8000-000000000009".parse().unwrap();
    assert_eq!(memberships(stranger), None);
}

#[test]
fn an_inactive_membership_a_suspended_tenant_and_an_inactive_user_grant_nothing() {
    let World { sqlite, .. } = world(Tenants::Both);
    let run = |sql: &str, parameter: String| {
        assert_eq!(
            sqlite.connection.execute(sql, [parameter]).unwrap(),
            1,
            "{sql}"
        );
    };
    run(
        "UPDATE membership SET status = 'inactive' WHERE user_id = ?1 AND tenant_id = \
         (SELECT tenant_id FROM tenant WHERE slug = 'beta')",
        manager().to_string(),
    );
    run(
        "UPDATE tenant SET status = 'suspended' WHERE tenant_id = ?1",
        alpha().id.to_string(),
    );
    run(
        "UPDATE app_user SET status = 'inactive' WHERE user_id = ?1",
        csm().to_string(),
    );

    let store = SqlStore::new(sqlite);
    // The manager: the membership in beta is inactive, and alpha is
    // suspended. The user exists and has no membership left.
    let principal = block_on(store.principal(manager())).unwrap().unwrap();
    assert!(principal.memberships().is_empty());
    assert!(principal.scope_for(&alpha().slug).is_err());
    assert!(principal.scope_for(&beta().slug).is_err());
    // The inactive user is no principal at all.
    assert_eq!(block_on(store.principal(csm())).unwrap(), None);
}

#[test]
fn a_malformed_stored_identifier_is_reported_and_not_skipped() {
    let World { sqlite, .. } = world(Tenants::Alpha);
    sqlite
        .connection
        .execute(
            "INSERT INTO account (tenant_id, account_id, name, created_at) VALUES (?1, 'not-a-uuid', 'Broken', 0)",
            [alpha().id.to_string()],
        )
        .unwrap();
    let store = SqlStore::new(sqlite);
    let result = block_on(store.list(&scopes(&alpha())[0]));
    match result {
        Err(PortError::InvalidRecord(message)) => {
            assert!(message.contains("account.account_id"), "{message}");
            assert!(!message.contains("not-a-uuid"), "{message}");
        }
        other => panic!("expected an invalid record, got {other:?}"),
    }
}
