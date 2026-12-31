//! Typed identifiers.
//!
//! Every kind of record has its own identifier type, so that an account
//! identifier cannot be passed where a ticket identifier is expected.
//! Identifiers are UUIDs (RFC 9562) and have exactly one textual form: the
//! lowercase hyphenated one. A second spelling of the same identifier is
//! rejected, so that one record has one address.

use core::fmt;
use core::str::FromStr;

use uuid::Uuid;

#[cfg(test)]
mod tests;

/// The reason a text is not a valid identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum IdError {
    /// The text is not a UUID in lowercase hyphenated form.
    #[error("not a UUID in lowercase hyphenated form")]
    NotCanonicalUuid,
    /// The text is not a valid tenant slug.
    #[error("not a valid tenant slug")]
    InvalidSlug,
}

/// Parses a UUID that is written in lowercase hyphenated form.
fn parse_canonical(text: &str) -> Result<Uuid, IdError> {
    let value = Uuid::try_parse(text).map_err(|_| IdError::NotCanonicalUuid)?;
    let mut buffer = Uuid::encode_buffer();
    if value.as_hyphenated().encode_lower(&mut buffer) == text {
        Ok(value)
    } else {
        Err(IdError::NotCanonicalUuid)
    }
}

macro_rules! record_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(Uuid);

        impl $name {
            /// Wraps a UUID.
            #[must_use]
            pub const fn from_uuid(value: Uuid) -> Self {
                Self(value)
            }

            /// The UUID.
            #[must_use]
            pub const fn as_uuid(&self) -> Uuid {
                self.0
            }
        }

        impl FromStr for $name {
            type Err = IdError;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                parse_canonical(text).map(Self)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(self.0.as_hyphenated(), formatter)
            }
        }
    };
}

record_id!(
    /// Identifies a tenant: one customer organization of Bevaring.
    TenantId
);
record_id!(
    /// Identifies a user: a person's identity in Bevaring.
    UserId
);
record_id!(
    /// Identifies a customer account of a tenant.
    AccountId
);
record_id!(
    /// Identifies a source of evidence of a tenant.
    SourceId
);
record_id!(
    /// Identifies a support ticket.
    TicketId
);
record_id!(
    /// Identifies a touchpoint.
    TouchpointId
);
record_id!(
    /// Identifies a session: one sign-in of one person, until it ends.
    SessionId
);
record_id!(
    /// Identifies an audit event.
    AuditEventId
);
record_id!(
    /// The reference of one request: what an audit event records of the
    /// request that asked for its change.
    RequestReference
);

/// The short name that addresses a tenant in a URL.
///
/// A slug is 3 to 40 characters long, consists of lowercase ASCII letters,
/// digits and hyphens, starts with a letter, does not end with a hyphen and
/// contains no two hyphens in a row.
///
/// A slug is a public selector. Knowing it grants nothing: access to a
/// tenant comes only from a membership (see [`crate::access`]).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TenantSlug(String);

impl TenantSlug {
    /// The shortest slug, in characters.
    pub const MIN_LENGTH: usize = 3;
    /// The longest slug, in characters.
    pub const MAX_LENGTH: usize = 40;

    /// The slug as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for TenantSlug {
    type Err = IdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let length = text.len();
        if !(Self::MIN_LENGTH..=Self::MAX_LENGTH).contains(&length) {
            return Err(IdError::InvalidSlug);
        }
        let mut previous = '-';
        for (index, character) in text.chars().enumerate() {
            let allowed = match character {
                'a'..='z' => true,
                '0'..='9' => index > 0,
                '-' => previous != '-',
                _ => false,
            };
            if !allowed {
                return Err(IdError::InvalidSlug);
            }
            previous = character;
        }
        if previous == '-' {
            return Err(IdError::InvalidSlug);
        }
        Ok(Self(text.to_owned()))
    }
}

impl fmt::Display for TenantSlug {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
