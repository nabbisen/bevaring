//! The adapters that implement Bevaring's ports on Cloudflare.
//!
//! - [`sql`] is the statement catalogue: the only place in the workspace
//!   that contains SQL. A query can be built only there, and a query on a
//!   tenant's records only from a `TenantScope`.
//! - [`row`] turns rows into values of the domain, and refuses a row that
//!   does not have the shape the model requires.
//! - [`store`] implements the ports on any database that can run a query of
//!   the catalogue.
//! - `d1` runs a query on a D1 database. It is the only part that needs
//!   the Workers runtime, and it exists only in a build for that runtime.
//!
//! Everything but `d1` is plain Rust. Its tests run on a developer's
//! machine against SQLite, with the same migration files that D1 applies,
//! and prove for every statement of the data plane that one tenant never
//! sees another tenant's rows.

pub mod row;
pub mod sql;
pub mod store;

#[cfg(target_arch = "wasm32")]
pub mod d1;

#[cfg(test)]
mod test_support;
