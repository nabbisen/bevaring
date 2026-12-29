//! Texts that are never printed.

use core::fmt;

#[cfg(test)]
mod tests;

/// A text that is, or may be, a secret: the key of development sign-in, or
/// what a request presents in its place.
///
/// Its `Debug` form never shows the text, so that no log entry, no error
/// message and no failed assertion carries a key by accident. The text is
/// read with [`Secret::expose`], which names the place where a secret is
/// handled. There is no other way to it.
///
/// Two secrets are compared like [`same`] compares two texts.
#[derive(Clone, Copy)]
pub struct Secret<T>(T);

impl<T: AsRef<str>> Secret<T> {
    /// Marks a text as a secret.
    #[must_use]
    pub const fn new(text: T) -> Self {
        Self(text)
    }

    /// The text itself.
    #[must_use]
    pub fn expose(&self) -> &str {
        self.0.as_ref()
    }
}

impl<T: AsRef<str>, U: AsRef<str>> PartialEq<Secret<U>> for Secret<T> {
    fn eq(&self, other: &Secret<U>) -> bool {
        same(self.expose(), other.expose())
    }
}

impl<T: AsRef<str>> Eq for Secret<T> {}

impl<T> fmt::Debug for Secret<T> {
    /// Never shows the text.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret(..)")
    }
}

/// Whether two texts are the same.
///
/// Every byte is compared, whatever the earlier ones were, so the time the
/// comparison takes says nothing about how much of a guess was right. It
/// does say whether the lengths differ.
#[must_use]
pub fn same(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .fold(0_u8, |difference, (a, b)| difference | (a ^ b))
            == 0
}
