use bevaring_backend::testing::{MemoryStore, block_on};
use bevaring_core::id::UserId;
use http::Method;

use super::*;
use crate::config::Setting;

const USER: &str = "019b0c5e-0000-7000-8000-000000000001";
const KEY: &str = "key-of-these-tests-0123456789-abcdefghij";

fn text(value: &str) -> Setting {
    Setting::Text(value.to_owned())
}

fn local(user: &str) -> Config {
    Config::from_settings(&text("local"), &text(user), &text(KEY)).unwrap()
}

fn without_sign_in(environment: &str) -> Config {
    Config::from_settings(&text(environment), &Setting::Unset, &Setting::Unset).unwrap()
}

fn store() -> MemoryStore {
    let mut store = MemoryStore::new();
    store.add_principal(Principal::from_directory(
        USER.parse().unwrap(),
        "Developer".to_owned(),
        Vec::new(),
    ));
    store
}

/// A request to `host` that holds `session_key` in its cookie and
/// `sign_in_key` in its address.
fn request<'a>(
    host: Option<&'a str>,
    session_key: Option<&'a str>,
    sign_in_key: Option<&str>,
) -> PageRequest<'a> {
    PageRequest {
        method: &Method::GET,
        host,
        port: Some(8787),
        path: "/",
        locale_query: None,
        locale_cookie: None,
        accept_language: None,
        sign_in_key: sign_in_key.map(|key| Secret::new(key.to_owned())),
        session_key: session_key.map(Secret::new),
    }
}

fn outcome(config: &Config, host: Option<&str>, session_key: Option<&str>) -> Authentication {
    block_on(authenticate(
        config,
        &store(),
        &request(host, session_key, None),
    ))
    .unwrap()
}

fn signed_in(config: &Config, host: Option<&str>, session_key: Option<&str>) -> Option<UserId> {
    match outcome(config, host, session_key) {
        Authentication::SignedIn(principal) => Some(principal.user()),
        Authentication::Anonymous => None,
        Authentication::DevelopmentUserMissing => panic!("the development user is missing"),
    }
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
fn development_sign_in_needs_the_local_environment_a_loopback_host_and_the_key() {
    let config = local(USER);
    let user = Some(USER.parse().unwrap());
    for host in ["localhost", "127.0.0.1", "[::1]"] {
        assert_eq!(signed_in(&config, Some(host), Some(KEY)), user, "{host}");
    }

    // Without the key, the local environment and a loopback host are not
    // enough: under the local runtime a client chooses the host a Worker
    // sees.
    let almost = format!("{}x", &KEY[1..]);
    for presented in [None, Some(""), Some("guess"), Some(almost.as_str())] {
        assert_eq!(
            signed_in(&config, Some("localhost"), presented),
            None,
            "{presented:?}"
        );
    }

    // With the key, a host that is not this machine is still refused.
    for host in [Some("bevaring.example"), Some("192.0.2.10"), None] {
        assert_eq!(signed_in(&config, host, Some(KEY)), None, "{host:?}");
    }

    // A key in the address signs in at the address of sign-in only.
    let in_the_address = request(Some("localhost"), None, Some(KEY));
    assert_eq!(
        block_on(authenticate(&config, &store(), &in_the_address)).unwrap(),
        Authentication::Anonymous
    );
}

#[test]
fn where_development_sign_in_is_not_configured_nobody_is_signed_in() {
    for environment in ["local", "staging", "production"] {
        let config = without_sign_in(environment);
        for host in ["localhost", "127.0.0.1"] {
            assert_eq!(
                signed_in(&config, Some(host), Some(KEY)),
                None,
                "{environment} {host}"
            );
        }
        assert_eq!(
            exchange(&config, &request(Some("localhost"), None, Some(KEY))),
            None,
            "{environment}"
        );
    }
}

#[test]
fn a_development_user_the_directory_does_not_know_is_reported_to_the_holder_of_the_key() {
    let config = local("019b0c5e-0000-7000-8000-00000000dead");
    assert_eq!(
        outcome(&config, Some("localhost"), Some(KEY)),
        Authentication::DevelopmentUserMissing
    );
    // Nobody else learns it.
    assert_eq!(
        outcome(&config, Some("localhost"), None),
        Authentication::Anonymous
    );
    assert_eq!(
        outcome(&config, Some("localhost"), Some("guess")),
        Authentication::Anonymous
    );
    assert_eq!(
        outcome(&config, Some("bevaring.example"), Some(KEY)),
        Authentication::Anonymous
    );
}

#[test]
fn the_key_is_exchanged_for_the_cookie_on_a_loopback_host_only() {
    let config = local(USER);
    let cookie = format!("bevaring_dev_key_8787={KEY}; Path=/; SameSite=Lax; HttpOnly");
    for host in ["localhost", "127.0.0.1", "[::1]"] {
        assert_eq!(
            exchange(&config, &request(Some(host), None, Some(KEY)))
                .as_ref()
                .map(Secret::expose),
            Some(cookie.as_str()),
            "{host}"
        );
    }
    // The cookie is the one the request reader looks for on this port.
    assert!(cookie.starts_with(&format!("{}=", development_key_cookie(Some(8787)))));

    let almost = format!("{}x", &KEY[1..]);
    for presented in [None, Some(""), Some("guess"), Some(almost.as_str())] {
        assert_eq!(
            exchange(&config, &request(Some("localhost"), None, presented)),
            None,
            "{presented:?}"
        );
    }
    for host in [Some("bevaring.example"), Some("192.0.2.10"), None] {
        assert_eq!(
            exchange(&config, &request(host, None, Some(KEY))),
            None,
            "{host:?}"
        );
    }
    // The key in a cookie is not a key in the address.
    assert_eq!(
        exchange(&config, &request(Some("localhost"), Some(KEY), None)),
        None
    );
}

#[test]
fn each_port_has_a_cookie_of_its_own() {
    assert_eq!(development_key_cookie(None), "bevaring_dev_key");
    assert_eq!(development_key_cookie(Some(8787)), "bevaring_dev_key_8787");
    assert_eq!(development_key_cookie(Some(80)), "bevaring_dev_key_80");
    assert_ne!(
        development_key_cookie(Some(8787)),
        development_key_cookie(Some(8788))
    );

    let config = local(USER);
    for (port, name) in [
        (Some(8788), "bevaring_dev_key_8788"),
        (Some(1), "bevaring_dev_key_1"),
        (None, "bevaring_dev_key"),
    ] {
        let request = PageRequest {
            port,
            ..request(Some("localhost"), None, Some(KEY))
        };
        assert_eq!(
            exchange(&config, &request),
            Some(Secret::new(format!(
                "{name}={KEY}; Path=/; SameSite=Lax; HttpOnly"
            )))
        );
    }
}

#[test]
fn a_directory_that_cannot_be_read_is_an_error_and_not_a_sign_in() {
    let config = local(USER);
    let mut store = store();
    store.set_unavailable(true);
    let with_key = request(Some("localhost"), Some(KEY), None);
    assert!(block_on(authenticate(&config, &store, &with_key)).is_err());
    // Where development sign-in does not apply, the directory is not read.
    for request in [
        request(Some("localhost"), None, None),
        request(Some("localhost"), Some("guess"), None),
        request(Some("example.com"), Some(KEY), None),
    ] {
        assert_eq!(
            block_on(authenticate(&config, &store, &request)).unwrap(),
            Authentication::Anonymous
        );
    }
}
