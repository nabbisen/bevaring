//! What the pipeline needs to know about a request, and nothing more.

use bevaring_ui::links::{LOCALE_PARAMETER, SIGN_IN_KEY_PARAMETER};
use http::Method;
use http::header::{ACCEPT_LANGUAGE, CONTENT_LENGTH, CONTENT_TYPE, COOKIE, HOST};
use http::request::Parts;

use crate::locale::LOCALE_COOKIE;
use crate::secret::Secret;
use crate::session::{SessionToken, cookie_name};

#[cfg(test)]
mod tests;

/// The field by which a browser says what site a request comes from.
const SEC_FETCH_SITE: &str = "sec-fetch-site";

/// What a browser names the body of a form, as this service reads one.
const FORM_CONTENT: &[u8] = b"application/x-www-form-urlencoded";

/// How long a body is, as the request states it. This is a claim: the body
/// is counted while it is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatedLength {
    /// The request states no length.
    Unsaid,
    /// It states this number. One too large to hold is held as the largest.
    Number(u64),
    /// It states something that is no number, or states it twice.
    NotANumber,
}

/// The head of a request.
///
/// The body is not part of it: it is read only after the head is admitted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRequest<'a> {
    /// The method.
    pub method: &'a Method,
    /// The host the request was sent to, without a port.
    pub host: Option<&'a str>,
    /// The port the request was sent to, when its address names one.
    pub port: Option<u16>,
    /// The path.
    pub path: &'a str,
    /// The language the request asks for explicitly, as it was written.
    pub locale_query: Option<String>,
    /// The language a previous response remembered, as it was written.
    pub locale_cookie: Option<&'a str>,
    /// The languages the browser prefers.
    pub accept_language: Option<&'a str>,
    /// The key a link to development sign-in carries, as it was written.
    pub sign_in_key: Option<Secret<String>>,
    /// The session token in the cookie of the request's port.
    pub session: Option<SessionToken>,
    /// Whether the browser says that the request comes from another origin,
    /// or from none: `Sec-Fetch-Site` with any value but `same-origin`, or
    /// more than one such field.
    pub cross_site: bool,
    /// Whether `Content-Type` names the body of a form, by the value up to its
    /// first `;`. The runtime hands over repeated fields as one, joined with
    /// `, `: a second field behind a parameter is therefore not seen.
    pub form_content: bool,
    /// How long the request says its body is.
    pub stated_length: StatedLength,
}

/// A request whose head could not be read: its method, its address or one
/// of its header fields is not what HTTP allows.
///
/// Nothing of such a request is used except its method, as the runtime
/// names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnreadableRequest<'a> {
    /// The method, as the runtime names it.
    pub method: &'a str,
}

impl<'a> PageRequest<'a> {
    /// Reads the head of an HTTP request.
    #[must_use]
    pub fn from_parts(parts: &'a Parts) -> Self {
        let header = |name| {
            parts
                .headers
                .get(name)
                .and_then(|value| value.to_str().ok())
        };
        // The address names the host and the port. A request whose address
        // is a path alone leaves both to the `Host` header.
        let (host, port) = match parts.uri.host() {
            Some(host) => (Some(host), parts.uri.port_u16()),
            None => match header(HOST).and_then(authority_of) {
                Some((host, port)) => (Some(host), port),
                None => (None, None),
            },
        };
        // The first value of a repeated parameter counts.
        let parameter = |wanted: &str| {
            parts.uri.query().and_then(|query| {
                form_urlencoded::parse(query.as_bytes())
                    .find(|(name, _)| name == wanted)
                    .map(|(_, value)| value.into_owned())
            })
        };
        // A header map may hold several `Cookie` fields. The runtime hands
        // over one.
        let cookie = |wanted: &str| {
            parts
                .headers
                .get_all(COOKIE)
                .iter()
                .find_map(|value| cookie_value(value.as_bytes(), wanted))
        };
        // A field is judged only when there is one of it.
        let only = |name| {
            let mut values = parts.headers.get_all(name).iter();
            (values.next(), values.next())
        };
        let cross_site = match only(SEC_FETCH_SITE) {
            (None, _) => false,
            (Some(value), None) => value.as_bytes() != b"same-origin",
            (Some(_), Some(_)) => true,
        };
        let form_content = match only(CONTENT_TYPE.as_str()) {
            (Some(value), None) => names_a_form(value.as_bytes()),
            _ => false,
        };
        let stated_length = match only(CONTENT_LENGTH.as_str()) {
            (None, _) => StatedLength::Unsaid,
            (Some(value), None) => length_of(value.as_bytes()),
            (Some(_), Some(_)) => StatedLength::NotANumber,
        };
        Self {
            method: &parts.method,
            host,
            port,
            path: parts.uri.path(),
            locale_query: parameter(LOCALE_PARAMETER),
            locale_cookie: cookie(LOCALE_COOKIE),
            accept_language: header(ACCEPT_LANGUAGE),
            sign_in_key: parameter(SIGN_IN_KEY_PARAMETER).map(Secret::new),
            session: cookie(&cookie_name(port)).and_then(SessionToken::from_cookie),
            cross_site,
            form_content,
            stated_length,
        }
    }
}

/// Whether a `Content-Type` value names the body of a form. Its parameters,
/// after the first `;`, are not read.
fn names_a_form(value: &[u8]) -> bool {
    let named = value.split(|byte| *byte == b';').next().unwrap_or_default();
    let mut named = named;
    while let [b' ', rest @ ..] = named {
        named = rest;
    }
    while let [rest @ .., b' '] = named {
        named = rest;
    }
    named.eq_ignore_ascii_case(FORM_CONTENT)
}

/// Reads a `Content-Length` value: a number is one or more of the digits
/// `0` to `9` and nothing else.
fn length_of(value: &[u8]) -> StatedLength {
    if value.is_empty() || !value.iter().all(u8::is_ascii_digit) {
        return StatedLength::NotANumber;
    }
    StatedLength::Number(value.iter().fold(0_u64, |number, digit| {
        number
            .saturating_mul(10)
            .saturating_add(u64::from(digit - b'0'))
    }))
}

/// The host and the port of a `Host` header value. `None` when the value
/// is not a host with an optional port number.
fn authority_of(authority: &str) -> Option<(&str, Option<u16>)> {
    let (host, port) = if authority.starts_with('[') {
        // An IPv6 address is in brackets, and only a colon after the
        // closing bracket starts a port.
        let end = authority.find(']')?;
        let (host, rest) = authority.split_at_checked(end + 1)?;
        match rest.strip_prefix(':') {
            Some(port) => (host, Some(port)),
            None if rest.is_empty() => (host, None),
            None => return None,
        }
    } else {
        match authority.rsplit_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        }
    };
    let port = match port {
        // A colon without a number is allowed and names no port.
        None | Some("") => None,
        Some(digits) if digits.bytes().all(|byte| byte.is_ascii_digit()) => {
            Some(digits.parse::<u16>().ok()?)
        }
        Some(_) => return None,
    };
    (!host.is_empty()).then_some((host, port))
}

/// The value of one cookie in a `Cookie` header.
///
/// The header is read as bytes: another cookie may hold bytes that are no
/// text, and that is no reason to lose this one.
fn cookie_value<'a>(header: &'a [u8], name: &str) -> Option<&'a str> {
    header.split(|byte| *byte == b';').find_map(|pair| {
        let mut halves = pair.trim_ascii().splitn(2, |byte| *byte == b'=');
        let key = halves.next()?;
        let value = halves.next()?;
        (key == name.as_bytes())
            .then(|| core::str::from_utf8(value).ok())
            .flatten()
    })
}
