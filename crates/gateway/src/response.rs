//! The response to a page request, and the headers every response carries.

use http::header::{self, HeaderName, HeaderValue};
use http::{Response, StatusCode};

use crate::config::Environment;
use crate::locale::{self, LocaleDecision};
use crate::secret::Secret;

#[cfg(test)]
mod tests;

/// The content security policy of every page.
///
/// Nothing is allowed by default. Styles and images come from this site
/// only; there is no script, no inline style, no frame, and no form target
/// outside this site.
pub const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; style-src 'self'; img-src 'self'; \
     form-action 'self'; base-uri 'none'; frame-ancestors 'none'";

/// The browser features that pages switch off.
const PERMISSIONS_POLICY: &str = "accelerometer=(), camera=(), geolocation=(), gyroscope=(), \
     magnetometer=(), microphone=(), payment=(), usb=()";

/// The methods the server answers.
pub const SERVER_METHODS: &str = "GET, HEAD, POST";

/// The methods a page accepts.
pub const PAGE_METHODS: &str = "GET, HEAD";

/// The headers that are the same on every response.
fn fixed_headers() -> [(HeaderName, &'static str); 11] {
    [
        (header::CONTENT_TYPE, "text/html; charset=utf-8"),
        // Pages show a tenant's data to one person. Nothing may keep a copy.
        (header::CACHE_CONTROL, "no-store"),
        (header::CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::X_FRAME_OPTIONS, "DENY"),
        // Addresses contain the name of a tenant and are told to no other site.
        (header::REFERRER_POLICY, "no-referrer"),
        (
            HeaderName::from_static("cross-origin-opener-policy"),
            "same-origin",
        ),
        (
            HeaderName::from_static("cross-origin-resource-policy"),
            "same-origin",
        ),
        (
            HeaderName::from_static("permissions-policy"),
            PERMISSIONS_POLICY,
        ),
        (HeaderName::from_static("x-robots-tag"), "noindex, nofollow"),
        (header::VARY, "Accept-Language, Cookie"),
    ]
}

/// What a response is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// The status.
    pub status: StatusCode,
    /// The document.
    pub body: String,
    /// The language of the document, and whether to remember it.
    pub locale: LocaleDecision,
    /// Whether the request was a `HEAD` request, which gets no body.
    pub head_only: bool,
    /// Where a redirect leads: an address of this site.
    pub location: Option<String>,
    /// The methods that are accepted where this one was not, for a 405.
    pub allow: Option<&'static str>,
    /// The `Set-Cookie` value that signs the browser in. It holds a session
    /// token.
    pub sign_in_cookie: Option<Secret<String>>,
}

/// Builds the response.
///
/// `environment` is `None` when the configuration could not be read. The
/// response is then as strict as in a hosted environment.
#[must_use]
pub fn build(reply: Reply, environment: Option<Environment>) -> Response<String> {
    let hosted = environment != Some(Environment::Local);
    let body = if reply.head_only {
        String::new()
    } else {
        reply.body
    };
    let mut response = Response::new(body);
    *response.status_mut() = reply.status;

    let headers = response.headers_mut();
    for (name, value) in fixed_headers() {
        headers.insert(name, HeaderValue::from_static(value));
    }
    headers.insert(
        header::CONTENT_LANGUAGE,
        HeaderValue::from_static(reply.locale.locale.tag()),
    );
    if let Some(allow) = reply.allow {
        headers.insert(header::ALLOW, HeaderValue::from_static(allow));
    }
    // The values below are built from typed addresses, language tags, a
    // token and fixed text, so each is always a valid header value.
    if let Some(location) = reply.location.as_deref()
        && let Ok(value) = HeaderValue::from_str(location)
    {
        headers.insert(header::LOCATION, value);
    }
    if hosted {
        // Plain HTTP exists only on a developer's loopback address.
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000"),
        );
    }
    // A response can set both cookies, each in a header field of its own.
    if reply.locale.remember
        && let Ok(value) = HeaderValue::from_str(&locale::cookie(reply.locale.locale, hosted))
    {
        headers.append(header::SET_COOKIE, value);
    }
    if let Some(cookie) = reply.sign_in_cookie.as_ref()
        && let Ok(mut value) = HeaderValue::from_str(cookie.expose())
    {
        // The cookie holds a session token. A log or an error message that
        // prints the headers of a response must not show it.
        value.set_sensitive(true);
        headers.append(header::SET_COOKIE, value);
    }
    response
}
