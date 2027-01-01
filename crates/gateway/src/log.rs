//! The log entry of a request.
//!
//! One JSON object per request. It holds the correlation identifier, the
//! shape of the route and the outcome. It never holds a path, a query, a
//! header, a name, or anything else a request or a customer wrote.

use core::fmt::{self, Write as _};

#[cfg(test)]
mod tests;

/// What happened to a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The correlation identifier of the request. An error page shows the
    /// same value as its reference.
    pub reference: String,
    /// The method, when it is one the server answers; otherwise `OTHER`.
    pub method: &'static str,
    /// The shape of the route, or `unmatched`.
    pub route: &'static str,
    /// The status code of the response.
    pub status: u16,
    /// The outcome in one word.
    pub outcome: &'static str,
    /// The internal reason of a failure. It is written for operators and is
    /// never shown to the person who made the request.
    pub detail: Option<String>,
    /// How long the request took, in milliseconds.
    pub duration_ms: Option<u64>,
}

impl Record {
    /// Whether the entry reports a failure of the service.
    #[must_use]
    pub const fn is_failure(&self) -> bool {
        self.status >= 500
    }
}

/// Writes a text as a JSON string (RFC 8259, section 7).
fn write_json_string(formatter: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    formatter.write_char('"')?;
    for character in text.chars() {
        match character {
            '"' => formatter.write_str("\\\"")?,
            '\\' => formatter.write_str("\\\\")?,
            '\n' => formatter.write_str("\\n")?,
            '\r' => formatter.write_str("\\r")?,
            '\t' => formatter.write_str("\\t")?,
            control if u32::from(control) < 0x20 => {
                write!(formatter, "\\u{:04x}", u32::from(control))?;
            }
            other => formatter.write_char(other)?,
        }
    }
    formatter.write_char('"')
}

impl fmt::Display for Record {
    /// Writes the entry as one line of JSON.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("{\"event\":\"request\",\"reference\":")?;
        write_json_string(formatter, &self.reference)?;
        formatter.write_str(",\"method\":")?;
        write_json_string(formatter, self.method)?;
        formatter.write_str(",\"route\":")?;
        write_json_string(formatter, self.route)?;
        write!(formatter, ",\"status\":{}", self.status)?;
        formatter.write_str(",\"outcome\":")?;
        write_json_string(formatter, self.outcome)?;
        if let Some(detail) = &self.detail {
            formatter.write_str(",\"detail\":")?;
            write_json_string(formatter, detail)?;
        }
        if let Some(duration) = self.duration_ms {
            write!(formatter, ",\"duration_ms\":{duration}")?;
        }
        formatter.write_char('}')
    }
}
