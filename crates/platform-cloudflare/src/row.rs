//! Rows, and their conversion into values of the domain.
//!
//! A row type mirrors the columns one statement of the catalogue returns,
//! by name. The tests read every statement of the catalogue into its row
//! type, and there a column the type does not know is an error. The reader
//! of the Workers runtime looks up the fields of the type and nothing
//! else, so the tests are where a disagreement is found.
//!
//! Converting a row validates every identifier and every stored name. A
//! row that does not convert is a defect in the data or the schema; the
//! error names the column and never contains the value.

use core::str::FromStr;

use bevaring_backend::ports::{ChangeOutcome, PortError};
use bevaring_core::access::{AccountScope, Membership, Principal, Role, TenantRef};
use bevaring_core::account::Account;
use bevaring_core::evidence::{
    Priority, Source, SourceKind, SupportTicket, Touchpoint, TouchpointKind,
};
use bevaring_core::id::UserId;
use bevaring_core::time::Timestamp;
use serde::Deserialize;

#[cfg(test)]
mod tests;

fn invalid(column: &'static str) -> PortError {
    PortError::InvalidRecord(format!("column {column} does not hold a valid value"))
}

fn parse<T: FromStr>(column: &'static str, text: &str) -> Result<T, PortError> {
    text.parse().map_err(|_| invalid(column))
}

fn parse_optional<T: FromStr>(
    column: &'static str,
    text: Option<&str>,
) -> Result<Option<T>, PortError> {
    text.map(|text| parse(column, text)).transpose()
}

/// A row of [`crate::sql::user_active`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserRow {
    /// `app_user.user_id`
    pub user_id: String,
    /// `app_user.display_name`
    pub display_name: String,
}

/// A row of [`crate::sql::memberships_active`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MembershipRow {
    /// `tenant.tenant_id`
    pub tenant_id: String,
    /// `tenant.slug`
    pub slug: String,
    /// `tenant.display_name`
    pub display_name: String,
    /// `membership.role`
    pub role: String,
    /// `membership.account_scope`
    pub account_scope: String,
}

impl TryFrom<MembershipRow> for Membership {
    type Error = PortError;

    fn try_from(row: MembershipRow) -> Result<Self, Self::Error> {
        Ok(Self {
            tenant: TenantRef {
                id: parse("tenant.tenant_id", &row.tenant_id)?,
                slug: parse("tenant.slug", &row.slug)?,
                display_name: row.display_name,
            },
            role: Role::from_key(&row.role).ok_or_else(|| invalid("membership.role"))?,
            account_scope: AccountScope::from_key(&row.account_scope)
                .ok_or_else(|| invalid("membership.account_scope"))?,
        })
    }
}

/// Builds the principal of a user from its directory rows.
///
/// # Errors
///
/// Returns [`PortError::InvalidRecord`] when a row does not convert.
pub fn principal(user: UserRow, memberships: Vec<MembershipRow>) -> Result<Principal, PortError> {
    let memberships = memberships
        .into_iter()
        .map(Membership::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Principal::from_directory(
        parse("app_user.user_id", &user.user_id)?,
        user.display_name,
        memberships,
    ))
}

/// A row of [`crate::sql::session_user`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionUserRow {
    /// `session.user_id`
    pub user_id: String,
}

impl TryFrom<SessionUserRow> for UserId {
    type Error = PortError;

    fn try_from(row: SessionUserRow) -> Result<Self, Self::Error> {
        parse("session.user_id", &row.user_id)
    }
}

/// The one row that ends the batch of a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutcomeRow {
    /// Whether the event of the change exists.
    pub applied: i64,
}

/// What the rows of the last text of a change say: exactly one row, whose
/// `applied` is 1 or 0.
///
/// # Errors
///
/// Returns [`PortError::InvalidRecord`] for everything else. It is then not
/// known whether the change happened.
pub fn change_outcome(change: &str, rows: &[OutcomeRow]) -> Result<ChangeOutcome, PortError> {
    match rows {
        [OutcomeRow { applied: 1 }] => Ok(ChangeOutcome::Applied),
        [OutcomeRow { applied: 0 }] => Ok(ChangeOutcome::NothingChanged),
        _ => Err(PortError::InvalidRecord(format!(
            "{change}: the outcome is not one row that says 1 or 0"
        ))),
    }
}

/// A row of [`crate::sql::account_list`] and [`crate::sql::account_find`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountRow {
    /// `account.account_id`
    pub account_id: String,
    /// `account.name`
    pub name: String,
    /// `account.owner_user_id`
    pub owner_user_id: Option<String>,
}

impl TryFrom<AccountRow> for Account {
    type Error = PortError;

    fn try_from(row: AccountRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse("account.account_id", &row.account_id)?,
            name: row.name,
            owner: parse_optional("account.owner_user_id", row.owner_user_id.as_deref())?,
        })
    }
}

/// A row of [`crate::sql::source_list`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRow {
    /// `source.source_id`
    pub source_id: String,
    /// `source.kind`
    pub kind: String,
    /// `source.display_name`
    pub display_name: String,
    /// `source.last_received_at`
    pub last_received_at: Option<i64>,
}

impl TryFrom<SourceRow> for Source {
    type Error = PortError;

    fn try_from(row: SourceRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse("source.source_id", &row.source_id)?,
            kind: SourceKind::from_key(&row.kind).ok_or_else(|| invalid("source.kind"))?,
            display_name: row.display_name,
            last_received_at: row.last_received_at.map(Timestamp::from_unix_millis),
        })
    }
}

/// A row of [`crate::sql::ticket_high_priority`] and
/// [`crate::sql::ticket_high_priority_of_account`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TicketRow {
    /// `support_ticket.ticket_id`
    pub ticket_id: String,
    /// `support_ticket.account_id`
    pub account_id: Option<String>,
    /// `support_ticket.source_id`
    pub source_id: String,
    /// `support_ticket.external_ref`
    pub external_ref: String,
    /// `support_ticket.subject`
    pub subject: String,
    /// `support_ticket.priority`
    pub priority: String,
    /// `support_ticket.opened_at`
    pub opened_at: i64,
    /// `support_ticket.resolved_at`
    pub resolved_at: Option<i64>,
    /// `support_ticket.received_at`
    pub received_at: i64,
}

impl TryFrom<TicketRow> for SupportTicket {
    type Error = PortError;

    fn try_from(row: TicketRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse("support_ticket.ticket_id", &row.ticket_id)?,
            account: parse_optional("support_ticket.account_id", row.account_id.as_deref())?,
            source: parse("support_ticket.source_id", &row.source_id)?,
            external_ref: row.external_ref,
            subject: row.subject,
            priority: Priority::from_key(&row.priority)
                .ok_or_else(|| invalid("support_ticket.priority"))?,
            opened_at: Timestamp::from_unix_millis(row.opened_at),
            resolved_at: row.resolved_at.map(Timestamp::from_unix_millis),
            received_at: Timestamp::from_unix_millis(row.received_at),
        })
    }
}

/// A row of [`crate::sql::touchpoint_of_account`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TouchpointRow {
    /// `touchpoint.touchpoint_id`
    pub touchpoint_id: String,
    /// `touchpoint.account_id`
    pub account_id: Option<String>,
    /// `touchpoint.source_id`
    pub source_id: String,
    /// `touchpoint.kind`
    pub kind: String,
    /// `touchpoint.occurred_at`
    pub occurred_at: i64,
    /// `touchpoint.received_at`
    pub received_at: i64,
    /// `touchpoint.summary`
    pub summary: String,
    /// `touchpoint.ticket_id`
    pub ticket_id: Option<String>,
}

impl TryFrom<TouchpointRow> for Touchpoint {
    type Error = PortError;

    fn try_from(row: TouchpointRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse("touchpoint.touchpoint_id", &row.touchpoint_id)?,
            account: parse_optional("touchpoint.account_id", row.account_id.as_deref())?,
            source: parse("touchpoint.source_id", &row.source_id)?,
            kind: TouchpointKind::from_key(&row.kind).ok_or_else(|| invalid("touchpoint.kind"))?,
            occurred_at: Timestamp::from_unix_millis(row.occurred_at),
            received_at: Timestamp::from_unix_millis(row.received_at),
            summary: row.summary,
            ticket: parse_optional("touchpoint.ticket_id", row.ticket_id.as_deref())?,
        })
    }
}

/// A row of [`crate::sql::ticket_unlinked_count`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountRow {
    /// The count.
    pub n: i64,
}

impl CountRow {
    /// The count as a number that cannot be negative.
    ///
    /// # Errors
    ///
    /// Returns [`PortError::InvalidRecord`] when the count is negative or
    /// does not fit.
    pub fn value(self) -> Result<u32, PortError> {
        u32::try_from(self.n).map_err(|_| invalid("count"))
    }
}

/// Converts every row, or fails on the first that does not convert.
///
/// # Errors
///
/// Returns the error of the first row that does not convert.
pub fn convert_all<R, T>(rows: Vec<R>) -> Result<Vec<T>, PortError>
where
    T: TryFrom<R, Error = PortError>,
{
    rows.into_iter().map(T::try_from).collect()
}
