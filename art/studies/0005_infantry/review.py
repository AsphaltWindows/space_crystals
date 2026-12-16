"""Study 0005 review page: the infantry block-outs, both models' paint-overs, and everything at game size.

python3 review.py OUT_DIR   (OUT_DIR holds inputs/ and r1/ from make_inputs.py and run.sh; writes
OUT_DIR/infantry_concepts.html)
"""
import base64
import glob
import io
import os
import sys

from PIL import Image

MODELS = [('gemini-3-pro-image', 'Nano Banana Pro'), ('gemini-3.1-flash-image', 'Nano Banana 2')]
ROUND = 'r1'
CLOSE = (128, 0, 896, 768)  # close-up of a 1024 px tile: the figure and its shadow

UNITS = [
    ('peacekeeper', 'Peacekeeper', 'GDO', 'Light infantry · 27 su across',
     'A hired operator, well armed but rarely expecting a fight. Corporate private security: polished, branded, '
     'standardized armour, a helmet, an ergonomic weapon and a riot shield.'),
    ('rocketman', 'Rocketman', 'GDO', 'Light infantry · 27 su across',
     'Armed for targets that don\'t shoot back, such as infrastructure and escaping vehicles. Look (designer '
     'reading, to confirm): a demolitions specialist rather than a soldier, with light protection, a heavy launcher '
     'and gear that looks heavy and cumbersome.'),
    ('militant', 'Militant', 'Cults', 'Light infantry · 27 su across',
     'A generic grunt given the cheapest equipment that still works. Look (designer reading, to confirm): '
     'mismatched, improvised kit and a light automatic weapon. Augmented Militants get their own looks later.'),
    ('guard', 'Guard', 'Syndicate', 'Heavy infantry · 41 su across',
     'An elite tunnel guard built for defence: an exoskeleton, some cybernetics, a hand laser weapon (every '
     'Syndicate laser is red), darkly themed. Agile and enhanced, not lumbering.'),
    ('legionnaire', 'Legionnaire (Sabre)', 'Colonists', 'Heavy infantry · 41 su across',
     'An alien with a tail and pale, bluish skin, a little taller than a human, in a sleek combat suit with no '
     'branding. A two-handed curved energy sabre; the bulky gun is holstered.'),
]

NOTES = [
    'At 64 px per tile all five tell apart at a glance: the GDO by blue shoulders and a shield or a launcher, the '
    'Militant by its scrappy browns, the Guard by black armour with glowing lines, the Legionnaire by its pale body, '
    'tail and violet blade.',
    'At 32 px per tile only the silhouettes survive: the shield, the launcher tube, the tail and the sabre. That is '
    'still enough to tell the units apart, but most of their character is gone.',
    'The GDO\'s gunmetal comes out darker than the ground at game size, so the Peacekeeper leans on its blue '
    'shoulders. Lighter armour would read better; it goes with the paint scheme you pick for the Raptor.',
    'The heavy infantry stand taller, but their 41 su footprint is half again as wide as the light infantry\'s '
    '27 su, and they don\'t look that much bigger. If they should, I can bulk them up within their circles.',
    'The Rocketman and the Militant follow the Designer\'s readings, which are still to confirm. I read "expects to '
    'be well protected" as counting on others for protection, so the Rocketman wears light kit.',
    'The two models agree on every design. Pro paints a rougher ground; Nano Banana 2 draws crisper outlines and '
    'even drew the Guard\'s red laser beam.',
]


def uri(img, fmt='PNG'):
    b = io.BytesIO()
    if fmt == 'JPEG':
        img.convert('RGB').save(b, 'JPEG', quality=86, optimize=True)
        return 'data:image/jpeg;base64,' + base64.b64encode(b.getvalue()).decode()
    img.save(b, 'PNG', optimize=True)
    return 'data:image/png;base64,' + base64.b64encode(b.getvalue()).decode()


def painting(out, model, unit):
    f = sorted(glob.glob(os.path.join(out, ROUND, f'{model}_{unit}_0.*')))
    return Image.open(f[0]).convert('RGB') if f else None


def tile(im, px):
    """The whole 1024 px image is one tile: reduce it to px per tile."""
    return im.resize((px, px), Image.BOX)


def card(im, label, title):
    big = uri(im.crop(CLOSE).resize((768, 768), Image.LANCZOS), 'JPEG')
    s64, s32 = uri(tile(im, 64)), uri(tile(im, 32))
    return f'''<figure class="card">
  <figcaption>{label}</figcaption>
  <img class="big" src="{big}" alt="{title}, {label}: close-up" width="768" height="768">
  <div class="small">
    <div><img src="{s64}" alt="{title}, {label}, at 64 px per tile" width="64" height="64"><span>64 px per tile</span></div>
    <div><img src="{s32}" alt="{title}, {label}, at 32 px per tile" width="32" height="32"><span>32 px per tile</span></div>
  </div>
</figure>'''


def lineup(out, model, label, px):
    strip = Image.new('RGB', (px * len(UNITS), px))
    for i, (u, *_rest) in enumerate(UNITS):
        im = painting(out, model, u)
        if im:
            strip.paste(tile(im, px), (i * px, 0))
    names = ', '.join(t for _, t, *_r in UNITS)
    spans = ''.join(f'<span>{t.split(" (")[0]}</span>' for _, t, *_r in UNITS)
    return f'''<figure class="lineup">
  <figcaption>{label} · {px} px per tile</figcaption>
  <img src="{uri(strip)}" alt="{label} at {px} px per tile: {names}" width="{px * len(UNITS)}" height="{px}">
  <div class="names" aria-hidden="true">{spans}</div>
</figure>'''


def main(out):
    units = []
    for key, title, faction, size, desc in UNITS:
        cards = [card(Image.open(os.path.join(out, 'inputs', f'{key}.png')).convert('RGB'), 'Our block-out', title)]
        for m, label in MODELS:
            im = painting(out, m, key)
            if im:
                cards.append(card(im, label, title))
        units.append(f'''<section class="unit" aria-labelledby="u-{key}">
  <div class="unithead">
    <h3 id="u-{key}">{title}</h3><span class="chip">{faction}</span><span class="size">{size}</span>
  </div>
  <p class="desc">{desc}</p>
  <div class="trio">{''.join(cards)}</div>
</section>''')
    rows = ''.join(lineup(out, m, label, px) for px in (64, 32) for m, label in MODELS)
    notes = ''.join(f'<li>{n}</li>' for n in NOTES)
    html = f'''<title>Infantry Concepts</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* Layout: a review sheet. The line-up at game size first (what players will see), then notes, then one band per
   unit: block-out and both paintings side by side, each with its game-size versions. */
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
  padding-left: max(16px, env(safe-area-inset-left, 0px)); padding-right: max(16px, env(safe-area-inset-right, 0px)); padding-block: 24px 64px }}
main {{ max-width: 1120px; margin: 0 auto; display: grid; gap: 32px }}
h1, h2, h3 {{ font-family: var(--display); font-weight: 600; text-wrap: balance; margin: 0; letter-spacing: .01em }}
h1 {{ font-size: 1.9rem }} h2 {{ font-size: 1.5rem }} h3 {{ font-size: 1.25rem }}
p {{ margin: 0; max-width: 70ch }}
.intro {{ display: grid; gap: 10px }}
.eyebrow {{ font: 500 .78rem var(--mono); letter-spacing: .08em; text-transform: uppercase; color: var(--accent) }}
.ask {{ border-left: 3px solid var(--accent); padding: 4px 0 4px 12px }}
section {{ display: grid; gap: 14px; min-width: 0 }}
.lineups {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px }}
.lineup {{ margin: 0; display: grid; gap: 6px; min-width: 0 }}
.lineup img {{ width: 100%; height: auto; image-rendering: pixelated; border-radius: 3px; display: block }}
.lineup figcaption, .card figcaption {{ font: 500 .8rem var(--mono); letter-spacing: .05em; text-transform: uppercase; color: var(--muted) }}
.names {{ display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); font: .75rem var(--mono); color: var(--muted); text-align: center }}
.names span {{ min-width: 0; overflow-wrap: anywhere }}
.muted {{ color: var(--muted) }}
ul {{ margin: 0; padding-left: 20px; display: grid; gap: 6px; max-width: 75ch }}
.unit {{ border-top: 1px solid var(--line); padding-top: 22px }}
.unithead {{ display: flex; flex-wrap: wrap; gap: 6px 12px; align-items: baseline }}
.chip {{ font: 500 .75rem var(--mono); letter-spacing: .06em; text-transform: uppercase; color: var(--accent); border: 1px solid var(--accent); border-radius: 999px; padding: 1px 9px }}
.size {{ font: .8rem var(--mono); color: var(--muted) }}
.desc {{ color: var(--muted) }}
.trio {{ display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px }}
.card {{ margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 12px; display: grid; gap: 10px; min-width: 0; align-content: start }}
.big {{ width: 100%; height: auto; display: block; border-radius: 4px }}
.small {{ display: flex; gap: 12px; flex-wrap: wrap }}
.small div {{ display: grid; gap: 4px; justify-items: start }}
.small img {{ width: 120px; height: 120px; image-rendering: pixelated; border-radius: 2px }}
.small span {{ font: .75rem var(--mono); color: var(--muted) }}
footer {{ color: var(--muted); font-size: .85rem; display: grid; gap: 6px; border-top: 1px solid var(--line); padding-top: 16px }}
code {{ font-family: var(--mono); font-size: .85em }}
@media (max-width: 860px) {{ .trio {{ grid-template-columns: minmax(0, 1fr) }} .lineups {{ grid-template-columns: minmax(0, 1fr) }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · round 1</p>
    <h1>Infantry Concepts</h1>
    <p>Each faction's basic infantry, plus the GDO Rocketman, as the Designer describes them. I built rough clay figures at the game camera, and Google's image models painted over them (two versions each). Each painting is one tile of ground; shrunk to 64 or 32 pixels per tile, it is what players will see.</p>
    <p class="ask"><b>To answer:</b> which of these feel right for their faction, and what's off? And should the build stay this slightly stylized and sturdy, or go more realistic or chunkier?</p>
  </div>
  <section aria-labelledby="lineup">
    <h2 id="lineup">Line-up at game size</h2>
    <p class="muted">One tile per unit, enlarged to inspect: at full page width, about one and a half times the size a 1920 px wide screen shows. The 32 px versions are drawn at the same size, so their pixels are twice as coarse.</p>
    <div class="lineups">{rows}</div>
  </section>
  <section aria-labelledby="notes">
    <h2 id="notes">What I see</h2>
    <ul>{notes}</ul>
  </section>
  {''.join(units)}
  <footer>
    <p>Concept images are reference only and never ship in the game. Made 2026-12-16 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code> over Blender block-outs; scripts and prompts in <code>art/studies/0005_infantry/</code>; terms in <code>art/CREDITS.md</code>. Sizes are placeholders until the design settles them.</p>
  </footer>
</main>
'''
    path = os.path.join(out, 'infantry_concepts.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])
