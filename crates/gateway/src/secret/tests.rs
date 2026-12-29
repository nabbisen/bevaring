use super::*;

const TEXT: &str = "0123456789abcdef0123456789abcdef";

#[test]
fn a_secret_is_never_printed() {
    let owned = Secret::new(TEXT.to_owned());
    let borrowed = Secret::new(TEXT);
    for printed in [
        format!("{owned:?}"),
        format!("{borrowed:?}"),
        format!("{owned:#?}"),
        // Also not from inside what holds it.
        format!("{:?}", Some(&owned)),
        format!("{:?}", (1, &borrowed)),
    ] {
        assert!(printed.contains("Secret(..)"), "{printed}");
        assert!(!printed.contains("0123"), "{printed}");
        assert!(!printed.contains("cdef"), "{printed}");
    }
}

#[test]
fn the_text_is_read_where_it_is_asked_for() {
    assert_eq!(Secret::new(TEXT).expose(), TEXT);
    assert_eq!(Secret::new(TEXT.to_owned()).expose(), TEXT);
}

#[test]
fn secrets_are_equal_when_their_texts_are() {
    assert_eq!(Secret::new(TEXT), Secret::new(TEXT.to_owned()));
    assert_ne!(Secret::new(TEXT), Secret::new("other"));
    assert_ne!(Secret::new(""), Secret::new(TEXT));
}

#[test]
fn the_same_text_is_the_same_and_nothing_else_is() {
    assert!(same(TEXT, TEXT));
    assert!(same("", ""));
    let mut last_differs = TEXT.to_owned();
    last_differs.pop();
    last_differs.push('g');
    for other in [
        "",
        "0",
        &TEXT[..31],
        &format!("{TEXT}0"),
        &last_differs,
        &TEXT.to_uppercase(),
        &format!("1{}", &TEXT[1..]),
    ] {
        assert!(!same(TEXT, other), "{other:?}");
        assert!(!same(other, TEXT), "{other:?}");
    }
}
