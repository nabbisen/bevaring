"""The colours of the stylesheet keep the contrast WCAG 2.2 asks for.

Text on its background needs a ratio of at least 4.5 to 1 (success
criterion 1.4.3); the focus indicator and the borders that carry meaning
need 3 to 1 (1.4.11). Both colour schemes are checked.

The ratios are computed for the colours of the variables, so the check
also holds that no other colour is used. It reads one style of
stylesheet and refuses what leaves it, by the first of these rules:

1. Rules and `@media` blocks, and nothing that the check could read
   otherwise than a browser does.
2. Variables are defined only in the two blocks of the colour schemes, as
   `#rrggbb`, and every `var()` names one that both define.
3. No colour of its own outside those blocks, however it is written.
4. A system colour only where the browser has replaced every colour.
5. The text colour and the background are one variable each, and a rule
   that states both names a pair of `TEXT_PAIRS`.
6. Nothing changes a colour after it is set.

It does not hold that a text stands on the background it is paired with:
a rule that states only the text colour takes its background from an
element around it, and the check does not know the cascade. Nor does it
know a property that changes or sets a colour and is not named here.
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field

from .files import ROOT

STYLESHEET = ROOT / "public" / "assets" / "app.css"

TEXT_PAIRS = [
    ("fg", "bg"),
    ("fg", "surface"),
    ("bg", "fg"),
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

# The condition of the block in which system colours are the right ones.
FORCED_COLOURS = "(forced-colors: active)"

# The named colours of CSS Color Level 4.
NAMED_COLOURS = """
aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet brown
burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan
darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid
darkred darksalmon darkseagreen darkslateblue darkslategray darkslategrey darkturquoise darkviolet
deeppink deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro
ghostwhite gold goldenrod gray green greenyellow grey honeydew hotpink indianred indigo ivory khaki
lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan lightgoldenrodyellow
lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen lightskyblue lightslategray
lightslategrey lightsteelblue lightyellow lime limegreen linen magenta maroon mediumaquamarine
mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue mediumspringgreen mediumturquoise
mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite navy oldlace olive olivedrab
orange orangered orchid palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru
pink plum powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown
seagreen seashell sienna silver skyblue slateblue slategray slategrey snow springgreen steelblue tan
teal thistle tomato turquoise violet wheat white whitesmoke yellow yellowgreen
""".split()

# The system colours of CSS Color Level 4, the deprecated ones among them.
SYSTEM_COLOURS = """
accentcolor accentcolortext activeborder activecaption activetext appworkspace background buttonborder
buttonface buttonhighlight buttonshadow buttontext canvas canvastext captiontext field fieldtext
graytext highlight highlighttext inactiveborder inactivecaption inactivecaptiontext infobackground
infotext linktext mark marktext menu menutext scrollbar selecteditem selecteditemtext threeddarkshadow
threedface threedhighlight threedlightshadow threedshadow visitedtext window windowframe windowtext
""".split()

# Properties that change a colour that another declaration set.
CHANGING_PROPERTIES = {"opacity", "filter", "backdrop-filter", "mix-blend-mode", "background-blend-mode", "all"}
# The one property of one browser, and the one word that begins with `-`.
BROWSER_PROPERTY = "-webkit-text-size-adjust"
BROWSER_WORD = "-apple-system"
FUNCTIONS = {"var", "calc"}

# What a browser takes for space. Python takes more characters for it.
SPACE = " \t\r\n\f"
LINE_BREAKS = "\r\n\f"
VARIABLE_NAME = r"--[a-z][a-z0-9-]*"
ONE_VARIABLE = re.compile(rf"var\(({VARIABLE_NAME})\)")
HEX_COLOUR = re.compile(r"#[0-9a-fA-F]{6}")
UNQUOTED_URL = re.compile(r"url\((?![ \t\r\n\f]*[\"'])", re.IGNORECASE)


@dataclass
class Declaration:
    name: str
    value: str
    line: int


@dataclass
class Rule:
    selector: str
    # The condition of the `@media` block around the rule, or None.
    media: str | None
    declarations: list[Declaration] = field(default_factory=list)
    line: int = 1


# A finding: the number of the rule that is broken, the line, what is wrong.
Finding = tuple[int, int, str]


def bare(css: str) -> tuple[str, list[Finding]]:
    """The stylesheet without its comments and the content of its texts.

    A comment becomes a space and a text becomes `""`, each with the line
    breaks it held, so that lines keep their numbers. What would make a
    browser read the stylesheet otherwise is a finding of rule 1.
    """
    findings: list[Finding] = []
    out: list[str] = []
    at = 0

    def refuse(position: int, what: str) -> None:
        findings.append((1, css.count("\n", 0, position) + 1, what))

    for position, character in enumerate(css):
        if character == "\\":
            refuse(position, "a backslash")

    while at < len(css):
        if css.startswith("/*", at):
            end = css.find("*/", at + 2)
            if end < 0:
                refuse(at, "a comment that does not end")
                end = len(css)
            comment = css[at + 2 : end]
            if '"' in comment or "'" in comment:
                refuse(at, "a quote inside a comment")
            out.append(" " + "\n" * comment.count("\n"))
            at = end + 2
        elif css[at] in "\"'":
            end = css.find(css[at], at + 1)
            if end < 0:
                refuse(at, "a text that does not end")
                end = len(css)
            content = css[at + 1 : end]
            if "/*" in content or "*/" in content:
                refuse(at, "a comment sign between quotes")
            if any(character in content for character in LINE_BREAKS):
                refuse(at, "a line break between quotes")
            out.append('""' + "\n" * content.count("\n"))
            at = end + 1
        else:
            # Without quotes a browser reads `url(…)` in one piece, and what
            # looks like a comment or a text inside it is none.
            url = UNQUOTED_URL.match(css, at)
            if url:
                end = css.find(")", url.end())
                inside = css[url.end() : end if end >= 0 else len(css)]
                if end < 0 or "/*" in inside or any(sign in inside for sign in "\"'(){};"):
                    refuse(at, "a url() without quotes that a browser reads in one piece")
            out.append(css[at])
            at += 1
    return "".join(out), findings


def parse(css: str) -> tuple[list[Rule], list[Finding]]:
    """The rules of a stylesheet, and what of its form rule 1 refuses."""
    source, findings = bare(css)
    rules: list[Rule] = []

    def refuse(line: int, what: str) -> None:
        findings.append((1, line, what))

    # The blocks that are open, the outermost first: ("media", condition),
    # ("rule", Rule) or ("refused", None).
    open_blocks: list[tuple[str, object]] = []
    piece: list[str] = []
    start = line = 1
    depth = 0

    def declaration(rule: Rule, text: str, where: int) -> None:
        name, colon, value = text.partition(":")
        name = name.strip(SPACE)
        if not colon or not re.fullmatch(r"-*[A-Za-z][A-Za-z0-9_-]*", name):
            refuse(where, f"`{text}` is no declaration")
            return
        rule.declarations.append(Declaration(name, value.strip(SPACE), where))

    for character in source:
        if character == "\n":
            line += 1
        if character in "([":
            depth += 1
        elif character in ")]":
            depth -= 1
            if depth < 0:
                refuse(line, "a bracket that closes nothing")
                depth = 0
        if character not in "{};":
            if not piece and character in SPACE:
                continue
            if not piece:
                start = line
            piece.append(character)
            continue

        text = "".join(piece).rstrip(SPACE)
        piece = []
        if depth:
            refuse(line, f"`{character}` inside brackets")
            depth = 0
        kind, content = open_blocks[-1] if open_blocks else ("top", None)

        if character == "{":
            if kind == "refused":
                open_blocks.append(("refused", None))
            elif kind == "rule":
                refuse(start, "a rule inside a rule")
                open_blocks.append(("refused", None))
            elif text.startswith("@"):
                at_media = re.fullmatch(r"@media(?![\w-])(.*)", text, re.DOTALL)
                if kind == "top" and at_media:
                    open_blocks.append(("media", at_media.group(1).strip(SPACE)))
                else:
                    refuse(start, f"`{text.split()[0]}` here; only `@media` around rules")
                    open_blocks.append(("refused", None))
            else:
                rule = Rule(text, content if kind == "media" else None, line=start)
                rules.append(rule)
                open_blocks.append(("rule", rule))
            continue

        # `;` or `}`: what was read before it ends here.
        if text:
            if kind == "rule":
                declaration(content, text, start)
            elif kind != "refused":
                what = f"`{text.split()[0]}`; only `@media` around rules" if text.startswith("@") else f"`{text}`"
                refuse(start, f"outside a rule: {what}")
        if character == "}":
            if open_blocks:
                open_blocks.pop()
            else:
                refuse(line, "`}` closes nothing")
        elif not text and kind != "rule" and kind != "refused":
            refuse(line, "`;` outside a rule")

    if "".join(piece).strip(SPACE):
        refuse(start, "text after the last rule")
    if open_blocks:
        refuse(line, "a block that does not end")
    return rules, findings


def blocks(rules: list[Rule]) -> dict[str, Rule | None]:
    """The two blocks of the colour schemes: the first `:root` of each place."""

    def first(media: str | None) -> Rule | None:
        return next((rule for rule in rules if rule.selector == ":root" and rule.media == media), None)

    dark = SCHEMES["dark"].removeprefix("@media ")
    return {"light": first(None), "dark": first(dark)}


def words(value: str) -> list[str]:
    """The words of a value: runs of letters and `-` that nothing else touches."""
    return [
        run
        for run in re.findall(r"[\w-]+", value)
        if all(character.isalpha() or character == "-" for character in run) and any(map(str.isalpha, run))
    ]


def variable_findings(value: str, defined: set[str]) -> tuple[str, list[str]]:
    """Rule 2 for the `var()` of a value, and the value without their content."""
    wrong = []
    kept = []
    at = 0
    for match in re.finditer(r"(?<![\w-])var\(", value):
        if match.start() < at:
            continue
        depth, end = 1, match.end()
        while end < len(value) and depth:
            depth += {"(": 1, ")": -1}.get(value[end], 0)
            end += 1
        whole = value[match.start() : end]
        named = ONE_VARIABLE.fullmatch(whole)
        if not named or named.group(1) not in defined:
            wrong.append(f"`{whole}` does not name one variable that both colour schemes define")
        kept.append(value[at : match.end()])
        kept.append(")")
        at = end
    kept.append(value[at:])
    return "".join(kept), wrong


def judge(css: str) -> list[Finding]:
    """What rules 1 to 6 refuse in a stylesheet."""
    rules, findings = parse(css)
    schemes = blocks(rules)
    defined = None
    for block in schemes.values():
        names = {d.name for d in block.declarations if d.name.startswith("--")} if block else set()
        defined = names if defined is None else defined & names
    dark = SCHEMES["dark"].removeprefix("@media ")

    for rule in rules:
        is_block = any(rule is block for block in schemes.values())
        if not is_block and rule.selector == ":root" and rule.media in (None, dark):
            findings.append((2, rule.line, "a second `:root` for one colour scheme"))
        text_colours: list[str] = []
        backgrounds: list[str] = []

        for declaration in rule.declarations:
            name, value, line = declaration.name, declaration.value, declaration.line

            def refuse(number: int, what: str) -> None:
                findings.append((number, line, f"`{name}`: {what}"))

            without_variables, wrong = variable_findings(value, defined or set())
            for what in wrong:
                refuse(2, what)
            if is_block:
                if name.startswith("--"):
                    if not (re.fullmatch(VARIABLE_NAME, name) and HEX_COLOUR.fullmatch(value)):
                        refuse(2, "a variable is a lower-case name and a colour `#rrggbb`")
                elif name != "color-scheme":
                    refuse(2, "a block of a colour scheme holds variables and `color-scheme` only")
                continue
            if name.startswith("--"):
                refuse(2, "a variable outside the two blocks of the colour schemes")
                continue

            if "#" in without_variables:
                refuse(3, "a colour written with `#`")
            for function in re.findall(r"([\w-]*)\(", without_variables):
                if function and function not in FUNCTIONS:
                    refuse(3, f"the function `{function}()`")
            for word in words(without_variables):
                if word.lower() in NAMED_COLOURS:
                    refuse(3, f"the named colour `{word}`")
                if word.startswith("-") and word != BROWSER_WORD:
                    refuse(3, f"the word `{word}`")
                if word.lower() in SYSTEM_COLOURS and rule.media != FORCED_COLOURS:
                    refuse(4, f"the system colour `{word}` outside forced colours")

            if name == "color":
                text_colours.append(value)
                if value != "inherit" and not ONE_VARIABLE.fullmatch(value):
                    refuse(5, f"`{value}` is neither one variable nor `inherit`")
            elif name in ("background", "background-color"):
                backgrounds.append(value)
                if value not in ("transparent", "none", "inherit") and not ONE_VARIABLE.fullmatch(value):
                    refuse(5, f"`{value}` is neither one variable nor `transparent`, `none` or `inherit`")

            if name != name.lower():
                refuse(6, "a property is written in lower case")
            elif name in CHANGING_PROPERTIES:
                refuse(6, "it changes a colour after it is set")
            elif name.startswith("-") and name != BROWSER_PROPERTY:
                refuse(6, "a property of one browser")

        where = f"`{rule.selector}`"
        for what, declared in (("the text colour", text_colours), ("the background", backgrounds)):
            if len(declared) > 1:
                findings.append((5, rule.line, f"{where} declares {what} more than once"))
        for text_colour in text_colours:
            for background in backgrounds:
                pair = (ONE_VARIABLE.fullmatch(text_colour), ONE_VARIABLE.fullmatch(background))
                if all(pair):
                    named = tuple(match.group(1).removeprefix("--") for match in pair)
                    if named not in TEXT_PAIRS:
                        findings.append((5, rule.line, f"{where}: {named} is not a pair of the list of text pairs"))
    return findings


def luminance(colour: str) -> float:
    channels = [int(colour[index : index + 2], 16) / 255 for index in (1, 3, 5)]
    linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def ratio(first: str, second: str) -> float:
    lighter, darker = sorted((luminance(first), luminance(second)), reverse=True)
    return (lighter + 0.05) / (darker + 0.05)


def variables(css: str, start: str) -> dict[str, str]:
    """The colours of one scheme, named as `SCHEMES` names where they stand."""
    scheme = next(name for name, place in SCHEMES.items() if place == start)
    block = blocks(parse(css)[0])[scheme]
    return {
        declaration.name.removeprefix("--"): declaration.value
        for declaration in (block.declarations if block else [])
        if declaration.name.startswith("--") and HEX_COLOUR.fullmatch(declaration.value)
    }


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
    for number, line, what in sorted(judge(css), key=lambda finding: (finding[1], finding[0])):
        findings.append(f"public/assets/app.css:{line}: rule {number}: {what}")
    return findings
