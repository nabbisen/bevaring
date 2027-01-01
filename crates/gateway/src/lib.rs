//! The Bevaring Worker.
//!
//! This crate is where a request becomes a response. [`handler::handle`]
//! is the whole pipeline, in one fixed order:
//!
//! 1. choose the language;
//! 2. refuse a method the pages do not accept;
//! 3. authenticate: find out who is asking, or refuse. The one address
//!    that is answered before anybody is signed in is the address of
//!    sign-in itself, and only to a request that presents the key;
//! 4. route: parse the path into a typed [`route::Route`], or refuse;
//! 5. authorize: turn the tenant in the path into a `TenantScope`, which
//!    only a member of the tenant gets;
//! 6. run the use case and render the page;
//! 7. add the security headers that every response carries.
//!
//! Every request gets its answer from this pipeline, also one that cannot
//! be answered with a page: [`handler::misconfigured`] answers every
//! request of a Worker whose configuration is not usable, and
//! [`handler::malformed`] answers a request that could not be read. Both
//! go through step 7.
//!
//! The pipeline is plain Rust and is tested without the Workers runtime.
//! The `entry` module, which exists only in a build for that runtime, reads
//! the configuration, binds the database, and calls the pipeline.

pub mod auth;
pub mod config;
pub mod form;
pub mod handler;
pub mod locale;
pub mod log;
pub mod request;
pub mod response;
pub mod route;
pub mod secret;
pub mod session;

#[cfg(target_arch = "wasm32")]
mod entry;
