#!/usr/bin/env python3
"""Local development commands of Bevaring.

Usage:
    python3 -B tools/dev.py setup     install the pinned tools into this working copy
    python3 -B tools/dev.py demo      build, migrate, seed and serve, in this order
    python3 -B tools/dev.py build     build the Worker (release; --dev for a debug build)
    python3 -B tools/dev.py migrate   apply the migrations to the local database
    python3 -B tools/dev.py seed      replace the local data with the demonstration data
    python3 -B tools/dev.py serve     serve the built Worker on this machine
    python3 -B tools/dev.py reset     delete the local database

`serve` and `demo` accept `--as NAME` to choose the demonstration user that
development sign-in signs in, and `--port N`. When the server is ready they
print a link. It opens a page with a button that signs the browser in, until
the server stops.

Everything here is local. No command of this tool reads or changes a hosted
resource, and none needs a Cloudflare account.

Tools are installed under `.tools/` and `node_modules/` of this working copy,
never system-wide and never with administrator rights. Standard library only.
"""

from __future__ import annotations

import argparse
import contextlib
import gzip
import os
import re
import secrets
import shutil
import signal
import socket
import stat
import subprocess
import sys
import tempfile
import time
from collections.abc import Iterator
from pathlib import Path

import common
import seed as demonstration
from common import ROOT

GATEWAY = ROOT / "crates" / "gateway"
BUNDLE = GATEWAY / "build"
WASM = BUNDLE / "index_bg.wasm"
LOCAL_STATE = ROOT / ".wrangler"
TOOLS = ROOT / ".tools"
DEFAULT_PORT = 8787
# The only address the local server listens on.
LOOPBACK = "127.0.0.1"
DEFAULT_PERSONA = "manager"

# Development sign-in. The Worker defines the address and the names of the
# variables (crates/gateway/src/auth.rs and config.rs); the end-to-end gate
# fails when these differ from them.
SIGN_IN_PATH = "/auth/development"
DEVELOPMENT_USER_VARIABLE = "BEVARING_DEV_USER"
DEVELOPMENT_KEY_VARIABLE = "BEVARING_DEV_KEY"
SIGN_IN_DIRECTORY = ROOT / "target" / "dev"
READY_TIMEOUT_S = 120.0

# Tools installed with `cargo install`: name -> (crate, key in versions.toml).
CARGO_TOOLS = {
    "worker-build": ("worker-build", ("cloudflare", "worker-build")),
    "mdbook": ("mdbook", ("checks", "mdbook")),
    "mdbook-linkcheck2": ("mdbook-linkcheck2", ("checks", "mdbook-linkcheck2")),
    "cargo-deny": ("cargo-deny", ("checks", "cargo-deny")),
}


SETUP_NAMES = ("wrangler", *CARGO_TOOLS)


class ToolError(Exception):
    """A tool is missing or is not the pinned version."""


def pinned(name: str) -> str:
    """The pinned version of a tool."""
    section, key = CARGO_TOOLS[name][1]
    return common.versions()[section][key]


def tool(name: str) -> str:
    """The path of a pinned tool, or a ToolError that says what to do."""
    want = pinned(name)
    candidates = [TOOLS / "bin" / name]
    on_path = shutil.which(name)
    if on_path:
        candidates.append(Path(on_path))
    found = []
    for candidate in candidates:
        if not candidate.is_file():
            continue
        result = common.run([str(candidate), "--version"], capture=True, check=False)
        reported = re.findall(r"\d+\.\d+\.\d+", result.stdout or "")
        if result.returncode == 0 and want in reported:
            return str(candidate)
        found.append(f"{candidate} is {' '.join(reported) or 'of an unknown version'}")
    detail = f" ({'; '.join(found)})" if found else ""
    raise ToolError(
        f"{name} {want} is not installed{detail}. Run: python3 -B tools/dev.py setup"
    )


def setup(names: list[str]) -> None:
    """Install the pinned tools into this working copy."""
    if not names or "wrangler" in names:
        # `npm ci` installs exactly what the lock file says.
        common.run(["npm", "ci", "--no-audit", "--no-fund"])
    for name, (crate, _) in CARGO_TOOLS.items():
        if names and name not in names:
            continue
        try:
            tool(name)
            print(f"setup: {name} {pinned(name)} is present", flush=True)
            continue
        except ToolError:
            pass
        common.run(
            common.heavy(
                [
                    "cargo",
                    "install",
                    "--locked",
                    "--root",
                    str(TOOLS),
                    "--version",
                    pinned(name),
                    crate,
                ]
            ),
            env={
                # Build the cryptography library from its bundled sources. A
                # system copy of another version breaks the build otherwise.
                "AWS_LC_SYS_USE_SYSTEM": "0",
                # One target directory per working copy, also for the tools.
                "CARGO_TARGET_DIR": str(ROOT / "target" / "tools"),
            },
        )


def build(*, release: bool = True) -> None:
    """Build the Worker into crates/gateway/build."""
    mode = "--release" if release else "--dev"
    common.run(common.heavy([tool("worker-build"), mode, str(GATEWAY)]))
    if not WASM.is_file():
        raise SystemExit(f"dev: the build did not produce {WASM.relative_to(ROOT)}")


def wasm_gzip_bytes() -> int:
    """The compressed size of the built WebAssembly module."""
    return len(gzip.compress(WASM.read_bytes(), compresslevel=9))


def persistence(persist_to: Path | None) -> list[str]:
    """The Wrangler arguments that select where local data is kept."""
    return [] if persist_to is None else ["--persist-to", str(persist_to)]


def migrate(persist_to: Path | None = None) -> None:
    """Apply the migrations to the local database."""
    common.run(
        common.wrangler(
            "d1", "migrations", "apply", "DB", "--local", *persistence(persist_to)
        ),
        # Without a terminal Wrangler applies pending migrations unprompted;
        # with one it asks, which is right for a person.
        env={"CI": "true"},
    )


def seed(persist_to: Path | None = None, now_ms: int | None = None) -> None:
    """Replace the rows of the local database with the demonstration data."""
    (ROOT / "target").mkdir(exist_ok=True)
    with tempfile.NamedTemporaryFile(
        "w", suffix=".sql", dir=ROOT / "target", delete=False, encoding="utf-8"
    ) as handle:
        handle.write(demonstration.sql(now_ms))
        path = Path(handle.name)
    try:
        # Wrangler prints one result per statement; only a failure is news.
        result = common.run(
            common.wrangler(
                "d1",
                "execute",
                "DB",
                "--local",
                "--yes",
                f"--file={path}",
                *persistence(persist_to),
            ),
            capture=True,
            check=False,
        )
    finally:
        path.unlink(missing_ok=True)
    if result.returncode != 0:
        sys.stderr.write(result.stdout)
        raise subprocess.CalledProcessError(result.returncode, "wrangler d1 execute")
    print(
        f"seed: demonstration data loaded ({len(demonstration.TENANTS)} organizations, "
        f"{len(demonstration.ACCOUNTS)} accounts, {len(demonstration.TICKETS)} tickets)",
        flush=True,
    )


def persona(name: str) -> str:
    """The user identifier of a demonstration persona."""
    try:
        return demonstration.PERSONAS[name]
    except KeyError:
        known = ", ".join(sorted(demonstration.PERSONAS))
        raise SystemExit(f"dev: unknown persona {name!r}. Known: {known}") from None


def new_key() -> str:
    """A key of development sign-in for one run of the server: 256 random bits."""
    return secrets.token_urlsafe(32)


def sign_in_link(port: int, key: str) -> str:
    """The address of the page that offers to sign a browser in.

    It names the address the server listens on. The name `localhost` also
    stands for another address of the machine, where this server does not
    listen and another program could: a browser that tried that address
    first would hand it the key.
    """
    return f"http://{LOOPBACK}:{port}{SIGN_IN_PATH}?key={key}"


# The longest a file of `private_variables` is needed: a server reads it
# while it starts. A file that is older was left behind by a tool that was
# ended by force during a start, and the key in it opens nothing.
VARIABLES_LEFT_BEHIND_S = 600.0


@contextlib.contextmanager
def private_variables(variables: dict[str, str], port: int, directory: Path) -> Iterator[Path]:
    """A private file that hands variables to the runtime of the server on `port`.

    A value on a command line can be read by every user of the machine while
    the command runs. A file that only its owner can read cannot. The file
    belongs to this run alone: its name is shared with no other run, also
    not with one that starts on the same port at the same moment. It is
    removed when the block ends. The server reads it once, while it starts,
    so the block ends when the server is ready.

    Whether only the owner can read the file is checked, and not assumed:
    some file systems do not keep it so.
    """
    directory.mkdir(parents=True, exist_ok=True)
    now = time.time()
    for left_behind in directory.glob("sign-in-*.vars"):
        with contextlib.suppress(OSError):
            if now - left_behind.stat().st_mtime > VARIABLES_LEFT_BEHIND_S:
                left_behind.unlink()
    # mkstemp creates a file with a name of its own that only its owner can
    # read and write.
    descriptor, name = tempfile.mkstemp(prefix=f"sign-in-{port}.", suffix=".vars", dir=directory)
    path = Path(name)
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8") as handle:
            if stat.S_IMODE(os.fstat(handle.fileno()).st_mode) & 0o077:
                raise SystemExit(
                    f"dev: a file in {directory} can be read by other users of this machine. "
                    "The key of development sign-in is not written there. "
                    "Use a working copy on a file system that keeps a file private."
                )
            handle.write("".join(f"{variable}={value}\n" for variable, value in variables.items()))
        yield path
    finally:
        path.unlink(missing_ok=True)


def sign_in_variables(user: str, key: str, port: int, directory: Path):
    """The private file with the variables of development sign-in: the user and the key."""
    return private_variables(
        {DEVELOPMENT_USER_VARIABLE: user, DEVELOPMENT_KEY_VARIABLE: key}, port, directory
    )


def port_is_free(port: int) -> bool:
    """Whether nothing listens on a port of the loopback address."""
    with socket.socket() as probe:
        probe.settimeout(1.0)
        return probe.connect_ex((LOOPBACK, port)) != 0


# What asks the tool to stop: Ctrl+C, a request to end from another program,
# and a terminal that closes.
STOP_SIGNALS = (signal.SIGINT, signal.SIGTERM, signal.SIGHUP)


def _interrupt(_signal_number, _frame) -> None:
    # One request to stop is enough. A second one must not interrupt the
    # stop itself: it would leave a server with a valid key behind.
    for signal_number in STOP_SIGNALS:
        signal.signal(signal_number, signal.SIG_IGN)
    raise KeyboardInterrupt


def serve(name: str, port: int, state: Path | None = None) -> int:
    """Serve the built Worker until interrupted, and stop it then.

    `state` is where the local database is kept. `None`: where the runtime
    keeps it by default, which is what the commands of this tool use.
    """
    if not WASM.is_file():
        raise SystemExit("dev: the Worker is not built. Run: python3 -B tools/dev.py build")
    user = persona(name)
    if not port_is_free(port):
        raise SystemExit(
            f"dev: port {port} is in use. Stop the server that uses it, "
            "or choose another port with --port."
        )
    key = new_key()
    # Every request to stop does what Ctrl+C does: it stops the server.
    for signal_number in STOP_SIGNALS:
        signal.signal(signal_number, _interrupt)
    server: common.Server | None = None
    written: Path | None = None
    try:
        # The file with the key exists while the server starts, and no
        # longer: the server reads it once.
        with sign_in_variables(user, key, port, SIGN_IN_DIRECTORY) as variables:
            written = variables
            server = common.Server(common.serve_command(port, variables, state))
            start = server.wait_until_ready(READY_TIMEOUT_S)
        if start is common.Start.READY:
            # The link is printed for the server that this tool started and
            # that says it is ready, and for no other program on the port.
            print(
                "\n"
                "dev: Bevaring is running in the environment 'local', on this machine only.\n"
                f"dev: Open this link to sign in as the demonstration user {name!r}:\n"
                "\n"
                f"    {sign_in_link(port, key)}\n"
                "\n"
                "dev: The link works until this server stops. Stop it with Ctrl+C.\n",
                flush=True,
            )
            return server.process.wait()
        # Without a ready server there is nothing to sign in to. Say so
        # instead of waiting without a word.
        if start is common.Start.ENDED:
            print(
                "dev: the server ended before it was ready. Its output above says why.",
                file=sys.stderr,
                flush=True,
            )
            # The status of the server when it is one that a shell can show;
            # a server that was ended by a signal has none.
            status = server.process.poll()
            return status if status is not None and status > 0 else 1
        print(
            f"dev: the server was not ready within {READY_TIMEOUT_S:.0f} s; stopping it. "
            "Its output above says what it was doing.",
            file=sys.stderr,
            flush=True,
        )
        return 1
    except KeyboardInterrupt:
        return 0
    finally:
        # Also when the server ended by itself: nothing interrupts the stop.
        for signal_number in STOP_SIGNALS:
            signal.signal(signal_number, signal.SIG_IGN)
        if server is not None:
            server.stop()
        # The request to stop may have arrived just when the file was to
        # be removed.
        if written is not None:
            written.unlink(missing_ok=True)


def reset() -> None:
    """Delete the local database and every other local runtime state."""
    if LOCAL_STATE.is_dir():
        shutil.rmtree(LOCAL_STATE)
        print(f"dev: removed {LOCAL_STATE.relative_to(ROOT)}/", flush=True)
    else:
        print("dev: there is no local state", flush=True)


def main() -> int:
    parser = argparse.ArgumentParser(
        prog="tools/dev.py", description="Local development commands of Bevaring."
    )
    commands = parser.add_subparsers(dest="command", required=True)

    setup_parser = commands.add_parser("setup", help="install the pinned tools")
    setup_parser.add_argument(
        "names",
        nargs="*",
        metavar="TOOL",
        help=f"install only these (default: all of {', '.join(SETUP_NAMES)})",
    )
    build_parser = commands.add_parser("build", help="build the Worker")
    build_parser.add_argument("--dev", action="store_true", help="a debug build")
    commands.add_parser("migrate", help="apply the migrations to the local database")
    commands.add_parser("seed", help="replace the local data with the demonstration data")
    commands.add_parser("reset", help="delete the local database")
    for name, text in (
        ("serve", "serve the built Worker on this machine"),
        ("demo", "build, migrate, seed and serve"),
    ):
        sub = commands.add_parser(name, help=text)
        sub.add_argument(
            "--as",
            dest="persona",
            default=DEFAULT_PERSONA,
            choices=sorted(demonstration.PERSONAS),
            help=f"the demonstration user to sign in (default: {DEFAULT_PERSONA})",
        )
        sub.add_argument("--port", type=int, default=DEFAULT_PORT)

    arguments = parser.parse_args()
    os.chdir(ROOT)
    try:
        if arguments.command == "setup":
            unknown = sorted(set(arguments.names) - set(SETUP_NAMES))
            if unknown:
                parser.error(f"unknown tool: {', '.join(unknown)}")
            setup(arguments.names)
        elif arguments.command == "build":
            build(release=not arguments.dev)
        elif arguments.command == "migrate":
            migrate()
        elif arguments.command == "seed":
            seed()
        elif arguments.command == "reset":
            reset()
        elif arguments.command == "serve":
            return serve(arguments.persona, arguments.port)
        elif arguments.command == "demo":
            build()
            migrate()
            seed()
            return serve(arguments.persona, arguments.port)
    except ToolError as error:
        print(f"dev: {error}", file=sys.stderr)
        return 2
    except subprocess.CalledProcessError as error:
        print(f"dev: a step failed with status {error.returncode}", file=sys.stderr)
        return error.returncode or 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
