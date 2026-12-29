//! The page a person sees when a request cannot be served.

use bevaring_core::access::Permission;
use bevaring_i18n::{Catalogue, catalogue};
use leptos::prelude::*;

use crate::document::{self, Document, Frame};
use crate::links;

#[cfg(test)]
mod tests;

/// What a person who is not signed in is told to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignInHelp {
    /// The environment has no way to sign in yet.
    Unavailable,
    /// The development server printed a sign-in link when it started.
    DevelopmentLink,
    /// The request holds the key of development sign-in, but the user it
    /// stands for is not an active user of the directory.
    DevelopmentUserMissing,
}

/// Why a request could not be served, as far as a person is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// The page does not exist, or the person may not know that it does.
    NotFound,
    /// Nobody is signed in.
    Unauthenticated {
        /// What the person is told to do.
        help: SignInHelp,
    },
    /// The person's role lacks a permission.
    Forbidden {
        /// The missing permission.
        permission: Permission,
    },
    /// The address does not accept this kind of request.
    MethodNotAllowed,
    /// The request could not be read.
    BadRequest,
    /// Something the service depends on failed.
    Unavailable,
    /// A defect.
    Internal,
}

/// An error page.
#[derive(Debug, Clone, Copy)]
pub struct ErrorPage<'a> {
    /// What is said.
    pub kind: ErrorKind,
    /// The reference a person quotes when asking for help: the correlation
    /// identifier of the request.
    pub reference: Option<&'a str>,
}

/// The name of a permission in the language of the page.
fn permission_name(messages: &dyn Catalogue, permission: Permission) -> &'static str {
    match permission {
        Permission::AccountRead => messages.permission_account_read(),
        Permission::EvidenceRead => messages.permission_evidence_read(),
        Permission::SignalRead => messages.permission_signal_read(),
    }
}

impl ErrorPage<'_> {
    /// Renders the page.
    #[must_use]
    pub fn render(&self, frame: &Frame<'_>) -> Document {
        let messages = catalogue(frame.locale);
        let (title, body) = match self.kind {
            ErrorKind::NotFound => (
                messages.error_not_found_title(),
                messages.error_not_found_body().to_owned(),
            ),
            ErrorKind::Unauthenticated { help } => (
                messages.error_unauthenticated_title(),
                match help {
                    SignInHelp::Unavailable => messages.error_unauthenticated_body(),
                    SignInHelp::DevelopmentLink => {
                        messages.error_unauthenticated_development_body()
                    }
                    SignInHelp::DevelopmentUserMissing => {
                        messages.error_unauthenticated_no_user_body()
                    }
                }
                .to_owned(),
            ),
            ErrorKind::Forbidden { permission } => (
                messages.error_forbidden_title(),
                messages.error_forbidden_body(permission_name(messages, permission)),
            ),
            ErrorKind::MethodNotAllowed => (
                messages.error_method_title(),
                messages.error_method_body().to_owned(),
            ),
            ErrorKind::BadRequest => (
                messages.error_bad_request_title(),
                messages.error_bad_request_body().to_owned(),
            ),
            ErrorKind::Unavailable => (
                messages.error_unavailable_title(),
                messages.error_unavailable_body().to_owned(),
            ),
            ErrorKind::Internal => (
                messages.error_internal_title(),
                messages.error_internal_body().to_owned(),
            ),
        };
        let reference = self.reference.map(
            |reference| view! { <p class="reference">{messages.error_reference(reference)}</p> },
        );

        document::render(
            frame,
            &[title],
            view! {
                <h1>{title}</h1>
                <p>{body}</p>
                {reference}
                <p>
                    <a href=links::home().to_string()>{messages.back_to_start()}</a>
                </p>
            },
        )
    }
}
