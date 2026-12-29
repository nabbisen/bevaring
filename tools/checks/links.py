"""Links between the Markdown files of the repository lead somewhere.

The book's own link checker proves that a linked page exists. This check
adds what it leaves out: links in files outside the book (the README, the
roadmap, the RFCs), and the part of a link after `#`, which must name a
heading of the target.
"""

from __future__ import annotations

import re
import unicodedata
from functools import cache
from pathlib import Path

from .files import ROOT, relative, repository_files, text

LINK = re.compile(r"(?<!!)\[[^\]\n]*\]\(([^)\s]+)\)")
HEADING = re.compile(r"^#{1,6}\s+(.*?)\s*#*\s*$", re.MULTILINE)
FENCE = re.compile(r"^(```|~~~).*?^\1\s*$", re.MULTILINE | re.DOTALL)
INLINE_CODE = re.compile(r"`[^`\n]*`")
EXTERNAL = re.compile(r"^[a-z][a-z0-9+.-]*:", re.IGNORECASE)


def slug(heading: str) -> str:
    """The anchor of a heading, as the book and the forge both derive it."""
    plain = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", heading)
    plain = re.sub(r"[`*_]", "", plain).strip().lower()
    kept = []
    for character in plain:
        if character.isspace():
            kept.append("-")
        elif character in "-_" or unicodedata.category(character)[0] in ("L", "N"):
            kept.append(character)
    return "".join(kept)


def without_code(markdown: str) -> str:
    """Markdown without its code: an example of a link is not a link."""
    return INLINE_CODE.sub("", FENCE.sub("", markdown))


@cache
def anchors(path: Path) -> frozenset[str]:
    content = FENCE.sub("", text(path) or "")
    found: dict[str, int] = {}
    result = set()
    for heading in HEADING.findall(content):
        base = slug(heading)
        count = found.get(base, 0)
        found[base] = count + 1
        result.add(base if count == 0 else f"{base}-{count}")
    return frozenset(result)


def check() -> list[str]:
    findings = []
    for path in repository_files():
        if path.suffix != ".md":
            continue
        content = text(path)
        if content is None:
            continue
        name = relative(path)
        for target in LINK.findall(without_code(content)):
            if EXTERNAL.match(target) or target.startswith("//"):
                continue
            file_part, _, anchor = target.partition("#")
            destination = path if not file_part else (path.parent / file_part).resolve()
            if not destination.exists():
                findings.append(f"{name}: the link {target} leads to no file")
                continue
            if ROOT not in destination.parents and destination != ROOT:
                findings.append(f"{name}: the link {target} leaves the repository")
                continue
            if anchor and destination.suffix == ".md" and anchor.lower() not in anchors(destination):
                findings.append(f"{name}: the link {target} names no heading of its target")
    return findings
