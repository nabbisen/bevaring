"""Where SQL lives.

Every statement the product runs is in the statement catalogue, where each
one is reviewed for its tenant predicate (docs/src/design/tenancy.md). No
other product file holds SQL text, and no product file but the platform
binder mentions a way to the database of the platform: the type
`D1Database` and the names that begin with it, the word `d1`, the function
`get_binding` and the macro `query!`.

The search for SQL text is a net and not a proof. It does not see a
statement that is put together from pieces, written with escapes or read
from another file, nor a kind of statement that is not listed, such as
`attach`. Nor does the search for names see what JavaScript reflection
takes from the environment.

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
# The second search: the forms of SQL that need two key words, in any case
# of the letters, in what a text literal holds.
SQL_LITERAL = re.compile(
    r"\bselect\b.*?\bfrom\b"
    r"|\binsert\s+(?:or\s+\w+\s+)?into\b"
    r"|\breplace\s+into\b"
    r"|\bdelete\s+from\b"
    r"|\bupdate\s+(?:or\s+\w+\s+)?\S+\s+(?:as\s+\w+\s+)?set\b"
    r"|\b(?:create|alter|drop)\s+(?:(?:unique|temp|temporary|virtual)\s+)*(?:table|index|view|trigger)\b"
    r"|\bpragma\s+\w+",
    re.IGNORECASE,
)
# The ways in which the platform library hands out a database, in its pinned
# version. A mention in any form counts, also a function used as a value.
WAYS_TO_THE_DATABASE = (
    re.compile(r"\bD1Database\w*"),
    re.compile(r"\bd1\b"),
    re.compile(r"\bget_binding\b"),
    re.compile(r"\bquery\s*!(?!=)"),
    # The macro brought into scope, where it could be given another name.
    re.compile(r"\bworker::(?:\{[^{}]*?)?\bquery\b"),
)
# The binder's own module is named `d1` too.
BINDER_MODULE = re.compile(r"\bbevaring_platform_cloudflare::d1::|\bcrate::d1::|\bmod\s+d1\s*;")

RAW_TEXT = re.compile(r'(?<![A-Za-z0-9_])[bc]?r(#*)"')
TEXT = re.compile(r'"((?:[^"\\]|\\.)*)"', re.DOTALL)
CHARACTER = re.compile(r"'(?:\\[^\n][^'\n]*|[^\\'\n])'")
MIGRATION_NAME = re.compile(r"^(\d{4})_[a-z0-9_]+\.sql$")
RELEASED = "tools/released-migrations.toml"
CHECKSUM = re.compile(r"[0-9a-f]{64}")


def read_rust(source: str) -> tuple[str, list[tuple[int, str]], list[tuple[int, str]]]:
    """Rust source, told apart as far as the searches need it.

    Returns the source with its comments blanked, the text literals with
    the line each begins on, and what cannot be read. It tells a text from
    a comment, a character and a lifetime, and no more: a block comment is
    refused and not read.
    """
    code: list[str] = []
    texts: list[tuple[int, str]] = []
    refused: list[tuple[int, str]] = []
    at = 0
    line = 1
    while at < len(source):
        raw = RAW_TEXT.match(source, at)
        content = None
        if source.startswith("//", at):
            end = source.find("\n", at)
            at = len(source) if end < 0 else end
            continue
        if source.startswith("/*", at):
            refused.append((line, "a block comment; the search for SQL text reads line comments only"))
            end = at + 2
        elif raw:
            closing = '"' + raw.group(1)
            found = source.find(closing, raw.end())
            if found < 0:
                refused.append((line, "a text literal that does not end"))
                found = len(source)
            content = source[raw.end() : found]
            end = found + len(closing)
        elif source[at] == '"':
            text_literal = TEXT.match(source, at)
            if text_literal:
                content = text_literal.group(1)
                # The `\` that continues a text on the next line.
                content = re.sub(r"\\\r?\n\s*", " ", content)
                end = text_literal.end()
            else:
                refused.append((line, "a text literal that does not end"))
                end = len(source)
        else:
            character = CHARACTER.match(source, at)
            end = character.end() if character else at + 1
        if content is not None:
            texts.append((line, re.sub(r"\s*[\r\n]\s*", " ", content)))
        code.append(source[at:end])
        line += source.count("\n", at, end)
        at = end
    return "".join(code), texts, refused


def source_findings(name: str, source: str) -> list[str]:
    """What one product file, named from the repository root, does that only
    the statement catalogue or the platform binder may do."""
    findings = []
    code, texts, refused = read_rust(source)
    findings.extend(f"{name}:{line}: {what}" for line, what in refused)
    if name != CATALOGUE:
        for number, line in enumerate(without_comments(source).split("\n"), start=1):
            if SQL_TEXT.search(line):
                findings.append(f"{name}:{number}: SQL key words outside the statement catalogue ({CATALOGUE})")
        for number, content in texts:
            if SQL_LITERAL.search(content):
                findings.append(f"{name}:{number}: a text literal reads as SQL outside the statement catalogue ({CATALOGUE})")
    if name not in BINDERS:
        # Blanked and not removed, so that lines keep their numbers.
        searched = BINDER_MODULE.sub(lambda match: re.sub(r"[^\n]", " ", match.group(0)), code)
        mentions = sorted(
            {
                (searched.count("\n", 0, match.start()) + 1, " ".join(match.group(0).split()))
                for way in WAYS_TO_THE_DATABASE
                for match in way.finditer(searched)
            }
        )
        findings.extend(
            f"{name}:{line}: `{mention}`: only the platform binder mentions a way to the database of the platform"
            for line, mention in mentions
        )
    return findings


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
        findings.extend(source_findings(relative(path), text(path) or ""))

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
