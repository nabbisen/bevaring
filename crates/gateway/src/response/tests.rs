use bevaring_i18n::Locale;

use super::*;

fn reply(status: StatusCode, locale: Locale, remember: bool) -> Reply {
    Reply {
        status,
        body: "<!DOCTYPE html><html></html>".to_owned(),
        locale: LocaleDecision { locale, remember },
        head_only: false,
        location: None,
        allow: None,
        sign_in_cookie: None,
    }
}

fn header<'a>(response: &'a Response<String>, name: &str) -> Option<&'a str> {
    response
        .headers()
        .get(name)
        .map(|value| value.to_str().unwrap())
}

#[test]
fn every_response_carries_the_security_headers() {
    for environment in [
        None,
        Some(Environment::Local),
        Some(Environment::Staging),
        Some(Environment::Production),
    ] {
        for status in [
            StatusCode::OK,
            StatusCode::NOT_FOUND,
            StatusCode::INTERNAL_SERVER_ERROR,
        ] {
            let response = build(reply(status, Locale::En, false), environment);
            assert_eq!(response.status(), status);
            assert_eq!(
                header(&response, "content-type"),
                Some("text/html; charset=utf-8")
            );
            assert_eq!(header(&response, "cache-control"), Some("no-store"));
            assert_eq!(
                header(&response, "content-security-policy"),
                Some(CONTENT_SECURITY_POLICY)
            );
            assert_eq!(header(&response, "x-content-type-options"), Some("nosniff"));
            assert_eq!(header(&response, "x-frame-options"), Some("DENY"));
            assert_eq!(header(&response, "referrer-policy"), Some("no-referrer"));
            assert_eq!(
                header(&response, "cross-origin-opener-policy"),
                Some("same-origin")
            );
            assert_eq!(
                header(&response, "cross-origin-resource-policy"),
                Some("same-origin")
            );
            assert_eq!(header(&response, "x-robots-tag"), Some("noindex, nofollow"));
            assert_eq!(header(&response, "vary"), Some("Accept-Language, Cookie"));
            assert!(
                header(&response, "permissions-policy")
                    .unwrap()
                    .contains("camera=()")
            );
            assert_eq!(header(&response, "content-language"), Some("en"));
            assert_eq!(header(&response, "set-cookie"), None);
            assert_eq!(header(&response, "allow"), None);
            assert_eq!(header(&response, "location"), None);
        }
    }
}

#[test]
fn a_redirect_names_its_address_and_sign_in_sets_its_cookie() {
    let cookie =
        "bevaring_session=0123456789abcdef0123456789abcdef; Path=/; HttpOnly; SameSite=Lax";
    let mut signed_in = reply(StatusCode::SEE_OTHER, Locale::Ja, true);
    signed_in.location = Some("/".to_owned());
    signed_in.sign_in_cookie = Some(Secret::new(cookie.to_owned()));
    // What a response is built from holds a token, and does not print it.
    assert!(!format!("{signed_in:?}").contains("0123456789abcdef"));
    let response = build(signed_in, Some(Environment::Local));
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(header(&response, "location"), Some("/"));
    // Each cookie is set in a header field of its own.
    let cookies: Vec<_> = response.headers().get_all("set-cookie").iter().collect();
    assert_eq!(cookies.len(), 2);
    assert_eq!(
        cookies[0],
        "bevaring_locale=ja; Path=/; Max-Age=31536000; SameSite=Lax; HttpOnly"
    );
    assert_eq!(cookies[1], cookie);
    // The cookie of sign-in holds a token, and a dump of the headers does
    // not show it. The language is no secret.
    assert!(cookies[1].is_sensitive());
    assert!(!cookies[0].is_sensitive());
    assert!(!format!("{:?}", response.headers()).contains("0123456789abcdef"));
    // A redirect carries the same headers as every other response.
    assert_eq!(
        header(&response, "content-security-policy"),
        Some(CONTENT_SECURITY_POLICY)
    );
    assert_eq!(header(&response, "cache-control"), Some("no-store"));
    assert!(!response.body().is_empty());
}

#[test]
fn the_policy_allows_no_script_and_nothing_from_elsewhere() {
    let policy = CONTENT_SECURITY_POLICY;
    assert!(policy.starts_with("default-src 'none';"));
    assert!(!policy.contains("script-src"));
    assert!(!policy.contains("unsafe"));
    assert!(!policy.contains('*') && !policy.contains("http") && !policy.contains("data:"));
    assert!(policy.contains("frame-ancestors 'none'") && policy.contains("base-uri 'none'"));
    assert!(!policy.contains("  "));
}

#[test]
fn transport_security_is_announced_everywhere_but_locally() {
    let local = build(
        reply(StatusCode::OK, Locale::En, false),
        Some(Environment::Local),
    );
    assert_eq!(header(&local, "strict-transport-security"), None);
    for environment in [
        None,
        Some(Environment::Staging),
        Some(Environment::Production),
    ] {
        let response = build(reply(StatusCode::OK, Locale::En, false), environment);
        assert_eq!(
            header(&response, "strict-transport-security"),
            Some("max-age=31536000")
        );
    }
}

#[test]
fn a_chosen_language_is_remembered_in_a_restricted_cookie() {
    let local = build(
        reply(StatusCode::OK, Locale::Ja, true),
        Some(Environment::Local),
    );
    assert_eq!(header(&local, "content-language"), Some("ja"));
    assert_eq!(
        header(&local, "set-cookie"),
        Some("bevaring_locale=ja; Path=/; Max-Age=31536000; SameSite=Lax; HttpOnly")
    );
    for locale in Locale::ALL {
        let hosted = build(
            reply(StatusCode::OK, locale, true),
            Some(Environment::Production),
        );
        let cookie = header(&hosted, "set-cookie").unwrap();
        assert!(
            cookie.starts_with(&format!("bevaring_locale={};", locale.tag())),
            "{cookie}"
        );
        assert!(cookie.ends_with("; HttpOnly; Secure"), "{cookie}");
    }
}

#[test]
fn a_refused_method_is_told_which_methods_are_accepted() {
    for allowed in [SERVER_METHODS, PAGE_METHODS] {
        let mut refused = reply(StatusCode::METHOD_NOT_ALLOWED, Locale::En, false);
        refused.allow = Some(allowed);
        let response = build(refused, Some(Environment::Local));
        assert_eq!(header(&response, "allow"), Some(allowed));
    }
    assert_eq!(
        (SERVER_METHODS, PAGE_METHODS),
        ("GET, HEAD, POST", "GET, HEAD")
    );
    let response = build(
        reply(StatusCode::OK, Locale::En, false),
        Some(Environment::Local),
    );
    assert_eq!(header(&response, "allow"), None);
}

#[test]
fn a_head_request_gets_the_headers_without_the_body() {
    let mut head = reply(StatusCode::OK, Locale::En, false);
    head.head_only = true;
    let head = build(head, Some(Environment::Local));
    let get = build(
        reply(StatusCode::OK, Locale::En, false),
        Some(Environment::Local),
    );
    assert!(head.body().is_empty());
    assert!(!get.body().is_empty());
    assert_eq!(head.headers(), get.headers());
    assert_eq!(head.status(), get.status());
}
