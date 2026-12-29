#!/usr/bin/env python3
"""The quality gates of Bevaring.

Usage:
    python3 -B tools/gate.py              run every gate, in order
    python3 -B tools/gate.py NAME...      run the named gates
    python3 -B tools/gate.py --list       list the gates

A change is ready to be pushed when every gate passes. Continuous
integration runs this same script, so a gate cannot mean one thing on a
developer's machine and another on the server (ADR 0012).

On a developer's machine the heavy gates run under the heavy-run guard
(tools/heavy.py): at low priority, on at most half the cores, paused while
the machine is hot. Set BEVARING_HEAVY_JOBS to use fewer cores.

Each gate ends with one line, `gate NAME: PASSED` or `gate NAME: FAILED`.
The exit status is 0 only when every gate that ran has passed.
"""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
import time
from pathlib import Path

import checks
import common
import dev
import e2e
from common import ROOT

WASM_TARGET = "wasm32-unknown-unknown"


class Failed(Exception):
    """A gate did not pass."""


def run(command: list[str], *, heavy: bool = False, env: dict[str, str] | None = None) -> None:
    """Run a step of a gate; a non-zero exit fails the gate."""
    print(f"$ {' '.join(command)}", flush=True)
    result = common.run(common.heavy(command) if heavy else command, env=env, check=False)
    if result.returncode != 0:
        raise Failed(f"`{' '.join(command)}` ended with status {result.returncode}")


def gate_policy() -> None:
    """Project rules that a compiler cannot check."""
    findings = checks.run()
    for finding in findings:
        print(f"policy: {finding}")
    if findings:
        raise Failed(f"{len(findings)} finding(s)")
    print(f"policy: {len(checks.ALL)} checks, no findings")


def gate_fmt() -> None:
    """The code is formatted."""
    run(["cargo", "fmt", "--all", "--check"])


def gate_lint() -> None:
    """Clippy has no findings, natively and for the Worker's target."""
    run(
        ["cargo", "clippy", "--workspace", "--all-targets", "--all-features", "--", "-D", "warnings"],
        heavy=True,
    )
    # Code that only exists in the Worker is linted for its own target.
    run(
        ["cargo", "clippy", "--workspace", "--lib", "--target", WASM_TARGET, "--", "-D", "warnings"],
        heavy=True,
    )


def gate_test() -> None:
    """Every test passes."""
    run(["cargo", "test", "--workspace", "--all-features"], heavy=True)


def gate_docs() -> None:
    """The book builds with every link resolved; the API documentation builds."""
    # mdBook starts the link checker by name, so the pinned one is put first
    # on the search path.
    checker = Path(dev.tool("mdbook-linkcheck2")).parent
    search_path = os.pathsep.join([str(checker), os.environ.get("PATH", "")])
    run([dev.tool("mdbook"), "build", "docs"], env={"PATH": search_path})
    run(
        ["cargo", "doc", "--workspace", "--no-deps", "--document-private-items"],
        heavy=True,
        env={"RUSTDOCFLAGS": "-D warnings"},
    )


def gate_deny() -> None:
    """Dependencies: no known vulnerability, allowed licences, known sources."""
    run([dev.tool("cargo-deny"), "check"])


def gate_wasm() -> None:
    """The Worker builds for release, fits its size budget and names no path of this machine."""
    dev.build(release=True)
    measured = dev.wasm_gzip_bytes()
    budget = common.versions()["budgets"]["wasm-gzip-bytes"]
    print(f"wasm: {dev.WASM.stat().st_size} bytes, {measured} compressed; the budget is {budget}")
    if measured > budget:
        raise Failed(f"the compressed module is {measured} bytes, over the budget of {budget}")
    # What is built here is what would be deployed. The finding says which
    # place is named and not its path: a log of this gate may be shared.
    places = {"the home directory": Path.home(), "the working copy": ROOT}
    named = checks.hygiene.machine_places(dev.WASM.read_bytes(), places)
    if named:
        raise Failed(
            f"the module names {' and '.join(named)} of the machine that built it; "
            "a release build trims its paths (`trim-paths` in Cargo.toml)"
        )
    print("wasm: the module names no path of this machine")


def gate_e2e() -> None:
    """The built Worker, and the local server that the tools start, keep their promises in the local Workers runtime."""
    if "wasm" not in PASSED:
        dev.build(release=True)
    if e2e.main() != 0:
        raise Failed("the end-to-end check failed")


GATES = {
    "policy": gate_policy,
    "fmt": gate_fmt,
    "lint": gate_lint,
    "test": gate_test,
    "docs": gate_docs,
    "deny": gate_deny,
    "wasm": gate_wasm,
    "e2e": gate_e2e,
}

# The gates that have passed in this run.
PASSED: set[str] = set()


def main() -> int:
    parser = argparse.ArgumentParser(prog="tools/gate.py", description="The quality gates of Bevaring.")
    parser.add_argument("names", nargs="*", metavar="NAME", help="the gates to run (default: all)")
    parser.add_argument("--list", action="store_true", help="list the gates and exit")
    arguments = parser.parse_args()
    if arguments.list:
        for name, gate in GATES.items():
            print(f"{name:8} {gate.__doc__}")
        return 0
    unknown = [name for name in arguments.names if name not in GATES]
    if unknown:
        parser.error(f"unknown gate: {', '.join(unknown)}. Known: {', '.join(GATES)}")
    names = arguments.names or list(GATES)

    failed = []
    for name in names:
        started = time.monotonic()
        print(f"--- gate {name}: {GATES[name].__doc__}", flush=True)
        try:
            GATES[name]()
        except (Failed, dev.ToolError, subprocess.CalledProcessError) as error:
            print(f"gate {name}: {error}", flush=True)
            print(f"gate {name}: FAILED ({time.monotonic() - started:.0f} s)", flush=True)
            failed.append(name)
        else:
            PASSED.add(name)
            print(f"gate {name}: PASSED ({time.monotonic() - started:.0f} s)", flush=True)
    summary = f"gates: {len(names) - len(failed)} passed, {len(failed)} failed"
    print(summary + (f" ({', '.join(failed)})" if failed else ""), flush=True)
    return 1 if failed else 0


if __name__ == "__main__":
    import os

    os.chdir(ROOT)
    sys.exit(main())
