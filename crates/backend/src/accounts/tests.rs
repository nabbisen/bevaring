use bevaring_core::access::{AccessError, AccountScope, Membership, Principal, Role, TenantRef};
use bevaring_core::evidence::{Priority, SourceKind, SupportTicket, TouchpointKind};
use bevaring_core::id::{SourceId, TenantId, TicketId, TouchpointId, UserId};
use bevaring_core::signal::NotEvaluableReason;
use bevaring_core::signal::support_backlog::{EvidenceItem, EvidenceRole, Window};
use bevaring_core::time::days;
use bevaring_core::uuid::Uuid;

use super::*;
use crate::ports::PortError;
use crate::testing::{MemoryStore, block_on};

const ALPHA: u128 = 0xA000;
const BETA: u128 = 0xB000;
const MANAGER: u128 = 0x1;
const CSM: u128 = 0x2;

fn uuid(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

fn now() -> Timestamp {
    Timestamp::parse_rfc3339("2026-12-29T12:00:00Z").unwrap()
}

fn ago(day_count: u32) -> Timestamp {
    now().minus(days(day_count))
}

fn membership(tenant: u128, slug: &str, role: Role, account_scope: AccountScope) -> Membership {
    Membership {
        tenant: TenantRef {
            id: TenantId::from_uuid(uuid(tenant)),
            slug: slug.parse().unwrap(),
            display_name: slug.to_owned(),
        },
        role,
        account_scope,
    }
}

fn scope(
    user: u128,
    tenant: u128,
    slug: &str,
    role: Role,
    account_scope: AccountScope,
) -> TenantScope {
    Principal::from_directory(
        UserId::from_uuid(uuid(user)),
        "Person".to_owned(),
        vec![membership(tenant, slug, role, account_scope)],
    )
    .scope_for(&slug.parse().unwrap())
    .unwrap()
}

fn manager_of_alpha() -> TenantScope {
    scope(MANAGER, ALPHA, "alpha", Role::CsManager, AccountScope::All)
}

fn account(n: u128, name: &str, owner: Option<u128>) -> Account {
    Account {
        id: AccountId::from_uuid(uuid(n)),
        name: name.to_owned(),
        owner: owner.map(|user| UserId::from_uuid(uuid(user))),
    }
}

fn source(n: u128, last_received_at: Option<Timestamp>) -> Source {
    Source {
        id: SourceId::from_uuid(uuid(n)),
        kind: SourceKind::Demonstration,
        display_name: "Demonstration data".to_owned(),
        last_received_at,
    }
}

fn ticket(n: u128, linked: Option<u128>, priority: Priority, opened: Timestamp) -> SupportTicket {
    SupportTicket {
        id: TicketId::from_uuid(uuid(n)),
        account: linked.map(|account| AccountId::from_uuid(uuid(account))),
        source: SourceId::from_uuid(uuid(0x50)),
        external_ref: format!("T-{n}"),
        subject: format!("Subject {n}"),
        priority,
        opened_at: opened,
        resolved_at: None,
        received_at: opened,
    }
}

fn touchpoint(n: u128, linked: u128, occurred_at: Timestamp) -> Touchpoint {
    Touchpoint {
        id: TouchpointId::from_uuid(uuid(n)),
        account: Some(AccountId::from_uuid(uuid(linked))),
        source: SourceId::from_uuid(uuid(0x50)),
        kind: TouchpointKind::Meeting,
        occurred_at,
        received_at: occurred_at,
        summary: format!("Touchpoint {n}"),
        ticket: None,
    }
}

/// Two tenants. Alpha has three accounts: one with a growing backlog, owned
/// by the CSM; one quiet; one owned by nobody. Beta has one account with a
/// backlog of its own.
fn store() -> MemoryStore {
    let mut store = MemoryStore::new();

    let alpha = store.tenant_mut(TenantId::from_uuid(uuid(ALPHA)));
    alpha.accounts = vec![
        account(0xA1, "Kita Robotics", Some(CSM)),
        account(0xA2, "Aozora Logistics", Some(MANAGER)),
        account(0xA3, "Minato Retail", None),
    ];
    alpha.sources = vec![source(0x50, Some(ago(1)))];
    alpha.tickets = vec![
        ticket(0x101, Some(0xA1), Priority::High, ago(40)),
        ticket(0x102, Some(0xA1), Priority::Urgent, ago(10)),
        ticket(0x103, Some(0xA1), Priority::High, ago(6)),
        ticket(0x104, Some(0xA1), Priority::High, ago(2)),
        ticket(0x105, Some(0xA1), Priority::Normal, ago(2)),
        ticket(0x106, Some(0xA2), Priority::High, ago(30)),
        ticket(0x107, None, Priority::Urgent, ago(3)),
    ];
    alpha.touchpoints = vec![
        touchpoint(0x201, 0xA1, ago(10)),
        touchpoint(0x202, 0xA1, ago(2)),
        touchpoint(0x203, 0xA2, ago(5)),
    ];

    let beta = store.tenant_mut(TenantId::from_uuid(uuid(BETA)));
    beta.accounts = vec![account(0xB1, "Hinode Foods", None)];
    beta.sources = vec![source(0x51, Some(ago(1)))];
    beta.tickets = vec![
        ticket(0x301, Some(0xB1), Priority::High, ago(5)),
        ticket(0x302, Some(0xB1), Priority::High, ago(4)),
        ticket(0x303, Some(0xB1), Priority::High, ago(3)),
    ];
    beta.touchpoints = vec![touchpoint(0x401, 0xB1, ago(1))];
    store
}

fn names(list: &AccountList) -> Vec<&str> {
    list.accounts
        .iter()
        .map(|overview| overview.account.name.as_str())
        .collect()
}

#[test]
fn a_manager_sees_every_account_of_the_tenant_ordered_by_name() {
    let store = store();
    let list = block_on(list_accounts(&manager_of_alpha(), &store, &store, now())).unwrap();
    assert_eq!(
        names(&list),
        ["Aozora Logistics", "Kita Robotics", "Minato Retail"]
    );
    assert_eq!(list.unlinked_tickets, 1);
    assert_eq!(list.parameters, Parameters::default());
    assert!(list.demonstration);
}

#[test]
fn the_list_carries_the_signal_of_each_account() {
    let store = store();
    let list = block_on(list_accounts(&manager_of_alpha(), &store, &store, now())).unwrap();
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
    assert_eq!(
        raised,
        [
            ("Aozora Logistics", false),
            ("Kita Robotics", true),
            ("Minato Retail", false)
        ]
    );
}

#[test]
fn a_csm_sees_only_the_accounts_assigned_to_them() {
    let store = store();
    let scope = scope(CSM, ALPHA, "alpha", Role::Csm, AccountScope::Assigned);
    let list = block_on(list_accounts(&scope, &store, &store, now())).unwrap();
    assert_eq!(names(&list), ["Kita Robotics"]);

    let other = AccountId::from_uuid(uuid(0xA2));
    let result = block_on(account_detail(&scope, &store, &store, other, now()));
    assert!(matches!(result, Err(UseCaseError::NotFound)), "{result:?}");
}

#[test]
fn administrative_roles_cannot_read_customer_content() {
    let store = store();
    for role in [Role::TenantAdmin, Role::IntegrationOperator] {
        let scope = scope(MANAGER, ALPHA, "alpha", role, AccountScope::All);
        let list = block_on(list_accounts(&scope, &store, &store, now()));
        assert!(
            matches!(
                list,
                Err(UseCaseError::Access(AccessError::PermissionDenied {
                    permission: Permission::AccountRead
                }))
            ),
            "{role:?}: {list:?}"
        );
        let detail = block_on(account_detail(
            &scope,
            &store,
            &store,
            AccountId::from_uuid(uuid(0xA1)),
            now(),
        ));
        assert!(
            matches!(detail, Err(UseCaseError::Access(_))),
            "{role:?}: {detail:?}"
        );
    }
}

#[test]
fn a_read_only_member_can_read() {
    let store = store();
    let scope = scope(MANAGER, ALPHA, "alpha", Role::ReadOnly, AccountScope::All);
    assert_eq!(
        block_on(list_accounts(&scope, &store, &store, now()))
            .unwrap()
            .accounts
            .len(),
        3
    );
}

#[test]
fn another_tenants_account_is_not_found_and_never_listed() {
    let store = store();
    let alpha = manager_of_alpha();

    let list = block_on(list_accounts(&alpha, &store, &store, now())).unwrap();
    assert!(!names(&list).contains(&"Hinode Foods"));

    // The identifier of an account of beta, asked for with a scope of alpha.
    let foreign = AccountId::from_uuid(uuid(0xB1));
    let result = block_on(account_detail(&alpha, &store, &store, foreign, now()));
    assert!(matches!(result, Err(UseCaseError::NotFound)), "{result:?}");

    // And the other way round.
    let beta = scope(MANAGER, BETA, "beta", Role::CsManager, AccountScope::All);
    let list = block_on(list_accounts(&beta, &store, &store, now())).unwrap();
    assert_eq!(names(&list), ["Hinode Foods"]);
    assert_eq!(list.unlinked_tickets, 0);
    let result = block_on(account_detail(
        &beta,
        &store,
        &store,
        AccountId::from_uuid(uuid(0xA1)),
        now(),
    ));
    assert!(matches!(result, Err(UseCaseError::NotFound)), "{result:?}");
}

#[test]
fn an_account_that_does_not_exist_is_not_found() {
    let store = store();
    let result = block_on(account_detail(
        &manager_of_alpha(),
        &store,
        &store,
        AccountId::from_uuid(uuid(0xDEAD)),
        now(),
    ));
    assert!(matches!(result, Err(UseCaseError::NotFound)), "{result:?}");
}

#[test]
fn the_detail_returns_exactly_the_evidence_of_the_evaluation() {
    let store = store();
    let detail = block_on(account_detail(
        &manager_of_alpha(),
        &store,
        &store,
        AccountId::from_uuid(uuid(0xA1)),
        now(),
    ))
    .unwrap();

    let Evaluation::Evaluated(finding) = &detail.evaluation else {
        panic!("expected a finding, got {:?}", detail.evaluation);
    };
    assert!(finding.raised);
    assert_eq!((finding.open_at_start, finding.open_at_end), (1, 4));
    assert!(!finding.freshness.is_stale());

    let evidence: Vec<TicketId> = finding.evidence.iter().map(|item| item.ticket).collect();
    let returned: Vec<TicketId> = detail.tickets.iter().map(|ticket| ticket.id).collect();
    assert_eq!(evidence, returned);
    assert_eq!(
        finding.evidence.last().unwrap().role,
        EvidenceRole::OpenBeforeWindow
    );
    // The normal-priority ticket and the unlinked ticket are not evidence.
    assert!(!returned.contains(&TicketId::from_uuid(uuid(0x105))));
    assert!(!returned.contains(&TicketId::from_uuid(uuid(0x107))));
    assert_eq!(detail.unlinked_tickets, 1);
}

#[test]
fn the_timeline_is_newest_first_and_says_when_it_is_cut() {
    let mut store = store();
    let detail = block_on(account_detail(
        &manager_of_alpha(),
        &store,
        &store,
        AccountId::from_uuid(uuid(0xA1)),
        now(),
    ))
    .unwrap();
    let ids: Vec<u128> = detail
        .touchpoints
        .iter()
        .map(|t| t.id.as_uuid().as_u128())
        .collect();
    assert_eq!(ids, [0x202, 0x201]);
    assert!(!detail.timeline_truncated);

    let alpha = store.tenant_mut(TenantId::from_uuid(uuid(ALPHA)));
    alpha.touchpoints = (0..=u128::from(TIMELINE_LIMIT))
        .map(|n| touchpoint(0x1000 + n, 0xA1, ago(1)))
        .collect();
    let detail = block_on(account_detail(
        &manager_of_alpha(),
        &store,
        &store,
        AccountId::from_uuid(uuid(0xA1)),
        now(),
    ))
    .unwrap();
    assert_eq!(detail.touchpoints.len(), TIMELINE_LIMIT as usize);
    assert!(detail.timeline_truncated);
}

#[test]
fn without_a_source_the_signal_is_not_evaluable() {
    let mut store = store();
    store
        .tenant_mut(TenantId::from_uuid(uuid(ALPHA)))
        .sources
        .clear();
    let list = block_on(list_accounts(&manager_of_alpha(), &store, &store, now())).unwrap();
    assert_eq!(list.window, None);
    for overview in &list.accounts {
        assert_eq!(
            overview.evaluation,
            Evaluation::NotEvaluable {
                evaluated_at: now(),
                reason: NotEvaluableReason::NoSupportData
            }
        );
    }
}

#[test]
fn a_tenant_without_a_demonstration_source_is_not_marked_as_demonstration() {
    let mut store = store();
    store
        .tenant_mut(TenantId::from_uuid(uuid(ALPHA)))
        .sources
        .clear();
    let list = block_on(list_accounts(&manager_of_alpha(), &store, &store, now())).unwrap();
    assert!(!list.demonstration);
    let detail = block_on(account_detail(
        &manager_of_alpha(),
        &store,
        &store,
        AccountId::from_uuid(uuid(0xA1)),
        now(),
    ))
    .unwrap();
    assert!(!detail.demonstration);
    assert_eq!(detail.parameters, Parameters::default());
}

#[test]
fn a_source_that_never_delivered_gives_no_horizon() {
    let mut store = store();
    store.tenant_mut(TenantId::from_uuid(uuid(ALPHA))).sources = vec![source(0x50, None)];
    let list = block_on(list_accounts(&manager_of_alpha(), &store, &store, now())).unwrap();
    assert!(
        list.accounts
            .iter()
            .all(|o| matches!(o.evaluation, Evaluation::NotEvaluable { .. }))
    );
}

#[test]
fn old_data_is_observed_when_it_was_last_received_and_is_reported_as_stale() {
    // The source last delivered nine days ago. By then one ticket had been
    // open for weeks, three had been opened in the two weeks before, and
    // one had been resolved eighteen days ago.
    let mut store = store();
    let alpha = store.tenant_mut(TenantId::from_uuid(uuid(ALPHA)));
    alpha.sources = vec![source(0x50, Some(ago(9)))];
    alpha.tickets = vec![
        ticket(0x101, Some(0xA1), Priority::High, ago(40)),
        ticket(0x102, Some(0xA1), Priority::Urgent, ago(20)),
        ticket(0x103, Some(0xA1), Priority::High, ago(15)),
        ticket(0x104, Some(0xA1), Priority::High, ago(10)),
        SupportTicket {
            resolved_at: Some(ago(18)),
            ..ticket(0x108, Some(0xA1), Priority::High, ago(50))
        },
    ];
    let window = Window {
        start: ago(23),
        end: ago(9),
    };

    let list = block_on(list_accounts(&manager_of_alpha(), &store, &store, now())).unwrap();
    assert_eq!(list.window, Some(window));
    let detail = block_on(account_detail(
        &manager_of_alpha(),
        &store,
        &store,
        AccountId::from_uuid(uuid(0xA1)),
        now(),
    ))
    .unwrap();
    let listed = &list
        .accounts
        .iter()
        .find(|overview| overview.account.name == "Kita Robotics")
        .unwrap()
        .evaluation;
    // The list and the account page say the same.
    assert_eq!(listed, &detail.evaluation);

    let Evaluation::Evaluated(finding) = detail.evaluation else {
        panic!("expected a finding");
    };
    assert_eq!(finding.window, window);
    assert!(finding.freshness.is_stale());
    // The window is the 14 days before the last delivery: two were open at
    // its start, four at its end. Had the window ended today, the ticket
    // resolved eighteen days ago would not even have been looked at.
    assert_eq!((finding.open_at_start, finding.open_at_end), (2, 4));
    assert!(finding.raised);
    assert!(finding.evidence.contains(&EvidenceItem {
        ticket: TicketId::from_uuid(uuid(0x108)),
        role: EvidenceRole::ResolvedInWindow,
    }));
    assert_eq!(detail.tickets.len(), finding.evidence.len());
}

#[test]
fn a_failing_store_is_reported_as_such() {
    let mut store = store();
    store.set_unavailable(true);
    let result = block_on(list_accounts(&manager_of_alpha(), &store, &store, now()));
    assert!(
        matches!(result, Err(UseCaseError::Port(PortError::Unavailable(_)))),
        "{result:?}"
    );
}
