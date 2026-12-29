use proptest::prelude::*;

use super::*;

fn header(value: &str) -> Locale {
    negotiate(None, None, Some(value), Locale::En)
}

#[test]
fn tags_round_trip() {
    for locale in Locale::ALL {
        assert_eq!(Locale::from_tag(locale.tag()), Some(locale));
    }
    for tag in ["", "EN", "ja-JP", "fr", "en ", "japanese"] {
        assert_eq!(Locale::from_tag(tag), None, "{tag:?}");
    }
}

#[test]
fn an_explicit_choice_wins_over_everything() {
    assert_eq!(
        negotiate(Some("ja"), Some("en"), Some("en"), Locale::En),
        Locale::Ja
    );
}

#[test]
fn a_remembered_choice_wins_over_the_browser() {
    assert_eq!(
        negotiate(None, Some("ja"), Some("en"), Locale::En),
        Locale::Ja
    );
}

#[test]
fn an_unsupported_value_is_ignored_not_an_error() {
    assert_eq!(
        negotiate(Some("fr"), Some("ja"), None, Locale::En),
        Locale::Ja
    );
    assert_eq!(
        negotiate(Some("fr"), Some("de"), Some("ja"), Locale::En),
        Locale::Ja
    );
    assert_eq!(
        negotiate(Some("<script>"), None, None, Locale::Ja),
        Locale::Ja
    );
}

#[test]
fn the_fallback_applies_when_nothing_decides() {
    assert_eq!(negotiate(None, None, None, Locale::Ja), Locale::Ja);
    assert_eq!(
        negotiate(None, None, Some("fr, de;q=0.8"), Locale::Ja),
        Locale::Ja
    );
    assert_eq!(negotiate(None, None, Some(""), Locale::En), Locale::En);
}

#[test]
fn the_browser_preference_follows_quality_values() {
    assert_eq!(header("ja"), Locale::Ja);
    assert_eq!(header("ja-JP,ja;q=0.9,en-US;q=0.8,en;q=0.7"), Locale::Ja);
    assert_eq!(header("en-US,en;q=0.9,ja;q=0.8"), Locale::En);
    assert_eq!(header("fr;q=1, ja;q=0.2, en;q=0.1"), Locale::Ja);
    assert_eq!(header("en;q=0.5, ja;q=0.5"), Locale::En);
    assert_eq!(header("JA"), Locale::Ja);
}

#[test]
fn a_quality_of_zero_excludes_a_language() {
    assert_eq!(header("ja;q=0, en;q=0.1"), Locale::En);
    assert_eq!(
        negotiate(None, None, Some("ja;q=0"), Locale::En),
        Locale::En
    );
    assert_eq!(
        negotiate(None, None, Some("en;q=0.000"), Locale::Ja),
        Locale::Ja
    );
}

#[test]
fn a_malformed_quality_disqualifies_its_range() {
    for value in [
        "ja;q=2",
        "ja;q=1.5",
        "ja;q=0.1234",
        "ja;q=abc",
        "ja;q=",
        "ja;x=1",
        "ja;q=-1",
    ] {
        assert_eq!(
            negotiate(None, None, Some(value), Locale::En),
            Locale::En,
            "{value:?}"
        );
    }
    assert_eq!(header("ja;q=1.000"), Locale::Ja);
    assert_eq!(header("ja; q=0.9"), Locale::Ja);
}

#[test]
fn a_wildcard_selects_nothing_by_itself() {
    assert_eq!(negotiate(None, None, Some("*"), Locale::Ja), Locale::Ja);
}

#[test]
fn only_the_first_ranges_of_a_long_header_are_considered() {
    let mut value = "fr,".repeat(MAX_RANGES);
    value.push_str("ja");
    assert_eq!(negotiate(None, None, Some(&value), Locale::En), Locale::En);
}

proptest! {
    #[test]
    fn negotiation_never_panics_and_always_answers(
        query in proptest::option::of(".{0,12}"),
        cookie in proptest::option::of(".{0,12}"),
        accept in proptest::option::of(".{0,200}"),
    ) {
        let locale = negotiate(query.as_deref(), cookie.as_deref(), accept.as_deref(), Locale::En);
        prop_assert!(Locale::ALL.contains(&locale));
    }
}
