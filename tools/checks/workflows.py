"""What the workflows of the forge may run, and what they may touch.

A workflow runs with a token of the repository. Three rules keep what it
can do small, and put every change of it in front of a reviewer:

1. Every action is pinned by a full commit hash, so that a moved tag
   cannot change what runs.
2. Every workflow states its permissions once, for the whole workflow,
   and they are exactly the ones listed here. A new workflow, or a new
   permission, is added to this list in the same change.
3. No workflow runs on an event that hands a token of the repository to
   code from outside it.

The files are read as text, line by line. What this check does not
understand, it reports.
"""

from __future__ import annotations

import re

from pathlib import Path

from .files import ROOT

DIRECTORY = ".github/workflows"

# Workflow -> the permissions it holds. A workflow that is not listed
# fails the gate, and so does one that states anything else.
PERMISSIONS: dict[str, dict[str, str]] = {
    "ci.yml": {"contents": "read"},
}

# Events on which a workflow runs with the rights of the repository while
# the code, or the result it works on, may come from a fork.
FORBIDDEN_EVENTS = ("pull_request_target", "workflow_run")

USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PINNED = re.compile(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}")
ENTRY = re.compile(r"^\s+([a-z-]+):\s*([a-z-]+)$")

# What a workflow states when the check cannot read it as permissions.
UNREADABLE = "something this check cannot read"


def lines(content: str) -> list[str]:
    """The lines of a YAML text that say something: no comments, no blank lines."""
    kept = []
    for line in content.split("\n"):
        line = re.sub(r"(?:^|\s)#.*$", "", line).rstrip()
        if line.strip():
            kept.append(line)
    return kept


def stated_permissions(content: str) -> dict[str, str] | str | None:
    """The permissions a workflow states for the whole workflow.

    A mapping for a block of `scope: access` lines; the text for a value
    on the line of the key, such as `read-all`; None when there is none.
    """
    said = lines(content)
    for index, line in enumerate(said):
        if not line.startswith("permissions:"):
            continue
        value = line[len("permissions:") :].strip()
        if value:
            return value
        block: dict[str, str] = {}
        for following in said[index + 1 :]:
            if not following[0].isspace():
                break
            entry = ENTRY.match(following)
            if not entry or entry.group(1) in block:
                return UNREADABLE
            block[entry.group(1)] = entry.group(2)
        return block
    return None


def pin_findings(name: str, content: str) -> list[str]:
    """The actions of a file that are not pinned by a full commit hash."""
    findings = []
    for line in lines(content):
        uses = USES.match(line)
        if uses and not PINNED.fullmatch(uses.group(1).strip("\"'")):
            findings.append(f"{name}: `{uses.group(1)}` is not pinned by a full commit hash")
    return findings


def workflow_findings(name: str, content: str, allowed: dict[str, str] | None) -> list[str]:
    """The findings for one workflow, which may hold the permissions `allowed`."""
    findings = pin_findings(name, content)
    said = lines(content)
    stated = stated_permissions(content)
    if allowed is None:
        findings.append(f"{name}: the workflow is not in the list of permissions (tools/checks/workflows.py)")
    elif stated is None:
        findings.append(f"{name}: the workflow states no permissions, so it holds the defaults of the repository")
    elif stated != allowed:
        findings.append(f"{name}: permissions: the list allows {allowed}, the workflow states {stated}")
    if any(re.match(r"\s+permissions:", line) for line in said):
        findings.append(f"{name}: permissions are stated once, for the whole workflow, and not for a job")
    if sum(line.startswith("permissions:") for line in said) > 1:
        findings.append(f"{name}: permissions are stated more than once")
    for event in FORBIDDEN_EVENTS:
        if any(re.search(rf"\b{event}\b", line) for line in said):
            findings.append(f"{name}: `{event}` gives code from outside the repository a token of the repository")
    return findings


def check(root: Path = ROOT) -> list[str]:
    """The findings for the workflows of the repository at `root`."""
    findings = []
    directory = root / DIRECTORY
    present = sorted(path.name for path in directory.iterdir()) if directory.is_dir() else []
    for file in present:
        name = f"{DIRECTORY}/{file}"
        if not file.endswith((".yml", ".yaml")):
            findings.append(f"{name}: only workflows belong in this directory")
            continue
        content = (directory / file).read_text(encoding="utf-8")
        findings.extend(workflow_findings(name, content, PERMISSIONS.get(file)))
    for file in PERMISSIONS:
        if file not in present:
            findings.append(f"{DIRECTORY}/{file}: the workflow is in the list of permissions and does not exist")

    # An action of the repository's own is code that a workflow runs, too.
    github = root / ".github"
    for path in sorted(github.rglob("*.y*ml")) if github.is_dir() else []:
        if path.parent != directory and path.name in ("action.yml", "action.yaml"):
            name = path.relative_to(root).as_posix()
            findings.extend(pin_findings(name, path.read_text(encoding="utf-8")))
    return findings
