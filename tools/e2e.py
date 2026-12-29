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
own, signs in the way a browser does, and stops each server it started.

One of its databases holds data that was seeded five days ago: a result
must say the same then, with a warning, because no new data arrived.
"""

from __future__ import annotations

import contextlib
import http.client
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import time
from collections.abc import Callable
from dataclasses import dataclass, field
from datetime import datetime, timezone
from html.parser import HTMLParser
from pathlib import Path

import common
import dev
import seed as demo
from common import ROOT

WORK = ROOT / "target" / "e2e"
# Data that was seeded just now, and data that was seeded days ago.
STATE = WORK / "state"
STATE_AGED = WORK / "state-aged"
AGED_DAYS = 5
READY_TIMEOUT_S = 90.0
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


def free_port() -> int:
    """A TCP port on the loopback address that is free right now."""
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


class Server:
    """The built Worker, served for one demonstration user on one database."""

    def __init__(self, label: str, persona: str, state: Path, seeded_ms: int) -> None:
        self.label = label
        self.persona = persona
        self.state = state
        # When the demonstration data of the database was generated.
        self.seeded_ms = seeded_ms
        self.port = free_port()
        self.key = dev.new_key()
        # The cookie a browser holds after sign-in. None: not signed in.
        self.cookie: str | None = None
        self.log_path = WORK / f"server-{label}.log"
        self.process: subprocess.Popen | None = None
        self.resources = contextlib.ExitStack()

    def __enter__(self) -> "Server":
        variables = self.resources.enter_context(
            dev.sign_in_variables(dev.persona(self.persona), self.key, self.port, WORK)
        )
        command = dev.serve_command(self.port, variables, self.state)
        with open(self.log_path, "w", encoding="utf-8") as log:
            self.process = common.start_session(command, env={"CI": "true"}, output=log)
        deadline = time.monotonic() + READY_TIMEOUT_S
        while time.monotonic() < deadline:
            if self.process.poll() is not None:
                self.stop()
                raise RuntimeError(f"the server for {self.label} ended at once; see {self.log_path}")
            try:
                self.request("GET", "/")
                return self
            except (OSError, http.client.HTTPException):
                time.sleep(0.5)
        self.stop()
        raise RuntimeError(f"the server for {self.label} was not ready in time; see {self.log_path}")

    def __exit__(self, *_exc) -> None:
        self.stop()

    def stop(self) -> None:
        """Stops the server this object started, and nothing else."""
        if self.process is not None:
            common.stop_session(self.process)
        self.resources.close()

    def request(
        self,
        method: str,
        path: str,
        headers: dict[str, str] | None = None,
        *,
        signed_in: bool = True,
    ) -> Response:
        """Sends a request the way the browser of this user would.

        `signed_in=False` leaves out the cookie of sign-in, as a browser
        that never opened the sign-in link would.
        """
        # The Host a browser sends for http://localhost:PORT/.
        sent = {"Host": f"localhost:{self.port}", **(headers or {})}
        if signed_in and self.cookie is not None:
            others = sent.get("Cookie")
            sent["Cookie"] = f"{self.cookie}; {others}" if others else self.cookie
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=30)
        try:
            connection.request(method, path, headers=sent)
            return read_response(connection.getresponse())
        finally:
            connection.close()

    def get(self, path: str, headers: dict[str, str] | None = None, *, signed_in: bool = True) -> Response:
        return self.request("GET", path, headers, signed_in=signed_in)

    def raw(self, request: bytes) -> Response:
        """Sends the bytes of a request as they are: what no client library would send."""
        with socket.create_connection(("127.0.0.1", self.port), timeout=30) as connection:
            connection.sendall(request)
            answer = http.client.HTTPResponse(connection)
            answer.begin()
            return read_response(answer)

    def sign_in(self, report: Report) -> None:
        """Opens the sign-in link and keeps the cookie, as a browser does."""
        link = dev.sign_in_link(self.port, self.key)
        prefix = f"http://localhost:{self.port}"
        report.check(link.startswith(prefix + "/"), "sign-in: the link is on this server")
        answer = self.get(link.removeprefix(prefix))
        report.equal(answer.status, 303, "sign-in: status")
        report.equal(answer.headers.get("location"), "/", "sign-in: leads to the start page")
        cookie = answer.headers.get("set-cookie", "")
        # The cookie is named after the port, so that a browser can be
        # signed in to several local servers at once.
        report.equal(cookie, f"{self.cookie_name}={self.key}; Path=/; SameSite=Lax; HttpOnly", "sign-in: the cookie")
        self.cookie = cookie.split(";")[0] or None

    @property
    def cookie_name(self) -> str:
        """The name of the cookie of development sign-in on this server."""
        return f"bevaring_dev_key_{self.port}"

    def last_delivery(self, hours_before_seeding: int) -> str:
        """When a source last delivered, as the English pages write it."""
        return utc_text(self.seeded_ms - hours_before_seeding * HOUR_MS)

    def log_records(self) -> list[dict]:
        """The request records the Worker wrote."""
        records = []
        for line in self.log_path.read_text(encoding="utf-8").splitlines():
            start = line.find('{"event":"request"')
            if start >= 0:
                records.append(json.loads(line[start:]))
        return records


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
    """Development sign-in: nothing without the key, and the key in a cookie only."""
    # A browser that never opened the sign-in link is nobody, whatever it
    # asks for, and learns nothing: not even which addresses exist.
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
    name = server.cookie_name
    for cookie in (
        f"{name}=",
        f"{name}=" + "0" * 43,
        f"{name}={server.key[:-1]}",
        f"other={server.key}",
        # The key in the cookie of another local server is not this one's.
        f"bevaring_dev_key={server.key}",
        f"bevaring_dev_key_{server.port + 1}={server.key}",
    ):
        report.equal(server.get("/", {"Cookie": cookie}, signed_in=False).status, 403, f"a cookie without the key: {cookie.split('=')[0]}")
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

    # Opening the link signs the browser in.
    link = dev.sign_in_link(server.port, server.key).removeprefix(f"http://localhost:{server.port}")
    opened = server.get(link, signed_in=False)
    check_page_headers(report, opened, "sign-in")
    report.contains(opened.text, "Signed in", "sign-in: the page says so")
    report.contains(opened.body, '<a href="/">', "sign-in: the page shows the way on")
    report.lacks(opened.body, server.key, "sign-in: the page does not repeat the key")
    report.equal(server.request("POST", link, signed_in=False).status, 405, "sign-in: POST")
    report.equal(server.get(link, {"Host": "bevaring.example"}, signed_in=False).status, 403, "sign-in: another host")
    report.equal(server.get("/", signed_in=True).status, 200, "signed in: start page")
    # A browser sends the cookies of every local server to each of them.
    among_others = {"Cookie": f"bevaring_dev_key=other; bevaring_dev_key_{server.port + 1}=other"}
    report.equal(server.get("/", among_others, signed_in=True).status, 200, "signed in: next to the cookies of other servers")

    # A request that is not HTTP as the Worker's libraries accept it is
    # answered like every other: by the pipeline, with its headers.
    for name, value in (("X-Probe", b"a\x01b"), ("Cookie", b"a=\x7f"), ("Accept-Language", b"\x02")):
        request = b"GET / HTTP/1.1\r\nHost: localhost:%d\r\n%s: %s\r\nConnection: close\r\n\r\n" % (server.port, name.encode(), value)
        malformed = server.raw(request)
        report.equal(malformed.status, 400, f"a header that cannot be read: {name}")
        check_page_headers(report, malformed, f"a header that cannot be read: {name}")
        report.contains(malformed.text, "Bad request", f"a header that cannot be read: {name}")


def as_manager(server: Server, report: Report) -> None:
    check_sign_in(server, report)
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

    # Methods.
    post = server.request("POST", accounts_path("sorano"))
    report.equal(post.status, 405, "POST")
    report.equal(post.headers.get("allow"), "GET, HEAD", "POST: Allow")
    check_page_headers(report, post, "POST")
    head = server.request("HEAD", accounts_path("sorano"))
    report.equal(head.status, 200, "HEAD")
    report.equal(head.body, "", "HEAD: no body")
    report.equal(head.headers.get("content-type"), "text/html; charset=utf-8", "HEAD: content type")

    # Development sign-in also needs a loopback host, even with the key: a
    # local server that is published under another name signs nobody in.
    # The key is sent in the cookie of this port and in the cookie of a
    # server without a port, so that only the host can be what refuses.
    every_cookie = {"Cookie": f"bevaring_dev_key={server.key}; {server.cookie_name}={server.key}"}
    for host in ("bevaring.example", f"bevaring.example:{server.port}", "192.0.2.10", f"localhost.example:{server.port}"):
        outside = server.get(accounts_path("sorano"), {"Host": host, **every_cookie}, signed_in=False)
        report.equal(outside.status, 403, f"host {host}")
        report.contains(outside.text, "Sign-in required", f"host {host}")
        report.lacks(outside.text, "Sorano", f"host {host}")
        report.lacks(outside.text, "Mika", f"host {host}")
    for host in (f"127.0.0.1:{server.port}", f"[::1]:{server.port}", f"LOCALHOST:{server.port}"):
        report.equal(server.get("/", {"Host": host, **every_cookie}, signed_in=False).status, 200, f"host {host}")

    # Addresses that are no page.
    for path in ("/nothing", "/t/sorano", "/t/sorano/accounts/", "/t/sorano/accounts/1", "/T/sorano/accounts", "/favicon.ico", "/_headers", "/auth", f"{dev.SIGN_IN_PATH}/"):
        nothing = server.get(path)
        report.equal(nothing.status, 404, f"{path}")
        check_page_headers(report, nothing, path)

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
    # The key is right, so the link is accepted. Who the user is, each page
    # finds out anew: an inactive user is nobody, and the person is told why.
    for path in ("/", accounts_path("sorano"), "/nothing"):
        refused = server.get(path)
        report.equal(refused.status, 403, f"{path}: an inactive user is nobody")
        report.contains(refused.text, "Sign-in required", path)
        report.contains(refused.text, "The development user is not an active user in this database", path)
        report.lacks(refused.text, "Sorano", path)
        report.lacks(refused.text, "Taro", path)
        # Only the holder of the key is told.
        anonymous = server.get(path, signed_in=False)
        report.equal(anonymous.status, 403, f"{path}: without the key")
        report.lacks(anonymous.text, "not an active user", f"{path}: without the key")


def check_log(server: Server, report: Report) -> None:
    """The Worker writes one structured record per request, without content."""
    records = server.log_records()
    report.check(len(records) >= 5, f"log: only {len(records)} records")
    private = ["sorano", "kumori", "Sorano", "Mika", "Kita", demo.KITA, demo.MIKA, "lang=", "localhost", server.key]
    for record in records:
        report.equal(
            sorted(record),
            sorted(["event", "reference", "method", "route", "status", "outcome", "duration_ms"]),
            "log: fields",
        )
        report.check(
            record["route"] in ("/", "/t/{tenant}/accounts", "/t/{tenant}/accounts/{account}", dev.SIGN_IN_PATH, "unmatched"),
            f"log: route {record['route']!r} is a pattern",
        )
        line = json.dumps(record, ensure_ascii=False)
        for value in private:
            report.lacks(line, value, "log: a record holds no content of the request")
    outcomes = {record["outcome"] for record in records}
    for outcome in ("ok", "not_found", "method_not_allowed", "unauthenticated", "signed_in", "bad_request"):
        report.check(outcome in outcomes, f"log: outcome {outcome} was recorded")
    # Nothing the server wrote holds the key: not the Worker's records, and
    # not the runtime's own lines about the variables and the requests.
    report.lacks(server.log_path.read_text(encoding="utf-8"), server.key, "log: the key is written nowhere")


@dataclass(frozen=True)
class Run:
    """One server: who is signed in, on which database, and what is checked."""

    label: str
    persona: str
    scenario: Callable[[Server, Report], None]
    aged: bool = False


RUNS = [
    Run("manager", "manager", as_manager),
    Run("csm", "csm", as_csm),
    Run("viewer", "viewer", as_viewer),
    Run("admin", "admin", as_admin),
    Run("other", "other", as_other),
    Run("inactive", "inactive", as_inactive),
    Run("manager-days-later", "manager", as_manager_days_later, aged=True),
]


def main() -> int:
    if not dev.WASM.is_file():
        print("e2e: the Worker is not built. Run: python3 -B tools/gate.py e2e", file=sys.stderr)
        return 2
    if WORK.exists():
        shutil.rmtree(WORK)
    WORK.mkdir(parents=True)
    now_ms = int(time.time() * 1000)
    seeded = {STATE: now_ms, STATE_AGED: now_ms - AGED_DAYS * DAY_MS}
    for state, seeded_ms in seeded.items():
        dev.migrate(state)
        dev.seed(state, seeded_ms)

    report = Report()
    started = time.monotonic()
    for run in RUNS:
        report.context = run.label
        state = STATE_AGED if run.aged else STATE
        try:
            with Server(run.label, run.persona, state, seeded[state]) as server:
                server.sign_in(report)
                run.scenario(server, report)
            if run.label == "manager":
                check_log(server, report)
        except (RuntimeError, OSError, http.client.HTTPException) as error:
            report.failures.append(f"[{run.label}] {error}")
    for failure in report.failures:
        print(f"e2e: FAILED {failure}")
    print(
        f"e2e: {report.checks} checks in {len(RUNS)} runs in "
        f"{time.monotonic() - started:.0f} s, {len(report.failures)} failed",
        flush=True,
    )
    return 1 if report.failures else 0


if __name__ == "__main__":
    sys.exit(main())
