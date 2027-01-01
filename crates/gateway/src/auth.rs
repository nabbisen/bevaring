//! Authentication: finding out who is asking, and the sign-in of the local
//! development environment.
//!
//! This version has one way to sign in, and it is for development only.
//! Real sign-in, as an OpenID Connect relying party, is designed in
//! ADR 0007 and replaces nothing here: it is added next to it.
//!
//! # Development sign-in
//!
//! The tool that starts the local server makes a key for that one run and
//! prints a link that carries it. Opening the link shows a page with one
//! button. Pressing it sends the key back with a `POST`, and the server
//! starts a session for the configured development user. From then on the
//! browser holds the token of that session in a cookie
//! (`docs/src/adr/0014-sessions-on-the-server.md`).
//!
//! For the link and for the button all of these must hold:
//!
//! 1. the environment is `local`;
//! 2. development sign-in is configured, with a user and a key;
//! 3. the request was sent to a loopback host; and
//! 4. the request presents the key.
//!
//! For every later request, conditions 1 to 3 hold, and the cookie of the
//! port holds the token of a session that lives, of a user who is active.
//! The digest a session is looked up by is computed with the key of the
//! run, so a session ends at the latest with the server that started it.
//!
//! **The key is what a page on another site cannot have.** A page in the
//! developer's browser can reach a server on the loopback address, and
//! under the local runtime a client can make a Worker see any address and
//! any `Host` header it likes, so conditions 1 to 3 do not tell the
//! developer's own browser from such a page. The key does: without it no
//! session starts. And a `POST` that a browser says comes from another
//! origin is refused before anything of it is read.
//!
//! The cookie does not tell the servers of one host apart. A browser sends
//! it to every server on the same loopback address, whatever the port. Such
//! a server therefore receives a session token, not the key, and can use it
//! for as long as the session lives. It can also set a cookie of this name
//! that opens nothing, which signs the person out until the browser's
//! cookies of that host are cleared.
//!
//! Condition 3 guards against a different mistake: publishing a local
//! server under another name, for example through a tunnel. Condition 1
//! rests on a rule of the project and on nothing the Worker can check: a
//! hosted environment is given a name of its own, and only the
//! configuration of a developer's machine says `local`. The conditions
//! do not depend on each other, so a mistake in one is caught by another.

use core::net::{Ipv4Addr, Ipv6Addr};

use bevaring_backend::ports::{ChangeStamp, Directory, PortError, Replacement, SessionStart};
use bevaring_core::access::Principal;
use bevaring_core::id::{AuditEventId, RequestReference, SessionId};
use bevaring_core::session::{SESSION_LIFETIME, SignInMethod, TokenDigest};
use bevaring_core::time::Timestamp;

use crate::config::{Config, DevelopmentSignIn};
use crate::request::PageRequest;
use crate::session::SessionToken;

#[cfg(test)]
mod tests;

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

/// The development sign-in this request may use because it presents the key:
/// all four conditions of the module documentation.
///
/// `presented` is what the request gives as the key: a parameter of its
/// address, or a field of its form.
#[must_use]
pub fn presenting_the_key<'a>(
    config: &'a Config,
    request: &PageRequest<'_>,
    presented: Option<&str>,
) -> Option<&'a DevelopmentSignIn> {
    development_sign_in(config, request)
        .filter(|development| presented.is_some_and(|key| development.key().matches(key)))
}

/// The digest of a session token under the key of this run.
fn digest(token: SessionToken, development: &DevelopmentSignIn) -> Result<TokenDigest, PortError> {
    token.digest(development.key()).map_err(|_| {
        PortError::InvalidRecord("the digest of a session token could not be computed".to_owned())
    })
}

/// Resolves who makes a request at the instant `now`: the user of the
/// session whose token the request's cookie holds. `None`: nobody.
///
/// Nothing is looked up for a request without a well-formed cookie, and
/// nothing for a request that may not use development sign-in.
///
/// # Errors
///
/// Returns a [`PortError`] when the directory cannot be read.
pub async fn authenticate<D: Directory>(
    config: &Config,
    directory: &D,
    request: &PageRequest<'_>,
    now: Timestamp,
) -> Result<Option<Principal>, PortError> {
    let Some(development) = development_sign_in(config, request) else {
        return Ok(None);
    };
    let Some(token) = request.session else {
        return Ok(None);
    };
    let Some(user) = directory
        .session_user(&digest(token, development)?, now)
        .await?
    else {
        return Ok(None);
    };
    directory.principal(user).await
}

/// What a sign-in is made of that is new for each request.
#[derive(Debug, Clone, Copy)]
pub struct NewSession {
    /// The token of the session.
    pub token: SessionToken,
    /// The identifier of the session.
    pub session: SessionId,
    /// The identifier of the audit event of the session that starts.
    pub started: AuditEventId,
    /// The identifier of the audit event of the session it replaces, if the
    /// request holds one.
    pub ended: AuditEventId,
}

/// The change by which the development user signs in.
///
/// It replaces the session of the token that the request's cookie holds,
/// whether that session lives or not: the change itself asks.
///
/// # Errors
///
/// Returns a [`PortError`] when a token has no digest.
pub fn session_start(
    development: &DevelopmentSignIn,
    request: &PageRequest<'_>,
    new: &NewSession,
    now: Timestamp,
    reference: RequestReference,
) -> Result<SessionStart, PortError> {
    let replaces = match request.session {
        Some(held) => Some(Replacement {
            digest: digest(held, development)?,
            event: new.ended,
        }),
        None => None,
    };
    Ok(SessionStart {
        user: development.user(),
        method: SignInMethod::Development,
        session: new.session,
        digest: digest(new.token, development)?,
        expires_at: now.plus(SESSION_LIFETIME),
        stamp: ChangeStamp {
            at: now,
            event: new.started,
            reference,
        },
        replaces,
    })
}
