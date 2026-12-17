"""A review page for models rendered by the Director's render tool: the sprites drawn as the game draws them.

Each unit is shown from its sprite folder (`sprite.json` and sheets, tools/render), tinted by the client's rule
(sprite_preview.py) in two players' colours: running laps on the game's ground at the true on-screen scale or
enlarged, its move played on the stride's clock (systems/units.md > StrideMovement: the frame from the unit's place in
its stride cycle, the body advancing by the StridePattern's shares), standing in every facing, its move frames
side by side, and beside its concept. Built by a page script (e.g. art/studies/0006_legionnaire/review.py) that gives
the units, the notes and the ask.
"""
import base64
import html
import io
import json

import numpy as np
from PIL import Image

from sprite_preview import GROUNDS, PLAYERS, SHADOW_ALPHA, Sprites, image, to_lin, to_srgb

ON_SCREEN = 1920 / (28 * 64)     # native px to screen px on a 1920 px screen (core/camera.md > Zoom: 28 tiles)


def uri(im, fmt='PNG'):
    buf = io.BytesIO()
    im.save(buf, fmt, optimize=True) if fmt == 'PNG' else im.save(buf, fmt, quality=88)
    return f'data:image/{fmt.lower()};base64,' + base64.b64encode(buf.getvalue()).decode()


def tinted_sheet(sp, player, name='body'):
    """The part's whole colour sheet tinted for `player`, transparent where the sprite is (RGBA)."""
    p, col, mask = sp.parts[name]
    team = to_lin(PLAYERS[player])
    rgb = to_lin(col[..., :3])
    red, blue = mask[..., 0:1], mask[..., 2:3]
    rgb = rgb * (1 - red + red * team / sp.meta['team_grey'])
    rgb = rgb * (1 - blue) + team * blue
    a = np.concatenate([to_srgb(rgb), col[..., 3:4]], axis=2)
    return Image.fromarray((np.clip(a, 0, 1) * 255).round().astype(np.uint8), 'RGBA')


def shadow_sheet(sp, name='body'):
    """The ground shadow (the mask's green where the sprite doesn't cover), black at the client's opacity."""
    p, col, mask = sp.parts[name]
    a = mask[..., 1] * (1 - col[..., 3]) * SHADOW_ALPHA
    out = np.zeros(a.shape + (4,))
    out[..., 3] = a
    return Image.fromarray((out * 255).round().astype(np.uint8), 'RGBA')


def unit_data(u):
    sp = Sprites(u['dir'])
    p = sp.part()
    anims = {a['name']: a for a in p['animations']}
    return {
        'key': u['key'], 'label': u['label'], 'cell': p['cell'], 'anchor': p['anchor'], 'rows': p['rows'],
        'idle': anims['idle']['column'], 'move': [anims['move']['column'], anims['move']['frames']],
        'speed': u['speed'], 'cycle': u['cycle'], 'pattern': u['pattern'],
        'sheets': {pl: uri(tinted_sheet(sp, pl)) for pl in u['players']}, 'shadow': uri(shadow_sheet(sp)),
    }


def facing_strip(sp, column, player, ground, rows, scale, pad=6):
    """The cells of `rows` at `column`, side by side over the ground, each cut to one window round its anchor."""
    p = sp.part()
    w, h = p['cell']
    ax, ay = p['anchor']
    left, right, top, bottom = ax + pad, w - ax + pad, ay + pad, h - ay + pad
    out = Image.new('RGB', ((left + right) * len(rows), top + bottom))
    for i, r in enumerate(rows):
        a, (bx, by) = sp.draw(r, column, player, ground, pad=pad + max(w, h))
        im = image(a).crop((bx - left, by - top, bx + right, by + bottom))
        out.paste(im, (i * (left + right), 0))
    return out.resize((out.width * scale, out.height * scale), Image.NEAREST) if scale > 1 else out


def figure(img_uri, caption, cls='px', width=None):
    w = f' style="width:{width}px"' if width else ''
    return (f'<figure><img class="{cls}" src="{img_uri}" alt="{html.escape(caption)}"{w}>'
            f'<figcaption>{caption}</figcaption></figure>')


def build(page, out_path):
    units = page['units']
    data = [unit_data(u) for u in units if u.get('field', True)]   # the units that run in the field
    facings_html = []
    for u in units:
        sp = Sprites(u['dir'])
        p = sp.part()
        n = p['rows']
        idle = next(a for a in p['animations'] if a['name'] == 'idle')['column']
        mv = next(a for a in p['animations'] if a['name'] == 'move')
        blocks = []
        for player in u.get('facing_players', u['players']):
            strip = facing_strip(sp, idle, player, 'plane', range(n), 1)
            blocks.append(figure(uri(strip), f'{u["label"]}, {player}: the {n} facings at true size, east first, '
                                 f'then clockwise', 'px true', strip.width))
            big = facing_strip(sp, idle, player, 'plane', range(n), 3)
            blocks.append(figure(uri(big), f'{u["label"]}, {player}: enlarged 3×'))
        runs = []
        for r in u['run_rows']:
            cells = [facing_strip_frame(sp, r, mv['column'] + k, 'blue', 'plane') for k in range(mv['frames'])]
            row = Image.new('RGB', (sum(c.width for c in cells), cells[0].height))
            x = 0
            for c in cells:
                row.paste(c, (x, 0))
                x += c.width
            row = row.resize((row.width * 3, row.height * 3), Image.NEAREST)
            runs.append(figure(uri(row), f'{u["label"]}: the {mv["frames"]} move frames, facing '
                               f'{u["row_names"][r]}, enlarged 3×'))
        concept = Image.open(u['concept']).convert('RGB')
        concept_tile = Image.open(u['concept_tile']).convert('RGB')
        se = u['concept_row']
        model_tile = facing_strip_frame(sp, se, idle, 'blue', 'dirt', window=(64, 64))
        compare = (f'<div class="cmpgrid">'
                   + figure(uri(concept.resize((256, 256), Image.LANCZOS), 'JPEG'),
                            f'The concept, {u["concept_code"]}', 'shot')
                   + figure(uri(concept_tile.resize((256, 256), Image.NEAREST)),
                            'The concept at game size (64 px), enlarged 4×')
                   + (figure(uri(facing_strip_frame(Sprites(u['before']), se, idle, 'blue', 'dirt', window=(64, 64))
                                 .resize((256, 256), Image.NEAREST)),
                             u.get('before_caption', 'The model before, as the game draws it, enlarged 4×'))
                      if u.get('before') else '')
                   + figure(uri(model_tile.resize((256, 256), Image.NEAREST)),
                            u.get('model_caption', f'The model, same facing, as the game draws it, enlarged 4×'))
                   + '</div>')
        if u.get('closeups'):   # [{image, caption}]: stills at the painting's own scale, cropped to the figure
            compare += ('<div class="cugrid">' + ''.join(
                figure(uri(Image.open(c['image']).convert('RGB').crop(c.get('crop', (0, 0, 512, 512))), 'JPEG'),
                       c['caption'], 'shot') for c in u['closeups']) + '</div>')
        unotes = ''.join(f'<li>{n}</li>' for n in u.get('notes', ()))
        unotes = f'<div class="notes"><ul>{unotes}</ul></div>' if unotes else ''
        facings_html.append(f'''<section class="unit"><div class="uhead"><h2>{u["label"]}</h2>
<code>{u.get("source", "art/assets/" + u["key"])}</code></div>
{compare}
{unotes}
<div class="block"><h3>Every facing, standing</h3>{"".join(blocks)}</div>
<div class="block"><h3>The run, frame by frame</h3>{"".join(runs)}</div></section>''')
    notes = ''.join(f'<li>{n}</li>' for n in page['notes'])
    extra = ''.join(f'<section class="block"><h2>{x["title"]}</h2><p class="muted">{x["text"]}</p>'
                    + figure(uri(Image.open(x['image']).convert('RGB')), x['caption'], 'px')
                    + '</section>' for x in page.get('extras', ()))
    doc = TEMPLATE.format(title=html.escape(page['title']), eyebrow=page['eyebrow'], h1=page['h1'],
                          lede=page['lede'], data=json.dumps(data), units=''.join(facings_html) + extra, notes=notes,
                          ask=page['ask'], ground=json.dumps([round(c * 255) for c in GROUNDS['plane']]),
                          on_screen=ON_SCREEN)
    open(out_path, 'w').write(doc)
    return out_path


def facing_strip_frame(sp, row, column, player, ground, pad=6, window=None):
    """One cell over the ground, cut to the anchor's window (as facing_strip), or to a `window` (w, h) whose ground
    point is the anchor at its middle, 3/4 down."""
    p = sp.part()
    w, h = p['cell']
    ax, ay = p['anchor']
    a, (bx, by) = sp.draw(row, column, player, ground, pad=pad + max(w, h))
    im = image(a)
    if window:
        ww, wh = window
        return im.crop((bx - ww // 2, by - wh * 3 // 4, bx + ww - ww // 2, by + wh - wh * 3 // 4))
    return im.crop((bx - ax - pad, by - ay - pad, bx + w - ax + pad, by + h - ay + pad))


TEMPLATE = '''<title>{title}</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Mono:wght@400;500&family=IBM+Plex+Sans:wght@400;500;600&display=swap">
<style>
/* A model review: the field where the units run, then per unit its concept, its facings and its frames. */
:root {{
  --bg: #eef0ee; --panel: #ffffff; --fg: #1d2321; --muted: #5d6763; --line: #d3d8d5; --accent: #2b6f62;
  --display: "Chakra Petch", "Segoe UI", system-ui, sans-serif;
  --body: "IBM Plex Sans", "Segoe UI", system-ui, sans-serif;
  --mono: "IBM Plex Mono", ui-monospace, "SFMono-Regular", monospace;
}}
@media (prefers-color-scheme: dark) {{ :root:not([data-theme="light"]) {{
  --bg: #151a19; --panel: #1d2422; --fg: #e3e8e5; --muted: #98a39e; --line: #2e3835; --accent: #6cc3b0; color-scheme: dark }} }}
:root[data-theme="dark"] {{ --bg: #151a19; --panel: #1d2422; --fg: #e3e8e5; --muted: #98a39e; --line: #2e3835; --accent: #6cc3b0; color-scheme: dark }}
body {{ background: var(--bg); color: var(--fg); font-family: var(--body); line-height: 1.5; margin: 0;
  padding-left: max(16px, env(safe-area-inset-left, 0px)); padding-right: max(16px, env(safe-area-inset-right, 0px)); padding-block: 24px 48px }}
main {{ max-width: 1280px; margin: 0 auto; display: grid; gap: 32px }}
.intro {{ display: grid; gap: 8px; max-width: 75ch }}
.eyebrow {{ margin: 0; font: 500 .78rem var(--mono); letter-spacing: .08em; text-transform: uppercase; color: var(--accent) }}
h1, h2, h3 {{ font-family: var(--display); font-weight: 600; margin: 0; letter-spacing: .01em; text-wrap: balance }}
h1 {{ font-size: 1.9rem }} h2 {{ font-size: 1.5rem }} h3 {{ font-size: 1.05rem }}
p {{ margin: 0 }}
code {{ font: .78rem var(--mono); color: var(--muted) }}
.muted {{ color: var(--muted) }}
.field {{ display: grid; gap: 10px }}
.controls {{ display: flex; flex-wrap: wrap; gap: 8px; align-items: center }}
.controls button {{ font: 500 .85rem var(--body); color: var(--fg); background: var(--panel); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 12px; cursor: pointer }}
.controls button[aria-pressed="true"] {{ border-color: var(--accent); color: var(--accent) }}
.controls button:focus-visible {{ outline: 2px solid var(--accent); outline-offset: 2px }}
.stage {{ overflow-x: auto; max-width: 100% }}
canvas {{ display: block; image-rendering: pixelated }}
.unit {{ display: grid; gap: 20px; border-top: 1px solid var(--line); padding-top: 16px }}
.uhead {{ display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px }}
.block {{ display: grid; gap: 12px }}
.cmpgrid {{ display: grid; gap: 12px; grid-template-columns: repeat(auto-fill, minmax(200px, 256px)) }}
figure {{ margin: 0; display: grid; gap: 6px; min-width: 0; align-content: start; overflow-x: auto }}
figure img {{ display: block; max-width: none; height: auto }}
.cmpgrid figure img {{ width: 100%; max-width: 256px }}
.cugrid {{ display: grid; gap: 12px; margin-top: 12px; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)) }}
.cugrid figure img {{ width: 100% }}
img.px {{ image-rendering: pixelated }}
img.shot {{ border-radius: 4px }}
figcaption {{ font-size: .85rem; color: var(--muted) }}
.notes ul {{ margin: 0; padding-left: 1.2rem; display: grid; gap: 6px; max-width: 80ch }}
.ask {{ background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 10px 14px; max-width: 80ch }}
@media (prefers-reduced-motion: reduce) {{ canvas {{ outline: 1px dashed var(--line) }} }}
</style>
<main>
<header class="intro">
<p class="eyebrow">{eyebrow}</p>
<h1>{h1}</h1>
<p>{lede}</p>
</header>
<section class="field">
<h2>On the ground</h2>
<p class="muted">They run two laps on the game's ground at their speed, stepping as the stride makes them (a fast step,
then a slow one), stand a moment, and run on. The run's frame comes from where each is in its stride, as in the game,
and the facing from its heading.</p>
<div class="controls" role="group" aria-label="Scale">
<button type="button" id="z1" data-z="1" aria-pressed="true">True size</button>
<button type="button" id="z2" data-z="2" aria-pressed="false">2×</button>
<button type="button" id="z3" data-z="3" aria-pressed="false">3×</button>
<button type="button" id="pause" aria-pressed="false">Pause</button>
</div>
<div class="stage"><canvas id="field" width="560" height="300"></canvas></div>
<p class="muted"><code>True size: one tile is 64 px, as on a 1920 px wide screen (28 tiles across).</code></p>
</section>
{units}
<section class="notes block"><h2>My review</h2><ul>{notes}</ul></section>
<p class="ask">{ask}</p>
</main>
<script>
const UNITS = {data};
const GROUND = {ground};
const ON_SCREEN = {on_screen};
const canvas = document.getElementById('field');
const ctx = canvas.getContext('2d');
const W = 560, H = 300;           // the field, native px (1 px = 1 su)
let zoom = 1, paused = false, t0 = performance.now(), tPaused = 0, pausedAt = 0;
const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
const images = {{}};
function img(src) {{ if (!images[src]) {{ const i = new Image(); i.src = src; images[src] = i; }} return images[src]; }}
// One round track, every unit on it, evenly spaced, running two laps together, then standing a moment.
const runners = [];
UNITS.forEach(u => Object.keys(u.sheets).forEach(pl => runners.push({{ u, pl }})));
runners.forEach((rn, k) => Object.assign(rn, {{ cx: W / 2, cy: H / 2, r: 110, dir: 1, a0: 2 * Math.PI * k / runners.length }}));
function strideDist(u, s) {{       // su covered after s seconds of running, by the pattern's shares
  const cyc = Math.floor(s / u.cycle), ph = s / u.cycle - cyc, n = u.pattern.length;
  let d = 0; const k = Math.floor(ph * n);
  for (let i = 0; i < k; i++) d += u.pattern[i];
  d += u.pattern[k] * (ph * n - k);
  return (cyc + d) * u.speed * u.cycle;
}}
function draw(now) {{
  const t = (paused ? pausedAt : now - t0 - tPaused) / 1000;
  canvas.width = W * zoom; canvas.height = H * zoom;
  canvas.style.width = (W * zoom * ON_SCREEN) + 'px'; canvas.style.height = (H * zoom * ON_SCREEN) + 'px';
  ctx.imageSmoothingEnabled = false;
  ctx.fillStyle = `rgb(${{GROUND[0]}},${{GROUND[1]}},${{GROUND[2]}})`; ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.strokeStyle = 'rgba(0,0,0,0.12)'; ctx.lineWidth = 1;
  for (let x = 0; x <= W; x += 64) {{ ctx.beginPath(); ctx.moveTo(x * zoom + .5, 0); ctx.lineTo(x * zoom + .5, H * zoom); ctx.stroke(); }}
  for (let y = 0; y <= H; y += 64) {{ ctx.beginPath(); ctx.moveTo(0, y * zoom + .5); ctx.lineTo(W * zoom, y * zoom + .5); ctx.stroke(); }}
  const placed = runners.map(rn => {{
    const u = rn.u, lapLen = 2 * Math.PI * rn.r, runFor = 2 * lapLen / u.speed, rest = 1.5;
    const span = runFor + rest, tt = t % span;
    const running = tt < runFor && !reduce;
    const s = Math.min(tt, runFor);
    const d = strideDist(u, s), a = rn.a0 + rn.dir * d / rn.r;
    const x = rn.cx + rn.r * Math.cos(a), y = rn.cy + rn.r * Math.sin(a);
    // heading: along the circle (screen axes, clockwise from east), the sim's
    const hd = Math.atan2(rn.dir * Math.cos(a), -rn.dir * Math.sin(a));
    let row = Math.round(((hd * 180 / Math.PI) % 360 + 360) % 360 / (360 / u.rows)) % u.rows;
    let col = u.idle;
    if (running) {{ const ph = (s / u.cycle) % 1; col = u.move[0] + Math.floor(ph * u.move[1]); }}
    return {{ rn, x, y, row, col }};
  }});
  placed.sort((p, q) => p.y - q.y);
  for (const pass of ['shadow', 'sprite']) for (const p of placed) {{
    const u = p.rn.u, [cw, ch] = u.cell, [ax, ay] = u.anchor;
    const src = img(pass === 'shadow' ? u.shadow : u.sheets[p.rn.pl]);
    if (!src.complete) continue;
    ctx.drawImage(src, p.col * cw, p.row * ch, cw, ch,
      Math.round(p.x - ax) * zoom, Math.round(p.y - ay) * zoom, cw * zoom, ch * zoom);
  }}
  if (!paused) requestAnimationFrame(draw);
}}
document.querySelectorAll('[data-z]').forEach(b => b.addEventListener('click', () => {{
  zoom = +b.dataset.z;
  document.querySelectorAll('[data-z]').forEach(o => o.setAttribute('aria-pressed', o === b ? 'true' : 'false'));
  if (paused) draw(performance.now());
}}));
document.getElementById('pause').addEventListener('click', e => {{
  if (!paused) {{ pausedAt = performance.now() - t0 - tPaused; paused = true; }}
  else {{ tPaused = performance.now() - t0 - pausedAt; paused = false; requestAnimationFrame(draw); }}
  e.currentTarget.setAttribute('aria-pressed', paused ? 'true' : 'false');
  e.currentTarget.textContent = paused ? 'Play' : 'Pause';
}});
UNITS.forEach(u => {{ Object.values(u.sheets).forEach(img); img(u.shadow); }});
requestAnimationFrame(draw);
</script>
'''
