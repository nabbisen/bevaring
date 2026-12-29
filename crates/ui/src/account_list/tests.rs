use bevaring_core::id::AccountId;
use bevaring_core::uuid::Uuid;
use bevaring_i18n::Locale;

use super::*;
use crate::test_support::{
    ago, check_both, evaluation, frame, growing_backlog, growing_backlog_at, main_text, select,
    tenant, text, texts, ticket,
};

struct Sample {
    account: Account,
    evaluation: Evaluation,
}

fn sample(n: u128, name: &str, evaluation: Evaluation) -> Sample {
    Sample {
        account: Account {
            id: AccountId::from_uuid(Uuid::from_u128(n)),
            name: name.to_owned(),
            owner: None,
        },
        evaluation,
    }
}

/// Renders the list of a tenant whose support data was last received
/// `horizon_days_ago` days ago, or never.
fn render_at(
    samples: &[Sample],
    unlinked_tickets: u32,
    horizon_days_ago: Option<u32>,
    locale: Locale,
) -> Document {
    let tenant = tenant();
    let rows: Vec<AccountListRow<'_>> = samples
        .iter()
        .map(|sample| AccountListRow {
            account: &sample.account,
            evaluation: &sample.evaluation,
        })
        .collect();
    let path = links::accounts(&tenant.slug);
    AccountListPage {
        tenant: &tenant,
        rows: &rows,
        parameters: Parameters::default(),
        window: horizon_days_ago
            .map(|days| Window::observed(&Parameters::default(), ago(0), ago(days))),
        unlinked_tickets,
    }
    .render(&frame(locale, &path, &tenant))
}

fn render(samples: &[Sample], unlinked_tickets: u32, locale: Locale) -> Document {
    render_at(samples, unlinked_tickets, Some(1), locale)
}

/// One account in each state a signal can be in.
fn every_state() -> Vec<Sample> {
    // The samples share one account identifier in their tickets, which is
    // the identifier the evaluation helper evaluates for.
    vec![
        sample(
            0xa1,
            "Kita Robotics",
            evaluation(&growing_backlog(), Some(1)),
        ),
        sample(
            0xa2,
            "Aozora Logistics",
            evaluation(&[ticket(9, "One", 30, None)], Some(1)),
        ),
        sample(
            0xa3,
            "Minato Retail",
            evaluation(&growing_backlog_at(9), Some(9)),
        ),
        sample(0xa4, "Hinode Foods", evaluation(&growing_backlog(), None)),
    ]
}

fn cells(html: &scraper::Html) -> Vec<Vec<String>> {
    select(html, "main tbody tr")
        .into_iter()
        .map(|row| {
            let cell = scraper::Selector::parse("th, td").unwrap();
            row.select(&cell).map(text).collect()
        })
        .collect()
}

#[test]
fn every_state_is_said_in_words_with_its_numbers() {
    let samples = every_state();
    let (english, japanese) = check_both(|locale| render(&samples, 0, locale));

    assert_eq!(texts(&english, "h1"), ["Accounts"]);
    assert_eq!(
        texts(&english, "head > title"),
        ["Accounts \u{b7} Acme Cloud \u{b7} Bevaring"]
    );
    assert_eq!(
        texts(&english, "main thead th"),
        [
            "Account",
            "Signal",
            "Open high-priority tickets, start of window",
            "Open high-priority tickets, end of window"
        ]
    );
    // The note says when the window ends: when support data was last
    // received, a day before the page was made.
    assert_eq!(
        texts(&english, "main caption"),
        ["Accounts you can see (4) The window is the 14 days up to 28 Dec 2026, 12:00 UTC."]
    );
    assert_eq!(
        texts(&japanese, "main caption"),
        ["閲覧できるアカウント(4 件) 期間は 2026年12月28日 12:00 UTC までの 14 日間です。"]
    );
    assert_eq!(
        cells(&english),
        [
            ["Kita Robotics", "\u{25b2} Signal raised", "2", "4"],
            ["Aozora Logistics", "\u{25cb} No signal", "1", "1"],
            [
                "Minato Retail",
                "\u{25b2} Signal raised ! Data may be out of date",
                "2",
                "4"
            ],
            [
                "Hinode Foods",
                "? Cannot be evaluated",
                "Not available",
                "Not available"
            ],
        ]
    );

    assert_eq!(texts(&japanese, "h1"), ["アカウント"]);
    assert_eq!(
        cells(&japanese)[3],
        ["Hinode Foods", "? 評価できません", "該当なし", "該当なし"]
    );
    assert_eq!(cells(&japanese)[0][1], "\u{25b2} シグナルあり");
}

#[test]
fn the_mark_is_decoration_and_the_words_carry_the_state() {
    let samples = every_state();
    let (english, _) = check_both(|locale| render(&samples, 0, locale));
    let marks = select(&english, "main .status-mark");
    assert_eq!(marks.len(), 5);
    for mark in marks {
        assert_eq!(mark.value().attr("aria-hidden"), Some("true"));
    }
    // Every status has words besides its mark.
    for status in select(&english, "main .status") {
        let words: String = text(status).chars().filter(|c| c.is_alphabetic()).collect();
        assert!(words.len() > 5, "{}", text(status));
    }
}

#[test]
fn the_note_names_the_end_of_the_window_also_when_it_is_long_ago() {
    // Support data was last received nine days before the page was made.
    // The counts are about the 14 days before that, and the note says so.
    let samples = [sample(
        0xa3,
        "Minato Retail",
        evaluation(&growing_backlog_at(9), Some(9)),
    )];
    let (english, japanese) = check_both(|locale| render_at(&samples, 0, Some(9), locale));
    assert_eq!(
        texts(&english, "main caption"),
        ["Accounts you can see (1) The window is the 14 days up to 20 Dec 2026, 12:00 UTC."]
    );
    assert_eq!(
        cells(&english),
        [[
            "Minato Retail",
            "\u{25b2} Signal raised ! Data may be out of date",
            "2",
            "4"
        ]]
    );
    assert!(
        texts(&japanese, "main caption")[0].contains("2026年12月20日 12:00 UTC までの 14 日間")
    );
    // Nothing on the page says "now" about a count.
    assert!(!main_text(&english).contains("now"));
}

#[test]
fn missing_data_is_never_shown_as_zero() {
    let samples = [sample(0xa4, "Hinode Foods", evaluation(&[], None))];
    let (english, _) = check_both(|locale| render_at(&samples, 0, None, locale));
    let row = &cells(&english)[0];
    assert!(!row.iter().any(|cell| cell == "0"), "{row:?}");
    // Without support data there is no window to name.
    assert_eq!(
        texts(&english, "main caption"),
        ["Accounts you can see (1)"]
    );

    // An evaluated account without tickets does show zero: that is known.
    let samples = [sample(0xa4, "Hinode Foods", evaluation(&[], Some(1)))];
    let (english, _) = check_both(|locale| render(&samples, 0, locale));
    assert_eq!(
        cells(&english)[0],
        ["Hinode Foods", "\u{25cb} No signal", "0", "0"]
    );
}

#[test]
fn each_account_links_to_its_page() {
    let samples = every_state();
    let (english, _) = check_both(|locale| render(&samples, 0, locale));
    let hrefs: Vec<&str> = select(&english, "main tbody th a")
        .iter()
        .map(|link| link.value().attr("href").unwrap())
        .collect();
    assert_eq!(
        hrefs[0],
        "/t/acme/accounts/00000000-0000-0000-0000-0000000000a1"
    );
    assert_eq!(hrefs.len(), 4);
}

#[test]
fn unlinked_tickets_are_announced_above_the_table() {
    let samples = every_state();
    let (english, japanese) = check_both(|locale| render(&samples, 3, locale));
    assert_eq!(
        texts(&english, "main > .notice"),
        ["3 support tickets are not linked to an account. They are not counted for any account."]
    );
    assert!(texts(&japanese, "main > .notice")[0].starts_with("3 件のサポートチケット"));

    let (english, _) = check_both(|locale| render(&samples, 0, locale));
    assert!(select(&english, "main > .notice").is_empty());
}

#[test]
fn an_empty_list_says_that_nothing_is_visible() {
    let (english, japanese) = check_both(|locale| render(&[], 0, locale));
    assert!(select(&english, "table").is_empty());
    assert_eq!(
        texts(&english, "main p"),
        ["No accounts are visible to you in this organization."]
    );
    assert_eq!(
        texts(&japanese, "main p"),
        ["この組織で閲覧できるアカウントはありません。"]
    );
}

#[test]
fn an_account_name_is_text_and_never_markup() {
    let name = "<script>alert('x')</script> & <a href=//evil.example>Co</a>";
    let samples = [sample(0xa1, name, evaluation(&growing_backlog(), Some(1)))];
    let (english, _) = check_both(|locale| render(&samples, 0, locale));
    assert_eq!(cells(&english)[0][0], name);
    assert_eq!(select(&english, "main tbody a").len(), 1);
    assert!(!main_text(&english).is_empty());
}
