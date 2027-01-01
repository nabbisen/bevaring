//! The document every page is rendered into.

use bevaring_core::access::TenantRef;
use bevaring_i18n::{Locale, catalogue};
use leptos::prelude::*;

use crate::links::{self, Href, SignInKey};

#[cfg(test)]
mod tests;

/// A complete HTML document, ready to be sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document(String);

impl Document {
    /// The document as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The document as text, consuming it.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

/// Where a page is.
#[derive(Debug, Clone, Copy)]
pub enum Place<'a> {
    /// At this address. The language links lead to the same address, and
    /// the navigation marks it when it is one of its targets.
    At(&'a Href),
    /// At no address of its own: the answer to an address that is no page,
    /// or to a request before anything is known about it. The language
    /// links lead to the start page, and the navigation marks nothing.
    Nowhere,
    /// At the address of the page that offers to sign in, which holds the
    /// key of the run. The language links keep the key, and the navigation
    /// marks nothing.
    SignIn(SignInKey<'a>),
}

/// What every page needs besides its own content.
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
    /// The language of the page.
    pub locale: Locale,
    /// Where the page is.
    pub place: Place<'a>,
    /// The display name of the person who is signed in.
    pub signed_in_as: Option<&'a str>,
    /// The tenant the page belongs to. It is shown on every page of the
    /// tenant, so that a person always sees whose data they are looking at.
    pub tenant: Option<&'a TenantRef>,
    /// Whether the page says that the data is for demonstration.
    pub demonstration: bool,
}

/// The separator between the parts of a document title.
const TITLE_SEPARATOR: &str = " \u{b7} ";

/// The marker the view layer leaves where a client-side application would
/// attach. Nothing attaches here, and the marker is never part of content,
/// because the view layer escapes `<` in every text and attribute value.
const MARKER: &str = "<!>";

/// Renders a page: the frame around `main`, as a complete document.
///
/// `title` holds the parts of the document title from the most specific to
/// the least; the product name is appended.
pub(crate) fn render(frame: &Frame<'_>, title: &[&str], main: impl IntoView) -> Document {
    let messages = catalogue(frame.locale);

    let mut title_parts: Vec<&str> = title.to_vec();
    title_parts.push(messages.product_name());
    let title = title_parts.join(TITLE_SEPARATOR);

    let navigation = frame.signed_in_as.is_some().then(|| {
        let mut targets = Vec::new();
        if let Some(tenant) = frame.tenant {
            targets.push((links::accounts(&tenant.slug), messages.accounts()));
        }
        targets.push((links::home(), messages.organizations()));
        let items = targets
            .into_iter()
            .map(|(href, label)| {
                let current =
                    matches!(frame.place, Place::At(here) if *here == href).then_some("page");
                view! {
                    <li>
                        <a href=href.to_string() aria-current=current>
                            {label}
                        </a>
                    </li>
                }
            })
            .collect_view();
        view! {
            <nav class="main-navigation" aria-label=messages.main_navigation()>
                <ul>{items}</ul>
            </nav>
        }
    });

    let tenant = frame.tenant.map(|tenant| {
        view! {
            <p class="tenant">
                <span class="label">{messages.organization()}</span>
                " "
                <strong>{tenant.display_name.clone()}</strong>
            </p>
        }
    });

    let who = frame
        .signed_in_as
        .map(|name| view! { <p class="who">{messages.signed_in_as(name)}</p> });

    let home = links::home();
    let languages = Locale::ALL
        .into_iter()
        .map(|locale| {
            let current = (locale == frame.locale).then_some("true");
            let address = match frame.place {
                Place::At(here) => here.in_locale(locale),
                Place::Nowhere => home.in_locale(locale),
                Place::SignIn(key) => key.page_in_locale(locale),
            };
            view! {
                <li>
                    <a
                        href=address
                        lang=locale.tag()
                        hreflang=locale.tag()
                        aria-current=current
                    >
                        {locale.native_name()}
                    </a>
                </li>
            }
        })
        .collect_view();

    // What may be entered here, on every page and without a condition
    // (RFC 002, "The notice of the environment"). What stands between the
    // two sentences and the sentence are one text: the view layer renders
    // an empty text as a space.
    let environment = view! {
        <section class="environment" aria-labelledby="environment-notice">
            <p>
                <strong id="environment-notice">{messages.environment_notice_title()}</strong>
                {[messages.between_sentences(), messages.environment_notice()].concat()}
            </p>
        </section>
    };

    let notice = frame
        .demonstration
        .then(|| view! { <p class="notice demonstration">{messages.demonstration_notice()}</p> });

    let html = view! {
        <html lang=frame.locale.tag()>
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta name="robots" content="noindex, nofollow" />
                <title>{title}</title>
                <link rel="stylesheet" href=links::STYLESHEET />
                <link rel="icon" href=links::ICON type="image/svg+xml" />
            </head>
            <body>
                {environment}
                <a class="skip-link" href="#main">
                    {messages.skip_to_main()}
                </a>
                <header class="site-header">
                    <p class="product">
                        <a href=links::home().to_string()>{messages.product_name()}</a>
                    </p>
                    {tenant}
                    {navigation}
                    {who}
                    <nav class="languages" aria-label=messages.language()>
                        <ul>{languages}</ul>
                    </nav>
                </header>
                {notice}
                <main id="main" tabindex="-1">
                    {main}
                </main>
                <footer class="site-footer">
                    <p>{messages.times_are_utc()}</p>
                </footer>
            </body>
        </html>
    }
    .to_html();

    Document(format!("<!DOCTYPE html>{}", html.replace(MARKER, "")))
}
