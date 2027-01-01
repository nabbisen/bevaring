use bevaring_backend::testing::{MemoryStore, block_on};
use bevaring_core::access::{AccountScope, Membership, Principal, Role, TenantRef};
use bevaring_core::account::Account;
use bevaring_core::evidence::{
    Priority, Source, SourceKind, SupportTicket, Touchpoint, TouchpointKind,
};
use bevaring_core::id::{
    AccountId, AuditEventId, SessionId, SourceId, TenantId, TicketId, TouchpointId, UserId,
};
use bevaring_core::session::{SESSION_LIFETIME, TokenDigest};
use bevaring_core::time::days;
use bevaring_core::uuid::Uuid;
use http::Request;
use http::request::Parts;
use scraper::{Html, Selector};

use super::*;
use crate::config::Setting;
use crate::session::SessionToken;

mod post;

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

    // Each of them is signed in with a session of their own.
    for user in [MANAGER, CSM, ADMIN, OUTSIDER] {
        store.add_session(
            SessionId::from_uuid(Uuid::from_u128(0x5e00 + user)),
            digest_of(token_of(user)),
            UserId::from_uuid(Uuid::from_u128(user)),
            now().plus(SESSION_LIFETIME),
        );
    }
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

/// The token of the session of a user in these tests: every byte of it is
/// the user's number.
fn token_of(user: u128) -> SessionToken {
    SessionToken::from_bytes([u8::try_from(user).unwrap(); SessionToken::BYTES])
}

/// That token as a cookie writes it.
fn written(user: u128) -> String {
    format!("{user:02x}").repeat(SessionToken::BYTES)
}

/// The digest of a token under the key of these tests.
fn digest_of(token: SessionToken) -> TokenDigest {
    token
        .digest(config(MANAGER).development_sign_in().unwrap().key())
        .unwrap()
}

/// A request from a browser that holds the cookie of a user's session at the
/// server these tests address, on port 8787.
fn signed_in_as(user: u128, request: http::request::Builder) -> http::request::Builder {
    request.header("cookie", format!("bevaring_session_8787={}", written(user)))
}

/// A request from the manager's browser.
fn signed_in(request: http::request::Builder) -> http::request::Builder {
    signed_in_as(MANAGER, request)
}

/// A request that holds the manager's token in the cookie of port 8787 and
/// in the cookie of a server without a port: whatever refuses it, it is not a
/// missing cookie.
fn holding_a_session(request: http::request::Builder) -> http::request::Builder {
    let token = written(MANAGER);
    request.header(
        "cookie",
        format!("bevaring_session={token}; bevaring_session_8787={token}"),
    )
}

/// A request that could not be read, of which only the method is known.
fn unreadable(method: &str) -> UnreadableRequest<'_> {
    UnreadableRequest { method }
}

fn parts(request: http::request::Builder) -> Parts {
    request.body(()).unwrap().into_parts().0
}

/// What a sign-in of these tests is made of.
fn new_session() -> NewSession {
    NewSession {
        token: SessionToken::from_bytes([0x77; SessionToken::BYTES]),
        session: SessionId::from_uuid(Uuid::from_u128(0x100)),
        started: AuditEventId::from_uuid(Uuid::from_u128(0x101)),
        ended: AuditEventId::from_uuid(Uuid::from_u128(0x102)),
    }
}

/// The reference of a `POST` in these tests.
fn post_reference() -> RequestReference {
    RequestReference::from_uuid(Uuid::from_u128(0x103))
}

/// Serves a request as the entry point does, with this body.
fn serve_body<S>(
    store: &S,
    config: &Config,
    request: http::request::Builder,
    body: &[u8],
) -> Handled
where
    S: Directory + AccountStore + EvidenceStore + DirectoryChanges + core::fmt::Debug,
{
    let parts = parts(request);
    let request = PageRequest::from_parts(&parts);
    // What the store holds is the same after every request that is no `POST`.
    let before = (request.method != Method::POST).then(|| format!("{store:?}"));
    let handled = match admit(config, &request, "ref-1") {
        Admission::Refused(handled) => *handled,
        Admission::Read(read) => block_on(handle(config, store, read, now(), "ref-1")),
        Admission::Post(post) => block_on(handle_post(
            config,
            store,
            post,
            body,
            new_session(),
            now(),
            post_reference(),
        )),
    };
    if let Some(before) = before {
        assert_eq!(format!("{store:?}"), before, "{}", request.path);
    }
    handled
}

/// Serves a request without a body.
fn serve_with<S>(store: &S, config: &Config, request: http::request::Builder) -> Handled
where
    S: Directory + AccountStore + EvidenceStore + DirectoryChanges + core::fmt::Debug,
{
    serve_body(store, config, request, b"")
}

/// Serves `GET path` on the loopback host, signed in as the given user.
fn get(user: u128, path: &str) -> Handled {
    serve_with(
        &store(),
        &config(MANAGER),
        signed_in_as(user, Request::get(format!("http://localhost:8787{path}"))),
    )
}

/// The head of a `POST` of a form, as a browser on the same origin sends it.
fn form_post(uri: &str) -> http::request::Builder {
    Request::post(uri)
        .header("sec-fetch-site", "same-origin")
        .header("content-type", "application/x-www-form-urlencoded")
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
    assert!(
        !handled.response.body().contains(&written(MANAGER)),
        "{case}"
    );
    assert_eq!(header(handled, "set-cookie"), None, "{case}");
    assert_eq!(header(handled, "location"), None, "{case}");
    assert_eq!(handled.record.outcome, "unauthenticated", "{case}");
    assert_eq!(handled.record.route, "unmatched", "{case}");
    assert!(!handled.record.to_string().contains(KEY), "{case}");
    handled.response.body().clone()
}

#[test]
fn without_a_session_nothing_is_served_and_nothing_is_revealed() {
    let store = store();
    let config = config(MANAGER);
    let token = written(MANAGER);
    let cookies = [
        // Nothing, and what is no token.
        "bevaring_session_8787=".to_owned(),
        format!("bevaring_session_8787={}", &token[1..]),
        format!("bevaring_session_8787={token}0"),
        format!("bevaring_session_8787=x{}", &token[1..]),
        // A token of no session.
        format!("bevaring_session_8787={}", written(0x66)),
        // The token in the cookie of a server on another port, and of one
        // without a port.
        format!("bevaring_session_8788={token}"),
        format!("bevaring_session={token}"),
        // The key of the run in a cookie, as the version before held it and
        // under the name of a session.
        format!("bevaring_dev_key_8787={KEY}; bevaring_dev_key={KEY}"),
        format!("bevaring_session_8787={KEY}; bevaring_session={KEY}"),
    ];
    let mut requests = vec![
        // No cookie: a page, a page of a tenant, an address that is no
        // page, and the address of sign-in.
        Request::get("http://localhost:8787/"),
        Request::get("http://localhost:8787/t/alpha/accounts"),
        Request::get("http://localhost:8787/nothing"),
        Request::get("http://localhost:8787/auth/development"),
        Request::get("http://localhost:8787/auth/development?key=guess"),
        // The key in the address of a page is not a sign-in.
        Request::get(format!("http://localhost:8787/?key={KEY}")),
        // A session, but not on a loopback host.
        holding_a_session(Request::get("http://bevaring.example/t/alpha/accounts")),
        holding_a_session(Request::get(
            "http://bevaring.example:8787/t/alpha/accounts",
        )),
        holding_a_session(Request::get("http://192.0.2.10:8787/")),
        holding_a_session(Request::get("/").header("host", "bevaring.example")),
        holding_a_session(Request::get("/").header("host", "bevaring.example:8787")),
        holding_a_session(Request::get("/")),
    ];
    requests.extend(
        cookies
            .iter()
            .map(|cookie| Request::get("http://localhost:8787/").header("cookie", cookie)),
    );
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
fn where_development_sign_in_is_not_configured_key_and_token_are_worth_nothing() {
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
fn a_session_opens_nothing_once_it_has_ended_or_expired() {
    let uri = "http://localhost:8787/t/alpha/accounts";
    let open =
        |store: &MemoryStore| serve_with(store, &config(MANAGER), signed_in(Request::get(uri)));

    assert_eq!(open(&store()).response.status(), StatusCode::OK);

    let mut ended = store();
    ended.end_session_of(&digest_of(token_of(MANAGER)));
    assert_not_signed_in(&open(&ended), "ended");

    let mut expired = store();
    expired.add_session(
        SessionId::from_uuid(Uuid::from_u128(0x5e00 + MANAGER)),
        digest_of(token_of(MANAGER)),
        UserId::from_uuid(Uuid::from_u128(MANAGER)),
        now(),
    );
    assert_not_signed_in(&open(&expired), "expired");
}

#[test]
fn a_session_of_a_user_who_is_not_active_is_nobody_and_the_person_is_sent_to_the_link() {
    let mut store = store();
    store.remove_principal(UserId::from_uuid(Uuid::from_u128(MANAGER)));
    let handled = serve_with(
        &store,
        &config(MANAGER),
        signed_in(Request::get("http://localhost:8787/t/alpha/accounts")),
    );
    // The link tells them the rest.
    let page = assert_not_signed_in(&handled, "an inactive user");
    assert!(page.contains("Open the sign-in link"));
    assert!(!page.contains("is not an active user"));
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

    let post = malformed(unreadable("POST"), "ref-4", Environment::Local);
    assert_eq!(post.record.method, "POST");
    // The log never repeats a method name it does not know.
    for method in ["post", "get", "PROPFIND", "", "G\nET"] {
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
fn a_method_other_than_get_head_and_post_is_refused_before_anything_is_read() {
    let mut store = store();
    // Even the directory is not consulted.
    store.set_unavailable(true);
    for request in [
        Request::put("http://localhost:8787/"),
        Request::delete("http://localhost:8787/t/alpha/accounts"),
        Request::patch("http://localhost:8787/nothing"),
        Request::options("http://localhost:8787/"),
    ] {
        let handled = serve_with(&store, &config(MANAGER), signed_in(request));
        assert_eq!(handled.response.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(header(&handled, "allow"), Some("GET, HEAD, POST"));
        assert!(texts(&handled, "header .who").is_empty());
        assert_eq!(handled.record.method, "OTHER");
        assert_eq!(handled.record.route, "unmatched");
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
            holding_a_session(Request::get("http://bevaring.example/")),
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
        serve_body(
            &store,
            &config(MANAGER),
            form_post("http://localhost:8787/auth/development"),
            format!("key={KEY}").as_bytes(),
        ),
        serve_with(
            &store,
            &config(MANAGER),
            signed_in(form_post("http://localhost:8787/")),
        ),
        serve_with(
            &store,
            &config(MANAGER),
            Request::put("http://localhost:8787/"),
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
            200, 200, 200, 404, 404, 403, 403, 403, 200, 303, 405, 405, 400, 500, 500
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
    let offer = format!("/auth/development?key={KEY}&lang=");
    let anchor = Selector::parse("a[href]").unwrap();
    let mut followed = 0;
    for page in &pages {
        let html = Html::parse_document(page.response.body());
        for link in html.select(&anchor) {
            let href = link.value().attr("href").unwrap();
            if href == "#main" {
                continue;
            }
            // The page that offers to sign in keeps the key in its language
            // links, and no other link of any page holds it.
            if let Some(tag) = href.strip_prefix(&offer) {
                assert!(tag == "en" || tag == "ja", "{href}");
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
fn the_log_entry_of_a_page_holds_no_value_of_the_request() {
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
