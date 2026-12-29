use super::*;
use crate::document::Place;
use crate::links;
use crate::test_support::{check_both, select, texts};

#[test]
fn the_note_says_what_happened_and_leads_on() {
    let next = links::home();
    let (english, japanese) = check_both(|locale| {
        let frame = Frame {
            locale,
            place: Place::Nowhere,
            signed_in_as: None,
            tenant: None,
            demonstration: false,
        };
        SignedInPage { next: &next }.render(&frame)
    });
    assert_eq!(texts(&english, "h1"), ["Signed in"]);
    assert_eq!(texts(&japanese, "h1"), ["サインインしました"]);
    for html in [&english, &japanese] {
        let onward = select(html, "main a");
        assert_eq!(onward.len(), 1);
        assert_eq!(onward[0].value().attr("href"), Some("/"));
    }
    assert_eq!(texts(&english, "main a"), ["Continue to the start page"]);
}
