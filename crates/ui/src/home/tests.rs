use bevaring_core::access::{AccountScope, Membership, Role, TenantRef};
use bevaring_i18n::Locale;

use super::*;
use crate::document::Place;
use crate::test_support::{check_both, main_text, select, text, texts};

fn membership(slug: &str, name: &str, role: Role) -> Membership {
    Membership {
        tenant: TenantRef {
            id: "019b0c5e-0000-7000-8000-00000000000a".parse().unwrap(),
            slug: slug.parse().unwrap(),
            display_name: name.to_owned(),
        },
        role,
        account_scope: AccountScope::All,
    }
}

fn render(memberships: &[Membership], locale: Locale) -> Document {
    let path = links::home();
    let frame = Frame {
        locale,
        place: Place::At(&path),
        signed_in_as: Some("Aiko Tanaka"),
        tenant: None,
        demonstration: false,
    };
    HomePage { memberships }.render(&frame)
}

#[test]
fn each_organization_links_to_its_accounts_and_names_the_role() {
    let memberships = [
        membership("acme", "Acme Cloud", Role::Csm),
        membership("globex", "Globex", Role::CsManager),
    ];
    let (english, japanese) = check_both(|locale| render(&memberships, locale));

    assert_eq!(texts(&english, "h1"), ["Your organizations"]);
    let links = select(&english, "main .organizations a");
    let described: Vec<(String, &str)> = links
        .iter()
        .map(|link| (text(*link), link.value().attr("href").unwrap()))
        .collect();
    assert_eq!(
        described,
        [
            ("Acme Cloud".to_owned(), "/t/acme/accounts"),
            ("Globex".to_owned(), "/t/globex/accounts")
        ]
    );
    assert_eq!(
        texts(&english, "main .organizations .role"),
        ["Customer Success Manager", "Customer Success team manager"]
    );

    assert_eq!(texts(&japanese, "h1"), ["所属している組織"]);
    assert_eq!(
        texts(&japanese, "main .organizations .role"),
        [
            "カスタマーサクセスマネージャー",
            "カスタマーサクセス部門マネージャー"
        ]
    );
}

#[test]
fn a_role_without_pages_gets_no_link_that_would_be_refused() {
    let memberships = [
        membership("acme", "Acme Cloud", Role::TenantAdmin),
        membership("globex", "Globex", Role::IntegrationOperator),
        membership("initech", "Initech", Role::ReadOnly),
    ];
    let (english, _) = check_both(|locale| render(&memberships, locale));
    let linked = texts(&english, "main .organizations a");
    assert_eq!(linked, ["Initech"]);
    let text = main_text(&english);
    // The role is named before what is said about it.
    assert!(
        text.contains("Acme Cloud Organization administrator There is no page for this role yet."),
        "{text}"
    );
    assert!(
        text.contains("Globex Integration operator There is no page for this role yet."),
        "{text}"
    );
    // A role that can open the page gets the link and no such sentence.
    assert!(text.ends_with("Initech Read-only member"), "{text}");
}

#[test]
fn a_person_without_an_organization_is_told_so() {
    let (english, japanese) = check_both(|locale| render(&[], locale));
    assert_eq!(
        texts(&english, "main p"),
        ["You are not a member of any organization."]
    );
    assert_eq!(
        texts(&japanese, "main p"),
        ["所属している組織がありません。"]
    );
    assert!(select(&english, "main ul").is_empty());
}

#[test]
fn every_role_has_a_name_in_both_languages() {
    for locale in Locale::ALL {
        let messages = catalogue(locale);
        let names: Vec<&str> = Role::ALL
            .iter()
            .map(|role| role_name(messages, *role))
            .collect();
        let mut unique = names.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), Role::ALL.len(), "{names:?}");
    }
}
