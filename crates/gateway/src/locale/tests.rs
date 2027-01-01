use http::Method;

use super::*;
use crate::request::StatedLength;

fn request<'a>(
    query: Option<&str>,
    cookie: Option<&'a str>,
    accept_language: Option<&'a str>,
) -> PageRequest<'a> {
    PageRequest {
        method: &Method::GET,
        host: None,
        port: None,
        path: "/",
        locale_query: query.map(str::to_owned),
        locale_cookie: cookie,
        accept_language,
        sign_in_key: None,
        session: None,
        cross_site: false,
        form_content: false,
        stated_length: StatedLength::Unsaid,
    }
}

#[test]
fn the_address_wins_then_the_cookie_then_the_browser_then_english() {
    let decide = |query, cookie, accept| decide(&request(query, cookie, accept)).locale;
    assert_eq!(decide(Some("ja"), Some("en"), Some("en")), Locale::Ja);
    assert_eq!(decide(None, Some("ja"), Some("en")), Locale::Ja);
    assert_eq!(decide(None, None, Some("ja,en;q=0.5")), Locale::Ja);
    assert_eq!(decide(None, None, None), Locale::En);
    assert_eq!(decide(Some("fr"), Some("de"), Some("es")), Locale::En);
}

#[test]
fn only_an_explicit_and_valid_choice_is_remembered() {
    assert!(decide(&request(Some("ja"), None, None)).remember);
    assert!(decide(&request(Some("en"), Some("ja"), None)).remember);
    assert!(!decide(&request(Some("fr"), None, None)).remember);
    assert!(!decide(&request(Some(""), None, None)).remember);
    assert!(!decide(&request(None, Some("ja"), None)).remember);
    assert!(!decide(&request(None, None, Some("ja"))).remember);
}

#[test]
fn the_cookie_holds_a_language_tag_and_is_restricted() {
    assert_eq!(
        cookie(Locale::Ja, true),
        "bevaring_locale=ja; Path=/; Max-Age=31536000; SameSite=Lax; HttpOnly; Secure"
    );
    assert_eq!(
        cookie(Locale::En, false),
        "bevaring_locale=en; Path=/; Max-Age=31536000; SameSite=Lax; HttpOnly"
    );
}
