use super::*;

fn slug() -> TenantSlug {
    "acme-japan".parse().unwrap()
}

fn account_id() -> AccountId {
    "019b0c5e-0000-7000-8000-0000000000a1".parse().unwrap()
}

#[test]
fn the_addresses_are_absolute_paths_on_this_site() {
    let all = [home(), accounts(&slug()), account(&slug(), account_id())];
    for href in &all {
        let path = href.as_str();
        assert!(path.starts_with('/'), "{path}");
        assert!(!path.starts_with("//"), "{path}");
        assert!(!path.contains(['?', '#', ' ', '"', '<', '\\']), "{path}");
        assert_eq!(href.to_string(), path);
    }
    assert_eq!(home().as_str(), "/");
    assert_eq!(accounts(&slug()).as_str(), "/t/acme-japan/accounts");
    assert_eq!(
        account(&slug(), account_id()).as_str(),
        "/t/acme-japan/accounts/019b0c5e-0000-7000-8000-0000000000a1"
    );
}

#[test]
fn the_language_is_chosen_by_a_query_parameter() {
    assert_eq!(home().in_locale(Locale::Ja), "/?lang=ja");
    assert_eq!(
        accounts(&slug()).in_locale(Locale::En),
        "/t/acme-japan/accounts?lang=en"
    );
}
