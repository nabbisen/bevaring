//! Use cases around accounts: the list and the detail.

use bevaring_core::access::{Permission, TenantScope};
use bevaring_core::account::Account;
use bevaring_core::evidence::{Source, SourceKind, SupportTicket, Touchpoint};
use bevaring_core::id::AccountId;
use bevaring_core::signal::support_backlog::{self, Evaluation, Parameters, Window};
use bevaring_core::time::Timestamp;

use crate::error::UseCaseError;
use crate::ports::{AccountStore, EvidenceStore};

#[cfg(test)]
mod tests;

/// The largest number of touchpoints shown on an account's timeline.
pub const TIMELINE_LIMIT: u32 = 50;

/// One account and what the first signal rule says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountOverview {
    /// The account.
    pub account: Account,
    /// The result of the signal rule for the account.
    pub evaluation: Evaluation,
}

/// The accounts a person can see, with their signals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountList {
    /// The accounts in scope, ordered by name.
    pub accounts: Vec<AccountOverview>,
    /// The parameters the signal rule was evaluated with.
    pub parameters: Parameters,
    /// The period the signal rule observed, the same for every account of
    /// the tenant. `None` when the tenant has no support data.
    pub window: Option<Window>,
    /// The number of support tickets of the tenant that are linked to no
    /// account, and are therefore counted for none.
    pub unlinked_tickets: u32,
    /// Whether the tenant holds demonstration data.
    pub demonstration: bool,
}

/// One account with its signal, the evidence behind it, and its timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountDetail {
    /// The account.
    pub account: Account,
    /// The result of the signal rule for the account.
    pub evaluation: Evaluation,
    /// The parameters the signal rule was evaluated with.
    pub parameters: Parameters,
    /// The tickets the evaluation refers to.
    pub tickets: Vec<SupportTicket>,
    /// The most recent touchpoints, newest first.
    pub touchpoints: Vec<Touchpoint>,
    /// Whether older touchpoints exist beyond the ones returned.
    pub timeline_truncated: bool,
    /// The sources of the tenant, to name where evidence came from.
    pub sources: Vec<Source>,
    /// The number of unlinked support tickets of the tenant.
    pub unlinked_tickets: u32,
    /// Whether the tenant holds demonstration data.
    pub demonstration: bool,
}

/// The evidence horizon of the tenant's support data: when a source last
/// delivered. `None` when there is no source or none has ever delivered.
fn support_horizon(sources: &[Source]) -> Option<Timestamp> {
    sources
        .iter()
        .filter_map(|source| source.last_received_at)
        .max()
}

/// The period the signal rule observes at `now`, given the horizon.
/// `None` without support data: nothing is evaluated then.
fn observed_window(
    parameters: &Parameters,
    now: Timestamp,
    horizon: Option<Timestamp>,
) -> Option<Window> {
    horizon.map(|horizon| Window::observed(parameters, now, horizon))
}

/// Whether any source of the tenant delivers demonstration data. Pages say
/// so, because demonstration data must never be mistaken for a customer's.
fn is_demonstration(sources: &[Source]) -> bool {
    sources
        .iter()
        .any(|source| source.kind == SourceKind::Demonstration)
}

/// Lists the accounts in scope with the result of the first signal rule.
///
/// Requires `account.read` and `signal.read`.
///
/// # Errors
///
/// Returns [`UseCaseError::Access`] when a permission is missing, and
/// [`UseCaseError::Port`] when a store fails.
pub async fn list_accounts<A, E>(
    scope: &TenantScope,
    accounts: &A,
    evidence: &E,
    now: Timestamp,
) -> Result<AccountList, UseCaseError>
where
    A: AccountStore,
    E: EvidenceStore,
{
    scope.require(Permission::AccountRead)?;
    scope.require(Permission::SignalRead)?;

    let parameters = Parameters::default();
    let listed = accounts.list(scope).await?;
    let sources = evidence.sources(scope).await?;
    let horizon = support_horizon(&sources);
    let window = observed_window(&parameters, now, horizon);
    // Every ticket that can count was not yet resolved at the start of the
    // window. Without a window nothing is evaluated and none is needed.
    let tickets = match window {
        Some(window) => evidence.high_priority_tickets(scope, window.start).await?,
        None => Vec::new(),
    };
    let unlinked_tickets = evidence.unlinked_ticket_count(scope).await?;

    let accounts = listed
        .into_iter()
        .map(|account| {
            let evaluation =
                support_backlog::evaluate(&parameters, now, horizon, account.id, &tickets);
            AccountOverview {
                account,
                evaluation,
            }
        })
        .collect();
    Ok(AccountList {
        accounts,
        parameters,
        window,
        unlinked_tickets,
        demonstration: is_demonstration(&sources),
    })
}

/// Loads one account with its signal, its evidence and its timeline.
///
/// Requires `account.read`, `signal.read` and `evidence.read`.
///
/// # Errors
///
/// Returns [`UseCaseError::Access`] when a permission is missing,
/// [`UseCaseError::NotFound`] when the account is not in the caller's
/// scope, and [`UseCaseError::Port`] when a store fails.
pub async fn account_detail<A, E>(
    scope: &TenantScope,
    accounts: &A,
    evidence: &E,
    account: AccountId,
    now: Timestamp,
) -> Result<AccountDetail, UseCaseError>
where
    A: AccountStore,
    E: EvidenceStore,
{
    scope.require(Permission::AccountRead)?;
    scope.require(Permission::SignalRead)?;
    scope.require(Permission::EvidenceRead)?;

    let account = accounts
        .find(scope, account)
        .await?
        .ok_or(UseCaseError::NotFound)?;

    let parameters = Parameters::default();
    let sources = evidence.sources(scope).await?;
    let horizon = support_horizon(&sources);
    let candidates = match observed_window(&parameters, now, horizon) {
        Some(window) => {
            evidence
                .high_priority_tickets_of(scope, account.id, window.start)
                .await?
        }
        None => Vec::new(),
    };
    let evaluation = support_backlog::evaluate(&parameters, now, horizon, account.id, &candidates);

    // Keep exactly the tickets the evaluation refers to, in its order.
    let tickets = match &evaluation {
        Evaluation::Evaluated(finding) => finding
            .evidence
            .iter()
            .filter_map(|item| {
                candidates
                    .iter()
                    .find(|ticket| ticket.id == item.ticket)
                    .cloned()
            })
            .collect(),
        Evaluation::NotEvaluable { .. } => Vec::new(),
    };

    let mut touchpoints = evidence
        .touchpoints_of(scope, account.id, TIMELINE_LIMIT.saturating_add(1))
        .await?;
    let limit = usize::try_from(TIMELINE_LIMIT).unwrap_or(usize::MAX);
    let timeline_truncated = touchpoints.len() > limit;
    touchpoints.truncate(limit);

    let unlinked_tickets = evidence.unlinked_ticket_count(scope).await?;

    Ok(AccountDetail {
        account,
        evaluation,
        parameters,
        tickets,
        touchpoints,
        timeline_truncated,
        demonstration: is_demonstration(&sources),
        sources,
        unlinked_tickets,
    })
}
