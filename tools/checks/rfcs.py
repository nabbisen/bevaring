"""The RFC directory follows its lifecycle policy (RFC 000).

The folder an RFC is in is its state. This check keeps the things that
repeat that state in agreement with it: the status line, the index, the
next free number, and the handoff directories.
"""

from __future__ import annotations

import re

from pathlib import Path

from .files import ROOT

NAME = re.compile(r"^(\d{3})-[a-z0-9-]+\.md$")

# Folder -> the word the status line must start with.
STATES = {"proposed": "Proposed", "accepted": "Accepted", "done": "Implemented", "archive": ("Withdrawn", "Superseded")}


def check(root: Path = ROOT) -> list[str]:
    """The findings for the RFC directory of the repository at `root`."""
    rfcs = root / "rfcs"

    def relative(path: Path) -> str:
        return path.relative_to(root).as_posix()

    findings = []
    index = (rfcs / "README.md").read_text(encoding="utf-8")
    numbers: dict[int, str] = {}
    open_rfcs = set()
    for folder, state in STATES.items():
        for path in sorted((rfcs / folder).glob("*")):
            if path.name == ".gitkeep":
                continue
            match = NAME.match(path.name)
            if not match:
                findings.append(f"{relative(path)}: an RFC is named NNN-words.md")
                continue
            number = int(match.group(1))
            if number in numbers:
                findings.append(f"{relative(path)}: the number is also used by {numbers[number]}")
            numbers[number] = relative(path)
            if folder in ("accepted", "done"):
                open_rfcs.add(path.stem)
            content = path.read_text(encoding="utf-8")
            status = re.search(r"^\*\*Status\.\*\* (\w+)", content, re.MULTILINE)
            if not status or not status.group(1).startswith(state):
                expected = state if isinstance(state, str) else " or ".join(state)
                findings.append(f"{relative(path)}: the status line must say {expected}, as the folder does")
            if f"(./{folder}/{path.name})" not in index:
                findings.append(f"{relative(path)}: the RFC is not in the index (rfcs/README.md) under {folder}/")
    for link in re.findall(r"\]\(\./((?:proposed|accepted|done|archive)/[^)#]+)\)", index):
        if not (rfcs / link).is_file():
            findings.append(f"rfcs/README.md: the index links {link}, which does not exist")

    following = max(numbers, default=0) + 1
    stated = re.search(r"The next free number is \*\*(\d{3})\*\*", index)
    if not stated or int(stated.group(1)) != following:
        findings.append(f"rfcs/README.md: the next free number must be stated as {following:03d}")

    for path in sorted((rfcs / "handoffs").glob("*")):
        if path.name == ".gitkeep":
            continue
        if not path.is_dir() or path.name not in open_rfcs:
            findings.append(f"{relative(path)}: a handoff directory is named after an RFC in accepted/ or done/")
    return findings
