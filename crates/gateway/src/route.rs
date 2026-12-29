//! The addresses of the pages, as a type.

use bevaring_core::id::{AccountId, TenantSlug};
use bevaring_ui::links::{self, Href};

#[cfg(test)]
mod tests;

/// A page.
///
/// Every page has exactly one path. A path that differs in any character
/// from the one [`Route::href`] returns is not a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// The start page: the organizations of the person.
    Home,
    /// The accounts of a tenant.
    Accounts {
        /// The tenant the path names. It is a selector, not a proof of
        /// access.
        tenant: TenantSlug,
    },
    /// One account of a tenant.
    Account {
        /// The tenant the path names.
        tenant: TenantSlug,
        /// The account the path names.
        account: AccountId,
    },
}

/// The route name that logs use for a path that is no page.
pub const UNMATCHED: &str = "unmatched";

impl Route {
    /// Parses the path of a request. `None` when no page has this path.
    #[must_use]
    pub fn parse(path: &str) -> Option<Self> {
        let rest = path.strip_prefix('/')?;
        if rest.is_empty() {
            return Some(Self::Home);
        }
        let mut segments = rest.split('/');
        let route = match (
            segments.next()?,
            segments.next(),
            segments.next(),
            segments.next(),
        ) {
            ("t", Some(tenant), Some("accounts"), None) => Self::Accounts {
                tenant: tenant.parse().ok()?,
            },
            ("t", Some(tenant), Some("accounts"), Some(account)) => Self::Account {
                tenant: tenant.parse().ok()?,
                account: account.parse().ok()?,
            },
            _ => return None,
        };
        segments.next().is_none().then_some(route)
    }

    /// The path of the page.
    #[must_use]
    pub fn href(&self) -> Href {
        match self {
            Self::Home => links::home(),
            Self::Accounts { tenant } => links::accounts(tenant),
            Self::Account { tenant, account } => links::account(tenant, *account),
        }
    }

    /// The shape of the path, for logs. It contains no value of a request.
    #[must_use]
    pub const fn pattern(&self) -> &'static str {
        match self {
            Self::Home => "/",
            Self::Accounts { .. } => "/t/{tenant}/accounts",
            Self::Account { .. } => "/t/{tenant}/accounts/{account}",
        }
    }
}
