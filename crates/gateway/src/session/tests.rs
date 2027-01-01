use bevaring_core::session::TokenDigest;

use super::*;
use crate::config::{Config, Setting};

/// The key of a run, as the configuration holds it.
fn key(text: &str) -> DevelopmentKey {
    let setting = |value: &str| Setting::Text(value.to_owned());
    Config::from_settings(
        &setting("local"),
        &setting("019b0c5e-0000-7000-8000-000000000001"),
        &setting(text),
    )
    .unwrap()
    .development_sign_in()
    .unwrap()
    .key()
    .clone()
}

/// The bytes `00` to `1f`.
fn counting() -> SessionToken {
    let mut bytes = [0; SessionToken::BYTES];
    for (byte, value) in bytes.iter_mut().zip(0..) {
        *byte = value;
    }
    SessionToken::from_bytes(bytes)
}

const COUNTING_TEXT: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";

fn digest(text: &str) -> TokenDigest {
    text.parse().unwrap()
}

// The known answers were computed with another implementation of HMAC.

#[test]
fn the_digest_is_the_keyed_one_of_the_bytes_of_the_token() {
    let computed = counting()
        .digest(&key("0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKL"))
        .unwrap();
    assert_ne!(
        computed,
        digest("52a4577e729f650af976220ee958e523d376b65bb64af369ad1a446e9ded8009"),
        "the message holds the 64 characters in place of the 32 bytes"
    );
    assert_ne!(
        computed,
        digest("74e88b5e75e28fd10473df62372fe9cadc32713ef2fb2e60f8850c44d6080188"),
        "the digest is computed without the key"
    );
    assert_eq!(
        computed,
        digest("14a541328f144fb66c700acddd8d2d7d2ed2ace2968d8502427baefd52d5b15c")
    );
}

#[test]
fn the_digest_of_another_key_and_token_is_the_known_one() {
    assert_eq!(
        SessionToken::from_bytes([0xff; SessionToken::BYTES])
            .digest(&key(&"A".repeat(32)))
            .unwrap(),
        digest("1722b88f78dcfb4dc06dba75bcb31963b297fc098ac8e89911b12af7ababd3e5")
    );
}

#[test]
fn a_cookie_holds_a_token_as_64_characters_and_nothing_else_is_one() {
    assert_eq!(SessionToken::from_cookie(COUNTING_TEXT), Some(counting()));
    assert_eq!(
        SessionToken::from_cookie(&"ff".repeat(32)),
        Some(SessionToken::from_bytes([0xff; 32]))
    );
    let text = COUNTING_TEXT;
    let short = &text[1..];
    for refused in [
        String::new(),
        short.to_owned(),
        format!("{text}0"),
        format!("{text}00"),
        text[2..].to_owned(),
        text.to_uppercase(),
        format!("A{short}"),
        format!("g{short}"),
        format!("G{short}"),
        format!(" {short}"),
        format!("{short} "),
        format!(" {text}"),
        format!("{text} "),
        format!("/{short}"),
        format!(":{short}"),
        format!("`{short}"),
        format!("+{short}"),
        format!("\0{short}"),
        // 64 bytes that are 63 characters, and 64 characters that are 65.
        format!("é{}", &text[2..]),
        format!("é{short}"),
    ] {
        assert_eq!(SessionToken::from_cookie(&refused), None, "{refused:?}");
    }
}

#[test]
fn the_cookie_is_set_for_the_port_and_with_no_lifetime() {
    for (port, name) in [
        (Some(8787), "bevaring_session_8787"),
        (Some(80), "bevaring_session_80"),
        (None, "bevaring_session"),
    ] {
        assert_eq!(cookie_name(port), name);
        assert_eq!(
            counting().set_cookie(port).expose(),
            format!("{name}={COUNTING_TEXT}; Path=/; HttpOnly; SameSite=Lax")
        );
    }
}

#[test]
fn a_token_is_equal_to_itself_and_to_no_other() {
    assert_eq!(counting(), counting());
    // One bit of the first byte, and one of the last.
    for position in [0, 31] {
        let mut bytes = [0; SessionToken::BYTES];
        bytes[position] = 1;
        assert_ne!(
            SessionToken::from_bytes(bytes),
            SessionToken::from_bytes([0; SessionToken::BYTES]),
            "{position}"
        );
    }
}

#[test]
fn neither_a_token_nor_its_cookie_prints_itself() {
    assert_eq!(format!("{:?}", counting()), "SessionToken(..)");
    assert_eq!(format!("{:?}", counting().set_cookie(None)), "Secret(..)");
}
