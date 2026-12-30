use bevaring_core::signal::support_backlog::Parameters;
use bevaring_i18n::Locale;

use crate::account_list::AccountListPage;
use crate::error::{ErrorKind, ErrorPage, SignInHelp};
use crate::home::HomePage;
use crate::links;
use crate::test_support::{check, frame, joined_text, select, tenant, text, texts};
use crate::{Document, Frame, Place};

fn not_found(frame: &Frame<'_>) -> Document {
    ErrorPage {
        kind: ErrorKind::NotFound,
        reference: None,
    }
    .render(frame)
}

#[test]
fn a_signed_in_person_sees_who_they_are_and_where_they_are() {
    let tenant = tenant();
    let path = links::accounts(&tenant.slug);
    let html = check(&not_found(&frame(Locale::En, &path, &tenant)), Locale::En);

    assert_eq!(texts(&html, "header .who"), ["Signed in as Aiko Tanaka"]);
    assert_eq!(texts(&html, "header .tenant"), ["Organization Acme Cloud"]);
    assert_eq!(
        texts(&html, "header .main-navigation a"),
        ["Accounts", "Organizations"]
    );

    // The link to the page a person is on is marked as such.
    let current = select(&html, "header .main-navigation a[aria-current='page']");
    assert_eq!(current.len(), 1);
    assert_eq!(text(current[0]), "Accounts");
    assert_eq!(current[0].value().attr("href"), Some("/t/acme/accounts"));
}

#[test]
fn without_a_tenant_no_tenant_is_named() {
    let path = links::home();
    let frame = Frame {
        locale: Locale::En,
        place: Place::At(&path),
        signed_in_as: Some("Aiko Tanaka"),
        tenant: None,
        demonstration: false,
    };
    let html = check(&HomePage { memberships: &[] }.render(&frame), Locale::En);
    assert!(select(&html, "header .tenant").is_empty());
    assert_eq!(texts(&html, "header .main-navigation a"), ["Organizations"]);
    assert_eq!(
        select(&html, "header .main-navigation a[aria-current='page']").len(),
        1
    );
}

#[test]
fn a_person_who_is_not_signed_in_gets_no_navigation() {
    let path = links::home();
    let frame = Frame {
        locale: Locale::En,
        place: Place::At(&path),
        signed_in_as: None,
        tenant: None,
        demonstration: false,
    };
    let html = check(
        &ErrorPage {
            kind: ErrorKind::Unauthenticated {
                help: SignInHelp::Unavailable,
            },
            reference: None,
        }
        .render(&frame),
        Locale::En,
    );
    assert!(select(&html, "header .main-navigation").is_empty());
    assert!(select(&html, "header .who").is_empty());
    // The language can still be chosen.
    assert_eq!(select(&html, "header nav.languages a").len(), 2);
}

#[test]
fn the_language_links_keep_the_page_and_mark_the_current_language() {
    let tenant = tenant();
    let path = links::accounts(&tenant.slug);
    for (locale, current) in [(Locale::En, "English"), (Locale::Ja, "日本語")] {
        let html = check(&not_found(&frame(locale, &path, &tenant)), locale);
        let links = select(&html, "header nav.languages a");
        let described: Vec<(String, &str, &str)> = links
            .iter()
            .map(|link| {
                (
                    text(*link),
                    link.value().attr("href").unwrap(),
                    link.value().attr("lang").unwrap(),
                )
            })
            .collect();
        // Each language is named in itself, whatever the page's language.
        assert_eq!(
            described,
            [
                ("English".to_owned(), "/t/acme/accounts?lang=en", "en"),
                ("日本語".to_owned(), "/t/acme/accounts?lang=ja", "ja")
            ]
        );
        let marked = select(&html, "header nav.languages a[aria-current='true']");
        assert_eq!(marked.len(), 1);
        assert_eq!(text(marked[0]), current);
    }
}

#[test]
fn the_title_runs_from_the_page_to_the_product() {
    let tenant = tenant();
    let path = links::home();
    let html = check(&not_found(&frame(Locale::En, &path, &tenant)), Locale::En);
    assert_eq!(texts(&html, "head > title"), ["Not found \u{b7} Bevaring"]);
}

#[test]
fn demonstration_data_is_announced_only_when_asked() {
    let tenant = tenant();
    let path = links::home();
    let mut frame = frame(Locale::En, &path, &tenant);
    assert!(select(&check(&not_found(&frame), Locale::En), ".demonstration").is_empty());

    frame.demonstration = true;
    let html = check(&not_found(&frame), Locale::En);
    assert_eq!(
        texts(&html, ".demonstration"),
        ["Demonstration data. Every company and person shown here is fictional."]
    );
}

#[test]
fn names_from_data_are_text_and_never_markup() {
    let mut tenant = tenant();
    tenant.display_name = "<b>Acme</b> & \"Sons\" <script>alert(1)</script>".to_owned();
    let path = links::home();
    let mut frame = frame(Locale::En, &path, &tenant);
    frame.signed_in_as = Some("<img src=x onerror=alert(1)>");

    let document = not_found(&frame);
    let html = check(&document, Locale::En);
    assert_eq!(
        texts(&html, "header .tenant strong"),
        ["<b>Acme</b> & \"Sons\" <script>alert(1)</script>"]
    );
    assert_eq!(
        texts(&html, "header .who"),
        ["Signed in as <img src=x onerror=alert(1)>"]
    );
    assert!(select(&html, "b, img, script").is_empty());
    assert!(document.as_str().contains("&lt;b&gt;Acme&lt;/b&gt; &amp; "));
}

#[test]
fn a_document_gives_its_text_back() {
    let tenant = tenant();
    let path = links::home();
    let document = not_found(&frame(Locale::Ja, &path, &tenant));
    assert!(document.as_str().contains("<html lang=\"ja\">"));
    let text = document.clone().into_string();
    assert_eq!(text, document.as_str());
}

#[test]
fn a_page_at_no_address_marks_nothing_as_the_current_page() {
    let tenant = tenant();
    let frame = Frame {
        locale: Locale::En,
        place: Place::Nowhere,
        signed_in_as: Some("Aiko Tanaka"),
        tenant: None,
        demonstration: false,
    };
    let html = check(&not_found(&frame), Locale::En);
    assert_eq!(texts(&html, "header .main-navigation a"), ["Organizations"]);
    assert!(select(&html, "header .main-navigation a[aria-current]").is_empty());
    // Without an address of its own, the page offers the start page in
    // each language.
    let languages: Vec<_> = select(&html, "header .languages a")
        .into_iter()
        .filter_map(|link| link.value().attr("href"))
        .collect();
    assert_eq!(languages, ["/?lang=en", "/?lang=ja"]);

    // At an address, the language links keep it, also when it is refused.
    let path = links::accounts(&tenant.slug);
    let refused = Frame {
        place: Place::At(&path),
        ..frame
    };
    let html = check(&not_found(&refused), Locale::En);
    let languages: Vec<_> = select(&html, "header .languages a")
        .into_iter()
        .filter_map(|link| link.value().attr("href"))
        .collect();
    assert_eq!(
        languages,
        ["/t/acme/accounts?lang=en", "/t/acme/accounts?lang=ja"]
    );
    assert!(select(&html, "header .main-navigation a[aria-current]").is_empty());
}

/// The notice of the environment as it is read: its title, what stands
/// between the two sentences, and the sentence. The words are written out
/// here, because a test that takes them from the catalogue cannot see a
/// wrong one.
const NOTICE: [(Locale, &str); 2] = [
    (
        Locale::En,
        "Demonstration environment. Sign-in here is for demonstration and does not protect data like a real service. Do not enter real customer data.",
    ),
    (
        Locale::Ja,
        "デモ用の環境です。ここでのサインインはデモ用であり、実際のサービスのようにはデータを保護しません。実際の顧客データを入力しないでください。",
    ),
];

#[test]
fn every_kind_of_page_says_first_that_the_environment_is_for_demonstration() {
    let tenant = tenant();
    let path = links::accounts(&tenant.slug);
    for (locale, words) in NOTICE {
        let signed_in = frame(locale, &path, &tenant);
        let nobody = Frame {
            signed_in_as: None,
            tenant: None,
            ..signed_in
        };
        let demonstration = Frame {
            demonstration: true,
            ..signed_in
        };
        let nowhere = Frame {
            place: Place::Nowhere,
            ..signed_in
        };
        let accounts = |frame: &Frame<'_>| {
            AccountListPage {
                tenant: &tenant,
                rows: &[],
                parameters: Parameters::default(),
                window: None,
                unlinked_tickets: 0,
            }
            .render(frame)
        };
        let refusal = ErrorPage {
            kind: ErrorKind::Unauthenticated {
                help: SignInHelp::Unavailable,
            },
            reference: None,
        };
        for (what, document) in [
            ("nobody signed in", refusal.render(&nobody)),
            ("a page of a tenant", accounts(&signed_in)),
            ("with demonstration data", accounts(&demonstration)),
            ("an error page at no address", not_found(&nowhere)),
        ] {
            let html = check(&document, locale);
            let notice = select(&html, "body > section.environment:first-child");
            assert_eq!(notice.len(), 1, "{what}");
            assert_eq!(joined_text(notice[0]), words, "{what}");
            // A region that is named by its title, and static text: it
            // has no role of its own and takes no focus.
            assert_eq!(notice[0].value().attr("role"), None, "{what}");
            assert!(
                select(
                    &html,
                    "section.environment[tabindex], section.environment [tabindex]"
                )
                .is_empty(),
                "{what}"
            );
            assert_eq!(
                texts(&html, "section.environment strong#environment-notice"),
                [words.split_inclusive(['.', '。']).next().unwrap()],
                "{what}"
            );
        }
    }
}

#[test]
fn the_notice_of_demonstration_data_stays_after_the_header() {
    let tenant = tenant();
    let path = links::home();
    let mut frame = frame(Locale::En, &path, &tenant);
    frame.demonstration = true;
    let html = check(&not_found(&frame), Locale::En);
    let order: Vec<(&str, Option<&str>)> = select(&html, "body > *")
        .into_iter()
        .map(|element| (element.value().name(), element.value().attr("class")))
        .collect();
    assert_eq!(
        order,
        [
            ("section", Some("environment")),
            ("a", Some("skip-link")),
            ("header", Some("site-header")),
            ("p", Some("notice demonstration")),
            ("main", None),
            ("footer", Some("site-footer")),
        ]
    );
}
