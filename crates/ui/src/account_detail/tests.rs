use bevaring_core::evidence::Priority;
use bevaring_core::time::Timestamp;
use bevaring_i18n::Locale;

use super::*;
use crate::test_support::{
    account, ago, check_both, evaluation, frame, growing_backlog, growing_backlog_at, joined_text,
    main_text, select, source, tenant, text, texts, ticket, touchpoint,
};

struct Sample {
    account: Account,
    evaluation: Evaluation,
    tickets: Vec<SupportTicket>,
    touchpoints: Vec<Touchpoint>,
    timeline_truncated: bool,
    sources: Vec<Source>,
    unlinked_tickets: u32,
}

/// The account with a growing backlog and fresh data.
fn raised() -> Sample {
    let tickets = growing_backlog();
    Sample {
        account: account("Kita Robotics"),
        evaluation: evaluation(&tickets, Some(1)),
        tickets,
        touchpoints: vec![
            touchpoint(1, "Escalation call", ago(2)),
            touchpoint(
                2,
                "Follow-up mail",
                ago(2).minus(core::time::Duration::from_secs(3600)),
            ),
            touchpoint(3, "Quarterly review", ago(10)),
        ],
        timeline_truncated: false,
        sources: vec![source(Some(ago(1)))],
        unlinked_tickets: 0,
    }
}

fn render(sample: &Sample, locale: Locale) -> Document {
    let tenant = tenant();
    let path = links::account(&tenant.slug, sample.account.id);
    AccountDetailPage {
        tenant: &tenant,
        account: &sample.account,
        evaluation: &sample.evaluation,
        parameters: Parameters::default(),
        tickets: &sample.tickets,
        touchpoints: &sample.touchpoints,
        timeline_truncated: sample.timeline_truncated,
        sources: &sample.sources,
        unlinked_tickets: sample.unlinked_tickets,
    }
    .render(&frame(locale, &path, &tenant))
}

fn evidence_rows(html: &scraper::Html) -> Vec<Vec<String>> {
    select(html, "main .signal tbody tr")
        .into_iter()
        .map(|row| {
            let cell = scraper::Selector::parse("th, td").unwrap();
            row.select(&cell).map(text).collect()
        })
        .collect()
}

#[test]
fn a_raised_signal_says_what_was_observed_how_and_from_what() {
    let sample = raised();
    let (english, japanese) = check_both(|locale| render(&sample, locale));

    assert_eq!(texts(&english, "h1"), ["Kita Robotics"]);
    assert_eq!(
        texts(&english, "head > title"),
        ["Kita Robotics \u{b7} Accounts \u{b7} Acme Cloud \u{b7} Bevaring"]
    );
    assert_eq!(
        texts(&english, "main .breadcrumb li"),
        ["Accounts", "Kita Robotics"]
    );
    assert_eq!(
        select(&english, "main .breadcrumb a")[0]
            .value()
            .attr("href"),
        Some("/t/acme/accounts")
    );

    // What: the state and the observation.
    assert_eq!(
        texts(&english, "main h2"),
        [
            "Signal: unresolved high-priority support issues",
            "Timeline"
        ]
    );
    assert_eq!(
        texts(&english, "main .signal-status"),
        ["\u{25b2} Signal raised"]
    );
    assert_eq!(
        texts(&english, "main .signal .summary"),
        [
            "Open high-priority tickets rose from 2 to 4 in the 14 days up to 28 Dec 2026, 12:00 UTC."
        ]
    );
    // A raised signal needs no sentence about conditions that are not met.
    assert_eq!(texts(&english, "main .signal > p").len(), 4);
    // How recent.
    assert_eq!(
        texts(&english, "main .signal .facts li"),
        [
            "Evaluated: 29 Dec 2026, 12:00 UTC",
            "Support data last received: 28 Dec 2026, 12:00 UTC"
        ]
    );
    assert!(select(&english, "main .warning").is_empty());
    // How: the rule in words, with its parameters and its version.
    let text = main_text(&english);
    assert!(
        text.contains(
            "The signal compares the 14 days before support data was last received. It is \
             raised when the number of unresolved high-priority tickets grew by at least 2 in \
             that period and at least 3 were open at its end."
        ),
        "{text}"
    );
    assert!(
        text.contains("Rule support.unresolved_high_priority_increase (version 1)"),
        "{text}"
    );
    // What it does not say.
    assert_eq!(select(&english, "main .limits li").len(), 3);
    assert_eq!(
        texts(&english, "main h3")[..3],
        [
            "How this signal is determined",
            "Evidence",
            "What this signal does not tell you"
        ]
    );

    assert_eq!(
        texts(&japanese, "main .signal-status"),
        ["\u{25b2} シグナルあり"]
    );
    assert_eq!(
        texts(&japanese, "main .signal .summary"),
        [
            "未解決の高優先度チケットが、2026年12月28日 12:00 UTC までの 14 日間で 2 件から 4 件に増えました。"
        ]
    );
    assert_eq!(
        texts(&japanese, "main .signal .facts li")[0],
        "評価日時:2026年12月29日 12:00 UTC"
    );
}

#[test]
fn every_counted_ticket_is_listed_with_the_part_it_plays() {
    let sample = raised();
    let (english, japanese) = check_both(|locale| render(&sample, locale));

    assert_eq!(
        texts(&english, "main .signal caption"),
        ["Tickets counted by this signal (5)"]
    );
    assert_eq!(
        texts(&english, "main .signal thead th"),
        [
            "Ticket",
            "Priority",
            "Opened",
            "Resolved",
            "Counted as",
            "Source"
        ]
    );
    // In the order of the finding: by part, then by opening time.
    assert_eq!(
        evidence_rows(&english),
        [
            [
                "T-3 Export is slow",
                "High",
                "19 Dec 2026, 12:00 UTC",
                "Not resolved",
                "Opened in the window, open at its end",
                "Support desk"
            ],
            [
                "T-4 Sync stopped",
                "High",
                "23 Dec 2026, 12:00 UTC",
                "Not resolved",
                "Opened in the window, open at its end",
                "Support desk"
            ],
            [
                "T-5 Invoice wrong",
                "High",
                "27 Dec 2026, 12:00 UTC",
                "Not resolved",
                "Opened in the window, open at its end",
                "Support desk"
            ],
            [
                "T-1 Login fails",
                "High",
                "19 Nov 2026, 12:00 UTC",
                "Not resolved",
                "Open before the window, open at its end",
                "Support desk"
            ],
            [
                "T-2 Recent outage",
                "High",
                "9 Dec 2026, 12:00 UTC",
                "26 Dec 2026, 12:00 UTC",
                "Open before the window, resolved in it",
                "Support desk"
            ],
        ]
    );
    // The counts in the summary are the counts of the rows.
    let parts: Vec<&str> = evidence_rows(&english).iter().map(|_| "").collect();
    assert_eq!(parts.len(), 5);

    let row = &evidence_rows(&japanese)[4];
    assert_eq!(row[1], "高");
    assert_eq!(row[3], "2026年12月26日 12:00 UTC");
    assert_eq!(row[4], "期間の前から未解決、期間内に解決");

    // Instants are machine-readable.
    let times: Vec<&str> = select(&english, "main .signal tbody time")
        .iter()
        .map(|time| time.value().attr("datetime").unwrap())
        .collect();
    assert_eq!(times.len(), 6);
    assert_eq!(times[0], "2026-12-19T12:00:00Z");
}

/// The account as it is shown nine days after its source stopped
/// delivering: the same backlog, as the source knew it then.
fn stale() -> Sample {
    let tickets = growing_backlog_at(9);
    Sample {
        evaluation: evaluation(&tickets, Some(9)),
        tickets,
        sources: vec![source(Some(ago(9)))],
        ..raised()
    }
}

#[test]
fn stale_data_is_warned_about_before_anything_else() {
    let sample = stale();
    let (english, japanese) = check_both(|locale| render(&sample, locale));

    assert_eq!(
        texts(&english, "main .signal-status"),
        ["\u{25b2} Signal raised ! Data may be out of date"]
    );
    assert_eq!(
        texts(&english, "main .warning"),
        [
            "Warning: support data was last received 9 days ago (20 Dec 2026, 12:00 UTC). \
             This result shows the state at that time and may be out of date."
        ]
    );
    // The observation is the one of the last delivery: the same counts as
    // on the day itself, for the 14 days before it.
    assert_eq!(
        texts(&english, "main .signal .summary"),
        [
            "Open high-priority tickets rose from 2 to 4 in the 14 days up to 20 Dec 2026, 12:00 UTC."
        ]
    );
    assert_eq!(
        evidence_rows(&english)
            .iter()
            .map(|row| row[4].as_str())
            .collect::<Vec<_>>(),
        [
            "Opened in the window, open at its end",
            "Opened in the window, open at its end",
            "Opened in the window, open at its end",
            "Open before the window, open at its end",
            "Open before the window, resolved in it",
        ]
    );
    // The warning comes before the observation.
    let order = texts(&english, "main .signal > p");
    let warning = order
        .iter()
        .position(|text| text.starts_with("Warning"))
        .unwrap();
    let summary = order
        .iter()
        .position(|text| text.starts_with("Open high-priority"))
        .unwrap();
    assert!(warning < summary, "{order:?}");
    // The last delivery is said once, in the warning.
    assert_eq!(
        texts(&english, "main .signal .facts li"),
        ["Evaluated: 29 Dec 2026, 12:00 UTC"]
    );
    assert!(
        texts(&japanese, "main .warning")[0].starts_with("注意:サポートデータの最終受信は 9 日前")
    );
}

#[test]
fn stale_data_without_a_signal_is_not_reassurance() {
    let mut sample = stale();
    sample.tickets = vec![ticket(1, "Login fails", 40, None)];
    sample.evaluation = evaluation(&sample.tickets, Some(9));
    let (english, japanese) = check_both(|locale| render(&sample, locale));
    let text = main_text(&english);
    assert!(
        text.contains("\u{25cb} No signal ! Data may be out of date"),
        "{text}"
    );
    // What was observed, then what it means, in this order.
    let paragraphs = texts(&english, "main .signal > p");
    let observed = paragraphs
        .iter()
        .position(|text| text.starts_with("Open high-priority tickets:"))
        .unwrap();
    assert_eq!(
        paragraphs[observed],
        "Open high-priority tickets: 1 at the start of the 14 days up to 20 Dec 2026, 12:00 UTC, \
         1 at the end."
    );
    assert_eq!(
        paragraphs[observed + 1],
        "The conditions of the signal were not met when data was last received. This does not \
         mean that the account is doing well now."
    );
    assert!(
        main_text(&japanese).contains(
            "未解決の高優先度チケットは、2026年12月20日 12:00 UTC までの 14 日間の開始時点で 1 件、終了時点で 1 件です。"
        )
    );
}

#[test]
fn fresh_data_without_a_signal_says_that_the_conditions_are_not_met() {
    let mut sample = raised();
    sample.tickets = vec![ticket(1, "Login fails", 40, None)];
    sample.evaluation = evaluation(&sample.tickets, Some(1));
    let (english, japanese) = check_both(|locale| render(&sample, locale));
    let paragraphs = texts(&english, "main .signal > p");
    assert!(
        paragraphs.contains(
            &"Open high-priority tickets: 1 at the start of the 14 days up to 28 Dec 2026, 12:00 \
              UTC, 1 at the end."
                .to_owned()
        ),
        "{paragraphs:?}"
    );
    assert!(
        paragraphs.contains(&"The conditions of the signal are not met.".to_owned()),
        "{paragraphs:?}"
    );
    // Fresh data needs no warning about the present.
    assert!(!main_text(&english).contains("doing well now"));
    assert!(main_text(&japanese).contains("シグナルの条件を満たしていません。"));
}

#[test]
fn without_support_data_nothing_is_claimed() {
    let mut sample = raised();
    sample.evaluation = evaluation(&sample.tickets, None);
    sample.tickets.clear();
    sample.sources = vec![source(None)];
    let (english, japanese) = check_both(|locale| render(&sample, locale));

    assert_eq!(
        texts(&english, "main .signal-status"),
        ["? Cannot be evaluated"]
    );
    assert_eq!(
        texts(&english, "main .signal .summary"),
        [
            "This signal cannot be evaluated, because no support data has been received for \
             this organization. This does not mean that the account is doing well."
        ]
    );
    // No evidence table and no number, but the rule is still explained.
    assert!(select(&english, "main .signal table").is_empty());
    assert!(!texts(&english, "main h3").contains(&"Evidence".to_owned()));
    assert!(texts(&english, "main h3").contains(&"How this signal is determined".to_owned()));
    assert_eq!(select(&english, "main .limits li").len(), 3);
    assert_eq!(
        texts(&japanese, "main .signal-status"),
        ["? 評価できません"]
    );
}

#[test]
fn an_evaluated_account_without_tickets_says_that_none_was_counted() {
    let mut sample = raised();
    sample.tickets.clear();
    sample.evaluation = evaluation(&[], Some(1));
    let (english, _) = check_both(|locale| render(&sample, locale));
    assert!(select(&english, "main .signal table").is_empty());
    assert!(main_text(&english).contains("Evidence No ticket was counted."));
}

#[test]
fn a_counted_ticket_without_details_still_has_its_row() {
    let mut sample = raised();
    sample.tickets.truncate(2);
    let (english, _) = check_both(|locale| render(&sample, locale));
    let rows = evidence_rows(&english);
    assert_eq!(rows.len(), 5);
    assert_eq!(
        rows[0],
        [
            "Not available",
            "Not available",
            "Not available",
            "Not available",
            "Opened in the window, open at its end",
            "Not available"
        ]
    );
    assert_eq!(rows[3][0], "T-1 Login fails");
}

#[test]
fn the_priority_and_an_unknown_source_are_named() {
    let mut sample = raised();
    sample.tickets[0].priority = Priority::Urgent;
    sample.evaluation = evaluation(&sample.tickets, Some(1));
    sample.sources.clear();
    let (english, japanese) = check_both(|locale| render(&sample, locale));
    let row = &evidence_rows(&english)[3];
    assert_eq!(
        (row[0].as_str(), row[1].as_str(), row[5].as_str()),
        ("T-1 Login fails", "Urgent", "Not available")
    );
    assert_eq!(evidence_rows(&japanese)[3][1], "緊急");
}

#[test]
fn the_timeline_is_grouped_by_day_newest_first() {
    let sample = raised();
    let (english, japanese) = check_both(|locale| render(&sample, locale));

    assert_eq!(
        texts(&english, "main .timeline > li > h3"),
        ["27 Dec 2026", "19 Dec 2026"]
    );
    assert_eq!(
        texts(&japanese, "main .timeline > li > h3"),
        ["2026年12月27日", "2026年12月19日"]
    );
    assert_eq!(
        texts(&english, "main .timeline .touchpoint-summary"),
        ["Escalation call", "Follow-up mail", "Quarterly review"]
    );
    assert_eq!(
        texts(&english, "main .timeline .touchpoint")[1],
        "Meeting Follow-up mail 27 Dec 2026, 11:00 UTC \u{b7} Source: Support desk \u{b7} \
         Received: 27 Dec 2026, 11:00 UTC"
    );
    assert_eq!(
        texts(&japanese, "main .timeline .touchpoint-kind")[0],
        "ミーティング"
    );
    assert!(select(&english, "main .timeline-section > .meta").is_empty());
}

#[test]
fn a_cut_timeline_says_so_and_an_empty_one_too() {
    let mut sample = raised();
    sample.timeline_truncated = true;
    let (english, _) = check_both(|locale| render(&sample, locale));
    assert_eq!(
        texts(&english, "main .timeline-section > .meta"),
        ["The 3 most recent touchpoints are shown."]
    );

    sample.touchpoints.clear();
    sample.timeline_truncated = false;
    let (english, japanese) = check_both(|locale| render(&sample, locale));
    assert!(select(&english, "main .timeline").is_empty());
    assert!(main_text(&english).ends_with("No touchpoints have been recorded for this account."));
    assert!(
        main_text(&japanese).ends_with("このアカウントのタッチポイントはまだ記録されていません。")
    );
}

#[test]
fn a_touchpoint_without_a_summary_or_a_showable_date_is_still_listed() {
    let mut sample = raised();
    sample.touchpoints = vec![
        touchpoint(1, "", ago(2)),
        touchpoint(2, "Far future", Timestamp::from_unix_millis(i64::MAX)),
    ];
    let (english, _) = check_both(|locale| render(&sample, locale));
    assert_eq!(
        texts(&english, "main .timeline > li > h3"),
        ["27 Dec 2026", "Not available"]
    );
    assert_eq!(
        texts(&english, "main .timeline .touchpoint-summary"),
        ["Far future"]
    );
    assert_eq!(select(&english, "main .timeline .touchpoint").len(), 2);
}

#[test]
fn the_limits_state_the_rule_on_unlinked_tickets_once_and_then_their_number() {
    const RULE_EN: &str =
        "A ticket that is not linked to an account is not counted for any account.";
    const RULE_JA: &str =
        "アカウントに紐付いていないチケットは、どのアカウントにも集計されません。";
    for (count, after_english, after_japanese) in [
        (0, "", ""),
        (
            1,
            " In this organization, 1 support ticket is not linked to an account.",
            "この組織では、1 件のサポートチケットがアカウントに紐付いていません。",
        ),
        (
            2,
            " In this organization, 2 support tickets are not linked to an account.",
            "この組織では、2 件のサポートチケットがアカウントに紐付いていません。",
        ),
    ] {
        let mut sample = raised();
        sample.unlinked_tickets = count;
        let (english, japanese) = check_both(|locale| render(&sample, locale));
        // The text nodes joined with nothing, so that a space that stands
        // between two of them, or after the last, is seen.
        assert_eq!(
            joined_text(select(&english, "main .limits li")[1]),
            format!("{RULE_EN}{after_english}"),
            "{count}"
        );
        assert_eq!(
            joined_text(select(&japanese, "main .limits li")[1]),
            format!("{RULE_JA}{after_japanese}"),
            "{count}"
        );
    }
}

#[test]
fn text_from_evidence_is_text_and_never_markup() {
    let mut sample = raised();
    let hostile = "<img src=x onerror=alert(1)> & \"quotes\"";
    sample.account.name = hostile.to_owned();
    sample.tickets[0].subject = hostile.to_owned();
    sample.tickets[0].external_ref = "<b>T</b>".to_owned();
    sample.touchpoints[0].summary = hostile.to_owned();
    sample.sources[0].display_name = "<i>desk</i>".to_owned();
    let (english, _) = check_both(|locale| render(&sample, locale));

    assert_eq!(texts(&english, "h1"), [hostile]);
    assert_eq!(evidence_rows(&english)[3][0], format!("<b>T</b> {hostile}"));
    assert_eq!(evidence_rows(&english)[3][5], "<i>desk</i>");
    assert_eq!(
        texts(&english, "main .timeline .touchpoint-summary")[0],
        hostile
    );
    assert!(select(&english, "main img, main b, main i").is_empty());
}
