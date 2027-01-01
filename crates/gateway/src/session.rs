//! The session token, the digest it is looked up by, and its cookie.
//!
//! The browser holds the token, in a cookie, and nothing else holds it. The
//! database holds the digest, which is computed with a key and does not lead
//! back to the token
//! (`docs/src/adr/0014-sessions-on-the-server.md`).

use core::fmt::{self, Write as _};

use bevaring_core::session::{TokenDigest, TokenDigestError};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use crate::config::DevelopmentKey;
use crate::secret::Secret;

#[cfg(test)]
mod tests;

/// The name of the cookie of a session, for a server that is addressed
/// without a port. See [`cookie_name`].
pub const SESSION_COOKIE: &str = "bevaring_session";

/// What the message of a token digest begins with: what the digest is for,
/// and a zero byte that ends it.
const DIGEST_CONTEXT: &[u8] = b"bevaring.session.v1\0";

/// The name of the cookie of a session, for the server on `port`.
///
/// A browser keeps cookies by host, not by port: two local servers on the
/// same host see each other's cookies, and a cookie of one name would let
/// the second sign-in end the first. With the port in the name, each server
/// has a cookie of its own.
///
/// The port is the one the request names. A request that names another port
/// is asked for another cookie.
#[must_use]
pub fn cookie_name(port: Option<u16>) -> String {
    match port {
        Some(port) => format!("{SESSION_COOKIE}_{port}"),
        None => SESSION_COOKIE.to_owned(),
    }
}

/// The secret that proves a session: 32 bytes from the random source of the
/// runtime.
///
/// A cookie writes it as 64 characters of `0` to `9` and `a` to `f`, and
/// [`SessionToken::set_cookie`] is the only way to that text. The token has
/// no `Display`, and its `Debug` form shows nothing of it.
#[derive(Clone, Copy)]
pub struct SessionToken([u8; Self::BYTES]);

impl SessionToken {
    /// The number of bytes of a token.
    pub const BYTES: usize = 32;

    /// A token of these bytes.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; Self::BYTES]) -> Self {
        Self(bytes)
    }

    /// Reads what a cookie holds. `None` for every text but 64 characters of
    /// `0` to `9` and `a` to `f`, so that one token has one text.
    #[must_use]
    pub fn from_cookie(text: &str) -> Option<Self> {
        let digits = text.as_bytes();
        if digits.len() != 2 * Self::BYTES {
            return None;
        }
        let nibble = |digit: u8| match digit {
            b'0'..=b'9' => Some(digit - b'0'),
            b'a'..=b'f' => Some(digit - b'a' + 10),
            _ => None,
        };
        let mut token = [0; Self::BYTES];
        // The length is even: every digit is in a pair.
        let (pairs, _) = digits.as_chunks::<2>();
        for (byte, &[high, low]) in token.iter_mut().zip(pairs) {
            *byte = (nibble(high)? << 4) | nibble(low)?;
        }
        Some(Self(token))
    }

    /// The `Set-Cookie` value that signs a browser in with this token, at the
    /// server on `port`.
    ///
    /// The cookie states no lifetime, so that it ends with the browser
    /// session. It is not marked `Secure`, because the local environment is
    /// served over plain HTTP on a loopback address, and it exists in no
    /// other environment.
    #[must_use]
    pub fn set_cookie(&self, port: Option<u16>) -> Secret<String> {
        Secret::new(format!(
            "{}={}; Path=/; HttpOnly; SameSite=Lax",
            cookie_name(port),
            hexadecimal(&self.0)
        ))
    }

    /// The digest the session of this token is looked up by: HMAC-SHA-256,
    /// with the key of the run as its key, of `bevaring.session.v1`, a zero
    /// byte and the 32 bytes of the token.
    ///
    /// A session therefore lives no longer than the run that started it: the
    /// next run has another key, and computes another digest for the same
    /// token.
    ///
    /// # Errors
    ///
    /// Returns [`TokenDigestError`] when no digest comes of it. HMAC takes a
    /// key of every length and gives 32 bytes, so this is not expected; it is
    /// returned rather than assumed.
    pub fn digest(&self, key: &DevelopmentKey) -> Result<TokenDigest, TokenDigestError> {
        let mut mac = Hmac::<Sha256>::new_from_slice(key.expose().as_bytes())
            .map_err(|_| TokenDigestError)?;
        mac.update(DIGEST_CONTEXT);
        mac.update(&self.0);
        hexadecimal(&mac.finalize().into_bytes()).parse()
    }
}

impl PartialEq for SessionToken {
    /// Compares every byte, whatever the earlier ones were.
    fn eq(&self, other: &Self) -> bool {
        self.0
            .iter()
            .zip(other.0)
            .fold(0_u8, |difference, (a, b)| difference | (a ^ b))
            == 0
    }
}

impl Eq for SessionToken {}

impl fmt::Debug for SessionToken {
    /// Never shows the token.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SessionToken(..)")
    }
}

/// Bytes as text: two characters of `0` to `9` and `a` to `f` for each.
fn hexadecimal(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(2 * bytes.len());
    for byte in bytes {
        // Writing to a `String` does not fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}
