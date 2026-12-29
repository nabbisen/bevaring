"""No value in its debug form.

The `Debug` form of a value shows whatever the value holds. A request
holds the key of development sign-in, in its address and in a cookie; a
row holds what a customer wrote. Product code therefore formats no value
in its `Debug` form: not into a log record, not into the message of an
error, not into a page. What is printed is chosen field by field.

The compiler cannot hold this. Clippy's lint for it looks at the macros
that print and write, and not at `format!`; that was tried. This check
reads the product sources for a format string that asks for the `Debug`
form.

Test code may ask for it: what a failed assertion prints stays where the
test runs. A type may derive `Debug`, and may write a `Debug` form of its
own that shows nothing: deriving is not printing.
"""

from __future__ import annotations

import re

from .files import is_test_code, relative, rust_sources, text, without_comments

# A placeholder of a format string that asks for the `Debug` form:
# `{:?}`, `{name:?}`, `{:#?}`, `{0:x?}`. Rust code that is no format string
# has a space after an opening brace, as rustfmt writes it.
DEBUG_FORM = re.compile(r"\{[^{}\"\s]*\?\}")


def findings_of(name: str, source: str) -> list[str]:
    """Where a source asks for a `Debug` form. `source` is the file without comments."""
    findings = []
    for number, line in enumerate(source.split("\n"), start=1):
        for match in DEBUG_FORM.finditer(line):
            findings.append(
                f"{name}:{number}: `{match.group(0)}` formats a value in its Debug form, "
                "which shows whatever the value holds; print the fields that are meant"
            )
    return findings


def check() -> list[str]:
    findings = []
    for path in rust_sources():
        if not is_test_code(path):
            findings += findings_of(relative(path), without_comments(text(path) or ""))
    return findings
