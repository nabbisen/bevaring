//! Sessions: what signing in creates.
//!
//! A session belongs to one person, lives until it expires or is ended, and
//! is found by the digest of its token. The token itself is stored nowhere.

use core::fmt;
use core::str::FromStr;
use core::time::Duration;

#[cfg(test)]
mod tests;

/// How long a session lives from the instant it starts: twelve hours.
///
/// That is a working day without signing in twice, and an end by the next
/// morning for a session that was forgotten. The server holds the lifetime;
/// the cookie of a session states none.
pub const SESSION_LIFETIME: Duration = Duration::from_secs(12 * 60 * 60);

/// The reason a text is not a token digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not 64 characters of 0 to 9 and a to f")]
pub struct TokenDigestError;

/// The digest of a session token, as it is stored: 64 characters of `0` to
/// `9` and `a` to `f`.
///
/// It is not a secret and may be printed: it does not lead back to a
/// session token.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TokenDigest(String);

impl TokenDigest {
    /// The number of characters, and of bytes, of a digest.
    pub const LENGTH: usize = 64;

    /// The digest as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for TokenDigest {
    type Err = TokenDigestError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let hexadecimal = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
        if text.len() == Self::LENGTH && text.bytes().all(hexadecimal) {
            Ok(Self(text.to_owned()))
        } else {
            Err(TokenDigestError)
        }
    }
}

impl fmt::Display for TokenDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// How a person signed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SignInMethod {
    /// Development sign-in: no credential of a person, for a run on the
    /// developer's own machine.
    Development,
}

impl SignInMethod {
    /// Every method of signing in.
    pub const ALL: [Self; 1] = [Self::Development];

    /// The stable name of the method, as it is stored.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Development => "development",
        }
    }
}
