#!/usr/bin/env python3
"""Guard for heavy local runs: builds, test suites, bundle builds.

Usage:
    python3 -B tools/heavy.py [options] -- COMMAND [ARG...]

The guard exists so that a heavy run on a shared developer machine stays
polite. It does five things, and reports what it did:

1. Waits until the machine is not busy (1-minute load average at or below
   half the logical cores) and not hot.
2. Runs the command at the lowest CPU and I/O priority.
3. Limits Cargo and the Rust test harness to at most half the logical cores
   (``CARGO_BUILD_JOBS``, ``RUST_TEST_THREADS``), unless the caller already
   set a lower value.
4. Watches the CPU temperature while the command runs. At the pause
   threshold it stops the whole process group, and continues it once the
   temperature is back under the resume threshold.
5. Prints the duration, the time spent paused and the peak temperature.

The exit status is the command's own. If the guard gives up waiting, or the
command exceeds ``--timeout``, the exit status is 124.

Hosted CI does not use this guard: a CI runner is not shared with a person.
The guard uses only the Python standard library.
"""

from __future__ import annotations

import argparse
import glob
import os
import shutil
import signal
import subprocess
import sys
import time

# The defaults are the project's limits. A caller may lower them; the guard
# refuses to raise them.
PAUSE_AT_C = 85.0
RESUME_BELOW_C = 70.0

# hwmon driver names that report the CPU package temperature.
CPU_SENSORS = ("k10temp", "zenpower", "coretemp", "cpu_thermal")

POLL_SECONDS = 3.0


def find_sensor() -> str | None:
    """Return the path of the CPU temperature input, or None."""
    for name_file in sorted(glob.glob("/sys/class/hwmon/hwmon*/name")):
        try:
            with open(name_file, encoding="ascii") as handle:
                name = handle.read().strip()
        except OSError:
            continue
        if name in CPU_SENSORS:
            candidate = os.path.join(os.path.dirname(name_file), "temp1_input")
            if os.path.exists(candidate):
                return candidate
    return None


def read_temperature(sensor: str | None) -> float | None:
    """Return the CPU temperature in degrees Celsius, or None."""
    if sensor is None:
        return None
    try:
        with open(sensor, encoding="ascii") as handle:
            return int(handle.read().strip()) / 1000.0
    except (OSError, ValueError):
        return None


def load_average() -> float | None:
    """Return the 1-minute load average, or None where it is unavailable."""
    try:
        return os.getloadavg()[0]
    except (AttributeError, OSError):
        return None


def say(message: str) -> None:
    print(f"heavy: {message}", file=sys.stderr, flush=True)


def wait_until_calm(
    sensor: str | None,
    max_load: float,
    pause_at: float,
    resume_below: float,
    max_wait: float,
) -> tuple[bool, float]:
    """Wait for an acceptable load and temperature. Return (ok, waited)."""
    started = time.monotonic()
    announced = False
    cooling = False
    while True:
        load = load_average()
        temperature = read_temperature(sensor)
        if temperature is not None and temperature >= pause_at:
            cooling = True
        if cooling and temperature is not None and temperature < resume_below:
            cooling = False
        busy = load is not None and load > max_load
        if not busy and not cooling:
            return True, time.monotonic() - started
        waited = time.monotonic() - started
        if waited >= max_wait:
            return False, waited
        if not announced:
            reasons = []
            if busy:
                reasons.append(f"load {load:.1f} is above {max_load:.1f}")
            if cooling:
                reasons.append(
                    f"CPU at {temperature:.0f} C, waiting for under "
                    f"{resume_below:.0f} C"
                )
            say("waiting to start: " + "; ".join(reasons))
            announced = True
        time.sleep(POLL_SECONDS)


def limit_env(name: str, limit: int, env: dict[str, str]) -> None:
    """Set ``name`` to ``limit`` unless a lower positive value is present."""
    current = env.get(name, "")
    if current.isdigit() and 0 < int(current) <= limit:
        return
    env[name] = str(limit)


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Run a heavy command politely on a shared machine.",
        usage="%(prog)s [options] -- COMMAND [ARG...]",
    )
    parser.add_argument(
        "--jobs",
        type=int,
        default=0,
        help="parallel jobs; default and maximum: half the logical cores",
    )
    parser.add_argument(
        "--pause-at",
        type=float,
        default=PAUSE_AT_C,
        help=f"pause at this CPU temperature in C (maximum {PAUSE_AT_C:.0f})",
    )
    parser.add_argument(
        "--resume-below",
        type=float,
        default=RESUME_BELOW_C,
        help=f"continue under this temperature in C (maximum {RESUME_BELOW_C:.0f})",
    )
    parser.add_argument(
        "--max-wait",
        type=float,
        default=1800.0,
        help="give up after waiting this many seconds in one stretch",
    )
    parser.add_argument(
        "--timeout",
        type=float,
        default=0.0,
        help="stop the command after this many seconds of run time (0: none)",
    )
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()

    command = args.command
    if command and command[0] == "--":
        command = command[1:]
    if not command:
        parser.error("no command given; put it after --")
    if args.pause_at > PAUSE_AT_C or args.resume_below > RESUME_BELOW_C:
        parser.error("the temperature limits can be lowered, not raised")
    if args.resume_below >= args.pause_at:
        parser.error("--resume-below must be lower than --pause-at")

    cores = os.cpu_count() or 2
    half = max(1, cores // 2)
    jobs = half if args.jobs <= 0 else min(args.jobs, half)

    sensor = find_sensor()
    if sensor is None:
        say("no CPU temperature sensor found; running without the heat guard")

    ok, waited_before = wait_until_calm(
        sensor, float(half), args.pause_at, args.resume_below, args.max_wait
    )
    if not ok:
        say(f"gave up after waiting {waited_before:.0f} s for the machine to calm down")
        return 124

    env = dict(os.environ)
    limit_env("CARGO_BUILD_JOBS", jobs, env)
    limit_env("RUST_TEST_THREADS", jobs, env)

    prefix: list[str] = []
    if shutil.which("nice"):
        prefix += ["nice", "-n", "19"]
    if shutil.which("ionice"):
        prefix += ["ionice", "-c", "3"]

    started = time.monotonic()
    peak = read_temperature(sensor)
    paused_total = 0.0
    pauses = 0
    try:
        child = subprocess.Popen(prefix + command, env=env, start_new_session=True)
    except OSError as error:
        say(f"cannot start {command[0]!r}: {error}")
        return 127

    def signal_group(signum: int) -> None:
        try:
            os.killpg(child.pid, signum)
        except ProcessLookupError:
            pass

    def forward(signum: int, _frame: object) -> None:
        signal_group(signal.SIGCONT)
        signal_group(signum)

    signal.signal(signal.SIGINT, forward)
    signal.signal(signal.SIGTERM, forward)

    timed_out = False
    gave_up = False
    while True:
        try:
            child.wait(timeout=POLL_SECONDS)
            break
        except subprocess.TimeoutExpired:
            pass
        temperature = read_temperature(sensor)
        if temperature is not None and (peak is None or temperature > peak):
            peak = temperature
        if temperature is not None and temperature >= args.pause_at:
            signal_group(signal.SIGSTOP)
            pauses += 1
            pause_started = time.monotonic()
            say(
                f"paused at {temperature:.0f} C; continuing under "
                f"{args.resume_below:.0f} C"
            )
            while True:
                time.sleep(POLL_SECONDS)
                temperature = read_temperature(sensor)
                if temperature is None or temperature < args.resume_below:
                    break
                if time.monotonic() - pause_started >= args.max_wait:
                    gave_up = True
                    break
            paused_total += time.monotonic() - pause_started
            signal_group(signal.SIGCONT)
            if gave_up:
                say("the machine did not cool down; stopping the command")
                signal_group(signal.SIGTERM)
                child.wait()
                break
            say(f"continued at {temperature if temperature is not None else 0:.0f} C")
        run_time = time.monotonic() - started - paused_total
        if args.timeout > 0 and run_time >= args.timeout:
            timed_out = True
            say(f"run time passed {args.timeout:.0f} s; stopping the command")
            signal_group(signal.SIGTERM)
            child.wait()
            break

    duration = time.monotonic() - started
    peak_text = "unknown" if peak is None else f"{peak:.0f} C"
    say(
        f"done: {duration:.0f} s, of which paused {paused_total:.0f} s in "
        f"{pauses} pause(s); waited {waited_before:.0f} s before the start; "
        f"peak {peak_text}; jobs {jobs}"
    )
    if timed_out or gave_up:
        return 124
    code = child.returncode
    return code if code >= 0 else 128 - code


if __name__ == "__main__":
    sys.exit(main())
