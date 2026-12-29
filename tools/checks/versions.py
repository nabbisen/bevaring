"""The pinned versions agree everywhere they are repeated.

`tools/versions.toml` decides. This check compares the files that have to
repeat a version with it.
"""

from __future__ import annotations

import json
import re
import tomllib

from .files import ROOT

WORKFLOWS = ".github/workflows"
# The workflow that installs Node.js, and so has to state its version.
WORKFLOW = f"{WORKFLOWS}/ci.yml"


def load_toml(name: str) -> dict:
    with open(ROOT / name, "rb") as handle:
        return tomllib.load(handle)


def load_jsonc(name: str) -> dict:
    """A JSON file whose comments are whole lines that start with `//`."""
    lines = (ROOT / name).read_text(encoding="utf-8").split("\n")
    return json.loads("\n".join(line for line in lines if not line.lstrip().startswith("//")))


def locked(lock: dict, crate: str) -> list[str]:
    return sorted(package["version"] for package in lock["package"] if package["name"] == crate)


def workflow_findings(name: str, content: str, node: str) -> list[str]:
    """The findings for the Node.js version a workflow states.

    Every version a workflow states is the pinned one, and the workflow
    that installs Node.js states one. That its actions are pinned is the
    business of the workflow check.
    """
    stated = re.findall(r"node-version:\s*[\"']?([^\s\"']+)", content)
    if not stated and name == WORKFLOW:
        return [f"{name}: node-version: expected {node!r}, found None"]
    return [f"{name}: node-version: expected {node!r}, found {actual!r}" for actual in stated if actual != node]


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

    if not (ROOT / WORKFLOW).is_file():
        findings.append(f"{WORKFLOW}: the workflow is missing")
    for workflow in sorted((ROOT / WORKFLOWS).glob("*.y*ml")):
        name = f"{WORKFLOWS}/{workflow.name}"
        findings.extend(workflow_findings(name, workflow.read_text(encoding="utf-8"), pins["node"]["version"]))
    return findings
