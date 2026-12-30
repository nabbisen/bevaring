use bevaring_backend::testing::{MemoryStore, block_on};
use bevaring_core::access::{AccountScope, Membership, Principal, Role, TenantRef};
use bevaring_core::account::Account;
use bevaring_core::evidence::{
    Priority, Source, SourceKind, SupportTicket, Touchpoint, TouchpointKind,
};
use bevaring_core::id::{AccountId, SourceId, TenantId, TicketId, TouchpointId, UserId};
use bevaring_core::time::days;
use bevaring_core::uuid::Uuid;
use http::Request;
use http::request::Parts;
use scraper::{Html, Selector};

use super::*;
use crate::config::Setting;

const MANAGER: u128 = 0x1;
const CSM: u128 = 0x2;
const ADMIN: u128 = 0x3;
const OUTSIDER: u128 = 0x4;

const KITA: u128 = 0xa1;
const AOZORA: u128 = 0xa2;
const HINODE: u128 = 0xb1;

fn id(n: u128) -> String {
    Uuid::from_u128(n).to_string()
}

fn now() -> Timestamp {
    Timestamp::parse_rfc3339("2026-12-29T12:00:00Z").unwrap()
}

fn tenant(n: u128, slug: &str, name: &str) -> TenantRef {
    TenantRef {
        id: TenantId::from_uuid(Uuid::from_u128(n)),
        slug: slug.parse().unwrap(),
        display_name: name.to_owned(),
    }
}

fn alpha() -> TenantRef {
    tenant(0xa000, "alpha", "Alpha Cloud")
}

fn beta() -> TenantRef {
    tenant(0xb000, "beta", "Beta Systems")
}

fn principal(
    user: u128,
    name: &str,
    memberships: Vec<(TenantRef, Role, AccountScope)>,
) -> Principal {
    Principal::from_directory(
        UserId::from_uuid(Uuid::from_u128(user)),
        name.to_owned(),
        memberships
            .into_iter()
            .map(|(tenant, role, account_scope)| Membership {
                tenant,
                role,
                account_scope,
            })
            .collect(),
    )
}

fn account(n: u128, name: &str, owner: Option<u128>) -> Account {
    Account {
        id: AccountId::from_uuid(Uuid::from_u128(n)),
        name: name.to_owned(),
        owner: owner.map(|user| UserId::from_uuid(Uuid::from_u128(user))),
    }
}

fn ticket(n: u128, linked: u128, subject: &str, opened_days_ago: u32) -> SupportTicket {
    SupportTicket {
        id: TicketId::from_uuid(Uuid::from_u128(n)),
        account: Some(AccountId::from_uuid(Uuid::from_u128(linked))),
        source: SourceId::from_uuid(Uuid::from_u128(0x50)),
        external_ref: format!("T-{n}"),
        subject: subject.to_owned(),
        priority: Priority::High,
        opened_at: now().minus(days(opened_days_ago)),
        resolved_at: None,
        received_at: now().minus(days(opened_days_ago)),
    }
}

fn source(name: &str) -> Source {
    Source {
        id: SourceId::from_uuid(Uuid::from_u128(0x50)),
        kind: SourceKind::Demonstration,
        display_name: name.to_owned(),
        last_received_at: Some(now().minus(days(1))),
    }
}

/// Two tenants. The manager and the customer success manager belong to
/// alpha, the administrator too; the outsider belongs to beta only.
fn store() -> MemoryStore {
    let mut store = MemoryStore::new();
    store.add_principal(principal(
        MANAGER,
        "Mika Manager",
        vec![(alpha(), Role::CsManager, AccountScope::All)],
    ));
    store.add_principal(principal(
        CSM,
        "Chika Csm",
        vec![(alpha(), Role::Csm, AccountScope::Assigned)],
    ));
    store.add_principal(principal(
        ADMIN,
        "Aki Admin",
        vec![(alpha(), Role::TenantAdmin, AccountScope::All)],
    ));
    store.add_principal(principal(
        OUTSIDER,
        "Oto Outsider",
        vec![(beta(), Role::CsManager, AccountScope::All)],
    ));

    let data = store.tenant_mut(alpha().id);
    data.accounts = vec![
        account(KITA, "Kita Robotics", Some(CSM)),
        account(AOZORA, "Aozora Logistics", None),
    ];
    data.sources = vec![source("Alpha support desk")];
    data.tickets = vec![
        ticket(1, KITA, "Login fails", 10),
        ticket(2, KITA, "Export is slow", 6),
        ticket(3, KITA, "Sync stopped", 2),
    ];
    data.touchpoints = vec![Touchpoint {
        id: TouchpointId::from_uuid(Uuid::from_u128(0x70)),
        account: Some(AccountId::from_uuid(Uuid::from_u128(KITA))),
        source: SourceId::from_uuid(Uuid::from_u128(0x50)),
        kind: TouchpointKind::Meeting,
        occurred_at: now().minus(days(2)),
        received_at: now().minus(days(2)),
        summary: "Escalation call".to_owned(),
        ticket: None,
    }];

    let data = store.tenant_mut(beta().id);
    data.accounts = vec![account(HINODE, "Hinode Foods", None)];
    data.sources = vec![source("Beta support desk")];
    data.tickets = vec![ticket(1, HINODE, "Beta secret subject", 3)];
    store
}

/// The key of development sign-in in these tests.
const KEY: &str = "key-of-these-tests-0123456789-abcdefghij";

fn text(value: &str) -> Setting {
    Setting::Text(value.to_owned())
}

/// The local environment, with development sign-in as the given user.
fn config(user: u128) -> Config {
    Config::from_settings(&text("local"), &text(&id(user)), &text(KEY)).unwrap()
}

/// An environment in which development sign-in is not configured.
fn config_without_sign_in(environment: &str) -> Config {
    Config::from_settings(&text(environment), &Setting::Unset, &Setting::Unset).unwrap()
}

/// A request from a browser that holds the cookie of development sign-in
/// for the server these tests address, on port 8787.
fn signed_in(request: http::request::Builder) -> http::request::Builder {
    request.header("cookie", format!("bevaring_dev_key_8787={KEY}"))
}

/// A request that holds the key in the cookie of port 8787 and in the
/// cookie of a server without a port: whatever refuses it, it is not a
/// missing cookie.
fn holding_the_key(request: http::request::Builder) -> http::request::Builder {
    request.header(
        "cookie",
        format!("bevaring_dev_key={KEY}; bevaring_dev_key_8787={KEY}"),
    )
}

/// A request that could not be read, of which only the method is known.
fn unreadable(method: &str) -> UnreadableRequest<'_> {
    UnreadableRequest { method }
}

fn parts(request: http::request::Builder) -> Parts {
    request.body(()).unwrap().into_parts().0
}

/// Serves a request built from `request` as the given user.
fn serve_with(store: &MemoryStore, config: &Config, request: http::request::Builder) -> Handled {
    let parts = parts(request);
    block_on(handle(
        config,
        store,
        &PageRequest::from_parts(&parts),
        now(),
        "ref-1",
    ))
}

/// Serves `GET path` on the loopback host as the given user, signed in.
fn get(user: u128, path: &str) -> Handled {
    serve_with(
        &store(),
        &config(user),
        signed_in(Request::get(format!("http://localhost:8787{path}"))),
    )
}

fn header<'a>(handled: &'a Handled, name: &str) -> Option<&'a str> {
    handled
        .response
        .headers()
        .get(name)
        .map(|value| value.to_str().unwrap())
}

fn headers<'a>(handled: &'a Handled, name: &str) -> Vec<&'a str> {
    handled
        .response
        .headers()
        .get_all(name)
        .iter()
        .map(|value| value.to_str().unwrap())
        .collect()
}

fn texts(handled: &Handled, selector: &str) -> Vec<String> {
    let html = Html::parse_document(handled.response.body());
    let selector = Selector::parse(selector).unwrap();
    html.select(&selector)
        .map(|element| {
            element
                .text()
                .collect::<Vec<_>>()
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

fn account_path(tenant: &str, account: u128) -> String {
    format!("/t/{tenant}/accounts/{}", id(account))
}

#[test]
fn the_start_page_lists_the_organizations_of_the_person() {
    let handled = get(MANAGER, "/");
    assert_eq!(handled.response.status(), StatusCode::OK);
    assert_eq!(texts(&handled, "h1"), ["Your organizations"]);
    assert_eq!(texts(&handled, "main .organizations a"), ["Alpha Cloud"]);
    assert_eq!(
        texts(&handled, "header .who"),
        ["Signed in as Mika Manager"]
    );
    assert_eq!(handled.record.route, "/");
    assert_eq!(handled.record.outcome, "ok");
    assert_eq!(handled.record.status, 200);
}

#[test]
fn the_account_list_shows_the_accounts_of_the_tenant_with_their_signals() {
    let handled = get(MANAGER, "/t/alpha/accounts");
    assert_eq!(handled.response.status(), StatusCode::OK);
    assert_eq!(texts(&handled, "h1"), ["Accounts"]);
    assert_eq!(texts(&handled, "header .tenant strong"), ["Alpha Cloud"]);
    assert_eq!(
        texts(&handled, "main tbody th"),
        ["Aozora Logistics", "Kita Robotics"]
    );
    assert_eq!(
        texts(&handled, "main tbody td .status"),
        ["\u{25cb} No signal", "\u{25b2} Signal raised"]
    );
    // The tenant holds demonstration data, and the page says so.
    assert_eq!(texts(&handled, ".demonstration").len(), 1);
    assert_eq!(handled.record.route, "/t/{tenant}/accounts");
}

#[test]
fn the_account_page_explains_the_signal_and_shows_the_timeline() {
    let handled = get(MANAGER, &account_path("alpha", KITA));
    assert_eq!(handled.response.status(), StatusCode::OK);
    assert_eq!(texts(&handled, "h1"), ["Kita Robotics"]);
    assert_eq!(
        texts(&handled, "main .signal .summary"),
        [
            "Open high-priority tickets rose from 0 to 3 in the 14 days up to 28 Dec 2026, 12:00 UTC."
        ]
    );
    assert_eq!(texts(&handled, "main .signal tbody tr").len(), 3);
    assert_eq!(
        texts(&handled, "main .timeline .touchpoint-summary"),
        ["Escalation call"]
    );
    assert_eq!(handled.record.route, "/t/{tenant}/accounts/{account}");
}

#[test]
fn an_address_that_is_no_page_is_not_found() {
    for path in [
        "/nothing",
        "/t/alpha",
        "/t/alpha/accounts/",
        "/t/alpha/accounts/1",
        "/assets/x",
    ] {
        let handled = get(MANAGER, path);
        assert_eq!(handled.response.status(), StatusCode::NOT_FOUND, "{path}");
        assert_eq!(texts(&handled, "h1"), ["Not found"], "{path}");
        assert_eq!(handled.record.route, "unmatched");
        assert_eq!(handled.record.outcome, "not_found");
        // The page is at no address of its own: nothing in the navigation
        // is marked as the current page, and the address the request named
        // is repeated nowhere.
        assert!(texts(&handled, "header .main-navigation a[aria-current]").is_empty());
        assert!(!handled.response.body().contains(path), "{path}");
    }
}

#[test]
fn another_tenant_and_a_tenant_that_does_not_exist_get_the_same_answer() {
    // The manager is a member of alpha only. Beta exists; gamma does not.
    //
    // The two answers differ in one thing only, and it tells nothing: the
    // links that switch the language repeat the address the request named.
    let without_address = |handled: &Handled, slug: &str| {
        handled
            .response
            .body()
            .replace(&format!("/t/{slug}/"), "/t/TENANT/")
    };
    let existing = get(MANAGER, "/t/beta/accounts");
    let missing = get(MANAGER, "/t/gamma/accounts");
    assert_eq!(existing.response.status(), StatusCode::NOT_FOUND);
    assert_eq!(existing.response.status(), missing.response.status());
    assert_eq!(existing.response.headers(), missing.response.headers());
    assert_eq!(
        without_address(&existing, "beta"),
        without_address(&missing, "gamma")
    );
    assert_eq!(existing.record, missing.record);
    assert!(!existing.response.body().contains("Beta"));
    assert!(!without_address(&existing, "beta").contains("beta"));
    // The page shows no organization and marks no page as the current one.
    assert!(texts(&existing, "header .tenant").is_empty());
    assert!(texts(&existing, "header .main-navigation a[aria-current]").is_empty());
    assert_eq!(texts(&existing, "header .main-navigation a").len(), 1);

    let existing = get(MANAGER, &account_path("beta", HINODE));
    let missing = get(MANAGER, &account_path("gamma", HINODE));
    assert_eq!(existing.response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        without_address(&existing, "beta"),
        without_address(&missing, "gamma")
    );
    assert_eq!(existing.response.headers(), missing.response.headers());
    assert_eq!(existing.record, missing.record);
    assert!(!existing.response.body().contains("Hinode"));
    assert!(!existing.response.body().contains("Beta secret subject"));
}

#[test]
fn a_refused_page_keeps_its_address_in_the_language_links() {
    // Switching the language never changes the page, also when the page
    // is refused.
    let languages = |handled: &Handled| {
        let html = Html::parse_document(handled.response.body());
        let selector = Selector::parse("header .languages a").unwrap();
        html.select(&selector)
            .map(|link| link.value().attr("href").unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        languages(&get(MANAGER, "/t/beta/accounts")),
        ["/t/beta/accounts?lang=en", "/t/beta/accounts?lang=ja"]
    );
    assert_eq!(
        languages(&get(ADMIN, "/t/alpha/accounts")),
        ["/t/alpha/accounts?lang=en", "/t/alpha/accounts?lang=ja"]
    );
    // An address that is no page has none to keep.
    assert_eq!(
        languages(&get(MANAGER, "/nothing")),
        ["/?lang=en", "/?lang=ja"]
    );
}

#[test]
fn an_account_of_another_tenant_is_not_found_under_the_own_tenant() {
    let foreign = get(MANAGER, &account_path("alpha", HINODE));
    let missing = get(MANAGER, &account_path("alpha", 0xdead));
    assert_eq!(foreign.response.status(), StatusCode::NOT_FOUND);
    assert!(!foreign.response.body().contains("Hinode"));
    // The two pages differ only in the address of their language links.
    let normalize =
        |handled: &Handled, account: u128| handled.response.body().replace(&id(account), "ACCOUNT");
    assert_eq!(normalize(&foreign, HINODE), normalize(&missing, 0xdead));

    // The outsider, a member of beta, cannot open alpha at all.
    assert_eq!(
        get(OUTSIDER, "/t/alpha/accounts").response.status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(OUTSIDER, &account_path("alpha", KITA))
            .response
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(OUTSIDER, "/t/beta/accounts").response.status(),
        StatusCode::OK
    );
}

#[test]
fn an_assigned_scope_hides_the_accounts_of_others() {
    let list = get(CSM, "/t/alpha/accounts");
    assert_eq!(texts(&list, "main tbody th"), ["Kita Robotics"]);
    assert_eq!(
        get(CSM, &account_path("alpha", KITA)).response.status(),
        StatusCode::OK
    );

    let outside = get(CSM, &account_path("alpha", AOZORA));
    let missing = get(CSM, &account_path("alpha", 0xdead));
    assert_eq!(outside.response.status(), StatusCode::NOT_FOUND);
    assert!(!outside.response.body().contains("Aozora"));
    assert_eq!(
        outside.response.body().replace(&id(AOZORA), "ACCOUNT"),
        missing.response.body().replace(&id(0xdead), "ACCOUNT")
    );
}

#[test]
fn a_role_without_the_permission_is_told_which_one_is_missing() {
    for path in ["/t/alpha/accounts".to_owned(), account_path("alpha", KITA)] {
        let handled = get(ADMIN, &path);
        assert_eq!(handled.response.status(), StatusCode::FORBIDDEN, "{path}");
        assert_eq!(texts(&handled, "h1"), ["Access denied"]);
        assert_eq!(
            texts(&handled, "main p")[0],
            "Your role in this organization does not include this permission: view accounts."
        );
        assert!(!handled.response.body().contains("Kita"));
        assert_eq!(handled.record.outcome, "forbidden");
    }
    // The administrator still sees the organization on the start page.
    let home = get(ADMIN, "/");
    assert_eq!(home.response.status(), StatusCode::OK);
    assert!(texts(&home, "main").join(" ").contains("Alpha Cloud"));
    assert!(texts(&home, "main .organizations a").is_empty());
}

/// Asserts that a request was refused because nobody is signed in, and
/// returns the page it got.
fn assert_not_signed_in(handled: &Handled, case: &str) -> String {
    assert_eq!(handled.response.status(), StatusCode::FORBIDDEN, "{case}");
    assert_eq!(texts(handled, "h1"), ["Sign-in required"], "{case}");
    assert!(texts(handled, "header .who").is_empty(), "{case}");
    assert!(!handled.response.body().contains("Alpha"), "{case}");
    assert!(!handled.response.body().contains(KEY), "{case}");
    assert_eq!(header(handled, "set-cookie"), None, "{case}");
    assert_eq!(header(handled, "location"), None, "{case}");
    assert_eq!(handled.record.outcome, "unauthenticated", "{case}");
    assert_eq!(handled.record.route, "unmatched", "{case}");
    assert!(!handled.record.to_string().contains(KEY), "{case}");
    handled.response.body().clone()
}

#[test]
fn without_the_key_nothing_is_served_and_nothing_is_revealed() {
    let store = store();
    let config = config(MANAGER);
    let wrong_key = format!("bevaring_dev_key_8787={}x", &KEY[1..]);
    // The key, in the cookie of a server on another port and of one
    // without a port.
    let other_port = format!("bevaring_dev_key_8788={KEY}");
    let no_port = format!("bevaring_dev_key={KEY}");
    let requests = [
        // No cookie: a page, a page of a tenant, an address that is no
        // page, and the address of sign-in.
        Request::get("http://localhost:8787/"),
        Request::get("http://localhost:8787/t/alpha/accounts"),
        Request::get("http://localhost:8787/nothing"),
        Request::get("http://localhost:8787/auth/development"),
        Request::get("http://localhost:8787/auth/development?key=guess"),
        // A cookie that does not hold the key.
        Request::get("http://localhost:8787/").header("cookie", "bevaring_dev_key_8787="),
        Request::get("http://localhost:8787/").header("cookie", wrong_key),
        // The key in the cookie of another server.
        Request::get("http://localhost:8787/").header("cookie", other_port),
        Request::get("http://localhost:8787/").header("cookie", no_port),
        // The key in the address of a page is not a sign-in.
        Request::get(format!("http://localhost:8787/?key={KEY}")),
        // The key, but not on a loopback host.
        holding_the_key(Request::get("http://bevaring.example/t/alpha/accounts")),
        holding_the_key(Request::get(
            "http://bevaring.example:8787/t/alpha/accounts",
        )),
        holding_the_key(Request::get("http://192.0.2.10:8787/")),
        holding_the_key(Request::get("/").header("host", "bevaring.example")),
        holding_the_key(Request::get("/").header("host", "bevaring.example:8787")),
        holding_the_key(Request::get("/")),
    ];
    let mut pages = Vec::new();
    for (case, request) in requests.into_iter().enumerate() {
        let handled = serve_with(&store, &config, request);
        pages.push(assert_not_signed_in(&handled, &format!("request {case}")));
    }
    pages.dedup();
    assert_eq!(pages.len(), 1, "the refusal differs between requests");
    assert!(pages[0].contains("Open the sign-in link"));
}

#[test]
fn where_development_sign_in_is_not_configured_the_key_is_worth_nothing() {
    let store = store();
    let mut pages = Vec::new();
    for environment in ["local", "staging", "production"] {
        let config = config_without_sign_in(environment);
        for uri in [
            "http://localhost:8787/".to_owned(),
            "http://127.0.0.1:8787/t/alpha/accounts".to_owned(),
            "http://localhost:8787/nothing".to_owned(),
            format!("http://localhost:8787/auth/development?key={KEY}"),
        ] {
            let handled = serve_with(&store, &config, signed_in(Request::get(&uri)));
            pages.push(assert_not_signed_in(
                &handled,
                &format!("{environment} {uri}"),
            ));
        }
    }
    pages.dedup();
    assert_eq!(pages.len(), 1, "the refusal differs between cases");
    assert!(pages[0].contains("no sign-in method yet"));
}

#[test]
fn a_development_user_the_directory_does_not_know_is_not_signed_in_and_is_told_so() {
    let store = store();
    let config = config(0xdead);
    let uri = "http://localhost:8787/t/alpha/accounts";
    // Only the holder of the key learns that the user is the problem.
    let with_key = serve_with(&store, &config, signed_in(Request::get(uri)));
    let page = assert_not_signed_in(&with_key, "with the key");
    assert!(page.contains("is not an active user in this database"));

    let without_key = serve_with(&store, &config, Request::get(uri));
    let page = assert_not_signed_in(&without_key, "without the key");
    assert!(page.contains("Open the sign-in link"));
}

#[test]
fn the_address_of_sign_in_exchanges_the_key_for_the_cookie() {
    let store = store();
    let config = config(MANAGER);
    let uri = format!("http://localhost:8787/auth/development?key={KEY}");
    let handled = serve_with(&store, &config, Request::get(&uri));
    assert_eq!(handled.response.status(), StatusCode::SEE_OTHER);
    assert_eq!(header(&handled, "location"), Some("/"));
    let cookie = format!("bevaring_dev_key_8787={KEY}; Path=/; SameSite=Lax; HttpOnly");
    assert_eq!(headers(&handled, "set-cookie"), [cookie.as_str()]);
    // A browser follows the redirect. Whatever shows the page instead
    // finds the same way on it.
    assert_eq!(texts(&handled, "h1"), ["Signed in"]);
    assert_eq!(texts(&handled, "main a"), ["Continue to the start page"]);
    assert_eq!(handled.record.route, "/auth/development");
    assert_eq!(handled.record.outcome, "signed_in");
    assert_eq!(handled.record.status, 303);
    assert!(!handled.record.is_failure());

    // The key is in the cookie and nowhere else: not on the page, not in
    // the log entry, and not in a dump of the response.
    assert!(!handled.response.body().contains(KEY));
    assert!(!handled.record.to_string().contains(KEY));
    assert!(!format!("{handled:?}").contains(KEY));

    // The cookie is what signs the browser in.
    let pair = cookie.split(';').next().unwrap();
    let page = serve_with(
        &store,
        &config,
        Request::get("http://localhost:8787/").header("cookie", pair),
    );
    assert_eq!(page.response.status(), StatusCode::OK);
    assert_eq!(texts(&page, "header .who"), ["Signed in as Mika Manager"]);
    // A page sets the cookie never again.
    assert_eq!(header(&page, "set-cookie"), None);

    // A `HEAD` request gets the same answer without the page.
    let head = serve_with(&store, &config, Request::head(&uri));
    assert_eq!(head.response.status(), StatusCode::SEE_OTHER);
    assert_eq!(head.response.headers(), handled.response.headers());
    assert!(head.response.body().is_empty());

    // A language chosen in the same address is remembered as well.
    let japanese = serve_with(&store, &config, Request::get(format!("{uri}&lang=ja")));
    assert_eq!(japanese.response.status(), StatusCode::SEE_OTHER);
    assert_eq!(texts(&japanese, "h1"), ["サインインしました"]);
    let cookies = headers(&japanese, "set-cookie");
    assert_eq!(cookies.len(), 2);
    assert!(cookies[0].starts_with("bevaring_locale=ja;"));
    assert_eq!(cookies[1], cookie);
}

#[test]
fn a_browser_stays_signed_in_to_two_local_servers() {
    // Two servers on one host, each with a user and a key of its own. A
    // browser keeps cookies by host, so each server is sent both cookies.
    let store = store();
    let first = config(MANAGER);
    let second_key = "the-key-of-the-second-server-0123456789";
    let second = Config::from_settings(&text("local"), &text(&id(CSM)), &text(second_key)).unwrap();
    let cookie_of = |handled: &Handled| {
        let cookie = header(handled, "set-cookie").unwrap();
        cookie.split(';').next().unwrap().to_owned()
    };
    let at_first = cookie_of(&serve_with(
        &store,
        &first,
        Request::get(format!("http://localhost:8787/auth/development?key={KEY}")),
    ));
    let at_second = cookie_of(&serve_with(
        &store,
        &second,
        Request::get(format!(
            "http://localhost:8788/auth/development?key={second_key}"
        )),
    ));
    assert_eq!(at_first, format!("bevaring_dev_key_8787={KEY}"));
    assert_eq!(at_second, format!("bevaring_dev_key_8788={second_key}"));

    // Whichever order the browser sends them in, each server finds its own.
    for both in [
        format!("{at_first}; {at_second}"),
        format!("{at_second}; {at_first}"),
    ] {
        let page = serve_with(
            &store,
            &first,
            Request::get("http://localhost:8787/").header("cookie", &both),
        );
        assert_eq!(texts(&page, "header .who"), ["Signed in as Mika Manager"]);
        let page = serve_with(
            &store,
            &second,
            Request::get("http://localhost:8788/").header("cookie", &both),
        );
        assert_eq!(texts(&page, "header .who"), ["Signed in as Chika Csm"]);
    }

    // The key of one server is worth nothing at the other, in either cookie.
    let swapped = format!("bevaring_dev_key_8787={second_key}; bevaring_dev_key_8788={KEY}");
    let refused = serve_with(
        &store,
        &first,
        Request::get("http://localhost:8787/").header("cookie", &swapped),
    );
    assert_not_signed_in(&refused, "the key of the other server");
}

#[test]
fn the_first_key_of_an_address_counts() {
    let store = store();
    let config = config(MANAGER);
    for (query, status) in [
        (format!("key={KEY}&key=wrong"), StatusCode::SEE_OTHER),
        (format!("key=wrong&key={KEY}"), StatusCode::FORBIDDEN),
        (format!("x=1&key={KEY}"), StatusCode::SEE_OTHER),
        // The name of a parameter is read the way a form writes it.
        (format!("%6bey={KEY}"), StatusCode::SEE_OTHER),
        (format!("KEY={KEY}"), StatusCode::FORBIDDEN),
        (format!("key={KEY}%20"), StatusCode::FORBIDDEN),
        (format!("key=%20{KEY}"), StatusCode::FORBIDDEN),
        (String::new(), StatusCode::FORBIDDEN),
    ] {
        let uri = format!("http://localhost:8787/auth/development?{query}");
        let handled = serve_with(&store, &config, Request::get(&uri));
        assert_eq!(handled.response.status(), status, "{query}");
        assert_eq!(
            header(&handled, "set-cookie").is_some(),
            status == StatusCode::SEE_OTHER,
            "{query}"
        );
    }
    // The address of sign-in answers the key and nothing else: a browser
    // that is signed in already and presents no key is refused there like
    // every request without the key.
    let handled = serve_with(
        &store,
        &config,
        signed_in(Request::get("http://localhost:8787/auth/development")),
    );
    assert_not_signed_in(&handled, "the address of sign-in without a key");
}

#[test]
fn the_address_of_sign_in_needs_no_directory_and_accepts_no_other_method() {
    let mut store = store();
    // The key is the proof. Who the user is, each page finds out anew.
    store.set_unavailable(true);
    let config = config(MANAGER);
    let uri = format!("http://localhost:8787/auth/development?key={KEY}");
    let handled = serve_with(&store, &config, Request::get(&uri));
    assert_eq!(handled.response.status(), StatusCode::SEE_OTHER);

    let posted = serve_with(&store, &config, Request::post(&uri));
    assert_eq!(posted.response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(header(&posted, "set-cookie"), None);

    // The address is exact.
    let store = self::store();
    for path in ["/auth/development/", "/auth", "/auth/development/x"] {
        let uri = format!("http://localhost:8787{path}?key={KEY}");
        let handled = serve_with(&store, &config, Request::get(&uri));
        assert_not_signed_in(&handled, path);
    }
}

#[test]
fn a_request_that_cannot_be_read_is_a_bad_request() {
    let handled = malformed(unreadable("GET"), "ref-4", Environment::Local);
    assert_eq!(handled.response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(texts(&handled, "h1"), ["Bad request"]);
    assert_eq!(header(&handled, "content-language"), Some("en"));
    assert_eq!(header(&handled, "set-cookie"), None);
    assert_eq!(header(&handled, "strict-transport-security"), None);
    assert!(texts(&handled, "main .reference").is_empty());
    assert_eq!(handled.record.method, "GET");
    assert_eq!(handled.record.route, "unmatched");
    assert_eq!(handled.record.outcome, "bad_request");
    assert_eq!(handled.record.status, 400);
    assert_eq!(handled.record.reference, "ref-4");
    // The fault is the request's, not the service's.
    assert!(!handled.record.is_failure());

    let head = malformed(unreadable("HEAD"), "ref-4", Environment::Local);
    assert_eq!(head.response.status(), StatusCode::BAD_REQUEST);
    assert!(head.response.body().is_empty());
    assert_eq!(head.record.method, "HEAD");

    // The log never repeats a method name it does not know.
    for method in ["POST", "get", "PROPFIND", "", "G\nET"] {
        let other = malformed(unreadable(method), "ref-4", Environment::Production);
        assert_eq!(other.response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(other.record.method, "OTHER", "{method:?}");
        assert!(!other.response.body().is_empty());
        // A hosted environment is served over HTTPS only.
        assert_eq!(
            header(&other, "strict-transport-security"),
            Some("max-age=31536000")
        );
    }
}

#[test]
fn a_method_other_than_get_and_head_is_refused_before_anything_is_read() {
    let mut store = store();
    // Even the directory is not consulted.
    store.set_unavailable(true);
    for request in [
        Request::post("http://localhost:8787/t/alpha/accounts"),
        Request::put("http://localhost:8787/"),
        Request::delete("http://localhost:8787/t/alpha/accounts"),
        Request::patch("http://localhost:8787/nothing"),
        Request::options("http://localhost:8787/"),
    ] {
        let handled = serve_with(&store, &config(MANAGER), request);
        assert_eq!(handled.response.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(header(&handled, "allow"), Some("GET, HEAD"));
        assert_eq!(texts(&handled, "h1"), ["Method not allowed"]);
        assert_eq!(handled.record.method, "OTHER");
        assert_eq!(handled.record.outcome, "method_not_allowed");
    }
}

#[test]
fn a_head_request_is_a_get_request_without_the_body() {
    let store = store();
    let head = serve_with(
        &store,
        &config(MANAGER),
        signed_in(Request::head("http://localhost:8787/t/alpha/accounts")),
    );
    let get = get(MANAGER, "/t/alpha/accounts");
    assert_eq!(head.response.status(), StatusCode::OK);
    assert!(head.response.body().is_empty());
    assert_eq!(head.response.headers(), get.response.headers());
    assert_eq!(head.record.method, "HEAD");
    assert_eq!(get.record.method, "GET");
}

#[test]
fn a_failing_store_is_an_outage_with_a_reference_and_no_detail_for_the_person() {
    let mut store = store();
    store.set_unavailable(true);
    let handled = serve_with(
        &store,
        &config(MANAGER),
        signed_in(Request::get("http://localhost:8787/t/alpha/accounts")),
    );
    assert_eq!(handled.response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(texts(&handled, "h1"), ["Temporarily unavailable"]);
    assert_eq!(texts(&handled, "main .reference"), ["Reference: ref-1"]);
    assert!(!handled.response.body().contains("in-memory"));
    assert!(handled.record.is_failure());
    assert_eq!(handled.record.outcome, "unavailable");
    assert_eq!(handled.record.reference, "ref-1");
    assert!(
        handled
            .record
            .detail
            .as_deref()
            .unwrap()
            .contains("in-memory")
    );
}

#[test]
fn the_language_follows_the_address_the_cookie_and_the_browser() {
    let store = store();
    let config = config(MANAGER);
    let uri = "http://localhost:8787/t/alpha/accounts";

    let default = serve_with(&store, &config, signed_in(Request::get(uri)));
    assert_eq!(header(&default, "content-language"), Some("en"));
    assert_eq!(header(&default, "set-cookie"), None);

    let chosen = serve_with(
        &store,
        &config,
        signed_in(Request::get(format!("{uri}?lang=ja"))),
    );
    assert_eq!(header(&chosen, "content-language"), Some("ja"));
    assert_eq!(texts(&chosen, "h1"), ["アカウント"]);
    assert_eq!(
        headers(&chosen, "set-cookie"),
        ["bevaring_locale=ja; Path=/; Max-Age=31536000; SameSite=Lax; HttpOnly"]
    );
    assert!(
        chosen
            .response
            .body()
            .starts_with("<!DOCTYPE html><html lang=\"ja\">")
    );

    // The browser sends both cookies, here in two header fields.
    let remembered = serve_with(
        &store,
        &config,
        signed_in(Request::get(uri).header("cookie", "bevaring_locale=ja")),
    );
    assert_eq!(header(&remembered, "content-language"), Some("ja"));
    assert_eq!(header(&remembered, "set-cookie"), None);

    let browser = serve_with(
        &store,
        &config,
        signed_in(Request::get(uri).header("accept-language", "ja-JP,ja;q=0.9")),
    );
    assert_eq!(header(&browser, "content-language"), Some("ja"));

    // A person who is not signed in chooses the language as well.
    let refused = serve_with(&store, &config, Request::get(format!("{uri}?lang=ja")));
    assert_eq!(refused.response.status(), StatusCode::FORBIDDEN);
    assert_eq!(texts(&refused, "h1"), ["サインインが必要です"]);
    assert!(
        header(&refused, "set-cookie")
            .is_some_and(|cookie| cookie.starts_with("bevaring_locale=ja;"))
    );

    let invalid = serve_with(
        &store,
        &config,
        signed_in(Request::get(format!("{uri}?lang=%3Cscript%3E"))),
    );
    assert_eq!(header(&invalid, "content-language"), Some("en"));
    assert_eq!(header(&invalid, "set-cookie"), None);
    assert!(!invalid.response.body().contains("<script"));
}

#[test]
fn every_answer_carries_the_security_headers() {
    let store = store();
    let answers = [
        get(MANAGER, "/"),
        get(MANAGER, "/t/alpha/accounts"),
        get(MANAGER, &account_path("alpha", KITA)),
        get(MANAGER, "/nothing"),
        get(MANAGER, "/t/beta/accounts"),
        get(ADMIN, "/t/alpha/accounts"),
        serve_with(
            &store,
            &config(MANAGER),
            holding_the_key(Request::get("http://bevaring.example/")),
        ),
        serve_with(
            &store,
            &config(MANAGER),
            Request::get("http://localhost:8787/"),
        ),
        serve_with(
            &store,
            &config(MANAGER),
            Request::get(format!("http://localhost:8787/auth/development?key={KEY}")),
        ),
        serve_with(
            &store,
            &config(MANAGER),
            Request::post("http://localhost:8787/"),
        ),
        malformed(unreadable("GET"), "ref-2", Environment::Local),
        misconfigured(
            Ok(&PageRequest::from_parts(&parts(Request::get(
                "http://localhost:8787/",
            )))),
            "ref-2",
            &ConfigError::EnvironmentMissing,
        ),
        misconfigured(
            Err(unreadable("GET")),
            "ref-2",
            &ConfigError::EnvironmentMissing,
        ),
    ];
    let mut statuses = Vec::new();
    for handled in &answers {
        assert_eq!(
            header(handled, "content-type"),
            Some("text/html; charset=utf-8")
        );
        assert_eq!(header(handled, "cache-control"), Some("no-store"));
        assert_eq!(header(handled, "x-content-type-options"), Some("nosniff"));
        assert_eq!(header(handled, "x-frame-options"), Some("DENY"));
        assert_eq!(header(handled, "referrer-policy"), Some("no-referrer"));
        assert!(
            header(handled, "content-security-policy")
                .unwrap()
                .starts_with("default-src 'none'")
        );
        assert!(handled.response.body().starts_with("<!DOCTYPE html>"));
        statuses.push(handled.response.status().as_u16());
    }
    assert_eq!(
        statuses,
        [
            200, 200, 200, 404, 404, 403, 403, 403, 303, 405, 400, 500, 500
        ]
    );
}

#[test]
fn an_answer_carries_the_notice_of_the_environment() {
    let answers = [
        (
            "a configuration that cannot be used",
            misconfigured(
                Ok(&PageRequest::from_parts(&parts(Request::get(
                    "http://localhost:8787/",
                )))),
                "ref-5",
                &ConfigError::EnvironmentMissing,
            ),
        ),
        (
            "a request without sign-in",
            serve_with(
                &store(),
                &config(MANAGER),
                Request::get("http://localhost:8787/"),
            ),
        ),
        ("a page of a tenant", get(MANAGER, "/t/alpha/accounts")),
    ];
    // The words are held by the tests of the pages. Here: the Worker's
    // answers carry the notice, first.
    for (what, handled) in &answers {
        assert_eq!(
            texts(handled, "body > section.environment:first-child").len(),
            1,
            "{what}"
        );
    }
}

#[test]
fn every_link_of_every_page_leads_to_a_page() {
    let pages = [
        get(MANAGER, "/"),
        get(MANAGER, "/t/alpha/accounts"),
        get(MANAGER, &account_path("alpha", KITA)),
        get(CSM, "/t/alpha/accounts"),
        get(ADMIN, "/t/alpha/accounts"),
        get(MANAGER, "/nothing"),
        get(MANAGER, "/t/beta/accounts"),
        serve_with(
            &store(),
            &config(MANAGER),
            Request::get("http://localhost:8787/t/alpha/accounts"),
        ),
        serve_with(
            &store(),
            &config(MANAGER),
            Request::get(format!("http://localhost:8787/auth/development?key={KEY}")),
        ),
        malformed(unreadable("GET"), "ref-5", Environment::Local),
    ];
    let anchor = Selector::parse("a[href]").unwrap();
    let mut followed = 0;
    for page in &pages {
        let html = Html::parse_document(page.response.body());
        for link in html.select(&anchor) {
            let href = link.value().attr("href").unwrap();
            if href == "#main" {
                continue;
            }
            let (path, query) = href.split_once('?').unwrap_or((href, ""));
            assert!(
                Route::parse(path).is_some(),
                "the link {href} leads to no page"
            );
            assert!(
                query.is_empty() || query == "lang=en" || query == "lang=ja",
                "{href}"
            );
            followed += 1;
        }
    }
    assert!(followed > 30, "only {followed} links were followed");
}

#[test]
fn the_log_entry_holds_no_value_of_the_request() {
    let handled = get(MANAGER, &format!("{}?lang=ja", account_path("alpha", KITA)));
    let line = handled.record.to_string();
    assert!(
        line.contains("\"route\":\"/t/{tenant}/accounts/{account}\""),
        "{line}"
    );
    assert!(line.contains("\"reference\":\"ref-1\""), "{line}");
    for value in ["alpha", &id(KITA), "lang", "ja", "Kita", "localhost", KEY] {
        assert!(
            !line.contains(value),
            "the log entry contains {value}: {line}"
        );
    }
}

#[test]
fn a_configuration_that_cannot_be_used_answers_a_request_that_cannot_be_read_the_same_way() {
    let handled = misconfigured(
        Err(unreadable("GET")),
        "ref-6",
        &ConfigError::DatabaseMissing,
    );
    // Not a bad request: the Worker serves nothing, whatever is asked.
    assert_eq!(handled.response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(handled.record.outcome, "misconfigured");
    assert_eq!(handled.record.status, 500);
    assert_eq!(handled.record.method, "GET");
    assert!(handled.record.is_failure());
    assert_eq!(
        handled.record.detail.as_deref(),
        Some("the database binding DB is missing")
    );
    // The request chose no language, and the person gets the reference.
    assert_eq!(header(&handled, "content-language"), Some("en"));
    assert_eq!(texts(&handled, "main .reference").len(), 1);
    assert!(!handled.response.body().contains("DB"));
    // Without a known environment the response is as strict as a hosted one.
    assert_eq!(
        header(&handled, "strict-transport-security"),
        Some("max-age=31536000")
    );

    let head = misconfigured(
        Err(unreadable("HEAD")),
        "ref-6",
        &ConfigError::DatabaseMissing,
    );
    assert_eq!(head.response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(head.response.body().is_empty());
    assert_eq!(head.record.method, "HEAD");
    // The log never repeats a method name it does not know.
    let other = misconfigured(
        Err(unreadable("G\nET")),
        "ref-6",
        &ConfigError::DatabaseMissing,
    );
    assert_eq!(other.record.method, "OTHER");
}

#[test]
fn a_configuration_that_cannot_be_used_serves_nothing() {
    let parts = parts(Request::get(
        "http://localhost:8787/t/alpha/accounts?lang=ja",
    ));
    let handled = misconfigured(
        Ok(&PageRequest::from_parts(&parts)),
        "ref-3",
        &ConfigError::DevelopmentSignInOutsideLocal,
    );
    assert_eq!(handled.response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(texts(&handled, "h1"), ["問題が発生しました"]);
    assert_eq!(texts(&handled, "main .reference"), ["参照番号:ref-3"]);
    assert_eq!(handled.record.outcome, "misconfigured");
    assert!(handled.record.is_failure());
    assert!(
        handled
            .record
            .detail
            .as_deref()
            .unwrap()
            .contains("BEVARING_DEV_USER")
    );
    assert!(!handled.response.body().contains("BEVARING"));
    // Without a known environment the response is as strict as a hosted one.
    assert_eq!(
        header(&handled, "strict-transport-security"),
        Some("max-age=31536000")
    );
    assert!(
        header(&handled, "set-cookie")
            .unwrap()
            .ends_with("; Secure")
    );
}
