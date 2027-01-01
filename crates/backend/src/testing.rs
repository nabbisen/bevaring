//! In-memory implementations of the ports, for tests.
//!
//! [`MemoryStore`] holds any number of tenants and honours the tenant and
//! the account scope of a `TenantScope` exactly as an adapter must. Tests of
//! use cases, and of the crates above this one, run against it without a
//! database.
//!
//! It holds sessions and no audit events: no port reads an event.

#[cfg(test)]
mod tests;

use core::cell::RefCell;
use core::future::Future;
use core::pin::pin;
use core::task::{Context, Poll, Waker};
use std::collections::BTreeMap;

use bevaring_core::access::{Principal, TenantScope};
use bevaring_core::account::Account;
use bevaring_core::evidence::{Source, SupportTicket, Touchpoint};
use bevaring_core::id::{AccountId, SessionId, TenantId, UserId};
use bevaring_core::session::TokenDigest;
use bevaring_core::time::Timestamp;

use crate::ports::{
    AccountStore, ChangeOutcome, Directory, DirectoryChanges, EvidenceStore, PortError, SessionEnd,
    SessionStart,
};

/// The records of one tenant.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TenantData {
    /// The accounts.
    pub accounts: Vec<Account>,
    /// The sources of evidence.
    pub sources: Vec<Source>,
    /// The support tickets.
    pub tickets: Vec<SupportTicket>,
    /// The touchpoints.
    pub touchpoints: Vec<Touchpoint>,
}

/// A session held in memory.
#[derive(Debug, Clone)]
struct MemorySession {
    id: SessionId,
    user: UserId,
    expires_at: Timestamp,
    ended: bool,
}

impl MemorySession {
    /// Whether the session has not ended and has not expired at `at`.
    fn lives(&self, at: Timestamp) -> bool {
        !self.ended && self.expires_at > at
    }
}

/// A directory and a data plane held in memory.
#[derive(Debug, Clone, Default)]
pub struct MemoryStore {
    principals: BTreeMap<UserId, Principal>,
    tenants: BTreeMap<TenantId, TenantData>,
    /// By the digest of its token. In a cell, because a change is asked of
    /// a shared store, as of a database.
    sessions: RefCell<BTreeMap<TokenDigest, MemorySession>>,
    unavailable: bool,
}

impl MemoryStore {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a principal to the directory, replacing one with the same user.
    pub fn add_principal(&mut self, principal: Principal) {
        self.principals.insert(principal.user(), principal);
    }

    /// Removes a user's principal: the user is no longer active.
    pub fn remove_principal(&mut self, user: UserId) {
        self.principals.remove(&user);
    }

    /// Arranges a session: to arrange one that has expired, give it an
    /// `expires_at` in the past.
    pub fn add_session(
        &mut self,
        session: SessionId,
        digest: TokenDigest,
        user: UserId,
        expires_at: Timestamp,
    ) {
        self.sessions.get_mut().insert(
            digest,
            MemorySession {
                id: session,
                user,
                expires_at,
                ended: false,
            },
        );
    }

    /// Arranges that the session with this digest has ended.
    pub fn end_session_of(&mut self, digest: &TokenDigest) {
        if let Some(session) = self.sessions.get_mut().get_mut(digest) {
            session.ended = true;
        }
    }

    /// The records of a tenant, created empty when the tenant is new.
    pub fn tenant_mut(&mut self, tenant: TenantId) -> &mut TenantData {
        self.tenants.entry(tenant).or_default()
    }

    /// Makes every port fail, or work again.
    pub fn set_unavailable(&mut self, unavailable: bool) {
        self.unavailable = unavailable;
    }

    fn check(&self) -> Result<(), PortError> {
        if self.unavailable {
            Err(PortError::Unavailable(
                "the in-memory store was switched off".to_owned(),
            ))
        } else {
            Ok(())
        }
    }

    fn data(&self, scope: &TenantScope) -> Option<&TenantData> {
        self.tenants.get(&scope.tenant_id())
    }

    /// The accounts of the scope's tenant that the scope covers.
    fn visible_accounts(&self, scope: &TenantScope) -> Vec<&Account> {
        let owner = scope.account_owner_filter();
        self.data(scope)
            .map(|data| {
                data.accounts
                    .iter()
                    .filter(|account| owner.is_none_or(|owner| account.owner == Some(owner)))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn is_visible(&self, scope: &TenantScope, account: AccountId) -> bool {
        self.visible_accounts(scope)
            .iter()
            .any(|candidate| candidate.id == account)
    }

    fn high_priority(
        &self,
        scope: &TenantScope,
        account: Option<AccountId>,
        since: Timestamp,
    ) -> Vec<SupportTicket> {
        let mut tickets: Vec<SupportTicket> = self
            .data(scope)
            .map(|data| {
                data.tickets
                    .iter()
                    .filter(|ticket| ticket.priority.is_high())
                    .filter(|ticket| ticket.resolved_at.is_none_or(|resolved| resolved > since))
                    .filter(|ticket| {
                        ticket.account.is_some_and(|linked| {
                            account.is_none_or(|wanted| wanted == linked)
                                && self.is_visible(scope, linked)
                        })
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        tickets.sort_by_key(|ticket| (ticket.opened_at, ticket.id));
        tickets
    }
}

impl Directory for MemoryStore {
    async fn principal(&self, user: UserId) -> Result<Option<Principal>, PortError> {
        self.check()?;
        Ok(self.principals.get(&user).cloned())
    }

    async fn session_user(
        &self,
        digest: &TokenDigest,
        at: Timestamp,
    ) -> Result<Option<UserId>, PortError> {
        self.check()?;
        Ok(self
            .sessions
            .borrow()
            .get(digest)
            .filter(|session| session.lives(at) && self.principals.contains_key(&session.user))
            .map(|session| session.user))
    }
}

impl DirectoryChanges for MemoryStore {
    async fn start_session(&self, start: &SessionStart) -> Result<ChangeOutcome, PortError> {
        self.check()?;
        if !self.principals.contains_key(&start.user) {
            return Ok(ChangeOutcome::NothingChanged);
        }
        let mut sessions = self.sessions.borrow_mut();
        let at = start.stamp.at;
        // What the database refuses of a session fails the whole change. No
        // events are held here, so an event identifier that an earlier
        // change used is not refused.
        let refused = start.expires_at <= at
            || sessions.contains_key(&start.digest)
            || sessions.values().any(|session| session.id == start.session)
            || start
                .replaces
                .as_ref()
                .is_some_and(|replaced| replaced.event == start.stamp.event);
        if refused {
            return Err(PortError::Unavailable(
                "the in-memory store refused the change".to_owned(),
            ));
        }
        sessions.insert(
            start.digest.clone(),
            MemorySession {
                id: start.session,
                user: start.user,
                expires_at: start.expires_at,
                ended: false,
            },
        );
        if let Some(replaced) = &start.replaces
            && let Some(session) = sessions.get_mut(&replaced.digest)
            && session.id != start.session
            && session.lives(at)
        {
            session.ended = true;
        }
        Ok(ChangeOutcome::Applied)
    }

    async fn end_session(&self, end: &SessionEnd) -> Result<ChangeOutcome, PortError> {
        self.check()?;
        match self.sessions.borrow_mut().get_mut(&end.digest) {
            Some(session) if session.lives(end.stamp.at) => {
                session.ended = true;
                Ok(ChangeOutcome::Applied)
            }
            _ => Ok(ChangeOutcome::NothingChanged),
        }
    }
}

impl AccountStore for MemoryStore {
    async fn list(&self, scope: &TenantScope) -> Result<Vec<Account>, PortError> {
        self.check()?;
        let mut accounts: Vec<Account> =
            self.visible_accounts(scope).into_iter().cloned().collect();
        accounts.sort_by(|a, b| (a.name.as_str(), a.id).cmp(&(b.name.as_str(), b.id)));
        Ok(accounts)
    }

    async fn find(
        &self,
        scope: &TenantScope,
        account: AccountId,
    ) -> Result<Option<Account>, PortError> {
        self.check()?;
        Ok(self
            .visible_accounts(scope)
            .into_iter()
            .find(|candidate| candidate.id == account)
            .cloned())
    }
}

impl EvidenceStore for MemoryStore {
    async fn sources(&self, scope: &TenantScope) -> Result<Vec<Source>, PortError> {
        self.check()?;
        let mut sources = self
            .data(scope)
            .map(|data| data.sources.clone())
            .unwrap_or_default();
        sources
            .sort_by(|a, b| (a.display_name.as_str(), a.id).cmp(&(b.display_name.as_str(), b.id)));
        Ok(sources)
    }

    async fn high_priority_tickets(
        &self,
        scope: &TenantScope,
        since: Timestamp,
    ) -> Result<Vec<SupportTicket>, PortError> {
        self.check()?;
        Ok(self.high_priority(scope, None, since))
    }

    async fn high_priority_tickets_of(
        &self,
        scope: &TenantScope,
        account: AccountId,
        since: Timestamp,
    ) -> Result<Vec<SupportTicket>, PortError> {
        self.check()?;
        Ok(self.high_priority(scope, Some(account), since))
    }

    async fn touchpoints_of(
        &self,
        scope: &TenantScope,
        account: AccountId,
        limit: u32,
    ) -> Result<Vec<Touchpoint>, PortError> {
        self.check()?;
        if !self.is_visible(scope, account) {
            return Ok(Vec::new());
        }
        let mut touchpoints: Vec<Touchpoint> = self
            .data(scope)
            .map(|data| {
                data.touchpoints
                    .iter()
                    .filter(|touchpoint| touchpoint.account == Some(account))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        touchpoints
            .sort_by_key(|touchpoint| core::cmp::Reverse((touchpoint.occurred_at, touchpoint.id)));
        touchpoints.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        Ok(touchpoints)
    }

    async fn unlinked_ticket_count(&self, scope: &TenantScope) -> Result<u32, PortError> {
        self.check()?;
        let count = self.data(scope).map_or(0, |data| {
            data.tickets
                .iter()
                .filter(|ticket| ticket.account.is_none())
                .count()
        });
        Ok(u32::try_from(count).unwrap_or(u32::MAX))
    }
}

/// Runs a future to completion on the current thread.
///
/// It is meant for futures that never wait for anything outside the
/// process, such as the ones of [`MemoryStore`].
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        std::thread::yield_now();
    }
}
