"""Where the capabilities of the access model are created.

A `Principal` says who is asking and which memberships they hold. A
`TenantScope` is the right to act in one tenant. Whoever can make one of
them decides what a request may reach, so the product makes each in exactly
one place:

* a `Principal` in `Principal::from_directory`, which the directory adapter
  calls from one place;
* a `TenantScope` in `Principal::scope_for`.

The compiler keeps every other module from building either, as long as
their fields are private. This check keeps the rest: the fields stay
private, nothing derives a second constructor, the access module builds
each capability in one place, and the constructor of a principal is named
in one other place of the product code, whatever the spelling of the call.
"""

from __future__ import annotations

import re

from .files import is_test_code, relative, rust_sources, text, without_comments

# The module that defines the capabilities.
ACCESS = "crates/core/src/access.rs"
# The one product file that builds a principal.
CALLER = "crates/platform-cloudflare/src/row.rs"
# The constructor of a principal. Any mention of the name counts: a call,
# a call through `Self` or an alias, or the function used as a value.
CONSTRUCTOR = "from_directory"
CAPABILITIES = ("Principal", "TenantScope")
# What a capability may derive. `Default` or a deserializer would be a
# second way to make one.
DERIVES = {"Debug", "Clone", "PartialEq", "Eq"}

_NAME = re.compile(rf"\b{CONSTRUCTOR}\b")
_DERIVE = re.compile(r"^#\[derive\(([^)]*)\)\]")
_STRUCT = re.compile(r"^(?:pub(?:\([a-z]+\))? )?struct (\w+)")
_IMPL = re.compile(r"^impl(?:<[^>]*>)? (?:.+ for )?(\w+)")
# A value is built where the name of the type is followed by a brace, and
# the name is not the type of an `impl` block, the definition itself or,
# after an arrow, the return type of a function.
_BUILT = re.compile(r"(?<!impl )(?<!for )(?<!struct )\b(Principal|TenantScope|Self)\s*\{")


def use_findings(sources: dict[str, str]) -> list[str]:
    """Where the constructor of a principal is named. `sources` maps the
    product files, by name, to their content without comments."""
    findings = []
    for required in (ACCESS, CALLER):
        if required not in sources:
            findings.append(f"{required}: the file is missing; the check cannot see where a principal is built")
    for name, source in sorted(sources.items()):
        count = len(_NAME.findall(source))
        if name == ACCESS:
            if count != 1:
                findings.append(
                    f"{name}: `{CONSTRUCTOR}` is named {count} times; it is defined here once and used nowhere in this module"
                )
        elif name == CALLER:
            if count != 1:
                findings.append(f"{name}: `{CONSTRUCTOR}` is named {count} times; a principal is built here in one place")
        elif count:
            findings.append(f"{name}: `{CONSTRUCTOR}` is named here; only {CALLER} may build a principal")
    return findings


def module_findings(source: str) -> list[str]:
    """What in the access module would be a second way to make a capability.

    `source` is the module without comments, formatted by rustfmt: items
    start in the first column and end with a brace in the first column.
    """
    findings = []
    built = dict.fromkeys(CAPABILITIES, 0)
    defined = set()
    derives: list[str] = []
    inside_struct: str | None = None
    inside_impl: str | None = None
    for line in source.split("\n"):
        derive = _DERIVE.match(line)
        if derive:
            derives += [name.strip() for name in derive.group(1).split(",") if name.strip()]
            continue
        struct = _STRUCT.match(line)
        if struct:
            name = struct.group(1)
            if name in CAPABILITIES:
                defined.add(name)
                extra = sorted(set(derives) - DERIVES)
                if extra:
                    findings.append(
                        f"{ACCESS}: `{name}` derives {', '.join(extra)}; a capability derives only {', '.join(sorted(DERIVES))}"
                    )
                if line.rstrip().endswith("{"):
                    inside_struct = name
                else:
                    findings.append(f"{ACCESS}: `{name}` must be a struct with named, private fields")
            derives = []
            continue
        if line.strip() and not line.startswith("#["):
            derives = []
        if line.startswith("}"):
            inside_struct = inside_impl = None
            continue
        if inside_struct:
            if re.match(r"\s+pub\b", line):
                findings.append(
                    f"{ACCESS}: `{inside_struct}` has a public field ({line.strip().rstrip(',')}); with one, any code could build it"
                )
            continue
        implemented = _IMPL.match(line)
        if implemented:
            inside_impl = None if line.rstrip().endswith("}") else implemented.group(1)
        for match in _BUILT.finditer(line):
            if "->" in line[: match.start()]:
                continue
            name = inside_impl if match.group(1) == "Self" else match.group(1)
            if name in built:
                built[name] += 1
    for name in CAPABILITIES:
        if name not in defined:
            findings.append(f"{ACCESS}: `{name}` is not defined here; the check cannot see how it is built")
        elif built[name] != 1:
            findings.append(
                f"{ACCESS}: a `{name}` is built in {built[name]} places of the module; it is built in exactly one"
            )
    return findings


def check() -> list[str]:
    sources = {}
    for path in rust_sources():
        if not is_test_code(path):
            sources[relative(path)] = without_comments(text(path) or "")
    return use_findings(sources) + module_findings(sources.get(ACCESS, ""))
