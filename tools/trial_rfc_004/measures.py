"""The trial of RFC 004: the measures L1 to L3, as the browser is asked for them."""
MEASURES = r"""
(() => {
  const JAPANESE = /[\u3040-\u30ff\u3400-\u9fff]/;
  const inline = (e) => { const d = getComputedStyle(e).display; return (d.startsWith('inline') && !/^inline-(block|flex|grid|table)/.test(d)) || d === 'contents' || d.startsWith('ruby'); };
  const blockOf = (node) => { let e = node.parentElement; while (e && inline(e)) e = e.parentElement; return e; };
  const ownNodes = (block) => { const nodes = []; const w = document.createTreeWalker(block, NodeFilter.SHOW_TEXT);
    for (let n; (n = w.nextNode());) { if (n.parentElement.closest('rt, rp')) continue; if (blockOf(n) === block) nodes.push(n); } return nodes; };
  const chars = (nodes) => { const out = []; let offset = 0;
    for (const n of nodes) { for (let i = 0; i < n.data.length; i++) { const r = document.createRange(); r.setStart(n, i); r.setEnd(n, i + 1);
        const rect = r.getClientRects()[0]; if (rect && rect.width > 0) out.push({at: offset + i, rect}); } offset += n.data.length; } return out; };
  const starts = (drawn) => { const found = []; for (let k = 1; k < drawn.length; k++) {
      if (drawn[k].rect.top + drawn[k].rect.height / 2 > drawn[k - 1].rect.bottom) found.push(drawn[k].at); } return found; };
  const text = (nodes) => nodes.map((n) => n.data).join('');
  const room = (e) => { while (inline(e)) e = e.parentElement; const cs = getComputedStyle(e); const box = e.getBoundingClientRect();
    return {left: box.left + parseFloat(cs.borderLeftWidth) + parseFloat(cs.paddingLeft), right: box.right - parseFloat(cs.borderRightWidth) - parseFloat(cs.paddingRight)}; };
  const soften = (e) => { e.style.overflowWrap = 'normal'; if (/^break-/.test(getComputedStyle(e).wordBreak)) e.style.wordBreak = 'normal'; };
  const findings = [];

  // L1. Nothing scrolls or is cut sideways but a region that is made for it.
  const root = document.documentElement;
  if (root.scrollWidth > root.clientWidth) findings.push({rule: 'L1', what: 'the page scrolls sideways', page: root.scrollWidth, window: root.clientWidth});
  const named = (e) => (e.getAttribute('aria-label') || '').trim() || (e.getAttribute('aria-labelledby') || '').split(/\s+/).some((id) => id && document.getElementById(id) && document.getElementById(id).textContent.trim());
  const region = (e) => e.getAttribute('role') === 'region' && e.getAttribute('tabindex') === '0' && named(e) && /auto|scroll/.test(getComputedStyle(e).overflowX);
  for (const e of document.body.querySelectorAll('*')) {
    if (e.matches('input, textarea, select') || e.clientWidth === 0 || e.scrollWidth <= e.clientWidth) continue;
    const cs = getComputedStyle(e);
    if (region(e)) continue;
    findings.push({rule: 'L1', what: cs.overflowX === 'visible' ? 'content sticks out of its box' : 'content is cut or scrolls in a box that is no region',
                   box: e.tagName.toLowerCase() + (e.className ? '.' + e.className : ''), content: e.scrollWidth, width: e.clientWidth, text: e.textContent.trim().slice(0, 30)});
  }

  { const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); const width = root.clientWidth;
    for (let n; (n = w.nextNode());) { if (!n.data.trim()) continue; let inside = false; for (let e = n.parentElement; e; e = e.parentElement) if (region(e) || e.matches('input, textarea, select')) { inside = true; break; }
      if (inside) continue; const r = document.createRange(); r.selectNodeContents(n);
      for (const rect of r.getClientRects()) if (rect.width > 0 && (rect.right > width + 0.5 || rect.left < -0.5)) { findings.push({rule: 'L1', what: 'text lies outside the window', text: n.data.trim().slice(0, 30), from: Math.round(rect.left), to: Math.round(rect.right)}); break; } } }
  // L2. A line ends inside text that the rules of the language keep whole
  // only where that text does not fit its line.
  const blocks = new Set(); { const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    for (let n; (n = w.nextNode());) if (n.data.trim()) { const b = blockOf(n); if (b) blocks.add(b); } }
  const suspects = [];
  for (const block of blocks) {
    const nodes = ownNodes(block); const real = starts(chars(nodes)); if (!real.length) continue;
    const probe = document.createElement('div');
    for (const child of block.childNodes) if (child.nodeType === 3 || (child.nodeType === 1 && inline(child))) probe.append(child.cloneNode(true));
    probe.style.cssText = 'position:absolute;visibility:hidden;left:0;top:0;width:0;min-width:0;padding:0;border:0;margin:0;display:block;';
    block.append(probe); soften(probe); for (const e of probe.querySelectorAll('*')) soften(e);
    const copied = ownNodes(probe); const all = text(nodes);
    if (text(copied) !== all) { probe.remove(); findings.push({rule: 'L2', what: 'the measure cannot read this block', text: all.trim().slice(0, 40)}); continue; }
    const may = new Set(starts(chars(copied))); probe.remove();
    const sorted = [...may].sort((a, b) => a - b);
    for (const p of real) { if (may.has(p)) continue;
      const a = Math.max(0, ...sorted.filter((o) => o < p)); const later = sorted.filter((o) => o > p); const b = later.length ? later[0] : all.length;
      suspects.push({block, nodes, a, b, p, whole: all.slice(a, b).trim(), at: all.slice(Math.max(a, p - 8), p) + ' / ' + all.slice(p, Math.min(b, p + 8))}); }
  }
  if (suspects.length) {
    // The page as it would be if nothing could be broken inside such text.
    const sheet = new CSSStyleSheet(); sheet.replaceSync('*, *::before, *::after { overflow-wrap: normal !important; }');
    const kept = []; for (const e of document.body.querySelectorAll('*')) if (/^break-/.test(getComputedStyle(e).wordBreak)) { kept.push([e, e.style.wordBreak]); e.style.wordBreak = 'normal'; }
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    for (const s of suspects) { const drawn = chars(s.nodes).filter((c) => c.at >= s.a && c.at < s.b);
      const right = Math.max(...drawn.map((c) => c.rect.right)); const edge = room(s.block).right;
      s.fits = right <= edge + 0.01; s.sticks_out_by = Math.round((right - edge) * 10) / 10; }
    document.adoptedStyleSheets = document.adoptedStyleSheets.filter((x) => x !== sheet);
    for (const [e, v] of kept) e.style.wordBreak = v;
    for (const s of suspects) (s.fits ? findings : excused).push({rule: 'L2', what: s.fits ? 'broken although it fits its line' : 'does not fit its line', text: s.whole.slice(0, 60), broken: s.at, by: s.sticks_out_by});
  }

  // L3. Where the stylesheet asks for phrases, every phrase fits its line; and it asks for them in every heading.
  for (const h of document.body.querySelectorAll('h1, h2, h3, h4, h5, h6')) for (const e of [h, ...h.querySelectorAll('*')])
    if (getComputedStyle(e).wordBreak !== 'auto-phrase') { findings.push({rule: 'L3', what: 'a heading does not ask for phrases', text: h.textContent.trim().slice(0, 30), on: e.tagName.toLowerCase()}); break; }
  for (const e of document.body.querySelectorAll('*')) {
    if (getComputedStyle(e).wordBreak !== 'auto-phrase' || (e.parentElement && getComputedStyle(e.parentElement).wordBreak === 'auto-phrase')) continue;
    if (!JAPANESE.test(e.textContent) || !SPACING_AS_THE_STYLESHEET) continue;
    const probe = e.cloneNode(true); probe.style.cssText += ';position:absolute;visibility:hidden;left:0;top:0;width:min-content;padding:0;border:0;margin:0;overflow-wrap:normal;word-break:auto-phrase;';
    e.after(probe); const phrases = probe.getBoundingClientRect().width;
    probe.style.wordBreak = 'normal'; for (const d of probe.querySelectorAll('*')) d.style.wordBreak = 'normal'; const without = probe.getBoundingClientRect().width; probe.remove();
    const has = room(e).right - room(e).left;
    if (phrases > has + 0.01 && without <= has + 0.01) findings.push({rule: 'L3', what: 'a phrase does not fit its line', text: e.textContent.trim().slice(0, 30), phrase: Math.round(phrases), room: Math.round(has)});
  }
  const lines = []; for (const block of blocks) { const nodes = ownNodes(block); const all = text(nodes); const at = starts(chars(nodes)); const cut = [0, ...at, all.length]; lines.push(cut.slice(1).map((end, k) => all.slice(cut[k], end).trim())); }
  return {findings, excused, lang: root.lang, lines};
})()
"""
MEASURES = MEASURES.replace("const findings = [];", "const findings = []; const excused = [];")
SPACING = "* { line-height: 1.5 !important; letter-spacing: 0.12em !important; word-spacing: 0.16em !important; } p { margin-bottom: 2em !important; }"

def measures(spacing: bool) -> str:
    return MEASURES.replace("SPACING_AS_THE_STYLESHEET", "false" if spacing else "true")
