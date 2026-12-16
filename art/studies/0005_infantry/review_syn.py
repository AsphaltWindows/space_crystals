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


# The latest options per unit (user, 2026-12-16: "Show me the latest options for each unit (3 panels with labeled
# options and in-game size look)"): (unit, [(code, file in OUT_DIR, label)]). The player colour stays on the
# jumpsuit (the user turned down the colour on the gear, S5-P-GR7/8, S5-N-GU3, S5-N-AG1: this page's version 4).
# The picks (user, 2026-12-16): "green eye for everyone. Chest plate should be guard only. Grenadier and agent should
# have something like what the agent in s5-p-ag has", then "S5-P-GR9 and S5-N-AG2 is what we went".
PANELS = [
    ('Agent', [('S5-N-AG2', 'syn5e/S5-N-AG2.png', 'Harness, pickaxe, green eye')]),
    ('Grenadier', [('S5-P-GR9', 'syn5e/S5-P-GR9.png', 'Harness, clipped launcher, green eye')]),
    ('Guard', [('S5-N-GU4', 'syn5e/S5-N-GU4.png', 'Chest plate, larger laser, green eye')]),
]
PANEL_NOTES = [
    'S5-N-AG2: S5-N-AG with its chest plate swapped for S5-P-AG\'s harness (a Pro edit, given S5-P-AG\'s torso), its '
    'pickaxe kept, its eye lit green by me.',
    'S5-P-GR9: S5-P-GR with the launcher clipped onto the arm frame (S5-P-GR3), the chest plate swapped for the harness, '
    'its eye lit green.',
    'S5-N-GU4: S5-N-GU with the larger laser (S5-N-GU2) and its cybernetic eye lit green.',
    'At 64 px the blue shoulders and sleeves carry the player colour, the amber packs show as points of light and the '
    'Guard\'s laser reads by its red. The eye lights don\'t show at that size.',
    'They are saved as the faction\'s concept references (previews/agent, grenadier, guard), and the style guide now '
    'records the Syndicate look.',
]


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
    panels = ''.join(f'''<section class="panel" aria-labelledby="p-{title.lower()}" style="--n: {len(opts)}">
  <h3 id="p-{title.lower()}">{title}</h3>
  <div class="opts">{''.join(card(Image.open(os.path.join(out, f)).convert('RGB'), label, title, label_code=c) for c, f, label in opts)}</div>
</section>''' for title, opts in PANELS)
    panel_notes = ''.join(f'<li>{n}</li>' for n in PANEL_NOTES)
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
main {{ max-width: 1400px; margin: 0 auto; display: grid; gap: 32px }}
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
.panels {{ display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; align-items: start }}
.panel {{ background: var(--panel); border: 1px solid var(--line); border-radius: 10px; padding: 12px; display: grid; gap: 10px; min-width: 0 }}
.opts {{ display: grid; grid-template-columns: repeat(var(--n), minmax(0, 1fr)); gap: 10px }}
.panel .card {{ border: 0; padding: 0; background: none }}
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
@media (max-width: 1100px) {{ .panels {{ grid-template-columns: minmax(0, 1fr) }} }}
@media (max-width: 860px) {{ .trio, .lineups {{ grid-template-columns: minmax(0, 1fr) }} .introrow {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} .introtext {{ grid-column: 1 / -1 }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Syndicate · the picks</p>
    <h1>Syndicate Infantry Concepts</h1>
    <p>The Syndicate infantry as you picked them: S5-N-AG2, S5-P-GR9 and S5-N-GU4. A green eye light on all three, a chest plate on the Guard only and S5-P-AG's black webbing harness on the Agent and the Grenadier; the player colour stays on the jumpsuit's shoulders and sleeves. The options before this are in this page's version 5, the colour on the gear in version 4.</p>
    <p class="muted">Every image has a code in its corner, the same wherever it appears: S5-P-GU is round 5, Pro, Guard; N is Nano Banana 2, B our block-out; a number after it is an edit of that painting (S5-N-GU4).</p>
    <p class="ask"><b>Next:</b> the holstered Guard with the new laser, if you want that pose kept; then the Cults or the Colonists infantry, or the first 3D model.</p>
  </div>
  <section aria-labelledby="options">
    <h2 id="options">The picks</h2>
    <div class="panels">{panels}</div>
    <ul>{panel_notes}</ul>
  </section>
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
