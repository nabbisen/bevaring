//! English.

use crate::catalogue::{Catalogue, Phrases};
use crate::locale::Locale;

pub(crate) struct English;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// "1 ticket" or "3 tickets".
fn counted(count: u64, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("1 {singular}")
    } else {
        format!("{count} {plural}")
    }
}

impl Phrases for English {
    fn signed_in_as(&self, name: &str) -> String {
        format!("Signed in as {name}")
    }

    fn will_sign_in_as(&self, name: &str) -> String {
        format!("You will be signed in as {name}.")
    }

    fn accounts_caption(&self, count: usize) -> String {
        format!("Accounts you can see ({count})")
    }

    fn unlinked_tickets(&self, count: u32) -> String {
        if count == 1 {
            "1 support ticket is not linked to an account. It is not counted for any account."
                .to_owned()
        } else {
            format!(
                "{count} support tickets are not linked to an account. They are not counted for any account."
            )
        }
    }

    fn limit_unlinked_number(&self, count: u32) -> String {
        if count == 1 {
            "In this organization, 1 support ticket is not linked to an account.".to_owned()
        } else {
            format!("In this organization, {count} support tickets are not linked to an account.")
        }
    }

    fn window_note(&self, days: u64, end: &str) -> String {
        format!(
            "The window is the {} up to {end}.",
            counted(days, "day", "days")
        )
    }

    fn signal_summary_raised(&self, at_start: u32, at_end: u32, days: u64, end: &str) -> String {
        format!(
            "Open high-priority tickets rose from {at_start} to {at_end} in the {} up to {end}.",
            counted(days, "day", "days")
        )
    }

    fn signal_summary_not_raised(
        &self,
        at_start: u32,
        at_end: u32,
        days: u64,
        end: &str,
    ) -> String {
        format!(
            "Open high-priority tickets: {at_start} at the start of the {} up to {end}, {at_end} at the end.",
            counted(days, "day", "days")
        )
    }

    fn rule_conditions(&self, min_increase: u32, min_open: u32, days: u64) -> String {
        format!(
            "The signal compares the {} before support data was last received. It is raised when the number of unresolved high-priority tickets grew by at least {min_increase} in that period and at least {min_open} were open at its end.",
            counted(days, "day", "days")
        )
    }

    fn rule_version(&self, key: &str, version: u32) -> String {
        format!("Rule {key} (version {version})")
    }

    fn evaluated_at(&self, date_time: &str) -> String {
        format!("Evaluated: {date_time}")
    }

    fn data_received(&self, date_time: &str) -> String {
        format!("Support data last received: {date_time}")
    }

    fn data_stale_warning(&self, days: u64, date_time: &str) -> String {
        format!(
            "Warning: support data was last received {} ago ({date_time}). This result shows the state at that time and may be out of date.",
            counted(days, "day", "days")
        )
    }

    fn evidence_caption(&self, count: usize) -> String {
        format!("Tickets counted by this signal ({count})")
    }

    fn source(&self, name: &str) -> String {
        format!("Source: {name}")
    }

    fn received(&self, date_time: &str) -> String {
        format!("Received: {date_time}")
    }

    fn timeline_limited(&self, shown: usize) -> String {
        format!("The {shown} most recent touchpoints are shown.")
    }

    fn error_forbidden_body(&self, permission: &str) -> String {
        format!("Your role in this organization does not include this permission: {permission}.")
    }

    fn error_reference(&self, reference: &str) -> String {
        format!("Reference: {reference}")
    }

    fn date(&self, year: u16, month: u8, day: u8) -> String {
        match MONTHS.get(usize::from(month).wrapping_sub(1)) {
            Some(name) => format!("{day} {name} {year}"),
            None => format!("{year:04}-{month:02}-{day:02}"),
        }
    }

    fn date_time_utc(&self, year: u16, month: u8, day: u8, hour: u8, minute: u8) -> String {
        format!("{}, {hour:02}:{minute:02} UTC", self.date(year, month, day))
    }
}

impl Catalogue for English {
    fn locale(&self) -> Locale {
        Locale::En
    }

    fn between_sentences(&self) -> &'static str {
        " "
    }
}
