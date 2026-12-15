"""Build study 0002's review page: python3 review.py OUT_DIR -> OUT_DIR/resolution.html

The same render at 32, 48, 64 and 96 px per tile, drawn at the same size on screen. Each view is composed at
its native resolution (ground, shadow, sprites) and then scaled as one image into a canvas sized in device
pixels: nearest neighbour when enlarging, smoothed when shrinking.
"""
import base64
import json
import os
import sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', '0001_faction_identity'))
from meta import VARIANT_META  # noqa: E402

RESOLUTIONS = [32, 48, 64, 96]
FACTIONS = [('gdo', 'GDO', 'Raptor'), ('syndicate', 'Syndicate', 'Assault Bike'),
            ('cults', 'Cults', 'Seeker'), ('colonists', 'Colonists', 'Lancer')]


def uri(path):
    with open(path, 'rb') as f:
        return 'data:image/png;base64,' + base64.b64encode(f.read()).decode()


def crop_box(sheets, keys):
    """Union of every 32 px frame's non-empty pixels (shadow included), plus a margin; even, so it scales by 1.5."""
    x0, y0, x1, y1 = 56, 56, 0, 0
    for key in keys:
        for team in ('blue', 'red'):
            a = np.asarray(Image.open(os.path.join(sheets, f'{key}_{team}_32.png')))[..., 3]
            for i in range(8):
                ys, xs = np.nonzero(a[:, i * 56:(i + 1) * 56])
                x0, y0 = min(x0, xs.min()), min(y0, ys.min())
                x1, y1 = max(x1, xs.max() + 1), max(y1, ys.max() + 1)
    x0, y0 = max(0, (x0 - 3) // 2 * 2), max(0, (y0 - 3) // 2 * 2)
    x1, y1 = min(56, (x1 + 4) // 2 * 2), min(56, (y1 + 4) // 2 * 2)
    return {'x': int(x0), 'y': int(y0), 'w': int(x1 - x0), 'h': int(y1 - y0)}


def main(out):
    sheets = os.path.join(out, 'sheets')
    keys = [f'{f}_{s}' for f, _, s, _, _ in VARIANT_META]
    data = {k: {t: {r: uri(os.path.join(sheets, f'{k}_{t}_{r}.png')) for r in RESOLUTIONS}
                for t in ('blue', 'red')} for k in keys}
    meta = {f'{f}_{s}': {'faction': f, 'style': s, 'title': t} for f, _, s, t, _ in VARIANT_META}
    crop = crop_box(sheets, keys)
    fnames = {f: n for f, n, _ in FACTIONS}

    chips = ''.join(
        f'<div class="chipgroup" role="group" aria-label="{n}"><span>{n}</span>'
        + ''.join(f'<button type="button" data-v="{f}_{s}" title="{meta[f"{f}_{s}"]["title"]}" '
                  f'aria-pressed="{str(f == "gdo" and s == "A").lower()}">{s}</button>' for s in 'ABC')
        + '</div>' for f, n, _ in FACTIONS)
    cmp_cards = ''.join(
        f'<figure class="rescard"><figcaption><b>{r} px</b> per tile{" <em>today</em>" if r == 32 else ""}'
        f'<span class="factor" data-factor="{r}"></span></figcaption>'
        f'<div class="cv"><canvas data-cmp="{r}" role="img" aria-label="Selected vehicle at {r} px per tile"></canvas></div></figure>'
        for r in RESOLUTIONS)
    head = '<div></div>' + ''.join(f'<div class="colhead">{n} <span>{v}</span></div>' for _, n, v in FACTIONS)
    rows = ''.join(
        f'<div class="rowlabel">{s}</div>' + ''.join(
            f'<figure class="cell"><div class="cv"><canvas data-line="{f}_{s}" role="img" '
            f'aria-label="{fnames[f]} {s}"></canvas></div><figcaption>{meta[f"{f}_{s}"]["title"]}</figcaption></figure>'
            for f, _, _ in FACTIONS) for s in 'ABC')
    res_buttons = ''.join(f'<button type="button" data-lr="{r}" aria-pressed="{str(r == 64).lower()}">{r}</button>'
                          for r in RESOLUTIONS)

    def factors(w):
        t = w / 28
        return ''.join(f'<td>{t / r:.2f}×</td>' for r in RESOLUTIONS)

    html = f'''<title>Resolution Study</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* Layout: a review sheet. Four resolutions of one vehicle side by side, then all twelve at a chosen resolution,
   then what each resolution costs. Canvases are sized in device pixels so the scaling is exact. */
:root {{
  --bg: #eef0ee; --panel: #ffffff; --fg: #1d2321; --muted: #5d6763; --line: #d3d8d5; --accent: #2b6f62; --warn: #b4432e;
  --display: "Chakra Petch", "Segoe UI", system-ui, sans-serif;
  --body: "IBM Plex Sans", "Segoe UI", system-ui, sans-serif;
  --mono: "IBM Plex Mono", ui-monospace, "SFMono-Regular", monospace;
}}
@media (prefers-color-scheme: dark) {{ :root:not([data-theme="light"]) {{
  --bg: #151a19; --panel: #1d2422; --fg: #e3e8e5; --muted: #98a39e; --line: #2e3835; --accent: #6cc3b0; --warn: #ec8a72; color-scheme: dark }} }}
:root[data-theme="dark"] {{ --bg: #151a19; --panel: #1d2422; --fg: #e3e8e5; --muted: #98a39e; --line: #2e3835; --accent: #6cc3b0; --warn: #ec8a72; color-scheme: dark }}
body {{ background: var(--bg); color: var(--fg); font-family: var(--body); line-height: 1.5; margin: 0;
  padding-left: max(16px, env(safe-area-inset-left, 0px)); padding-right: max(16px, env(safe-area-inset-right, 0px)); padding-block: 24px 64px }}
main {{ max-width: 1320px; margin: 0 auto; display: grid; gap: 36px }}
h1, h2 {{ font-family: var(--display); font-weight: 600; text-wrap: balance; margin: 0; letter-spacing: .01em }}
h1 {{ font-size: 1.9rem }} h2 {{ font-size: 1.4rem }}
h2 span {{ color: var(--muted); font-weight: 500 }}
p {{ margin: 0; max-width: 72ch }}
.intro {{ display: grid; gap: 10px }}
.ask {{ border-left: 3px solid var(--accent); padding: 4px 0 4px 12px }}
.controls {{ display: flex; flex-wrap: wrap; gap: 12px 16px; align-items: center; position: sticky; top: env(safe-area-inset-top, 0px); z-index: 5;
  background: var(--bg); padding-block: 10px; border-bottom: 1px solid var(--line) }}
body::before {{ content: ""; position: fixed; inset: 0 0 auto; height: env(safe-area-inset-top, 0px); z-index: 10; background: var(--bg) }}
.seg, .chipgroup {{ display: inline-flex; border: 1px solid var(--line); border-radius: 6px; overflow: hidden }}
.seg span, .chipgroup span {{ font: 500 .75rem var(--mono); text-transform: uppercase; letter-spacing: .06em; color: var(--muted); padding: 6px 8px; align-self: center }}
button {{ font: 500 .85rem var(--body); color: var(--fg); background: var(--panel); border: 0; border-left: 1px solid var(--line); padding: 6px 12px; cursor: pointer; min-height: 32px }}
button[aria-pressed="true"] {{ background: var(--accent); color: var(--bg) }}
button:focus-visible {{ outline: 2px solid var(--accent); outline-offset: -2px }}
.hint {{ font: .8rem var(--mono); color: var(--muted) }}
section {{ display: grid; gap: 14px; min-width: 0 }}
.chips {{ display: flex; flex-wrap: wrap; gap: 8px }}
.vtitle {{ color: var(--muted) }} .vtitle b {{ color: var(--fg) }}
.cmp {{ display: flex; flex-wrap: wrap; gap: 12px }}
.rescard {{ max-width: 100% }}
.rescard, .cell {{ margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; overflow: hidden; display: grid; align-content: start }}
.rescard figcaption {{ padding: 8px 12px; display: flex; gap: 8px; align-items: baseline; flex-wrap: wrap }}
.rescard figcaption b {{ font: 600 1.05rem var(--display) }}
.rescard em {{ font: 500 .7rem var(--mono); font-style: normal; text-transform: uppercase; letter-spacing: .06em; color: var(--accent) }}
.factor {{ font: .8rem var(--mono); color: var(--muted); margin-left: auto }}
.cv {{ line-height: 0; overflow-x: auto; max-width: 100% }}
canvas {{ display: block }}
.lineup {{ overflow-x: auto }}
.grid {{ display: grid; grid-template-columns: 28px repeat(4, max-content); gap: 8px; width: max-content }}
.colhead {{ font: 600 .95rem var(--display) }} .colhead span {{ color: var(--muted); font-weight: 500 }}
.rowlabel {{ font: 600 1.2rem var(--display); color: var(--muted); align-self: center; text-align: center }}
.cell figcaption {{ padding: 6px 10px; font-size: .85rem; color: var(--muted) }}
table {{ border-collapse: collapse; font-size: .9rem; min-width: 520px }}
.tablewrap {{ overflow-x: auto }}
th, td {{ border-bottom: 1px solid var(--line); padding: 6px 12px; text-align: right; font-variant-numeric: tabular-nums }}
th:first-child, td:first-child {{ text-align: left; color: var(--muted) }}
thead th {{ font: 600 .9rem var(--display) }}
td.low {{ color: var(--warn) }}
ul {{ margin: 0; padding-left: 20px; display: grid; gap: 6px; max-width: 80ch }}
footer {{ color: var(--muted); font-size: .85rem; display: grid; gap: 6px; border-top: 1px solid var(--line); padding-top: 16px }}
code {{ font-family: var(--mono); font-size: .85em }}
</style>
<main>
  <div class="intro">
    <h1>Resolution Study</h1>
    <p>The game draws <b>32 pixels per tile</b> today. Below, the same twelve block-outs from the faction study, cut down from one render to 32, 48, 64 and 96 pixels per tile and drawn at the <b>same size on screen</b>, so only the pixel count changes.</p>
    <p><b>In game</b> sizes them as the game would full-screen on this monitor (it always shows 28 tiles across). <b>Close-up</b> enlarges everything to 192 px per tile, to see the pixels.</p>
    <p class="ask"><b>To answer:</b> keep 32, or move to 48, 64 or 96 pixels per tile.</p>
  </div>
  <div class="controls" role="toolbar" aria-label="View options">
    <div class="seg" role="group" aria-label="Size"><span>Size</span>
      <button type="button" data-mode="game" aria-pressed="true">In game</button>
      <button type="button" data-mode="close" aria-pressed="false">Close-up</button></div>
    <div class="seg" role="group" aria-label="Ground"><span>Ground</span>
      <button type="button" data-g="dirt" aria-pressed="true">Dirt</button>
      <button type="button" data-g="grass" aria-pressed="false">Grass</button>
      <button type="button" data-g="rock" aria-pressed="false">Rock</button></div>
    <div class="seg" role="group" aria-label="Turn"><span>Turn</span>
      <button type="button" data-turn="1" aria-label="Turn left">⟲</button>
      <button type="button" data-turn="-1" aria-label="Turn right">⟳</button></div>
    <span class="hint" id="tilehint"></span>
  </div>
  <section aria-labelledby="h-cmp">
    <h2 id="h-cmp">Side by side <span>one vehicle, four resolutions</span></h2>
    <div class="chips">{chips}</div>
    <p class="vtitle" id="vtitle"></p>
    <div class="cmp">{cmp_cards}</div>
  </section>
  <section aria-labelledby="h-line">
    <h2 id="h-line">All twelve <span>at one resolution</span></h2>
    <div class="controls-inline"><div class="seg" role="group" aria-label="Line-up resolution"><span>Px per tile</span>{res_buttons}</div></div>
    <div class="lineup"><div class="grid">{head}{rows}</div></div>
  </section>
  <section aria-labelledby="h-cost">
    <h2 id="h-cost">What changes</h2>
    <div class="tablewrap"><table>
      <thead><tr><th>Pixels per tile</th>{''.join(f'<th>{r}{" (today)" if r == 32 else ""}</th>' for r in RESOLUTIONS)}</tr></thead>
      <tbody>
        <tr><td>Art pixel on a 1920 screen</td>{factors(1920).replace('<td>0.', '<td class="low">0.')}</tr>
        <tr><td>Art pixel on a 2560 screen</td>{factors(2560).replace('<td>0.', '<td class="low">0.')}</tr>
        <tr><td>Art pixel on a 3840 screen</td>{factors(3840)}</tr>
        <tr><td>Infantry across</td>{''.join(f'<td>{12 * r // 32}–{18 * r // 32} px</td>' for r in RESOLUTIONS)}</tr>
        <tr><td>Vehicles across</td>{''.join(f'<td>{24 * r // 32}–{40 * r // 32} px</td>' for r in RESOLUTIONS)}</tr>
        <tr><td>Sprite memory and render time</td>{''.join(f'<td>{(r / 32) ** 2:g}×</td>' for r in RESOLUTIONS)}</tr>
      </tbody></table></div>
    <ul>
      <li><b>The pixel look.</b> Where an art pixel covers about 2 screen pixels or more, the pixels show, as in StarCraft 1 and Age of Empires 2. Near 1×, the sprites look like smooth high-resolution renders instead.</li>
      <li><b>Below 1×</b> (in red), the screen can't show all the pixels, so the extra detail is lost and the art is shrunk.</li>
      <li><b>Model detail.</b> These block-outs were built for 32. At 64 and above, flat panels and plain shapes start to show, so every model needs more detail: panel lines, rivets, decals. That is more modelling work per asset.</li>
      <li><b>Animation and facings</b> stay the same in number. Every frame gets bigger, so memory and render time grow with the square of the resolution.</li>
    </ul>
  </section>
  <footer>
    <p>Enlarging uses nearest-neighbour scaling, so at uneven factors (like 2.14×) some art pixels come out one screen pixel wider than others; how the game scales is still a technical choice. Shrinking below 1× is smoothed.</p>
    <p>Still provisional: the camera tilt, the light and the sprite treatment (hard edges, no outline). Sources: <code>art/studies/0002_resolution/</code>, models from <code>art/studies/0001_faction_identity/</code>.</p>
  </footer>
</main>
<script>
const SHEETS = {json.dumps(data)};
const META = {json.dumps(meta)};
const CROP = {json.dumps(crop)};
const RES = {json.dumps(RESOLUTIONS)};
(function () {{
  const state = {{ mode: 'game', ground: 'dirt', turn: 0, v: 'gdo_A', lr: 64 }};
  try {{ const s = JSON.parse(localStorage.getItem('s0002') || '{{}}'); Object.assign(state, s, {{ turn: 0 }}); }} catch (e) {{}}
  const IMG = {{}};
  let pending = 0;
  for (const k in SHEETS) for (const t in SHEETS[k]) for (const r in SHEETS[k][t]) {{
    const im = new Image(); pending++;
    im.onload = () => {{ if (--pending === 0) paintAll(); }};
    im.src = SHEETS[k][t][r];
    ((IMG[k] ||= {{}})[t] ||= {{}})[r] = im;
  }}

  function rng(seed) {{ return function () {{ seed |= 0; seed = seed + 0x6D2B79F5 | 0; let t = Math.imul(seed ^ seed >>> 15, 1 | seed);
    t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }}; }}
  function gauss(r) {{ return Math.sqrt(-2 * Math.log(r() || 1e-9)) * Math.cos(2 * Math.PI * r()); }}
  const BASE = {{ dirt: [128, 112, 86], grass: [92, 112, 66], rock: [88, 86, 84] }};
  const groundCache = {{}};
  function groundTile(kind, res) {{
    const id = kind + res; if (groundCache[id]) return groundCache[id];
    const r = rng(res * 7 + kind.length * 131), n = res * 4, c = document.createElement('canvas');
    c.width = c.height = n; const x = c.getContext('2d'), im = x.createImageData(n, n), b = BASE[kind];
    const tone = []; for (let i = 0; i < 16; i++) tone.push(gauss(r) * 3.5);
    for (let y = 0; y < n; y++) for (let xx = 0; xx < n; xx++) {{
      let d = tone[Math.floor(y / res) * 4 + Math.floor(xx / res)] + gauss(r) * 4;
      const u = r(); if (u < 0.035) d -= 18; else if (u < 0.055) d += 14;
      const o = (y * n + xx) * 4; for (let k = 0; k < 3; k++) im.data[o + k] = Math.max(0, Math.min(255, b[k] + d)); im.data[o + 3] = 255;
    }}
    x.putImageData(im, 0, 0); return (groundCache[id] = c);
  }}
  function compose(key, res) {{
    const k = res / 32, cw = CROP.w * k, ch = CROP.h * k, F = 56 * k;
    const c = document.createElement('canvas'); c.width = cw * 2; c.height = ch;
    const x = c.getContext('2d');
    x.fillStyle = x.createPattern(groundTile(state.ground, res), 'repeat'); x.fillRect(0, 0, c.width, c.height);
    const faces = [(7 + state.turn + 80) % 8, (5 + state.turn + 80) % 8];
    ['blue', 'red'].forEach((team, j) => x.drawImage(IMG[key][team][res], faces[j] * F + CROP.x * k, CROP.y * k, cw, ch, j * cw, 0, cw, ch));
    return c;
  }}
  function tileDev() {{
    const dpr = window.devicePixelRatio || 1;
    return state.mode === 'game' ? screen.width * dpr / 28 : 192 * dpr;
  }}
  function paint(canvas, key, res) {{
    const dpr = window.devicePixelRatio || 1, f = tileDev() / res, src = compose(key, res);
    canvas.width = Math.round(src.width * f); canvas.height = Math.round(src.height * f);
    canvas.style.width = canvas.width / dpr + 'px'; canvas.style.height = canvas.height / dpr + 'px';
    const x = canvas.getContext('2d');
    x.imageSmoothingEnabled = f < 1; x.imageSmoothingQuality = 'high';
    x.drawImage(src, 0, 0, canvas.width, canvas.height);
  }}
  function paintAll() {{
    if (pending) return;
    document.querySelectorAll('[data-cmp]').forEach(c => paint(c, state.v, +c.dataset.cmp));
    document.querySelectorAll('[data-line]').forEach(c => paint(c, c.dataset.line, state.lr));
    const t = tileDev(), dpr = window.devicePixelRatio || 1;
    document.querySelectorAll('[data-factor]').forEach(s => {{ s.textContent = 'art pixel = ' + (t / +s.dataset.factor).toFixed(2) + '× screen px'; }});
    document.getElementById('tilehint').textContent = state.mode === 'game'
      ? '1 tile = ' + Math.round(t) + ' screen px here (' + Math.round(screen.width * dpr) + ' wide / 28)'
      : '1 tile = 192 px (close-up)';
    const m = META[state.v];
    document.getElementById('vtitle').innerHTML = '<b>' + {json.dumps(fnames)}[m.faction] + ' ' + m.style + '</b> ' + m.title;
  }}
  function save() {{ try {{ localStorage.setItem('s0002', JSON.stringify(state)); }} catch (e) {{}} }}
  function press(attr, val) {{ document.querySelectorAll('[' + attr + ']').forEach(b => b.setAttribute('aria-pressed', String(b.getAttribute(attr) === String(val)))); }}
  function sync() {{ press('data-mode', state.mode); press('data-g', state.ground); press('data-v', state.v); press('data-lr', state.lr); }}
  document.querySelectorAll('[data-mode]').forEach(b => b.onclick = () => {{ state.mode = b.dataset.mode; sync(); save(); paintAll(); }});
  document.querySelectorAll('[data-g]').forEach(b => b.onclick = () => {{ state.ground = b.dataset.g; sync(); save(); paintAll(); }});
  document.querySelectorAll('[data-v]').forEach(b => b.onclick = () => {{ state.v = b.dataset.v; sync(); save(); paintAll(); }});
  document.querySelectorAll('[data-lr]').forEach(b => b.onclick = () => {{ state.lr = +b.dataset.lr; sync(); save(); paintAll(); }});
  document.querySelectorAll('[data-turn]').forEach(b => b.onclick = () => {{ state.turn += +b.dataset.turn; paintAll(); }});
  let rt; window.addEventListener('resize', () => {{ clearTimeout(rt); rt = setTimeout(paintAll, 120); }});
  sync();
}})();
</script>
'''
    path = os.path.join(out, 'resolution.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB', 'crop', crop)


if __name__ == '__main__':
    main(sys.argv[1])
