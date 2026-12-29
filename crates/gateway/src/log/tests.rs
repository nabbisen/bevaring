use proptest::prelude::*;

use super::*;

fn record() -> Record {
    Record {
        reference: "019b0c5e-1111-7222-8333-444444444444".to_owned(),
        method: "GET",
        route: "/t/{tenant}/accounts",
        status: 200,
        outcome: "ok",
        detail: None,
        duration_ms: None,
    }
}

#[test]
fn an_entry_is_one_line_of_json() {
    let line = record().to_string();
    assert_eq!(
        line,
        "{\"event\":\"request\",\"reference\":\"019b0c5e-1111-7222-8333-444444444444\",\
         \"method\":\"GET\",\"route\":\"/t/{tenant}/accounts\",\"status\":200,\"outcome\":\"ok\"}"
    );
    assert!(!record().is_failure());
}

#[test]
fn a_failure_carries_its_reason_and_the_duration() {
    let entry = Record {
        status: 503,
        outcome: "unavailable",
        detail: Some("account_list: D1_ERROR: \"no such table\"\n\tat line 1 \\ end".to_owned()),
        duration_ms: Some(12),
        ..record()
    };
    assert!(entry.is_failure());
    let value: serde_json::Value = serde_json::from_str(&entry.to_string()).unwrap();
    assert_eq!(value["status"], 503);
    assert_eq!(value["outcome"], "unavailable");
    assert_eq!(value["duration_ms"], 12);
    assert_eq!(
        value["detail"],
        "account_list: D1_ERROR: \"no such table\"\n\tat line 1 \\ end"
    );
    assert_eq!(entry.to_string().lines().count(), 1);
}

proptest! {
    #[test]
    fn any_text_survives_as_valid_json(detail in any::<String>(), reference in ".{0,40}") {
        let entry = Record { reference: reference.clone(), detail: Some(detail.clone()), ..record() };
        let line = entry.to_string();
        prop_assert!(!line.contains('\n'));
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        prop_assert_eq!(value["detail"].as_str(), Some(detail.as_str()));
        prop_assert_eq!(value["reference"].as_str(), Some(reference.as_str()));
    }
}
