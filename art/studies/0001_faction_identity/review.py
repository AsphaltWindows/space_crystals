"""Build study 0001's review page: python3 review.py OUT_DIR -> OUT_DIR/faction_identity.html

Sheets are embedded as data URIs and drawn as CSS sprites, scaled by whole numbers with pixelated scaling.
"""
import base64
import io
import os
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

FRAME = 56
FACING_LABELS = ['E', 'NE', 'N', 'NW', 'W', 'SW', 'S', 'SE']
LINEUP_FACING = 7  # SE, a three-quarter view toward the camera

FACTIONS = [
    ('gdo', 'GDO', 'Raptor', 'Licensed private military contractors; standardized, GDO-approved equipment '
                            '(lore). Peacekeeper: "corporate private security, polished body armor, branded, '
                            'standardized gear".'),
    ('syndicate', 'Syndicate', 'Assault Bike', 'Loose criminal cells that smuggle crystals; small, paranoid, '
                                              'underground tunnel networks; red lasers; Refract cloaking.'),
    ('cults', 'Cults', 'Seeker', 'Crystal-imprinted followers in regions without state capacity; junkyards, grease '
                                'pits and welded armour; Temples and Cathedrals; names like Seeker and Pilgrim.'),
    ('colonists', 'Colonists', 'Lancer', 'Alien corporate firms from a world that settled around crystal use; '
                                        'psionics, hover craft, shields; everything warped in from home.'),
]


def data_uri(img):
    b = io.BytesIO()
    img.save(b, 'PNG', optimize=True)
    return 'data:image/png;base64,' + base64.b64encode(b.getvalue()).decode()


def terrain(kind, tiles=4, seed=1):
    """A neutral ground patch, 32 px tiles, each tile a slightly different tone so the grid reads."""
    rng = np.random.default_rng(seed)
    base = {'dirt': (128, 112, 86), 'grass': (92, 112, 66), 'rock': (88, 86, 84)}[kind]
    n = 32 * tiles
    img = np.zeros((n, n, 3), dtype=np.float64)
    img[:] = base
    for ty in range(tiles):
        for tx in range(tiles):
            img[ty * 32:(ty + 1) * 32, tx * 32:(tx + 1) * 32] += rng.normal(0, 3.5)
    img += rng.normal(0, 4.0, (n, n, 1))
    speck = rng.random((n, n)) < 0.035
    img[speck] -= 18
    light = rng.random((n, n)) < 0.02
    img[light] += 14
    return Image.fromarray(np.clip(img, 0, 255).astype(np.uint8))


def main(out):
    from meta import VARIANT_META
    sheets = os.path.join(out, 'sheets')
    css_sheets, by_faction = [], {}
    for faction, vehicle, style, title, notes in VARIANT_META:
        key = f'{faction}_{style}'
        for team in ('blue', 'red'):
            im = Image.open(os.path.join(sheets, f'{key}_{team}.png'))
            css_sheets.append(f'.sh-{key}-{team}{{background-image:url({data_uri(im)})}}')
        by_faction.setdefault(faction, []).append((style, title, notes, key))
    ter = {k: data_uri(terrain(k, seed=i + 3)) for i, k in enumerate(('dirt', 'grass', 'rock'))}
    css_ter = ''.join(f'.ground-{k}{{--ground:url({u})}}' for k, u in ter.items())

    def sprite(key, team, i, extra=''):
        return (f'<span class="spr sh-{key}-{team} {extra}" style="--i:{i}" role="img" '
                f'aria-label="{key} {team} facing {FACING_LABELS[i]}"></span>')

    lineup_rows = []
    for style in 'ABC':
        cells = []
        for faction, fname, vehicle, _ in FACTIONS:
            key = f'{faction}_{style}'
            title = next(t for s, t, _, _ in by_faction[faction] if s == style)
            cells.append(f'<figure class="cell"><div class="pair">{sprite(key, "blue", LINEUP_FACING)}'
                         f'{sprite(key, "red", 5)}</div><figcaption><b>{fname} {style}</b> {title}</figcaption></figure>')
        lineup_rows.append(f'<div class="lrow"><div class="rowlabel">{style}</div>{"".join(cells)}</div>')

    sections = []
    for faction, fname, vehicle, lore in FACTIONS:
        cards = []
        for style, title, notes, key in by_faction[faction]:
            strips = ''
            for team in ('blue', 'red'):
                frames = ''.join(f'<span class="fr">{sprite(key, team, i)}<i>{FACING_LABELS[i]}</i></span>'
                                 for i in range(8))
                strips += f'<div class="strip ground">{frames}</div>'
            native = ''.join(sprite(key, t, i, 'nat') for t in ('blue', 'red') for i in (7, 5, 0))
            cards.append(f'''
<article class="card" id="{key}">
  <header><span class="tag">{fname} {style}</span><h3>{title}</h3></header>
  <p>{notes}</p>
  <div class="native ground" title="Native size, 1 image pixel per screen pixel">{native}</div>
  <div class="strips">{strips}</div>
</article>''')
        sections.append(f'''
<section class="faction" id="{faction}">
  <div class="fhead"><h2>{fname} <span>{vehicle}</span></h2><p>{lore}</p></div>
  <div class="cards">{''.join(cards)}</div>
</section>''')

    html = f'''<title>Faction Identity Study</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* Layout: a review sheet. Line-up first (all twelve together), then one band per faction with its three cards. */
:root {{
  --bg: #eef0ee; --panel: #ffffff; --fg: #1d2321; --muted: #5d6763; --line: #d3d8d5; --accent: #2b6f62;
  --display: "Chakra Petch", "Segoe UI", system-ui, sans-serif;
  --body: "IBM Plex Sans", "Segoe UI", system-ui, sans-serif;
  --mono: "IBM Plex Mono", ui-monospace, "SFMono-Regular", monospace;
  --s: 3; --frame: 56px;
}}
@media (prefers-color-scheme: dark) {{ :root:not([data-theme="light"]) {{
  --bg: #151a19; --panel: #1d2422; --fg: #e3e8e5; --muted: #98a39e; --line: #2e3835; --accent: #6cc3b0; color-scheme: dark }} }}
:root[data-theme="dark"] {{ --bg: #151a19; --panel: #1d2422; --fg: #e3e8e5; --muted: #98a39e; --line: #2e3835; --accent: #6cc3b0; color-scheme: dark }}
body {{ background: var(--bg); color: var(--fg); font-family: var(--body); line-height: 1.5;
  padding-left: max(16px, env(safe-area-inset-left, 0px)); padding-right: max(16px, env(safe-area-inset-right, 0px)); padding-block: 24px 64px }}
main {{ max-width: 1240px; margin: 0 auto; display: grid; gap: 40px }}
h1, h2, h3 {{ font-family: var(--display); font-weight: 600; text-wrap: balance; margin: 0; letter-spacing: .01em }}
h1 {{ font-size: 1.9rem }} h2 {{ font-size: 1.45rem }} h3 {{ font-size: 1.1rem }}
h2 span {{ color: var(--muted); font-weight: 500 }}
p {{ margin: 0; max-width: 68ch }}
.intro {{ display: grid; gap: 10px }}
.intro .ask {{ border-left: 3px solid var(--accent); padding: 4px 0 4px 12px }}
.controls {{ display: flex; flex-wrap: wrap; gap: 16px; align-items: center; position: sticky; top: env(safe-area-inset-top, 0px); z-index: 5;
  background: var(--bg); padding-block: 10px; border-bottom: 1px solid var(--line) }}
body::before {{ content: ""; position: fixed; inset: 0 0 auto; height: env(safe-area-inset-top, 0px); z-index: 10; background: var(--bg) }}
.seg {{ display: inline-flex; border: 1px solid var(--line); border-radius: 6px; overflow: hidden }}
.seg span {{ font: 500 .75rem var(--mono); text-transform: uppercase; letter-spacing: .06em; color: var(--muted); padding: 6px 8px }}
.seg button {{ font: 500 .85rem var(--body); color: var(--fg); background: var(--panel); border: 0; border-left: 1px solid var(--line); padding: 6px 12px; cursor: pointer }}
.seg button[aria-pressed="true"] {{ background: var(--accent); color: var(--bg) }}
.seg button:focus-visible {{ outline: 2px solid var(--accent); outline-offset: -2px }}
.hint {{ font: .8rem var(--mono); color: var(--muted) }}
{css_ter}
.ground {{ background-image: var(--ground); background-size: calc(128px * var(--s)) calc(128px * var(--s)); image-rendering: pixelated; background-color: #7a6c55 }}
.spr {{ display: inline-block; width: calc(var(--frame) * var(--s)); height: calc(var(--frame) * var(--s));
  background-size: calc(448px * var(--s)) calc(56px * var(--s)); background-position: calc(-56px * var(--s) * var(--i)) 0;
  background-repeat: no-repeat; image-rendering: pixelated; image-rendering: crisp-edges }}
.spr.nat {{ width: 56px; height: 56px; background-size: 448px 56px; background-position: calc(-56px * var(--i)) 0 }}
.native {{ background-size: 128px 128px; display: flex; flex-wrap: wrap; padding: 4px; border-radius: 4px; width: fit-content; max-width: 100% }}
.lineup {{ display: grid; gap: 8px; overflow-x: auto }}
.lrow {{ display: grid; grid-template-columns: 28px repeat(4, minmax(0, 1fr)); gap: 8px; align-items: stretch; min-width: 640px }}
.rowlabel {{ font: 600 1.2rem var(--display); color: var(--muted); align-self: center; text-align: center }}
.cell {{ margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 6px; overflow: hidden; display: grid }}
.cell .pair {{ display: flex; justify-content: center; background-image: var(--ground); background-size: calc(128px * var(--s)) calc(128px * var(--s)); image-rendering: pixelated }}
.cell figcaption {{ padding: 6px 10px; font-size: .85rem; color: var(--muted) }}
.cell figcaption b {{ color: var(--fg); font-weight: 600; margin-right: 4px }}
.faction {{ display: grid; gap: 14px; border-top: 1px solid var(--line); padding-top: 24px }}
.fhead {{ display: grid; gap: 4px }}
.fhead p {{ color: var(--muted) }}
.cards {{ display: grid; gap: 14px }}
.card {{ background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 14px; display: grid; gap: 10px; min-width: 0 }}
.card header {{ display: flex; gap: 10px; align-items: baseline; flex-wrap: wrap }}
.tag {{ font: 500 .75rem var(--mono); letter-spacing: .06em; text-transform: uppercase; color: var(--accent) }}
.strips {{ display: grid; gap: 6px; overflow-x: auto }}
.strip {{ display: flex; width: max-content; border-radius: 4px }}
.fr {{ position: relative; display: block }}
.fr i {{ position: absolute; left: 4px; top: 2px; font: 500 .65rem var(--mono); font-style: normal; color: #f2efe6; text-shadow: 0 1px 0 #0008; opacity: .8 }}
footer {{ color: var(--muted); font-size: .85rem; display: grid; gap: 6px; border-top: 1px solid var(--line); padding-top: 16px }}
code {{ font-family: var(--mono); font-size: .85em }}
{''.join(css_sheets)}
</style>
<main class="ground-dirt" id="root">
  <div class="intro">
    <h1>Faction Identity Study</h1>
    <p>Three possible looks for each faction, shown on its fast light vehicle. The design made these four vehicles peers: the GDO Raptor, the Syndicate Assault Bike, the Cults Seeker and the Colonists Lancer. These are rough block-outs, so judge the overall impression (light or dark, colour, shape language, glow, where the player colour sits) rather than the details.</p>
    <p>Everything is drawn at the game's pixel scale: 32 pixels per tile, scaled up by whole numbers the way your screen will show it (about 2× at 1920 wide, 3× at 2560). Blue and red are two players' colours.</p>
    <p class="ask"><b>To answer:</b> pick one letter per faction, for example "GDO B, Syndicate A, Cults A, Colonists A". Mixing is welcome too ("Cults A with B's banners").</p>
  </div>
  <div class="controls" role="toolbar" aria-label="View options">
    <div class="seg" role="group" aria-label="Scale"><span>Scale</span>
      <button type="button" id="s1" data-s="1" aria-pressed="false">1×</button>
      <button type="button" id="s2" data-s="2" aria-pressed="false">2×</button>
      <button type="button" id="s3" data-s="3" aria-pressed="true">3×</button>
      <button type="button" id="s4" data-s="4" aria-pressed="false">4×</button></div>
    <div class="seg" role="group" aria-label="Ground"><span>Ground</span>
      <button type="button" id="g-dirt" data-g="dirt" aria-pressed="true">Dirt</button>
      <button type="button" id="g-grass" data-g="grass" aria-pressed="false">Grass</button>
      <button type="button" id="g-rock" data-g="rock" aria-pressed="false">Rock</button></div>
    <span class="hint">1 tile = 32 px · frame 56 px</span>
  </div>
  <section class="lineup" aria-label="All twelve side by side">
    <h2>Line-up <span>all twelve, side by side</span></h2>
    {''.join(lineup_rows)}
  </section>
  {''.join(sections)}
  <footer>
    <p>Each card shows the vehicle at native size (one image pixel per screen pixel), then 8 of its 32 facings in each player colour. The light comes from the front-left, so shadows fall to the back-right.</p>
    <p>Still provisional and not part of this choice: the camera tilt (height drawn at 0.75 of ground scale), the light direction, and the sprite treatment (hard pixel edges, no outline). Sources: <code>art/studies/0001_faction_identity/</code>.</p>
  </footer>
</main>
<script>
(function () {{
  const root = document.documentElement, main = document.getElementById('root');
  function setScale(s) {{
    root.style.setProperty('--s', s);
    document.querySelectorAll('[data-s]').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.s === String(s))));
    try {{ localStorage.setItem('s0001-scale', s); }} catch (e) {{}}
  }}
  function setGround(g) {{
    main.className = 'ground-' + g;
    document.querySelectorAll('[data-g]').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.g === g)));
    try {{ localStorage.setItem('s0001-ground', g); }} catch (e) {{}}
  }}
  document.querySelectorAll('[data-s]').forEach(b => b.addEventListener('click', () => setScale(b.dataset.s)));
  document.querySelectorAll('[data-g]').forEach(b => b.addEventListener('click', () => setGround(b.dataset.g)));
  let s = null, g = null;
  try {{ s = localStorage.getItem('s0001-scale'); g = localStorage.getItem('s0001-ground'); }} catch (e) {{}}
  if (!s && window.innerWidth < 700) s = '2';
  if (s) setScale(s);
  if (g) setGround(g);
}})();
</script>
'''
    path = os.path.join(out, 'faction_identity.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])
