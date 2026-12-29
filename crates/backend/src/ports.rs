//! The ports: what the application needs from the outside world.
//!
//! The methods return `impl Future` rather than being `async fn`, so that
//! the traits stay usable where futures are not `Send`, as on the
//! single-threaded WebAssembly runtime.

use core::future::Future;

use bevaring_core::access::{Principal, TenantScope};
use bevaring_core::account::Account;
use bevaring_core::evidence::{Source, SupportTicket, Touchpoint};
use bevaring_core::id::{AccountId, UserId};
use bevaring_core::time::Timestamp;

/// A failure of something outside the application.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PortError {
    /// The store could not be reached, or it refused the operation.
    #[error("the store is unavailable: {0}")]
    Unavailable(String),
    /// A stored record does not have the shape the model requires. This is
    /// a defect in the data or in the schema, never something a request
    /// caused.
    #[error("a stored record is invalid: {0}")]
    InvalidRecord(String),
}

/// The tenant directory: the control plane.
pub trait Directory {
    /// The principal of an authenticated user: the user and its **active**
    /// memberships in **active** tenants. `None` when the user does not
    /// exist or is not active.
    fn principal(&self, user: UserId)
    -> impl Future<Output = Result<Option<Principal>, PortError>>;
}

/// The accounts of a tenant.
///
/// Every method honours the tenant **and** the account scope of the
/// `TenantScope`: an account outside the scope is not listed and not found.
pub trait AccountStore {
    /// The accounts in scope, ordered by name and then by identifier.
    fn list(&self, scope: &TenantScope) -> impl Future<Output = Result<Vec<Account>, PortError>>;

    /// One account in scope.
    fn find(
        &self,
        scope: &TenantScope,
        account: AccountId,
    ) -> impl Future<Output = Result<Option<Account>, PortError>>;
}

/// The evidence of a tenant.
///
/// Every method honours the tenant and the account scope of the
/// `TenantScope`, like [`AccountStore`].
pub trait EvidenceStore {
    /// The sources of the tenant, ordered by display name and then by
    /// identifier. Sources belong to the tenant, not to an account, so the
    /// account scope does not restrict them.
    fn sources(&self, scope: &TenantScope) -> impl Future<Output = Result<Vec<Source>, PortError>>;

    /// The high-priority tickets, linked to an account in scope, that were
    /// not yet resolved at `since`: unresolved, or resolved after it. They
    /// are ordered by opening time and then by identifier.
    fn high_priority_tickets(
        &self,
        scope: &TenantScope,
        since: Timestamp,
    ) -> impl Future<Output = Result<Vec<SupportTicket>, PortError>>;

    /// The same as [`Self::high_priority_tickets`], for one account.
    fn high_priority_tickets_of(
        &self,
        scope: &TenantScope,
        account: AccountId,
        since: Timestamp,
    ) -> impl Future<Output = Result<Vec<SupportTicket>, PortError>>;

    /// The most recent touchpoints of one account, newest first, at most
    /// `limit` of them.
    fn touchpoints_of(
        &self,
        scope: &TenantScope,
        account: AccountId,
        limit: u32,
    ) -> impl Future<Output = Result<Vec<Touchpoint>, PortError>>;

    /// The number of support tickets of the tenant that are linked to no
    /// account. It is a count of the whole tenant and reveals no content.
    fn unlinked_ticket_count(
        &self,
        scope: &TenantScope,
    ) -> impl Future<Output = Result<u32, PortError>>;
}
