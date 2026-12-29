use bevaring_i18n::Locale;

use super::*;
use crate::document::Place;
use crate::test_support::{check_both, main_text, select, texts};

fn render(kind: ErrorKind, reference: Option<&str>, locale: Locale) -> Document {
    let frame = Frame {
        locale,
        place: Place::Nowhere,
        signed_in_as: None,
        tenant: None,
        demonstration: false,
    };
    ErrorPage { kind, reference }.render(&frame)
}

const KINDS: [ErrorKind; 7] = [
    ErrorKind::NotFound,
    ErrorKind::Unauthenticated {
        help: SignInHelp::Unavailable,
    },
    ErrorKind::Forbidden {
        permission: Permission::AccountRead,
    },
    ErrorKind::MethodNotAllowed,
    ErrorKind::BadRequest,
    ErrorKind::Unavailable,
    ErrorKind::Internal,
];

#[test]
fn every_kind_has_a_title_an_explanation_and_a_way_back() {
    let mut titles = Vec::new();
    for kind in KINDS {
        let (english, japanese) = check_both(|locale| render(kind, None, locale));
        for html in [&english, &japanese] {
            assert_eq!(select(html, "main p").len(), 2, "{kind:?}");
            let back = select(html, "main a");
            assert_eq!(back.len(), 1);
            assert_eq!(back[0].value().attr("href"), Some("/"));
            assert!(select(html, "main .reference").is_empty());
        }
        assert_ne!(texts(&english, "h1"), texts(&japanese, "h1"), "{kind:?}");
        titles.extend(texts(&english, "h1"));
    }
    titles.sort();
    titles.dedup();
    assert_eq!(
        titles.len(),
        KINDS.len(),
        "two kinds share a title: {titles:?}"
    );
}

#[test]
fn a_page_that_is_not_found_does_not_say_whether_it_exists() {
    let (english, japanese) = check_both(|locale| render(ErrorKind::NotFound, None, locale));
    assert_eq!(texts(&english, "h1"), ["Not found"]);
    assert_eq!(
        texts(&english, "main p")[0],
        "The page does not exist, or you do not have access to it."
    );
    assert_eq!(texts(&japanese, "h1"), ["見つかりません"]);
}

#[test]
fn a_person_who_is_not_signed_in_is_told_what_to_do() {
    let mut explanations = Vec::new();
    for help in [
        SignInHelp::Unavailable,
        SignInHelp::DevelopmentLink,
        SignInHelp::DevelopmentUserMissing,
    ] {
        let (english, japanese) =
            check_both(|locale| render(ErrorKind::Unauthenticated { help }, None, locale));
        // The title is the same: the request is refused for the same reason.
        assert_eq!(texts(&english, "h1"), ["Sign-in required"]);
        assert_eq!(texts(&japanese, "h1"), ["サインインが必要です"]);
        explanations.push(texts(&english, "main p")[0].clone());
    }
    assert!(explanations[0].contains("no sign-in method yet"));
    assert!(explanations[1].contains("sign-in link"));
    assert!(explanations[2].contains("not an active user"));
}

#[test]
fn a_missing_permission_is_named_in_plain_words() {
    for (permission, words) in [
        (Permission::AccountRead, "view accounts"),
        (Permission::EvidenceRead, "view touchpoints and tickets"),
        (Permission::SignalRead, "view signals"),
    ] {
        let (english, _) =
            check_both(|locale| render(ErrorKind::Forbidden { permission }, None, locale));
        assert_eq!(texts(&english, "h1"), ["Access denied"]);
        assert_eq!(
            texts(&english, "main p")[0],
            format!("Your role in this organization does not include this permission: {words}.")
        );
        // The stored name of the permission is not shown to a person.
        assert!(!main_text(&english).contains(permission.key()));
    }
}

#[test]
fn the_reference_is_shown_when_there_is_one() {
    let reference = "019b0c5e-1111-7222-8333-444444444444";
    let (english, japanese) =
        check_both(|locale| render(ErrorKind::Internal, Some(reference), locale));
    assert_eq!(
        texts(&english, "main .reference"),
        [format!("Reference: {reference}")]
    );
    assert_eq!(
        texts(&japanese, "main .reference"),
        [format!("参照番号:{reference}")]
    );
    // Nothing internal is said.
    let text = main_text(&english);
    assert!(
        text.starts_with("Something went wrong The request could not be completed."),
        "{text}"
    );
}
