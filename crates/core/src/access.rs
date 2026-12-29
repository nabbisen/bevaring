//! Who may access what.
//!
//! Access to a tenant's data needs a [`TenantScope`]. A scope has no public
//! constructor: the only way to obtain one is to ask a [`Principal`] for the
//! scope of a tenant in which it has a membership. Every port of the data
//! plane takes a `&TenantScope`, so a tenant identifier that was merely read
//! from a request cannot reach a repository.
//!
//! A use case requires a [`Permission`], never a [`Role`]. A role is only a
//! named set of permissions.

use core::fmt;

use crate::id::{TenantId, TenantSlug, UserId};

#[cfg(test)]
mod tests;

/// One thing a person may do. Permissions are atomic and independent of
/// role names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Permission {
    /// List and view the accounts in scope.
    AccountRead,
    /// View the touchpoints and tickets of the accounts in scope.
    EvidenceRead,
    /// View signals and the evidence behind them.
    SignalRead,
}

impl Permission {
    /// Every permission.
    pub const ALL: [Self; 3] = [Self::AccountRead, Self::EvidenceRead, Self::SignalRead];

    /// The stable name of the permission.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::AccountRead => "account.read",
            Self::EvidenceRead => "evidence.read",
            Self::SignalRead => "signal.read",
        }
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.key())
    }
}

/// A named set of permissions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// Customer Success Manager.
    Csm,
    /// Manager of a Customer Success team.
    CsManager,
    /// Keeps connected sources and ingestion reliable.
    IntegrationOperator,
    /// Manages the tenant: people, roles, settings.
    TenantAdmin,
    /// Reads, and changes nothing.
    ReadOnly,
}

impl Role {
    /// Every role.
    pub const ALL: [Self; 5] = [
        Self::Csm,
        Self::CsManager,
        Self::IntegrationOperator,
        Self::TenantAdmin,
        Self::ReadOnly,
    ];

    /// The stable name of the role, as it is stored.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Csm => "csm",
            Self::CsManager => "cs_manager",
            Self::IntegrationOperator => "integration_operator",
            Self::TenantAdmin => "tenant_admin",
            Self::ReadOnly => "read_only",
        }
    }

    /// The role with this stored name.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.key() == key)
    }

    /// The permissions this role holds.
    ///
    /// A tenant administrator and an integration operator hold no permission
    /// to read customer content: administrative authority is not content
    /// access.
    #[must_use]
    pub const fn permissions(self) -> &'static [Permission] {
        match self {
            Self::Csm | Self::CsManager | Self::ReadOnly => &Permission::ALL,
            Self::IntegrationOperator | Self::TenantAdmin => &[],
        }
    }
}

/// Which accounts of a tenant a membership covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AccountScope {
    /// Every account of the tenant.
    All,
    /// The accounts the person owns.
    Assigned,
}

impl AccountScope {
    /// Every account scope.
    pub const ALL: [Self; 2] = [Self::All, Self::Assigned];

    /// The stable name of the scope, as it is stored.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Assigned => "assigned",
        }
    }

    /// The scope with this stored name.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scope| scope.key() == key)
    }
}

/// A tenant, as far as a person who belongs to it needs to know it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantRef {
    /// The identifier.
    pub id: TenantId,
    /// The name that addresses the tenant in a URL.
    pub slug: TenantSlug,
    /// The name shown to people.
    pub display_name: String,
}

/// An active membership of a user in a tenant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Membership {
    /// The tenant.
    pub tenant: TenantRef,
    /// The role of the user in that tenant.
    pub role: Role,
    /// The accounts of that tenant the membership covers.
    pub account_scope: AccountScope,
}

/// The reason an access was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AccessError {
    /// The principal has no active membership in the tenant. A tenant that
    /// does not exist gives the same answer.
    #[error("no membership in this tenant")]
    NoMembership,
    /// The membership does not hold the permission.
    #[error("permission {permission} is required")]
    PermissionDenied {
        /// The permission that is missing.
        permission: Permission,
    },
}

/// An authenticated user and the tenants it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Principal {
    user: UserId,
    display_name: String,
    memberships: Vec<Membership>,
}

impl Principal {
    /// Builds the principal from a record of the tenant directory.
    ///
    /// This is the trust anchor of the access model: whoever calls it
    /// decides which tenants a request may reach. It is called by the
    /// directory adapter, after authentication, with **active** memberships
    /// only, and by tests. A gate restricts every other call site.
    #[must_use]
    pub fn from_directory(
        user: UserId,
        display_name: String,
        memberships: Vec<Membership>,
    ) -> Self {
        Self {
            user,
            display_name,
            memberships,
        }
    }

    /// The user.
    #[must_use]
    pub const fn user(&self) -> UserId {
        self.user
    }

    /// The name shown to people.
    #[must_use]
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// The active memberships.
    #[must_use]
    pub fn memberships(&self) -> &[Membership] {
        &self.memberships
    }

    /// The scope for the tenant that `slug` names.
    ///
    /// `slug` is a selector taken from a request. It proves nothing: the
    /// scope exists only when this principal has a membership in that
    /// tenant.
    ///
    /// # Errors
    ///
    /// Returns [`AccessError::NoMembership`] when the principal has no
    /// membership in the tenant, whether or not the tenant exists.
    pub fn scope_for(&self, slug: &TenantSlug) -> Result<TenantScope, AccessError> {
        self.memberships
            .iter()
            .find(|membership| membership.tenant.slug == *slug)
            .map(|membership| TenantScope {
                tenant: membership.tenant.clone(),
                user: self.user,
                role: membership.role,
                account_scope: membership.account_scope,
            })
            .ok_or(AccessError::NoMembership)
    }
}

/// The right to act in one tenant, for one user, with one role.
///
/// See the [module documentation](self) for how a scope is obtained and why
/// it cannot be forged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantScope {
    tenant: TenantRef,
    user: UserId,
    role: Role,
    account_scope: AccountScope,
}

impl TenantScope {
    /// The tenant.
    #[must_use]
    pub const fn tenant(&self) -> &TenantRef {
        &self.tenant
    }

    /// The identifier of the tenant.
    #[must_use]
    pub const fn tenant_id(&self) -> TenantId {
        self.tenant.id
    }

    /// The user who acts.
    #[must_use]
    pub const fn user(&self) -> UserId {
        self.user
    }

    /// The role of the user in the tenant.
    #[must_use]
    pub const fn role(&self) -> Role {
        self.role
    }

    /// The accounts the scope covers.
    #[must_use]
    pub const fn account_scope(&self) -> AccountScope {
        self.account_scope
    }

    /// Whether the scope holds the permission.
    #[must_use]
    pub fn permits(&self, permission: Permission) -> bool {
        self.role.permissions().contains(&permission)
    }

    /// Requires the permission.
    ///
    /// # Errors
    ///
    /// Returns [`AccessError::PermissionDenied`] when the scope does not
    /// hold the permission.
    pub fn require(&self, permission: Permission) -> Result<(), AccessError> {
        if self.permits(permission) {
            Ok(())
        } else {
            Err(AccessError::PermissionDenied { permission })
        }
    }

    /// The owner whose accounts are visible, or `None` when every account
    /// of the tenant is.
    #[must_use]
    pub const fn account_owner_filter(&self) -> Option<UserId> {
        match self.account_scope {
            AccountScope::All => None,
            AccountScope::Assigned => Some(self.user),
        }
    }
}
