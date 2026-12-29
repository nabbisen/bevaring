//! Evidence: what happened, according to a source.
//!
//! Evidence is kept as the source reported it. It is never changed by an
//! interpretation, and evidence that is not linked to an account stays
//! unlinked until a deterministic key or a person links it.

use crate::id::{AccountId, SourceId, TicketId, TouchpointId};
use crate::time::Timestamp;

#[cfg(test)]
mod tests;

/// The kind of a source of evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SourceKind {
    /// The synthetic data set of a demonstration tenant.
    Demonstration,
}

impl SourceKind {
    /// Every kind of source.
    pub const ALL: [Self; 1] = [Self::Demonstration];

    /// The stable name of the kind, as it is stored.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Demonstration => "demonstration",
        }
    }

    /// The kind with this stored name.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }
}

/// Where evidence comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The identifier.
    pub id: SourceId,
    /// The kind of source.
    pub kind: SourceKind,
    /// The name shown to people.
    pub display_name: String,
    /// When the source last delivered data: the evidence horizon. Nothing
    /// can be said about the time after it. `None` when the source has
    /// never delivered.
    pub last_received_at: Option<Timestamp>,
}

/// The priority of a support ticket, as the source records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    /// Low.
    Low,
    /// Normal.
    Normal,
    /// High.
    High,
    /// Urgent.
    Urgent,
}

impl Priority {
    /// Every priority, from the lowest to the highest.
    pub const ALL: [Self; 4] = [Self::Low, Self::Normal, Self::High, Self::Urgent];

    /// The stable name of the priority, as it is stored.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::High => "high",
            Self::Urgent => "urgent",
        }
    }

    /// The priority with this stored name.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|priority| priority.key() == key)
    }

    /// Whether the priority is `high` or `urgent`.
    #[must_use]
    pub const fn is_high(self) -> bool {
        matches!(self, Self::High | Self::Urgent)
    }
}

/// The normalized state of one support issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportTicket {
    /// The identifier.
    pub id: TicketId,
    /// The account the ticket is linked to, or `None` while the link is
    /// unresolved. An unlinked ticket is counted for no account.
    pub account: Option<AccountId>,
    /// The source that reported the ticket.
    pub source: SourceId,
    /// The reference of the ticket at the source. It is meaningful only
    /// together with the tenant and the source.
    pub external_ref: String,
    /// The subject line.
    pub subject: String,
    /// The priority the source records now.
    pub priority: Priority,
    /// When the ticket was opened, according to the source.
    pub opened_at: Timestamp,
    /// When the ticket was resolved, according to the source, if it was.
    pub resolved_at: Option<Timestamp>,
    /// When Bevaring received this state of the ticket.
    pub received_at: Timestamp,
}

impl SupportTicket {
    /// Whether the ticket was open at `instant`: opened at or before it,
    /// and not resolved, or resolved after it.
    #[must_use]
    pub fn is_open_at(&self, instant: Timestamp) -> bool {
        self.opened_at <= instant && self.resolved_at.is_none_or(|resolved| resolved > instant)
    }
}

/// The kind of an interaction on the timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TouchpointKind {
    /// A support ticket was opened.
    SupportTicketOpened,
    /// A support ticket was resolved.
    SupportTicketResolved,
    /// A meeting with the customer took place.
    Meeting,
    /// An observation of product usage was reported.
    UsageObservation,
}

impl TouchpointKind {
    /// Every kind of touchpoint.
    pub const ALL: [Self; 4] = [
        Self::SupportTicketOpened,
        Self::SupportTicketResolved,
        Self::Meeting,
        Self::UsageObservation,
    ];

    /// The stable name of the kind, as it is stored.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::SupportTicketOpened => "support_ticket_opened",
            Self::SupportTicketResolved => "support_ticket_resolved",
            Self::Meeting => "meeting",
            Self::UsageObservation => "usage_observation",
        }
    }

    /// The kind with this stored name.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }
}

/// One interaction on the timeline of an account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Touchpoint {
    /// The identifier.
    pub id: TouchpointId,
    /// The account the touchpoint is linked to, or `None` while the link is
    /// unresolved.
    pub account: Option<AccountId>,
    /// The source that reported the touchpoint.
    pub source: SourceId,
    /// The kind of interaction.
    pub kind: TouchpointKind,
    /// When it happened, according to the source.
    pub occurred_at: Timestamp,
    /// When Bevaring received it.
    pub received_at: Timestamp,
    /// A short description.
    pub summary: String,
    /// The support ticket the touchpoint is about, if any.
    pub ticket: Option<TicketId>,
}
