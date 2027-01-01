//! The Bevaring Worker.
//!
//! This crate is where a request becomes a response. The pipeline of
//! [`handler`] has one fixed order, in two steps.
//!
//! [`handler::admit`] decides from the head of a request alone, so that
//! nothing of a body is read before:
//!
//! 1. refuse a method the server does not answer;
//! 2. for a `POST`, refuse one that a browser says comes from another origin;
//! 3. for a `POST`, refuse a body that is not named as a form, or whose
//!    stated length is over the limit.
//!
//! [`handler::handle`] answers a `GET` or a `HEAD`, and
//! [`handler::handle_post`] a `POST` with its body:
//!
//! 3. (continued, for a `POST`) refuse a body over the limit by count, or
//!    one that is no form;
//! 4. authenticate: find out who is asking, or refuse. The one address
//!    that is answered before anybody is signed in is the address of
//!    sign-in itself, and only to a request that presents the key;
//! 5. for a `POST` of a signed-in person: the anti-forgery token, which
//!    comes with the forms of signed-in pages; there are none yet;
//! 6. route: parse the path into a typed [`route::Route`], or refuse, and
//!    refuse a method the address does not accept;
//! 7. authorize: turn the tenant in the path into a `TenantScope`, which
//!    only a member of the tenant gets;
//! 8. for a `POST`, read the fields of the form;
//! 9. run the use case and render the page, or apply the change.
//!
//! Every response carries the security headers.
//!
//! Every request gets its answer from this pipeline, also one that cannot
//! be answered with a page: [`handler::misconfigured`] answers every
//! request of a Worker whose configuration is not usable,
//! [`handler::malformed`] answers a request that could not be read,
//! [`handler::unreadable_body`] one whose body could not be, and
//! [`handler::random_source_failed`] one for which no token could be made.
//!
//! The pipeline is plain Rust and is tested without the Workers runtime.
//! The `entry` module, which exists only in a build for that runtime, reads
//! the configuration, binds the database, reads the body of a `POST` with
//! its count, and calls the pipeline.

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
