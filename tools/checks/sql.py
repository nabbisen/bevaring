"""Where SQL lives.

Every statement the product runs is in the statement catalogue, where each
one is reviewed for its tenant predicate (docs/src/design/tenancy.md). No
other product file holds SQL text, and only the platform binder hands a
statement to the database.

Migrations are numbered without gaps and never renamed.
"""

from __future__ import annotations

import re

from .files import ROOT, is_test_code, relative, rust_sources, text, without_comments

CATALOGUE = "crates/platform-cloudflare/src/sql.rs"
BINDERS = {"crates/platform-cloudflare/src/d1.rs"}

SQL_TEXT = re.compile(
    r"\b(?:SELECT\s|INSERT\s+INTO\b|DELETE\s+FROM\b|UPDATE\s+\w+\s+SET\b|"
    r"CREATE\s+(?:TABLE|INDEX|UNIQUE|VIEW|TRIGGER)\b|DROP\s+(?:TABLE|INDEX)\b|ALTER\s+TABLE\b|PRAGMA\s)"
)
MIGRATION_NAME = re.compile(r"^(\d{4})_[a-z0-9_]+\.sql$")


def check() -> list[str]:
    findings = []
    for path in rust_sources():
        if is_test_code(path):
            continue
        name = relative(path)
        source = without_comments(text(path) or "")
        if name != CATALOGUE:
            for number, line in enumerate(source.split("\n"), start=1):
                if SQL_TEXT.search(line):
                    findings.append(f"{name}:{number}: SQL text outside the statement catalogue ({CATALOGUE})")
        if ".prepare(" in source and name not in BINDERS:
            findings.append(f"{name}: only the platform binder prepares statements")

    numbers = []
    for path in sorted((ROOT / "migrations").iterdir()):
        match = MIGRATION_NAME.match(path.name)
        if not match:
            findings.append(f"migrations/{path.name}: a migration is named NNNN_words.sql")
            continue
        numbers.append(int(match.group(1)))
    if numbers != list(range(1, len(numbers) + 1)):
        findings.append(f"migrations/: the numbers must run from 0001 without gaps, found {numbers}")
    return findings
