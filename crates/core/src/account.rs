//! Customer accounts.

use crate::id::{AccountId, UserId};

/// A customer company of a tenant.
///
/// Bevaring is not the system of record for an account. The record here is
/// the anchor to which evidence, signals and actions are attached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// The identifier.
    pub id: AccountId,
    /// The name of the company, as the tenant knows it.
    pub name: String,
    /// The user who is responsible for the account, if one is assigned.
    pub owner: Option<UserId>,
}
