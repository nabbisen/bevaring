"""The dependency rules between the crates (ADR 0009).

The direction of dependencies is the architecture. A crate that is not in
the table below fails the check: a new crate is a decision, and the table is
where it is recorded.
"""

from __future__ import annotations

import tomllib

from .files import ROOT, relative

# Crate -> the workspace crates it may depend on.
ALLOWED = {
    "bevaring-core": set(),
    "bevaring-i18n": set(),
    "bevaring-backend": {"bevaring-core"},
    "bevaring-ui": {"bevaring-core", "bevaring-i18n"},
    "bevaring-platform-cloudflare": {"bevaring-core", "bevaring-backend"},
    "bevaring-gateway": {
        "bevaring-core",
        "bevaring-i18n",
        "bevaring-backend",
        "bevaring-ui",
        "bevaring-platform-cloudflare",
    },
}

# External crate -> the only crates that may use it outside tests.
RESERVED = {
    # The rendering framework is known to the user interface only.
    "leptos": {"bevaring-ui"},
    # The platform is known to its adapter and to the Worker entry point.
    "worker": {"bevaring-platform-cloudflare", "bevaring-gateway"},
    # HTTP is known to the gateway only.
    "http": {"bevaring-gateway"},
    # SQLite is linked into tests only.
    "rusqlite": set(),
}

# Inner crate -> every external crate it may use outside tests. These
# crates are the domain and its use cases: they do no input or output, so
# a library that enters them is a decision, and this table records it.
INNER = {
    "bevaring-core": {"thiserror", "time", "uuid"},
    "bevaring-i18n": set(),
    "bevaring-backend": {"thiserror"},
}

INHERITED = ("version", "edition", "rust-version", "license", "authors", "repository", "publish")


def tables(manifest: dict, key: str) -> dict:
    """A dependency table and its per-target variants, merged."""
    merged = dict(manifest.get(key, {}))
    for target in manifest.get("target", {}).values():
        merged.update(target.get(key, {}))
    return merged


def manifest_findings(name: str, manifest: dict) -> list[str]:
    """The findings for the manifest of one crate. `name` is its path."""
    findings = []
    package = manifest.get("package", {})
    crate = package.get("name", "")
    if crate not in ALLOWED:
        return [f"{name}: the crate {crate!r} has no dependency rule; add it deliberately (ADR 0009)"]
    for key in INHERITED:
        if package.get(key) != {"workspace": True}:
            findings.append(f"{name}: `{key}` must be inherited from the workspace")
    if manifest.get("lints") != {"workspace": True}:
        findings.append(f"{name}: the lints must be inherited from the workspace")

    normal = tables(manifest, "dependencies")
    development = tables(manifest, "dev-dependencies")
    build = tables(manifest, "build-dependencies")
    if build:
        findings.append(f"{name}: build dependencies are not used")
    if crate in INNER:
        external = {dependency for dependency in normal if not dependency.startswith("bevaring-")}
        for dependency in sorted(external - INNER[crate]):
            findings.append(
                f"{name}: {crate} is an inner crate and may not use `{dependency}`; "
                "its libraries are decided in the dependency rules (ADR 0009)"
            )
    for table in (normal, development):
        for dependency, value in table.items():
            if not (isinstance(value, dict) and value.get("workspace") is True):
                findings.append(f"{name}: `{dependency}` must use the version of the workspace")
            if dependency.startswith("bevaring-") and dependency not in ALLOWED[crate]:
                findings.append(f"{name}: {crate} must not depend on {dependency}")
    for dependency, users in RESERVED.items():
        if dependency in normal and crate not in users:
            findings.append(f"{name}: {crate} must not depend on `{dependency}`")
    return findings


def check() -> list[str]:
    findings = []
    seen = set()
    for path in sorted((ROOT / "crates").glob("*/Cargo.toml")):
        with open(path, "rb") as handle:
            manifest = tomllib.load(handle)
        seen.add(manifest.get("package", {}).get("name", ""))
        findings.extend(manifest_findings(relative(path), manifest))
    for crate in sorted(set(ALLOWED) - seen):
        findings.append(f"crates/: the crate {crate!r} of the dependency rules does not exist")
    return findings
