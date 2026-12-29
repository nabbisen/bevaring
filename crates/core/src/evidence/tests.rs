use super::*;

fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

fn ticket(opened: &str, resolved: Option<&str>) -> SupportTicket {
    SupportTicket {
        id: "019b0c5e-0000-7000-8000-0000000000a1".parse().unwrap(),
        account: None,
        source: "019b0c5e-0000-7000-8000-0000000000b1".parse().unwrap(),
        external_ref: "T-1".to_owned(),
        subject: "Subject".to_owned(),
        priority: Priority::High,
        opened_at: at(opened),
        resolved_at: resolved.map(at),
        received_at: at(opened),
    }
}

#[test]
fn an_unresolved_ticket_is_open_from_its_opening() {
    let ticket = ticket("2026-12-10T00:00:00Z", None);
    assert!(!ticket.is_open_at(at("2026-12-09T23:59:59Z")));
    assert!(ticket.is_open_at(at("2026-12-10T00:00:00Z")));
    assert!(ticket.is_open_at(at("2030-01-01T00:00:00Z")));
}

#[test]
fn a_resolved_ticket_is_open_until_just_before_its_resolution() {
    let ticket = ticket("2026-12-10T00:00:00Z", Some("2026-12-12T00:00:00Z"));
    assert!(ticket.is_open_at(at("2026-12-11T23:59:59.999Z")));
    assert!(!ticket.is_open_at(at("2026-12-12T00:00:00Z")));
    assert!(!ticket.is_open_at(at("2026-12-13T00:00:00Z")));
}

#[test]
fn a_ticket_resolved_at_its_opening_was_never_open() {
    let ticket = ticket("2026-12-10T00:00:00Z", Some("2026-12-10T00:00:00Z"));
    assert!(!ticket.is_open_at(at("2026-12-10T00:00:00Z")));
}

#[test]
fn only_high_and_urgent_are_high_priority() {
    let high: Vec<Priority> = Priority::ALL.into_iter().filter(|p| p.is_high()).collect();
    assert_eq!(high, [Priority::High, Priority::Urgent]);
}

#[test]
fn stored_names_round_trip_and_unknown_names_are_refused() {
    for priority in Priority::ALL {
        assert_eq!(Priority::from_key(priority.key()), Some(priority));
    }
    for kind in TouchpointKind::ALL {
        assert_eq!(TouchpointKind::from_key(kind.key()), Some(kind));
    }
    for kind in SourceKind::ALL {
        assert_eq!(SourceKind::from_key(kind.key()), Some(kind));
    }
    for key in ["", "HIGH", "critical", "meeting ", "email"] {
        assert_eq!(Priority::from_key(key), None, "{key:?}");
        assert_eq!(TouchpointKind::from_key(key), None, "{key:?}");
        assert_eq!(SourceKind::from_key(key), None, "{key:?}");
    }
}
