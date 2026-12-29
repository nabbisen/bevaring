//! The application layer of Bevaring.
//!
//! A **use case** is one thing a person or a job does: list the accounts,
//! open an account. A use case states the permissions it needs, loads what
//! it needs through **ports**, applies the rules of `bevaring-core`, and
//! returns plain values.
//!
//! A port is a trait this crate defines and an adapter implements. Every
//! port of the data plane takes a `&TenantScope`, so a use case cannot read
//! or write a tenant's data without having been authorized for that tenant.
//!
//! This crate depends on `bevaring-core` only. It knows no database, no
//! HTTP and no user interface.

pub mod accounts;
pub mod error;
pub mod ports;

#[cfg(any(test, feature = "test-support"))]
pub mod testing;

pub use error::UseCaseError;
