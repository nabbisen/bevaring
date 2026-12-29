//! Locales and their negotiation.

#[cfg(test)]
mod tests;

/// A language the interface is available in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Locale {
    /// English.
    En,
    /// Japanese.
    Ja,
}

impl Locale {
    /// Every supported locale.
    pub const ALL: [Self; 2] = [Self::En, Self::Ja];

    /// The locale used when nothing else decides.
    pub const DEFAULT: Self = Self::En;

    /// The BCP 47 language tag, as it is written in the `lang` attribute.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ja => "ja",
        }
    }

    /// The name of the language in the language itself. It is shown as it
    /// is in every locale, so that a person finds their language without
    /// reading another.
    #[must_use]
    pub const fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ja => "日本語",
        }
    }

    /// The locale with exactly this tag.
    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|locale| locale.tag() == tag)
    }

    /// The locale that serves a language range of an `Accept-Language`
    /// header: the primary language subtag decides, without regard to case.
    fn from_language_range(range: &str) -> Option<Self> {
        let primary = range.split('-').next().unwrap_or(range);
        Self::ALL
            .into_iter()
            .find(|locale| locale.tag().eq_ignore_ascii_case(primary))
    }
}

/// The largest number of language ranges of a header that are considered.
const MAX_RANGES: usize = 16;

/// Chooses the locale of a response.
///
/// The order of precedence is: an explicit choice in the request (`query`),
/// a remembered choice (`cookie`), the browser's preferences
/// (`accept_language`, RFC 9110 section 12.5.4), and then `fallback`.
/// A value that names no supported locale is ignored, never an error.
#[must_use]
pub fn negotiate(
    query: Option<&str>,
    cookie: Option<&str>,
    accept_language: Option<&str>,
    fallback: Locale,
) -> Locale {
    query
        .and_then(Locale::from_tag)
        .or_else(|| cookie.and_then(Locale::from_tag))
        .or_else(|| accept_language.and_then(from_accept_language))
        .unwrap_or(fallback)
}

/// The supported locale with the highest quality value in the header. Among
/// equal quality values the first one wins.
fn from_accept_language(header: &str) -> Option<Locale> {
    let mut best: Option<(Locale, u16)> = None;
    for item in header.split(',').take(MAX_RANGES) {
        let mut parts = item.split(';');
        let range = parts.next().unwrap_or("").trim();
        let quality = parts.next().map_or(Some(1000), parse_quality);
        let (Some(locale), Some(quality)) = (Locale::from_language_range(range), quality) else {
            continue;
        };
        if quality > 0 && best.is_none_or(|(_, current)| quality > current) {
            best = Some((locale, quality));
        }
    }
    best.map(|(locale, _)| locale)
}

/// Parses a quality value (`q=0` to `q=1`, at most three decimals) into
/// thousandths. A malformed value disqualifies its range.
fn parse_quality(parameter: &str) -> Option<u16> {
    let value = parameter
        .trim()
        .strip_prefix("q=")
        .or_else(|| parameter.trim().strip_prefix("Q="))?;
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if fraction.len() > 3 || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let mut thousandths: u16 = match whole {
        "0" => 0,
        "1" => 1000,
        _ => return None,
    };
    let mut weight = 100;
    for digit in fraction.bytes() {
        thousandths += u16::from(digit - b'0') * weight;
        weight /= 10;
    }
    (thousandths <= 1000).then_some(thousandths)
}
