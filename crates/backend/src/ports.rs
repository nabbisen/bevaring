//! The ports: what the application needs from the outside world.
//!
//! The methods return `impl Future` rather than being `async fn`, so that
//! the traits stay usable where futures are not `Send`, as on the
//! single-threaded WebAssembly runtime.

use core::future::Future;

use bevaring_core::access::{Principal, TenantScope};
use bevaring_core::account::Account;
use bevaring_core::evidence::{Source, SupportTicket, Touchpoint};
use bevaring_core::id::{AccountId, AuditEventId, RequestReference, SessionId, UserId};
use bevaring_core::session::{SignInMethod, TokenDigest};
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

/// What the application knows after it asked for a change.
///
/// There is a third case, and it is the error: then it is not known whether
/// the change happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum ChangeOutcome {
    /// The change and its audit event exist.
    Applied,
    /// Nothing was changed, and there is no audit event.
    NothingChanged,
}

/// What every change carries of the request that asked for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChangeStamp {
    /// The instant of the request.
    pub at: Timestamp,
    /// The identifier of the audit event, made new for this request.
    pub event: AuditEventId,
    /// The reference of the request.
    pub reference: RequestReference,
}

/// A session to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionStart {
    /// The person who signs in, and the actor of the events.
    pub user: UserId,
    /// How the person signed in.
    pub method: SignInMethod,
    /// The identifier of the new session, made new for this request.
    pub session: SessionId,
    /// The digest of the token of the new session.
    pub digest: TokenDigest,
    /// When the lifetime of the session ends.
    pub expires_at: Timestamp,
    /// The request.
    pub stamp: ChangeStamp,
    /// The session the request came with, if it came with one.
    pub replaces: Option<Replacement>,
}

/// A session that ends because another starts in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replacement {
    /// The digest of the token the request came with.
    pub digest: TokenDigest,
    /// The identifier of the audit event of that end.
    pub event: AuditEventId,
}

/// A session to end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionEnd {
    /// The digest of the token of the session.
    pub digest: TokenDigest,
    /// The request.
    pub stamp: ChangeStamp,
}

/// The tenant directory: the control plane.
pub trait Directory {
    /// The principal of an authenticated user: the user and its **active**
    /// memberships in **active** tenants. `None` when the user does not
    /// exist or is not active.
    fn principal(&self, user: UserId)
    -> impl Future<Output = Result<Option<Principal>, PortError>>;

    /// The user of the session with this token digest, when the session
    /// lives at `at` (it has not ended and has not expired) and its user is
    /// active. `None` for every other digest.
    fn session_user(
        &self,
        digest: &TokenDigest,
        at: Timestamp,
    ) -> impl Future<Output = Result<Option<UserId>, PortError>>;
}

/// The changes of the control plane. Each is one atomic batch with its
/// audit event.
///
/// The reading and the changing are two traits, so that code bound to the
/// reading ones has no way to change anything.
pub trait DirectoryChanges {
    /// Starts a session for a user who is active. When the request came with
    /// a session that lives, that session ends, with the reason `replaced`
    /// and an event of its own.
    ///
    /// [`ChangeOutcome::NothingChanged`]: the user does not exist or is not
    /// active.
    fn start_session(
        &self,
        start: &SessionStart,
    ) -> impl Future<Output = Result<ChangeOutcome, PortError>>;

    /// Ends a session that lives, with the reason `signed_out`, whether or
    /// not its user is still active.
    ///
    /// [`ChangeOutcome::NothingChanged`]: no session with this digest lives.
    fn end_session(
        &self,
        end: &SessionEnd,
    ) -> impl Future<Output = Result<ChangeOutcome, PortError>>;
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
