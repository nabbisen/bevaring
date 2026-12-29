//! The start page: the organizations of the person.

use bevaring_core::access::{Membership, Permission, Role};
use bevaring_i18n::{Catalogue, catalogue};
use leptos::either::Either;
use leptos::prelude::*;

use crate::document::{self, Document, Frame};
use crate::links;

#[cfg(test)]
mod tests;

/// The organizations a person is a member of.
#[derive(Debug, Clone, Copy)]
pub struct HomePage<'a> {
    /// The memberships of the person.
    pub memberships: &'a [Membership],
}

/// The name of a role in the language of the page.
pub(crate) fn role_name(messages: &dyn Catalogue, role: Role) -> &'static str {
    match role {
        Role::Csm => messages.role_csm(),
        Role::CsManager => messages.role_cs_manager(),
        Role::IntegrationOperator => messages.role_integration_operator(),
        Role::TenantAdmin => messages.role_tenant_admin(),
        Role::ReadOnly => messages.role_read_only(),
    }
}

impl HomePage<'_> {
    /// Renders the page.
    #[must_use]
    pub fn render(&self, frame: &Frame<'_>) -> Document {
        let messages = catalogue(frame.locale);

        let content = if self.memberships.is_empty() {
            Either::Left(view! { <p class="empty">{messages.home_empty()}</p> })
        } else {
            let items = self
                .memberships
                .iter()
                .map(|membership| {
                    let name = membership.tenant.display_name.clone();
                    let role = role_name(messages, membership.role);
                    // A link is offered only where the role can open the page.
                    let opens = membership
                        .role
                        .permissions()
                        .contains(&Permission::AccountRead);
                    let organization = if opens {
                        Either::Left(view! {
                            <a href=links::accounts(&membership.tenant.slug).to_string()>
                                {name}
                            </a>
                        })
                    } else {
                        Either::Right(view! { <span class="organization-name">{name}</span> })
                    };
                    // The role is named first, and then what is said about it.
                    let no_pages = (!opens).then(|| {
                        view! {
                            " "
                            <span class="meta detail">{messages.home_no_pages_for_role()}</span>
                        }
                    });
                    view! {
                        <li>
                            {organization}
                            " "
                            <span class="meta role">{role}</span>
                            {no_pages}
                        </li>
                    }
                })
                .collect_view();
            Either::Right(view! { <ul class="organizations">{items}</ul> })
        };

        document::render(
            frame,
            &[messages.home_title()],
            view! {
                <h1>{messages.home_title()}</h1>
                {content}
            },
        )
    }
}
