//! The server-rendered views of Bevaring.
//!
//! A page is a value (its *page model*) with a `render` method that turns
//! it, together with a [`Frame`], into a complete HTML [`Document`]. There
//! is no client-side application: the document works without script.
//!
//! This is the only crate that knows the Leptos view layer. It depends on
//! the domain and on the message catalogue, and on nothing that performs
//! input or output.
//!
//! Three rules hold for every page and are checked by the tests:
//!
//! - every text a person reads comes from the message catalogue;
//! - every value is escaped by the view layer, never concatenated into
//!   markup;
//! - a state is never shown by colour alone, and missing data is never
//!   shown as zero.
//!
//! The reasons for rendering on the server only are recorded in ADR 0004.

mod account_detail;
mod account_list;
mod document;
mod error;
mod home;
mod parts;
mod sign_in;
mod signed_in;

pub mod links;

#[cfg(test)]
mod test_support;

pub use account_detail::AccountDetailPage;
pub use account_list::{AccountListPage, AccountListRow};
pub use document::{Document, Frame, Place};
pub use error::{ErrorKind, ErrorPage, SignInHelp};
pub use home::HomePage;
pub use sign_in::SignInPage;
pub use signed_in::SignedInPage;
