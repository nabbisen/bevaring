//! The typed message catalogue of Bevaring.
//!
//! Every text a person reads comes from here, in Japanese and in English.
//! A message is a method of the [`Catalogue`] trait, and each locale
//! implements the whole trait, so a missing translation is a compile error,
//! not a blank on a page.
//!
//! The crate depends on nothing. It knows no user-interface framework and
//! no domain type, so the same catalogue serves pages today and
//! notifications or exports later.
//!
//! The reasons for a catalogue of this kind are recorded in ADR 0005.

pub mod catalogue;
pub mod locale;

mod en;
mod ja;

pub use catalogue::{Catalogue, Phrases, STATIC_TEXTS, Texts, catalogue};
pub use locale::{Locale, negotiate};
