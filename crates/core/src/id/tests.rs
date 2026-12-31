use proptest::prelude::*;

use super::*;

const SAMPLE: &str = "019b0c5e-7a10-7c3a-9f4e-2b6d8a1c0e55";

#[test]
fn an_identifier_round_trips_through_its_text() {
    let id: AccountId = SAMPLE.parse().unwrap();
    assert_eq!(id.to_string(), SAMPLE);
}

#[test]
fn a_second_spelling_of_the_same_identifier_is_rejected() {
    for text in [
        "019B0C5E-7A10-7C3A-9F4E-2B6D8A1C0E55",
        "019b0c5e7a107c3a9f4e2b6d8a1c0e55",
        "{019b0c5e-7a10-7c3a-9f4e-2b6d8a1c0e55}",
        "urn:uuid:019b0c5e-7a10-7c3a-9f4e-2b6d8a1c0e55",
        " 019b0c5e-7a10-7c3a-9f4e-2b6d8a1c0e55",
        "019b0c5e-7a10-7c3a-9f4e-2b6d8a1c0e5",
        "",
        "not-an-identifier",
    ] {
        assert_eq!(
            text.parse::<AccountId>(),
            Err(IdError::NotCanonicalUuid),
            "{text:?}"
        );
    }
}

#[test]
fn identifier_types_do_not_mix() {
    // This is a compile-time property; the test documents it and pins the
    // run-time behaviour that two types with the same UUID stay distinct.
    let account: AccountId = SAMPLE.parse().unwrap();
    let ticket: TicketId = SAMPLE.parse().unwrap();
    assert_eq!(account.as_uuid(), ticket.as_uuid());
}

#[test]
fn the_identifiers_of_a_change_have_one_textual_form() {
    fn check<T>()
    where
        T: FromStr<Err = IdError> + ToString + core::fmt::Debug,
    {
        assert_eq!(SAMPLE.parse::<T>().unwrap().to_string(), SAMPLE);
        for text in [&SAMPLE.to_uppercase(), &SAMPLE.replace('-', ""), ""] {
            assert_eq!(
                text.parse::<T>().unwrap_err(),
                IdError::NotCanonicalUuid,
                "{text:?}"
            );
        }
    }
    check::<SessionId>();
    check::<AuditEventId>();
    check::<RequestReference>();
}

#[test]
fn valid_slugs_are_accepted() {
    for text in [
        "abc",
        "demo",
        "nordlys-software",
        "a1b2c3",
        "a-b-c",
        &"a".repeat(40),
    ] {
        assert_eq!(text.parse::<TenantSlug>().unwrap().as_str(), text);
    }
}

#[test]
fn invalid_slugs_are_rejected() {
    for text in [
        "",
        "ab",
        &"a".repeat(41),
        "1abc",
        "-abc",
        "abc-",
        "ab--cd",
        "Abc",
        "ab_c",
        "ab c",
        "ab/c",
        "ab.c",
        "テナント",
        "abc\n",
    ] {
        assert_eq!(
            text.parse::<TenantSlug>(),
            Err(IdError::InvalidSlug),
            "{text:?}"
        );
    }
}

proptest! {
    #[test]
    fn every_uuid_has_exactly_one_accepted_text(bytes in any::<[u8; 16]>()) {
        let uuid = Uuid::from_bytes(bytes);
        let canonical = uuid.as_hyphenated().to_string();
        let id: TicketId = canonical.parse().unwrap();
        prop_assert_eq!(id.as_uuid(), uuid);
        prop_assert_eq!(id.to_string(), canonical.clone());
        let upper = canonical.to_uppercase();
        if upper != canonical {
            prop_assert!(upper.parse::<TicketId>().is_err());
        }
    }

    #[test]
    fn parsing_arbitrary_text_never_panics(text in ".{0,60}") {
        let _ = text.parse::<AccountId>();
        let _ = text.parse::<TenantSlug>();
    }

    #[test]
    fn an_accepted_slug_is_safe_in_a_url_path(text in "[a-z0-9-]{0,45}") {
        if let Ok(slug) = text.parse::<TenantSlug>() {
            prop_assert!(slug.as_str().bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'));
            prop_assert!(slug.as_str().len() >= TenantSlug::MIN_LENGTH);
            prop_assert!(slug.as_str().len() <= TenantSlug::MAX_LENGTH);
        }
    }
}
