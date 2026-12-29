use proptest::prelude::*;

use super::*;

fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

#[test]
fn the_epoch_is_zero() {
    assert_eq!(at("1970-01-01T00:00:00Z").unix_millis(), 0);
}

#[test]
fn an_offset_is_normalized_to_utc() {
    assert_eq!(at("2026-12-29T18:30:00+09:00"), at("2026-12-29T09:30:00Z"));
}

#[test]
fn precision_finer_than_a_millisecond_is_dropped() {
    assert_eq!(at("2026-12-29T09:30:00.123999Z").unix_millis() % 1_000, 123);
    // Before the epoch the instant is rounded toward the past, never forward.
    assert_eq!(at("1969-12-31T23:59:59.9995Z").unix_millis(), -1);
}

#[test]
fn text_that_is_not_rfc3339_is_rejected() {
    for text in [
        "",
        "2026-12-29",
        "2026-12-29 09:30:00",
        "29/12/2026",
        "2026-13-01T00:00:00Z",
    ] {
        assert_eq!(
            Timestamp::parse_rfc3339(text),
            Err(TimeError::NotRfc3339),
            "{text:?}"
        );
    }
}

#[test]
fn the_utc_calendar_form_is_rfc3339() {
    let utc = at("2026-02-28T23:59:59.999Z").utc().unwrap();
    assert_eq!(utc.date(), (2026, 2, 28));
    assert_eq!(utc.to_string(), "2026-02-28T23:59:59Z");
    assert_eq!(
        at("2024-02-29T00:00:00Z").utc().unwrap().date(),
        (2024, 2, 29)
    );
}

#[test]
fn an_instant_outside_the_supported_years_has_no_calendar_form() {
    assert_eq!(
        Timestamp::from_unix_millis(i64::MAX).utc(),
        Err(TimeError::OutOfRange)
    );
    assert_eq!(
        Timestamp::from_unix_millis(i64::MIN).utc(),
        Err(TimeError::OutOfRange)
    );
    assert_eq!(
        at("0000-01-01T00:00:00Z")
            .minus(Duration::from_millis(1))
            .utc(),
        Err(TimeError::OutOfRange)
    );
    assert!(at("9999-12-31T23:59:59Z").utc().is_ok());
    assert_eq!(
        at("9999-12-31T23:59:59Z")
            .plus(Duration::from_secs(1))
            .utc(),
        Err(TimeError::OutOfRange)
    );
}

#[test]
fn arithmetic_saturates_instead_of_overflowing() {
    let latest = Timestamp::from_unix_millis(i64::MAX);
    let earliest = Timestamp::from_unix_millis(i64::MIN);
    assert_eq!(latest.plus(Duration::MAX), latest);
    assert_eq!(earliest.minus(Duration::MAX), earliest);
    assert_eq!(earliest.since(latest), Duration::ZERO);
    assert_eq!(latest.since(earliest), Duration::from_millis(u64::MAX));
}

#[test]
fn days_are_whole_days() {
    assert_eq!(days(14), Duration::from_secs(14 * 24 * 60 * 60));
    assert_eq!(whole_days(days(3)), 3);
    assert_eq!(whole_days(days(3) - Duration::from_secs(1)), 2);
    assert_eq!(
        at("2026-12-29T00:00:00Z").minus(days(14)),
        at("2026-12-15T00:00:00Z")
    );
}

proptest! {
    #[test]
    fn the_calendar_form_parses_back_to_the_same_second(
        millis in -62_167_219_200_000_i64..=253_402_300_799_999_i64,
    ) {
        let instant = Timestamp::from_unix_millis(millis);
        let text = instant.utc().unwrap().to_string();
        let parsed = Timestamp::parse_rfc3339(&text).unwrap();
        prop_assert_eq!(parsed.unix_millis(), millis.div_euclid(1_000) * 1_000);
    }

    #[test]
    fn since_is_the_inverse_of_minus(millis in -4_000_000_000_000_i64..4_000_000_000_000_i64, back in 0_u64..4_000_000_000_000_u64) {
        let instant = Timestamp::from_unix_millis(millis);
        let duration = Duration::from_millis(back);
        prop_assert_eq!(instant.since(instant.minus(duration)), duration);
        prop_assert_eq!(instant.minus(duration).plus(duration), instant);
    }

    #[test]
    fn parsing_arbitrary_text_never_panics(text in ".{0,40}") {
        let _ = Timestamp::parse_rfc3339(&text);
    }
}
