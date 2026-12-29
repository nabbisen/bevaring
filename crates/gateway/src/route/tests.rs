use proptest::prelude::*;

use super::*;

const ACCOUNT: &str = "019b0c5e-0000-7000-8000-0000000000a1";

fn slug(text: &str) -> TenantSlug {
    text.parse().unwrap()
}

#[test]
fn the_pages_have_these_paths() {
    assert_eq!(Route::parse("/"), Some(Route::Home));
    assert_eq!(
        Route::parse("/t/acme/accounts"),
        Some(Route::Accounts {
            tenant: slug("acme")
        })
    );
    assert_eq!(
        Route::parse(&format!("/t/acme-japan/accounts/{ACCOUNT}")),
        Some(Route::Account {
            tenant: slug("acme-japan"),
            account: ACCOUNT.parse().unwrap()
        })
    );
}

#[test]
fn anything_else_is_no_page() {
    let upper = ACCOUNT.to_uppercase();
    let paths = [
        "".to_owned(),
        "//".to_owned(),
        "t/acme/accounts".to_owned(),
        "/t".to_owned(),
        "/t/".to_owned(),
        "/t/acme".to_owned(),
        "/t/acme/".to_owned(),
        "/t/acme/accounts/".to_owned(),
        "/t//accounts".to_owned(),
        "/T/acme/accounts".to_owned(),
        "/t/Acme/accounts".to_owned(),
        "/t/ac/accounts".to_owned(),
        "/t/acme/Accounts".to_owned(),
        "/t/acme/accounts/1".to_owned(),
        format!("/t/acme/accounts/{upper}"),
        format!("/t/acme/accounts/{ACCOUNT}/"),
        format!("/t/acme/accounts/{ACCOUNT}/edit"),
        format!("/t/acme/accounts/{{{ACCOUNT}}}"),
        "/t/acme/accounts?lang=ja".to_owned(),
        "/t/acme%2Faccounts".to_owned(),
        "/t/../t/acme/accounts".to_owned(),
        "/assets/app.css".to_owned(),
        "/favicon.ico".to_owned(),
        "/.env".to_owned(),
        "/admin".to_owned(),
    ];
    for path in paths {
        assert_eq!(Route::parse(&path), None, "{path:?}");
    }
}

#[test]
fn the_links_of_the_pages_are_the_paths_of_the_routes() {
    let routes = [
        Route::Home,
        Route::Accounts {
            tenant: slug("acme"),
        },
        Route::Account {
            tenant: slug("acme"),
            account: ACCOUNT.parse().unwrap(),
        },
    ];
    for route in routes {
        assert_eq!(
            Route::parse(route.href().as_str()),
            Some(route.clone()),
            "{route:?}"
        );
        assert!(route.pattern().starts_with('/'));
    }
}

#[test]
fn a_pattern_names_no_value() {
    let route = Route::Account {
        tenant: slug("acme"),
        account: ACCOUNT.parse().unwrap(),
    };
    assert_eq!(route.pattern(), "/t/{tenant}/accounts/{account}");
    assert!(!route.pattern().contains("acme"));
}

proptest! {
    /// A page has one path: whatever parses, parses from its canonical path.
    #[test]
    fn a_path_that_parses_is_the_canonical_path(path in "[/a-z0-9%.{}?-]{0,60}") {
        if let Some(route) = Route::parse(&path) {
            let href = route.href();
            prop_assert_eq!(href.as_str(), path.as_str());
        }
    }

    #[test]
    fn parsing_never_panics(path in ".{0,200}") {
        let _ = Route::parse(&path);
    }

    #[test]
    fn every_valid_account_path_round_trips(
        tenant in "[a-z][a-z0-9]{2,20}",
        account in any::<u128>(),
    ) {
        let route = Route::Account {
            tenant: tenant.parse().unwrap(),
            account: AccountId::from_uuid(bevaring_core::uuid::Uuid::from_u128(account)),
        };
        prop_assert_eq!(Route::parse(route.href().as_str()), Some(route));
    }
}
