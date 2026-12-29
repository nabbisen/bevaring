//! The note of the response that sends a person on after signing in.

use bevaring_i18n::catalogue;
use leptos::prelude::*;

use crate::document::{self, Document, Frame};
use crate::links::Href;

#[cfg(test)]
mod tests;

/// The note of a redirect after sign-in.
///
/// A browser follows the redirect and never shows the note. A client that
/// does not follow redirects reads it, and finds the way on.
#[derive(Debug, Clone, Copy)]
pub struct SignedInPage<'a> {
    /// Where the person is sent.
    pub next: &'a Href,
}

impl SignedInPage<'_> {
    /// Renders the note.
    #[must_use]
    pub fn render(&self, frame: &Frame<'_>) -> Document {
        let messages = catalogue(frame.locale);
        let title = messages.signed_in_title();
        document::render(
            frame,
            &[title],
            view! {
                <h1>{title}</h1>
                <p>{messages.signed_in_body()}</p>
                <p>
                    <a href=self.next.to_string()>{messages.continue_to_start()}</a>
                </p>
            },
        )
    }
}
