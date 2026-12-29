use super::*;

const ID: &str = "019b0c5e-0000-7000-8000-0000000000a1";

fn account_row() -> AccountRow {
    AccountRow {
        account_id: ID.to_owned(),
        name: "Kita Robotics".to_owned(),
        owner_user_id: None,
    }
}

fn membership_row() -> MembershipRow {
    MembershipRow {
        tenant_id: ID.to_owned(),
        slug: "alpha".to_owned(),
        display_name: "Alpha".to_owned(),
        role: "csm".to_owned(),
        account_scope: "assigned".to_owned(),
    }
}

fn assert_invalid<T: core::fmt::Debug>(result: Result<T, PortError>, column: &str, secret: &str) {
    match result {
        Err(PortError::InvalidRecord(message)) => {
            assert!(message.contains(column), "{message}");
            // The error names the column and never repeats the value.
            assert!(!message.contains(secret), "{message}");
        }
        other => panic!("expected an invalid record, got {other:?}"),
    }
}

#[test]
fn a_valid_account_row_converts() {
    let account = Account::try_from(account_row()).unwrap();
    assert_eq!(account.id.to_string(), ID);
    assert_eq!(account.name, "Kita Robotics");
    assert_eq!(account.owner, None);
}

#[test]
fn an_identifier_in_another_spelling_is_an_invalid_record() {
    let row = AccountRow {
        account_id: ID.to_uppercase(),
        ..account_row()
    };
    assert_invalid(
        Account::try_from(row),
        "account.account_id",
        &ID.to_uppercase(),
    );

    let row = AccountRow {
        owner_user_id: Some("someone".to_owned()),
        ..account_row()
    };
    assert_invalid(Account::try_from(row), "account.owner_user_id", "someone");
}

#[test]
fn an_unknown_role_or_scope_is_an_invalid_record_not_a_default() {
    let row = MembershipRow {
        role: "superuser".to_owned(),
        ..membership_row()
    };
    assert_invalid(Membership::try_from(row), "membership.role", "superuser");

    let row = MembershipRow {
        account_scope: "everything".to_owned(),
        ..membership_row()
    };
    assert_invalid(
        Membership::try_from(row),
        "membership.account_scope",
        "everything",
    );

    let row = MembershipRow {
        slug: "Not A Slug".to_owned(),
        ..membership_row()
    };
    assert_invalid(Membership::try_from(row), "tenant.slug", "Not A Slug");
}

#[test]
fn a_principal_is_built_from_its_rows() {
    let user = UserRow {
        user_id: ID.to_owned(),
        display_name: "Aiko".to_owned(),
    };
    let principal = principal(user, vec![membership_row()]).unwrap();
    assert_eq!(principal.display_name(), "Aiko");
    assert_eq!(principal.memberships().len(), 1);
    assert!(principal.scope_for(&"alpha".parse().unwrap()).is_ok());
}

#[test]
fn one_bad_membership_row_fails_the_whole_principal() {
    let user = UserRow {
        user_id: ID.to_owned(),
        display_name: "Aiko".to_owned(),
    };
    let bad = MembershipRow {
        role: "root".to_owned(),
        ..membership_row()
    };
    assert!(principal(user, vec![membership_row(), bad]).is_err());
}

#[test]
fn unknown_stored_names_of_evidence_are_invalid_records() {
    let ticket = TicketRow {
        ticket_id: ID.to_owned(),
        account_id: None,
        source_id: ID.to_owned(),
        external_ref: "T-1".to_owned(),
        subject: "S".to_owned(),
        priority: "critical".to_owned(),
        opened_at: 1,
        resolved_at: None,
        received_at: 1,
    };
    assert_invalid(
        SupportTicket::try_from(ticket),
        "support_ticket.priority",
        "critical",
    );

    let touchpoint = TouchpointRow {
        touchpoint_id: ID.to_owned(),
        account_id: None,
        source_id: ID.to_owned(),
        kind: "telepathy".to_owned(),
        occurred_at: 1,
        received_at: 1,
        summary: "S".to_owned(),
        ticket_id: None,
    };
    assert_invalid(
        Touchpoint::try_from(touchpoint),
        "touchpoint.kind",
        "telepathy",
    );

    let source = SourceRow {
        source_id: ID.to_owned(),
        kind: "rumour".to_owned(),
        display_name: "D".to_owned(),
        last_received_at: None,
    };
    assert_invalid(Source::try_from(source), "source.kind", "rumour");
}

#[test]
fn a_count_is_never_negative() {
    assert_eq!(CountRow { n: 0 }.value().unwrap(), 0);
    assert_eq!(CountRow { n: 7 }.value().unwrap(), 7);
    assert!(CountRow { n: -1 }.value().is_err());
    assert!(CountRow { n: i64::MAX }.value().is_err());
}
