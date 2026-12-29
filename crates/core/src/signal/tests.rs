use core::time::Duration;

use super::*;
use crate::time::days;

fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

#[test]
fn data_within_the_limit_is_fresh() {
    let now = at("2026-12-29T00:00:00Z");
    let horizon = at("2026-12-26T00:00:00Z");
    assert_eq!(
        Freshness::at(now, horizon, days(3)),
        Freshness::Fresh { horizon }
    );
}

#[test]
fn data_older_than_the_limit_is_stale_and_says_how_old() {
    let now = at("2026-12-29T00:00:00.001Z");
    let horizon = at("2026-12-26T00:00:00Z");
    let freshness = Freshness::at(now, horizon, days(3));
    assert_eq!(
        freshness,
        Freshness::Stale {
            horizon,
            age: days(3) + Duration::from_millis(1)
        }
    );
    assert!(freshness.is_stale());
    assert_eq!(freshness.horizon(), horizon);
}

#[test]
fn a_horizon_after_the_evaluation_is_fresh() {
    let now = at("2026-12-29T00:00:00Z");
    let horizon = at("2026-12-29T00:05:00Z");
    assert!(!Freshness::at(now, horizon, Duration::ZERO).is_stale());
}
