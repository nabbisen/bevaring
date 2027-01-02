"""The trial of RFC 004 on a machine: the pinned files, the pinned browser, the documents.

It prints what it finds and one digest over the lines of every document,
so that two places can be compared. It is a trial and not a gate: it
belongs to a branch that is never merged.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import platform
import shutil
import stat
import subprocess
import sys
import time
import urllib.request
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from documents import CASES, RULE, page  # noqa: E402
from driver import Browser  # noqa: E402
from measures import SPACING, measures  # noqa: E402

VERSION = "159.0.8154.112"
FONTS_REVISION = "66a36c8c94b1a5d992ee4e7f392fccfe4945767c"
FONTS = f"https://raw.githubusercontent.com/google/fonts/{FONTS_REVISION}/ofl"
# The name here, the address, the bytes, the SHA-256.
FILES = {
    "browser.zip": (
        f"https://storage.googleapis.com/chrome-for-testing-public/{VERSION}/linux64/chrome-headless-shell-linux64.zip",
        131970436,
        "698e182d4e1144476a76e1453057a7cd8b4a5532270ff8813942df620b02a802",
    ),
    "NotoSans.ttf": (
        f"{FONTS}/notosans/NotoSans%5Bwdth%2Cwght%5D.ttf",
        2049096,
        "bfb7bb691513f12e734dc346c03a03f784912432d7e3fa8e56efcf906fe86b3d",
    ),
    "NotoSansJP.ttf": (
        f"{FONTS}/notosansjp/NotoSansJP%5Bwght%5D.ttf",
        9589900,
        "c2f3b4d463500a2ddcd3849cded1fceeb9fd6d1c32e6cbecd568453ba50fc68f",
    ),
    "NotoSansMono.ttf": (
        f"{FONTS}/notosansmono/NotoSansMono%5Bwdth%2Cwght%5D.ttf",
        1708408,
        "2cb2adb378a8f574213e23df697050b83c54c27df465a2015552740b2769a081",
    ),
}
# One digest over every file of the unpacked archive.
TREE = "935bdb025df33bb4e3ac34104f82e0a7005059926bf7923f068006e366726890"
PROGRAM = "chrome-headless-shell-linux64/chrome-headless-shell"
# Which font draws which generic name of the stylesheet.
GENERIC = {
    "system-ui": ("Noto Sans", "Noto Sans JP"),
    "sans-serif": ("Noto Sans", "Noto Sans JP"),
    "ui-monospace": ("Noto Sans Mono", "Noto Sans JP"),
    "monospace": ("Noto Sans Mono", "Noto Sans JP"),
}
# One known text for each font, and the generic name that asks for it.
KNOWN = (
    ("latin", "system-ui", "Signal weights 0123456789"),
    ("japanese", "system-ui", "シグナルの重みと未解決の案件"),
    ("monospaced", "monospace", "rule.support.open_high_priority"),
)
failures: list[str] = []


def say(text: str) -> None:
    print(text, flush=True)


def fail(text: str) -> None:
    failures.append(text)
    say("FAILED: " + text)


def sha256_of(path: Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def fetch(place: Path, may_download: bool) -> bool:
    downloads = place / "download"
    downloads.mkdir(parents=True, exist_ok=True)
    good = True
    for name, (address, size, digest) in FILES.items():
        path = downloads / name
        if not path.exists():
            if not may_download:
                fail(f"{name} is not present, and downloading was not asked for")
                good = False
                continue
            started = time.monotonic()
            request = urllib.request.Request(address, headers={"User-Agent": "python-urllib"})
            with urllib.request.urlopen(request, timeout=120) as answer, open(path, "wb") as handle:
                shutil.copyfileobj(answer, handle)
            say(f"downloaded {name}: {time.monotonic() - started:.1f} s")
        found = (path.stat().st_size, sha256_of(path))
        if found == (size, digest):
            say(f"file {name}: {size} bytes, checksum as pinned")
        else:
            fail(f"{name}: {found[0]} bytes and SHA-256 {found[1]}, pinned are {size} and {digest}")
            good = False
    return good


def unpack(place: Path) -> Path:
    """With the standard library alone: refuse what leaves the directory, set the modes."""
    target = place / "browser"
    fresh = place / "browser.new"
    shutil.rmtree(fresh, ignore_errors=True)
    fresh.mkdir(parents=True)
    with zipfile.ZipFile(place / "download" / "browser.zip") as archive:
        for entry in archive.infolist():
            mode = entry.external_attr >> 16
            parts = Path(entry.filename).parts
            if entry.filename.startswith("/") or ".." in parts or stat.S_ISLNK(mode):
                raise RuntimeError(f"refused an entry of the archive: {entry.filename}")
            out = fresh.joinpath(*parts)
            if entry.is_dir():
                out.mkdir(parents=True, exist_ok=True)
                continue
            out.parent.mkdir(parents=True, exist_ok=True)
            with archive.open(entry) as source, open(out, "wb") as handle:
                shutil.copyfileobj(source, handle)
            os.chmod(out, 0o755 if mode & 0o111 else 0o644)
    shutil.rmtree(target, ignore_errors=True)
    fresh.rename(target)
    digest = hashlib.sha256()
    files = sorted(path for path in target.rglob("*") if path.is_file())
    for path in files:
        digest.update(str(path.relative_to(target)).encode() + b"\0" + bytes.fromhex(sha256_of(path)))
    if digest.hexdigest() == TREE:
        say(f"unpacked: {len(files)} files, one digest over all as pinned")
    else:
        fail(f"unpacked: {len(files)} files, digest {digest.hexdigest()}, pinned is {TREE}")
    return target / PROGRAM


def font_configuration(place: Path) -> Path:
    fonts = place / "fonts"
    shutil.rmtree(fonts, ignore_errors=True)
    fonts.mkdir()
    for name in FILES:
        if name.endswith(".ttf"):
            shutil.copyfile(place / "download" / name, fonts / name)
    aliases = "".join(
        f'  <alias binding="same"><family>{generic}</family><prefer>'
        + "".join(f"<family>{family}</family>" for family in families)
        + "</prefer></alias>\n"
        for generic, families in GENERIC.items()
    )
    configuration = place / "fonts.conf"
    configuration.write_text(
        '<?xml version="1.0"?>\n<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">\n<fontconfig>\n'
        f"  <dir>{fonts}</dir>\n  <cachedir>{place / 'fontcache'}</cachedir>\n{aliases}</fontconfig>\n",
        encoding="utf-8",
    )
    return configuration


def the_machine(program: Path) -> None:
    say(f"machine: {platform.system()} {platform.machine()}, kernel {platform.release()}, Python {platform.python_version()}")
    for name in ("kernel/unprivileged_userns_clone", "kernel/apparmor_restrict_unprivileged_userns", "user/max_user_namespaces"):
        path = Path("/proc/sys") / name
        say(f"setting {name}: {path.read_text().strip() if path.exists() else 'not there'}")
    linked = subprocess.run(["ldd", str(program)], capture_output=True, text=True).stdout
    missing = [line.split()[0] for line in linked.splitlines() if "not found" in line]
    say(f"libraries the program needs and the machine lacks: {missing or 'none'}")
    version = subprocess.run([str(program), "--version"], capture_output=True, text=True)
    say(f"the program says: {version.stdout.strip() or version.stderr.strip()[:200]}")


def sandbox_of(browser: Browser) -> dict[str, str]:
    """The system-call filter and the user namespace of each kind of process."""
    own = os.readlink("/proc/self/ns/user")
    found = {}
    for process in browser.family():
        try:
            command = Path(f"/proc/{process}/cmdline").read_bytes().replace(b"\0", b" ").decode()
            kind = next((part.split("=")[1] for part in command.split() if part.startswith("--type=")), "browser")
            status = Path(f"/proc/{process}/status").read_text()
            filtered = next(line.split()[1] for line in status.splitlines() if line.startswith("Seccomp:"))
            try:
                namespace = "its own" if os.readlink(f"/proc/{process}/ns/user") != own else "ours"
            except OSError:
                namespace = "not readable"
            found[kind] = f"filter {filtered}, user namespace {namespace}"
        except (OSError, StopIteration):
            continue
    return found


WIDTHS = r"""
(() => { const out = {}; for (const e of document.querySelectorAll('[data-known]')) { const r = document.createRange(); r.selectNodeContents(e);
  out[e.dataset.known] = Math.round(r.getBoundingClientRect().width * 100) / 100; } return out; })()
"""


def the_documents(browser: Browser) -> str:
    collected = hashlib.sha256()
    body = "".join(f'<p><span data-known="{name}" style="font-family:{generic}">{text}</span></p>' for name, generic, text in KNOWN)
    browser.size(1280)
    browser.go(page("ja", body))
    widths = browser.value(WIDTHS)
    drawn = {name: browser.fonts_of(f'[data-known="{name}"]') for name, _, _ in KNOWN}
    say(f"known texts, their widths: {json.dumps(widths)}")
    say(f"known texts, the fonts the browser names: {json.dumps(drawn)}")
    collected.update(json.dumps(widths, sort_keys=True).encode())
    wrong = 0
    for name, language, body, extra, spacing, expected in CASES:
        digests = []
        verdict = None
        for width in (320, 1280):
            browser.size(width)
            browser.go(page(language, body, extra + (SPACING if spacing else "")))
            result = browser.value(measures(spacing))
            lines = json.dumps(result["lines"], ensure_ascii=False, sort_keys=True).encode()
            digests.append(hashlib.sha256(lines).hexdigest()[:12])
            collected.update(lines)
            if width == 320:
                verdict = sorted({finding["rule"] for finding in result["findings"]})
        right = verdict == expected
        wrong += not right
        say(f"{'ok   ' if right else 'WRONG'} {digests[0]} {digests[1]} {name} -> {verdict}")
    if wrong:
        fail(f"{wrong} of {len(CASES)} documents were judged wrongly")
    else:
        say(f"all {len(CASES)} documents were judged rightly")
    return collected.hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--into", required=True, type=Path)
    parser.add_argument("--fetch", action="store_true")
    arguments = parser.parse_args()
    place = arguments.into.resolve()
    if not fetch(place, arguments.fetch):
        return 1
    program = unpack(place)
    the_machine(program)
    environment = {**os.environ, "FONTCONFIG_FILE": str(font_configuration(place))}
    for label, extra in (("with its sandbox", ()), ("WITHOUT its sandbox, to compare lines only", ("--no-sandbox",))):
        log = place / "browser.log"
        started = time.monotonic()
        try:
            browser = Browser(program, place / "profile", environment, log, *extra)
        except RuntimeError as error:
            text = log.read_text(errors="replace").strip().splitlines()
            fail(f"the browser did not start {label}: {error}")
            for line in text[-6:]:
                say("  the browser wrote: " + line[:300])
            continue
        try:
            say(f"the browser started {label}: {browser.call('Browser.getVersion', top=True)['product']}, {time.monotonic() - started:.2f} s")
            browser.go(page("en", "<h1>Sandbox</h1>"))
            say(f"processes: {json.dumps(sandbox_of(browser))}")
            digest = the_documents(browser)
            say(f"DIGEST of the lines of every document, {label}: {digest}")
        finally:
            browser.close()
        break
    say("RESULT: " + ("as expected" if not failures else f"{len(failures)} failure(s): " + "; ".join(failures)))
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
