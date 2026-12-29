"""The documentation book is complete and its records are in order.

* Every page under `docs/src/` is in the table of contents, and every entry
  of the table of contents exists.
* Architecture decision records are numbered without gaps, carry a status,
  and are all listed in their index.
"""

from __future__ import annotations

import re

from pathlib import Path

from .files import ROOT

ADR_NAME = re.compile(r"^(\d{4})-[a-z0-9-]+\.md$")
ADR_STATUS = re.compile(r"^\*\*Status\.\*\* (Proposed|Accepted|Superseded by \[ADR \d{4}\]\([^)]+\)|Deprecated)\b", re.MULTILINE)


def check(root: Path = ROOT) -> list[str]:
    """The findings for the book of the repository at `root`."""
    source = root / "docs" / "src"
    summary_file = source / "SUMMARY.md"
    adr = source / "adr"

    def relative(path: Path) -> str:
        return path.relative_to(root.resolve()).as_posix()

    findings = []
    if not summary_file.is_file():
        return ["docs/src/SUMMARY.md: the table of contents is missing"]
    summary = summary_file.read_text(encoding="utf-8")
    linked = {
        (source / target).resolve()
        for target in re.findall(r"\]\(([^)#]+\.md)(?:#[^)]*)?\)", summary)
    }
    pages = {path.resolve() for path in source.rglob("*.md")} - {summary_file.resolve()}
    for path in sorted(pages - linked):
        findings.append(f"{relative(path)}: the page is not in the table of contents")
    for path in sorted(linked - pages):
        findings.append(f"docs/src/SUMMARY.md: the entry {path.name} has no page")

    index = (adr / "index.md").read_text(encoding="utf-8") if (adr / "index.md").is_file() else ""
    numbers = []
    for path in sorted(adr.resolve().glob("*.md")):
        if path.name == "index.md":
            continue
        match = ADR_NAME.match(path.name)
        if not match:
            findings.append(f"{relative(path)}: a decision record is named NNNN-words.md")
            continue
        numbers.append(int(match.group(1)))
        content = path.read_text(encoding="utf-8")
        if not content.startswith(f"# ADR {match.group(1)}: "):
            findings.append(f"{relative(path)}: the title must start with `# ADR {match.group(1)}: `")
        if not ADR_STATUS.search(content):
            findings.append(f"{relative(path)}: the status line is missing or has an unknown status")
        if f"({path.name})" not in index:
            findings.append(f"{relative(path)}: the record is not in docs/src/adr/index.md")
    if numbers != list(range(1, len(numbers) + 1)):
        findings.append(f"docs/src/adr/: the numbers must run from 0001 without gaps, found {numbers}")
    return findings
