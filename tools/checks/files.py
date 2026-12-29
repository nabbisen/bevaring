"""The files of the repository, as the checks see them.

A check judges a file by where it lies in the repository, never by where
the working copy lies on a machine: a working copy below a directory
named `tests` holds no more test code than any other.
"""

from __future__ import annotations

import subprocess
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent


@cache
def repository_files() -> tuple[Path, ...]:
    """Every file that is, or would be, committed: tracked or not ignored."""
    listing = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
        cwd=ROOT,
        check=True,
        capture_output=True,
    ).stdout.decode("utf-8")
    paths = {ROOT / name for name in listing.split("\0") if name}
    return tuple(sorted(path for path in paths if path.is_file()))


def relative(path: Path) -> str:
    """The path of a file from the repository root, with forward slashes."""
    return path.relative_to(ROOT).as_posix()


@cache
def text(path: Path) -> str | None:
    """The content of a text file, or None for a file that is not text."""
    try:
        return path.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        return None


def is_crate_source(name: str) -> bool:
    """Whether a file, named from the repository root, is a Rust source of a crate."""
    return name.startswith("crates/") and name.endswith(".rs")


def is_test_name(name: str) -> bool:
    """Whether a Rust file, named from the repository root, is compiled for tests only."""
    *directories, file = name.split("/")
    return file in ("tests.rs", "test_support.rs") or "tests" in directories


def rust_sources() -> list[Path]:
    """The Rust source files of the crates."""
    return [path for path in repository_files() if is_crate_source(relative(path))]


def is_test_code(path: Path) -> bool:
    """Whether a Rust file is compiled for tests only."""
    return is_test_name(relative(path))


def without_comments(source: str) -> str:
    """Rust source with its line comments blanked, line numbers kept."""
    lines = []
    for line in source.split("\n"):
        stripped = line.lstrip()
        lines.append("" if stripped.startswith("//") else line)
    return "\n".join(lines)
