"""The pinned versions agree everywhere they are repeated.

`tools/versions.toml` decides. This check compares the files that have to
repeat a version with it.
"""

from __future__ import annotations

import json
import re
import tomllib

from .files import ROOT

WORKFLOW = ".github/workflows/ci.yml"


def load_toml(name: str) -> dict:
    with open(ROOT / name, "rb") as handle:
        return tomllib.load(handle)


def load_jsonc(name: str) -> dict:
    """A JSON file whose comments are whole lines that start with `//`."""
    lines = (ROOT / name).read_text(encoding="utf-8").split("\n")
    return json.loads("\n".join(line for line in lines if not line.lstrip().startswith("//")))


def locked(lock: dict, crate: str) -> list[str]:
    return sorted(package["version"] for package in lock["package"] if package["name"] == crate)


def workflow_findings(content: str, node: str) -> list[str]:
    """The findings for the text of the continuous integration workflow."""
    findings = []
    stated = re.search(r"node-version:\s*\"?([0-9.]+)\"?", content)
    actual = stated.group(1) if stated else None
    if actual != node:
        findings.append(f"{WORKFLOW}: node-version: expected {node!r}, found {actual!r}")
    for uses in re.findall(r"uses:\s*(\S+)", content):
        if not re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", uses):
            findings.append(f"{WORKFLOW}: `{uses}` is not pinned by a full commit hash")
    return findings


def check() -> list[str]:
    findings = []

    def same(actual, expected, what: str) -> None:
        if actual != expected:
            findings.append(f"{what}: expected {expected!r}, found {actual!r}")

    pins = load_toml("tools/versions.toml")
    rust = pins["rust"]["toolchain"]
    cloudflare = pins["cloudflare"]

    same(load_toml("rust-toolchain.toml")["toolchain"]["channel"], rust, "rust-toolchain.toml: channel")
    workspace = load_toml("Cargo.toml")["workspace"]
    same(workspace["package"]["rust-version"], ".".join(rust.split(".")[:2]), "Cargo.toml: rust-version")
    dependencies = workspace["dependencies"]
    same(dependencies["worker"]["version"], f"={cloudflare['worker']}", "Cargo.toml: worker")
    same(dependencies["leptos"]["version"], f"={pins['leptos']['leptos']}", "Cargo.toml: leptos")

    lock = load_toml("Cargo.lock")
    same(locked(lock, "worker"), [cloudflare["worker"]], "Cargo.lock: worker")
    same(locked(lock, "leptos"), [pins["leptos"]["leptos"]], "Cargo.lock: leptos")

    package = json.loads((ROOT / "package.json").read_text(encoding="utf-8"))
    same(package["devDependencies"]["wrangler"], cloudflare["wrangler"], "package.json: wrangler")
    package_lock = json.loads((ROOT / "package-lock.json").read_text(encoding="utf-8"))
    same(
        package_lock["packages"]["node_modules/wrangler"]["version"],
        cloudflare["wrangler"],
        "package-lock.json: wrangler",
    )

    wrangler = load_jsonc("wrangler.jsonc")
    same(wrangler["compatibility_date"], cloudflare["compatibility-date"], "wrangler.jsonc: compatibility_date")

    workflow = ROOT / WORKFLOW
    if not workflow.is_file():
        findings.append(f"{WORKFLOW}: the workflow is missing")
    else:
        findings.extend(workflow_findings(workflow.read_text(encoding="utf-8"), pins["node"]["version"]))
    return findings
