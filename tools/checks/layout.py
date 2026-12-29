"""The layout of Rust sources.

* No `mod.rs`: a module `a` is `a.rs`, and its children are under `a/`.
* Tests are not written in the file they test. The tests of `a.rs` are in
  `a/tests.rs`, declared with `#[cfg(test)] mod tests;`.
"""

from __future__ import annotations

import re

from .files import is_test_code, relative, rust_sources, text, without_comments

INLINE_TEST_MODULE = re.compile(r"#\[cfg\(test\)\]\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s+\w+\s*\{")
TEST_ATTRIBUTE = re.compile(r"^\s*#\[(?:test|should_panic)\b", re.MULTILINE)
PROPERTY_TESTS = re.compile(r"^\s*proptest!\s*\{", re.MULTILINE)


def check() -> list[str]:
    findings = []
    for path in rust_sources():
        name = relative(path)
        if path.name == "mod.rs":
            findings.append(f"{name}: `mod.rs` is not used; name the file after its module")
        source = without_comments(text(path) or "")
        if INLINE_TEST_MODULE.search(source):
            findings.append(f"{name}: a test module is written inline; move it to its own file")
        if not is_test_code(path) and (TEST_ATTRIBUTE.search(source) or PROPERTY_TESTS.search(source)):
            findings.append(f"{name}: tests belong in `tests.rs` next to the module's children")
    return findings
