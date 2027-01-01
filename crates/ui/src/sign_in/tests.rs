use bevaring_i18n::Locale;
use scraper::{ElementRef, Html};

use super::*;
use crate::links;
use crate::test_support::{check, check_sign_in, select, texts};

const KEY: &str = "key-of-these-tests-0123456789_abcdefghij";

fn frame(locale: Locale) -> Frame<'static> {
    Frame {
        locale,
        place: Place::Nowhere,
        signed_in_as: None,
        tenant: None,
        demonstration: false,
    }
}

fn page() -> SignInPage<'static> {
    SignInPage {
        name: "Aiko Tanaka",
        key: SignInKey::new(KEY),
    }
}

fn pages() -> [(Locale, Html); 2] {
    Locale::ALL.map(|locale| {
        (
            locale,
            check_sign_in(&page().render(&frame(locale)), locale),
        )
    })
}

/// The address of every link of the page, in the order of the page.
fn addresses(html: &Html) -> Vec<&str> {
    select(html, "a")
        .iter()
        .filter_map(|link| link.value().attr("href"))
        .collect()
}

#[test]
fn the_main_region_is_one_heading_one_sentence_and_one_form() {
    let expected = [
        (
            "Sign in to this demonstration",
            "You will be signed in as Aiko Tanaka.",
            "Sign in",
        ),
        (
            "\u{3053}\u{306e}\u{30c7}\u{30e2}\u{74b0}\u{5883}\u{306b}\u{30b5}\u{30a4}\u{30f3}\u{30a4}\u{30f3}",
            "Aiko Tanaka \u{3068}\u{3057}\u{3066}\u{30b5}\u{30a4}\u{30f3}\u{30a4}\u{30f3}\u{3057}\u{307e}\u{3059}\u{3002}",
            "\u{30b5}\u{30a4}\u{30f3}\u{30a4}\u{30f3}",
        ),
    ];
    for ((_, html), (heading, sentence, button)) in pages().iter().zip(expected) {
        let main: Vec<&str> = select(html, "main > *")
            .into_iter()
            .map(|element: ElementRef<'_>| element.value().name())
            .collect();
        assert_eq!(main, ["h1", "p", "form"]);
        assert_eq!(texts(html, "h1"), [heading]);
        assert_eq!(texts(html, "main p"), [sentence]);
        assert_eq!(texts(html, "main form button"), [button]);
        assert_eq!(
            texts(html, "head > title"),
            [format!("{heading} \u{b7} Bevaring")]
        );
    }
}

#[test]
fn the_form_sends_the_key_of_the_run_to_the_address_of_sign_in() {
    for (_, html) in pages() {
        let form = select(&html, "form")[0];
        assert_eq!(form.value().attr("action"), Some("/auth/development"));
        assert_eq!(form.value().attr("method"), Some("post"));
        let field = select(&html, "form input")[0];
        assert_eq!(field.value().attr("name"), Some("key"));
        assert_eq!(field.value().attr("value"), Some(KEY));
    }
}

#[test]
fn the_language_links_keep_the_key_and_no_other_link_holds_it() {
    let english = format!("/auth/development?key={KEY}&lang=en");
    let japanese = format!("/auth/development?key={KEY}&lang=ja");
    for (locale, html) in pages() {
        // The skip link, the product and the two languages: a page for
        // nobody has no other link.
        assert_eq!(
            addresses(&html),
            ["#main", "/", english.as_str(), japanese.as_str()]
        );
        let marked = select(&html, "header nav.languages a[aria-current='true']");
        assert_eq!(marked.len(), 1);
        assert_eq!(marked[0].value().attr("lang"), Some(locale.tag()));
    }
}

#[test]
fn the_place_of_the_page_is_its_own_whatever_the_frame_says() {
    let start = links::home();
    let frame = Frame {
        place: Place::At(&start),
        ..frame(Locale::En)
    };
    let html = check_sign_in(&page().render(&frame), Locale::En);
    let languages = select(&html, "header nav.languages a");
    assert_eq!(languages.len(), 2);
    for link in languages {
        assert!(link.value().attr("href").unwrap().contains(KEY));
    }
}

#[test]
fn a_name_is_shown_as_text_and_not_read_as_markup() {
    let page = SignInPage {
        name: "<b>\"Aiko\" & co</b>",
        ..page()
    };
    let html = check_sign_in(&page.render(&frame(Locale::En)), Locale::En);
    assert!(select(&html, "main b").is_empty());
    assert_eq!(
        texts(&html, "main p"),
        ["You will be signed in as <b>\"Aiko\" & co</b>."]
    );
}

#[test]
fn the_values_the_page_is_made_of_print_no_key() {
    let page = page();
    let frame = Frame {
        place: Place::SignIn(page.key),
        ..frame(Locale::En)
    };
    let printed = format!("{:?} {:?} {frame:?} {page:?}", page.key, frame.place);
    assert!(!printed.contains(KEY), "{printed}");
    assert!(printed.contains("SignInKey(..)"), "{printed}");
}

#[test]
#[should_panic(expected = "a page holds a form")]
fn the_rule_of_every_other_page_refuses_this_form() {
    check(&page().render(&frame(Locale::En)), Locale::En);
}
