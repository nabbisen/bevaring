#!/usr/bin/env python3
"""End-to-end check of Bevaring in the local Workers runtime.

Usage:
    python3 -B tools/gate.py e2e     build the Worker, then run this check
    python3 -B tools/e2e.py          run this check on the Worker as built

The unit and contract tests prove each part. This check proves what only
the assembled product can show: that the built WebAssembly module starts in
the real runtime, reads the real database through the real binding, serves
the static files next to the pages, and keeps the promises of the design
there: tenant isolation, the account scope of a person, development
sign-in, the language choice and the response headers.

It uses its own databases under `target/e2e/` and its own ports, so it never
touches a developer's local data or a server that is already running. It
starts one server per demonstration user, each with a sign-in key of its
own, signs in the way a browser does (it opens the link, reads the form of
the page, sends it and keeps the cookie), and stops each server it started.

Three more servers show what cannot be shown with a working one: a Worker
without development sign-in, a Worker whose configuration cannot be used,
and a database that cannot answer. The tool that developers start,
`tools/dev.py serve`, is run as well: what it prints, what it leaves
behind, and that the server ends with it in each of the ways it is
stopped here.

It also checks what the tools promise about the local runtime around the
Worker: what it listens on, that it offers no debugger, what it answers by
itself, what it writes, and that a setting in a developer's own shell does
not change any of that. Every server is started from such a shell. That
part reads `/proc` and needs Linux, like the project's other tools.

One of its databases holds data that was seeded five days ago: a result
must say the same then, with a warning, because no new data arrived.

What signing in leaves behind, and what a refused request leaves behind, is
read from the local database itself, while the server that serves it runs and
is asked nothing: the database is in write-ahead mode, which lets another
process read it. The check of an expired session changes two times of one row
there, and the check of a change that fails plants a trigger in a database of
its own.

The local runtime hands a client the answer to a request that it was answered
without reading its body only once the whole stated body has arrived. So
every request here sends the body it states.
"""

from __future__ import annotations

import contextlib
import errno
import hashlib
import hmac
import http.client
import json
import os
import re
import select
import shutil
import signal
import socket
import sqlite3
import stat
import struct
import subprocess
import sys
import time
from collections.abc import Callable
from dataclasses import dataclass, field
from datetime import datetime, timezone
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlencode

import common
import dev
import seed as demo
from common import ROOT

WORK = ROOT / "target" / "e2e"
# Data that was seeded just now, and data that was seeded days ago.
STATE = WORK / "state"
STATE_AGED = WORK / "state-aged"
# A database without a schema: every statement fails.
STATE_EMPTY = WORK / "state-empty"
# A database that refuses every new session.
STATE_REFUSING = WORK / "state-refusing"
AGED_DAYS = 5
# Where the runtime's tool would write a log file of its own, if the
# project's tools did not switch that off.
TOOL_LOGS = WORK / "wrangler-logs"
READY_TIMEOUT_S = 90.0
# What a server writes about a request reaches its log after the answer has
# reached this check: the Worker writes a record, the runtime hands it to
# its tool, and the tool writes it, and a line of its own. A server that is
# stopped with the last answer loses them. So every server is asked for one
# last page, at an address that nothing else asks for, and is stopped when
# its log holds the record and the line of that request. The server writes
# about its requests in their order, so what it wrote about every request
# before is in the log by then (validation record, Run 9).
LAST_REQUEST_PATH = "/the-last-request-of-this-run"
# How long the log is waited for. On a slow machine the record was seen some
# milliseconds after its answer; the wait ends when it is there.
LOG_TIMEOUT_S = 10.0
# How long a port is waited for once no process of a run is left. A process
# that is ending shows no environment, and so no mark of its run, before
# its sockets are closed (validation record, Run 10, claim 95): asked at
# once, the port still accepted a connection in 116 of 120 cases.
PORT_TIMEOUT_S = 5.0
# How long nothing is asked of a server before its last request. A record
# names nothing of its request, so the record of the last request is known
# by the time its reference begins with: the Worker made every reference
# before it earlier than the pause, and makes this one after it. The Worker
# reads a clock of its own for a reference, and it was seen up to a
# millisecond behind the clock of this check (validation record, Run 10).
# So the boundary between the two kinds lies half a pause before this check
# reads its clock at the end of the pause, and the Worker's clock may be
# half a pause behind or ahead.
LAST_REQUEST_PAUSE_S = 0.2
# The runtime keeps a description of the client in this file when it has
# asked the platform for one over the network. The tools switch that off.
CLIENT_DESCRIPTION = ROOT / "node_modules" / ".mf" / "cf.json"
# What the pinned runtime listens on: the port of the application and
# three ports of its own parts. Another number is a reason to look at what
# opened or closed, and to state it in the security design.
LISTENERS = 4
# The name of a variable that marks every process a run of this check
# started, so that the ones that are left can be found.
RUN_MARK = "BEVARING_E2E_RUN"
# A key that only the environment of this check holds. See `FOREIGN_SHELL`.
SHELL_KEY = "a-key-from-the-shell-of-the-developer-0123456789"
# Where the runtime would write its whole configuration, the key included,
# if it were told to by the variable in `FOREIGN_SHELL`.
RUNTIME_CONFIGURATION = WORK / "runtime-configuration.json"
# The shell of a developer who has set what the runtime's tools read from
# their environment. Every server of this check is started from it, and
# none of it may arrive: a debugger in the process that holds the key, a
# file with the runtime's configuration, a log of everything, the
# explorer of local data, a request to the platform, and variables of the
# Worker that are not in the file of the run.
FOREIGN_SHELL = {
    "NODE_OPTIONS": "--inspect=127.0.0.1:0",
    "NODE_DEBUG": "http,net",
    "DEBUG": "*",
    "MINIFLARE_WORKERD_CONFIG_DEBUG": str(RUNTIME_CONFIGURATION),
    "WRANGLER_LOG": "debug",
    "X_LOCAL_EXPLORER": "true",
    "X_LOCAL_OBSERVABILITY": "true",
    "CLOUDFLARE_CF_FETCH_ENABLED": "true",
    "CLOUDFLARE_INCLUDE_PROCESS_ENV": "true",
    dev.DEVELOPMENT_USER_VARIABLE: demo.PERSONAS["manager"],
    dev.DEVELOPMENT_KEY_VARIABLE: SHELL_KEY,
}
HOUR_MS = 3_600_000
DAY_MS = 24 * HOUR_MS
MONTHS = ("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")

SECURITY_HEADERS = {
    "content-type": "text/html; charset=utf-8",
    "cache-control": "no-store",
    "x-content-type-options": "nosniff",
    "x-frame-options": "DENY",
    "referrer-policy": "no-referrer",
    "cross-origin-opener-policy": "same-origin",
    "cross-origin-resource-policy": "same-origin",
    "x-robots-tag": "noindex, nofollow",
    "vary": "Accept-Language, Cookie",
}

MISSING_ACCOUNT = demo.uid(demo.ACCOUNT, 0xFFF)

# What a browser names the body of a form.
FORM_CONTENT = "application/x-www-form-urlencoded"
# A session token as a cookie writes it, and the cookies of sign-in.
TOKEN_COOKIE = re.compile(r"bevaring_session(?:_\d+)?=([0-9a-f]{64})")
# What the gate computes the digest of a token from, before the token.
DIGEST_CONTEXT = b"bevaring.session.v1\0"
SESSION_LIFETIME_MS = 12 * 3_600_000
# How far the clock of the Worker may be from the clock of this check.
CLOCK_MARGIN_MS = 5_000
# The largest body the server reads.
BODY_LIMIT = 16_384

# The notice of the environment as it is read, by the language of the page:
# its title, what stands between the two sentences, and the sentence. The
# words are written out, so that a wrong word in the catalogue is seen.
NOTICE = {
    "en": "Demonstration environment. Sign-in here is for demonstration and does not protect data like a real service. Do not enter real customer data.",
    "ja": "デモ用の環境です。ここでのサインインはデモ用であり、実際のサービスのようにはデータを保護しません。実際の顧客データを入力しないでください。",
}


class TextOf(HTMLParser):
    """Collects the text a person reads, with single spaces."""

    def __init__(self) -> None:
        super().__init__()
        self.parts: list[str] = []

    def handle_data(self, data: str) -> None:
        self.parts.append(data)


def text_of(html: str) -> str:
    """The visible text of a document."""
    parser = TextOf()
    parser.feed(html)
    return " ".join(" ".join(parser.parts).split())


class NoticesOf(HTMLParser):
    """The text of each notice of the environment in a document: its text nodes joined with nothing.

    `text_of` puts a space between text nodes and would hide a missing one.
    """

    def __init__(self) -> None:
        super().__init__()
        self.notices: list[str] = []
        # How many sections are open, from the notice inwards.
        self.depth = 0

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        if tag != "section":
            return
        if self.depth:
            self.depth += 1
        elif "environment" in (dict(attrs).get("class") or "").split():
            self.depth = 1
            self.notices.append("")

    def handle_endtag(self, tag: str) -> None:
        if tag == "section" and self.depth:
            self.depth -= 1

    def handle_data(self, data: str) -> None:
        if self.depth:
            self.notices[-1] += data


def notices_of(html: str) -> list[str]:
    """The notices of the environment in a document, as they are read."""
    parser = NoticesOf()
    parser.feed(html)
    return parser.notices


class FormsOf(HTMLParser):
    """The forms of a document: the attributes of each, and of each control in it."""

    def __init__(self) -> None:
        super().__init__()
        self.forms: list[tuple[dict[str, str], list[tuple[str, dict[str, str]]]]] = []
        self.inside = False

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        held = {name: value or "" for name, value in attrs}
        if tag == "form":
            self.inside = True
            self.forms.append((held, []))
        elif self.inside and tag in ("input", "button", "select", "textarea"):
            self.forms[-1][1].append((tag, held))

    def handle_endtag(self, tag: str) -> None:
        if tag == "form":
            self.inside = False


def forms_of(html: str) -> list[tuple[dict[str, str], list[tuple[str, dict[str, str]]]]]:
    parser = FormsOf()
    parser.feed(html)
    return parser.forms


def sent_by(form: tuple[dict[str, str], list[tuple[str, dict[str, str]]]]) -> bytes:
    """The body a browser sends for a form of hidden fields."""
    return urlencode([(held.get("name", ""), held.get("value", "")) for tag, held in form[1] if tag == "input"]).encode()


def utc_text(unix_ms: int) -> str:
    """An instant as the English pages write it."""
    moment = datetime.fromtimestamp(unix_ms / 1000, tz=timezone.utc)
    return f"{moment.day} {MONTHS[moment.month - 1]} {moment.year}, {moment.hour:02}:{moment.minute:02} UTC"


@dataclass
class Response:
    """What the server answered."""

    status: int
    headers: dict[str, str]
    body: str

    @property
    def text(self) -> str:
        return text_of(self.body)


@dataclass
class Report:
    """The outcome of the checks."""

    checks: int = 0
    failures: list[str] = field(default_factory=list)
    context: str = ""

    def check(self, passed: bool, what: str) -> None:
        self.checks += 1
        if not passed:
            self.failures.append(f"[{self.context}] {what}")

    def equal(self, actual, expected, what: str) -> None:
        self.check(actual == expected, f"{what}: expected {expected!r}, got {actual!r}")

    def contains(self, haystack: str, needle: str, what: str) -> None:
        self.check(needle in haystack, f"{what}: {needle!r} is missing")

    def lacks(self, haystack: str, needle: str, what: str) -> None:
        self.check(needle not in haystack, f"{what}: {needle!r} must not appear")


def read_response(answer: http.client.HTTPResponse) -> Response:
    """Reads an answer to its end."""
    body = answer.read().decode("utf-8")
    collected: dict[str, str] = {}
    for name, value in answer.getheaders():
        key = name.lower()
        collected[key] = f"{collected[key]}, {value}" if key in collected else value
    return Response(answer.status, collected, body)


def user_and_key(user: str, key: str) -> dict[str, str]:
    """The variables of development sign-in, as `tools/dev.py serve` hands them over."""
    return {dev.DEVELOPMENT_USER_VARIABLE: user, dev.DEVELOPMENT_KEY_VARIABLE: key}


def free_port() -> int:
    """A TCP port on the loopback address that is free right now."""
    with socket.socket() as probe:
        probe.bind((dev.LOOPBACK, 0))
        return probe.getsockname()[1]


def database_file(state: Path) -> Path:
    """The file of the local database that is kept under `state`."""
    files = [path for path in (state / "v3" / "d1").rglob("*.sqlite") if path.name != "metadata.sqlite"]
    if len(files) != 1:
        raise RuntimeError(f"one database file was expected under {state}, found {len(files)}")
    return files[0]


Database = dict[str, list[dict]]


def read_database(state: Path) -> Database:
    """Every row of every table of a local database, as one snapshot.

    The tables of the runtime itself are left out.
    """
    connection = sqlite3.connect(f"{database_file(state).as_uri()}?mode=ro", uri=True, timeout=10, isolation_level=None)
    try:
        connection.row_factory = sqlite3.Row
        connection.execute("BEGIN")
        tables = connection.execute(
            "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT GLOB 'sqlite_*' AND name NOT GLOB '_cf_*' ORDER BY name"
        ).fetchall()
        return {row["name"]: sorted((dict(found) for found in connection.execute(f'SELECT * FROM "{row["name"]}"')), key=repr) for row in tables}
    finally:
        connection.close()


def change_database(state: Path, statement: str, parameters: tuple = ()) -> int:
    """Runs one statement on a local database of this check. The number of rows it changed."""
    connection = sqlite3.connect(database_file(state), timeout=10)
    try:
        with connection:
            return connection.execute(statement, parameters).rowcount
    finally:
        connection.close()


def new_rows(before: Database, after: Database, table: str) -> list[dict]:
    """The rows of a table that are in `after` and not in `before`: new ones, and changed ones."""
    return [row for row in after.get(table, []) if row not in before.get(table, [])]


def holds(database: Database, token: str) -> bool:
    """Whether a column of a table holds a session token, as text or as its bytes."""
    as_bytes = bytes.fromhex(token)
    for rows in database.values():
        for row in rows:
            for value in row.values():
                if isinstance(value, bytes) and (as_bytes in value or token.encode() in value):
                    return True
                if isinstance(value, str) and token in value.lower():
                    return True
    return False


def token_digest(key: str, token: str) -> str:
    """The digest the session of a token is kept under: computed here, and not asked of the Worker."""
    return hmac.new(key.encode(), DIGEST_CONTEXT + bytes.fromhex(token), hashlib.sha256).hexdigest()


def filled(key: str, length: int) -> bytes:
    """A form of exactly `length` bytes: the key, and a second field that fills the rest."""
    head = f"key={key}&x=".encode()
    return head + b"a" * (length - len(head))


@contextlib.contextmanager
def foreign_shell(mark: str):
    """Makes the environment of this process the shell of `FOREIGN_SHELL`, for the block.

    What is started inside inherits it, as a tool inherits the shell it is
    started from. `mark` goes along, to find the processes afterwards.
    """
    added = {**FOREIGN_SHELL, RUN_MARK: mark}
    before = {name: os.environ.get(name) for name in added}
    os.environ.update(added)
    try:
        yield
    finally:
        for name, value in before.items():
            if value is None:
                os.environ.pop(name, None)
            else:
                os.environ[name] = value


def environment_of(process: int) -> dict[str, str] | None:
    """The environment a process was started with. None: it is gone, or not ours to read."""
    try:
        raw = Path(f"/proc/{process}/environ").read_bytes()
    except OSError:
        return None
    pairs = (entry.decode("utf-8", "replace").partition("=") for entry in raw.split(b"\0") if entry)
    return {name: value for name, _, value in pairs}


def marked(mark: str) -> list[int]:
    """Every process of this machine that a run with this mark started."""
    found = []
    for entry in Path("/proc").iterdir():
        if entry.name.isdigit() and int(entry.name) != os.getpid():
            environment = environment_of(int(entry.name))
            if environment is not None and environment.get(RUN_MARK) == mark:
                found.append(int(entry.name))
    return sorted(found)


def gone(mark: str, timeout: float = 20.0) -> list[int]:
    """The processes of a run that are still there after `timeout` seconds: none, if all is well."""
    deadline = time.monotonic() + timeout
    while (left := marked(mark)) and time.monotonic() < deadline:
        time.sleep(0.2)
    return left


def listening(port: int, timeout: float = PORT_TIMEOUT_S) -> bool:
    """Whether a port of this machine is still open after `timeout` seconds: not, if all is well.

    Only a connection that is refused says that nothing listens. One that
    gets no answer says nothing: a listener that accepts nobody takes the
    first connection and leaves the next ones waiting.
    """
    deadline = time.monotonic() + timeout
    while True:
        with socket.socket() as probe:
            probe.settimeout(1.0)
            if probe.connect_ex((dev.LOOPBACK, port)) == errno.ECONNREFUSED:
                return False
        if time.monotonic() >= deadline:
            return True
        time.sleep(0.05)


class Server:
    """The built Worker, served for one demonstration user on one database."""

    def __init__(
        self,
        label: str,
        persona: str,
        state: Path,
        seeded_ms: int,
        variables: Callable[[str, str], dict[str, str]] = user_and_key,
    ) -> None:
        self.label = label
        self.persona = persona
        self.state = state
        # When the demonstration data of the database was generated.
        self.seeded_ms = seeded_ms
        self.port = free_port()
        self.key = dev.new_key()
        # What the Worker is given: by default the user and the key.
        self.variables = variables(dev.persona(persona), self.key)
        # What a scenario saw and a check after the server's end compares.
        self.seen: dict[str, str | None] = {}
        # The cookie a browser holds after sign-in. None: not signed in.
        self.cookie: str | None = None
        # Every session token this server has set in a cookie.
        self.tokens: list[str] = []
        # How many answers were pages of the Worker: each leaves a record.
        self.pages = 0
        # How many of them had a body and so were read for the notice of
        # the environment, and the addresses of those without it.
        self.read_for_notice = 0
        self.without_notice: list[str] = []
        self.log_path = WORK / f"server-{label}.log"
        # Whether the log held what the server wrote about its last request
        # when the server was stopped. None: it was stopped without that
        # request, because the scenario failed.
        self.log_complete: bool | None = None
        # The time, in milliseconds, that no reference but that of the last
        # request reaches: half a pause before it was sent. None: the last
        # request was not made.
        self.last_request_after_ms: int | None = None
        self.mark = f"{label}-{self.port}"
        self.server: common.Server | None = None

    def __enter__(self) -> "Server":
        try:
            # The file with the variables exists while the server starts,
            # and no longer, as with `tools/dev.py serve`.
            with dev.private_variables(self.variables, self.port, WORK) as variables:
                # The same command that `tools/dev.py serve` runs.
                command = common.serve_command(self.port, variables, self.state)
                with open(self.log_path, "w", encoding="utf-8") as log, foreign_shell(self.mark):
                    # If the runtime's tool wrote a log file of its own, it
                    # would be here, where this check can see it.
                    self.server = common.Server(command, env={"WRANGLER_LOG_PATH": str(TOOL_LOGS)}, output=log)
                start = self.server.wait_until_ready(READY_TIMEOUT_S)
            if start is not common.Start.READY:
                how = "ended before it was ready" if start is common.Start.ENDED else "was not ready in time"
                raise RuntimeError(f"the server for {self.label} {how}; see {self.log_path}")
            return self
        except BaseException:
            # Also when the wait is interrupted: nothing stays behind.
            self.stop()
            raise

    def __exit__(self, failed, *_exc) -> None:
        try:
            if failed is None:
                self.log_complete = self.last_request(LOG_TIMEOUT_S)
        finally:
            self.stop()

    def last_request(self, timeout: float) -> bool:
        """Asks for one last page, as nobody, and waits until the log holds what the server wrote about it.

        The line of the runtime's tool names the address, which nothing else
        asks for. The record is known by its reference, which begins with the
        time of its request in milliseconds (a UUID of version 7): it is the
        one reference that is younger than half a pause before the clock is
        read here (`LAST_REQUEST_PAUSE_S`). This holds because a scenario
        sends nothing during the pause, and whatever it sent before had
        reached the Worker by then: it was answered, or given up seconds
        earlier with a failed check.
        False: the log did not hold both after `timeout` seconds.
        """
        time.sleep(LAST_REQUEST_PAUSE_S)
        asked_ms = time.time_ns() // 1_000_000
        self.last_request_after_ms = asked_ms - int(LAST_REQUEST_PAUSE_S * 1000) // 2
        self.get(LAST_REQUEST_PATH, signed_in=False)
        line = f"[wrangler:info] GET {LAST_REQUEST_PATH} "
        deadline = time.monotonic() + timeout
        while True:
            try:
                recorded = len(self.records_of_the_last_request()) > 0
            except ValueError:
                # A line that is being written.
                recorded = False
            if recorded and line in self.log_path.read_text(encoding="utf-8"):
                return True
            if time.monotonic() >= deadline:
                return False
            time.sleep(0.01)

    def records_of_the_last_request(self) -> list[dict]:
        """The records whose reference is younger than half a pause before the last request: one, when the log is as it should be."""
        after = self.last_request_after_ms
        return [] if after is None else [record for record in self.log_records() if reference_ms(record) >= after]

    def stop(self) -> None:
        """Stops the server this object started, and nothing else."""
        if self.server is not None:
            self.server.stop()

    def counted(self, response: Response, asked: str) -> Response:
        """Counts an answer that is a page of the Worker, and hands it on.

        A page with a body is read for the notice of the environment here,
        where every answer passes. `asked`: the method and the address. It
        is recorded without its query, which can hold the key.
        """
        self.tokens.extend(TOKEN_COOKIE.findall(response.headers.get("set-cookie", "")))
        if "content-security-policy" in response.headers:
            self.pages += 1
            if response.body:
                self.read_for_notice += 1
                expected = NOTICE.get(response.headers.get("content-language", ""))
                if notices_of(response.body) != [expected]:
                    self.without_notice.append(asked.split("?")[0])
        return response

    def request(
        self,
        method: str,
        path: str,
        headers: dict[str, str] | None = None,
        *,
        signed_in: bool = True,
        body: bytes | None = None,
    ) -> Response:
        """Sends a request the way the browser of this user would.

        `signed_in=False` leaves out the cookie of sign-in, as a browser
        that never opened the sign-in link would.
        """
        # The Host a browser sends for the address of the sign-in link.
        sent = {"Host": self.host, **(headers or {})}
        if signed_in and self.cookie is not None:
            others = sent.get("Cookie")
            sent["Cookie"] = f"{self.cookie}; {others}" if others else self.cookie
        connection = http.client.HTTPConnection(dev.LOOPBACK, self.port, timeout=30)
        try:
            connection.request(method, path, body=body, headers=sent)
            return self.counted(read_response(connection.getresponse()), f"{method} {path}")
        finally:
            connection.close()

    def get(self, path: str, headers: dict[str, str] | None = None, *, signed_in: bool = True) -> Response:
        return self.request("GET", path, headers, signed_in=signed_in)

    def post(
        self,
        path: str,
        body: bytes,
        headers: dict[str, str | None] | None = None,
        *,
        signed_in: bool = True,
    ) -> Response:
        """Sends a form the way a browser does from a page of this server.

        A header given as None is not sent.
        """
        sent = {
            "Content-Type": FORM_CONTENT,
            "Sec-Fetch-Site": "same-origin",
            "Origin": f"http://{self.host}",
            **(headers or {}),
        }
        kept = {name: value for name, value in sent.items() if value is not None}
        return self.request("POST", path, kept, signed_in=signed_in, body=body)

    def post_with_fields(self, path: str, fields: list[tuple[str, str]], body: bytes) -> Response:
        """Sends a `POST` with the cookie of the browser and exactly these header fields.

        A field may stand twice, which a mapping of fields cannot say.
        """
        connection = http.client.HTTPConnection(dev.LOOPBACK, self.port, timeout=30)
        try:
            connection.putrequest("POST", path, skip_host=True, skip_accept_encoding=True)
            cookie = [("Cookie", self.cookie)] if self.cookie is not None else []
            for name, value in [("Host", self.host), *cookie, *fields, ("Content-Length", str(len(body)))]:
                connection.putheader(name, value)
            connection.endheaders(body)
            return self.counted(read_response(connection.getresponse()), f"POST {path}")
        finally:
            connection.close()

    def post_in_chunks(self, path: str, body: bytes, *, ended: bool = True) -> Response | None:
        """Sends a form in chunks, with no stated length.

        `ended=False` leaves the body open: the chunk that ends it is never
        sent. None: no answer arrived while it was open.
        """
        head = (
            f"POST {path} HTTP/1.1\r\nHost: {self.host}\r\nContent-Type: {FORM_CONTENT}\r\n"
            "Sec-Fetch-Site: same-origin\r\nTransfer-Encoding: chunked\r\n\r\n"
        ).encode()
        with socket.create_connection((dev.LOOPBACK, self.port), timeout=30) as connection:
            connection.sendall(head)
            for at in range(0, len(body), 4096):
                chunk = body[at : at + 4096]
                connection.sendall(b"%x\r\n%s\r\n" % (len(chunk), chunk))
            if ended:
                connection.sendall(b"0\r\n\r\n")
            answer = http.client.HTTPResponse(connection)
            try:
                answer.begin()
                return self.counted(read_response(answer), f"POST {path}")
            except TimeoutError:
                return None

    @property
    def key_form(self) -> bytes:
        """The body of the form of sign-in."""
        return urlencode({"key": self.key}).encode()

    def raw(self, request: bytes) -> Response:
        """Sends the bytes of a request as they are: what no client library would send."""
        with socket.create_connection((dev.LOOPBACK, self.port), timeout=30) as connection:
            connection.sendall(request)
            answer = http.client.HTTPResponse(connection)
            answer.begin()
            asked = request.split(b"\r\n", 1)[0].decode("latin-1")
            return self.counted(read_response(answer), asked)

    @property
    def host(self) -> str:
        """The host and the port of this server, as its sign-in link names them."""
        return f"{dev.LOOPBACK}:{self.port}"

    @property
    def sign_in_path(self) -> str:
        """The sign-in link without its origin."""
        return dev.sign_in_link(self.port, self.key).removeprefix(f"http://{self.host}")

    def sign_in(self, report: Report) -> None:
        """Signs in as a browser does: opens the link, sends the form of the page, keeps the cookie."""
        # The link names the address the server listens on, and not a name
        # that also stands for an address where it does not listen.
        link = dev.sign_in_link(self.port, self.key)
        report.check(link.startswith(f"http://{self.host}/"), "sign-in: the link names the address the server listens on")
        offered = self.get(self.sign_in_path)
        report.equal(offered.status, 200, "sign-in: the page of the link")
        forms = forms_of(offered.body)
        report.equal(
            [(held.get("method"), held.get("action")) for held, _ in forms],
            [("post", dev.SIGN_IN_PATH)],
            "sign-in: one form, to the address of sign-in",
        )
        answer = self.post(dev.SIGN_IN_PATH, sent_by(forms[0]) if forms else b"")
        report.equal(answer.status, 303, "sign-in: status")
        report.equal(answer.headers.get("location"), "/", "sign-in: leads to the start page")
        cookie = answer.headers.get("set-cookie", "")
        # The cookie is named after the port, so that a browser can be
        # signed in to several local servers at once.
        report.check(
            re.fullmatch(rf"{self.cookie_name}=[0-9a-f]{{64}}; Path=/; HttpOnly; SameSite=Lax", cookie) is not None,
            f"sign-in: the cookie, got {cookie!r}",
        )
        self.cookie = cookie.split(";")[0] or None

    @property
    def cookie_name(self) -> str:
        """The name of the cookie of a session on this server."""
        return f"bevaring_session_{self.port}"

    @property
    def token(self) -> str:
        """The session token the browser holds."""
        return (self.cookie or "").partition("=")[2]

    def last_delivery(self, hours_before_seeding: int) -> str:
        """When a source last delivered, as the English pages write it."""
        return utc_text(self.seeded_ms - hours_before_seeding * HOUR_MS)

    def log_records(self) -> list[dict]:
        """The request records the Worker wrote."""
        records = []
        for line in self.log_path.read_text(encoding="utf-8").splitlines():
            start = line.find('{"event":"request"')
            if start >= 0:
                # The runtime's tool may write more on the line, before the
                # record and after it: a level, colours.
                record, _end = json.JSONDecoder().raw_decode(line[start:])
                records.append(record)
        return records


def reference_ms(record: dict) -> int:
    """The time a reference begins with, in milliseconds. -1: the record has no reference of that form."""
    reference = str(record.get("reference", "")).replace("-", "")
    try:
        return int(reference[:12], 16) if len(reference) == 32 else -1
    except ValueError:
        return -1


def process_family(root: int) -> set[int]:
    """A process, every process of its session and everything they started."""
    table: dict[int, tuple[int, int]] = {}
    for entry in Path("/proc").iterdir():
        if not entry.name.isdigit():
            continue
        try:
            stat = (entry / "stat").read_text(encoding="utf-8", errors="replace")
        except OSError:
            # The process ended while the table was read.
            continue
        # The name of the program stands in brackets and may hold anything.
        fields = stat.rsplit(")", 1)[1].split()
        table[int(entry.name)] = (int(fields[1]), int(fields[3]))
    session = table[root][1]
    family = {process for process, (_parent, its_session) in table.items() if its_session == session}
    family.add(root)
    grew = True
    while grew:
        grew = False
        for process, (parent, _session) in table.items():
            if parent in family and process not in family:
                family.add(process)
                grew = True
    return family


def listening_sockets() -> dict[int, tuple[str, int]]:
    """Every listening TCP socket of this machine: its address and port, by socket number."""
    found: dict[int, tuple[str, int]] = {}
    for name, family, digits in (("tcp", socket.AF_INET, 8), ("tcp6", socket.AF_INET6, 32)):
        for line in Path(f"/proc/net/{name}").read_text(encoding="ascii").splitlines()[1:]:
            fields = line.split()
            # 0A: the socket listens.
            if fields[3] != "0A":
                continue
            address, port = fields[1].rsplit(":", 1)
            # The kernel writes an address as 32-bit words in the byte order of the machine.
            packed = b"".join(struct.pack("=I", int(address[at : at + 8], 16)) for at in range(0, digits, 8))
            found[int(fields[9])] = (socket.inet_ntop(family, packed), int(port, 16))
    return found


def datagram_sockets() -> dict[int, tuple[str, int]]:
    """Every UDP socket of this machine: its address and port, by socket number."""
    found: dict[int, tuple[str, int]] = {}
    for name in ("udp", "udp6"):
        for line in Path(f"/proc/net/{name}").read_text(encoding="ascii").splitlines()[1:]:
            fields = line.split()
            address, port = fields[1].rsplit(":", 1)
            found[int(fields[9])] = (address, int(port, 16))
    return found


def listeners_of(root: int, sockets: dict[int, tuple[str, int]] | None = None) -> list[tuple[str, int]]:
    """What a process, and everything it started, listens on.

    `sockets`: the sockets to look for among its descriptors. By default
    the listening TCP sockets of the machine.
    """
    sockets = listening_sockets() if sockets is None else sockets
    found = set()
    for process in process_family(root):
        try:
            descriptors = os.listdir(f"/proc/{process}/fd")
        except OSError:
            continue
        for descriptor in descriptors:
            try:
                target = os.readlink(f"/proc/{process}/fd/{descriptor}")
            except OSError:
                continue
            match = re.fullmatch(r"socket:\[(\d+)\]", target)
            if match and int(match.group(1)) in sockets:
                found.add(sockets[int(match.group(1))])
    return sorted(found)


def first_line(address: str, port: int, request: str) -> str | None:
    """The status line a listener answers to the bytes of a request.

    None: the listener answered nothing, or could not be reached. A check
    that only looks for the absence of a word in the answer would pass on
    that, so the callers require an answer.
    """
    received = b""
    try:
        with socket.create_connection((address, port), timeout=5) as connection:
            connection.sendall(request.encode("ascii"))
            while b"\r\n" not in received and len(received) < 4096:
                chunk = connection.recv(4096)
                if not chunk:
                    break
                received += chunk
    except OSError:
        return None
    if b"\r\n" not in received:
        return None
    return received.split(b"\r\n", 1)[0].decode("latin-1")


def accounts_path(tenant: str) -> str:
    return f"/t/{tenant}/accounts"


def account_path(tenant: str, account: str) -> str:
    return f"/t/{tenant}/accounts/{account}"


def check_page_headers(report: Report, response: Response, what: str) -> None:
    for name, value in SECURITY_HEADERS.items():
        report.equal(response.headers.get(name), value, f"{what}: header {name}")
    policy = response.headers.get("content-security-policy", "")
    report.check(policy.startswith("default-src 'none'"), f"{what}: content security policy")
    # The local environment is served over plain HTTP: no transport security.
    report.check("strict-transport-security" not in response.headers, f"{what}: no HSTS locally")
    report.check(response.body.startswith("<!DOCTYPE html><html lang="), f"{what}: a document")


def check_same_refusal(report: Report, first: Response, second: Response, replace: tuple[str, str], what: str) -> None:
    """Two refusals must not differ by anything but the requested address."""
    report.equal(first.status, second.status, f"{what}: status")
    report.equal(first.body.replace(replace[0], "X"), second.body.replace(replace[1], "X"), f"{what}: body")
    for name in ("content-type", "content-length", "content-language", "cache-control", "set-cookie"):
        report.equal(first.headers.get(name), second.headers.get(name), f"{what}: header {name}")


def check_sign_in(server: Server, report: Report) -> None:
    """Development sign-in: nothing without a session, and the key opens nothing by itself."""
    # A browser that never signed in is nobody, whatever it asks for, and
    # learns nothing: not even which addresses exist.
    refusals = []
    for path in ("/", accounts_path("sorano"), "/nothing", dev.SIGN_IN_PATH, f"{dev.SIGN_IN_PATH}?key={'0' * 43}"):
        refused = server.get(path, signed_in=False)
        report.equal(refused.status, 403, f"not signed in: {path}")
        check_page_headers(report, refused, f"not signed in: {path}")
        report.contains(refused.text, "Sign-in required", f"not signed in: {path}")
        report.contains(refused.text, "Open the sign-in link", f"not signed in: {path}")
        report.lacks(refused.text, "Sorano", f"not signed in: {path}")
        report.check("set-cookie" not in refused.headers, f"not signed in: {path}: no cookie")
        report.check("location" not in refused.headers, f"not signed in: {path}: no redirect")
        refusals.append(refused.body)
    report.equal(len(set(refusals)), 1, "not signed in: every address gets the same answer")
    refused = server.get("/?lang=ja", signed_in=False)
    report.equal(refused.status, 403, "not signed in, in Japanese")
    report.equal(refused.headers.get("content-language"), "ja", "not signed in, in Japanese: language")
    name = server.cookie_name
    # The key opens nothing by itself: not in a cookie of either name the
    # version before held it in, and not in the cookie of a session.
    for held in (f"bevaring_dev_key={server.key}", f"bevaring_dev_key_{server.port}={server.key}", f"bevaring_session={server.key}", f"{name}={server.key}"):
        for path in ("/", accounts_path("sorano"), account_path("sorano", demo.KITA), "/nothing"):
            refused = server.get(path, {"Cookie": held}, signed_in=False)
            report.equal(refused.status, 403, f"the key in the cookie {held.split('=')[0]}: {path}")
    # Nor does what is no session's token, in the cookie of this port, or
    # this session's token in the cookie of another local server.
    for cookie in (
        f"{name}=",
        f"{name}=" + "0" * 64,
        f"{name}={server.token[:-1]}",
        f"other={server.token}",
        f"bevaring_session={server.token}",
        f"bevaring_session_{server.port + 1}={server.token}",
    ):
        report.equal(server.get("/", {"Cookie": cookie}, signed_in=False).status, 403, f"a cookie without a session: {cookie.split('=')[0]}")
    # The key in the address of a page is not a sign-in.
    report.equal(server.get(f"/?key={server.key}", signed_in=False).status, 403, "the key in the address of a page")

    # The local runtime lets a client choose the address and the host a
    # Worker sees, with a header of its own. A page on another site that
    # reaches this server can send that header, but not the cookie.
    for headers in (
        {"MF-Original-URL": f"http://localhost:{server.port}/"},
        {"Host": "bevaring.example", "MF-Original-URL": f"http://localhost:{server.port}/"},
        {"Host": "bevaring.example", "MF-Original-URL": f"http://127.0.0.1:{server.port}{accounts_path('sorano')}"},
    ):
        spoofed = server.get("/", headers, signed_in=False)
        report.equal(spoofed.status, 403, f"a chosen address without the key: {sorted(headers)}")
        report.contains(spoofed.text, "Sign-in required", "a chosen address without the key")
        report.lacks(spoofed.text, "Mika", "a chosen address without the key")
        report.lacks(spoofed.text, "Sorano", "a chosen address without the key")

    # Opening the link offers to sign in, and signs nobody in.
    link = server.sign_in_path
    opened = server.get(link, signed_in=False)
    check_page_headers(report, opened, "the page of the link")
    report.contains(opened.text, "Sign in to this demonstration", "the page of the link: its heading")
    report.contains(opened.text, "You will be signed in as Mika Sato.", "the page of the link: the person")
    report.check("set-cookie" not in opened.headers, "the page of the link: no cookie")
    report.equal(server.get(link, {"Host": "bevaring.example"}, signed_in=False).status, 403, "sign-in: another host")
    report.equal(server.get("/", signed_in=True).status, 200, "signed in: start page")
    # A browser sends the cookies of every local server to each of them.
    among_others = {"Cookie": f"bevaring_session=other; bevaring_session_{server.port + 1}=other"}
    report.equal(server.get("/", among_others, signed_in=True).status, 200, "signed in: next to the cookies of other servers")

    # The runtime hands the Worker one `Cookie` field. A browser sends one;
    # a client that sends its cookies in two fields is not signed in,
    # because the runtime joins them into what is no list of cookies.
    ours = b"Cookie: %s=%s" % (name.encode(), server.token.encode())
    wrong = b"%s=wrong" % name.encode()
    for what, fields, status in (
        ("one field, among others", [b"Cookie: a=1; " + ours.removeprefix(b"Cookie: ") + b"; b=2"], 200),
        ("two fields, ours second", [b"Cookie: a=1", ours], 403),
        ("two fields, ours first", [ours, b"Cookie: a=1"], 403),
        # Of two cookies of one name, the first counts.
        ("the token, then what is none", [ours + b"; " + wrong], 200),
        ("what is no token, then the token", [b"Cookie: " + wrong + b"; " + ours.removeprefix(b"Cookie: ")], 403),
    ):
        request = b"GET / HTTP/1.1\r\nHost: %s\r\n%s\r\nConnection: close\r\n\r\n" % (server.host.encode(), b"\r\n".join(fields))
        report.equal(server.raw(request).status, status, f"cookies: {what}")

    # A request that is not HTTP as the Worker's libraries accept it is
    # answered like every other: by the pipeline, with its headers.
    for name, value in (("X-Probe", b"a\x01b"), ("Cookie", b"a=\x7f"), ("Accept-Language", b"\x02")):
        request = b"GET / HTTP/1.1\r\nHost: %s\r\n%s: %s\r\nConnection: close\r\n\r\n" % (server.host.encode(), name.encode(), value)
        malformed = server.raw(request)
        report.equal(malformed.status, 400, f"a header that cannot be read: {name}")
        check_page_headers(report, malformed, f"a header that cannot be read: {name}")
        report.contains(malformed.text, "Bad request", f"a header that cannot be read: {name}")


# Addresses that the local runtime keeps for itself, and header fields of
# its own with a value it does not accept: it answers these without asking
# the Worker.
# Each stands with the status the pinned runtime answers. The security
# design and the validation record list the same answers; when one changes
# with an upgrade, this check fails and the lists are read again.
RUNTIME_ADDRESSES = (
    ("/cdn-cgi/local/scheduled", 500),
    ("/cdn-cgi/handler/scheduled", 500),
    ("/cdn-cgi/mf/scheduled", 500),
    ("/cdn-cgi/local/email", 400),
    ("/cdn-cgi/handler/email", 400),
    ("/cdn-cgi/local/platform-proxy", 400),
    ("/cdn-cgi/image/x", 404),
)
RUNTIME_HEADERS = (
    ("MF-Route-Override", "x", 404),
    ("MF-Proxy-Shared-Secret", "abc", 400),
    ("MF-CF-Blob", "x", 500),
    ("MF-Original-URL", "x", 500),
    # A port that is no number, in the name of the host.
    ("Host", "127.0.0.1:abc", 500),
)
# The address where the runtime's tool tells a page to load itself again,
# and how the tool's own page asks for it.
LIVE_RELOAD = "/cdn-cgi/live-reload"
LIVE_RELOAD_PROTOCOL = "WRANGLER_PROXYWORKER_LIVE_RELOAD_PROTOCOL"

# The headers of a static file (public/_headers).
STATIC_HEADERS = {
    "x-content-type-options": "nosniff",
    "cross-origin-resource-policy": "same-origin",
    "cache-control": "public, max-age=300",
}

# How a debugger client asks for a connection. `more` holds further header lines.
DEBUGGER_UPGRADE = (
    "GET {path} HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
    "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n{more}\r\n"
)


def check_listeners(root: int, port: int, report: Report, what: str) -> list[tuple[str, int]]:
    """What a server and everything it started listens on: the loopback address, and no more than is known."""
    listeners = listeners_of(root)
    # Without the port of the application among them, the list is not the
    # list of this server, and the checks on it would prove nothing.
    report.check((dev.LOOPBACK, port) in listeners, f"{what}: the port of the application is among its listeners {listeners}")
    report.equal(len(listeners), LISTENERS, f"{what}: the number of its listeners {listeners}")
    for address, listener in listeners:
        report.equal(address, dev.LOOPBACK, f"{what}: the address of the listener on port {listener}")
    report.equal(listeners_of(root, datagram_sockets()), [], f"{what}: it holds no UDP socket")
    return listeners


def watches_of(processes: set[int]) -> int | None:
    """How many descriptors these processes hold for watching files. None: none of them could be read."""
    found, read = 0, 0
    for process in processes:
        try:
            descriptors = os.listdir(f"/proc/{process}/fd")
        except OSError:
            continue
        read += 1
        for descriptor in descriptors:
            with contextlib.suppress(OSError):
                found += "inotify" in os.readlink(f"/proc/{process}/fd/{descriptor}")
    return found if read else None


def check_environments(processes: set[int], report: Report, what: str, secrets_held: list[str]) -> None:
    """No process of a server was given a setting of the developer's shell, or a secret."""
    family = sorted(processes)
    read = 0
    for process in family:
        environment = environment_of(process)
        if environment is None:
            continue
        read += 1
        for name, value in FOREIGN_SHELL.items():
            if common.is_foreign_setting(name):
                # The project's own value may stand under the same name.
                report.check(environment.get(name) != value, f"{what}: the shell's {name} did not reach process {process}")
        foreign = sorted(name for name in environment if common.is_foreign_setting(name) and name not in common.QUIET_ENV and name != "WRANGLER_LOG_PATH")
        report.equal(foreign, [], f"{what}: settings of the runtime's tools in the environment of process {process}")
        for secret in secrets_held:
            report.check(all(secret not in value for value in environment.values()), f"{what}: a secret is in no environment (process {process})")
    report.check(read >= 3, f"{what}: the environments of the server's processes were read ({read} of {len(family)})")


def check_runtime(server: Server, report: Report) -> None:
    """What the tools promise about the local runtime around the Worker."""
    assert server.server is not None
    root = server.server.process.pid
    listeners = check_listeners(root, server.port, report, "runtime")
    check_environments(process_family(root), report, "runtime", [server.key, *server.tokens])
    # The server serves what was built when it started.
    report.equal(watches_of(process_family(root)), 0, "runtime: the server watches no file")
    # The shell asked for a file with the runtime's whole configuration.
    report.check(not RUNTIME_CONFIGURATION.exists(), "runtime: its configuration is written to no file")
    for address, port in listeners:
        where = f"runtime: {address} port {port}"
        host = f"[{address}]:{port}" if ":" in address else f"{address}:{port}"
        # A debugger of the runtime accepts a client that asks like this,
        # at these addresses, and lists what can be debugged at others.
        for path in ("/", "/ws", "/core:user:bevaring"):
            for more in ("", "Origin: http://localhost:3000\r\nUser-Agent: Mozilla/5.0\r\n"):
                answer = first_line(address, port, DEBUGGER_UPGRADE.format(path=path, host=host, more=more))
                report.check(answer is not None and " 101" not in answer, f"{where}: no debugger accepts a client at {path}, got {answer!r}")
        for path in ("/json", "/json/version", "/json/list"):
            answer = first_line(address, port, f"GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n")
            report.check(answer is not None and " 200" not in answer, f"{where}: {path} lists nothing to debug, got {answer!r}")
        # Whatever a listener leads to, it serves no page without a session.
        for path in ("/", accounts_path("sorano")):
            answer = first_line(address, port, f"GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n")
            report.check(answer is not None and answer.startswith("HTTP/1.1 403"), f"{where}: {path} is refused without a session, got {answer!r}")
    # The runtime can lead a request on the port of the application to a
    # service of its own that the client names. None is a debugger.
    for service in ("InspectorProxyWorker", "core:inspector-proxy"):
        answer = first_line(
            dev.LOOPBACK,
            server.port,
            DEBUGGER_UPGRADE.format(path="/", host=server.host, more=f"MF-Route-Override: {service}\r\n"),
        )
        report.check(answer is not None and " 101" not in answer, f"runtime: the port of the application leads to no debugger ({service}), got {answer!r}")
    # One address of the runtime's tool does accept such a client, when it
    # names the tool's own protocol: the one that tells a page to load
    # itself again. Nothing is ever said on it, because the server loads
    # nothing again. Without the protocol the Worker answers.
    reload = DEBUGGER_UPGRADE.format(path=LIVE_RELOAD, host=server.host, more=f"Sec-WebSocket-Protocol: {LIVE_RELOAD_PROTOCOL}\r\n")
    report.equal(first_line(dev.LOOPBACK, server.port, reload), "HTTP/1.1 101 Switching Protocols", "runtime: the address for loading again, asked the tool's way")
    with socket.create_connection((dev.LOOPBACK, server.port), timeout=5) as connection:
        connection.sendall(reload.encode("ascii"))
        connection.settimeout(1.5)
        said = b""
        with contextlib.suppress(TimeoutError):
            while chunk := connection.recv(4096):
                said += chunk
    report.equal(said.split(b"\r\n\r\n", 1)[-1], b"", "runtime: nothing is said on the address for loading again")
    for signed_in, status in ((True, 404), (False, 403)):
        plain = server.get(LIVE_RELOAD, signed_in=signed_in)
        report.equal(plain.status, status, f"runtime: the address for loading again, asked as a page{'' if signed_in else ', not signed in'}")
        check_page_headers(report, plain, "runtime: the address for loading again, asked as a page")

    # The runtime tells the Worker which protocol a request used, and a
    # client of the local server can choose the name. The Worker answers a
    # name it has never heard of like any other request.
    for protocol in ("HTTP/9", "", "h2"):
        chosen = server.get("/", {"MF-CF-Blob": json.dumps({"httpProtocol": protocol})})
        report.equal(chosen.status, 200, f"runtime: a protocol named {protocol!r}")
        check_page_headers(report, chosen, f"runtime: a protocol named {protocol!r}")
        report.contains(chosen.text, "Signed in as Mika Sato", f"runtime: a protocol named {protocol!r}")
    report.equal(server.get("/").status, 200, "runtime: the next request is answered")

    # What the runtime answers by itself is no page and leaves no record.
    # None of it gives anything of a tenant, with or without the key.
    asked = [(path, {}, status) for path, status in RUNTIME_ADDRESSES]
    asked += [("/", {name: value}, status) for name, value, status in RUNTIME_HEADERS]
    for path, headers, status in asked:
        for signed_in in (False, True):
            answer = server.get(path, headers, signed_in=signed_in)
            what = f"runtime: {path} {sorted(headers)}, {'signed in' if signed_in else 'not signed in'}"
            report.equal(answer.status, status, f"{what}: the runtime's own answer")
            report.check("content-security-policy" not in answer.headers, f"{what}: it is no page of the Worker")
            for word in ("Sorano", "Mika", "Kita", "Signed in", server.key, *server.tokens):
                report.lacks(answer.body, word, what)
    report.equal(server.get("/").status, 200, "runtime: the next request is answered, again")

    # The local database is the one thing the runtime keeps. The shell
    # asked for a store of captured requests, which would stand beside it.
    kept = sorted(entry.name for entry in (server.state / "v3").iterdir())
    report.check(set(kept) <= {"cache", "d1"}, f"runtime: it keeps the database and nothing else, found {kept}")


def as_manager(server: Server, report: Report) -> None:
    check_sign_in(server, report)
    check_runtime(server, report)
    home = server.get("/")
    report.equal(home.status, 200, "start page")
    check_page_headers(report, home, "start page")
    report.contains(home.text, "Signed in as Mika Sato", "start page")
    report.contains(home.body, '<a href="/t/sorano/accounts">Sorano Systems</a>', "start page")
    report.lacks(home.text, "Kumori", "start page: an organization of others")

    # The source of this organization last delivered six hours before seeding.
    received = server.last_delivery(6)
    accounts = server.get(accounts_path("sorano"))
    report.equal(accounts.status, 200, "account list")
    check_page_headers(report, accounts, "account list")
    for name in ("Aozora Logistics", "Hinode Foods", "Kita Robotics", "Minato Retail", "Shirakaba Clinic", "Yamabuki Trading"):
        report.contains(accounts.text, name, "account list")
    report.contains(accounts.text, f"Accounts you can see (6) The window is the 14 days up to {received}.", "account list: the window")
    report.lacks(accounts.text, "Data may be out of date", "account list: fresh data")
    report.contains(accounts.text, "Kita Robotics \u25b2 Signal raised 2 4", "account list: the raised signal")
    report.contains(accounts.text, "Minato Retail \u25cb No signal 3 3", "account list: many open tickets are no increase")
    report.contains(accounts.text, "Yamabuki Trading \u25cb No signal 3 1", "account list: a falling count")
    report.equal(accounts.text.count("Signal raised"), 1, "account list: one signal")
    report.contains(accounts.text, "2 support tickets are not linked to an account", "account list: unlinked tickets")
    report.contains(accounts.text, "Demonstration data. Every company and person shown here is fictional.", "account list: demonstration notice")
    report.lacks(home.text, "Demonstration data.", "start page: no notice outside an organization")
    report.lacks(accounts.text, "Tsubame", "account list: an account of another tenant")

    detail = server.get(account_path("sorano", demo.KITA))
    report.equal(detail.status, 200, "account page")
    check_page_headers(report, detail, "account page")
    report.contains(detail.text, f"Open high-priority tickets rose from 2 to 4 in the 14 days up to {received}.", "account page")
    report.contains(detail.text, f"Support data last received: {received}", "account page: the last delivery")
    report.lacks(detail.text, "Warning:", "account page: fresh data")
    quiet = server.get(account_path("sorano", demo.MINATO))
    report.contains(quiet.text, f"Open high-priority tickets: 3 at the start of the 14 days up to {received}, 3 at the end.", "account page: no increase")
    report.contains(quiet.text, "The conditions of the signal are not met.", "account page: no increase")
    for reference in ("SD-1041", "SD-1077", "SD-1102", "SD-1110", "SD-1118"):
        report.contains(detail.text, reference, "account page: evidence")
    report.lacks(detail.text, "SD-1109 How to add a user", "account page: a ticket of normal priority is no evidence")
    report.contains(detail.text, "Escalation call with the plant manager", "account page: timeline")
    report.contains(detail.text, "Rule support.unresolved_high_priority_increase", "account page: the rule is named")

    # Language: the address wins and is remembered; then the cookie; then the browser.
    japanese = server.get(accounts_path("sorano") + "?lang=ja")
    report.equal(japanese.headers.get("content-language"), "ja", "language by address")
    report.equal(
        japanese.headers.get("set-cookie"),
        "bevaring_locale=ja; Path=/; Max-Age=31536000; SameSite=Lax; HttpOnly",
        "language by address: remembered",
    )
    report.check(japanese.body.startswith('<!DOCTYPE html><html lang="ja">'), "language by address: document language")
    report.contains(japanese.text, "\u30b7\u30b0\u30ca\u30eb\u3042\u308a", "language by address: Japanese text")
    remembered = server.get(accounts_path("sorano"), {"Cookie": "bevaring_locale=ja"})
    report.equal(remembered.headers.get("content-language"), "ja", "language by cookie")
    report.check("set-cookie" not in remembered.headers, "language by cookie: nothing to remember")
    browser = server.get(accounts_path("sorano"), {"Accept-Language": "ja-JP,ja;q=0.9,en;q=0.5"})
    report.equal(browser.headers.get("content-language"), "ja", "language by browser")
    report.equal(accounts.headers.get("content-language"), "en", "language by default")

    # Tenant isolation: an organization of others is indistinguishable from none.
    other = server.get(accounts_path("kumori"))
    missing = server.get(accounts_path("kumoro"))
    report.equal(other.status, 404, "organization of others")
    check_page_headers(report, other, "organization of others")
    check_same_refusal(report, other, missing, ("kumori", "kumoro"), "organization of others against none")
    report.lacks(other.text, "Kumori", "organization of others")
    foreign = server.get(account_path("sorano", demo.TSUBAME))
    absent = server.get(account_path("sorano", MISSING_ACCOUNT))
    report.equal(foreign.status, 404, "account of another tenant")
    check_same_refusal(report, foreign, absent, (demo.TSUBAME, MISSING_ACCOUNT), "account of another tenant against none")
    report.lacks(foreign.text, "Tsubame", "account of another tenant")
    report.equal(server.get(account_path("kumori", demo.TSUBAME)).status, 404, "account in an organization of others")

    # Methods. A page is read: a form that is sent to it is refused.
    post = server.post(accounts_path("sorano"), b"")
    report.equal(post.status, 405, "POST")
    report.equal(post.headers.get("allow"), "GET, HEAD", "POST: Allow")
    check_page_headers(report, post, "POST")
    # And a request that is no form is refused before that.
    bare = server.request("POST", accounts_path("sorano"))
    report.equal(bare.status, 415, "POST without a form")
    check_page_headers(report, bare, "POST without a form")
    head = server.request("HEAD", accounts_path("sorano"))
    report.equal(head.status, 200, "HEAD")
    report.equal(head.body, "", "HEAD: no body")
    report.equal(head.headers.get("content-type"), "text/html; charset=utf-8", "HEAD: content type")

    # Development sign-in also needs a loopback host, even with a session:
    # a local server that is published under another name signs nobody in.
    # The token is sent in the cookie of this port and in the cookie of a
    # server without a port, so that only the host can be what refuses.
    every_cookie = {"Cookie": f"bevaring_session={server.token}; {server.cookie_name}={server.token}"}
    for host in ("bevaring.example", f"bevaring.example:{server.port}", "192.0.2.10", f"localhost.example:{server.port}"):
        outside = server.get(accounts_path("sorano"), {"Host": host, **every_cookie}, signed_in=False)
        report.equal(outside.status, 403, f"host {host}")
        report.contains(outside.text, "Sign-in required", f"host {host}")
        report.lacks(outside.text, "Sorano", f"host {host}")
        report.lacks(outside.text, "Mika", f"host {host}")
    for host in (f"localhost:{server.port}", f"[::1]:{server.port}", f"LOCALHOST:{server.port}"):
        report.equal(server.get("/", {"Host": host, **every_cookie}, signed_in=False).status, 200, f"host {host}")

    # Addresses that are no page.
    for path in ("/nothing", "/t/sorano", "/t/sorano/accounts/", "/t/sorano/accounts/1", "/T/sorano/accounts", "/favicon.ico", "/_headers", "/auth", f"{dev.SIGN_IN_PATH}/"):
        nothing = server.get(path)
        report.equal(nothing.status, 404, f"{path}")
        check_page_headers(report, nothing, path)
    nothing = server.get("/nothing?lang=ja")
    report.equal(nothing.status, 404, "/nothing in Japanese")
    report.equal(nothing.headers.get("content-language"), "ja", "/nothing in Japanese: language")

    # The local runtime can serve an explorer of the local database on the
    # same port. The project's tools switch it off: its addresses are no
    # page, and the Worker answers for them like for any other.
    for path in ("/cdn-cgi/explorer", "/cdn-cgi/local/explorer/api", "/cdn-cgi/local/explorer/api/d1/database"):
        explorer = server.get(path)
        report.equal(explorer.status, 404, f"{path}")
        check_page_headers(report, explorer, path)
        report.equal(server.get(path, signed_in=False).status, 403, f"{path}: not signed in")

    # Static files are served next to the pages, without running the Worker.
    sheet = server.get("/assets/app.css")
    report.equal(sheet.status, 200, "stylesheet")
    report.equal(sheet.headers.get("content-type"), "text/css; charset=utf-8", "stylesheet: content type")
    report.equal(sheet.headers.get("x-content-type-options"), "nosniff", "stylesheet: nosniff")
    report.equal(sheet.body, (ROOT / "public" / "assets" / "app.css").read_text(encoding="utf-8"), "stylesheet: content")
    icon = server.get("/assets/favicon.svg")
    report.equal(icon.status, 200, "icon")
    report.equal(icon.headers.get("content-type"), "image/svg+xml", "icon: content type")
    report.equal(server.get("/assets/nothing.css").status, 404, "a static file that does not exist")
    # Static files are the one thing that is served without sign-in: the
    # stylesheet and the icon hold nothing of a tenant.
    for path, kind in (("/assets/app.css", "text/css; charset=utf-8"), ("/assets/favicon.svg", "image/svg+xml")):
        public = server.get(path, signed_in=False)
        report.equal(public.status, 200, f"{path}: served without sign-in")
        report.equal(public.headers.get("content-type"), kind, f"{path}: content type")
        for name, value in STATIC_HEADERS.items():
            report.equal(public.headers.get(name), value, f"{path}: header {name}")
        # A static file is read, and nothing else.
        for method in ("POST", "DELETE", "PUT"):
            report.equal(server.request(method, path, signed_in=False).status, 405, f"{path}: {method}")
    # Nothing else of the directory of static files is served.
    for path in ("/_headers", "/assets/", "/assets/../_headers", "/assets/nothing.css"):
        report.equal(server.get(path, signed_in=False).status, 403, f"{path}: not signed in")

    # Every link of the pages leads somewhere.
    links = set()
    for page in (home, accounts, detail, japanese):
        links.update(re.findall(r'href="([^"#][^"]*)"', page.body))
    report.check(len(links) >= 12, f"links: only {len(links)} found")
    for link in sorted(links):
        report.equal(server.get(link.replace("&amp;", "&")).status, 200, f"link {link}")


def as_csm(server: Server, report: Report) -> None:
    home = server.get("/")
    report.contains(home.text, "Signed in as Kenji Mori", "start page")
    accounts = server.get(accounts_path("sorano"))
    report.equal(accounts.status, 200, "account list")
    for name in ("Aozora Logistics", "Kita Robotics", "Yamabuki Trading"):
        report.contains(accounts.text, name, "account list: an assigned account")
    for name in ("Hinode Foods", "Minato Retail", "Shirakaba Clinic"):
        report.lacks(accounts.text, name, "account list: an account of somebody else")
    report.contains(accounts.text, "Accounts you can see (3)", "account list: the count is of the scope")
    report.equal(server.get(account_path("sorano", demo.KITA)).status, 200, "an assigned account")
    hidden = server.get(account_path("sorano", demo.MINATO))
    absent = server.get(account_path("sorano", MISSING_ACCOUNT))
    report.equal(hidden.status, 404, "an account of somebody else")
    check_same_refusal(report, hidden, absent, (demo.MINATO, MISSING_ACCOUNT), "an account of somebody else against none")
    report.lacks(hidden.text, "Minato", "an account of somebody else")
    unowned = server.get(account_path("sorano", demo.HINODE))
    report.equal(unowned.status, 404, "an account without an owner")


def as_viewer(server: Server, report: Report) -> None:
    accounts = server.get(accounts_path("sorano"))
    report.equal(accounts.status, 200, "account list")
    report.contains(accounts.text, "Accounts you can see (6)", "account list")
    report.equal(server.get(account_path("sorano", demo.KITA)).status, 200, "account page")


def as_admin(server: Server, report: Report) -> None:
    home = server.get("/")
    report.equal(home.status, 200, "start page")
    report.contains(home.text, "Sorano Systems", "start page: the organization is shown")
    report.contains(home.text, "Organization administrator", "start page: the role is shown")
    report.lacks(home.body, 'href="/t/sorano/accounts"', "start page: no link to a page the role cannot open")
    for path in (accounts_path("sorano"), account_path("sorano", demo.KITA), account_path("sorano", MISSING_ACCOUNT)):
        refused = server.get(path)
        report.equal(refused.status, 403, path)
        check_page_headers(report, refused, path)
        report.contains(refused.text, "Access denied", path)
        report.contains(refused.text, "does not include this permission: view accounts", path)
        report.lacks(refused.text, "Kita", path)
    report.equal(server.get(accounts_path("kumori")).status, 404, "organization of others")


def as_other(server: Server, report: Report) -> None:
    home = server.get("/")
    report.contains(home.text, "Kumori Analytics", "start page")
    report.contains(home.text, "Hoshi Works", "start page")
    report.lacks(home.text, "Sorano", "start page: an organization of others")
    report.equal(server.get(accounts_path("sorano")).status, 404, "organization of others")
    report.equal(server.get(account_path("sorano", demo.KITA)).status, 404, "account in an organization of others")

    # Kumori: the last delivery was nine days ago. Results say so first.
    received = server.last_delivery(9 * 24)
    stale = server.get(accounts_path("kumori"))
    report.equal(stale.status, 200, "stale data: account list")
    report.contains(stale.text, "Tsubame Freight \u25b2 Signal raised ! Data may be out of date 0 4", "stale data: account list")
    report.contains(stale.text, f"The window is the 14 days up to {received}.", "stale data: the window ends at the last delivery")
    stale_detail = server.get(account_path("kumori", demo.TSUBAME))
    report.equal(stale_detail.status, 200, "stale data: account page")
    report.contains(stale_detail.text, "Data may be out of date", "stale data: account page")
    report.contains(stale_detail.text, f"Warning: support data was last received 9 days ago ({received}).", "stale data: the warning")
    report.contains(stale_detail.text, f"Open high-priority tickets rose from 0 to 4 in the 14 days up to {received}.", "stale data: the observation")
    report.contains(stale_detail.text, "KD-0311", "stale data: evidence is still shown")

    # Hoshi: the source never delivered. Missing data is not shown as zero.
    blank = server.get(accounts_path("hoshi"))
    report.equal(blank.status, 200, "no data: account list")
    report.contains(blank.text, "Ginga Labs", "no data: account list")
    report.equal(blank.text.count("Cannot be evaluated"), 2, "no data: both accounts")
    report.lacks(blank.text, "No signal", "no data: absence of data is not absence of a signal")
    report.lacks(blank.text, "The window is", "no data: there is no window to name")
    blank_detail = server.get(account_path("hoshi", demo.GINGA))
    report.equal(blank_detail.status, 200, "no data: account page")
    report.contains(blank_detail.text, "Cannot be evaluated", "no data: account page")


def as_manager_days_later(server: Server, report: Report) -> None:
    """Days after the last delivery, a result says what it said then, with a warning.

    No data arrived in between. A window that moved on with the clock would
    let a raised signal lapse, and could raise one, without any new data.
    """
    received = server.last_delivery(6)
    accounts = server.get(accounts_path("sorano"))
    report.equal(accounts.status, 200, "account list")
    report.contains(accounts.text, f"The window is the 14 days up to {received}.", "account list: the window ends at the last delivery")
    report.contains(accounts.text, "Kita Robotics \u25b2 Signal raised ! Data may be out of date 2 4", "account list: the raised signal is still raised")
    report.contains(accounts.text, "Minato Retail \u25cb No signal ! Data may be out of date 3 3", "account list: no signal appeared")
    report.contains(accounts.text, "Yamabuki Trading \u25cb No signal ! Data may be out of date 3 1", "account list: the falling count")
    report.equal(accounts.text.count("Signal raised"), 1, "account list: one signal")
    report.equal(accounts.text.count("Data may be out of date"), 6, "account list: every result carries the warning")

    detail = server.get(account_path("sorano", demo.KITA))
    report.equal(detail.status, 200, "account page")
    report.contains(detail.text, f"Warning: support data was last received {AGED_DAYS} days ago ({received}).", "account page: the warning")
    report.contains(detail.text, "This result shows the state at that time and may be out of date.", "account page: the warning")
    report.contains(detail.text, f"Open high-priority tickets rose from 2 to 4 in the 14 days up to {received}.", "account page: the observation")
    for reference in ("SD-1041", "SD-1077", "SD-1102", "SD-1110", "SD-1118"):
        report.contains(detail.text, reference, "account page: evidence")
    report.lacks(detail.text, " now.", "account page: a raised signal on old data says nothing about now")

    quiet = server.get(account_path("sorano", demo.MINATO))
    report.contains(quiet.text, "The conditions of the signal were not met when data was last received.", "account page: no signal on old data")
    report.contains(quiet.text, "This does not mean that the account is doing well now.", "account page: no signal on old data is no reassurance")


def as_inactive(server: Server, report: Report) -> None:
    # The key is right, and the user it stands for is not active: the link
    # says so and offers nothing, and a form with the key starts nothing.
    before = read_database(server.state)
    offered = server.get(server.sign_in_path, signed_in=False)
    report.equal(offered.status, 403, "the link: status")
    check_page_headers(report, offered, "the link")
    report.contains(offered.text, "The development user is not an active user in this database", "the link")
    report.equal(forms_of(offered.body), [], "the link: no form")
    report.check("set-cookie" not in offered.headers, "the link: no cookie")
    sent = server.post(dev.SIGN_IN_PATH, server.key_form)
    report.equal(sent.status, 403, "the form: status")
    report.contains(sent.text, "The development user is not an active user in this database", "the form")
    report.check("set-cookie" not in sent.headers, "the form: no cookie")
    report.check("location" not in sent.headers, "the form: no redirect")
    # Without a session they are nobody, as everybody is.
    for path in ("/", accounts_path("sorano"), "/nothing"):
        refused = server.get(path)
        report.equal(refused.status, 403, f"{path}: nobody")
        report.contains(refused.text, "Open the sign-in link", path)
        report.lacks(refused.text, "Sorano", path)
        report.lacks(refused.text, "Taro", path)
        report.lacks(refused.text, "not an active user", path)
    report.check(read_database(server.state) == before, "the database is what it was")


def as_nobody(server: Server, report: Report) -> None:
    """A Worker without development sign-in: nobody is signed in, whatever a request presents."""
    held = {"Cookie": f"{server.cookie_name}={'5' * 64}; bevaring_dev_key={server.key}"}
    refusals = []
    for path in ("/", accounts_path("sorano"), "/nothing", dev.SIGN_IN_PATH, server.sign_in_path):
        for headers in ({}, held):
            refused = server.get(path, headers, signed_in=False)
            what = f"{path.split('?')[0]}{' with a key' if headers else ''}"
            report.equal(refused.status, 403, what)
            check_page_headers(report, refused, what)
            report.contains(refused.text, "Sign-in required", what)
            report.contains(refused.text, "this environment has no sign-in method yet", what)
            report.lacks(refused.text, "Open the sign-in link", what)
            report.lacks(refused.text, "Sorano", what)
            report.check("set-cookie" not in refused.headers, f"{what}: no cookie")
            report.check("location" not in refused.headers, f"{what}: no redirect")
            refusals.append(refused.body)
    report.equal(len(set(refusals)), 1, "every address gets the same answer")
    posted = server.post(dev.SIGN_IN_PATH, server.key_form, signed_in=False)
    report.equal(posted.status, 403, "the form with a key")
    report.check("set-cookie" not in posted.headers, "the form with a key: no cookie")
    # The shell that started this server holds a user and a key. A Worker
    # gets its variables from the file of the run and from nowhere else.
    for held in (
        {"Cookie": f"{server.cookie_name}={SHELL_KEY}; bevaring_dev_key={SHELL_KEY}"},
        {},
    ):
        refused = server.get(f"{dev.SIGN_IN_PATH}?key={SHELL_KEY}" if not held else "/", held, signed_in=False)
        report.equal(refused.status, 403, "a key from the developer's shell signs nobody in")
        report.contains(refused.text, "this environment has no sign-in method yet", "a key from the developer's shell")
        report.check("set-cookie" not in refused.headers, "a key from the developer's shell: no cookie")


def as_misconfigured(server: Server, report: Report) -> None:
    """A Worker whose configuration cannot be used serves nothing, whatever is asked of it."""
    short_key = server.variables[dev.DEVELOPMENT_KEY_VARIABLE]
    held = {"Cookie": f"{server.cookie_name}={short_key}"}
    answers = [
        ("GET /", server.get("/", signed_in=False)),
        ("GET / with the key", server.get("/", held, signed_in=False)),
        ("the sign-in link", server.get(f"{dev.SIGN_IN_PATH}?key={short_key}", signed_in=False)),
        ("POST /", server.post("/", b"", signed_in=False)),
        ("HEAD /", server.request("HEAD", "/", signed_in=False)),
        # Also a request that cannot be read: it is no bad request here.
        (
            "a header that cannot be read",
            server.raw(b"GET / HTTP/1.1\r\nHost: %s\r\nX-Probe: a\x01b\r\nConnection: close\r\n\r\n" % server.host.encode()),
        ),
    ]
    for what, answer in answers:
        report.equal(answer.status, 500, what)
        for name, value in SECURITY_HEADERS.items():
            report.equal(answer.headers.get(name), value, f"{what}: header {name}")
        # Without a usable configuration the environment is unknown, and
        # the response is as strict as a hosted one.
        report.equal(answer.headers.get("strict-transport-security"), "max-age=31536000", f"{what}: as strict as hosted")
        report.check("set-cookie" not in answer.headers, f"{what}: no cookie")
        if what == "HEAD /":
            report.equal(answer.body, "", f"{what}: no body")
            continue
        report.contains(answer.text, "Something went wrong", what)
        report.contains(answer.text, "Reference: ", what)
        # The page says nothing of the reason.
        for word in ("BEVARING", "variable", short_key):
            report.lacks(answer.body, word, f"{what}: the page does not say why")
    japanese = server.get("/?lang=ja", signed_in=False)
    report.equal(japanese.status, 500, "GET / in Japanese")
    report.equal(japanese.headers.get("content-language"), "ja", "GET / in Japanese: language")
    server.seen["requests"] = str(len(answers) + 1)


def misconfigured_records(server: Server, report: Report) -> None:
    """Every request of a Worker whose configuration cannot be used is recorded with the reason."""
    short_key = server.variables[dev.DEVELOPMENT_KEY_VARIABLE]
    records = server.log_records()
    # Two more than were asked here: the server asks itself once when it
    # starts, and this check asks it for one last page before it stops it.
    report.equal(len(records), int(server.seen.get("requests") or 0) + 2, "log: one record per request")
    for record in records:
        report.equal(record.get("outcome"), "misconfigured", "log: outcome")
        report.equal(record.get("status"), 500, "log: status")
        report.equal(record.get("route"), "unmatched", "log: route")
        # The reason names the variable and never its value.
        report.contains(record.get("detail", ""), dev.DEVELOPMENT_KEY_VARIABLE, "log: the reason names the variable")
        report.lacks(json.dumps(record), short_key, "log: the reason does not hold the value")


def as_without_schema(server: Server, report: Report) -> None:
    """A database that cannot answer: the person gets a reference, and the log the reason."""
    # A well-formed cookie, so that the database is asked whose it is.
    held = {"Cookie": f"{server.cookie_name}={'5' * 64}"}
    failed = server.get("/", held)
    report.equal(failed.status, 503, "start page")
    check_page_headers(report, failed, "start page")
    report.contains(failed.text, "Temporarily unavailable", "start page")
    shown = re.search(r"Reference: ([0-9a-f-]{36})", failed.text)
    report.check(shown is not None, "start page: a reference is shown")
    server.seen["reference"] = shown.group(1) if shown else None
    server.seen["page"] = failed.text
    # A person without a session is refused before the database is asked.
    report.equal(server.get("/").status, 403, "not signed in")
    # Neither the page of the link nor its form can be answered.
    for what, answer in (("the link", server.get(server.sign_in_path)), ("the form", server.post(dev.SIGN_IN_PATH, server.key_form))):
        report.equal(answer.status, 503, what)
        report.contains(answer.text, "Temporarily unavailable", what)
        report.contains(answer.text, "Reference: ", what)
        report.check("set-cookie" not in answer.headers, f"{what}: no cookie")


def failure_record(server: Server, report: Report) -> None:
    """The record of a failed request carries the reference of its page, and the reason."""
    records = [record for record in server.log_records() if record.get("status") == 503]
    # The page, the link, and the form: whether its change took place is
    # not known.
    report.equal(
        [(record.get("method"), record.get("route"), record.get("outcome")) for record in records],
        [
            # The page fails while it is asked who is asking, before any
            # route is known.
            ("GET", "unmatched", "unavailable"),
            ("GET", dev.SIGN_IN_PATH, "unavailable"),
            ("POST", dev.SIGN_IN_PATH, "unconfirmed"),
        ],
        "log: the records of the failures",
    )
    if records:
        report.equal(records[0].get("reference"), server.seen.get("reference"), "log: the reference of the page")
    for record in records:
        detail = record.get("detail", "")
        report.check(len(detail) > 0, "log: the reason is recorded")
        # The page shows nothing of the reason.
        for word in [part for part in re.split(r"[^A-Za-z_]+", detail) if len(part) > 5]:
            report.lacks(server.seen.get("page") or "", word, f"start page: the reason ({word}) is not shown")


def read_every_page(server: Server) -> int:
    """Reads every page the browser of this user can reach from the start page, and counts them."""
    waiting, read = ["/"], set()
    while waiting:
        path = waiting.pop()
        if path in read:
            continue
        read.add(path)
        page = server.get(path)
        for link in re.findall(r'<a\b[^>]*\bhref="(/[^"]*)"', page.body):
            waiting.append(link.replace("&amp;", "&"))
    return len(read)


def check_reading_changes_nothing(server: Server, report: Report) -> None:
    before = read_database(server.state)
    read = read_every_page(server)
    report.check(read >= 3, f"reading: every page the user can reach was read, {read} addresses")
    after = read_database(server.state)
    report.check(after == before, "reading: the database is what it was before every page was read")
    for token in server.tokens:
        report.check(not holds(after, token), "reading: no column of any table holds a session token")


def main_region(page: Response) -> str:
    found = re.search(r"<main\b[^>]*>(.*)</main>", page.body, re.DOTALL)
    return text_of(found.group(1)) if found else ""


def check_offer(server: Server, report: Report) -> None:
    """The page of the sign-in link: what it says, what its form holds, and that opening it changes nothing."""
    before = read_database(server.state)
    link = server.sign_in_path
    in_japanese = f"{dev.SIGN_IN_PATH}?key={server.key}&lang=ja"
    for path, language, main in (
        (link, "en", "Sign in to this demonstration You will be signed in as Mika Sato. Sign in"),
        (in_japanese, "ja", "このデモ環境にサインイン Mika Sato としてサインインします。 サインイン"),
    ):
        what = f"the offer in {language}"
        page = server.get(path)
        report.equal(page.status, 200, f"{what}: status")
        check_page_headers(report, page, what)
        report.equal(page.headers.get("content-language"), language, f"{what}: language")
        report.equal(main_region(page), main, f"{what}: its main region")
        report.equal(
            forms_of(page.body),
            [
                (
                    {"method": "post", "action": dev.SIGN_IN_PATH},
                    [("input", {"type": "hidden", "name": "key", "value": server.key}), ("button", {"type": "submit"})],
                )
            ],
            f"{what}: its one form",
        )
        languages = [link.replace("&amp;", "&") for link in re.findall(r'href="(/auth/development[^"]*)"', page.body)]
        report.equal(languages, [f"{dev.SIGN_IN_PATH}?key={server.key}&lang=en", in_japanese], f"{what}: the language links keep the key")
        report.lacks(page.headers.get("set-cookie", ""), "bevaring_session", f"{what}: no cookie of a session")
    report.check(read_database(server.state) == before, "the offer: the database is what it was")


def as_signing_in(server: Server, report: Report) -> None:
    """Signing in: what it leaves in the database, and what ends a session without signing out."""
    check_offer(server, report)
    user = demo.MIKA

    # The form of the page signs in: one session more, and one event.
    before = read_database(server.state)
    asked_from = time.time_ns() // 1_000_000
    server.sign_in(report)
    asked_to = time.time_ns() // 1_000_000
    first = server.cookie
    first_token = server.token
    report.lacks(first or "", server.key, "the cookie holds no key")
    report.contains(server.get("/").text, "Signed in as Mika Sato", "the start page names the person")
    after = read_database(server.state)
    sessions = new_rows(before, after, "session")
    report.equal(len(sessions), 1, "one session more")
    session = sessions[0] if sessions else {}
    report.equal(session.get("user_id"), user, "the session: its user")
    report.equal(session.get("sign_in_method"), "development", "the session: its method")
    report.equal((session.get("expires_at") or 0) - (session.get("started_at") or 0), SESSION_LIFETIME_MS, "the session: twelve hours from its start")
    report.check(
        asked_from - CLOCK_MARGIN_MS <= (session.get("started_at") or 0) <= asked_to + CLOCK_MARGIN_MS,
        "the session: it started when it was asked for",
    )
    report.equal((session.get("ended_at"), session.get("end_reason")), (None, None), "the session: not ended")
    report.equal(session.get("token_digest"), token_digest(server.key, first_token), "the session: the digest of the token, computed here")
    events = new_rows(before, after, "directory_audit_event")
    report.equal(len(events), 1, "one event more")
    event = events[0] if events else {}
    report.equal(
        (event.get("event_type"), event.get("actor_user_id"), event.get("target_id"), event.get("detail")),
        ("session.started", user, session.get("session_id"), '{"method":"development"}'),
        "the event: its type, actor, target and detail",
    )
    # The references of the events are compared with the records of the
    # requests once the server has stopped and its log is complete.
    references = [[event.get("request_reference")]]

    # Signing in again with the cookie replaces the session.
    before = after
    server.sign_in(report)
    second = server.cookie
    after = read_database(server.state)
    ended = [row for row in new_rows(before, after, "session") if row["session_id"] == session.get("session_id")]
    report.equal([row["end_reason"] for row in ended], ["replaced"], "signing in again: the first session is ended as replaced")
    living = [row for row in new_rows(before, after, "session") if row["session_id"] != session.get("session_id")]
    report.equal([row["ended_at"] for row in living], [None], "signing in again: one session more lives")
    events = new_rows(before, after, "directory_audit_event")
    report.equal(
        sorted((row["event_type"], row["target_id"], row["detail"]) for row in events),
        sorted(
            [
                ("session.ended", session.get("session_id"), '{"reason":"replaced"}'),
                ("session.started", living[0]["session_id"] if living else None, '{"method":"development"}'),
            ]
        ),
        "signing in again: two events more",
    )
    references.append(sorted(row["request_reference"] for row in events))
    server.seen["references"] = json.dumps(references)
    report.equal(server.get("/", {"Cookie": first or ""}, signed_in=False).status, 403, "the first cookie opens nothing")
    report.equal(server.get("/", {"Cookie": second or ""}, signed_in=False).status, 200, "the second cookie opens the pages")

    # A session that has expired opens nothing: its start and its expiry are
    # moved into the past, together, while another session stays.
    server.cookie = None
    server.sign_in(report)
    other = server.cookie
    report.equal(server.get("/", {"Cookie": second or ""}, signed_in=False).status, 200, "two browsers are signed in")
    moved = change_database(
        server.state,
        "UPDATE session SET started_at = started_at - ?1, expires_at = expires_at - ?1 WHERE token_digest = ?2",
        (SESSION_LIFETIME_MS + 3_600_000, token_digest(server.key, (second or "").partition("=")[2])),
    )
    report.equal(moved, 1, "one session is moved into the past")
    report.equal(server.get("/", {"Cookie": second or ""}, signed_in=False).status, 403, "the expired session opens nothing")
    report.equal(server.get("/", {"Cookie": other or ""}, signed_in=False).status, 200, "the session that was not moved still opens the pages")

    # The cookie of one port is not read at another port.
    for name in (f"bevaring_session_{server.port + 1}", "bevaring_session"):
        answer = server.get("/", {"Cookie": f"{name}={server.token}"}, signed_in=False)
        report.equal(answer.status, 403, f"a living token under the name {name.rstrip('0123456789')}")

    # The token is in the cookie and nowhere else.
    database = read_database(server.state)
    report.equal(len(server.tokens), 3, "three tokens were set")
    for token in server.tokens:
        report.check(not holds(database, token), "no column of any table holds a session token")
    # And what the search would find, it finds.
    digest = token_digest(server.key, server.token)
    report.check(holds(database, digest), "the search of the columns finds a value that is there")


def signing_in_records(server: Server, report: Report) -> None:
    """The reference of each event of a sign-in is that of the record of its request."""
    signed_in = [record.get("reference") for record in server.log_records() if record.get("outcome") == "signed_in"]
    expected = json.loads(server.seen.get("references") or "[]")
    report.equal(len(signed_in), 3, "log: three sign-ins are recorded")
    report.equal(
        expected,
        [[reference] * len(events) for reference, events in zip(signed_in, expected)],
        "log: each event names the request of its sign-in",
    )
    report.equal(len(expected), 2, "log: the events of two sign-ins were read")


def as_refused(server: Server, report: Report) -> None:
    """Every refusal of a request, each with its record, and none changes the database."""
    server.sign_in(report)
    # What each request from here on leaves as its record.
    expected: list[tuple[str, int, str, str]] = []
    before = read_database(server.state)

    def answered(what: str, answer: Response | None, method: str, status: int, outcome: str, route: str, allow: str | None = None) -> None:
        expected.append((method, status, outcome, route))
        if answer is None:
            report.check(False, f"{what}: no answer")
            return
        report.equal(answer.status, status, what)
        check_page_headers(report, answer, what)
        report.equal(answer.headers.get("allow"), allow, f"{what}: Allow")
        report.check("set-cookie" not in answer.headers and "location" not in answer.headers, f"{what}: no cookie and no way on")
        report.check(read_database(server.state) == before, f"{what}: the database is what it was")

    sign_in, nothing = dev.SIGN_IN_PATH, "unmatched"
    # A method that is none of the three.
    for method in ("PUT", "DELETE", "PATCH", "OPTIONS"):
        answered(method, server.request(method, "/"), "OTHER", 405, "method_not_allowed", nothing, "GET, HEAD, POST")

    # A request that a browser says comes from another origin.
    form = ("Content-Type", FORM_CONTENT)
    for what, values in (
        ("same-site", ["same-site"]),
        ("cross-site", ["cross-site"]),
        ("none", ["none"]),
        ("an empty value", [""]),
        ("the field twice", ["same-origin", "same-origin"]),
    ):
        fields = [form, *(("Sec-Fetch-Site", value) for value in values)]
        answered(f"Sec-Fetch-Site: {what}", server.post_with_fields(sign_in, fields, server.key_form), "POST", 403, "cross_site", nothing)

    # A body that is not named as a form.
    for kind in ("text/plain", "multipart/form-data; boundary=x", "application/json", None):
        answer = server.post(sign_in, server.key_form, {"Content-Type": kind})
        answered(f"a body of the kind {kind}", answer, "POST", 415, "unsupported_media_type", nothing)

    # A body over the limit: by the stated length, and by the count.
    over = filled(server.key, BODY_LIMIT + 1)
    wrong = "x" * len(server.key)
    answered("a stated length over the limit", server.post(sign_in, over), "POST", 413, "too_large", nothing)
    answered("chunks over the limit", server.post_in_chunks(sign_in, over), "POST", 413, "too_large", nothing)
    answered("a body over the limit that is not ended", server.post_in_chunks(sign_in, over, ended=False), "POST", 413, "too_large", nothing)
    # A form of exactly the limit is read, whether its length is stated or
    # it comes in chunks.
    for key, status, outcome, route in ((wrong, 403, "unauthenticated", nothing), (server.key, 400, "bad_request", sign_in)):
        which = "the key" if key == server.key else "a wrong key"
        stated = server.post(sign_in, filled(key, BODY_LIMIT), signed_in=False)
        answered(f"a form of the limit with its length, with {which}", stated, "POST", status, outcome, route)
        chunked = server.post_in_chunks(sign_in, filled(key, BODY_LIMIT))
        answered(f"a form of the limit in chunks, with {which}", chunked, "POST", status, outcome, route)
    for key in (wrong, server.key):
        answered("one byte more", server.post(sign_in, filled(key, BODY_LIMIT + 1), signed_in=False), "POST", 413, "too_large", nothing)

    # A body that is no form, one for each rule. A reader that repaired what
    # it cannot read would answer each of them as nobody, with 403.
    for body in (b"a", b"a=b=c", b"a=1&&b=2", b"=1", b"a=%4", b"a=%ff", b"a=1&a=2"):
        answered(f"no form: {body!r}", server.post(sign_in, body, signed_in=False), "POST", 400, "bad_request", nothing)

    # The form of sign-in, as nobody.
    for what, path, body in (
        ("without the key", sign_in, b"x=1"),
        ("with a wrong key", sign_in, urlencode({"key": wrong}).encode()),
        ("with the key in the address only", f"{sign_in}?key={server.key}", b""),
    ):
        answered(f"the form {what}", server.post(path, body, signed_in=False), "POST", 403, "unauthenticated", nothing)
    second_field = server.key_form + b"&x=1"
    answered("the key and a second field", server.post(sign_in, second_field, signed_in=False), "POST", 400, "bad_request", sign_in)

    # A form sent to a page, to no page, and to the address of sign-in
    # without the key.
    for path, status, outcome, route, allow in (
        (accounts_path("sorano"), 405, "method_not_allowed", "/t/{tenant}/accounts", "GET, HEAD"),
        ("/nothing", 404, "not_found", nothing, None),
        (sign_in, 404, "not_found", nothing, None),
    ):
        answered(f"a form to {path}, signed in", server.post(path, b""), "POST", status, outcome, route, allow)
        answered(f"a form to {path}, as nobody", server.post(path, b"", signed_in=False), "POST", 403, "unauthenticated", nothing)

    # From the same origin, and from a client that says nothing of origins,
    # the form signs in. Each replaces the session of the cookie.
    for what, site in (("same-origin", "same-origin"), ("without the field", None)):
        answer = server.post(sign_in, server.key_form, {"Sec-Fetch-Site": site})
        expected.append(("POST", 303, "signed_in", sign_in))
        report.equal(answer.status, 303, f"Sec-Fetch-Site {what}: signs in")
        server.cookie = answer.headers.get("set-cookie", "").split(";")[0] or server.cookie
        report.equal(server.get("/").status, 200, f"Sec-Fetch-Site {what}: the cookie opens the pages")
        expected.append(("GET", 200, "ok", "/"))
    server.seen["expected"] = json.dumps(expected)


def refusal_records(server: Server, report: Report) -> None:
    """Each request left one record, in its order, with its status, label and route."""
    expected = [tuple(entry) for entry in json.loads(server.seen.get("expected") or "[]")]
    records = server.log_records()
    # Before them: the server asking itself, the page of the link and the
    # sign-in. After them: the last request.
    recorded = [(record.get("method"), record.get("status"), record.get("outcome"), record.get("route")) for record in records[3:-1]]
    report.check(len(expected) > 40, f"log: {len(expected)} requests are expected")
    report.equal(len(recorded), len(expected), "log: one record for each request")
    for at, (one, other) in enumerate(zip(recorded, expected)):
        report.equal(one, other, f"log: record {at} of the refusals")


def check_sessions_end(report: Report, seeded_ms: int) -> None:
    """What ends a session without signing out: loading the data again, and the next run."""
    report.context = "reloading the data"
    with Server("reload", "manager", STATE, seeded_ms) as server:
        server.sign_in(report)
        report.equal(server.get("/").status, 200, "signed in")
        dev.seed(STATE, seeded_ms)
        report.equal(server.get("/").status, 403, "after the data is loaded again, the cookie opens nothing")
        server.cookie = None
        server.sign_in(report)
        report.equal(server.get("/").status, 200, "signing in again works")
        token, key = server.token, server.key
    check_records(server, report)

    report.context = "the next run"
    with Server("next-run", "manager", STATE, seeded_ms) as server:
        kept = [row for row in read_database(STATE)["session"] if row["token_digest"] == token_digest(key, token)]
        report.equal([row["ended_at"] for row in kept], [None], "the session of the run before is kept, and has not ended")
        server.cookie = f"{server.cookie_name}={token}"
        report.equal(server.get("/").status, 403, "the cookie of one run opens nothing in the next")
        server.cookie = None
        server.sign_in(report)
        report.equal(server.get("/").status, 200, "signing in works in the next run")
    check_records(server, report)


def check_failing_change(report: Report, seeded_ms: int) -> None:
    """A batch that fails at the insert of the session leaves nothing behind.

    The event of the sign-in is inserted before it, and is not kept.
    """
    report.context = "a change that fails"
    dev.migrate(STATE_REFUSING)
    dev.seed(STATE_REFUSING, seeded_ms)
    change_database(
        STATE_REFUSING,
        "CREATE TRIGGER e2e_refuses_sessions BEFORE INSERT ON session BEGIN SELECT RAISE(ABORT, 'the gate refuses every session'); END",
    )
    with Server("refusing", "manager", STATE_REFUSING, seeded_ms) as server:
        before = read_database(STATE_REFUSING)
        report.equal(server.get(server.sign_in_path).status, 200, "the page of the link")
        answer = server.post(dev.SIGN_IN_PATH, server.key_form)
        report.equal(answer.status, 503, "the form: status")
        check_page_headers(report, answer, "the form")
        report.contains(answer.text, "Temporarily unavailable", "the form")
        report.contains(answer.text, "Reference: ", "the form")
        report.check("set-cookie" not in answer.headers and "location" not in answer.headers, "the form: no cookie and no way on")
        after = read_database(STATE_REFUSING)
        report.equal(after["directory_audit_event"], [], "the audit record is empty: the event of the batch is not there")
        report.check(after == before, "the database is what it was")
    check_records(server, report, with_reason=True)
    failed = [record for record in server.log_records() if record.get("status") == 503]
    report.equal([(record.get("outcome"), record.get("route")) for record in failed], [("unconfirmed", dev.SIGN_IN_PATH)], "log: the record of the failure")
    for record in failed:
        # The reason is the one the database gave: the trigger was reached.
        report.contains(record.get("detail", ""), "the gate refuses every session", "log: the reason")
        report.contains(record.get("detail", ""), "session_start", "log: the change is named")


def check_records(server: Server, report: Report, *, with_reason: bool = False) -> None:
    """The Worker writes one structured record per request, without content.

    `with_reason`: the records of this server say why a request failed.
    """
    # Every page of the Worker carries the notice of the environment, in
    # the language it declares. A run that read none proves nothing.
    report.check(server.read_for_notice > 0, "notice: at least one page was read for it")
    report.equal(server.without_notice, [], "notice: every page of the Worker carries it, in its language")
    report.check(
        server.log_complete is True,
        f"log: the record and the line of the last request were written within {LOG_TIMEOUT_S:.0f} s of its answer",
    )
    # Two would mean that the server was asked something else in the second
    # half of the pause or after it, and then the wait may have ended on the
    # wrong one. One does not prove that it ended on the right one: that
    # rests on nothing but this check asking the server.
    report.equal(len(server.records_of_the_last_request()), 1, "log: the records that are younger than half a pause before the last request")
    records = server.log_records()
    # Every page of the Worker that this check received left a record, and
    # so did the page the server asked itself for when it started. Requests
    # that were sent as bytes, without waiting for a page, left more.
    report.check(len(records) >= server.pages + 1, f"log: {len(records)} records for {server.pages} pages and the start")
    if records:
        first = records[0]
        report.equal((first.get("method"), first.get("route")), ("GET", "unmatched"), "log: the first record is the server asking itself")
        report.check(first.get("status") in (403, 500), f"log: the server asked as nobody, status {first.get('status')}")
    private = ["sorano", "kumori", "Sorano", "Mika", "Kita", demo.KITA, demo.MIKA, "lang=", "localhost", dev.LOOPBACK, server.key, *server.tokens]
    fields = ["event", "reference", "method", "route", "status", "outcome", "duration_ms"]
    for record in records:
        expected = [*fields, "detail"] if with_reason and "detail" in record else fields
        report.equal(sorted(record), sorted(expected), "log: fields")
        report.check(
            record.get("route") in ("/", "/t/{tenant}/accounts", "/t/{tenant}/accounts/{account}", dev.SIGN_IN_PATH, "unmatched"),
            f"log: route {record.get('route')!r} is a pattern",
        )
        report.check(record.get("method") in ("GET", "HEAD", "POST", "OTHER"), f"log: method {record.get('method')!r} is one of four")
        line = json.dumps(record, ensure_ascii=False)
        for value in private:
            report.lacks(line, value, "log: a record holds no content of the request")
    # Nothing the server wrote holds the key: not the Worker's records, and
    # not the runtime's own lines about the variables and the requests. Nor
    # does it hold a session token.
    output = server.log_path.read_text(encoding="utf-8")
    for value in {server.key, SHELL_KEY, *server.variables.values()}:
        report.lacks(output, value, "log: no variable of the Worker is written anywhere")
    for token in server.tokens:
        report.lacks(output, token, "log: no session token is written anywhere")
    # The runtime's tool writes a line of its own for a request: the
    # method, the path and the status. A path holds the short name of an
    # organization and the identifier of an account. It holds no query,
    # and the line holds nothing a page showed.
    for value in ("?", "key=", "lang=", "Sorano", "Kumori", "Kita", "Mika", "Dashboard"):
        for line in output.splitlines():
            if "[wrangler:info]" in line and any(f" {method} /" in line for method in ("GET", "HEAD", "POST", "DELETE", "PUT", "PATCH")):
                report.lacks(line, value, "log: a line of the runtime about a request holds its path and no more")
    # What the shell asked for would show here: a debugger in the server's
    # own process, what Node.js and the runtime's tool do step by step, and
    # variables of the Worker taken from the environment.
    for sign in ("Debugger listening", "Updating config", "NET ", "process.env"):
        report.lacks(output, sign, "log: nothing that the developer's shell asked for is printed")
    report.equal(gone(server.mark), [], "no process of the server is left")


def check_outcomes(server: Server, report: Report) -> None:
    """The scenario of the manager meets every ordinary outcome, and each is recorded."""
    outcomes = {record.get("outcome") for record in server.log_records()}
    for outcome in ("ok", "not_found", "method_not_allowed", "unauthenticated", "signed_in", "unsupported_media_type", "bad_request"):
        report.check(outcome in outcomes, f"log: outcome {outcome} was recorded")


# How the tool is stopped once it has printed the link: Ctrl+C, an
# impatient Ctrl+C again and again, a request to end, the end of the
# terminal, and an end by force that leaves the tool no chance to stop
# anything.
TOOL_STOPS = {
    "interrupted": signal.SIGINT,
    "interrupted again and again": signal.SIGINT,
    "ended": signal.SIGTERM,
    "hung up": signal.SIGHUP,
    "killed": signal.SIGKILL,
}
# How it is stopped while the server still starts.
TOOL_EARLY_STOPS = {
    "ended while the server starts": signal.SIGTERM,
    "killed while the server starts": signal.SIGKILL,
}

# What `check_tool` runs in a process of its own: the function behind
# `tools/dev.py serve`, on a database and in a directory of this check.
# With a fourth argument the tool does not see that the port is taken: so
# it is when another program takes the port just after the tool looked.
TOOL_CHILD = """
import sys
from pathlib import Path
sys.path.insert(0, "tools")
import dev
dev.SIGN_IN_DIRECTORY = Path(sys.argv[3])
if len(sys.argv) > 4:
    dev.port_is_free = lambda port: True
sys.exit(dev.serve("viewer", int(sys.argv[1]), Path(sys.argv[2])))
"""


class Tool:
    """A run of `tools/dev.py serve`, started from the shell of `FOREIGN_SHELL`."""

    def __init__(self, port: int, directory: Path, *, blind: bool = False) -> None:
        self.port = port
        self.mark = f"tool-{port}-{time.monotonic_ns()}"
        self.printed = b""
        arguments = [str(port), str(STATE), str(directory)] + (["blind"] if blind else [])
        with foreign_shell(self.mark):
            self.process = subprocess.Popen(
                [sys.executable, "-B", "-c", TOOL_CHILD, *arguments],
                cwd=ROOT,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                start_new_session=True,
            )

    def read(self, timeout: float, until: Callable[[bytes], bool] | None = None) -> bool:
        """Reads what the tool and its server print. True: `until` holds, or, without it, they printed all they had."""
        assert self.process.stdout is not None
        descriptor = self.process.stdout.fileno()
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            readable, _, _ = select.select([descriptor], [], [], 0.2)
            if not readable:
                continue
            chunk = os.read(descriptor, 65536)
            if not chunk:
                # Nobody holds the other end any more: the tool and
                # everything it started have ended.
                return until is None
            self.printed += chunk
            if until is not None and until(self.printed):
                return True
        return False

    def link(self, timeout: float) -> str | None:
        """The sign-in link, once the tool has printed its line."""
        pattern = re.compile(rb"(http://\S+%s\S+)\s" % re.escape(dev.SIGN_IN_PATH.encode()))
        if not self.read(timeout, lambda printed: pattern.search(printed) is not None):
            return None
        found = pattern.search(self.printed)
        return found.group(1).decode("ascii") if found else None

    @property
    def text(self) -> str:
        return self.printed.decode("utf-8", "replace")

    def ended(self, timeout: float) -> int | None:
        """The exit status of the tool. None: it has not ended."""
        try:
            return self.process.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            return None

    def clear(self) -> None:
        """Whatever happened, nothing of this run stays behind."""
        for process in marked(self.mark):
            with contextlib.suppress(ProcessLookupError, PermissionError):
                os.kill(process, signal.SIGKILL)
        with contextlib.suppress(subprocess.TimeoutExpired):
            self.process.wait(timeout=10)
        if self.process.stdout is not None:
            self.process.stdout.close()


def alive(processes: set[int]) -> set[int]:
    """Which of these processes still exist."""
    return {process for process in processes if Path(f"/proc/{process}").exists()}


def files_with(directory: Path, secret: str) -> list[str]:
    """The files of a directory that hold a secret."""
    found = []
    for entry in sorted(directory.rglob("*")) if directory.exists() else []:
        with contextlib.suppress(OSError):
            if entry.is_file() and secret.encode() in entry.read_bytes():
                found.append(entry.name)
    return found


def check_stopped(tool: Tool, report: Report) -> None:
    """After a stop: no process, no listener, and everything printed is read."""
    report.equal(gone(tool.mark), [], "no process is left")
    report.check(not listening(tool.port), f"nothing listens on the port, {PORT_TIMEOUT_S:.0f} s after the last process was gone at the latest")
    report.check(tool.read(10), "everything the tool and the server printed was read")


def check_variables_file(report: Report) -> None:
    """The file that hands the key to the runtime: private, of one run alone, and gone afterwards."""
    report.context = "variables file"
    directory = WORK / "variables"
    directory.mkdir(parents=True, exist_ok=True)
    # What a tool left behind long ago when it was ended by force, and
    # what a tool is using right now.
    old, fresh = directory / "sign-in-1.old.vars", directory / "sign-in-1.fresh.vars"
    for left in (old, fresh):
        left.write_text("A=b\n", encoding="utf-8")
    long_ago = time.time() - dev.VARIABLES_LEFT_BEHIND_S - 60
    os.utime(old, (long_ago, long_ago))
    with dev.private_variables({"A": "b", "C": "d"}, 1, directory) as first:
        with dev.private_variables({"A": "e"}, 1, directory) as second:
            report.check(first != second, "two runs on one port do not share a file")
            report.equal(second.read_text(encoding="utf-8"), "A=e\n", "the file of the second run")
        report.equal(first.read_text(encoding="utf-8"), "A=b\nC=d\n", "the file of the first run is its own")
        report.equal(stat.S_IMODE(first.stat().st_mode), 0o600, "only its owner can read the file")
        report.check(not second.exists(), "the file of the second run is removed")
        report.check(not old.exists(), "a file that was left behind long ago is removed")
        report.check(fresh.exists(), "a file that another run may be using is left alone")
    report.check(not first.exists(), "the file of the first run is removed")
    report.equal(sorted(entry.name for entry in directory.iterdir()), [fresh.name], "nothing else is in the directory")
    fresh.unlink()


def check_tool(report: Report) -> None:
    """`tools/dev.py serve` itself: what it prints, what it leaves behind, and how it ends."""
    directory = WORK / "tool"
    for how, stop in TOOL_STOPS.items():
        report.context = f"tool, {how}"
        port = free_port()
        tool = Tool(port, directory)
        try:
            link = tool.link(READY_TIMEOUT_S)
            report.check(link is not None, f"the tool prints a sign-in link; it printed: {tool.text[-400:]!r}")
            if link is None:
                continue
            origin = f"http://{dev.LOOPBACK}:{port}"
            report.check(link.startswith(f"{origin}{dev.SIGN_IN_PATH}?key="), "the link names the address the server listens on")
            key = link.rsplit("=", 1)[1]

            family = process_family(tool.process.pid)
            server = family - {tool.process.pid}
            report.check(len(server) >= 3, f"the server and the runtime are running: {len(server)} processes")
            check_listeners(tool.process.pid, port, report, "the tool's server")
            check_environments(server, report, "the tool's server", [key])
            report.equal(watches_of(server), 0, "the tool's server watches no file")
            # A value on a command line can be read by every user of the machine.
            read = 0
            for process in sorted(family):
                with contextlib.suppress(OSError):
                    arguments = Path(f"/proc/{process}/cmdline").read_bytes().decode("utf-8", "replace")
                    read += 1
                    report.lacks(arguments, key, "the key is in no argument of a process")
            report.equal(read, len(family), "the arguments of every process were read")
            # The server has read the file with the key, and the file is gone.
            report.equal(files_with(directory, key), [], "no file holds the key while the server runs")
            report.equal(sorted(entry.name for entry in directory.iterdir()), [], "the directory of the key is empty while the server runs")
            # The link offers to sign a browser in, and its form does.
            connection = http.client.HTTPConnection(dev.LOOPBACK, port, timeout=30)
            try:
                connection.request("GET", link.removeprefix(origin), headers={"Host": f"{dev.LOOPBACK}:{port}"})
                offered = read_response(connection.getresponse())
                report.equal(offered.status, 200, "the link is accepted")
                forms = forms_of(offered.body)
                report.equal(len(forms), 1, "the page of the link holds one form")
                headers = {"Host": f"{dev.LOOPBACK}:{port}", "Content-Type": FORM_CONTENT, "Sec-Fetch-Site": "same-origin"}
                connection.request("POST", dev.SIGN_IN_PATH, body=sent_by(forms[0]) if forms else b"", headers=headers)
                answer = read_response(connection.getresponse())
                report.equal(answer.status, 303, "the form of the link signs in")
            finally:
                connection.close()
            tokens = TOKEN_COOKIE.findall(answer.headers.get("set-cookie", ""))
            report.equal(len(tokens), 1, "the form sets the cookie of a session")

            # SIGKILL: the tool gets no chance to stop anything. The server
            # notices that the tool is gone, and ends by itself.
            os.kill(tool.process.pid, stop)
            if how == "interrupted again and again":
                # Further requests arrive while the tool stops the server.
                hammered_until = time.monotonic() + 5
                while tool.process.poll() is None and time.monotonic() < hammered_until:
                    os.kill(tool.process.pid, signal.SIGINT)
                    time.sleep(0.005)
            report.equal(tool.ended(40), -signal.SIGKILL if stop == signal.SIGKILL else 0, "the exit status of the tool")
            check_stopped(tool, report)
            report.equal(tool.text.count(key), 1, "the key is printed once, in the link, in everything that was printed")
            for token in tokens:
                report.lacks(tool.text, token, "the session token is not printed")
            report.equal(files_with(directory, key), [], "no file holds the key after the stop")
        finally:
            tool.clear()

    for how, stop in TOOL_EARLY_STOPS.items():
        report.context = f"tool, {how}"
        port = free_port()
        tool = Tool(port, directory)
        try:
            # The runtime's tool has read the variables and is starting the
            # runtime: the moment between the start and the link.
            started = tool.read(READY_TIMEOUT_S, lambda printed: b"Starting local server" in printed or b"/auth/development" in printed)
            report.check(started and "/auth/development" not in tool.text, f"the server is starting; the tool printed: {tool.text[-300:]!r}")
            report.check(len(process_family(tool.process.pid)) >= 2, "the tool has started the server")
            os.kill(tool.process.pid, stop)
            report.equal(tool.ended(40), -signal.SIGKILL if stop == signal.SIGKILL else 0, "the exit status of the tool")
            check_stopped(tool, report)
            report.lacks(tool.text, dev.SIGN_IN_PATH, "no link is printed for a server that was stopped")
            left = sorted(entry.name for entry in directory.iterdir())
            if stop == signal.SIGKILL:
                # A tool that is ended by force while the server starts
                # cannot remove the file. Its key opens nothing: the server
                # that was to read it is gone. The next run removes it.
                report.check(len(left) <= 1, f"at most the file of this run is left: {left}")
                for name in left:
                    report.equal(stat.S_IMODE((directory / name).stat().st_mode), 0o600, "only its owner can read the file that is left")
                    (directory / name).unlink()
            else:
                report.equal(left, [], "the file with the key is removed")
        finally:
            tool.clear()

    # The port is taken, by this check.
    with socket.socket() as taken:
        taken.bind((dev.LOOPBACK, 0))
        taken.listen(1)
        port = taken.getsockname()[1]
        for how, blind in (("on a port that is taken", False), ("on a port that is taken just after it looked", True)):
            report.context = f"tool, {how}"
            tool = Tool(port, directory, blind=blind)
            try:
                began = time.monotonic()
                status = tool.ended(60)
                report.check(status not in (None, 0), f"the tool ends with a failure, status {status}")
                report.check(time.monotonic() - began < 30, "the tool says so at once, and does not wait for a server")
                check_stopped_beside(tool, report)
                report.lacks(tool.text, dev.SIGN_IN_PATH, "no link is printed")
                if blind:
                    report.contains(tool.text, "Address already in use", "the server says what is wrong")
                    report.contains(tool.text, "dev: the server ended before it was ready", "the tool says what happened")
                else:
                    report.contains(tool.text, f"dev: port {port} is in use", "the tool says what is wrong")
                report.equal(sorted(entry.name for entry in directory.iterdir()) if directory.exists() else [], [], "no file with a key is left")
            finally:
                tool.clear()


def check_stopped_beside(tool: Tool, report: Report) -> None:
    """After a start that failed on a port that another program holds: no process, and everything printed is read."""
    report.equal(gone(tool.mark), [], "no process is left")
    report.check(tool.read(10), "everything the tool and the server printed was read")


@dataclass(frozen=True)
class Run:
    """One server: who is signed in, on which database, and what is checked."""

    label: str
    persona: str
    scenario: Callable[[Server, Report], None]
    # The database: data seeded just now, unless said otherwise.
    state: Path = STATE
    # What the Worker is given: the user and the key, unless said otherwise.
    variables: Callable[[str, str], dict[str, str]] = user_and_key
    # Whether the run signs in before its checks.
    signs_in: bool = True
    # Whether the records of this server say why a request failed.
    with_reason: bool = False
    # What is checked in the server's output, once the server has stopped
    # and the output is complete.
    afterwards: Callable[[Server, Report], None] | None = None


RUNS = [
    Run("sign-in", "manager", as_signing_in, signs_in=False, afterwards=signing_in_records),
    Run("refusals", "manager", as_refused, signs_in=False, afterwards=refusal_records),
    Run("manager", "manager", as_manager, afterwards=check_outcomes),
    Run("csm", "csm", as_csm),
    Run("viewer", "viewer", as_viewer),
    Run("admin", "admin", as_admin),
    Run("other", "other", as_other),
    Run("inactive", "inactive", as_inactive, signs_in=False),
    Run("manager-days-later", "manager", as_manager_days_later, state=STATE_AGED),
    Run("no-sign-in", "manager", as_nobody, variables=lambda _user, _key: {}, signs_in=False),
    Run(
        "unusable-configuration",
        "manager",
        as_misconfigured,
        # A key that is too short to be one.
        variables=lambda user, key: user_and_key(user, key[:10]),
        signs_in=False,
        with_reason=True,
        afterwards=misconfigured_records,
    ),
    Run("no-schema", "manager", as_without_schema, state=STATE_EMPTY, signs_in=False, with_reason=True, afterwards=failure_record),
]


def main() -> int:
    if not dev.WASM.is_file():
        print("e2e: the Worker is not built. Run: python3 -B tools/gate.py e2e", file=sys.stderr)
        return 2
    if WORK.exists():
        shutil.rmtree(WORK)
    WORK.mkdir(parents=True)
    # A description of the client that an earlier start let the runtime
    # fetch. Nothing uses it. Without it, a start that asks the platform
    # again writes it again, and the check at the end sees that.
    CLIENT_DESCRIPTION.unlink(missing_ok=True)
    now_ms = int(time.time() * 1000)
    seeded = {STATE: now_ms, STATE_AGED: now_ms - AGED_DAYS * DAY_MS}
    for state, seeded_ms in seeded.items():
        dev.migrate(state)
        dev.seed(state, seeded_ms)

    report = Report()
    read_for_notice = 0
    started = time.monotonic()
    for run in RUNS:
        report.context = run.label
        try:
            with Server(run.label, run.persona, run.state, seeded.get(run.state, now_ms), run.variables) as server:
                if run.signs_in:
                    server.sign_in(report)
                run.scenario(server, report)
                if run.signs_in:
                    check_reading_changes_nothing(server, report)
            read_for_notice += server.read_for_notice
            # The server was stopped when its log held what it wrote about
            # its last request, or after the time it was given for that.
            check_records(server, report, with_reason=run.with_reason)
            if run.afterwards is not None:
                run.afterwards(server, report)
        except (RuntimeError, OSError, sqlite3.Error, http.client.HTTPException) as error:
            report.failures.append(f"[{run.label}] {error}")
    for part in (check_sessions_end, check_failing_change):
        try:
            part(report, now_ms)
        except (RuntimeError, OSError, sqlite3.Error, http.client.HTTPException) as error:
            report.failures.append(f"[{report.context}] {error}")
    for part in (check_variables_file, check_tool):
        try:
            part(report)
        except (RuntimeError, OSError, http.client.HTTPException) as error:
            report.failures.append(f"[{report.context}] {error}")

    report.context = "what the runtime wrote"
    # The runtime's tool keeps a log file of its own unless it is told not
    # to, and a message in it can name the address of a request. The
    # project's tools tell it not to. The servers of the runs above were
    # told where such a file would go; a server of `tools/dev.py serve` is
    # started with the same settings.
    written = sorted(path.name for path in TOOL_LOGS.rglob("*") if path.is_file()) if TOOL_LOGS.exists() else []
    report.equal(written, [], "the runtime's tool writes no log file of its own")
    # The shell of every start asked for these two.
    report.check(not RUNTIME_CONFIGURATION.exists(), "the runtime's configuration is written to no file")
    report.check(not CLIENT_DESCRIPTION.exists(), "no start asked the platform to describe the client")

    tool_runs = len(TOOL_STOPS) + len(TOOL_EARLY_STOPS) + 2
    for failure in report.failures:
        print(f"e2e: FAILED {failure}")
    print(
        f"e2e: {report.checks} checks in {len(RUNS) + 3} runs and {tool_runs} runs of the tool in "
        f"{time.monotonic() - started:.0f} s, {len(report.failures)} failed; "
        f"{read_for_notice} pages read for the notice of the environment",
        flush=True,
    )
    return 1 if report.failures else 0


if __name__ == "__main__":
    sys.exit(main())
