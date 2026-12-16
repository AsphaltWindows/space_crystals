"""Study 0005 Syndicate review page: the latest round (3: in between, darker, black jumpsuits), how the Guard got
there from rounds 1 and 2, the three leg mechanisms, and game-size views.

python3 review_syn.py OUT_DIR   (OUT_DIR holds r1/, syn2/, syn3/ and inputs_syn3/ from render.py, make_inputs.py and
run.sh; writes OUT_DIR/syndicate_infantry.html)
"""
import os
import sys

from PIL import Image

from review import MODELS, tile, uri
from review_r2 import CLOSE, PX, TRUE, card, painting, views

ROUND = 'syn3'

UNITS = [
    ('agent', 'Agent', 'Worker and miner · pistol',
     'A cyborg, exoskeleton-assisted worker who mines and smuggles crystals: a hood, goggles and a respirator '
     'against the dust, a cybernetic forearm, a compact powered pick, a holstered pistol. It shares the '
     'Grenadier\'s long-legged chassis.'),
    ('grenadier', 'Grenadier', 'Fastest raider · grenade launcher',
     'The fastest raider, on the long-legged chassis: light kit, a bandolier of grenades with amber lights, goggles '
     'and a bare face, and a heavy one-handed grenade launcher.'),
    ('guard', 'Guard', 'Elite tunnel guard · hand laser',
     'Built for defence and a little slower: shorter, sturdier leg extensions, a fitted chest plate, the upper '
     'exoskeleton (a spine strut and shoulder yoke), a helmet with a cybernetic eye, and a laser carbine on a '
     'cable to the power pack, its emitter red like every Syndicate laser.'),
]

LEGS = [
    ('agent', 'Leaf spring', 'a stilt with a curved spring behind the leg'),
    ('agent_legs_strut', 'Telescopic strut', 'a straight strut with a shock absorber'),
    ('agent_legs_hock', 'Jointed', 'bends backwards below the boot, like a hind leg'),
]

# The Guard through the rounds: (round, model, label, note)
HISTORY = [
    ('r1', 'gemini-3-pro-image', 'Round 1', 'polished dark armour: too menacing and sleek'),
    ('syn2', 'gemini-3-pro-image', 'Round 2', 'hand-built brass and leather: too primitive'),
    ('syn3', 'gemini-3-pro-image', 'Round 3 · Pro', 'in between, darker, a black jumpsuit'),
    ('syn3', 'gemini-3.1-flash-image', 'Round 3 · NB2', 'the same, by Nano Banana 2'),
]

# Captions that replace a painting's usual one: (model, unit) -> text.
FLAGS = {
    ('gemini-3-pro-image', 'agent_legs_hock'): 'Pro turned it around in all three tries (the second shown)',
}

NOTES = [
    'One faction at a glance: black silhouettes with blue shoulders and amber cells on the back. At true size the '
    'Syndicate are the darkest units so far, which suits their dark theme, and they stand out from the dirt by value.',
    'Player colour shows from the front and the back, less from the side. In the model I\'d run the shoulder panels '
    'down the upper arms so every facing shows it.',
    'Weapons at game size: the Guard\'s red laser reads at once, the Grenadier\'s launcher as a dark bar; the Agent\'s '
    'pick barely, mostly by its amber light.',
    'The legs: at 64 px the three look nearly alike, so the choice is about the look up close and how the walk moves '
    '(a springy bounce for the leaf spring). Pro turned the jointed-leg Agent around in all three tries: the joint '
    'bending backwards reads like a knee seen from behind, which blurs which way the unit faces. I\'d take the leaf '
    'spring: it says "stilts that make you fast" and keeps the facing clear.',
    'The dark frames sit close to the black suits, so at game size they read as long legs rather than as machinery. '
    'A lighter steel for the frames would show them off, at some cost to the darkness you asked for.',
    'Both models agree on the look this time. Pro adds detail to the frames; Nano Banana 2 stays closer to our poses. '
    'Pro also turned the spring-legged Agent around once before keeping the view on the second try.',
]


def column(im, label, sub, who):
    big = uri(im.crop(CLOSE).resize((480, 480), Image.LANCZOS), 'JPEG')
    return f'''<figure class="rung">
  <figcaption><b>{label}</b> · {sub}</figcaption>
  <img class="big" src="{big}" alt="{who}, {label}: close-up" width="480" height="480">
  {views(im, f'{who}, {label},')}
</figure>'''


def lineup(out, model, label, px=PX):
    strip = Image.new('RGB', (px * len(UNITS), px))
    for i, (u, *_r) in enumerate(UNITS):
        im = painting(out, ROUND, model, u)
        if im:
            strip.paste(tile(im, px), (i * px, 0))
    names = ', '.join(t for _, t, *_r in UNITS)
    spans = ''.join(f'<span>{t}</span>' for _, t, *_r in UNITS)
    src = uri(strip)
    return f'''<figure class="lineup">
  <figcaption>{label}</figcaption>
  <img class="px" src="{src}" alt="{label} at 64 px per tile, enlarged: {names}" width="{px * len(UNITS)}" height="{px}">
  <div class="names" aria-hidden="true">{spans}</div>
  <img class="true" src="{src}" alt="{label} at true size on a 1920 px wide screen: {names}" width="{round(px * len(UNITS) * TRUE)}" height="{round(px * TRUE)}">
  <span class="truelabel">true size</span>
</figure>'''


def main(out):
    history = ''.join(column(painting(out, rnd, m, 'guard'), label, note, 'Guard') for rnd, m, label, note in HISTORY)
    legs = ''
    for m, mlabel in MODELS:
        cols = ''.join(column(painting(out, ROUND, m, u), label, FLAGS.get((m, u), sub), f'Agent by {mlabel}')
                       for u, label, sub in LEGS)
        legs += f'<p class="rowlabel">{mlabel}</p><div class="ladder three">{cols}</div>'
    rows = ''.join(lineup(out, m, label) for m, label in MODELS)
    units = []
    for key, title, role, desc in UNITS:
        cards = [card(Image.open(os.path.join(out, f'inputs_{ROUND}', f'{key}.png')).convert('RGB'), 'Our block-out', title)]
        for m, label in MODELS:
            im = painting(out, ROUND, m, key)
            if im:
                cards.append(card(im, label, title))
        units.append(f'''<section class="unit" aria-labelledby="u-{key}">
  <div class="unithead"><h3 id="u-{key}">{title}</h3><span class="size">{role}</span></div>
  <p class="desc">{desc}</p>
  <div class="trio">{''.join(cards)}</div>
</section>''')
    notes = ''.join(f'<li>{n}</li>' for n in NOTES)
    html = f'''<title>Syndicate Infantry Concepts</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* Layout: a review sheet. The Guard through the three rounds first (the look question), then the leg question
   (the Agent with three mechanisms, by both models), the three units at game size, notes, and one band per unit. */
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
.muted {{ color: var(--muted) }}
.rowlabel {{ font: 500 .8rem var(--mono); letter-spacing: .05em; text-transform: uppercase; color: var(--muted) }}
.ladder {{ display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px }}
.ladder.three {{ grid-template-columns: repeat(3, minmax(0, 1fr)) }}
.rung {{ margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 10px; display: grid; gap: 8px; min-width: 0; align-content: start }}
.rung figcaption {{ font-size: .85rem; color: var(--muted) }}
.rung figcaption b {{ color: var(--fg); font-weight: 600 }}
.lineups {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px }}
.lineup {{ margin: 0; display: grid; gap: 6px; min-width: 0 }}
.lineup img.px {{ width: 100%; height: auto; image-rendering: pixelated; border-radius: 3px; display: block }}
.lineup img.true {{ max-width: 100%; height: auto; border-radius: 2px; display: block; margin-top: 6px }}
.truelabel {{ font: .75rem var(--mono); color: var(--muted) }}
.lineup figcaption, .card figcaption {{ font: 500 .8rem var(--mono); letter-spacing: .05em; text-transform: uppercase; color: var(--muted) }}
.names {{ display: grid; grid-template-columns: repeat({len(UNITS)}, minmax(0, 1fr)); font: .75rem var(--mono); color: var(--muted); text-align: center }}
.names span {{ min-width: 0; overflow-wrap: anywhere }}
ul {{ margin: 0; padding-left: 20px; display: grid; gap: 6px; max-width: 75ch }}
.unit {{ border-top: 1px solid var(--line); padding-top: 22px }}
.unithead {{ display: flex; flex-wrap: wrap; gap: 6px 12px; align-items: baseline }}
.size {{ font: .8rem var(--mono); color: var(--muted) }}
.desc {{ color: var(--muted) }}
.trio {{ display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px }}
.card {{ margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 12px; display: grid; gap: 10px; min-width: 0; align-content: start }}
.big {{ width: 100%; height: auto; display: block; border-radius: 4px }}
.small {{ display: flex; gap: 12px; flex-wrap: wrap; align-items: end }}
.small div {{ display: grid; gap: 4px; justify-items: start }}
.small img {{ border-radius: 2px; display: block }}
.small img.px {{ width: 128px; height: 128px; image-rendering: pixelated }}
.small span {{ font: .75rem var(--mono); color: var(--muted) }}
footer {{ color: var(--muted); font-size: .85rem; display: grid; gap: 6px; border-top: 1px solid var(--line); padding-top: 16px }}
code {{ font-family: var(--mono); font-size: .85em }}
@media (max-width: 860px) {{ .trio, .lineups, .ladder.three {{ grid-template-columns: minmax(0, 1fr) }} .ladder {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Syndicate · round 3</p>
    <h1>Syndicate Infantry Concepts</h1>
    <p>Round 3, from your notes on round 2: in between, and darker. The people wear sleek black jumpsuits. Their augmentations stay exposed and skeletal, but in machined dark steel with neat cable bundles, not brass, copper and leather: leg extensions with a frame down each leg and a stilt under each boot, and a compact power pack with amber cells. Player colour is a panel across the suit's shoulders. As before: realistic proportions, 64 px per tile, two image models painting over our clay figures.</p>
    <p class="ask"><b>To answer:</b> is round 3 the balance you had in mind? And which legs: the leaf spring (my pick), the telescopic strut or the jointed one?</p>
  </div>
  <section aria-labelledby="history">
    <h2 id="history">From round 1 to round 3</h2>
    <p class="muted">The Guard in each round.</p>
    <div class="ladder">{history}</div>
  </section>
  <section aria-labelledby="legs">
    <h2 id="legs">Which legs?</h2>
    <p class="muted">The Agent with three leg mechanisms. Each lifts the boots about 7 su off the ground (the Guard's, 4.5 su). The Grenadier and the Guard below use the leaf spring.</p>
    {legs}
  </section>
  <section aria-labelledby="lineup">
    <h2 id="lineup">The three at game size</h2>
    <p class="muted">One tile per unit at 64 px per tile, enlarged to inspect; under each strip, the same at true size, as a 1920 px wide screen shows them (28 tiles across).</p>
    <div class="lineups">{rows}</div>
  </section>
  <section aria-labelledby="notes">
    <h2 id="notes">What I see</h2>
    <ul>{notes}</ul>
  </section>
  {''.join(units)}
  <footer>
    <p>Concept images are reference only and never ship in the game. Made 2026-12-16 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code> over Blender block-outs; scripts and prompts in <code>art/studies/0005_infantry/</code> (<code>figures_syn3.py</code>, <code>prompts_syn3/</code>; round 2: <code>figures_syn2.py</code>, <code>prompts_syn2/</code>). Sizes are placeholders until the design settles them. Round 1, all four factions: <a href="https://claude.ai/artifact/Gs6Kou5mPXMiND9ddMGKMN">Infantry Concepts</a>. The GDO: <a href="https://claude.ai/artifact/VjgTRCjiHipn39d9gQ3gfi">GDO Infantry Concepts</a>.</p>
  </footer>
</main>
'''
    path = os.path.join(out, 'syndicate_infantry.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])
