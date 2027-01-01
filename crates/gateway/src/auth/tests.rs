use bevaring_backend::ports::{ChangeStamp, Replacement, SessionStart};
use bevaring_backend::testing::{MemoryStore, block_on};
use bevaring_core::access::Principal;
use bevaring_core::id::{AuditEventId, RequestReference, SessionId, UserId};
use bevaring_core::session::{SignInMethod, TokenDigest};
use bevaring_core::time::{Timestamp, days};
use bevaring_core::uuid::Uuid;
use http::Method;

use super::*;
use crate::config::Setting;
use crate::request::StatedLength;
use crate::secret::Secret;

const USER: &str = "019b0c5e-0000-7000-8000-000000000001";
const KEY: &str = "key-of-these-tests-0123456789-abcdefghij";
const NEXT_KEY: &str = "key-of-the-next-run-0123456789-abcdefghij";

fn text(value: &str) -> Setting {
    Setting::Text(value.to_owned())
}

fn local_with_key(key: &str) -> Config {
    Config::from_settings(&text("local"), &text(USER), &text(key)).unwrap()
}

fn local() -> Config {
    local_with_key(KEY)
}

fn without_sign_in(environment: &str) -> Config {
    Config::from_settings(&text(environment), &Setting::Unset, &Setting::Unset).unwrap()
}

fn user() -> UserId {
    USER.parse().unwrap()
}

fn now() -> Timestamp {
    Timestamp::parse_rfc3339("2026-12-29T12:00:00Z").unwrap()
}

fn token(n: u8) -> SessionToken {
    SessionToken::from_bytes([n; SessionToken::BYTES])
}

fn digest_of(token: SessionToken) -> TokenDigest {
    token
        .digest(local().development_sign_in().unwrap().key())
        .unwrap()
}

/// A directory with the development user.
fn store() -> MemoryStore {
    let mut store = MemoryStore::new();
    store.add_principal(Principal::from_directory(
        user(),
        "Developer".to_owned(),
        Vec::new(),
    ));
    store
}

/// That directory with a session of the development user, of the token 1.
fn store_with_session(expires_at: Timestamp) -> MemoryStore {
    let mut store = store();
    store.add_session(
        SessionId::from_uuid(Uuid::from_u128(0x5e)),
        digest_of(token(1)),
        user(),
        expires_at,
    );
    store
}

/// A request to `host` whose cookie holds `session`.
fn request<'a>(host: Option<&'a str>, session: Option<SessionToken>) -> PageRequest<'a> {
    PageRequest {
        method: &Method::GET,
        host,
        port: Some(8787),
        path: "/",
        locale_query: None,
        locale_cookie: None,
        accept_language: None,
        sign_in_key: None,
        session,
        cross_site: false,
        form_content: false,
        stated_length: StatedLength::Unsaid,
    }
}

fn signed_in(
    config: &Config,
    store: &MemoryStore,
    host: Option<&str>,
    session: Option<SessionToken>,
) -> Option<UserId> {
    block_on(authenticate(config, store, &request(host, session), now()))
        .unwrap()
        .map(|principal| principal.user())
}

#[test]
fn these_hosts_are_this_machine_and_no_others_are() {
    for host in [
        "localhost",
        "LOCALHOST",
        "127.0.0.1",
        "127.8.9.10",
        "[::1]",
        "[0:0:0:0:0:0:0:1]",
    ] {
        assert!(is_loopback(host), "{host}");
    }
    for host in [
        "",
        "localhost.example.com",
        "example.localhost",
        "notlocalhost",
        "localhost:8787",
        "127.0.0.1:8787",
        "198.51.100.127",
        "0.0.0.0",
        "203.0.113.1",
        "192.0.2.10",
        "[::]",
        "[::2]",
        "bevaring.example",
        "127.0.0.1.example.com",
        // A URL writes an IPv6 address in brackets, and nothing else.
        "::1",
        "[localhost]",
        "[127.0.0.1]",
        "[localhost]x",
        "[[::1]]",
        "[::1",
        "::1]",
        "[]",
    ] {
        assert!(!is_loopback(host), "{host}");
    }
}

#[test]
fn the_token_of_a_session_that_lives_signs_in_its_user() {
    let store = store_with_session(now().plus(days(1)));
    for host in ["localhost", "127.0.0.1", "[::1]"] {
        assert_eq!(
            signed_in(&local(), &store, Some(host), Some(token(1))),
            Some(user()),
            "{host}"
        );
    }
}

#[test]
fn nobody_is_asking_without_a_session_that_lives() {
    let live = store_with_session(now().plus(days(1)));
    let host = Some("localhost");
    // No cookie, and a token no session has.
    assert_eq!(signed_in(&local(), &live, host, None), None);
    assert_eq!(signed_in(&local(), &live, host, Some(token(2))), None);

    let mut ended = store_with_session(now().plus(days(1)));
    ended.end_session_of(&digest_of(token(1)));
    assert_eq!(signed_in(&local(), &ended, host, Some(token(1))), None);

    // A session expires at its instant, not after it.
    for expires_at in [now(), now().minus(days(1))] {
        let expired = store_with_session(expires_at);
        assert_eq!(signed_in(&local(), &expired, host, Some(token(1))), None);
    }
    let last = store_with_session(Timestamp::from_unix_millis(now().unix_millis() + 1));
    assert_eq!(
        signed_in(&local(), &last, host, Some(token(1))),
        Some(user())
    );

    let mut inactive = store_with_session(now().plus(days(1)));
    inactive.remove_principal(user());
    assert_eq!(signed_in(&local(), &inactive, host, Some(token(1))), None);

    // The next run has another key, and the token of the run before opens
    // nothing of it.
    let next = local_with_key(NEXT_KEY);
    assert_eq!(signed_in(&next, &live, host, Some(token(1))), None);
}

#[test]
fn each_condition_of_development_sign_in_is_needed() {
    let store = store_with_session(now().plus(days(1)));
    for host in [Some("bevaring.example"), Some("192.0.2.10"), None] {
        assert_eq!(
            signed_in(&local(), &store, host, Some(token(1))),
            None,
            "{host:?}"
        );
    }
    for environment in ["local", "staging", "production"] {
        let config = without_sign_in(environment);
        for host in ["localhost", "127.0.0.1"] {
            assert_eq!(
                signed_in(&config, &store, Some(host), Some(token(1))),
                None,
                "{environment} {host}"
            );
        }
    }
}

#[test]
fn a_key_signs_nobody_in_by_itself() {
    let store = store_with_session(now().plus(days(1)));
    let with_the_key = PageRequest {
        sign_in_key: Some(Secret::new(KEY.to_owned())),
        ..request(Some("localhost"), None)
    };
    assert_eq!(
        block_on(authenticate(&local(), &store, &with_the_key, now())).unwrap(),
        None
    );
}

#[test]
fn a_directory_that_cannot_be_read_is_an_error_and_not_a_sign_in() {
    let mut store = store_with_session(now().plus(days(1)));
    store.set_unavailable(true);
    let held = request(Some("localhost"), Some(token(1)));
    assert!(block_on(authenticate(&local(), &store, &held, now())).is_err());
}

#[test]
fn nothing_is_looked_up_without_a_token_or_where_a_condition_fails() {
    let mut store = store_with_session(now().plus(days(1)));
    store.set_unavailable(true);
    let unconfigured = without_sign_in("local");
    for (config, host, session) in [
        (&local(), Some("localhost"), None),
        (&local(), Some("example.com"), Some(token(1))),
        (&local(), None, Some(token(1))),
        (&unconfigured, Some("localhost"), Some(token(1))),
    ] {
        assert_eq!(
            block_on(authenticate(config, &store, &request(host, session), now())).unwrap(),
            None,
            "{host:?} {session:?}"
        );
    }
}

#[test]
fn the_key_is_accepted_only_with_all_four_conditions() {
    let config = local();
    let user_of = |config: &Config, host: Option<&str>, presented: Option<&str>| {
        presenting_the_key(config, &request(host, None), presented).map(DevelopmentSignIn::user)
    };
    for host in ["localhost", "127.0.0.1", "[::1]"] {
        assert_eq!(
            user_of(&config, Some(host), Some(KEY)),
            Some(user()),
            "{host}"
        );
    }
    let almost = format!("{}x", &KEY[1..]);
    for presented in [
        None,
        Some(""),
        Some("guess"),
        Some(almost.as_str()),
        Some(NEXT_KEY),
    ] {
        assert_eq!(
            user_of(&config, Some("localhost"), presented),
            None,
            "{presented:?}"
        );
    }
    for host in [Some("bevaring.example"), Some("192.0.2.10"), None] {
        assert_eq!(user_of(&config, host, Some(KEY)), None, "{host:?}");
    }
    assert_eq!(
        user_of(&without_sign_in("local"), Some("localhost"), Some(KEY)),
        None
    );
}

fn new_session() -> NewSession {
    NewSession {
        token: token(9),
        session: SessionId::from_uuid(Uuid::from_u128(0x10)),
        started: AuditEventId::from_uuid(Uuid::from_u128(0x11)),
        ended: AuditEventId::from_uuid(Uuid::from_u128(0x12)),
    }
}

fn reference() -> RequestReference {
    RequestReference::from_uuid(Uuid::from_u128(0x13))
}

fn start_for(session: Option<SessionToken>) -> SessionStart {
    let config = local();
    session_start(
        config.development_sign_in().unwrap(),
        &request(Some("localhost"), session),
        &new_session(),
        now(),
        reference(),
    )
    .unwrap()
}

#[test]
fn a_sign_in_starts_a_session_of_the_development_user_for_twelve_hours() {
    assert_eq!(
        start_for(None),
        SessionStart {
            user: user(),
            method: SignInMethod::Development,
            session: new_session().session,
            digest: digest_of(token(9)),
            expires_at: Timestamp::parse_rfc3339("2026-12-30T00:00:00Z").unwrap(),
            stamp: ChangeStamp {
                at: now(),
                event: new_session().started,
                reference: reference(),
            },
            replaces: None,
        }
    );
}

#[test]
fn a_sign_in_replaces_the_session_of_the_token_the_request_holds() {
    // Whether that session lives is not asked: the token is of no session
    // here.
    assert_eq!(
        start_for(Some(token(3))).replaces,
        Some(Replacement {
            digest: digest_of(token(3)),
            event: new_session().ended,
        })
    );
}
