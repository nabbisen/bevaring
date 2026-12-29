//! The first signal rule: an increase in unresolved high-priority support
//! issues.
//!
//! **Key:** `support.unresolved_high_priority_increase`, **version 1**.
//!
//! Let `T` be the instant of evaluation, `H` the evidence horizon (when
//! support data was last received) and `W` the length of the window.
//!
//! - The data is observed at `O = min(T, H)`, the *instant of
//!   observation*: the latest instant the data says anything about. The
//!   window is the period from `O − W` to `O`.
//! - A ticket is *high-priority* when its recorded priority is `high` or
//!   `urgent`.
//! - A ticket is *open at* an instant when it was opened at or before it
//!   and is not resolved, or was resolved after it.
//! - `open_at_end` counts the high-priority tickets of the account open at
//!   `O`; `open_at_start` counts those open at `O − W`.
//!
//! The signal is **raised** when
//! `open_at_end − open_at_start ≥ min_increase` and
//! `open_at_end ≥ min_open`. It is **not evaluable** when the tenant has
//! no support data at all: the absence of data is not an observation.
//!
//! What the rule finds depends on the data and on `O`, and on nothing
//! else. While no data arrives, the passing of time changes how fresh a
//! result is and never what it says: a signal neither lapses nor appears
//! because a source stopped delivering.
//!
//! This is a working definition. Its usefulness is validated with a design
//! partner, not assumed.

use core::time::Duration;

use crate::evidence::SupportTicket;
use crate::id::{AccountId, TicketId};
use crate::signal::{Freshness, NotEvaluableReason, RuleRef};
use crate::time::{Timestamp, days};

#[cfg(test)]
mod tests;

/// This rule and its version.
pub const RULE: RuleRef = RuleRef {
    key: "support.unresolved_high_priority_increase",
    version: 1,
};

/// The parameters of the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Parameters {
    /// The period that is compared.
    pub window: Duration,
    /// The smallest growth of open tickets that counts.
    pub min_increase: u32,
    /// The smallest number of open tickets that counts.
    pub min_open: u32,
    /// Beyond this age of the evidence horizon, the data is stale.
    pub freshness_limit: Duration,
}

impl Default for Parameters {
    /// A window of 14 days, a growth of at least 2, at least 3 open
    /// tickets, and a freshness limit of 3 days.
    fn default() -> Self {
        Self {
            window: days(14),
            min_increase: 2,
            min_open: 3,
            freshness_limit: days(3),
        }
    }
}

/// The period a result is about.
///
/// It ends at the instant of observation and never reaches past the data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Window {
    /// The start of the window, `O − W`.
    pub start: Timestamp,
    /// The end of the window: the instant of observation, `O`.
    pub end: Timestamp,
}

impl Window {
    /// The window of an evaluation at `evaluated_at` of data that ends at
    /// `horizon`.
    #[must_use]
    pub fn observed(parameters: &Parameters, evaluated_at: Timestamp, horizon: Timestamp) -> Self {
        // A horizon after the evaluation would be a claim about the
        // future. The rule observes no later than the evaluation.
        let end = evaluated_at.min(horizon);
        Self {
            start: end.minus(parameters.window),
            end,
        }
    }
}

/// The part a ticket plays in a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceRole {
    /// Opened inside the window and open at its end. Counts in
    /// `open_at_end`.
    OpenedInWindow,
    /// Open at the start of the window and at its end. Counts in
    /// `open_at_end` and in `open_at_start`.
    OpenBeforeWindow,
    /// Open at the start of the window and resolved by its end. Counts in
    /// `open_at_start`.
    ResolvedInWindow,
}

/// One ticket that a finding counted, and how.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EvidenceItem {
    /// The ticket.
    pub ticket: TicketId,
    /// The part it plays.
    pub role: EvidenceRole,
}

/// What the rule found for one account.
///
/// The counts and the evidence always agree:
/// `open_at_end` is the number of items with the roles
/// [`EvidenceRole::OpenedInWindow`] and [`EvidenceRole::OpenBeforeWindow`],
/// and `open_at_start` is the number of items with the roles
/// [`EvidenceRole::OpenBeforeWindow`] and [`EvidenceRole::ResolvedInWindow`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The instant of evaluation, `T`. It decides how fresh the data is
    /// and nothing else.
    pub evaluated_at: Timestamp,
    /// The period the counts are about. It ends at the instant of
    /// observation, `O`.
    pub window: Window,
    /// The parameters that were applied.
    pub parameters: Parameters,
    /// Whether the signal is raised.
    pub raised: bool,
    /// The number of high-priority tickets open at the end of the window.
    pub open_at_end: u32,
    /// The number of high-priority tickets open at the start of the
    /// window.
    pub open_at_start: u32,
    /// Every ticket that was counted, ordered by role, then by the time of
    /// opening, then by identifier.
    pub evidence: Vec<EvidenceItem>,
    /// How recent the support data is.
    pub freshness: Freshness,
}

/// The result of evaluating the rule for one account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evaluation {
    /// Nothing can be said.
    NotEvaluable {
        /// The instant of evaluation.
        evaluated_at: Timestamp,
        /// Why nothing can be said.
        reason: NotEvaluableReason,
    },
    /// The rule was evaluated.
    Evaluated(Finding),
}

impl Evaluation {
    /// The rule that produced this result.
    #[must_use]
    pub const fn rule(&self) -> RuleRef {
        RULE
    }

    /// Whether the signal is raised.
    #[must_use]
    pub const fn is_raised(&self) -> bool {
        matches!(self, Self::Evaluated(finding) if finding.raised)
    }
}

/// Evaluates the rule for `account` at `evaluated_at`.
///
/// `horizon` is the evidence horizon of the tenant's support data: when the
/// support source last delivered. `tickets` may contain tickets of other
/// accounts, unlinked tickets and tickets of any priority; only the
/// high-priority tickets linked to `account` are counted. To find every
/// ticket that counts, the caller needs the tickets that were not resolved
/// at the start of [`Window::observed`].
#[must_use]
pub fn evaluate(
    parameters: &Parameters,
    evaluated_at: Timestamp,
    horizon: Option<Timestamp>,
    account: AccountId,
    tickets: &[SupportTicket],
) -> Evaluation {
    let Some(horizon) = horizon else {
        return Evaluation::NotEvaluable {
            evaluated_at,
            reason: NotEvaluableReason::NoSupportData,
        };
    };
    let window = Window::observed(parameters, evaluated_at, horizon);

    let mut counted: Vec<(EvidenceRole, Timestamp, TicketId)> = tickets
        .iter()
        .filter(|ticket| ticket.account == Some(account) && ticket.priority.is_high())
        .filter_map(|ticket| {
            let role = match (
                ticket.is_open_at(window.start),
                ticket.is_open_at(window.end),
            ) {
                (false, true) => EvidenceRole::OpenedInWindow,
                (true, true) => EvidenceRole::OpenBeforeWindow,
                (true, false) => EvidenceRole::ResolvedInWindow,
                (false, false) => return None,
            };
            Some((role, ticket.opened_at, ticket.id))
        })
        .collect();
    // A ticket is counted once, even if the caller passes it twice. Sorting
    // by identifier first makes the choice among duplicates deterministic.
    counted.sort_unstable_by_key(|(role, opened_at, ticket)| (*ticket, *role, *opened_at));
    counted.dedup_by_key(|(_, _, ticket)| *ticket);
    counted.sort_unstable();

    let count = |roles: [EvidenceRole; 2]| {
        let total = counted
            .iter()
            .filter(|(role, _, _)| roles.contains(role))
            .count();
        u32::try_from(total).unwrap_or(u32::MAX)
    };
    let open_at_end = count([EvidenceRole::OpenedInWindow, EvidenceRole::OpenBeforeWindow]);
    let open_at_start = count([
        EvidenceRole::OpenBeforeWindow,
        EvidenceRole::ResolvedInWindow,
    ]);
    let increase = i64::from(open_at_end) - i64::from(open_at_start);
    let raised =
        increase >= i64::from(parameters.min_increase) && open_at_end >= parameters.min_open;

    Evaluation::Evaluated(Finding {
        evaluated_at,
        window,
        parameters: *parameters,
        raised,
        open_at_end,
        open_at_start,
        evidence: counted
            .into_iter()
            .map(|(role, _, ticket)| EvidenceItem { ticket, role })
            .collect(),
        freshness: Freshness::at(evaluated_at, horizon, parameters.freshness_limit),
    })
}
