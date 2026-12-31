#!/usr/bin/env python3
"""The demonstration data of Bevaring.

Usage:
    python3 -B tools/seed.py            # print the SQL
    python3 -B tools/dev.py seed        # load it into the local database

Everything here is fictional. The companies and people do not exist, and no
value was taken from a real system. The data exists to show the product and
to test it from end to end:

* ``sorano`` has fresh support data and accounts in every state of the first
  signal;
* ``kumori`` has support data that was last received nine days ago, so its
  results carry a staleness warning;
* ``hoshi`` has a source that never delivered, so nothing can be evaluated.

Instants are generated relative to the moment of seeding, and nothing in the
data is later than the last delivery of its source. A result is about the 14
days before that delivery, so the pages say the same however long ago the
data was seeded; three days after seeding, the results of ``sorano`` carry
the staleness warning too. Identifiers are fixed, so that addresses stay the
same between seedings.

The generator replaces all rows of the local database. It is never run
against a hosted database: the tools only ever pass ``--local``.
"""

from __future__ import annotations

import sys
import time

HOUR_MS = 3_600_000
DAY_MS = 24 * HOUR_MS

# The kinds of records, as the second group of an identifier.
TENANT, USER, ACCOUNT, SOURCE, TICKET, TOUCHPOINT = range(1, 7)


def uid(kind: int, number: int) -> str:
    """A fixed, canonical identifier in the shape of a UUID version 7."""
    return f"0192{kind:04x}-0000-7000-8000-{number:012x}"


# --- people ---------------------------------------------------------------

MIKA = uid(USER, 1)  # customer success team manager at sorano
KENJI = uid(USER, 2)  # customer success manager at sorano, assigned accounts
AYA = uid(USER, 3)  # read-only member at sorano
REN = uid(USER, 4)  # organization administrator at sorano
NOA = uid(USER, 5)  # team manager at kumori and hoshi
TARO = uid(USER, 6)  # inactive user

USERS = [
    (MIKA, "Mika Sato", "active"),
    (KENJI, "Kenji Mori", "active"),
    (AYA, "Aya Ito", "active"),
    (REN, "Ren Abe", "active"),
    (NOA, "Noa Kato", "active"),
    (TARO, "Taro Endo", "inactive"),
]

# The names `tools/dev.py serve --as NAME` accepts.
PERSONAS = {
    "manager": MIKA,
    "csm": KENJI,
    "viewer": AYA,
    "admin": REN,
    "other": NOA,
    "inactive": TARO,
}

# --- tenants --------------------------------------------------------------

SORANO = uid(TENANT, 1)
KUMORI = uid(TENANT, 2)
HOSHI = uid(TENANT, 3)

TENANTS = [
    (SORANO, "sorano", "Sorano Systems", "ja"),
    (KUMORI, "kumori", "Kumori Analytics", "en"),
    (HOSHI, "hoshi", "Hoshi Works", "ja"),
]

MEMBERSHIPS = [
    (SORANO, MIKA, "cs_manager", "all", "active"),
    (SORANO, KENJI, "csm", "assigned", "active"),
    (SORANO, AYA, "read_only", "all", "active"),
    (SORANO, REN, "tenant_admin", "all", "active"),
    (SORANO, TARO, "csm", "assigned", "active"),
    (KUMORI, NOA, "cs_manager", "all", "active"),
    (HOSHI, NOA, "cs_manager", "all", "active"),
]

# --- accounts -------------------------------------------------------------

KITA = uid(ACCOUNT, 1)
AOZORA = uid(ACCOUNT, 2)
MINATO = uid(ACCOUNT, 3)
HINODE = uid(ACCOUNT, 4)
YAMABUKI = uid(ACCOUNT, 5)
SHIRAKABA = uid(ACCOUNT, 6)
TSUBAME = uid(ACCOUNT, 7)
KASUMI = uid(ACCOUNT, 8)
GINGA = uid(ACCOUNT, 9)
NAGISA = uid(ACCOUNT, 10)

ACCOUNTS = [
    (SORANO, KITA, "Kita Robotics", KENJI),
    (SORANO, AOZORA, "Aozora Logistics", KENJI),
    (SORANO, MINATO, "Minato Retail", MIKA),
    (SORANO, HINODE, "Hinode Foods", None),
    (SORANO, YAMABUKI, "Yamabuki Trading", KENJI),
    (SORANO, SHIRAKABA, "Shirakaba Clinic", MIKA),
    (KUMORI, TSUBAME, "Tsubame Freight", NOA),
    (KUMORI, KASUMI, "Kasumi Media", None),
    (HOSHI, GINGA, "Ginga Labs", NOA),
    (HOSHI, NAGISA, "Nagisa Hotels", None),
]

# --- sources: (tenant, id, name, hours since the last delivery or None) -----

# In this version a tenant has one source, of the kind `demonstration`, and
# it delivers everything: tickets, meetings and usage observations.

SORANO_DATA = uid(SOURCE, 1)
KUMORI_DATA = uid(SOURCE, 2)
HOSHI_DATA = uid(SOURCE, 3)

SOURCES = [
    (SORANO, SORANO_DATA, "Sorano demonstration data", 6),
    (KUMORI, KUMORI_DATA, "Kumori demonstration data", 9 * 24),
    (HOSHI, HOSHI_DATA, "Hoshi demonstration data", None),
]

# --- tickets ----------------------------------------------------------------
# (tenant, source, number, account, reference, subject, priority,
#  opened days ago, resolved days ago or None)

TICKETS = [
    # Kita Robotics: two open at the start of the window, four at its end.
    # The signal is raised.
    (SORANO, SORANO_DATA, 1, KITA, "SD-1041", "Robot arm controller loses its connection", "high", 40, None),
    (SORANO, SORANO_DATA, 2, KITA, "SD-1077", "Firmware update fails on line 3", "urgent", 20, 3),
    (SORANO, SORANO_DATA, 3, KITA, "SD-1102", "Dashboard shows no data since Monday", "high", 10, None),
    (SORANO, SORANO_DATA, 4, KITA, "SD-1110", "Batch export ends with a timeout", "urgent", 6, None),
    (SORANO, SORANO_DATA, 5, KITA, "SD-1118", "Invoice does not match the contract", "high", 2, None),
    (SORANO, SORANO_DATA, 6, KITA, "SD-1109", "How to add a user", "normal", 5, None),
    # Aozora Logistics: one open at the start and at the end.
    (SORANO, SORANO_DATA, 7, AOZORA, "SD-1050", "Route report is missing two depots", "high", 30, None),
    # Minato Retail: three open, none new. Many open tickets are not an increase.
    (SORANO, SORANO_DATA, 8, MINATO, "SD-0988", "Stock sync runs twice a night", "high", 60, None),
    (SORANO, SORANO_DATA, 9, MINATO, "SD-1012", "Price labels print in the wrong size", "high", 45, None),
    (SORANO, SORANO_DATA, 10, MINATO, "SD-1049", "Returns are booked to the wrong store", "urgent", 30, None),
    # Yamabuki Trading: three open at the start of the window, two resolved in it.
    (SORANO, SORANO_DATA, 11, YAMABUKI, "SD-1031", "Customs form is rejected", "high", 35, 5),
    (SORANO, SORANO_DATA, 12, YAMABUKI, "SD-1036", "Exchange rates are a day late", "high", 30, 2),
    (SORANO, SORANO_DATA, 13, YAMABUKI, "SD-1044", "Order import skips the last row", "urgent", 25, None),
    # Shirakaba Clinic: nothing of high priority.
    (SORANO, SORANO_DATA, 14, SHIRAKABA, "SD-1099", "Request for a training session", "low", 8, None),
    (SORANO, SORANO_DATA, 15, SHIRAKABA, "SD-1105", "Change of the billing address", "normal", 4, 3),
    # Linked to no account: counted for none, and said so on the pages.
    (SORANO, SORANO_DATA, 16, None, "SD-1113", "Outage report from an unknown sender", "urgent", 3, None),
    (SORANO, SORANO_DATA, 17, None, "SD-1116", "Question about the trial", "normal", 2, None),
    # Tsubame Freight: four opened before the last delivery, nine days ago.
    (KUMORI, KUMORI_DATA, 18, TSUBAME, "KD-0311", "Tracking page shows the wrong depot", "high", 12, None),
    (KUMORI, KUMORI_DATA, 19, TSUBAME, "KD-0314", "Weekly report arrives empty", "high", 11, None),
    (KUMORI, KUMORI_DATA, 20, TSUBAME, "KD-0317", "Login loops after the password change", "urgent", 10, None),
    (KUMORI, KUMORI_DATA, 21, TSUBAME, "KD-0318", "Export misses the weight column", "high", 10, None),
]

# --- touchpoints ------------------------------------------------------------
# (tenant, source, number, account, kind, hours ago, summary, ticket number)

TOUCHPOINTS = [
    (SORANO, SORANO_DATA, 1, KITA, "support_ticket_opened", 40 * 24, "SD-1041 opened: Robot arm controller loses its connection", 1),
    (SORANO, SORANO_DATA, 2, KITA, "support_ticket_opened", 20 * 24, "SD-1077 opened: Firmware update fails on line 3", 2),
    (SORANO, SORANO_DATA, 3, KITA, "meeting", 12 * 24 + 3, "Quarterly business review with the operations lead", None),
    (SORANO, SORANO_DATA, 4, KITA, "support_ticket_opened", 10 * 24, "SD-1102 opened: Dashboard shows no data since Monday", 3),
    (SORANO, SORANO_DATA, 5, KITA, "usage_observation", 7 * 24, "Weekly active users fell from 42 to 31", None),
    (SORANO, SORANO_DATA, 6, KITA, "support_ticket_opened", 6 * 24, "SD-1110 opened: Batch export ends with a timeout", 4),
    (SORANO, SORANO_DATA, 7, KITA, "support_ticket_resolved", 3 * 24, "SD-1077 resolved: Firmware update fails on line 3", 2),
    (SORANO, SORANO_DATA, 8, KITA, "support_ticket_opened", 2 * 24, "SD-1118 opened: Invoice does not match the contract", 5),
    (SORANO, SORANO_DATA, 9, KITA, "meeting", 2 * 24 - 5, "Escalation call with the plant manager", None),
    (SORANO, SORANO_DATA, 10, AOZORA, "support_ticket_opened", 30 * 24, "SD-1050 opened: Route report is missing two depots", 7),
    (SORANO, SORANO_DATA, 11, AOZORA, "meeting", 9 * 24, "Monthly check-in", None),
    (SORANO, SORANO_DATA, 12, MINATO, "meeting", 16 * 24, "Renewal preparation with the store systems team", None),
    (SORANO, SORANO_DATA, 13, HINODE, "meeting", 20 * 24, "Introduction of the new success manager", None),
    (SORANO, SORANO_DATA, 14, YAMABUKI, "support_ticket_resolved", 5 * 24, "SD-1031 resolved: Customs form is rejected", 11),
    (SORANO, SORANO_DATA, 15, YAMABUKI, "support_ticket_resolved", 2 * 24, "SD-1036 resolved: Exchange rates are a day late", 12),
    (SORANO, SORANO_DATA, 16, None, "meeting", 4 * 24, "Meeting with an attendee from an unknown company", None),
    (KUMORI, KUMORI_DATA, 17, TSUBAME, "support_ticket_opened", 12 * 24, "KD-0311 opened: Tracking page shows the wrong depot", 18),
    (KUMORI, KUMORI_DATA, 18, TSUBAME, "meeting", 14 * 24, "Kick-off for the second warehouse", None),
]


def quote(value) -> str:
    """A value as an SQL literal."""
    if value is None:
        return "NULL"
    if isinstance(value, int):
        return str(value)
    return "'" + str(value).replace("'", "''") + "'"


def insert(table: str, columns: list[str], rows: list[tuple]) -> str:
    """One INSERT statement for several rows."""
    values = ",\n  ".join("(" + ", ".join(quote(value) for value in row) + ")" for row in rows)
    return f"INSERT INTO {table} ({', '.join(columns)}) VALUES\n  {values};\n"


def inconsistencies() -> list[str]:
    """What in the data is later than the last delivery of its source.

    A source cannot have delivered what happened after it last delivered.
    Data that says otherwise would show the product something no real
    source can produce.
    """
    delivered = {source: hours for _, source, _, hours in SOURCES}
    found = []
    for _, source, number, _, reference, _, _, opened, resolved in TICKETS:
        last = delivered[source]
        latest = min(opened, opened if resolved is None else resolved) * 24
        if last is None or latest < last:
            found.append(f"ticket {number} ({reference}) is later than the last delivery of its source")
    for _, source, number, _, _, hours, _, _ in TOUCHPOINTS:
        last = delivered[source]
        if last is None or hours < last:
            found.append(f"touchpoint {number} is later than the last delivery of its source")
    return found


def sql(now_ms: int | None = None) -> str:
    """The SQL that replaces all rows with the demonstration data."""
    found = inconsistencies()
    if found:
        raise ValueError("the demonstration data is inconsistent: " + "; ".join(found))
    now = int(time.time() * 1000) if now_ms is None else now_ms

    def ago(hours: int) -> int:
        return now - hours * HOUR_MS

    statements = [
        "-- Demonstration data of Bevaring. Generated by tools/seed.py. Fictional.\n",
        # Children first: the schema enforces its foreign keys. The audit
        # record of the control plane is not named: it cannot be emptied.
        *(
            f"DELETE FROM {table};\n"
            for table in (
                "session",
                "touchpoint",
                "support_ticket",
                "source",
                "account",
                "tenant_space",
                "membership",
                "app_user",
                "tenant",
            )
        ),
        insert(
            "tenant",
            ["tenant_id", "slug", "display_name", "default_locale", "status", "created_at"],
            [(tenant, slug, name, locale, "active", now) for tenant, slug, name, locale in TENANTS],
        ),
        insert(
            "app_user",
            ["user_id", "display_name", "status", "created_at"],
            [(user, name, status, now) for user, name, status in USERS],
        ),
        insert(
            "membership",
            ["tenant_id", "user_id", "role", "account_scope", "status", "created_at"],
            [(*membership, now) for membership in MEMBERSHIPS],
        ),
        insert(
            "tenant_space",
            ["tenant_id", "created_at"],
            [(tenant, now) for tenant, _, _, _ in TENANTS],
        ),
        insert(
            "account",
            ["tenant_id", "account_id", "name", "owner_user_id", "created_at"],
            [(*account, now) for account in ACCOUNTS],
        ),
        insert(
            "source",
            ["tenant_id", "source_id", "kind", "display_name", "last_received_at", "created_at"],
            [
                (tenant, source, "demonstration", name, None if hours is None else ago(hours), now)
                for tenant, source, name, hours in SOURCES
            ],
        ),
        insert(
            "support_ticket",
            [
                "tenant_id",
                "ticket_id",
                "account_id",
                "source_id",
                "external_ref",
                "subject",
                "priority",
                "opened_at",
                "resolved_at",
                "received_at",
            ],
            [
                (
                    tenant,
                    uid(TICKET, number),
                    account,
                    source,
                    reference,
                    subject,
                    priority,
                    ago(opened * 24),
                    None if resolved is None else ago(resolved * 24),
                    ago(opened * 24),
                )
                for tenant, source, number, account, reference, subject, priority, opened, resolved in TICKETS
            ],
        ),
        insert(
            "touchpoint",
            [
                "tenant_id",
                "touchpoint_id",
                "account_id",
                "source_id",
                "kind",
                "occurred_at",
                "received_at",
                "summary",
                "ticket_id",
            ],
            [
                (
                    tenant,
                    uid(TOUCHPOINT, number),
                    account,
                    source,
                    kind,
                    ago(hours),
                    ago(hours),
                    summary,
                    None if ticket is None else uid(TICKET, ticket),
                )
                for tenant, source, number, account, kind, hours, summary, ticket in TOUCHPOINTS
            ],
        ),
    ]
    return "\n".join(statements)


if __name__ == "__main__":
    sys.stdout.write(sql())
