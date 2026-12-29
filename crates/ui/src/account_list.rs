//! The accounts of a tenant, each with the state of the first signal.

use bevaring_core::access::TenantRef;
use bevaring_core::account::Account;
use bevaring_core::signal::support_backlog::{Evaluation, Parameters, Window};
use bevaring_core::time::whole_days;
use bevaring_i18n::catalogue;
use leptos::either::Either;
use leptos::prelude::*;

use crate::document::{self, Document, Frame};
use crate::links;
use crate::parts::{instant_text, status};

#[cfg(test)]
mod tests;

/// One account in the list.
#[derive(Debug, Clone, Copy)]
pub struct AccountListRow<'a> {
    /// The account.
    pub account: &'a Account,
    /// What the signal rule says about it.
    pub evaluation: &'a Evaluation,
}

/// The accounts a person can see in a tenant.
#[derive(Debug, Clone, Copy)]
pub struct AccountListPage<'a> {
    /// The tenant.
    pub tenant: &'a TenantRef,
    /// The accounts, in the order they are shown.
    pub rows: &'a [AccountListRow<'a>],
    /// The parameters the signal rule was evaluated with.
    pub parameters: Parameters,
    /// The period the signal rule observed. `None` when the tenant has no
    /// support data: no signal was evaluated then.
    pub window: Option<Window>,
    /// The number of support tickets that are linked to no account.
    pub unlinked_tickets: u32,
}

impl AccountListPage<'_> {
    /// Renders the page.
    #[must_use]
    pub fn render(&self, frame: &Frame<'_>) -> Document {
        let messages = catalogue(frame.locale);
        // The counts of the table are about this period. It ends when
        // support data was last received, which the note says.
        let window_note = self.window.map(|window| {
            let days = whole_days(self.parameters.window);
            let end = instant_text(messages, window.end);
            view! { " " <span class="detail">{messages.window_note(days, &end)}</span> }
        });

        let unlinked = (self.unlinked_tickets > 0).then(|| {
            view! { <p class="notice">{messages.unlinked_tickets(self.unlinked_tickets)}</p> }
        });

        let content = if self.rows.is_empty() {
            Either::Left(view! { <p class="empty">{messages.accounts_empty()}</p> })
        } else {
            let rows = self
                .rows
                .iter()
                .map(|row| {
                    // Counts exist only when the rule was evaluated. Missing
                    // data is said in words and never shown as a number.
                    let (at_start, at_end) = match row.evaluation {
                        Evaluation::Evaluated(finding) => (
                            finding.open_at_start.to_string(),
                            finding.open_at_end.to_string(),
                        ),
                        Evaluation::NotEvaluable { .. } => (
                            messages.not_applicable().to_owned(),
                            messages.not_applicable().to_owned(),
                        ),
                    };
                    view! {
                        <tr>
                            <th scope="row">
                                <a href=links::account(&self.tenant.slug, row.account.id)
                                    .to_string()>{row.account.name.clone()}</a>
                            </th>
                            <td>{status(messages, row.evaluation)}</td>
                            <td class="number">{at_start}</td>
                            <td class="number">{at_end}</td>
                        </tr>
                    }
                })
                .collect_view();
            Either::Right(view! {
                <div class="table-wrap" role="region" aria-labelledby="accounts-caption" tabindex="0">
                    <table>
                        <caption id="accounts-caption">
                            {messages.accounts_caption(self.rows.len())}
                            {window_note}
                        </caption>
                        <thead>
                            <tr>
                                <th scope="col">{messages.column_account()}</th>
                                <th scope="col">{messages.column_signal()}</th>
                                <th scope="col" class="phrase">{messages.column_open_at_start()}</th>
                                <th scope="col" class="phrase">{messages.column_open_at_end()}</th>
                            </tr>
                        </thead>
                        <tbody>{rows}</tbody>
                    </table>
                </div>
            })
        };

        document::render(
            frame,
            &[messages.accounts(), &self.tenant.display_name],
            view! {
                <h1>{messages.accounts()}</h1>
                {unlinked}
                {content}
            },
        )
    }
}
