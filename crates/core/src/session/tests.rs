use super::*;
use crate::time::Timestamp;

const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn a_token_digest_round_trips_through_its_text() {
    let digest: TokenDigest = DIGEST.parse().unwrap();
    assert_eq!(digest.as_str(), DIGEST);
    assert_eq!(digest.to_string(), DIGEST);
}

#[test]
fn every_other_text_is_refused() {
    let too_short = &DIGEST[1..];
    let too_long = format!("{DIGEST}0");
    let upper_case = DIGEST.to_uppercase();
    let one_upper_case = format!("A{too_short}");
    let not_hexadecimal = format!("g{too_short}");
    let with_a_space = format!(" {too_short}");
    let with_a_zero_byte = format!("{DIGEST}\0x");
    let with_a_zero_byte_inside = format!("\0{too_short}");
    // 64 characters that are 65 bytes, and 63 characters that are 64.
    let not_64_bytes = format!("é{too_short}");
    let not_64_characters = format!("é{}", &DIGEST[2..]);
    for text in [
        "",
        too_short,
        &too_long,
        &upper_case,
        &one_upper_case,
        &not_hexadecimal,
        &with_a_space,
        &with_a_zero_byte,
        &with_a_zero_byte_inside,
        &not_64_bytes,
        &not_64_characters,
    ] {
        assert_eq!(
            text.parse::<TokenDigest>(),
            Err(TokenDigestError),
            "{text:?}"
        );
    }
}

#[test]
fn a_session_lives_twelve_hours() {
    let start = Timestamp::parse_rfc3339("2026-12-29T09:30:00Z").unwrap();
    assert_eq!(
        start.plus(SESSION_LIFETIME),
        Timestamp::parse_rfc3339("2026-12-29T21:30:00Z").unwrap()
    );
}

#[test]
fn a_method_has_a_stored_name() {
    assert_eq!(SignInMethod::ALL, [SignInMethod::Development]);
    assert_eq!(SignInMethod::Development.key(), "development");
}
