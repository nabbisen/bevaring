"""The trial of RFC 004: documents of its own. Some are sound; each of the others has one defect."""

from __future__ import annotations

import base64
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = (ROOT / "public/assets/app.css").read_text(encoding="utf-8")
# The rule that unit 002-04 of RFC 002 adds to the stylesheet.
RULE = "h1, h2, h3, .environment { word-break: auto-phrase; }"


def page(language: str, body: str, extra: str = "") -> str:
    html = f'<!doctype html><html lang="{language}"><meta charset="utf-8"><style>{CSS}\n{extra}</style><body><main>{body}</main></body></html>'
    return "data:text/html;charset=utf-8;base64," + base64.b64encode(html.encode()).decode()


TABLE = '<div class="table-wrap" role="region" aria-label="Accounts" tabindex="0"><table><thead><tr><th>Organization</th><th>Responsible</th><th>Delivered</th><th>Condition</th></tr></thead><tbody><tr><th>Sorano Logistics</th><td>Mika Sato</td><td>2026-12-30</td><td>Attention</td></tr></tbody></table></div>'
CASES = [
    # (name, language, body, extra style, spacing, the rules that must be found)
    ("sound: English page", "en", '<h1>Sign in to this demonstration environment</h1><p>internationalization high-priority cases and more text that wraps over lines</p>' + TABLE, RULE, False, []),
    ("sound: Japanese page", "ja", '<h1>このデモ環境にサインイン</h1><h2>シグナル:未解決の高優先度サポート案件</h2><div class="environment"><p>デモ用の環境です。ここでのサインインはデモ用であり、実際のサービスのようにはデータを保護しません。</p></div>', RULE, False, []),
    ("sound: the identifier of a rule, longer than its line", "en", '<section class="signal"><p class="meta">Rule support.unresolved_high_priority_increase (version 1)</p></section>', RULE, False, []),
    ("sound: the reference of an error, monospaced, with text spacing", "en", '<p>Reference <span class="reference">rule.support.open_high_priority_and_more_of_it</span></p>', RULE, True, []),
    ("sound: a long name in a heading", "en", '<h1>Sorano-Logistics-International-Holdings Kabushikigaisha</h1>', RULE, False, []),
    ("sound: a heading with a smaller part", "ja", '<h1>このデモ環境に<span class="status">確認</span>サインイン</h1>', RULE, False, []),
    ("sound: a heading in a row with another thing", "ja", '<div style="display:flex;gap:1rem"><h2>このフォームは古くなっています</h2><p>横</p></div>', RULE, False, []),
    ("sound: a line of one letter between two lines", "en", '<p style="width:6ch">night a night a night</p>', RULE, False, []),
    ("sound: a label that is a row, with words of its own beside an element", "en", '<label style="display:flex;flex-wrap:wrap;gap:0.5rem"><span>Required</span> The name of the source as the people of your team know it and say it</label>', RULE, False, []),
    ("sound: a field with a value longer than the field, and a text area", "en", '<p><input type="text" value="A value that is much longer than the field that holds it in this window"></p><p><textarea rows="2" cols="20" wrap="off">A line that is much longer than the area that holds it in this window</textarea></p>', RULE, False, []),
    ("sound: a Japanese table in its region", "ja", TABLE.replace("Organization", "組織").replace("Responsible", "担当者").replace("Delivered", "受信日").replace("Condition", "お客様の部署").replace("Mika Sato", "佐藤美香").replace("Attention", "物流管理部"), RULE, False, []),
    ("L1: a bar that is fixed and wider than the window", "en", '<div style="position:fixed;top:0;left:0;width:600px;white-space:nowrap;text-align:right">A bar whose end nobody can reach</div><p>Text</p>', RULE, False, ["L1"]),
    ("L1: a region without a name", "en", TABLE.replace(' aria-label="Accounts"', ' aria-labelledby="nothing"'), RULE, False, ["L1"]),
    ("L2: a word broken in a first heading", "en", '<div style="display:flex"><h1>Sign in to this demonstration environment</h1><p style="flex:none;width:200px">Beside it</p></div>', RULE + " body { overflow-wrap: anywhere; }", False, ["L2"]),
    ("L2: a word broken in a second heading", "en", '<div style="display:flex"><h2>Sign in to this demonstration environment</h2><p style="flex:none;width:200px">Beside it</p></div>', RULE + " body { overflow-wrap: anywhere; }", False, ["L2"]),
    ("L2: a Japanese table whose columns shrink", "ja", TABLE.replace("Organization", "組織").replace("Responsible", "担当者").replace("Delivered", "受信日").replace("Condition", "お客様の部署").replace("Mika Sato", "佐藤美香").replace("Attention", "物流管理部").replace("Sorano Logistics", "空野物流株式会社").replace("2026-12-30", "十二月三十日"), RULE + " body { overflow-wrap: anywhere; }", False, ["L2"]),
    ("L3: a part of a line that asks for phrases and holds one that is too long", "ja", '<p><span style="word-break:auto-phrase">サインアウトしています</span></p>', RULE + " p { font-size: 1.75rem; }", False, ["L3"]),
    ("L1: an element wider than the window", "en", '<h1>Fine</h1><div style="width:400px">wide</div>', RULE, False, ["L1"]),
    ("L1: text cut by its box", "en", '<p style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis">A sentence that is much too long to be read in a window this narrow</p>', RULE, False, ["L1"]),
    ("L1: a fixed box inside a box that hides what sticks out", "en", '<div style="overflow:hidden"><div style="width:600px">A sentence in a box of six hundred pixels</div></div>', RULE, False, ["L1"]),
    ("L2: words broken between letters", "en", '<p style="word-break:break-all">internationalization internationalization internationalization</p>', RULE, False, ["L2"]),
    ("L2: columns that shrink and break their headings (Run 5)", "en", TABLE, RULE + " body { overflow-wrap: anywhere; }", False, ["L2"]),
    ("L2: an accented word", "en", '<p style="word-break:break-all">A café café café café café café café café café café café café</p>', RULE, False, ["L2"]),
    ("L2: a word of two elements", "en", '<p style="word-break:break-all">Some words and <b>inter</b>nal <b>inter</b>nal <b>inter</b>nal <b>inter</b>nal <b>inter</b>nal</p>', RULE, False, ["L2"]),
    ("L2: a number", "en", '<p style="word-break:break-all;width:14ch">The sum is 1,234,567 yen</p>', RULE, False, ["L2"]),
    ("sound: a number longer than its line", "en", '<p style="width:8ch">Sum 1,234,567,890 yen</p>', RULE, False, []),
    ("L1: a table without a region", "en", TABLE.replace(' role="region" aria-label="Accounts" tabindex="0"', ''), RULE, False, ["L1"]),
    ("L3: a heading without the rule", "ja", '<h1>このデモ環境にサインイン</h1>', "", False, ["L3"]),
    ("L3: a heading without the rule that fits in one line", "ja", '<h1>サインイン</h1>', "", False, ["L3"]),
    ("L3: a part of a heading without the rule", "ja", '<h1>このデモ環境に<span style="word-break:normal">サインインしてください</span></h1>', RULE, False, ["L3"]),
    ("L3: a phrase longer than its line", "ja", '<h1>サインアウトしています</h1>', RULE, False, ["L3"]),
    ("L3: a phrase longer than its line, broken where a dictionary has a word", "ja", '<h1>高優先度サポート案件を確認</h1>', RULE, False, ["L3"]),
]
