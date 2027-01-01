use super::*;

/// The fields of a body, by name; `None` when the body is no form.
fn fields(body: &[u8]) -> Option<Vec<(String, String)>> {
    Form::parse(body).map(|form| form.fields.into_iter().collect())
}

fn pairs(expected: &[(&str, &str)]) -> Option<Vec<(String, String)>> {
    Some(
        expected
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
    )
}

#[test]
fn an_empty_body_is_a_form_without_fields() {
    assert_eq!(fields(b""), pairs(&[]));
}

#[test]
fn a_form_is_pairs_with_one_equals_sign_and_one_ampersand_between_them() {
    assert_eq!(fields(b"a=1"), pairs(&[("a", "1")]));
    assert_eq!(fields(b"a=1&b=2"), pairs(&[("a", "1"), ("b", "2")]));
    // A value may be empty.
    assert_eq!(fields(b"a="), pairs(&[("a", "")]));
    assert_eq!(fields(b"a=&b="), pairs(&[("a", ""), ("b", "")]));
}

#[test]
fn a_pair_without_an_equals_sign_or_with_two_is_refused() {
    for body in ["a", "a&b=1", "a=1&b", "a=b=c", "a==", "==", "a=1&b=2="] {
        assert_eq!(fields(body.as_bytes()), None, "{body}");
    }
}

#[test]
fn an_empty_pair_is_refused() {
    for body in ["&", "&&", "a=1&", "&a=1", "a=1&&b=2"] {
        assert_eq!(fields(body.as_bytes()), None, "{body}");
    }
}

#[test]
fn an_empty_name_is_refused() {
    for body in ["=", "=1", "a=1&=2"] {
        assert_eq!(fields(body.as_bytes()), None, "{body}");
    }
}

#[test]
fn a_plus_is_a_space_and_a_percent_sign_names_a_byte() {
    assert_eq!(fields(b"a+b=c+d"), pairs(&[("a b", "c d")]));
    assert_eq!(fields(b"%61=%2b%2B"), pairs(&[("a", "++")]));
    // What a browser writes in place of the two signs of the grammar.
    assert_eq!(fields(b"a%26b=c%3Dd"), pairs(&[("a&b", "c=d")]));
    // A percent sign itself, and a byte of zero.
    assert_eq!(fields(b"a=%25%00"), pairs(&[("a", "%\0")]));
    // Bytes that are UTF-8 together, in both cases of the digits.
    assert_eq!(
        fields(b"k=%E3%81%82%e3%81%84"),
        pairs(&[("k", "\u{3042}\u{3044}")])
    );
    // UTF-8 that is written as it is.
    assert_eq!(fields("k=\u{3042}".as_bytes()), pairs(&[("k", "\u{3042}")]));
}

#[test]
fn a_percent_sign_without_two_hexadecimal_digits_is_refused() {
    for body in [
        "a=%", "a=%4", "a=%4g", "a=%g4", "a=%+1", "a=%%41", "%=1", "a%2=1", "a=%&b=1",
    ] {
        assert_eq!(fields(body.as_bytes()), None, "{body}");
    }
}

#[test]
fn bytes_that_are_not_utf_8_once_decoded_are_refused() {
    for body in [
        &b"a=%ff"[..],
        b"%ff=1",
        b"a=%c3",
        b"a=%c3%28",
        b"a=\xff",
        b"\xff=1",
    ] {
        assert_eq!(fields(body), None, "{body:?}");
    }
}

#[test]
fn a_name_that_comes_twice_is_refused_also_when_it_is_written_differently() {
    for body in [
        "a=1&a=1",
        "a=1&a=2",
        "a=1&b=2&a=3",
        "a=1&%61=2",
        "a+b=1&a%20b=2",
    ] {
        assert_eq!(fields(body.as_bytes()), None, "{body}");
    }
    // Names that differ in the case of a letter are two names.
    assert_eq!(fields(b"a=1&A=2"), pairs(&[("A", "2"), ("a", "1")]));
}

#[test]
fn a_form_gives_a_field_by_its_name_and_says_whether_it_holds_another() {
    let form = Form::parse(b"key=k1&lang=ja").unwrap();
    assert_eq!(form.field("key"), Some("k1"));
    assert_eq!(form.field("lang"), Some("ja"));
    assert_eq!(form.field("Key"), None);
    assert!(!form.holds_other_than(&["key", "lang"]));
    assert!(!form.holds_other_than(&["lang", "key", "more"]));
    assert!(form.holds_other_than(&["key"]));
    assert!(form.holds_other_than(&["lang"]));
    assert!(form.holds_other_than(&[]));
    assert!(!Form::parse(b"").unwrap().holds_other_than(&[]));
}

#[test]
fn a_form_and_a_body_print_their_size_and_nothing_they_hold() {
    let form = Form::parse(b"name-of-a-field=value-of-a-field&key=secret").unwrap();
    assert_eq!(format!("{form:?}"), "Form(2 fields)");

    let mut body = BodyCount::new();
    assert!(body.take(b"key=secret"));
    assert_eq!(format!("{body:?}"), "BodyCount(10 bytes)");
}

#[test]
fn pieces_that_end_below_the_limit_or_at_it_are_all_taken() {
    for length in [0, 1, BODY_LIMIT - 1, BODY_LIMIT] {
        let mut body = BodyCount::new();
        let sent = vec![b'x'; length];
        for piece in sent.chunks(1000) {
            assert!(body.take(piece), "{length}");
        }
        assert_eq!(body.bytes(), sent, "{length}");
    }
    // An empty piece changes nothing.
    let mut body = BodyCount::new();
    assert!(body.take(b""));
    assert_eq!(body.bytes(), b"");
}

#[test]
fn a_piece_that_passes_the_limit_says_enough_and_one_byte_more_is_kept() {
    // Over by one: at once, and in two pieces.
    let mut at_once = BodyCount::new();
    assert!(!at_once.take(&vec![b'x'; BODY_LIMIT + 1]));
    assert_eq!(at_once.bytes().len(), BODY_LIMIT + 1);

    let mut in_two = BodyCount::new();
    assert!(in_two.take(&vec![b'x'; BODY_LIMIT]));
    assert!(!in_two.take(b"y"));
    assert_eq!(in_two.bytes().len(), BODY_LIMIT + 1);
    assert_eq!(in_two.bytes().last(), Some(&b'y'));

    // A piece far over the limit is not kept whole.
    let mut large = BodyCount::new();
    assert!(!large.take(&vec![b'x'; 4 * BODY_LIMIT]));
    assert_eq!(large.bytes().len(), BODY_LIMIT + 1);
}

#[test]
fn after_enough_no_further_piece_is_taken() {
    let mut body = BodyCount::new();
    assert!(!body.take(&vec![b'x'; BODY_LIMIT + 1]));
    for piece in [&b"y"[..], b"", b"more of it"] {
        assert!(!body.take(piece));
        assert_eq!(body.bytes().len(), BODY_LIMIT + 1);
        assert_eq!(body.bytes().last(), Some(&b'x'));
    }
}
