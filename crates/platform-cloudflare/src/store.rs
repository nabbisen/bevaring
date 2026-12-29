//! The ports, implemented on a database that runs the catalogue.
//!
//! [`SqlStore`] is the whole adapter: it builds a query of the catalogue,
//! runs it through a [`Database`], and converts the rows. It contains no
//! SQL and makes no decision. A [`Database`] is the part that differs
//! between D1 in the Workers runtime and SQLite in the tests.

use core::future::Future;

use bevaring_backend::ports::{AccountStore, Directory, EvidenceStore, PortError};
use bevaring_core::access::{Principal, TenantScope};
use bevaring_core::account::Account;
use bevaring_core::evidence::{Source, SupportTicket, Touchpoint};
use bevaring_core::id::{AccountId, UserId};
use bevaring_core::time::Timestamp;
use serde::de::DeserializeOwned;

use crate::row::{
    AccountRow, CountRow, MembershipRow, SourceRow, TicketRow, TouchpointRow, UserRow, convert_all,
    principal,
};
use crate::sql::{self, Query};

#[cfg(test)]
mod tests;

/// Something that runs a query of the catalogue.
pub trait Database {
    /// Runs the query and returns its rows, read by column name.
    fn rows<R: DeserializeOwned>(
        &self,
        query: &Query,
    ) -> impl Future<Output = Result<Vec<R>, PortError>>;
}

/// The error for a row that does not match the row type of its statement.
///
/// A deserializer's message can quote the value it met, and a value may be
/// customer content, so the message is not passed on. The name of the
/// statement is enough to find the mismatch: the tests of the catalogue
/// read every statement into its row type.
#[must_use]
pub fn row_mismatch(query: &Query) -> PortError {
    PortError::InvalidRecord(format!(
        "{}: a row does not match the row type of the statement",
        query.name()
    ))
}

/// The directory and the data plane on one database.
#[derive(Debug)]
pub struct SqlStore<D> {
    database: D,
}

impl<D> SqlStore<D> {
    /// Wraps a database.
    #[must_use]
    pub const fn new(database: D) -> Self {
        Self { database }
    }
}

impl<D: Database> Directory for SqlStore<D> {
    async fn principal(&self, user: UserId) -> Result<Option<Principal>, PortError> {
        let users: Vec<UserRow> = self.database.rows(&sql::user_active(user)).await?;
        let Some(user_row) = users.into_iter().next() else {
            return Ok(None);
        };
        let memberships: Vec<MembershipRow> =
            self.database.rows(&sql::memberships_active(user)).await?;
        principal(user_row, memberships).map(Some)
    }
}

impl<D: Database> AccountStore for SqlStore<D> {
    async fn list(&self, scope: &TenantScope) -> Result<Vec<Account>, PortError> {
        let rows: Vec<AccountRow> = self.database.rows(&sql::account_list(scope)).await?;
        convert_all(rows)
    }

    async fn find(
        &self,
        scope: &TenantScope,
        account: AccountId,
    ) -> Result<Option<Account>, PortError> {
        let rows: Vec<AccountRow> = self
            .database
            .rows(&sql::account_find(scope, account))
            .await?;
        rows.into_iter().next().map(Account::try_from).transpose()
    }
}

impl<D: Database> EvidenceStore for SqlStore<D> {
    async fn sources(&self, scope: &TenantScope) -> Result<Vec<Source>, PortError> {
        let rows: Vec<SourceRow> = self.database.rows(&sql::source_list(scope)).await?;
        convert_all(rows)
    }

    async fn high_priority_tickets(
        &self,
        scope: &TenantScope,
        since: Timestamp,
    ) -> Result<Vec<SupportTicket>, PortError> {
        let rows: Vec<TicketRow> = self
            .database
            .rows(&sql::ticket_high_priority(scope, since))
            .await?;
        convert_all(rows)
    }

    async fn high_priority_tickets_of(
        &self,
        scope: &TenantScope,
        account: AccountId,
        since: Timestamp,
    ) -> Result<Vec<SupportTicket>, PortError> {
        let rows: Vec<TicketRow> = self
            .database
            .rows(&sql::ticket_high_priority_of_account(scope, account, since))
            .await?;
        convert_all(rows)
    }

    async fn touchpoints_of(
        &self,
        scope: &TenantScope,
        account: AccountId,
        limit: u32,
    ) -> Result<Vec<Touchpoint>, PortError> {
        let rows: Vec<TouchpointRow> = self
            .database
            .rows(&sql::touchpoint_of_account(scope, account, limit))
            .await?;
        convert_all(rows)
    }

    async fn unlinked_ticket_count(&self, scope: &TenantScope) -> Result<u32, PortError> {
        let rows: Vec<CountRow> = self
            .database
            .rows(&sql::ticket_unlinked_count(scope))
            .await?;
        rows.into_iter().next().map_or(Ok(0), CountRow::value)
    }
}
