use super::*;

/// Texts that are deliberately the same in both languages.
const SAME_IN_BOTH: [&str; 1] = ["product_name"];

#[test]
fn the_catalogue_of_a_locale_is_that_locale() {
    for locale in Locale::ALL {
        assert_eq!(catalogue(locale).locale(), locale);
    }
}

#[test]
fn a_space_stands_between_two_sentences_in_english_and_nothing_in_japanese() {
    assert_eq!(catalogue(Locale::En).between_sentences(), " ");
    assert_eq!(catalogue(Locale::Ja).between_sentences(), "");
}

#[test]
fn every_fixed_text_follows_the_content_rules() {
    assert!(!STATIC_TEXTS.is_empty());
    for (name, english, japanese) in STATIC_TEXTS {
        for (language, text) in [("en", english), ("ja", japanese)] {
            assert!(!text.is_empty(), "{name} ({language}) is empty");
            assert_eq!(
                text.trim(),
                *text,
                "{name} ({language}) has outer whitespace"
            );
            // UX-I18N-05: a text carries no manual line break.
            assert!(
                !text.contains('\n'),
                "{name} ({language}) contains a line break"
            );
            assert!(
                !text.contains("  "),
                "{name} ({language}) contains a double space"
            );
            // Texts are plain text. Markup belongs to the views.
            assert!(
                !text.contains('<') && !text.contains('>'),
                "{name} ({language}) contains markup"
            );
        }
        if !SAME_IN_BOTH.contains(name) {
            assert_ne!(english, japanese, "{name} is not translated");
            assert!(
                english.is_ascii(),
                "{name} (en) contains non-ASCII characters"
            );
            assert!(!japanese.is_ascii(), "{name} (ja) looks untranslated");
        }
    }
}

#[test]
fn the_names_of_fixed_texts_are_unique() {
    let mut names: Vec<&str> = STATIC_TEXTS.iter().map(|(name, _, _)| *name).collect();
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(before, names.len());
}

#[test]
fn the_table_and_the_trait_agree() {
    let english = catalogue(Locale::En);
    let japanese = catalogue(Locale::Ja);
    let text = |name: &str| {
        STATIC_TEXTS
            .iter()
            .find(|(candidate, _, _)| *candidate == name)
            .copied()
            .unwrap()
    };
    assert_eq!(english.skip_to_main(), text("skip_to_main").1);
    assert_eq!(japanese.skip_to_main(), text("skip_to_main").2);
    assert_eq!(japanese.signal_raised(), "シグナルあり");
}

#[test]
fn english_counts_agree_in_number() {
    let english = catalogue(Locale::En);
    assert!(
        english
            .unlinked_tickets(1)
            .starts_with("1 support ticket is ")
    );
    assert!(
        english
            .unlinked_tickets(2)
            .starts_with("2 support tickets are ")
    );
    assert!(
        english
            .unlinked_tickets(0)
            .starts_with("0 support tickets are ")
    );
    assert_eq!(
        english.signal_summary_raised(1, 4, 14, "29 Dec 2026, 12:00 UTC"),
        "Open high-priority tickets rose from 1 to 4 in the 14 days up to 29 Dec 2026, 12:00 UTC."
    );
    assert!(
        english
            .signal_summary_raised(0, 3, 1, "X")
            .ends_with("in the 1 day up to X.")
    );
    assert_eq!(
        english.window_note(1, "X"),
        "The window is the 1 day up to X."
    );
}

#[test]
fn the_number_of_unlinked_tickets_follows_its_rule_without_repeating_it() {
    for (count, english, japanese) in [
        (
            0,
            "In this organization, 0 support tickets are not linked to an account.",
            "この組織では、0 件のサポートチケットがアカウントに紐付いていません。",
        ),
        (
            1,
            "In this organization, 1 support ticket is not linked to an account.",
            "この組織では、1 件のサポートチケットがアカウントに紐付いていません。",
        ),
        (
            2,
            "In this organization, 2 support tickets are not linked to an account.",
            "この組織では、2 件のサポートチケットがアカウントに紐付いていません。",
        ),
        (
            11,
            "In this organization, 11 support tickets are not linked to an account.",
            "この組織では、11 件のサポートチケットがアカウントに紐付いていません。",
        ),
    ] {
        assert_eq!(catalogue(Locale::En).limit_unlinked_number(count), english);
        assert_eq!(catalogue(Locale::Ja).limit_unlinked_number(count), japanese);
    }
}

#[test]
fn no_text_about_a_result_says_now() {
    // A result describes the data as it was last received, which is not
    // now. Only the sentence that warns about exactly that says "now".
    for locale in Locale::ALL {
        let messages = catalogue(locale);
        for text in [
            messages.signal_summary_raised(1, 4, 14, "X"),
            messages.signal_summary_not_raised(1, 1, 14, "X"),
            messages.window_note(14, "X"),
            messages.rule_conditions(2, 3, 14),
            messages.column_open_at_start().to_owned(),
            messages.column_open_at_end().to_owned(),
            messages.role_opened_in_window().to_owned(),
            messages.role_open_before_window().to_owned(),
            messages.role_resolved_in_window().to_owned(),
            messages.signal_conditions_not_met().to_owned(),
        ] {
            for word in [" now", "last 14", "still", "現在", "直近", "今"] {
                assert!(!text.contains(word), "{text:?} says {word:?}");
            }
        }
    }
}

#[test]
fn phrases_contain_their_values_in_both_languages() {
    for locale in Locale::ALL {
        let messages = catalogue(locale);
        for summary in [
            messages.signal_summary_raised(1, 4, 14, "X0"),
            messages.signal_summary_not_raised(1, 4, 14, "X0"),
        ] {
            assert!(
                summary.contains('1')
                    && summary.contains('4')
                    && summary.contains("14")
                    && summary.contains("X0"),
                "{summary}"
            );
        }
        let conditions = messages.rule_conditions(2, 3, 14);
        assert!(conditions.contains('2') && conditions.contains('3') && conditions.contains("14"));
        assert!(
            messages
                .rule_version("support.rule", 7)
                .contains("support.rule")
        );
        assert!(messages.rule_version("support.rule", 7).contains('7'));
        assert!(messages.signed_in_as("Aiko").contains("Aiko"));
        assert!(messages.will_sign_in_as("Aiko").contains("Aiko"));
        assert!(messages.data_stale_warning(9, "X").contains('9'));
        assert!(messages.error_reference("abc-123").contains("abc-123"));
        assert!(
            messages
                .error_forbidden_body(messages.permission_account_read())
                .contains(messages.permission_account_read())
        );
        assert!(messages.accounts_caption(5).contains('5'));
        assert!(messages.evidence_caption(4).contains('4'));
        assert!(messages.timeline_limited(50).contains("50"));
        assert!(messages.source("Demo").contains("Demo"));
        assert!(messages.received("X1").contains("X1"));
        assert!(messages.evaluated_at("X2").contains("X2"));
        assert!(messages.data_received("X3").contains("X3"));
        let note = messages.window_note(14, "X4");
        assert!(note.contains("14") && note.contains("X4"), "{note}");
    }
}

#[test]
fn dates_are_written_in_the_convention_of_the_language() {
    let english = catalogue(Locale::En);
    let japanese = catalogue(Locale::Ja);
    assert_eq!(english.date(2026, 12, 29), "29 Dec 2026");
    assert_eq!(japanese.date(2026, 12, 29), "2026年12月29日");
    assert_eq!(
        english.date_time_utc(2026, 1, 5, 9, 3),
        "5 Jan 2026, 09:03 UTC"
    );
    assert_eq!(
        japanese.date_time_utc(2026, 1, 5, 9, 3),
        "2026年1月5日 09:03 UTC"
    );
}

#[test]
fn a_month_out_of_range_does_not_panic() {
    let english = catalogue(Locale::En);
    assert_eq!(english.date(2026, 0, 1), "2026-00-01");
    assert_eq!(english.date(2026, 13, 1), "2026-13-01");
}
