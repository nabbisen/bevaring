"""Helpers shared by the project's tools. Standard library only."""

from __future__ import annotations

import contextlib
import os
import signal
import subprocess
import sys
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# The environment of every tool the project starts.
QUIET_ENV = {
    # Wrangler sends usage metrics unless it is told not to. The project
    # never opts a developer in.
    "WRANGLER_SEND_METRICS": "false",
    "DO_NOT_TRACK": "1",
    # Wrangler's banner advertises other tools and newer versions. The
    # versions the project uses are decided in tools/versions.toml.
    "WRANGLER_HIDE_BANNER": "true",
    # The local runtime can serve more than the Worker on the same port: an
    # explorer that reads and changes the local database, and a store of
    # captured requests and console output. The project's local server
    # serves the application and nothing else. See docs/src/design/security.md.
    "X_LOCAL_EXPLORER": "false",
    "X_LOCAL_OBSERVABILITY": "false",
}


def versions() -> dict:
    """The pinned tool versions (tools/versions.toml)."""
    with open(ROOT / "tools" / "versions.toml", "rb") as handle:
        return tomllib.load(handle)


def in_ci() -> bool:
    """Whether this is a hosted CI runner, which is not shared with a person."""
    return os.environ.get("CI", "").lower() not in ("", "0", "false")


def heavy(command: list[str]) -> list[str]:
    """Wrap a heavy command in the heavy-run guard, except in CI.

    ``BEVARING_HEAVY_JOBS`` lowers the number of parallel jobs for one run.
    """
    if in_ci():
        return command
    guard = [sys.executable, "-B", str(ROOT / "tools" / "heavy.py")]
    jobs = os.environ.get("BEVARING_HEAVY_JOBS", "")
    if jobs.isdigit() and int(jobs) > 0:
        guard += ["--jobs", jobs]
    return [*guard, "--", *command]


def tool_env(extra: dict[str, str] | None = None) -> dict[str, str]:
    """The environment for a child process."""
    env = dict(os.environ)
    env.update(QUIET_ENV)
    if extra:
        env.update(extra)
    return env


def run(
    command: list[str],
    *,
    env: dict[str, str] | None = None,
    capture: bool = False,
    check: bool = True,
) -> subprocess.CompletedProcess:
    """Run a command from the repository root."""
    return subprocess.run(
        command,
        cwd=ROOT,
        env=tool_env(env),
        check=check,
        text=True,
        stdout=subprocess.PIPE if capture else None,
        stderr=subprocess.STDOUT if capture else None,
    )


def wrangler(*arguments: str) -> list[str]:
    """A command line for the pinned Wrangler. It never downloads another."""
    return ["npx", "--no-install", "wrangler", *arguments]


def start_session(command: list[str], *, env: dict[str, str] | None = None, output=None) -> subprocess.Popen:
    """Start a long-running command in a session of its own.

    Everything the command starts stays in its process group, so that
    `stop_session` can stop all of it: a server started through a package
    runner is several processes deep. `output` receives its standard output
    and its standard error; `None` leaves them where this process has them.
    """
    return subprocess.Popen(
        command,
        cwd=ROOT,
        env=tool_env(env),
        stdin=subprocess.DEVNULL,
        stdout=output,
        stderr=subprocess.STDOUT if output is not None else None,
        start_new_session=True,
    )


def _group_is_empty(group: int) -> bool:
    try:
        os.killpg(group, 0)
    except ProcessLookupError:
        return True
    except PermissionError:
        return False
    return False


def stop_session(process: subprocess.Popen, timeout: float = 15.0) -> None:
    """Stop what `start_session` started, and nothing else.

    The whole process group is asked to end, and is ended by force when it
    does not within `timeout` seconds.
    """
    group = process.pid
    for signal_number in (signal.SIGTERM, signal.SIGKILL):
        if process.poll() is not None and _group_is_empty(group):
            return
        with contextlib.suppress(ProcessLookupError):
            os.killpg(group, signal_number)
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            # Collecting the first process is what lets its group become empty.
            if process.poll() is not None and _group_is_empty(group):
                return
            time.sleep(0.05)
