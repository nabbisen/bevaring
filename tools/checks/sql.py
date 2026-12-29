"""Where SQL lives.

Every statement the product runs is in the statement catalogue, where each
one is reviewed for its tenant predicate (docs/src/design/tenancy.md). No
other product file holds SQL text, and only the platform binder hands a
statement to the database.

Migrations are numbered without gaps and never renamed. A migration that
has been released is never edited: the schema changes by a new file
(ADR 0010). The commit that prepares a release records the checksum of
every migration it ships, and from then on this check compares. It
cannot stop somebody from changing a migration and its checksum
together; it makes sure that nobody does so without seeing it.
"""

from __future__ import annotations

import hashlib
import re
import tomllib

from pathlib import Path

from .files import ROOT, is_test_code, relative, rust_sources, text, without_comments

CATALOGUE = "crates/platform-cloudflare/src/sql.rs"
BINDERS = {"crates/platform-cloudflare/src/d1.rs"}

SQL_TEXT = re.compile(
    r"\b(?:SELECT\s|INSERT\s+INTO\b|DELETE\s+FROM\b|UPDATE\s+\w+\s+SET\b|"
    r"CREATE\s+(?:TABLE|INDEX|UNIQUE|VIEW|TRIGGER)\b|DROP\s+(?:TABLE|INDEX)\b|ALTER\s+TABLE\b|PRAGMA\s)"
)
MIGRATION_NAME = re.compile(r"^(\d{4})_[a-z0-9_]+\.sql$")
RELEASED = "tools/released-migrations.toml"
CHECKSUM = re.compile(r"[0-9a-f]{64}")


def checksum(content: bytes) -> str:
    """The checksum of a migration file, as the list of released migrations holds it."""
    return hashlib.sha256(content).hexdigest()


def released_migrations(root: Path = ROOT) -> tuple[dict[str, object], list[str]]:
    """The list of released migrations of the repository at `root`, and why it could not be read.

    A list that is missing or cannot be read is a finding, never an empty
    list: nothing would be held to its checksum, and nobody would see it.
    """
    try:
        with open(root / RELEASED, "rb") as handle:
            released = tomllib.load(handle).get("released")
    except OSError:
        return {}, [f"{RELEASED}: the list of released migrations is missing or cannot be opened"]
    except tomllib.TOMLDecodeError as error:
        return {}, [f"{RELEASED}: the list of released migrations cannot be read: {error}"]
    if not isinstance(released, dict):
        return {}, [f"{RELEASED}: the list of released migrations has no table `released`"]
    return released, []


def released_findings(present: dict[str, bytes], released: dict[str, object]) -> list[str]:
    """The findings for the migrations that have been released.

    `present` maps the name of every migration file to its content, and
    `released` the name of every released migration to its checksum.
    """
    findings = []
    for name, expected in released.items():
        if not isinstance(expected, str) or not CHECKSUM.fullmatch(expected):
            findings.append(f"{RELEASED}: the checksum of {name} is not a SHA-256 in lower-case hexadecimal")
        elif name not in present:
            findings.append(f"migrations/{name}: a released migration is missing or was renamed ({RELEASED})")
        elif checksum(present[name]) != expected:
            findings.append(
                f"migrations/{name}: a released migration was changed; the schema changes by a new file ({RELEASED})"
            )
    waiting = sorted(name for name in present if name not in released)
    for name in sorted(released):
        if waiting and name in present and name > waiting[0]:
            findings.append(f"migrations/{waiting[0]}: a migration that is not released comes before the released {name}")
    return findings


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

    present = {path.name: path.read_bytes() for path in (ROOT / "migrations").iterdir()}
    released, unreadable = released_migrations()
    findings.extend(unreadable)
    findings.extend(released_findings(present, released))
    return findings
