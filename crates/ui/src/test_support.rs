//! Helpers shared by the tests of the pages: sample data, and the rules
//! every page must follow whatever it shows.

use std::collections::{BTreeMap, BTreeSet};

use bevaring_core::access::TenantRef;
use bevaring_core::account::Account;
use bevaring_core::evidence::{
    Priority, Source, SourceKind, SupportTicket, Touchpoint, TouchpointKind,
};
use bevaring_core::id::{AccountId, SourceId, TicketId, TouchpointId};
use bevaring_core::signal::support_backlog::{Evaluation, Parameters, evaluate};
use bevaring_core::time::{Timestamp, days};
use bevaring_core::uuid::Uuid;
use bevaring_i18n::{Locale, catalogue};
use scraper::{ElementRef, Html, Selector};

use crate::document::{Document, Frame, Place};
use crate::links::{self, Href};

/// The instant the samples are described relative to: 29 Dec 2026, 12:00 UTC.
pub(crate) fn now() -> Timestamp {
    Timestamp::parse_rfc3339("2026-12-29T12:00:00Z").unwrap()
}

/// An instant a number of days before [`now`].
pub(crate) fn ago(day_count: u32) -> Timestamp {
    now().minus(days(day_count))
}

pub(crate) fn tenant() -> TenantRef {
    TenantRef {
        id: "019b0c5e-0000-7000-8000-00000000000a".parse().unwrap(),
        slug: "acme".parse().unwrap(),
        display_name: "Acme Cloud".to_owned(),
    }
}

pub(crate) fn account_id() -> AccountId {
    AccountId::from_uuid(Uuid::from_u128(0xa1))
}

pub(crate) fn account(name: &str) -> Account {
    Account {
        id: account_id(),
        name: name.to_owned(),
        owner: None,
    }
}

pub(crate) fn source_id() -> SourceId {
    SourceId::from_uuid(Uuid::from_u128(0x50))
}

pub(crate) fn source(last_received_at: Option<Timestamp>) -> Source {
    Source {
        id: source_id(),
        kind: SourceKind::Demonstration,
        display_name: "Support desk".to_owned(),
        last_received_at,
    }
}

pub(crate) fn ticket(
    n: u128,
    subject: &str,
    opened_days_ago: u32,
    resolved_days_ago: Option<u32>,
) -> SupportTicket {
    SupportTicket {
        id: TicketId::from_uuid(Uuid::from_u128(n)),
        account: Some(account_id()),
        source: source_id(),
        external_ref: format!("T-{n}"),
        subject: subject.to_owned(),
        priority: Priority::High,
        opened_at: ago(opened_days_ago),
        resolved_at: resolved_days_ago.map(ago),
        received_at: ago(opened_days_ago),
    }
}

pub(crate) fn touchpoint(n: u128, summary: &str, occurred_at: Timestamp) -> Touchpoint {
    Touchpoint {
        id: TouchpointId::from_uuid(Uuid::from_u128(n)),
        account: Some(account_id()),
        source: source_id(),
        kind: TouchpointKind::Meeting,
        occurred_at,
        received_at: occurred_at,
        summary: summary.to_owned(),
        ticket: None,
    }
}

/// What a source knew when it last delivered, `horizon_days_ago` days ago.
///
/// Five tickets: one open since before the window, one resolved in the
/// window, three opened in the window. Two were open at the start of the
/// 14 days before the delivery and four at their end, so the signal is
/// raised. Nothing in the data is later than the delivery.
pub(crate) fn growing_backlog_at(horizon_days_ago: u32) -> Vec<SupportTicket> {
    let before = |days: u32| horizon_days_ago + days;
    vec![
        ticket(1, "Login fails", before(39), None),
        ticket(2, "Recent outage", before(19), Some(before(2))),
        ticket(3, "Export is slow", before(9), None),
        ticket(4, "Sync stopped", before(5), None),
        ticket(5, "Invoice wrong", before(1), None),
    ]
}

/// The growing backlog as a source knew it one day ago.
pub(crate) fn growing_backlog() -> Vec<SupportTicket> {
    growing_backlog_at(1)
}

/// Evaluates the first rule for the sample account. `horizon_days_ago` is
/// when the support source last delivered; `None` means it never did.
pub(crate) fn evaluation(tickets: &[SupportTicket], horizon_days_ago: Option<u32>) -> Evaluation {
    evaluate(
        &Parameters::default(),
        now(),
        horizon_days_ago.map(ago),
        account_id(),
        tickets,
    )
}

/// A frame for a signed-in person in the sample tenant.
pub(crate) fn frame<'a>(locale: Locale, path: &'a Href, tenant: &'a TenantRef) -> Frame<'a> {
    Frame {
        locale,
        place: Place::At(path),
        signed_in_as: Some("Aiko Tanaka"),
        tenant: Some(tenant),
        demonstration: false,
    }
}

pub(crate) fn select<'a>(html: &'a Html, selector: &str) -> Vec<ElementRef<'a>> {
    let selector = Selector::parse(selector).unwrap_or_else(|error| panic!("{selector}: {error}"));
    html.select(&selector).collect()
}

/// The text of an element as a person reads it: its text nodes separated
/// by a space, with white space collapsed.
pub(crate) fn text(element: ElementRef<'_>) -> String {
    element
        .text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The text nodes of an element joined with nothing: what [`text`] cannot
/// tell, whether a space stands between two of them.
pub(crate) fn joined_text(element: ElementRef<'_>) -> String {
    element.text().collect()
}

/// The texts of every element a selector matches.
pub(crate) fn texts(html: &Html, selector: &str) -> Vec<String> {
    select(html, selector).into_iter().map(text).collect()
}

/// The text of the `<main>` element.
pub(crate) fn main_text(html: &Html) -> String {
    texts(html, "main").join(" ")
}

/// Checks the rules that hold for every page, and returns the parsed page.
/// No page holds a form, except the one that is checked with
/// [`check_sign_in`].
pub(crate) fn check(document: &Document, locale: Locale) -> Html {
    let html = check_rules(document, locale);
    assert!(select(&html, "form").is_empty(), "a page holds a form");
    html
}

/// Checks the page that offers to sign in: every rule of every page, and
/// that it holds exactly one form, which sends the key to the address of
/// sign-in by `post` and holds nothing but that field and its button.
pub(crate) fn check_sign_in(document: &Document, locale: Locale) -> Html {
    let html = check_rules(document, locale);

    let attributes = |element: ElementRef<'_>| -> BTreeMap<String, String> {
        element
            .value()
            .attrs()
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect()
    };
    let map = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    };

    let forms = select(&html, "form");
    assert_eq!(forms.len(), 1, "the page holds exactly one form");
    assert_eq!(
        attributes(forms[0]),
        map(&[("action", links::DEVELOPMENT_SIGN_IN), ("method", "post")])
    );

    // A hidden field and a button, and nothing else: no other element and
    // no text of its own.
    let inside: Vec<ElementRef<'_>> = forms[0].children().filter_map(ElementRef::wrap).collect();
    let [field, button] = inside[..] else {
        panic!("the form holds {} elements", inside.len());
    };
    assert_eq!(field.value().name(), "input");
    let mut field_attributes = attributes(field);
    let key = field_attributes.remove("value").unwrap_or_default();
    assert!(!key.is_empty(), "the field sends no key");
    assert_eq!(
        field_attributes,
        map(&[("name", links::SIGN_IN_KEY_PARAMETER), ("type", "hidden")])
    );
    assert_eq!(button.value().name(), "button");
    assert_eq!(attributes(button), map(&[("type", "submit")]));
    assert!(!text(button).is_empty(), "the button has no name");
    assert_eq!(joined_text(forms[0]), joined_text(button));

    // No control of the page stands outside the form.
    assert_eq!(select(&html, "input, button, select, textarea").len(), 2);

    html
}

/// The rules of every page, forms apart.
fn check_rules(document: &Document, locale: Locale) -> Html {
    let raw = document.as_str();

    // A complete document without anything a browser would execute.
    assert!(
        raw.starts_with("<!DOCTYPE html><html lang=\""),
        "{}",
        &raw[..60.min(raw.len())]
    );
    assert!(raw.ends_with("</html>"));
    assert!(
        !raw.contains("<!>"),
        "a view-layer marker is left in the document"
    );
    assert!(!raw.contains("<!--"), "a comment is left in the document");
    assert!(
        !raw.to_ascii_lowercase().contains("<script"),
        "the document contains a script"
    );

    let html = Html::parse_document(raw);
    assert!(
        html.errors.is_empty(),
        "the document does not parse cleanly: {:?}",
        html.errors
    );

    // The language of the page.
    let root = select(&html, "html");
    assert_eq!(root.len(), 1);
    assert_eq!(root[0].value().attr("lang"), Some(locale.tag()));

    // The notice of the environment: one on every page, first, named by
    // its own title, and in the words of the page's language.
    let notices = select(&html, "section.environment");
    assert_eq!(notices.len(), 1, "one notice of the environment");
    assert_eq!(
        select(&html, "body > section.environment:first-child").len(),
        1,
        "the notice of the environment comes first"
    );
    let name = notices[0].value().attr("aria-labelledby");
    let named_by = Selector::parse("[id]").unwrap();
    assert!(
        name.is_some()
            && notices[0]
                .select(&named_by)
                .any(|element| element.value().attr("id") == name),
        "the notice of the environment is named by an element inside it"
    );
    let messages = catalogue(locale);
    assert_eq!(
        joined_text(notices[0]),
        [
            messages.environment_notice_title(),
            messages.between_sentences(),
            messages.environment_notice()
        ]
        .concat()
    );

    // One title, one main landmark, one top-level heading.
    let title = texts(&html, "head > title");
    assert_eq!(title.len(), 1);
    assert!(
        title[0].ends_with("Bevaring") && title[0].len() > "Bevaring".len(),
        "{title:?}"
    );
    assert_eq!(select(&html, "main").len(), 1);
    assert_eq!(select(&html, "main#main[tabindex='-1']").len(), 1);
    assert_eq!(select(&html, "h1").len(), 1, "a page has exactly one h1");
    assert_eq!(select(&html, "main h1").len(), 1, "the h1 is inside main");
    assert_eq!(select(&html, "header.site-header").len(), 1);
    assert_eq!(select(&html, "footer").len(), 1);

    // The first link of the page skips to the content.
    let first_link = select(&html, "body a")[0];
    assert_eq!(first_link.value().attr("href"), Some("#main"));
    assert!(!text(first_link).is_empty());

    // The stylesheet and the icon are the only resources a page loads, both
    // from this site, and nothing is inline.
    let resources: Vec<(&str, &str)> = select(&html, "link")
        .iter()
        .map(|link| {
            (
                link.value().attr("rel").unwrap(),
                link.value().attr("href").unwrap(),
            )
        })
        .collect();
    assert_eq!(
        resources,
        [("stylesheet", links::STYLESHEET), ("icon", links::ICON)]
    );
    assert!(select(&html, "style, script, iframe, object, embed, img").is_empty());
    for element in select(&html, "*") {
        for (name, _) in element.value().attrs() {
            assert!(
                name != "style" && !name.starts_with("on"),
                "attribute {name}"
            );
        }
    }

    // Identifiers are unique, and every reference to one resolves.
    let mut ids = BTreeSet::new();
    for element in select(&html, "[id]") {
        let id = element.value().attr("id").unwrap();
        assert!(ids.insert(id.to_owned()), "the id {id} is used twice");
    }
    for element in select(&html, "[aria-labelledby]") {
        let target = element.value().attr("aria-labelledby").unwrap();
        assert!(
            ids.contains(target),
            "aria-labelledby points to the missing id {target}"
        );
    }

    // Every link has a name and stays on this site.
    for link in select(&html, "a") {
        let href = link
            .value()
            .attr("href")
            .unwrap_or_else(|| panic!("a link has no href"));
        assert!(!text(link).is_empty(), "the link to {href} has no text");
        let local = href == "#main" || (href.starts_with('/') && !href.starts_with("//"));
        assert!(local, "the link {href} leaves the site");
    }

    // Navigation landmarks are named, and named differently.
    let mut labels = BTreeSet::new();
    for nav in select(&html, "nav") {
        let label = nav
            .value()
            .attr("aria-label")
            .unwrap_or_else(|| panic!("a nav has no name"));
        assert!(!label.is_empty());
        assert!(
            labels.insert(label.to_owned()),
            "two navs are named {label}"
        );
    }

    // Tables: a caption, and a scope on every header cell.
    for table in select(&html, "table") {
        let caption = Selector::parse("caption").unwrap();
        let captions: Vec<_> = table.select(&caption).collect();
        assert_eq!(captions.len(), 1, "a table has no caption");
        assert!(!text(captions[0]).is_empty());
        let headers = Selector::parse("th").unwrap();
        for header in table.select(&headers) {
            let scope = header.value().attr("scope");
            assert!(
                matches!(scope, Some("col" | "row")),
                "a th has the scope {scope:?}"
            );
            assert!(!text(header).is_empty(), "a th is empty");
        }
        let rows = Selector::parse("tbody > tr").unwrap();
        let columns = Selector::parse("thead th").unwrap();
        let cells = Selector::parse("th, td").unwrap();
        let width = table.select(&columns).count();
        for row in table.select(&rows) {
            assert_eq!(
                row.select(&cells).count(),
                width,
                "a row has a different number of cells"
            );
        }
    }

    // A scrollable region can be reached by keyboard and has a name.
    for region in select(&html, "[role='region']") {
        assert_eq!(region.value().attr("tabindex"), Some("0"));
        assert!(region.value().attr("aria-labelledby").is_some());
    }

    // Heading levels never skip.
    let mut previous = 0;
    for heading in select(&html, "h1, h2, h3, h4, h5, h6") {
        let level: u32 = heading.value().name()[1..].parse().unwrap();
        assert!(
            level <= previous + 1,
            "a heading jumps from h{previous} to h{level}"
        );
        assert!(!text(heading).is_empty(), "a heading is empty");
        previous = level;
    }

    // Machine-readable instants are in UTC.
    for time in select(&html, "time") {
        let value = time
            .value()
            .attr("datetime")
            .unwrap_or_else(|| panic!("a time has no datetime"));
        assert!(
            Timestamp::parse_rfc3339(value).is_ok() && value.ends_with('Z'),
            "{value}"
        );
        assert!(text(time).ends_with("UTC"), "{}", text(time));
    }

    // No list is empty, and no paragraph.
    for list in select(&html, "ul, ol") {
        let items = Selector::parse(":scope > li").unwrap();
        assert!(list.select(&items).count() > 0, "an empty list");
    }
    for paragraph in select(&html, "p, li, td, caption") {
        assert!(
            !text(paragraph).is_empty(),
            "an empty {}",
            paragraph.value().name()
        );
    }

    html
}

/// Renders nothing but checks that both languages produce a valid page, and
/// returns the pages as `(english, japanese)`.
pub(crate) fn check_both(render: impl Fn(Locale) -> Document) -> (Html, Html) {
    (
        check(&render(Locale::En), Locale::En),
        check(&render(Locale::Ja), Locale::Ja),
    )
}
