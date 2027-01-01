//! The page that offers to sign in, on a development server.

use bevaring_i18n::catalogue;
use leptos::prelude::*;

use crate::document::{self, Document, Frame, Place};
use crate::links::{self, SignInKey};

#[cfg(test)]
mod tests;

/// The page the sign-in link opens.
///
/// Opening it signs nobody in. Only a press of its button does, which sends
/// the key of the run back with a `POST`.
///
/// The rendered document holds the key, in its form and in its language
/// links.
#[derive(Debug, Clone, Copy)]
pub struct SignInPage<'a> {
    /// The display name of the person a press of the button signs in.
    pub name: &'a str,
    /// The key of the run.
    pub key: SignInKey<'a>,
}

impl SignInPage<'_> {
    /// Renders the page.
    ///
    /// The place of the page follows from its key, so the place of `frame`
    /// is not looked at.
    #[must_use]
    pub fn render(&self, frame: &Frame<'_>) -> Document {
        let frame = Frame {
            place: Place::SignIn(self.key),
            ..*frame
        };
        let messages = catalogue(frame.locale);
        let title = messages.sign_in_title();
        document::render(
            &frame,
            &[title],
            view! {
                <h1>{title}</h1>
                <p>{messages.will_sign_in_as(self.name)}</p>
                <form method="post" action=links::DEVELOPMENT_SIGN_IN>
                    <input
                        type="hidden"
                        name=links::SIGN_IN_KEY_PARAMETER
                        value=self.key.expose().to_owned()
                    />
                    <button type="submit">{messages.sign_in_button()}</button>
                </form>
            },
        )
    }
}
