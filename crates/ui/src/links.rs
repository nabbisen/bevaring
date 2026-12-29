//! The addresses that pages link to.
//!
//! An [`Href`] can be made only by the functions of this module, so a page
//! never links to an address that was assembled from request input. The
//! gateway parses the same addresses back into routes, and its tests check
//! that the two agree.

use core::fmt;

use bevaring_core::id::{AccountId, TenantSlug};
use bevaring_i18n::Locale;

#[cfg(test)]
mod tests;

/// The address of the stylesheet.
pub const STYLESHEET: &str = "/assets/app.css";

/// The address of the icon.
pub const ICON: &str = "/assets/favicon.svg";

/// The name of the query parameter that chooses the language.
pub const LOCALE_PARAMETER: &str = "lang";

/// The address of a page: an absolute path on this site, without a query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Href(String);

impl Href {
    /// The path.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The address of the same page in another language.
    #[must_use]
    pub fn in_locale(&self, locale: Locale) -> String {
        format!("{}?{LOCALE_PARAMETER}={}", self.0, locale.tag())
    }
}

impl fmt::Display for Href {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// The start page: the organizations of the person.
#[must_use]
pub fn home() -> Href {
    Href("/".to_owned())
}

/// The accounts of a tenant.
#[must_use]
pub fn accounts(tenant: &TenantSlug) -> Href {
    Href(format!("/t/{}/accounts", tenant.as_str()))
}

/// One account of a tenant.
#[must_use]
pub fn account(tenant: &TenantSlug, account: AccountId) -> Href {
    Href(format!("/t/{}/accounts/{account}", tenant.as_str()))
}
