use proptest::prelude::*;
use uuid::Uuid;

use super::*;
use crate::evidence::Priority;

const ACCOUNT: u128 = 0xA;
const OTHER_ACCOUNT: u128 = 0xB;

fn account(n: u128) -> AccountId {
    AccountId::from_uuid(Uuid::from_u128(n))
}

fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

fn now() -> Timestamp {
    at("2026-12-29T12:00:00Z")
}

fn ticket(
    n: u128,
    owner: Option<u128>,
    priority: Priority,
    opened: Timestamp,
    resolved: Option<Timestamp>,
) -> SupportTicket {
    SupportTicket {
        id: TicketId::from_uuid(Uuid::from_u128(n)),
        account: owner.map(account),
        source: crate::id::SourceId::from_uuid(Uuid::from_u128(0x50)),
        external_ref: format!("T-{n}"),
        subject: format!("Subject {n}"),
        priority,
        opened_at: opened,
        resolved_at: resolved,
        received_at: opened,
    }
}

fn high(n: u128, opened: &str, resolved: Option<&str>) -> SupportTicket {
    ticket(
        n,
        Some(ACCOUNT),
        Priority::High,
        at(opened),
        resolved.map(at),
    )
}

fn finding(evaluation: Evaluation) -> Finding {
    match evaluation {
        Evaluation::Evaluated(finding) => finding,
        other @ Evaluation::NotEvaluable { .. } => panic!("expected a finding, got {other:?}"),
    }
}

fn roles(finding: &Finding) -> Vec<(u128, EvidenceRole)> {
    finding
        .evidence
        .iter()
        .map(|item| (item.ticket.as_uuid().as_u128(), item.role))
        .collect()
}

fn evaluate_default(tickets: &[SupportTicket]) -> Finding {
    finding(evaluate(
        &Parameters::default(),
        now(),
        Some(now()),
        account(ACCOUNT),
        tickets,
    ))
}

#[test]
fn the_rule_names_itself() {
    assert_eq!(RULE.key, "support.unresolved_high_priority_increase");
    assert_eq!(RULE.version, 1);
    let evaluation = evaluate(&Parameters::default(), now(), None, account(ACCOUNT), &[]);
    assert_eq!(evaluation.rule(), RULE);
}

#[test]
fn the_defaults_are_the_documented_ones() {
    let parameters = Parameters::default();
    assert_eq!(parameters.window, days(14));
    assert_eq!(parameters.min_increase, 2);
    assert_eq!(parameters.min_open, 3);
    assert_eq!(parameters.freshness_limit, days(3));
}

#[test]
fn without_support_data_nothing_is_claimed() {
    // Tickets exist, but the tenant has no evidence horizon: the rule does
    // not report "no risk", it reports that it cannot say.
    let tickets = [high(1, "2026-12-20T00:00:00Z", None)];
    let evaluation = evaluate(
        &Parameters::default(),
        now(),
        None,
        account(ACCOUNT),
        &tickets,
    );
    assert_eq!(
        evaluation,
        Evaluation::NotEvaluable {
            evaluated_at: now(),
            reason: NotEvaluableReason::NoSupportData
        }
    );
    assert!(!evaluation.is_raised());
}

#[test]
fn an_increase_from_one_to_four_raises_the_signal() {
    let tickets = [
        high(1, "2026-11-20T09:00:00Z", None),
        high(2, "2026-12-18T09:00:00Z", None),
        high(3, "2026-12-22T09:00:00Z", None),
        high(4, "2026-12-27T09:00:00Z", None),
    ];
    let finding = evaluate_default(&tickets);
    assert!(finding.raised);
    assert_eq!((finding.open_at_start, finding.open_at_end), (1, 4));
    assert_eq!(
        finding.window,
        Window {
            start: at("2026-12-15T12:00:00Z"),
            end: now()
        }
    );
    assert_eq!(
        roles(&finding),
        [
            (2, EvidenceRole::OpenedInWindow),
            (3, EvidenceRole::OpenedInWindow),
            (4, EvidenceRole::OpenedInWindow),
            (1, EvidenceRole::OpenBeforeWindow),
        ]
    );
}

#[test]
fn an_increase_below_the_threshold_does_not_raise() {
    let tickets = [
        high(1, "2026-11-20T09:00:00Z", None),
        high(2, "2026-11-21T09:00:00Z", None),
        high(3, "2026-12-22T09:00:00Z", None),
    ];
    let finding = evaluate_default(&tickets);
    assert!(!finding.raised);
    assert_eq!((finding.open_at_start, finding.open_at_end), (2, 3));
}

#[test]
fn a_large_increase_to_a_small_total_does_not_raise() {
    let tickets = [
        high(1, "2026-12-22T09:00:00Z", None),
        high(2, "2026-12-23T09:00:00Z", None),
    ];
    let finding = evaluate_default(&tickets);
    assert!(!finding.raised);
    assert_eq!((finding.open_at_start, finding.open_at_end), (0, 2));
}

#[test]
fn a_ticket_resolved_in_the_window_lowers_the_count_and_is_evidence() {
    let tickets = [
        high(1, "2026-11-20T09:00:00Z", Some("2026-12-20T09:00:00Z")),
        high(2, "2026-11-21T09:00:00Z", None),
        high(3, "2026-12-22T09:00:00Z", None),
        high(4, "2026-12-23T09:00:00Z", None),
    ];
    let finding = evaluate_default(&tickets);
    assert_eq!((finding.open_at_start, finding.open_at_end), (2, 3));
    assert!(!finding.raised);
    assert!(roles(&finding).contains(&(1, EvidenceRole::ResolvedInWindow)));
}

#[test]
fn a_ticket_opened_and_resolved_inside_the_window_is_not_counted() {
    let tickets = [high(
        1,
        "2026-12-20T09:00:00Z",
        Some("2026-12-21T09:00:00Z"),
    )];
    let finding = evaluate_default(&tickets);
    assert_eq!((finding.open_at_start, finding.open_at_end), (0, 0));
    assert!(finding.evidence.is_empty());
}

#[test]
fn the_window_boundary_is_inclusive_at_its_start() {
    // Opened exactly at O - W: open at the start of the window.
    let on_boundary = high(1, "2026-12-15T12:00:00Z", None);
    // Opened one millisecond later: opened inside the window.
    let after_boundary = high(2, "2026-12-15T12:00:00.001Z", None);
    let finding = evaluate_default(&[on_boundary, after_boundary]);
    assert_eq!(
        roles(&finding),
        [
            (2, EvidenceRole::OpenedInWindow),
            (1, EvidenceRole::OpenBeforeWindow)
        ]
    );
}

#[test]
fn a_ticket_dated_after_the_observation_is_not_counted() {
    let finding = evaluate_default(&[high(1, "2026-12-30T00:00:00Z", None)]);
    assert!(finding.evidence.is_empty());
}

#[test]
fn a_ticket_resolved_exactly_at_a_boundary_is_not_open_at_it() {
    // Resolved at the start of the window: not open at it, so not counted.
    // Resolved at its end: open at the start, not at the end.
    let tickets = [
        high(1, "2026-11-20T09:00:00Z", Some("2026-12-15T12:00:00Z")),
        high(2, "2026-11-20T09:00:00Z", Some("2026-12-29T12:00:00Z")),
    ];
    let finding = evaluate_default(&tickets);
    assert_eq!(roles(&finding), [(2, EvidenceRole::ResolvedInWindow)]);
}

#[test]
fn lower_priorities_other_accounts_and_unlinked_tickets_are_not_counted() {
    let opened = at("2026-12-22T09:00:00Z");
    let tickets = [
        ticket(1, Some(ACCOUNT), Priority::Normal, opened, None),
        ticket(2, Some(ACCOUNT), Priority::Low, opened, None),
        ticket(3, Some(OTHER_ACCOUNT), Priority::Urgent, opened, None),
        ticket(4, None, Priority::Urgent, opened, None),
        ticket(5, Some(ACCOUNT), Priority::Urgent, opened, None),
    ];
    let finding = evaluate_default(&tickets);
    assert_eq!(roles(&finding), [(5, EvidenceRole::OpenedInWindow)]);
}

#[test]
fn a_ticket_passed_twice_is_counted_once() {
    let tickets = [
        high(1, "2026-12-22T09:00:00Z", None),
        high(1, "2026-12-22T09:00:00Z", None),
        high(2, "2026-12-23T09:00:00Z", None),
    ];
    let finding = evaluate_default(&tickets);
    assert_eq!(finding.open_at_end, 2);
    assert_eq!(finding.evidence.len(), 2);
}

/// What a source knew when it last delivered, at `2026-12-13T12:00Z`: one
/// ticket open for weeks and three opened in the days before.
fn backlog_at_the_last_delivery() -> (Timestamp, [SupportTicket; 4]) {
    (
        at("2026-12-13T12:00:00Z"),
        [
            high(1, "2026-11-01T09:00:00Z", None),
            high(2, "2026-12-05T09:00:00Z", None),
            high(3, "2026-12-08T09:00:00Z", None),
            high(4, "2026-12-11T09:00:00Z", None),
        ],
    )
}

#[test]
fn the_data_is_observed_when_it_was_last_received() {
    let (horizon, tickets) = backlog_at_the_last_delivery();
    let finding = finding(evaluate(
        &Parameters::default(),
        now(),
        Some(horizon),
        account(ACCOUNT),
        &tickets,
    ));
    // The window is the 14 days before the last delivery, not the 14 days
    // before the evaluation, sixteen days later.
    assert_eq!(
        finding.window,
        Window {
            start: at("2026-11-29T12:00:00Z"),
            end: horizon
        }
    );
    assert_eq!(finding.evaluated_at, now());
    assert_eq!((finding.open_at_start, finding.open_at_end), (1, 4));
    assert!(finding.raised);
    assert_eq!(
        finding.freshness,
        Freshness::Stale {
            horizon,
            age: days(16)
        }
    );
}

#[test]
fn a_result_does_not_change_while_no_data_arrives() {
    // The source stopped delivering. An hour, three days, sixteen days and
    // a year later, the rule finds what it found at the last delivery: a
    // raised signal does not lapse because time passed.
    let (horizon, tickets) = backlog_at_the_last_delivery();
    let parameters = Parameters::default();
    let at_the_horizon = finding(evaluate(
        &parameters,
        horizon,
        Some(horizon),
        account(ACCOUNT),
        &tickets,
    ));
    assert!(at_the_horizon.raised);
    assert_eq!(at_the_horizon.freshness, Freshness::Fresh { horizon });

    for (later, stale) in [
        (Duration::from_secs(3_600), false),
        (days(3), false),
        (days(4), true),
        (days(16), true),
        (days(365), true),
    ] {
        let evaluated_at = horizon.plus(later);
        let found = finding(evaluate(
            &parameters,
            evaluated_at,
            Some(horizon),
            account(ACCOUNT),
            &tickets,
        ));
        assert_eq!(found.freshness.is_stale(), stale, "{later:?}");
        assert_eq!(found.evaluated_at, evaluated_at);
        // Everything else is what it was.
        assert_eq!(
            Finding {
                evaluated_at: at_the_horizon.evaluated_at,
                freshness: at_the_horizon.freshness,
                ..found
            },
            at_the_horizon,
            "{later:?}"
        );
    }
}

#[test]
fn a_signal_does_not_appear_while_no_data_arrives() {
    // Two tickets were resolved on 1 December, two stayed open, and two
    // were opened shortly before the last delivery: four open at the start
    // of the window and four at its end. Nothing grew.
    //
    // A window that moved on with the clock would start, a week later, in
    // the days when only two were open, and would report growth from two
    // to four without any new data.
    let horizon = at("2026-12-13T12:00:00Z");
    let tickets = [
        high(1, "2026-11-01T09:00:00Z", Some("2026-12-01T09:00:00Z")),
        high(2, "2026-11-02T09:00:00Z", Some("2026-12-01T09:00:00Z")),
        high(3, "2026-11-03T09:00:00Z", None),
        high(4, "2026-11-04T09:00:00Z", None),
        high(5, "2026-12-11T09:00:00Z", None),
        high(6, "2026-12-12T09:00:00Z", None),
    ];
    for later in [Duration::ZERO, days(7), days(16), days(60)] {
        let finding = finding(evaluate(
            &Parameters::default(),
            horizon.plus(later),
            Some(horizon),
            account(ACCOUNT),
            &tickets,
        ));
        assert_eq!(
            (finding.open_at_start, finding.open_at_end),
            (4, 4),
            "{later:?}"
        );
        assert!(!finding.raised, "{later:?}");
    }
}

#[test]
fn a_horizon_after_the_evaluation_is_no_claim_about_the_future() {
    // A clock that runs ahead dated the last delivery a day after the
    // evaluation. The rule observes at the evaluation.
    let horizon = now().plus(days(1));
    let tickets = [
        high(1, "2026-12-22T09:00:00Z", None),
        high(2, "2026-12-29T18:00:00Z", None),
    ];
    let finding = finding(evaluate(
        &Parameters::default(),
        now(),
        Some(horizon),
        account(ACCOUNT),
        &tickets,
    ));
    assert_eq!(finding.window.end, now());
    assert_eq!(roles(&finding), [(1, EvidenceRole::OpenedInWindow)]);
    assert_eq!(finding.freshness, Freshness::Fresh { horizon });
}

#[test]
fn the_parameters_are_applied_as_given() {
    let tickets = [high(1, "2026-12-29T09:00:00Z", None)];
    let parameters = Parameters {
        window: days(1),
        min_increase: 1,
        min_open: 1,
        freshness_limit: days(1),
    };
    let finding = finding(evaluate(
        &parameters,
        now(),
        Some(now()),
        account(ACCOUNT),
        &tickets,
    ));
    assert!(finding.raised);
    assert_eq!(finding.parameters, parameters);
    assert_eq!(finding.window.start, at("2026-12-28T12:00:00Z"));
    assert_eq!(finding.window.end, now());
}

#[test]
fn a_window_longer_than_time_itself_does_not_overflow() {
    let parameters = Parameters {
        window: Duration::MAX,
        ..Parameters::default()
    };
    let finding = finding(evaluate(
        &parameters,
        now(),
        Some(now()),
        account(ACCOUNT),
        &[high(1, "2026-12-22T09:00:00Z", None)],
    ));
    assert_eq!(roles(&finding), [(1, EvidenceRole::OpenedInWindow)]);
}

// --- properties -----------------------------------------------------------

const BASE: i64 = 1_798_000_000_000;
const SPAN: i64 = 60 * 86_400_000;

fn arbitrary_ticket() -> impl Strategy<Value = SupportTicket> {
    (
        0_u128..40,
        prop_oneof![Just(None), Just(Some(ACCOUNT)), Just(Some(OTHER_ACCOUNT))],
        prop_oneof![
            Just(Priority::Low),
            Just(Priority::Normal),
            Just(Priority::High),
            Just(Priority::Urgent)
        ],
        0..SPAN,
        proptest::option::of(0..SPAN),
    )
        .prop_map(|(n, owner, priority, opened, resolved_after)| {
            let opened_at = Timestamp::from_unix_millis(BASE + opened);
            let resolved_at =
                resolved_after.map(|after| Timestamp::from_unix_millis(BASE + opened + after));
            ticket(n, owner, priority, opened_at, resolved_at)
        })
}

/// Distinct tickets: the generator may repeat an identifier, and a
/// repeated identifier with a different state is not a valid input.
fn arbitrary_tickets() -> impl Strategy<Value = Vec<SupportTicket>> {
    proptest::collection::vec(arbitrary_ticket(), 0..30).prop_map(|mut tickets| {
        tickets.sort_by_key(|ticket| ticket.id);
        tickets.dedup_by_key(|ticket| ticket.id);
        tickets
    })
}

fn arbitrary_parameters() -> impl Strategy<Value = Parameters> {
    (1_u32..40, 0_u32..5, 0_u32..5, 0_u32..10).prop_map(
        |(window, min_increase, min_open, freshness)| Parameters {
            window: days(window),
            min_increase,
            min_open,
            freshness_limit: days(freshness),
        },
    )
}

proptest! {
    #[test]
    fn counts_and_evidence_always_agree(
        tickets in arbitrary_tickets(),
        parameters in arbitrary_parameters(),
        offset in 0..(2 * SPAN),
    ) {
        let evaluated_at = Timestamp::from_unix_millis(BASE + offset);
        let finding = finding(evaluate(&parameters, evaluated_at, Some(evaluated_at), account(ACCOUNT), &tickets));
        let with = |wanted: &[EvidenceRole]| {
            finding.evidence.iter().filter(|item| wanted.contains(&item.role)).count()
        };
        prop_assert_eq!(finding.open_at_end as usize, with(&[EvidenceRole::OpenedInWindow, EvidenceRole::OpenBeforeWindow]));
        prop_assert_eq!(finding.open_at_start as usize, with(&[EvidenceRole::OpenBeforeWindow, EvidenceRole::ResolvedInWindow]));

        // The counts are what the definition says, computed independently.
        let mine = |ticket: &&SupportTicket| ticket.account == Some(account(ACCOUNT)) && ticket.priority.is_high();
        let open_at_end = tickets.iter().filter(mine).filter(|t| t.is_open_at(evaluated_at)).count();
        let open_at_start = tickets.iter().filter(mine).filter(|t| t.is_open_at(evaluated_at.minus(parameters.window))).count();
        prop_assert_eq!(finding.open_at_end as usize, open_at_end);
        prop_assert_eq!(finding.open_at_start as usize, open_at_start);

        // The outcome is exactly the two documented conditions.
        let increase = i64::from(finding.open_at_end) - i64::from(finding.open_at_start);
        let expected = increase >= i64::from(parameters.min_increase) && finding.open_at_end >= parameters.min_open;
        prop_assert_eq!(finding.raised, expected);
    }

    #[test]
    fn every_piece_of_evidence_is_a_counted_ticket_of_the_account(
        tickets in arbitrary_tickets(),
        offset in 0..(2 * SPAN),
    ) {
        let evaluated_at = Timestamp::from_unix_millis(BASE + offset);
        let finding = finding(evaluate(&Parameters::default(), evaluated_at, Some(evaluated_at), account(ACCOUNT), &tickets));
        let mut seen = std::collections::BTreeSet::new();
        for item in &finding.evidence {
            let ticket = tickets.iter().find(|ticket| ticket.id == item.ticket).unwrap();
            prop_assert_eq!(ticket.account, Some(account(ACCOUNT)));
            prop_assert!(ticket.priority.is_high());
            prop_assert!(seen.insert(item.ticket), "a ticket appears twice");
        }
    }

    #[test]
    fn the_order_of_the_input_does_not_matter(
        tickets in arbitrary_tickets(),
        offset in 0..(2 * SPAN),
    ) {
        let evaluated_at = Timestamp::from_unix_millis(BASE + offset);
        let forward = evaluate(&Parameters::default(), evaluated_at, Some(evaluated_at), account(ACCOUNT), &tickets);
        let mut reversed = tickets.clone();
        reversed.reverse();
        let backward = evaluate(&Parameters::default(), evaluated_at, Some(evaluated_at), account(ACCOUNT), &reversed);
        prop_assert_eq!(forward, backward);
    }

    #[test]
    fn tickets_that_do_not_belong_change_nothing(
        tickets in arbitrary_tickets(),
        offset in 0..(2 * SPAN),
    ) {
        let evaluated_at = Timestamp::from_unix_millis(BASE + offset);
        let relevant: Vec<SupportTicket> = tickets
            .iter()
            .filter(|ticket| ticket.account == Some(account(ACCOUNT)) && ticket.priority.is_high())
            .cloned()
            .collect();
        let all = evaluate(&Parameters::default(), evaluated_at, Some(evaluated_at), account(ACCOUNT), &tickets);
        let only = evaluate(&Parameters::default(), evaluated_at, Some(evaluated_at), account(ACCOUNT), &relevant);
        prop_assert_eq!(all, only);
    }

    #[test]
    fn freshness_depends_only_on_the_horizon(
        tickets in arbitrary_tickets(),
        age_millis in 0_i64..(20 * 86_400_000),
    ) {
        let evaluated_at = Timestamp::from_unix_millis(BASE + 2 * SPAN);
        let horizon = Timestamp::from_unix_millis(BASE + 2 * SPAN - age_millis);
        let parameters = Parameters::default();
        let finding = finding(evaluate(&parameters, evaluated_at, Some(horizon), account(ACCOUNT), &tickets));
        let stale = Duration::from_millis(age_millis.unsigned_abs()) > parameters.freshness_limit;
        prop_assert_eq!(finding.freshness.is_stale(), stale);
        prop_assert_eq!(finding.freshness.horizon(), horizon);
    }

    #[test]
    fn what_is_found_depends_on_the_data_and_the_observation_only(
        tickets in arbitrary_tickets(),
        parameters in arbitrary_parameters(),
        horizon_offset in 0..(2 * SPAN),
        first_delay in 0..(2 * SPAN),
        second_delay in 0..(2 * SPAN),
    ) {
        // Two evaluations of the same data, both at or after its horizon,
        // find the same: the window, the counts, the evidence, the outcome.
        let horizon = Timestamp::from_unix_millis(BASE + horizon_offset);
        let at = |delay: i64| Timestamp::from_unix_millis(BASE + horizon_offset + delay);
        let first = finding(evaluate(&parameters, at(first_delay), Some(horizon), account(ACCOUNT), &tickets));
        let second = finding(evaluate(&parameters, at(second_delay), Some(horizon), account(ACCOUNT), &tickets));
        prop_assert_eq!(first.window, Window { start: horizon.minus(parameters.window), end: horizon });
        prop_assert_eq!(second.window, first.window);
        prop_assert_eq!((second.open_at_start, second.open_at_end), (first.open_at_start, first.open_at_end));
        prop_assert_eq!(&second.evidence, &first.evidence);
        prop_assert_eq!(second.raised, first.raised);

        // And what they find is what an evaluation at the horizon finds.
        let at_the_horizon = finding(evaluate(&parameters, horizon, Some(horizon), account(ACCOUNT), &tickets));
        prop_assert_eq!(&first.evidence, &at_the_horizon.evidence);
        prop_assert_eq!(first.raised, at_the_horizon.raised);
    }

    #[test]
    fn the_window_never_reaches_past_the_data_or_the_evaluation(
        parameters in arbitrary_parameters(),
        evaluated_offset in 0..(2 * SPAN),
        horizon_offset in 0..(2 * SPAN),
    ) {
        let evaluated_at = Timestamp::from_unix_millis(BASE + evaluated_offset);
        let horizon = Timestamp::from_unix_millis(BASE + horizon_offset);
        let window = Window::observed(&parameters, evaluated_at, horizon);
        prop_assert!(window.end <= evaluated_at);
        prop_assert!(window.end <= horizon);
        prop_assert!(window.end == evaluated_at || window.end == horizon);
        prop_assert_eq!(window.start, window.end.minus(parameters.window));
    }

    #[test]
    fn without_a_horizon_the_rule_never_claims_anything(tickets in arbitrary_tickets()) {
        let evaluated_at = Timestamp::from_unix_millis(BASE + SPAN);
        let evaluation = evaluate(&Parameters::default(), evaluated_at, None, account(ACCOUNT), &tickets);
        prop_assert!(matches!(evaluation, Evaluation::NotEvaluable { .. }), "expected not evaluable");
        prop_assert!(!evaluation.is_raised());
    }
}
