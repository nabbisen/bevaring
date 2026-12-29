//! Points in time.
//!
//! The model knows one kind of time: an instant in UTC with millisecond
//! precision. There are no local times in the domain or in storage; a time
//! zone is applied only when a time is shown to a person.

use core::fmt;
use core::time::Duration;

use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

#[cfg(test)]
mod tests;

/// The reason a text or a number is not a usable instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TimeError {
    /// The text is not an RFC 3339 date-time.
    #[error("not an RFC 3339 date-time")]
    NotRfc3339,
    /// The instant is outside the years 0000 to 9999.
    #[error("the instant is outside the supported range")]
    OutOfRange,
}

/// An instant in UTC with millisecond precision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(i64);

/// A calendar date and time of day in UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcDateTime {
    /// The year, from 0 to 9999.
    pub year: u16,
    /// The month, from 1 to 12.
    pub month: u8,
    /// The day of the month, from 1 to 31.
    pub day: u8,
    /// The hour, from 0 to 23.
    pub hour: u8,
    /// The minute, from 0 to 59.
    pub minute: u8,
    /// The second, from 0 to 59.
    pub second: u8,
}

impl UtcDateTime {
    /// The calendar date as `(year, month, day)`.
    #[must_use]
    pub const fn date(&self) -> (u16, u8, u8) {
        (self.year, self.month, self.day)
    }
}

impl fmt::Display for UtcDateTime {
    /// Writes the RFC 3339 form with second precision, for example
    /// `2026-12-29T09:30:00Z`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

const MILLIS_PER_SECOND: i128 = 1_000;
const NANOS_PER_MILLI: i128 = 1_000_000;

impl Timestamp {
    /// The instant that is `millis` milliseconds after the Unix epoch.
    #[must_use]
    pub const fn from_unix_millis(millis: i64) -> Self {
        Self(millis)
    }

    /// The number of milliseconds since the Unix epoch.
    #[must_use]
    pub const fn unix_millis(self) -> i64 {
        self.0
    }

    /// Parses an RFC 3339 date-time, with any offset, into an instant.
    /// Precision finer than a millisecond is dropped.
    ///
    /// # Errors
    ///
    /// Returns [`TimeError::NotRfc3339`] when the text is not an RFC 3339
    /// date-time.
    pub fn parse_rfc3339(text: &str) -> Result<Self, TimeError> {
        let parsed = OffsetDateTime::parse(text, &Rfc3339).map_err(|_| TimeError::NotRfc3339)?;
        let millis = parsed.unix_timestamp_nanos().div_euclid(NANOS_PER_MILLI);
        i64::try_from(millis)
            .map(Self)
            .map_err(|_| TimeError::OutOfRange)
    }

    /// The instant `duration` earlier, or the earliest instant when that
    /// cannot be represented.
    #[must_use]
    pub fn minus(self, duration: Duration) -> Self {
        Self(self.0.saturating_sub(saturating_millis(duration)))
    }

    /// The instant `duration` later, or the latest instant when that cannot
    /// be represented.
    #[must_use]
    pub fn plus(self, duration: Duration) -> Self {
        Self(self.0.saturating_add(saturating_millis(duration)))
    }

    /// The time from `earlier` to this instant, or zero when `earlier` is
    /// not earlier.
    #[must_use]
    pub fn since(self, earlier: Self) -> Duration {
        let millis = i128::from(self.0) - i128::from(earlier.0);
        u64::try_from(millis).map_or(Duration::ZERO, Duration::from_millis)
    }

    /// The calendar date and time of day in UTC.
    ///
    /// # Errors
    ///
    /// Returns [`TimeError::OutOfRange`] when the instant is outside the
    /// years 0000 to 9999.
    pub fn utc(self) -> Result<UtcDateTime, TimeError> {
        let nanos = i128::from(self.0) * NANOS_PER_MILLI;
        let value =
            OffsetDateTime::from_unix_timestamp_nanos(nanos).map_err(|_| TimeError::OutOfRange)?;
        let year = u16::try_from(value.year()).map_err(|_| TimeError::OutOfRange)?;
        if year > 9999 {
            return Err(TimeError::OutOfRange);
        }
        Ok(UtcDateTime {
            year,
            month: u8::from(value.month()),
            day: value.day(),
            hour: value.hour(),
            minute: value.minute(),
            second: value.second(),
        })
    }
}

/// A duration as whole milliseconds, limited to what an instant can hold.
fn saturating_millis(duration: Duration) -> i64 {
    let millis =
        i128::from(duration.as_secs()) * MILLIS_PER_SECOND + i128::from(duration.subsec_millis());
    i64::try_from(millis).unwrap_or(i64::MAX)
}

/// A number of whole days as a duration.
#[must_use]
pub const fn days(count: u32) -> Duration {
    Duration::from_secs(count as u64 * 86_400)
}

/// The number of whole days in a duration.
#[must_use]
pub const fn whole_days(duration: Duration) -> u64 {
    duration.as_secs() / 86_400
}
