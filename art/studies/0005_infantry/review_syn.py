"""Study 0005 Syndicate review page: the latest round (5: S4-N-GH's look with a black suit and the Agent's hood,
S3-P-GU's legs, a belt across the hips, the Guard's big battery) and game-size views, and on top the user's picks
from it, edited (syn5e/: eye_light.py, run_edits.sh, prompts_syn5e/). Every image carries its code (review_r2.code;
an edit adds a number to its painting's code). Round 4's page (how the Guard got there, the laser on the arm and holstered) is this script at
commit ff682e9d1; round 3's (the three leg mechanisms) at commit 69e2daf50.

python3 review_syn.py OUT_DIR   (OUT_DIR holds syn5/, syn5e/, inputs_syn5/, syn5_ref_look.jpg and syn5_ref_legs.jpg
from render.py, make_inputs.py, run.sh, run_edits.sh and eye_light.py; writes OUT_DIR/syndicate_infantry.html)
"""
import os
import sys

from PIL import Image

from review import MODELS, tile, uri
from review_r2 import PX, TRUE, card, code, painting, shot
from review import tile as _tile

ROUND = 'syn5'
INPUTS = 'inputs_syn5'

UNITS = [
    ('agent', 'Agent', 'Worker and miner · pistol',
     'A cyborg, exoskeleton-assisted worker who mines and smuggles crystals, shown at work: the powered pick in '
     'hand, the pistol in the holster on its right thigh frame; a skeletal cybernetic left arm. It shares the '
     'Grenadier\'s long-legged chassis.'),
    ('grenadier', 'Grenadier', 'Fastest raider · grenade launcher',
     'The fastest raider, on the long-legged chassis, ready to fire: a heavy launcher clamped under the right '
     'forearm, its barrel past the fist; a bandolier of grenades with amber lights.'),
    ('guard', 'Guard', 'Elite tunnel guard · hand laser',
     'Built for defence and a little slower, on shorter, sturdier legs: a chest plate, an amber cybernetic eye, a '
     'bigger battery for its laser, and the laser clamped under the right forearm on a cable to the battery, its '
     'emitter red like every Syndicate laser.'),
    ('guard_holstered', 'Guard, holstered', 'Elite tunnel guard · laser holstered',
     'The same Guard at ease, as in S4-N-GH: the laser unclipped from the arm and stowed muzzle-down in the holster '
     'on its right thigh frame, still on its cable; both arms relaxed.'),
]

NOTES = [
    'The head is the same on all three: a close-fitting black hood, dark goggles and S4-N-GH\'s rounded respirator. '
    'Pro\'s hoods are matte cloth like the Agent\'s; Nano Banana 2\'s came out smoother and shinier, closer to a '
    'helmet. Pro also gave its Agent and Grenadier the Guard\'s amber lens (S5-P-AG, S5-P-GR), which is meant to '
    'be the Guard\'s alone.',
    'The legs follow S3-P-GU in all eight: thin frames down the outside of the leg, a footplate, a curved leaf '
    'spring under the boot. S5-P-GU\'s are the heaviest of the eight, with plates over the shins.',
    'A belt runs round the hips in all eight, and the leg frame meets it at the hip. It shows best where nothing '
    'covers the waist (S5-P-AG, S5-P-GH, S5-N-GH); on the Grenadiers and the armed Guards the weapon hides it. It '
    'reads as a heavy belt more than as part of the frame.',
    'The Guard\'s bigger battery rises above its shoulders in S5-P-GU, S5-P-GH and S5-N-GH. In S5-N-GU it came out '
    'no bigger than the other units\' packs.',
    'Nano Banana 2 gave the Agent a chest plate like S4-N-GH\'s (S5-N-AG); our block-out and Pro\'s Agent have none.',
    'At 64 px the blue shoulders and sleeves still carry the player colour from the front, and the head reads as '
    'one dark shape, as in round 4.',
    'How it was made: S5-N-GH came out too large twice, probably because its look reference is a close-up of the '
    'same Guard; S5-P-GR came out first with heavy leg plates, then too large. One added sentence on size fixed '
    'both (prompts_syn5r/).',
]


# The user's notes on round 5 (2026-12-16), as edits of the paintings picked: (key, title, path, text, cards), each card
# (code, file in OUT_DIR, label).
EDITS = [
    ('grenadier', 'Grenadier', 'S5-P-GR → S5-P-GR3 → S5-P-GR7, S5-P-GR8',
     'S5-P-GR3, your pick: the launcher clipped onto the end of the arm frame like the laser, and the eyepiece lit '
     'at the strength you picked (S5-P-GR2). Then the new colours, with the eyepiece in amber or in green.',
     [('S5-P-GR3', 'syn5e/S5-P-GR3.png', 'Your pick'), ('S5-P-GR7', 'syn5e/S5-P-GR7.png', 'New colours · amber eye'),
      ('S5-P-GR8', 'syn5e/S5-P-GR8.png', 'New colours · green eye')]),
    ('guard', 'Guard', 'S5-N-GU → S5-N-GU2 → S5-N-GU3',
     'S5-N-GU2, your pick for the laser: a little larger and more complex, with amber capacitor cells, cooling fins, '
     'a ringed barrel and its red tube kept. Then the new colours.',
     [('S5-N-GU2', 'syn5e/S5-N-GU2.jpg', 'Your pick'), ('S5-N-GU3', 'syn5e/S5-N-GU3.jpg', 'New colours')]),
    ('agent', 'Agent', 'S5-N-AG → S5-N-AG1',
     'S5-N-AG, whose pickaxe you liked, in the new colours.',
     [('S5-N-AG', 'syn5/gemini-3.1-flash-image_agent_0.jpg', 'Round 5'), ('S5-N-AG1', 'syn5e/S5-N-AG1.jpg', 'New colours')]),
]
STRIP = [('S5-N-AG1', 'syn5e/S5-N-AG1.jpg', 'Agent'), ('S5-P-GR8', 'syn5e/S5-P-GR8.png', 'Grenadier'),
         ('S5-N-GU3', 'syn5e/S5-N-GU3.jpg', 'Guard')]
EDIT_NOTES = [
    'The player colour now sits on the gear, not the clothes: the straps that hold the chest plate, a band across '
    'part of the plate, and the battery pack\'s casing. The suits are all black.',
    'At 64 px the blue is smaller than the blue shoulders and sleeves were: it reads on the pack and across the chest. '
    'If it needs more, the pack could go all blue, or the band on the plate could widen.',
    'The eyepiece: I lit the lens alone, so nothing else in the painting changed. Neither colour shows at 64 px. Green '
    'would be the faction\'s only green light; its other lights are amber and its lasers red.',
    'How the weapons got there: Pro clipped the launcher on, given a close-up of the laser\'s arm mount (S5-P-GR3; '
    'S5-P-GR4 was a second try). Asked for a laser a third larger, Pro made both lasers half as long again or more '
    '(S5-P-GU1, S5-N-GU1); asked for a quarter, it gave S5-N-GU2. Asked to shrink S5-P-GU1, it barely did (S5-P-GU3).',
]


def strip(out, items, label, px=PX):
    """Picks side by side at 64 px per tile, enlarged and at true size, with their codes."""
    s = Image.new('RGB', (px * len(items), px))
    for i, (_c, f, _n) in enumerate(items):
        s.paste(_tile(Image.open(os.path.join(out, f)).convert('RGB'), px), (i * px, 0))
    names = ', '.join(f'{n} ({c})' for c, _f, n in items)
    spans = ''.join(f'<span>{n}<code>{c}</code></span>' for c, _f, n in items)
    src = uri(s)
    return f'''<figure class="lineup" style="--n: {len(items)}">
  <figcaption>{label}</figcaption>
  <img class="px" src="{src}" alt="{label} at 64 px per tile, enlarged: {names}" width="{px * len(items)}" height="{px}">
  <div class="names" aria-hidden="true">{spans}</div>
  <img class="true" src="{src}" alt="{label} at true size on a 1920 px wide screen: {names}" width="{round(px * len(items) * TRUE)}" height="{round(px * TRUE)}">
  <span class="truelabel">true size</span>
</figure>'''


def lineup(out, model, label, px=PX):
    strip = Image.new('RGB', (px * len(UNITS), px))
    for i, (u, *_r) in enumerate(UNITS):
        im = painting(out, ROUND, model, u)
        if im:
            strip.paste(tile(im, px), (i * px, 0))
    names = ', '.join(t for _, t, *_r in UNITS)
    spans = ''.join(f'<span>{t}<code>{code(ROUND, model, u)}</code></span>' for u, t, *_r in UNITS)
    src = uri(strip)
    return f'''<figure class="lineup">
  <figcaption>{label}</figcaption>
  <img class="px" src="{src}" alt="{label} at 64 px per tile, enlarged: {names}" width="{px * len(UNITS)}" height="{px}">
  <div class="names" aria-hidden="true">{spans}</div>
  <img class="true" src="{src}" alt="{label} at true size on a 1920 px wide screen: {names}" width="{round(px * len(UNITS) * TRUE)}" height="{round(px * TRUE)}">
  <span class="truelabel">true size</span>
</figure>'''


def main(out):
    look = uri(Image.open(os.path.join(out, 'syn5_ref_look.jpg')).convert('RGB').resize((360, 360), Image.LANCZOS),
               'JPEG')
    legs = uri(Image.open(os.path.join(out, 'syn5_ref_legs.jpg')).convert('RGB'), 'JPEG')
    look = shot(look, 'The look reference, S4-N-GH: round 4\'s holstered Guard by Nano Banana 2, head to waist: '
                'goggles, rounded respirator, chest plate, blue shoulders and sleeves', 360, 'S4-N-GH')
    legs = shot(legs, 'The legs reference, S3-P-GU: round 3\'s Guard by Pro, from the waist down: slim dark frames '
                'on a curved leaf spring', 448, 'S3-P-GU')
    rows = ''.join(lineup(out, m, label) for m, label in MODELS)
    picks = strip(out, STRIP, 'Your picks, in the new colours')
    edit_rows = ''.join(f'''<section class="unit" aria-labelledby="e-{key}">
  <div class="unithead"><h3 id="e-{key}">{title}</h3><span class="size">{path}</span></div>
  <p class="desc">{text}</p>
  <div class="trio">{''.join(card(Image.open(os.path.join(out, f)).convert('RGB'), label, title, label_code=c) for c, f, label in cards)}</div>
</section>''' for key, title, path, text, cards in EDITS)
    edit_notes = ''.join(f'<li>{n}</li>' for n in EDIT_NOTES)
    units = []
    for key, title, role, desc in UNITS:
        cards = [card(Image.open(os.path.join(out, INPUTS, f'{key}.png')).convert('RGB'), 'Our block-out', title,
                      label_code=code(ROUND, None, key))]
        for m, label in MODELS:
            im = painting(out, ROUND, m, key)
            if im:
                cards.append(card(im, label, title, label_code=code(ROUND, m, key)))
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
/* Layout: a review sheet, kept short (the user: "so many images" caused confusion). The round's two references
   beside the ask, the four at game size, notes, then one band per unit: block-out and the two paintings. Every
   image carries its code in the corner. */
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
.introrow {{ display: grid; grid-template-columns: minmax(0, 1fr) 240px 240px; gap: 16px; align-items: start }}
.introtext {{ display: grid; gap: 10px }}
.ref {{ margin: 0; display: grid; gap: 6px; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 10px }}
.ref img {{ width: 100%; height: auto; border-radius: 4px; display: block }}
.ref figcaption {{ font-size: .8rem; color: var(--muted) }}
.lineups {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px }}
.picks {{ max-width: 520px }}
.lineup {{ margin: 0; display: grid; gap: 6px; min-width: 0 }}
.lineup img.px {{ width: 100%; height: auto; image-rendering: pixelated; border-radius: 3px; display: block }}
.lineup img.true {{ max-width: 100%; height: auto; border-radius: 2px; display: block; margin-top: 6px }}
.truelabel {{ font: .75rem var(--mono); color: var(--muted) }}
.lineup figcaption, .card figcaption {{ font: 500 .8rem var(--mono); letter-spacing: .05em; text-transform: uppercase; color: var(--muted) }}
.names {{ display: grid; grid-template-columns: repeat(var(--n, {len(UNITS)}), minmax(0, 1fr)); font: .75rem var(--mono); color: var(--muted); text-align: center }}
.names span {{ min-width: 0; overflow-wrap: anywhere }}
ul {{ margin: 0; padding-left: 20px; display: grid; gap: 6px; max-width: 75ch }}
.unit {{ border-top: 1px solid var(--line); padding-top: 22px }}
.unithead {{ display: flex; flex-wrap: wrap; gap: 6px 12px; align-items: baseline }}
.size {{ font: .8rem var(--mono); color: var(--muted) }}
.desc {{ color: var(--muted) }}
.trio {{ display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px }}
.card {{ margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 12px; display: grid; gap: 10px; min-width: 0; align-content: start }}
.big {{ width: 100%; height: auto; display: block; border-radius: 4px }}
.shot {{ position: relative }}
.code {{ position: absolute; top: 6px; left: 6px; font: 600 .72rem var(--mono); letter-spacing: .03em; color: #fff; background: rgba(12, 14, 14, .78); padding: 1px 6px; border-radius: 4px }}
.names code {{ display: block; font: .68rem var(--mono); color: var(--muted) }}
.small {{ display: flex; gap: 12px; flex-wrap: wrap; align-items: end }}
.small div {{ display: grid; gap: 4px; justify-items: start }}
.small img {{ border-radius: 2px; display: block }}
.small img.px {{ width: 128px; height: 128px; image-rendering: pixelated }}
.small span {{ font: .75rem var(--mono); color: var(--muted) }}
footer {{ color: var(--muted); font-size: .85rem; display: grid; gap: 6px; border-top: 1px solid var(--line); padding-top: 16px }}
code {{ font-family: var(--mono); font-size: .85em }}
@media (max-width: 860px) {{ .trio, .lineups {{ grid-template-columns: minmax(0, 1fr) }} .introrow {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} .introtext {{ grid-column: 1 / -1 }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Syndicate · round 5, with your edits</p>
    <h1>Syndicate Infantry Concepts</h1>
    <p>Your notes on round 5, applied as edits of the paintings you picked: S5-P-GR's launcher clipped onto the arm like the laser and its eyepiece lit brighter, S5-N-GU's laser a little larger and more complex, S5-N-AG's pickaxe kept. Then your last change: all-black clothes, with the player colour on the chest-plate straps, part of the chest plate and the battery pack.</p>
    <p class="muted">Every image has a code in its corner, the same wherever it appears: S5-P-GU is round 5, Pro, Guard; N is Nano Banana 2, B our block-out; a number after it is an edit of that painting (S5-N-GU3).</p>
    <p class="ask"><b>To answer:</b> amber or green for the Grenadier's eye, S5-P-GR7 or S5-P-GR8? Is the player colour on the gear right, and enough at game size? And are these three the Syndicate infantry now, or what's still off?</p>
  </div>
  <section aria-labelledby="edits">
    <h2 id="edits">Your picks, in the new colours</h2>
    <div class="picks">{picks}</div>
    <ul>{edit_notes}</ul>
  </section>
  {edit_rows}
  <section aria-labelledby="round5" class="unit">
    <h2 id="round5">Round 5</h2>
    <div class="introrow">
      <div class="introtext">
        <p>Round 5, from your notes on round 4. The look follows S4-N-GH, the holstered Guard you called the best, with two changes: a true-black jumpsuit like the Agent's instead of charcoal, and the Agent's close-fitting hood instead of a helmet. All three units wear S4-N-GH's goggles and rounded respirator. The legs follow S3-P-GU: slim frames on a curved leaf spring, no heavy plates. A belt joins the leg frames across the hips. The Guard carries a bigger battery for its laser, and a chest plate. Each painting got these two references beside our block-out.</p>
      </div>
      <figure class="ref">
        {look}
        <figcaption>The look: S4-N-GH, head to waist, now with a black suit and a hood</figcaption>
      </figure>
      <figure class="ref">
        {legs}
        <figcaption>The legs: S3-P-GU, from the waist down</figcaption>
      </figure>
    </div>
  </section>
  <section aria-labelledby="lineup">
    <h2 id="lineup">Round 5 at game size</h2>
    <p class="muted">One tile per unit at 64 px per tile, enlarged to inspect; under each strip, the same at true size, as a 1920 px wide screen shows them (28 tiles across).</p>
    <div class="lineups">{rows}</div>
  </section>
  <section aria-labelledby="notes">
    <h2 id="notes">What I saw in round 5</h2>
    <ul>{notes}</ul>
  </section>
  {''.join(units)}
  <footer>
    <p>Concept images are reference only and never ship in the game. Made 2026-12-16 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code> over Blender block-outs; scripts and prompts in <code>art/studies/0005_infantry/</code> (<code>figures_syn5.py</code>, <code>prompts_syn5/</code>, retries <code>prompts_syn5r/</code>, edits <code>prompts_syn5e/</code> and <code>eye_light.py</code>; earlier rounds: <code>figures_syn2.py</code> to <code>figures_syn4.py</code> and their prompts). Sizes are placeholders until the design settles them. Round 1, all four factions: <a href="https://claude.ai/artifact/Gs6Kou5mPXMiND9ddMGKMN">Infantry Concepts</a>. The GDO: <a href="https://claude.ai/artifact/VjgTRCjiHipn39d9gQ3gfi">GDO Infantry Concepts</a>.</p>
  </footer>
</main>
'''
    path = os.path.join(out, 'syndicate_infantry.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])
