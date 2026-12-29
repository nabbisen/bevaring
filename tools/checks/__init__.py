"""Policy checks: rules of the project that a compiler cannot enforce.

Each module has a `check()` function that returns a list of findings, one
line each. An empty list means the rule holds. The checks read files only;
they compile and start nothing, and use only the standard library.

    python3 -B tools/gate.py policy
"""

from __future__ import annotations

from . import book, capabilities, contrast, dependencies, hygiene, layout, links, printing, rfcs, sql, versions, workflows

# Name -> module, in the order they are reported.
ALL = {
    "layout": layout,
    "dependencies": dependencies,
    "capabilities": capabilities,
    "sql": sql,
    "printing": printing,
    "versions": versions,
    "workflows": workflows,
    "hygiene": hygiene,
    "contrast": contrast,
    "book": book,
    "links": links,
    "rfcs": rfcs,
}


def run() -> list[str]:
    """Run every check. Returns the findings, each prefixed with its check."""
    from . import selftest

    # A check that is broken itself must not report that all is well.
    findings = [f"selftest: {finding}" for finding in selftest.run()]
    for name, module in ALL.items():
        findings.extend(f"{name}: {finding}" for finding in module.check())
    return findings
