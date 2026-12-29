"""Helpers shared by the project's tools. Standard library only."""

from __future__ import annotations

import contextlib
import enum
import os
import select
import signal
import subprocess
import sys
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# How long a server gets to end after it was asked to, in seconds. It is
# longer than the limit the server gives its own runtime (tools/serve.mjs).
STOP_DEADLINE_S = 15.0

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
    # Wrangler writes every message of every level to a file in the
    # developer's own configuration directory and keeps it for 30 days. A
    # message about a request that failed names the address of the request,
    # and the address of development sign-in carries the key. What the
    # tools print stays in the terminal, and no such file is written.
    "WRANGLER_WRITE_LOGS": "false",
    # The variables of a local Worker come from the file that the tool
    # writes for the run, and from nowhere else: a variable of the same
    # name in the developer's own environment is not one of them.
    "CLOUDFLARE_LOAD_DEV_VARS_FROM_DOT_ENV": "true",
    "CLOUDFLARE_INCLUDE_PROCESS_ENV": "false",
    # The local runtime asks the platform over the network how it would
    # describe a client like this machine, and keeps the answer in a file.
    # No page uses that description. Starting the local server sends
    # nothing anywhere.
    "CLOUDFLARE_CF_FETCH_ENABLED": "false",
}

# The runtime's tools take settings from the environment of whoever starts
# them: where to write a log, whether to open a debugger, which program to
# run as the runtime. The project's tools decide all of that themselves,
# so a setting of this kind in a developer's own shell is not handed on.
# A variable is left out when its name starts with one of the prefixes, or
# is one of the names. `QUIET_ENV` and what a tool passes on purpose are
# added afterwards.
FOREIGN_SETTING_PREFIXES = ("WRANGLER_", "MINIFLARE_", "CLOUDFLARE_", "CF_", "X_LOCAL_")
FOREIGN_SETTING_NAMES = frozenset(
    {
        # Options and debugging aids of Node.js: `--inspect` among the
        # options opens a debugger in the process that holds the key.
        "NODE_OPTIONS",
        "NODE_DEBUG",
        "NODE_DEBUG_NATIVE",
        "NODE_INSPECT_RESUME_ON_START",
        # A convention of many Node.js libraries: print what they do.
        "DEBUG",
    }
)


def is_foreign_setting(name: str) -> bool:
    """Whether a variable of the caller's environment would configure the runtime's tools."""
    return name.startswith(FOREIGN_SETTING_PREFIXES) or name in FOREIGN_SETTING_NAMES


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
    """The environment for a child process.

    It is the caller's environment without the settings that the runtime's
    tools would read from it, with the project's own settings, and with
    `extra` last.
    """
    env = {name: value for name, value in os.environ.items() if not is_foreign_setting(name)}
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


def serve_command(port: int, variables: Path, persist_to: Path | None = None) -> list[str]:
    """The command line that serves the built Worker on the loopback address.

    The server is started through tools/serve.mjs, which says why.
    """
    command = [
        "node",
        str(ROOT / "tools" / "serve.mjs"),
        "--port",
        str(port),
        "--env-file",
        str(variables),
    ]
    if persist_to is not None:
        command += ["--persist-to", str(persist_to)]
    return command


class Start(enum.Enum):
    """How the start of a server went."""

    #: The server said that it is ready.
    READY = "ready"
    #: The server ended before it was ready.
    ENDED = "ended"
    #: The server said nothing within the time it was given.
    LATE = "late"


class Server:
    """A local server that this process started, and that it alone answers for.

    Two pipes tie the server to this process:

    - The server's standard input is a pipe that this process holds open
      and never writes to. It ends when this process ends: when it
      returns, when it fails, and when it is ended by force. The server
      stops then. A server cannot outlive the tool that started it and
      keep a valid key.
    - The server says on a descriptor of its own that it is ready. Asking
      the port instead would believe any program that answers there, and
      the tool would hand the sign-in link to a server that is not ours.

    What the pipes cannot do: when the server's own main process is ended
    by force, the runtime it started is not told. `stop` ends the whole
    process group for that reason. If the tool and the server's main
    process are both ended by force, the runtime stays.
    """

    def __init__(self, command: list[str], *, env: dict[str, str] | None = None, output=None) -> None:
        ready_read, ready_write = os.pipe()
        try:
            self.process = subprocess.Popen(
                [*command, "--ready-fd", str(ready_write)],
                cwd=ROOT,
                env=tool_env(env),
                stdin=subprocess.PIPE,
                stdout=output,
                stderr=subprocess.STDOUT if output is not None else None,
                pass_fds=(ready_write,),
                start_new_session=True,
            )
        except BaseException:
            os.close(ready_read)
            raise
        finally:
            os.close(ready_write)
        self._ready = ready_read

    def wait_until_ready(self, timeout: float) -> Start:
        """Wait until the server says it is ready, ends, or has said nothing for `timeout` seconds."""
        if self._ready is None:
            raise RuntimeError("the start of this server has been waited for already")
        deadline = time.monotonic() + timeout
        try:
            while time.monotonic() < deadline:
                readable, _, _ = select.select([self._ready], [], [], 0.2)
                if not readable:
                    continue
                if os.read(self._ready, 16).startswith(b"ready"):
                    return Start.READY
                # The descriptor was closed without the word: the server
                # is ending. Its status is known a moment later.
                with contextlib.suppress(subprocess.TimeoutExpired):
                    self.process.wait(timeout=STOP_DEADLINE_S)
                return Start.ENDED
            return Start.LATE
        finally:
            os.close(self._ready)
            self._ready = None

    def stop(self, timeout: float = STOP_DEADLINE_S) -> None:
        """Stop the server and everything it started, and nothing else."""
        if self._ready is not None:
            os.close(self._ready)
            self._ready = None
        if self.process.stdin is not None and not self.process.stdin.closed:
            # The end of its input is the first request to stop.
            with contextlib.suppress(OSError):
                self.process.stdin.close()
        stop_session(self.process, timeout)


def _group_is_empty(group: int) -> bool:
    try:
        os.killpg(group, 0)
    except ProcessLookupError:
        return True
    except PermissionError:
        return False
    return False


def stop_session(process: subprocess.Popen, timeout: float = STOP_DEADLINE_S) -> None:
    """Stop a process that leads a session of its own, with everything it started.

    The whole process group is asked to end, and is ended by force when it
    does not within `timeout` seconds. Nothing outside the group is touched.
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
