//! One account: the first signal with its explanation and its evidence, and
//! the timeline of touchpoints.

use bevaring_core::access::TenantRef;
use bevaring_core::account::Account;
use bevaring_core::evidence::{Priority, Source, SupportTicket, Touchpoint, TouchpointKind};
use bevaring_core::id::SourceId;
use bevaring_core::signal::support_backlog::{Evaluation, EvidenceRole, Finding, Parameters, RULE};
use bevaring_core::signal::{Freshness, NotEvaluableReason};
use bevaring_core::time::whole_days;
use bevaring_i18n::{Catalogue, catalogue};
use leptos::either::Either;
use leptos::prelude::*;

use crate::document::{self, Document, Frame};
use crate::links;
use crate::parts::{instant, instant_text, status};

#[cfg(test)]
mod tests;

/// One account with its signal, the evidence behind it, and its timeline.
#[derive(Debug, Clone, Copy)]
pub struct AccountDetailPage<'a> {
    /// The tenant.
    pub tenant: &'a TenantRef,
    /// The account.
    pub account: &'a Account,
    /// What the signal rule says about the account.
    pub evaluation: &'a Evaluation,
    /// The parameters the signal rule was evaluated with.
    pub parameters: Parameters,
    /// The tickets the evaluation refers to.
    pub tickets: &'a [SupportTicket],
    /// The most recent touchpoints, newest first.
    pub touchpoints: &'a [Touchpoint],
    /// Whether older touchpoints exist that are not shown.
    pub timeline_truncated: bool,
    /// The sources of the tenant, to name where evidence came from.
    pub sources: &'a [Source],
    /// The number of support tickets that are linked to no account.
    pub unlinked_tickets: u32,
}

fn priority_name(messages: &dyn Catalogue, priority: Priority) -> &'static str {
    match priority {
        Priority::Low => messages.priority_low(),
        Priority::Normal => messages.priority_normal(),
        Priority::High => messages.priority_high(),
        Priority::Urgent => messages.priority_urgent(),
    }
}

fn role_name(messages: &dyn Catalogue, role: EvidenceRole) -> &'static str {
    match role {
        EvidenceRole::OpenedInWindow => messages.role_opened_in_window(),
        EvidenceRole::OpenBeforeWindow => messages.role_open_before_window(),
        EvidenceRole::ResolvedInWindow => messages.role_resolved_in_window(),
    }
}

/// The touchpoints of one calendar day in UTC. The date is `None` for an
/// instant that cannot be shown as a date.
struct Day<'a> {
    date: Option<(u16, u8, u8)>,
    touchpoints: Vec<&'a Touchpoint>,
}

fn kind_name(messages: &dyn Catalogue, kind: TouchpointKind) -> &'static str {
    match kind {
        TouchpointKind::SupportTicketOpened => messages.touchpoint_ticket_opened(),
        TouchpointKind::SupportTicketResolved => messages.touchpoint_ticket_resolved(),
        TouchpointKind::Meeting => messages.touchpoint_meeting(),
        TouchpointKind::UsageObservation => messages.touchpoint_usage_observation(),
    }
}

impl AccountDetailPage<'_> {
    /// Renders the page.
    #[must_use]
    pub fn render(&self, frame: &Frame<'_>) -> Document {
        let messages = catalogue(frame.locale);
        document::render(
            frame,
            &[
                &self.account.name,
                messages.accounts(),
                &self.tenant.display_name,
            ],
            view! {
                <nav class="breadcrumb" aria-label=messages.breadcrumb()>
                    <ol>
                        <li>
                            <a href=links::accounts(&self.tenant.slug)
                                .to_string()>{messages.accounts()}</a>
                        </li>
                        <li aria-current="page">{self.account.name.clone()}</li>
                    </ol>
                </nav>
                <h1>{self.account.name.clone()}</h1>
                {self.signal_section(messages)}
                {self.timeline_section(messages)}
            },
        )
    }

    /// The name of a source, or "not available" when the source is unknown.
    fn source_name(&self, messages: &dyn Catalogue, source: SourceId) -> String {
        self.sources
            .iter()
            .find(|candidate| candidate.id == source)
            .map_or_else(
                || messages.not_applicable().to_owned(),
                |source| source.display_name.clone(),
            )
    }

    /// The signal: its state, what was observed, how recent the data is,
    /// how the rule decides, the evidence, and what it does not say.
    fn signal_section(&self, messages: &dyn Catalogue) -> impl IntoView + use<> {
        let observed = match self.evaluation {
            Evaluation::NotEvaluable {
                evaluated_at,
                reason: NotEvaluableReason::NoSupportData,
            } => Either::Left(view! {
                <p class="summary">{messages.signal_no_support_data()}</p>
                <ul class="facts">
                    <li>{messages.evaluated_at(&instant_text(messages, *evaluated_at))}</li>
                </ul>
            }),
            Evaluation::Evaluated(finding) => {
                // The counts are about the window, and the window ends when
                // data was last received. The sentence says when that was,
                // and never "now".
                let days = whole_days(finding.parameters.window);
                let end = instant_text(messages, finding.window.end);
                let summary = if finding.raised {
                    messages.signal_summary_raised(
                        finding.open_at_start,
                        finding.open_at_end,
                        days,
                        &end,
                    )
                } else {
                    messages.signal_summary_not_raised(
                        finding.open_at_start,
                        finding.open_at_end,
                        days,
                        &end,
                    )
                };
                // Stale data is said first, before any number is read.
                let (warning, received) = match finding.freshness {
                    Freshness::Stale { horizon, age } => (
                        Some(view! {
                            <p class="warning">
                                <strong>
                                    {messages
                                        .data_stale_warning(
                                            whole_days(age),
                                            &instant_text(messages, horizon),
                                        )}
                                </strong>
                            </p>
                        }),
                        None,
                    ),
                    Freshness::Fresh { horizon } => (
                        None,
                        Some(view! {
                            <li>{messages.data_received(&instant_text(messages, horizon))}</li>
                        }),
                    ),
                };
                // A signal that is not raised on old data is no
                // reassurance, and the page says so.
                let not_met = (!finding.raised).then(|| {
                    let text = if finding.freshness.is_stale() {
                        messages.signal_stale_not_raised()
                    } else {
                        messages.signal_conditions_not_met()
                    };
                    view! { <p>{text}</p> }
                });
                Either::Right(view! {
                    {warning}
                    <p class="summary">{summary}</p>
                    {not_met}
                    <ul class="facts">
                        <li>
                            {messages.evaluated_at(&instant_text(messages, finding.evaluated_at))}
                        </li>
                        {received}
                    </ul>
                })
            }
        };

        let evidence = match self.evaluation {
            Evaluation::Evaluated(finding) => Some(view! {
                <h3>{messages.evidence_heading()}</h3>
                {self.evidence(messages, finding)}
            }),
            Evaluation::NotEvaluable { .. } => None,
        };

        // One text: the view writes an empty text as a space, and between
        // two sentences Japanese has none.
        let unlinked = (self.unlinked_tickets > 0).then(|| {
            let number = messages.limit_unlinked_number(self.unlinked_tickets);
            [messages.between_sentences(), &number].concat()
        });

        view! {
            <section class="signal" aria-labelledby="signal-heading">
                <h2 id="signal-heading">{messages.signal_heading()}</h2>
                <p class="signal-status">{status(messages, self.evaluation)}</p>
                {observed}
                <h3>{messages.rule_heading()}</h3>
                <p>
                    {messages
                        .rule_conditions(
                            self.parameters.min_increase,
                            self.parameters.min_open,
                            whole_days(self.parameters.window),
                        )}
                </p>
                <p class="meta">{messages.rule_version(RULE.key, RULE.version)}</p>
                {evidence}
                <h3>{messages.limits_heading()}</h3>
                <ul class="limits">
                    <li>{messages.limit_priority_history()}</li>
                    <li>{messages.limit_unlinked()}{unlinked}</li>
                    <li>{messages.limit_not_a_prediction()}</li>
                </ul>
            </section>
        }
    }

    /// The tickets a finding counted, one row for each, in its order.
    fn evidence(&self, messages: &dyn Catalogue, finding: &Finding) -> impl IntoView + use<> {
        if finding.evidence.is_empty() {
            return Either::Left(view! { <p class="empty">{messages.evidence_empty()}</p> });
        }
        let rows = finding
            .evidence
            .iter()
            .map(|item| {
                let role = role_name(messages, item.role);
                match self.tickets.iter().find(|ticket| ticket.id == item.ticket) {
                    Some(ticket) => {
                        let resolved = match ticket.resolved_at {
                            Some(at) => Either::Left(instant(messages, at)),
                            None => Either::Right(messages.not_resolved()),
                        };
                        Either::Left(view! {
                            <tr>
                                <th scope="row">
                                    <span class="reference">{ticket.external_ref.clone()}</span>
                                    " "
                                    {ticket.subject.clone()}
                                </th>
                                <td>{priority_name(messages, ticket.priority)}</td>
                                <td>{instant(messages, ticket.opened_at)}</td>
                                <td>{resolved}</td>
                                <td>{role}</td>
                                <td>{self.source_name(messages, ticket.source)}</td>
                            </tr>
                        })
                    }
                    // A counted ticket is always listed, even when its
                    // details were not delivered with the page.
                    None => Either::Right(view! {
                        <tr>
                            <th scope="row">{messages.not_applicable()}</th>
                            <td>{messages.not_applicable()}</td>
                            <td>{messages.not_applicable()}</td>
                            <td>{messages.not_applicable()}</td>
                            <td>{role}</td>
                            <td>{messages.not_applicable()}</td>
                        </tr>
                    }),
                }
            })
            .collect_view();
        Either::Right(view! {
            <div class="table-wrap" role="region" aria-labelledby="evidence-caption" tabindex="0">
                <table>
                    <caption id="evidence-caption">
                        {messages.evidence_caption(finding.evidence.len())}
                    </caption>
                    <thead>
                        <tr>
                            <th scope="col">{messages.column_ticket()}</th>
                            <th scope="col">{messages.column_priority()}</th>
                            <th scope="col">{messages.column_opened()}</th>
                            <th scope="col">{messages.column_resolved()}</th>
                            <th scope="col">{messages.column_counted_as()}</th>
                            <th scope="col">{messages.column_source()}</th>
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        })
    }

    /// The touchpoints, newest first, grouped by calendar day in UTC.
    fn timeline_section(&self, messages: &dyn Catalogue) -> impl IntoView + use<> {
        let content = if self.touchpoints.is_empty() {
            Either::Left(view! { <p class="empty">{messages.timeline_empty()}</p> })
        } else {
            let mut days: Vec<Day<'_>> = Vec::new();
            for touchpoint in self.touchpoints {
                let date = touchpoint.occurred_at.utc().ok().map(|utc| utc.date());
                match days.last_mut() {
                    Some(day) if day.date == date => day.touchpoints.push(touchpoint),
                    _ => days.push(Day {
                        date,
                        touchpoints: vec![touchpoint],
                    }),
                }
            }
            let groups = days
                .into_iter()
                .map(|day| {
                    let heading = day.date.map_or_else(
                        || messages.not_applicable().to_owned(),
                        |(year, month, day)| messages.date(year, month, day),
                    );
                    let items = day
                        .touchpoints
                        .into_iter()
                        .map(|touchpoint| self.touchpoint(messages, touchpoint))
                        .collect_view();
                    view! {
                        <li>
                            <h3>{heading}</h3>
                            <ul>{items}</ul>
                        </li>
                    }
                })
                .collect_view();
            Either::Right(view! { <ol class="timeline">{groups}</ol> })
        };
        let limited = self.timeline_truncated.then(|| {
            view! { <p class="meta">{messages.timeline_limited(self.touchpoints.len())}</p> }
        });
        view! {
            <section class="timeline-section" aria-labelledby="timeline-heading">
                <h2 id="timeline-heading">{messages.timeline_heading()}</h2>
                {limited}
                {content}
            </section>
        }
    }

    fn touchpoint(
        &self,
        messages: &dyn Catalogue,
        touchpoint: &Touchpoint,
    ) -> impl IntoView + use<> {
        let summary = (!touchpoint.summary.is_empty())
            .then(|| view! { <p class="touchpoint-summary">{touchpoint.summary.clone()}</p> });
        view! {
            <li class="touchpoint">
                <p class="touchpoint-kind">{kind_name(messages, touchpoint.kind)}</p>
                {summary}
                <p class="meta">
                    {instant(messages, touchpoint.occurred_at)}
                    " \u{b7} "
                    {messages.source(&self.source_name(messages, touchpoint.source))}
                    " \u{b7} "
                    {messages.received(&instant_text(messages, touchpoint.received_at))}
                </p>
            </li>
        }
    }
}
