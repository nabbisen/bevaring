//! The body of a `POST`: how much of it is read, and the reader of a form.
//!
//! The reader is strict. A body that a browser does not send for a form is
//! refused, and not repaired: nothing is replaced and nothing is dropped.

use core::fmt;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

/// The most bytes a body may have.
pub const BODY_LIMIT: usize = 16_384;

/// The bytes of a body, as far as they are read.
///
/// A length that a request states is a claim. This count is the control: a
/// body is read piece by piece, and no further piece is asked for once more
/// than [`BODY_LIMIT`] bytes are held. A body may hold a key, so the `Debug`
/// form shows the number of bytes and none of them.
#[derive(Default)]
pub struct BodyCount {
    bytes: Vec<u8>,
}

impl BodyCount {
    /// A body of which nothing is read yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes the next piece of the body. `true`: ask for another piece.
    /// `false`: enough, the body is over the limit.
    ///
    /// One byte more than the limit is kept, which is what says that the
    /// body is over it. Once it is, nothing more is taken.
    #[must_use]
    pub fn take(&mut self, piece: &[u8]) -> bool {
        let room = (BODY_LIMIT + 1).saturating_sub(self.bytes.len());
        self.bytes
            .extend_from_slice(piece.get(..room).unwrap_or(piece));
        self.bytes.len() <= BODY_LIMIT
    }

    /// What was read.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl fmt::Debug for BodyCount {
    /// Never shows a byte.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "BodyCount({} bytes)", self.bytes.len())
    }
}

/// The fields of a form, by their names.
///
/// A value may be a key, so the `Debug` form shows the number of fields and
/// no name and no value.
pub struct Form {
    fields: BTreeMap<String, String>,
}

impl Form {
    /// Reads a body.
    ///
    /// The body is empty, or it is pairs with one `&` between two of them. A
    /// pair is a name, one `=`, and a value. The name is not empty; the value
    /// may be. In a name and in a value, `+` is a space, and `%` with two
    /// hexadecimal digits is the byte they name. After that decoding each
    /// name and each value is UTF-8, and no name comes twice.
    ///
    /// `None` for everything else.
    #[must_use]
    pub fn parse(body: &[u8]) -> Option<Self> {
        let mut fields = BTreeMap::new();
        if !body.is_empty() {
            for pair in body.split(|byte| *byte == b'&') {
                let mut halves = pair.split(|byte| *byte == b'=');
                let (Some(name), Some(value), None) = (halves.next(), halves.next(), halves.next())
                else {
                    return None;
                };
                let name = decode(name)?;
                let value = decode(value)?;
                if name.is_empty() || fields.insert(name, value).is_some() {
                    return None;
                }
            }
        }
        Some(Self { fields })
    }

    /// The value of the field with this name.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields.get(name).map(String::as_str)
    }

    /// Whether the form holds a field whose name is not among `known`.
    #[must_use]
    pub fn holds_other_than(&self, known: &[&str]) -> bool {
        self.fields
            .keys()
            .any(|name| !known.contains(&name.as_str()))
    }
}

impl fmt::Debug for Form {
    /// Never shows a name or a value.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Form({} fields)", self.fields.len())
    }
}

/// A name or a value as it was meant. `None` when a `%` is not followed by
/// two hexadecimal digits, or when the bytes are not UTF-8.
fn decode(written: &[u8]) -> Option<String> {
    let digit = |byte: Option<u8>| char::from(byte?).to_digit(16);
    let mut bytes = Vec::with_capacity(written.len());
    let mut rest = written.iter().copied();
    while let Some(byte) = rest.next() {
        bytes.push(match byte {
            b'+' => b' ',
            b'%' => {
                let high = digit(rest.next())?;
                let low = digit(rest.next())?;
                u8::try_from(high * 16 + low).ok()?
            }
            other => other,
        });
    }
    String::from_utf8(bytes).ok()
}
