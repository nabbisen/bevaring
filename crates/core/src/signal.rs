//! Signals: observations derived from evidence by versioned rules.
//!
//! A rule is a pure function. Given the same evidence, the same parameters
//! and the same instant, it returns the same result, and the result names
//! every piece of evidence it used. A rule never claims anything about a
//! period for which it has no data.

use core::time::Duration;

use crate::time::Timestamp;

pub mod support_backlog;

#[cfg(test)]
mod tests;

/// The rule that produced a result, and its version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuleRef {
    /// The stable name of the rule.
    pub key: &'static str,
    /// The version of the rule. It increases whenever the meaning of the
    /// result changes.
    pub version: u32,
}

/// Why a rule could not be evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NotEvaluableReason {
    /// The tenant has no source of support data, or the source has never
    /// delivered.
    NoSupportData,
}

/// How recent the data behind a result is.
///
/// The **evidence horizon** is the instant at which the source last
/// delivered data. A result says nothing about the time after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Freshness {
    /// The evidence horizon is within the freshness limit.
    Fresh {
        /// The evidence horizon.
        horizon: Timestamp,
    },
    /// The evidence horizon is older than the freshness limit. The result
    /// may be out of date and is always shown with a warning.
    Stale {
        /// The evidence horizon.
        horizon: Timestamp,
        /// The time between the horizon and the evaluation.
        age: Duration,
    },
}

impl Freshness {
    /// Classifies the horizon against the limit, at the instant of
    /// evaluation. A horizon after the evaluation counts as fresh.
    #[must_use]
    pub fn at(evaluated_at: Timestamp, horizon: Timestamp, limit: Duration) -> Self {
        let age = evaluated_at.since(horizon);
        if age > limit {
            Self::Stale { horizon, age }
        } else {
            Self::Fresh { horizon }
        }
    }

    /// The evidence horizon.
    #[must_use]
    pub const fn horizon(&self) -> Timestamp {
        match self {
            Self::Fresh { horizon } | Self::Stale { horizon, .. } => *horizon,
        }
    }

    /// Whether the data is stale.
    #[must_use]
    pub const fn is_stale(&self) -> bool {
        matches!(self, Self::Stale { .. })
    }
}
