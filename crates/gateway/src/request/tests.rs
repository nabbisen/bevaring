use http::Request;

use super::*;

fn parts(request: http::request::Builder) -> Parts {
    request.body(()).unwrap().into_parts().0
}

#[test]
fn the_head_of_a_request_is_read() {
    let parts = parts(
        Request::get("http://localhost:8787/t/acme/accounts?x=1&lang=ja&key=one&lang=en&key=two")
            .header(
                "cookie",
                "a=b; bevaring_locale=en; bevaring_dev_key_8787=held; c=d",
            )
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
    assert_eq!(request.session_key, Some(Secret::new("held")));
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
    assert_eq!(request.session_key, None);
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
fn what_a_request_presents_as_the_key_is_never_printed() {
    let parts = parts(
        Request::get("http://localhost:8787/auth/development?key=key-in-the-address")
            .header("cookie", "bevaring_dev_key_8787=key-in-the-cookie"),
    );
    let request = PageRequest::from_parts(&parts);
    assert_eq!(
        request.sign_in_key.as_ref().map(Secret::expose),
        Some("key-in-the-address")
    );
    assert_eq!(
        request.session_key.as_ref().map(Secret::expose),
        Some("key-in-the-cookie")
    );
    let printed = format!("{request:?}");
    assert!(
        printed.contains("sign_in_key: Some(Secret(..))"),
        "{printed}"
    );
    assert!(
        printed.contains("session_key: Some(Secret(..))"),
        "{printed}"
    );
    assert!(!printed.contains("key-in-the"), "{printed}");
}

#[test]
fn the_key_is_read_from_the_cookie_of_the_port_the_request_names() {
    // A browser sends the cookies of every local server to each of them.
    let cookies =
        "bevaring_dev_key=plain; bevaring_dev_key_8787=first; bevaring_dev_key_8788=second";
    for (uri, key) in [
        ("http://localhost:8787/", Some("first")),
        ("http://localhost:8788/", Some("second")),
        ("http://localhost/", Some("plain")),
        ("http://localhost:8789/", None),
    ] {
        let parts = parts(Request::get(uri).header("cookie", cookies));
        assert_eq!(
            PageRequest::from_parts(&parts).session_key,
            key.map(Secret::new),
            "{uri}"
        );
    }
    let by_header = parts(
        Request::get("/")
            .header("host", "localhost:8788")
            .header("cookie", cookies),
    );
    assert_eq!(
        PageRequest::from_parts(&by_header).session_key,
        Some(Secret::new("second"))
    );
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
        http::HeaderValue::from_bytes(b"other=\xff\xfe; bevaring_locale=ja; bevaring_dev_key=held")
            .unwrap(),
    );
    let request = PageRequest::from_parts(&parts);
    assert_eq!(request.locale_cookie, Some("ja"));
    assert_eq!(request.session_key, Some(Secret::new("held")));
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
