//! The Bevaring domain.
//!
//! This crate holds the vocabulary of the product as types and pure
//! functions: identifiers, time, who may access what, the evidence a tenant
//! has collected, and the rules that derive signals from it.
//!
//! It performs no input or output, contains no asynchronous code, and
//! depends on no hosting platform, HTTP library or user-interface
//! framework. Everything here can be tested on a developer's machine.
//!
//! The design is described in the project documentation under
//! `docs/src/design/domain-model.md`.

pub mod access;
pub mod account;
pub mod evidence;
pub mod id;
pub mod session;
pub mod signal;
pub mod time;

/// The UUID library the identifier types are built on, for callers that
/// construct identifiers from raw values.
pub use uuid;
