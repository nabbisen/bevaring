//! The language of a response.

use bevaring_i18n::{Locale, negotiate};

use crate::request::PageRequest;

#[cfg(test)]
mod tests;

/// The name of the cookie that remembers the language a person chose. It
/// holds a language tag and nothing else.
pub const LOCALE_COOKIE: &str = "bevaring_locale";

/// How long the choice is remembered, in seconds: one year.
const LOCALE_COOKIE_MAX_AGE: u32 = 31_536_000;

/// The language of a response, and whether to remember it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocaleDecision {
    /// The language.
    pub locale: Locale,
    /// Whether the request chose the language explicitly. Only then is the
    /// choice remembered.
    pub remember: bool,
}

/// Decides the language of the response to a request: an explicit choice
/// in the address, then a remembered choice, then the browser's
/// preferences, then English.
#[must_use]
pub fn decide(request: &PageRequest<'_>) -> LocaleDecision {
    let query = request.locale_query.as_deref();
    let locale = negotiate(
        query,
        request.locale_cookie,
        request.accept_language,
        Locale::DEFAULT,
    );
    LocaleDecision {
        locale,
        remember: query.and_then(Locale::from_tag).is_some(),
    }
}

/// The `Set-Cookie` value that remembers a language.
///
/// `secure` restricts the cookie to HTTPS. It is left out only in the local
/// environment, which is served over plain HTTP on a loopback address.
#[must_use]
pub fn cookie(locale: Locale, secure: bool) -> String {
    let secure = if secure { "; Secure" } else { "" };
    format!(
        "{LOCALE_COOKIE}={}; Path=/; Max-Age={LOCALE_COOKIE_MAX_AGE}; SameSite=Lax; HttpOnly{secure}",
        locale.tag()
    )
}
