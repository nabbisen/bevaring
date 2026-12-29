//! Pieces that several pages share.

use bevaring_core::signal::support_backlog::Evaluation;
use bevaring_core::time::Timestamp;
use bevaring_i18n::Catalogue;
use leptos::either::Either;
use leptos::prelude::*;

/// An instant as text in the language of the page.
///
/// An instant that cannot be shown as a date is shown as "not available",
/// never as a wrong date.
pub(crate) fn instant_text(messages: &dyn Catalogue, instant: Timestamp) -> String {
    match instant.utc() {
        Ok(utc) => messages.date_time_utc(utc.year, utc.month, utc.day, utc.hour, utc.minute),
        Err(_) => messages.not_applicable().to_owned(),
    }
}

/// An instant as a `<time>` element.
pub(crate) fn instant(messages: &dyn Catalogue, instant: Timestamp) -> impl IntoView + use<> {
    match instant.utc() {
        Ok(utc) => Either::Left(view! {
            <time datetime=utc.to_string()>
                {messages.date_time_utc(utc.year, utc.month, utc.day, utc.hour, utc.minute)}
            </time>
        }),
        Err(_) => Either::Right(messages.not_applicable()),
    }
}

/// Whether the data behind an evaluation is stale.
pub(crate) fn is_stale(evaluation: &Evaluation) -> bool {
    matches!(evaluation, Evaluation::Evaluated(finding) if finding.freshness.is_stale())
}

/// The state of a signal: a mark, the state in words, and a class for the
/// colour. The words carry the meaning; the mark and the colour repeat it.
pub(crate) fn status(messages: &dyn Catalogue, evaluation: &Evaluation) -> impl IntoView + use<> {
    let (class, mark, text) = match evaluation {
        Evaluation::NotEvaluable { .. } => (
            "status status-unknown",
            "?",
            messages.signal_not_evaluable(),
        ),
        Evaluation::Evaluated(finding) if finding.raised => {
            ("status status-raised", "\u{25b2}", messages.signal_raised())
        }
        Evaluation::Evaluated(_) => (
            "status status-clear",
            "\u{25cb}",
            messages.signal_not_raised(),
        ),
    };
    let stale = is_stale(evaluation).then(|| {
        view! {
            " "
            <span class="status status-stale">
                <span class="status-mark" aria-hidden="true">
                    "!"
                </span>
                " "
                {messages.data_stale()}
            </span>
        }
    });
    view! {
        <span class=class>
            <span class="status-mark" aria-hidden="true">
                {mark}
            </span>
            " "
            {text}
        </span>
        {stale}
    }
}
