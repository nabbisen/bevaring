"""The colours of the stylesheet keep the contrast WCAG 2.2 asks for.

Text on its background needs a ratio of at least 4.5 to 1 (success
criterion 1.4.3); the focus indicator and the borders that carry meaning
need 3 to 1 (1.4.11). Both colour schemes are checked.
"""

from __future__ import annotations

import re

from .files import ROOT

STYLESHEET = ROOT / "public" / "assets" / "app.css"

TEXT_PAIRS = [
    ("fg", "bg"),
    ("fg", "surface"),
    ("muted", "bg"),
    ("muted", "surface"),
    ("link", "bg"),
    ("link", "surface"),
    ("raised-fg", "raised-bg"),
    ("clear-fg", "clear-bg"),
    ("unknown-fg", "unknown-bg"),
    ("stale-fg", "stale-bg"),
]
GRAPHIC_PAIRS = [
    ("focus", "bg"),
    ("focus", "surface"),
    ("border-strong", "bg"),
    ("border-strong", "surface"),
    ("raised-fg", "bg"),
    ("clear-fg", "bg"),
    ("unknown-fg", "bg"),
    ("stale-fg", "bg"),
]
SCHEMES = {"light": ":root {", "dark": "@media (prefers-color-scheme: dark)"}


def luminance(colour: str) -> float:
    channels = [int(colour[index : index + 2], 16) / 255 for index in (1, 3, 5)]
    linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def ratio(first: str, second: str) -> float:
    lighter, darker = sorted((luminance(first), luminance(second)), reverse=True)
    return (lighter + 0.05) / (darker + 0.05)


def variables(css: str, start: str) -> dict[str, str]:
    begin = css.index(start)
    end = css.index("}", begin)
    return dict(re.findall(r"--([a-z-]+):\s*(#[0-9a-fA-F]{6});", css[begin:end]))


def check() -> list[str]:
    findings = []
    css = STYLESHEET.read_text(encoding="utf-8")
    colours = {scheme: variables(css, start) for scheme, start in SCHEMES.items()}
    if set(colours["light"]) != set(colours["dark"]):
        findings.append("public/assets/app.css: the two colour schemes define different variables")
    for scheme, values in colours.items():
        for pairs, minimum in ((TEXT_PAIRS, 4.5), (GRAPHIC_PAIRS, 3.0)):
            for foreground, background in pairs:
                if foreground not in values or background not in values:
                    findings.append(f"public/assets/app.css: {scheme}: --{foreground} or --{background} is missing")
                    continue
                measured = ratio(values[foreground], values[background])
                if measured < minimum:
                    findings.append(
                        f"public/assets/app.css: {scheme}: --{foreground} on --{background} is "
                        f"{measured:.2f} to 1, below {minimum} to 1"
                    )
    # A colour outside the variables would escape this check.
    body = css[css.index("*,") :]
    for colour in sorted(set(re.findall(r"#[0-9a-fA-F]{3,8}\b", body))):
        findings.append(f"public/assets/app.css: the colour {colour} is used outside the variables")
    return findings
