"""What must never be committed to this public repository.

* Nothing from a private working directory, and no path into one.
* No home directory path, no network or hardware address of a real
  machine, no e-mail address of a real person, no credential.
* Dependencies come from the public registries only.

The same holds for what is built here and deployed: a built module names
no directory of the machine that built it. `machine_places` is that rule,
for the gate that builds the module.

Addresses in examples and tests use the ranges that are reserved for
documentation (RFC 5737, RFC 3849) and the reserved names `example`,
`localhost`, `invalid` and `test` (RFC 2606).

Three forms of an IPv6 address are not found, so that a path in Rust or a
slice in Python is not taken for one: an address with two colons, an
address written without colons, as in a reverse lookup, and an address of
six groups and the four numbers of an IPv4 address.
"""

from __future__ import annotations

import ipaddress
import json
import re
import socket
import tomllib
from pathlib import Path

from .files import ROOT, relative, repository_files, text

# Built from two parts so that this file does not name the directory either.
PRIVATE_DIRECTORY = ".git-" + "exclude"

HOME_PATH = re.compile(r"(?:/home/|/Users/|[A-Za-z]:\\Users\\)[A-Za-z0-9._-]+")
IPV4 = re.compile(r"(?<![\w.])(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})(?![\w.]*\d)")
# What may hold an IPv6 address: hexadecimal digits and colons.
COLON_RUN = re.compile(r"[0-9A-Fa-f:]+")
# Where one group of such a run ends: a colon that stands alone.
SINGLE_COLON = re.compile(r"(?<!:):(?!:)")
# With fewer colons an address cannot be told from a path or a slice.
IPV6_COLONS = 3
MAC = re.compile(r"(?<![0-9A-Fa-f:])(?:[0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}(?![0-9A-Fa-f:])")
EMAIL = re.compile(r"[A-Za-z0-9][A-Za-z0-9._%+-]*@(?:[A-Za-z0-9-]+\.)+[A-Za-z]{2,}")
CREDENTIALS = {
    "a private key": re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----"),
    "a GitHub token": re.compile(r"\bgh[pousr]_[A-Za-z0-9]{36,}\b"),
    "an AWS access key": re.compile(r"\bAKIA[0-9A-Z]{16}\b"),
    "a Slack token": re.compile(r"\bxox[abprs]-[A-Za-z0-9-]{10,}\b"),
}
SECRET_FILES = re.compile(r"(^|/)(\.env(\..*)?|\.dev\.vars(\..*)?|credentials\.json|id_(rsa|ed25519))$")

DOCUMENTATION_NETWORKS = [
    ipaddress.ip_network(network)
    for network in (
        "127.0.0.0/8",
        "0.0.0.0/32",
        "192.0.2.0/24",
        "198.51.100.0/24",
        "203.0.113.0/24",
        "::1/128",
        "::/128",
        "2001:db8::/32",
    )
]
RESERVED_DOMAINS = ("example", "invalid", "test", "localhost", "example.com", "example.org", "example.net")

# Machine names that say nothing about a machine.
GENERIC_HOSTS = {"localhost", "localdomain", "runner", "ubuntu", "debian", "fedora", "archlinux", "desktop", "laptop"}

CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
NPM = "https://registry.npmjs.org/"


def is_documentation_address(candidate: str) -> bool:
    try:
        address = ipaddress.ip_address(candidate)
    except ValueError:
        # Not an address at all, for example a version number.
        return True
    return any(address in network for network in DOCUMENTATION_NETWORKS)


def is_ipv6_address(candidate: str) -> bool:
    try:
        ipaddress.IPv6Address(candidate)
    except ValueError:
        return False
    return True


def ipv6_addresses(line: str) -> list[str]:
    """The IPv6 addresses a line holds, with at least three colons each.

    A run of digits and colons may hold more than an address: a word
    before it that ends in a digit, a port or a name after it. So every
    part of a run that is the run without some of its groups is tried, and
    the largest ones that are addresses are taken.
    """
    addresses = []
    for run in COLON_RUN.findall(line):
        if run.count(":") < IPV6_COLONS:
            continue
        groups = SINGLE_COLON.split(run)
        found = []
        # The longest parts first, so that a part within one of them is known.
        for length in range(len(groups), 0, -1):
            for start in range(len(groups) - length + 1):
                end = start + length
                part = ":".join(groups[start:end])
                if part.count(":") < IPV6_COLONS or not is_ipv6_address(part):
                    continue
                if not any(first <= start and end <= last for first, last, _ in found):
                    found.append((start, end, part))
        addresses.extend(part for _, _, part in sorted(found))
    return addresses


def foreign_addresses(line: str) -> list[str]:
    """The addresses of a line that lie outside the ranges for documentation."""
    addresses = [match.group(0) for match in IPV4.finditer(line)] + ipv6_addresses(line)
    return [address for address in addresses if not is_documentation_address(address)]


def is_reserved_mailbox(address: str) -> bool:
    domain = address.rsplit("@", 1)[1].lower()
    return any(domain == reserved or domain.endswith("." + reserved) for reserved in RESERVED_DOMAINS)


def lock_sources() -> list[str]:
    findings = []
    with open(ROOT / "Cargo.lock", "rb") as handle:
        for package in tomllib.load(handle)["package"]:
            source = package.get("source")
            if source is not None and source != CRATES_IO:
                findings.append(f"Cargo.lock: {package['name']} comes from {source}")
    lock = json.loads((ROOT / "package-lock.json").read_text(encoding="utf-8"))
    for name, package in lock["packages"].items():
        resolved = package.get("resolved")
        if resolved is not None and not resolved.startswith(NPM):
            findings.append(f"package-lock.json: {name} comes from {resolved}")
    return findings


def machine_places(module: bytes, places: dict[str, Path]) -> list[str]:
    """Which places of the building machine a built module names.

    `places` maps what a place is called to its path. A compiler writes
    the paths of its sources into what it builds, unless it is told to
    trim them. A module that names the home directory of whoever built
    it, or the working copy, carries that into a deployment.

    Only a path into a place counts, and the root of the file system is
    no place.
    """
    named = []
    for what, place in places.items():
        inside = place.as_posix().rstrip("/") + "/"
        if len(Path(inside).parts) >= 2 and inside.encode() in module:
            named.append(what)
    return named


def in_private_directory(name: str) -> bool:
    """Whether a file, named from the repository root, lies in a private working directory."""
    return PRIVATE_DIRECTORY in name.split("/")


def check() -> list[str]:
    findings = []
    host = socket.gethostname().split(".")[0].lower()
    host_pattern = (
        re.compile(rf"(?<![A-Za-z0-9-]){re.escape(host)}(?![A-Za-z0-9-])", re.IGNORECASE)
        if len(host) >= 5 and host not in GENERIC_HOSTS
        else None
    )
    for path in repository_files():
        name = relative(path)
        if in_private_directory(name):
            findings.append(f"{name}: a file of a private working directory")
            continue
        if SECRET_FILES.search(name):
            findings.append(f"{name}: a file that holds secrets by convention")
        content = text(path)
        if content is None:
            continue
        for number, line in enumerate(content.split("\n"), start=1):
            where = f"{name}:{number}"
            if PRIVATE_DIRECTORY + "/" in line:
                findings.append(f"{where}: a path into a private working directory")
            if HOME_PATH.search(line):
                findings.append(f"{where}: a home directory path")
            for address in foreign_addresses(line):
                findings.append(f"{where}: the address {address} is not from a documentation range")
            if MAC.search(line):
                findings.append(f"{where}: a hardware address")
            for match in EMAIL.finditer(line):
                if not is_reserved_mailbox(match.group(0)):
                    findings.append(f"{where}: an e-mail address outside the reserved example domains")
            for what, pattern in CREDENTIALS.items():
                if pattern.search(line):
                    findings.append(f"{where}: {what}")
            if host_pattern is not None and host_pattern.search(line):
                findings.append(f"{where}: the name of this machine")
    findings.extend(lock_sources())
    return findings
