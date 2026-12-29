//! Authentication: finding out who is asking.
//!
//! This version has one way to sign in, and it is for development only.
//! Real sign-in, as an OpenID Connect relying party, is designed in
//! ADR 0007 and replaces nothing here: it is added next to it.
//!
//! # Development sign-in
//!
//! The tool that starts the local server makes a key for that one run and
//! prints a link that carries it. Opening the link exchanges the key for a
//! cookie, and from then on the configured development user is signed in.
//! All of these must hold for a request:
//!
//! 1. the environment is `local`;
//! 2. development sign-in is configured, with a user and a key;
//! 3. the request was sent to a loopback host; and
//! 4. the request presents the key.
//!
//! **The key is what a page on another site cannot have.** A page in the
//! developer's browser can reach a server on the loopback address, and
//! under the local runtime a client can make a Worker see any address and
//! any `Host` header it likes, so conditions 1 to 3 do not tell the
//! developer's own browser from such a page. The cookie does. A browser
//! sends it to the host that set it and to no other, and, because it is
//! `SameSite=Lax`, with no request that a page on another site makes by
//! itself. It is sent when such a page leads the developer to an address
//! of this server: then the developer sees the page, and the other site
//! does not.
//!
//! The cookie does not tell the servers of one host apart. A browser
//! sends it, and with it the key, to every server on the same loopback
//! address, whatever the port. Whoever runs such a server can use the key
//! for as long as this server runs, and a page of such a server can make
//! the browser send requests here that carry the cookie. This version
//! answers `GET` and `HEAD` only and changes nothing, so there is nothing
//! to forge; requests that change something need a token against forgery
//! before they exist.
//!
//! Condition 3 guards against a different mistake: publishing a local
//! server under another name, for example through a tunnel. Condition 1
//! rests on a rule of the project and on nothing the Worker can check: a
//! hosted environment is given a name of its own, and only the
//! configuration of a developer's machine says `local`. The conditions
//! do not depend on each other, so a mistake in one is caught by another.
//!
//! The cookie is named after the port of the server, so that a browser
//! stays signed in to several local servers at once.

use core::net::{Ipv4Addr, Ipv6Addr};

use bevaring_backend::ports::{Directory, PortError};
use bevaring_core::access::Principal;

use crate::config::{Config, DevelopmentKey, DevelopmentSignIn};
use crate::request::PageRequest;
use crate::secret::Secret;

#[cfg(test)]
mod tests;

/// The address of development sign-in. A request for it that presents the
/// key is answered with the cookie that signs the browser in.
pub const DEVELOPMENT_SIGN_IN_PATH: &str = "/auth/development";

/// The name of the query parameter that carries the key to the address of
/// development sign-in.
pub const SIGN_IN_KEY_PARAMETER: &str = "key";

/// The name of the cookie that holds the key after development sign-in,
/// for a server that is addressed without a port. See
/// [`development_key_cookie`].
pub const DEVELOPMENT_KEY_COOKIE: &str = "bevaring_dev_key";

/// The name of the cookie that holds the key, for the server on `port`.
///
/// A browser keeps cookies by host, not by port: two local servers on the
/// same host see each other's cookies, and a cookie of one name would let
/// the second sign-in end the first. With the port in the name, each
/// server has a cookie of its own.
///
/// The port is the one the request names. A request that names another
/// port is asked for another cookie, and still has to hold the key.
#[must_use]
pub fn development_key_cookie(port: Option<u16>) -> String {
    match port {
        Some(port) => format!("{DEVELOPMENT_KEY_COOKIE}_{port}"),
        None => DEVELOPMENT_KEY_COOKIE.to_owned(),
    }
}

/// Whether a host names this machine itself: `localhost`, or a loopback
/// address in the form a URL writes it.
#[must_use]
pub fn is_loopback(host: &str) -> bool {
    match host
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        // Brackets hold an IPv6 address and nothing else.
        Some(address) => address
            .parse::<Ipv6Addr>()
            .is_ok_and(|address| address.is_loopback()),
        None => {
            host.eq_ignore_ascii_case("localhost")
                || host
                    .parse::<Ipv4Addr>()
                    .is_ok_and(|address| address.is_loopback())
        }
    }
}

/// Development sign-in, as far as this request may use it at all:
/// conditions 1 to 3 of the module documentation.
fn development_sign_in<'a>(
    config: &'a Config,
    request: &PageRequest<'_>,
) -> Option<&'a DevelopmentSignIn> {
    config
        .development_sign_in()
        .filter(|_| request.host.is_some_and(is_loopback))
}

/// The `Set-Cookie` value that signs the browser in.
///
/// The cookie lasts as long as the browser session, and no longer than the
/// server: the next run has another key. It is not marked `Secure`,
/// because the local environment is served over plain HTTP on a loopback
/// address, and it exists in no other environment.
fn session_cookie(key: &DevelopmentKey, port: Option<u16>) -> Secret<String> {
    Secret::new(format!(
        "{}={}; Path=/; SameSite=Lax; HttpOnly",
        development_key_cookie(port),
        key.expose()
    ))
}

/// Answers a request for the address of development sign-in.
///
/// Returns the `Set-Cookie` value that signs the browser in when the
/// request presents the key, and `None` otherwise. Whether the user exists
/// is not looked up here: the key is the proof, and each later request
/// resolves the user anew.
#[must_use]
pub fn exchange(config: &Config, request: &PageRequest<'_>) -> Option<Secret<String>> {
    let development = development_sign_in(config, request)?;
    let presented = request.sign_in_key.as_ref()?;
    development
        .key()
        .matches(presented.expose())
        .then(|| session_cookie(development.key(), request.port))
}

/// Who is asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Authentication {
    /// This principal.
    SignedIn(Principal),
    /// Nobody: the request does not prove who makes it.
    Anonymous,
    /// The request presents the key of development sign-in, but the user
    /// it stands for is not an active user of the directory.
    DevelopmentUserMissing,
}

/// Resolves who makes a request.
///
/// # Errors
///
/// Returns a [`PortError`] when the directory cannot be read.
pub async fn authenticate<D: Directory>(
    config: &Config,
    directory: &D,
    request: &PageRequest<'_>,
) -> Result<Authentication, PortError> {
    let Some(development) = development_sign_in(config, request) else {
        return Ok(Authentication::Anonymous);
    };
    let presents_the_key = request
        .session_key
        .is_some_and(|presented| development.key().matches(presented.expose()));
    if !presents_the_key {
        return Ok(Authentication::Anonymous);
    }
    Ok(match directory.principal(development.user()).await? {
        Some(principal) => Authentication::SignedIn(principal),
        None => Authentication::DevelopmentUserMissing,
    })
}
