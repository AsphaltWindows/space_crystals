"""Study 0005 Syndicate review page: the latest round (4: the liked Agent's look, a full exoskeleton, weapons clamped
to the forearm or holstered in the thigh frame), how the Guard got there, and game-size views. Round 3's page (the
three leg mechanisms) is this script at commit 69e2daf50.

python3 review_syn.py OUT_DIR   (OUT_DIR holds r1/, syn2/, syn3/, syn4/, inputs_syn4/ and syn4_look_reference.jpg from
render.py, make_inputs.py and run.sh; writes OUT_DIR/syndicate_infantry.html)
"""
import os
import sys

from PIL import Image

from review import MODELS, tile, uri
from review_r2 import CLOSE, PX, TRUE, card, painting, views

ROUND = 'syn4b'  # round 4 painted with a close-up of the look reference (syn4, with the whole image, copied its framing)
INPUTS = 'inputs_syn4'

UNITS = [
    ('agent', 'Agent', 'Worker and miner · pistol',
     'A cyborg, exoskeleton-assisted worker who mines and smuggles crystals, shown at work: the powered pick in '
     'hand, the pistol in the holster on its right thigh frame. A hood, goggles and a respirator against the dust; a '
     'skeletal cybernetic left arm. It shares the Grenadier\'s long-legged chassis.'),
    ('grenadier', 'Grenadier', 'Fastest raider · grenade launcher',
     'The fastest raider, on the long-legged chassis, ready to fire: a heavy launcher clamped under the right '
     'forearm, its barrel past the fist; a bandolier of grenades with amber lights; goggles and a bare face.'),
    ('guard', 'Guard', 'Elite tunnel guard · hand laser',
     'Built for defence and a little slower, on shorter, sturdier legs: a chest plate, a helmet with a cybernetic '
     'eye, and the laser clamped under the right forearm with a cable to the power pack, its emitter red like every '
     'Syndicate laser.'),
]

# The weapon on the arm and holstered: (unit, label, note)
HOLSTER = [
    ('guard', 'On the arm', 'clamped under the forearm, aimed'),
    ('guard_holstered', 'Holstered', 'unclipped into the thigh frame'),
]

# The Guard through the rounds: (round, model, label, note)
HISTORY = [
    ('r1', 'gemini-3-pro-image', 'Round 1', 'polished dark armour: too menacing and sleek'),
    ('syn2', 'gemini-3-pro-image', 'Round 2', 'hand-built brass and leather: too primitive'),
    ('syn3', 'gemini-3-pro-image', 'Round 3', 'in between, darker, a black jumpsuit: closer'),
    ('syn4b', 'gemini-3-pro-image', 'Round 4', 'a full exoskeleton, the laser on the arm'),
]

# Captions that replace a painting's usual one: (model, unit) -> text.
FLAGS = {}

NOTES = [
    'Your Agent\'s look carried over to all three: blue shoulder and sleeve panels, skeletal arm frames, amber cells, '
    'and the hood, goggles and respirator.',
    'The weapons on the forearm read clearly; at true size the Guard\'s red laser still does. The holstered laser '
    'reads too, by its dim red tube on the thigh. The Agent\'s holstered pistol shows only up close.',
    'With the upper sleeves blue, player colour shows from every side, and at 64 px it reads more clearly than in '
    'round 3.',
    'The spine column sits behind the power pack, and the camera mostly sees units from the front, so it shows '
    'when a unit faces away. From the front the arm and leg frames carry the exoskeleton.',
    'Nano Banana 2 gave the Grenadier a respirator; the prompt asked for a bare face, which Pro kept.',
    'How it was made: given your Agent as a whole image, the models copied its framing in six of eight paintings '
    '(large, cut off at the feet). A close-up of it worked. I retried two paintings: a shadow on the wrong side, '
    'and one figure too large.',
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
    holster = ''.join(column(painting(out, ROUND, m, u), f'{label} · {mlabel}', FLAGS.get((m, u), sub), 'Guard')
                      for m, mlabel in MODELS for u, label, sub in HOLSTER)
    ref = Image.open(os.path.join(out, 'syn4_look_reference.jpg')).convert('RGB')
    ref = uri(ref.resize((360, 360), Image.LANCZOS), 'JPEG')
    rows = ''.join(lineup(out, m, label) for m, label in MODELS)
    units = []
    for key, title, role, desc in UNITS:
        cards = [card(Image.open(os.path.join(out, INPUTS, f'{key}.png')).convert('RGB'), 'Our block-out', title)]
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
.introrow {{ display: grid; grid-template-columns: minmax(0, 1fr) 240px; gap: 20px; align-items: start }}
.introtext {{ display: grid; gap: 10px }}
.ref {{ margin: 0; display: grid; gap: 6px; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 10px }}
.ref img {{ width: 100%; height: auto; border-radius: 4px; display: block }}
.ref figcaption {{ font-size: .8rem; color: var(--muted) }}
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
@media (max-width: 860px) {{ .trio, .lineups, .ladder.three, .introrow {{ grid-template-columns: minmax(0, 1fr) }} .ref {{ max-width: 280px }} .ladder {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Syndicate · round 4</p>
    <h1>Syndicate Infantry Concepts</h1>
    <div class="introrow">
      <div class="introtext">
        <p>Round 4, from your notes on round 3. The Agent you liked is now the look reference: each painting gets a close-up of it as a second image, to take its look but keep our camera and pose. Every unit wears a full exoskeleton: a band round the hips, a segmented spine column from the hips to the base of the skull, a shoulder yoke, and struts with actuators along the arms and legs. Weapons clamp under the right forearm, the barrel past the fist, and unclip into a holster built into the frame on the right thigh. Player colour now runs down the upper sleeves too, so it shows from every side. The legs stay on the leaf spring, my pick from round 3.</p>
        <p class="ask"><b>To answer:</b> is this there, or what's still off? And does the holster on the thigh work for you, or should the weapon stow somewhere else (the back, the hip)?</p>
      </div>
      <figure class="ref">
        <img src="{ref}" alt="The round-3 Agent you called quite good: black jumpsuit with blue shoulder panels, hood, goggles, respirator, skeletal left arm, powered pick" width="360" height="360">
        <figcaption>The Agent you liked (round 3): the look reference</figcaption>
      </figure>
    </div>
  </div>
  <section aria-labelledby="history">
    <h2 id="history">From round 1 to round 4</h2>
    <p class="muted">The Guard in each round, by Nano Banana Pro.</p>
    <div class="ladder">{history}</div>
  </section>
  <section aria-labelledby="holster">
    <h2 id="holster">On the arm, and holstered</h2>
    <p class="muted">The Guard's laser clamped to the forearm, and unclipped into the holster on its thigh frame, by both models.</p>
    <div class="ladder">{holster}</div>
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
    <p>Concept images are reference only and never ship in the game. Made 2026-12-16 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code> over Blender block-outs; scripts and prompts in <code>art/studies/0005_infantry/</code> (<code>figures_syn4.py</code>, <code>prompts_syn4/</code>; earlier rounds: <code>figures_syn2.py</code>, <code>figures_syn3.py</code> and their prompts). Sizes are placeholders until the design settles them. Round 1, all four factions: <a href="https://claude.ai/artifact/Gs6Kou5mPXMiND9ddMGKMN">Infantry Concepts</a>. The GDO: <a href="https://claude.ai/artifact/VjgTRCjiHipn39d9gQ3gfi">GDO Infantry Concepts</a>.</p>
  </footer>
</main>
'''
    path = os.path.join(out, 'syndicate_infantry.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])
