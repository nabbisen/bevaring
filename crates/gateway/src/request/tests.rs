use http::Request;

use super::*;

/// A token as a cookie writes it: every byte is `byte`.
fn written(byte: u8) -> String {
    format!("{byte:02x}").repeat(SessionToken::BYTES)
}

fn token(byte: u8) -> SessionToken {
    SessionToken::from_bytes([byte; SessionToken::BYTES])
}

fn parts(request: http::request::Builder) -> Parts {
    request.body(()).unwrap().into_parts().0
}

#[test]
fn the_head_of_a_request_is_read() {
    let cookies = format!(
        "a=b; bevaring_locale=en; bevaring_session_8787={}; c=d",
        written(0x0a)
    );
    let parts = parts(
        Request::get("http://localhost:8787/t/acme/accounts?x=1&lang=ja&key=one&lang=en&key=two")
            .header("cookie", cookies)
            .header("accept-language", "ja,en;q=0.5"),
    );
    let request = PageRequest::from_parts(&parts);
    assert_eq!(request.method, Method::GET);
    assert_eq!(request.host, Some("localhost"));
    assert_eq!(request.port, Some(8787));
    assert_eq!(request.path, "/t/acme/accounts");
    // The first value of a repeated parameter counts.
    assert_eq!(request.locale_query.as_deref(), Some("ja"));
    assert_eq!(request.locale_cookie, Some("en"));
    assert_eq!(request.accept_language, Some("ja,en;q=0.5"));
    assert_eq!(request.sign_in_key, Some(Secret::new("one".to_owned())));
    assert_eq!(request.session, Some(token(0x0a)));
    assert!(!request.cross_site);
    assert!(!request.form_content);
    assert_eq!(request.stated_length, StatedLength::Unsaid);
}

#[test]
fn a_request_without_these_parts_has_none() {
    let parts = parts(Request::post("/"));
    let request = PageRequest::from_parts(&parts);
    assert_eq!(request.method, Method::POST);
    assert_eq!(request.host, None);
    assert_eq!(request.port, None);
    assert_eq!(request.path, "/");
    assert_eq!(request.locale_query, None);
    assert_eq!(request.locale_cookie, None);
    assert_eq!(request.accept_language, None);
    assert_eq!(request.sign_in_key, None);
    assert_eq!(request.session, None);
    assert!(!request.cross_site);
    assert!(!request.form_content);
    assert_eq!(request.stated_length, StatedLength::Unsaid);
}

/// The head of a `POST` with these header fields.
fn head_of_post(fields: &[(&str, &[u8])]) -> Parts {
    let mut parts = parts(Request::post("/"));
    for (name, value) in fields {
        parts.headers.append(
            http::HeaderName::from_bytes(name.as_bytes()).unwrap(),
            http::HeaderValue::from_bytes(value).unwrap(),
        );
    }
    parts
}

#[test]
fn a_request_is_from_another_origin_unless_it_says_nothing_or_same_origin() {
    for (values, cross_site) in [
        (&[][..], false),
        (&["same-origin"], false),
        (&["same-site"], true),
        (&["cross-site"], true),
        (&["none"], true),
        (&[""], true),
        (&["Same-Origin"], true),
        (&["same-origin, same-origin"], true),
        (&["same-originx"], true),
        (&["same-origin", "same-origin"], true),
        (&["same-origin", "cross-site"], true),
    ] {
        let fields: Vec<(&str, &[u8])> = values
            .iter()
            .map(|value| ("sec-fetch-site", value.as_bytes()))
            .collect();
        let parts = head_of_post(&fields);
        assert_eq!(
            PageRequest::from_parts(&parts).cross_site,
            cross_site,
            "{values:?}"
        );
    }
    let parts = head_of_post(&[("sec-fetch-site", b"\xff")]);
    assert!(PageRequest::from_parts(&parts).cross_site);
}

#[test]
fn the_body_of_a_form_is_named_by_one_content_type() {
    for (values, form) in [
        (&["application/x-www-form-urlencoded"][..], true),
        (&["APPLICATION/X-WWW-Form-Urlencoded"], true),
        (&["application/x-www-form-urlencoded;charset=UTF-8"], true),
        (&["application/x-www-form-urlencoded ; charset=utf-8"], true),
        (&["application/x-www-form-urlencoded;"], true),
        (&["application/x-www-form-urlencoded; boundary=a;b"], true),
        (&[][..], false),
        (&[""], false),
        (&["text/plain"], false),
        (&["multipart/form-data"], false),
        (&["application/json"], false),
        (&["application/x-www-form-urlencodedx"], false),
        (&["xapplication/x-www-form-urlencoded"], false),
        (&["application/x-www-form-urlencoded, text/plain"], false),
        (&["text/plain; application/x-www-form-urlencoded"], false),
        (&["application/x-www-form-urlencoded\t;a=b"], false),
        (
            &[
                "application/x-www-form-urlencoded",
                "application/x-www-form-urlencoded",
            ],
            false,
        ),
    ] {
        let fields: Vec<(&str, &[u8])> = values
            .iter()
            .map(|value| ("content-type", value.as_bytes()))
            .collect();
        let parts = head_of_post(&fields);
        assert_eq!(
            PageRequest::from_parts(&parts).form_content,
            form,
            "{values:?}"
        );
    }
}

#[test]
fn a_stated_length_is_digits_and_zeros_in_front_count_for_nothing() {
    use StatedLength::{NotANumber, Number, Unsaid};
    for (values, length) in [
        (&[][..], Unsaid),
        (&["0"], Number(0)),
        (&["16384"], Number(16_384)),
        (&["16385"], Number(16_385)),
        (&["000016384"], Number(16_384)),
        (&["99999999999999999999999999"], Number(u64::MAX)),
        (&["18446744073709551615"], Number(u64::MAX)),
        (&[""], NotANumber),
        (&["x"], NotANumber),
        (&["1x"], NotANumber),
        (&["-1"], NotANumber),
        (&["+1"], NotANumber),
        (&["1.0"], NotANumber),
        (&["0x10"], NotANumber),
        (&["1 2"], NotANumber),
        (&["5, 5"], NotANumber),
        (&["5", "5"], NotANumber),
    ] {
        let fields: Vec<(&str, &[u8])> = values
            .iter()
            .map(|value| ("content-length", value.as_bytes()))
            .collect();
        let parts = head_of_post(&fields);
        assert_eq!(
            PageRequest::from_parts(&parts).stated_length,
            length,
            "{values:?}"
        );
    }
}

#[test]
fn the_host_comes_from_the_address_and_then_from_the_header() {
    let from_header = parts(Request::get("/").header("host", "127.0.0.1:8787"));
    let request = PageRequest::from_parts(&from_header);
    assert_eq!(
        (request.host, request.port),
        (Some("127.0.0.1"), Some(8787))
    );

    // The address counts as a whole: its host is never paired with the
    // port of the header.
    let both = parts(Request::get("http://bevaring.example/").header("host", "localhost:8787"));
    let request = PageRequest::from_parts(&both);
    assert_eq!(
        (request.host, request.port),
        (Some("bevaring.example"), None)
    );
}

#[test]
fn what_a_request_presents_as_the_key_or_as_a_token_is_never_printed() {
    let parts = parts(
        Request::get("http://localhost:8787/auth/development?key=key-in-the-address")
            .header("cookie", format!("bevaring_session_8787={}", written(0xab))),
    );
    let request = PageRequest::from_parts(&parts);
    assert_eq!(
        request.sign_in_key.as_ref().map(Secret::expose),
        Some("key-in-the-address")
    );
    assert_eq!(request.session, Some(token(0xab)));
    let printed = format!("{request:?}");
    assert!(
        printed.contains("sign_in_key: Some(Secret(..))"),
        "{printed}"
    );
    assert!(
        printed.contains("session: Some(SessionToken(..))"),
        "{printed}"
    );
    assert!(!printed.contains("key-in-the"), "{printed}");
    // Neither as the cookie writes it nor as bytes.
    assert!(!printed.contains("abab"), "{printed}");
    assert!(!printed.contains("171, 171"), "{printed}");
}

#[test]
fn the_token_is_read_from_the_cookie_of_the_port_the_request_names() {
    // A browser sends the cookies of every local server to each of them.
    let cookies = format!(
        "bevaring_session={}; bevaring_session_8787={}; bevaring_session_8788={}",
        written(1),
        written(2),
        written(3)
    );
    for (uri, held) in [
        ("http://localhost:8787/", Some(2)),
        ("http://localhost:8788/", Some(3)),
        ("http://localhost/", Some(1)),
        ("http://localhost:8789/", None),
    ] {
        let parts = parts(Request::get(uri).header("cookie", cookies.as_str()));
        assert_eq!(
            PageRequest::from_parts(&parts).session,
            held.map(token),
            "{uri}"
        );
    }
    let by_header = parts(
        Request::get("/")
            .header("host", "localhost:8788")
            .header("cookie", cookies.as_str()),
    );
    assert_eq!(PageRequest::from_parts(&by_header).session, Some(token(3)));
}

#[test]
fn a_cookie_that_holds_no_token_is_nobodys_whatever_comes_after_it() {
    let parts = parts(Request::get("http://localhost:8787/").header(
        "cookie",
        format!(
            "bevaring_session_8787=held; bevaring_session_8787={}",
            written(1)
        ),
    ));
    assert_eq!(PageRequest::from_parts(&parts).session, None);
}

#[test]
fn a_port_is_not_part_of_the_host() {
    for (value, host, port) in [
        ("localhost", "localhost", None),
        ("localhost:8787", "localhost", Some(8787)),
        // A colon without a number names no port.
        ("localhost:", "localhost", None),
        ("localhost:0", "localhost", Some(0)),
        ("localhost:65535", "localhost", Some(65535)),
        ("localhost:08787", "localhost", Some(8787)),
        ("127.0.0.1:8787", "127.0.0.1", Some(8787)),
        ("[::1]:8787", "[::1]", Some(8787)),
        ("[::1]", "[::1]", None),
    ] {
        assert_eq!(authority_of(value), Some((host, port)), "{value:?}");
    }
}

#[test]
fn a_host_header_that_is_no_host_with_a_port_names_no_host() {
    for value in [
        "",
        ":8787",
        "localhost:port",
        "localhost:87a7",
        "localhost:-1",
        "localhost:+1",
        "localhost: 1",
        "localhost:65536",
        "localhost:99999999999999999999",
        "[::1",
        "[::1]8787",
        "[::1]:port",
        "[::1]x:8787",
    ] {
        assert_eq!(authority_of(value), None, "{value:?}");
    }
    let odd = parts(Request::get("/").header("host", "localhost:evil"));
    let request = PageRequest::from_parts(&odd);
    assert_eq!((request.host, request.port), (None, None));
}

#[test]
fn the_cookie_is_found_among_others_and_across_header_fields() {
    assert_eq!(
        cookie_value(b"bevaring_locale=ja", LOCALE_COOKIE),
        Some("ja")
    );
    assert_eq!(
        cookie_value(b"a=1;bevaring_locale=ja;b=2", LOCALE_COOKIE),
        Some("ja")
    );
    assert_eq!(
        cookie_value(b"a=1;  bevaring_locale=ja", LOCALE_COOKIE),
        Some("ja")
    );
    // A value may itself contain the sign that ends the name.
    assert_eq!(cookie_value(b"a=b=c; d=e", "a"), Some("b=c"));
    assert_eq!(cookie_value(b"xbevaring_locale=ja", LOCALE_COOKIE), None);
    assert_eq!(cookie_value(b"bevaring_locale", LOCALE_COOKIE), None);
    assert_eq!(cookie_value(b"", LOCALE_COOKIE), None);

    let parts = parts(
        Request::get("/")
            .header("cookie", "a=1")
            .header("cookie", "bevaring_locale=ja"),
    );
    assert_eq!(PageRequest::from_parts(&parts).locale_cookie, Some("ja"));
}

#[test]
fn fields_joined_by_a_comma_are_no_list_of_cookies_and_the_first_of_a_name_counts() {
    // The runtime joins two `Cookie` fields with a comma. What follows the
    // comma is then part of the value before it, and no cookie of its own.
    assert_eq!(
        cookie_value(b"a=1, bevaring_locale=ja", LOCALE_COOKIE),
        None
    );
    assert_eq!(
        cookie_value(b"bevaring_locale=ja, a=1", LOCALE_COOKIE),
        Some("ja, a=1")
    );
    // Of two cookies of one name, the first counts.
    assert_eq!(
        cookie_value(b"bevaring_locale=ja; bevaring_locale=en", LOCALE_COOKIE),
        Some("ja")
    );
}

#[test]
fn a_name_before_the_host_is_not_the_host() {
    for uri in [
        "http://localhost@bevaring.example:8787/",
        "http://localhost:8787@bevaring.example/",
        "http://127.0.0.1@bevaring.example/",
    ] {
        let parts = parts(Request::get(uri));
        assert_eq!(
            PageRequest::from_parts(&parts).host,
            Some("bevaring.example"),
            "{uri}"
        );
    }
}

#[test]
fn a_cookie_is_found_next_to_one_that_is_not_text() {
    // Cookies of other applications on the same host arrive in the same
    // header. One of them holding bytes that are no text must not cost
    // this application its own.
    let mut parts = parts(Request::get("/"));
    parts.headers.insert(
        COOKIE,
        http::HeaderValue::from_bytes(
            &[
                b"other=\xff\xfe; bevaring_locale=ja; bevaring_session=".as_slice(),
                written(1).as_bytes(),
            ]
            .concat(),
        )
        .unwrap(),
    );
    let request = PageRequest::from_parts(&parts);
    assert_eq!(request.locale_cookie, Some("ja"));
    assert_eq!(request.session, Some(token(1)));
    // A value that is itself no text is no value.
    assert_eq!(cookie_value(b"bevaring_locale=\xff", LOCALE_COOKIE), None);
}

#[test]
fn a_header_that_is_not_text_is_ignored() {
    let mut parts = parts(Request::get("/"));
    parts.headers.insert(
        ACCEPT_LANGUAGE,
        http::HeaderValue::from_bytes(b"\xff\xfe").unwrap(),
    );
    assert_eq!(PageRequest::from_parts(&parts).accept_language, None);
}
