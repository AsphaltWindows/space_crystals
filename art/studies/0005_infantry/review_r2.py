"""Study 0005 GDO review page: the GDO infantry with realistic proportions (round 2), the user's changes to the
Field Engineer and Drone Operator (round 3), a height ladder, game-size views.

python3 review_r2.py OUT_DIR   (OUT_DIR holds r1/, and inputs_r2/, r2/, inputs_r3/, r3/ from make_inputs.py and
run.sh; writes OUT_DIR/gdo_infantry.html)
"""
import glob
import os
import sys

from PIL import Image

from review import MODELS, tile, uri

ROUND = 'r2'
CLOSE = (128, 0, 896, 768)
LADDER_MODEL = 'gemini-3.1-flash-image'  # its grounds came out the most even across the four builds
PX = 64  # native pixels per tile: the user's choice, 2026-12-16 (A0001 part 3, A0002)
TRUE = 1920 / 28 / PX  # on-screen scale at 1920 px wide, 28 tiles across (core/camera.md > Zoom): about 1.07

UNITS = [
    ('peacekeeper', 'Peacekeeper', 'Basic infantry · armoured',
     'A hired operator, well armed but rarely expecting a fight. Corporate private security: plate armour over a '
     'fitted suit, a closed helmet, a compact one-handed weapon and a ballistic shield.'),
    ('rocketman', 'Rocketman', 'Missile infantry · no armour',
     'A demolitions specialist who counts on others for protection. No body armour, as you said, so he is the '
     'slimmest: a light helmet with goggles, a thin vest, a launcher at its real size and two spare missiles.'),
    ('field_engineer', 'Field Engineer', 'Repairs and builds · no weapon',
     'My proposal, since the design gives no look: work coveralls, a vest with player-colour stripes, a hard hat '
     'with a lamp, a tool pack with a hose to a repair torch, and a toolbox.'),
    ('drone_operator', 'Drone Operator', 'Flies one suicide drone · no weapon',
     'My proposal, since the design gives no look: a light vest, a helmet with an eyepiece and an antenna, the '
     'folded drone upright on its back, and a controller in both hands.'),
]

# The units the user changed in round 3 (2026-12-16), with what changed; the others stay at round 2.
REVISED = {
    'field_engineer': 'Your change: a bigger toolbox, carried on his shoulder with one hand.',
    'drone_operator': 'Your change: the drone on his back more prominent: bigger, lighter, its rotor guards '
                      'standing out past the shoulders and hips.',
}


# The user's pick per unit (2026-12-16): "Peacekeeper I like 2nd row. Rocketman and engineer 1st row, drone operator
# 2nd row" (the line-up's rows: 1st Nano Banana Pro, 2nd Nano Banana 2). Copies: artifacts/art_director/previews/.
PICKS = {
    'peacekeeper': 'gemini-3.1-flash-image',
    'rocketman': 'gemini-3-pro-image',
    'field_engineer': 'gemini-3-pro-image',
    'drone_operator': 'gemini-3.1-flash-image',
}


# The Peacekeeper's gun (user, 2026-12-16: "make the Peacekeeper gun a little more prominent"): Nano Banana Pro edits
# of the picked painting (run_edits.sh, prompts_r4/), so only the gun changes.
GUN = [
    ('r2', 'gemini-3.1-flash-image_peacekeeper', 'Your pick', 'as you picked it'),
    ('r4', 'gun_1', '1 · Bigger', 'a third longer, same dark finish'),
    ('r4', 'gun_2', '2 · Bigger, lighter', 'a lighter steel finish'),
    ('r4', 'gun_3', '3 · Held out', 'bigger, lighter, clear of the body'),
]
GUN_PICK = 1

# The Drone Operator as a woman (user, 2026-12-16: "Lets make the drone operator a woman"): Nano Banana Pro edits of
# the picked painting (run_edits.sh, prompts_r5/), so only the person changes.
WOMAN = [
    ('r3', 'gemini-3.1-flash-image_drone_operator', 'Your pick', 'as you picked it'),
    ('r5', 'woman_1', '1 · A woman', 'her face; the eyepiece is gone'),
    ('r5', 'woman_2', '2 · A woman, ponytail', 'keeps the eyepiece'),
]
WOMAN_PICK = 2

# The picks after the user's edits: (round, file stem) replacing the unit's original painting.
FINAL = {
    'peacekeeper': ('r4', 'gun_1'),
    'drone_operator': ('r5', 'woman_2'),
}


def latest(unit):
    return ('r3', 'inputs_r3') if unit in REVISED else (ROUND, 'inputs_r2')


LADDER = [
    ('r1', 'peacekeeper', 'Round 1', '28 su, stocky'),
    (ROUND, 'peacekeeper_h28', 'Slim', '28 su, as tall as round 1'),
    (ROUND, 'peacekeeper', 'Slim', '35 su, a quarter taller'),
    (ROUND, 'peacekeeper_h42', 'Slim', '42 su, half again as tall'),
]
PICK = 2

NOTES = [
    'Both models drew the four as one team: gunmetal armour, charcoal suits, blue shoulders. With real proportions '
    'they read as people rather than toys.',
    'At 64 px per tile each unit is told apart by one big shape: the Peacekeeper\'s shield, the Rocketman\'s '
    'launcher, the Field Engineer\'s blue toolbox on his shoulder and striped vest, the Drone Operator\'s drone '
    'with its four rotor rings.',
    'Your changes: the toolbox is bigger and rides on his shoulder (Nano Banana Pro painted the whole box in player '
    'colour, not just the lid), and the drone now stands out past his shoulders and hips. Their different outfits '
    'over the chest, a striped work vest and an armour vest, stay as you liked them.',
    'You chose 64 px per tile, so this page shows only that scale: enlarged to inspect, and at true size, as a '
    '1920 px wide screen shows it (28 tiles across).',
    'Height: at 64 px per tile my pick is 35 su. It keeps the figures slim and about as present on screen as round '
    '1\'s stocky ones. 42 su reads bigger still, but makes infantry look large next to vehicles and buildings, whose '
    'sizes are still open.',
    'The Rocketman is the slimmest, as you said: both models gave him a thin vest and goggles and no plates.',
    'The gunmetal is still darker than the ground, as in round 1, so the blue does most of the work. Lighter armour '
    'would read better; that belongs to the GDO paint scheme, which is still open.',
]


def painting(out, rnd, model, unit):
    f = sorted(glob.glob(os.path.join(out, rnd, f'{model}_{unit}_0.*')))
    return Image.open(f[0]).convert('RGB') if f else None


# Image codes (user, 2026-12-16: "every individual image have a small label code so I can reference them"):
# faction and round, maker, unit, e.g. S4-N-GH = Syndicate round 4, Nano Banana 2, Guard with its laser holstered.
MAKER = {'gemini-3-pro-image': 'P', 'gemini-3.1-flash-image': 'N', None: 'B'}
UNIT_CODE = {
    'peacekeeper': ('G', 'PK'), 'peacekeeper_h28': ('G', 'PK28'), 'peacekeeper_h42': ('G', 'PK42'),
    'rocketman': ('G', 'RM'), 'field_engineer': ('G', 'FE'), 'drone_operator': ('G', 'DO'),
    'agent': ('S', 'AG'), 'grenadier': ('S', 'GR'), 'guard': ('S', 'GU'), 'guard_holstered': ('S', 'GH'),
    'agent_legs_strut': ('S', 'AS'), 'agent_legs_hock': ('S', 'AJ'),
    'militant': ('C', 'MI'), 'legionnaire': ('L', 'LE'),
    'recruit': ('C', 'RE'), 'recruit_hood': ('C', 'RH'), 'gunner': ('C', 'GN'), 'disciple': ('C', 'DI'),
    'recruit_con': ('C', 'RC'), 'recruit_met': ('C', 'RM'), 'recruit_both': ('C', 'RB'),
    'militant_port': ('C', 'MP'), 'gunner_shoulder': ('C', 'GS'),
    'militant_con': ('C', 'MC'), 'militant_met': ('C', 'MM'), 'militant_both': ('C', 'MB'),
    'gunner_con': ('C', 'GC'), 'gunner_met': ('C', 'GM'), 'gunner_both': ('C', 'GB'),
    'disciple_staff': ('C', 'DS'), 'disciple_hands': ('C', 'DH'), 'disciple_lantern': ('C', 'DL'),
    'disciple_con': ('C', 'DC'), 'disciple_met': ('C', 'DM'), 'disciple_both': ('C', 'DB'),
    'legionnaire_slate': ('L', 'LS'), 'legionnaire_ridged': ('L', 'LR'), 'legionnaire_mottled': ('L', 'LM'),
    'legionnaire_bare': ('L', 'LB'), 'legionnaire_open': ('L', 'LO'), 'legionnaire_closed': ('L', 'LC'),
    'legionnaire_bare4': ('L', 'LB'), 'legionnaire_open4': ('L', 'LO'), 'legionnaire_closed4': ('L', 'LC'),
    'legionnaire_rifle5': ('L', 'LG'),  # G: holding its gun
    'legionnaire_rifle6': ('L', 'LG'),  # round 6: the gun at the shoulder
    'slinger_missile10': ('L', 'SM'), 'slinger_rifle10': ('L', 'SR'),  # the Slinger's two forms
    'slinger_missile11': ('L', 'SM'), 'slinger_rifle11': ('L', 'SR'),  # round 11: the launcher on a hinge
}


def code(rnd, model, unit, variant=''):
    """An image's label code: faction letter and round number, maker (P, N, or B for our block-out), unit."""
    faction, u = UNIT_CODE[unit]
    return f"{faction}{''.join(c for c in rnd if c.isdigit())}-{MAKER[model]}-{u}{variant}"


def shot(src, alt, w, label_code):
    """The big image with its code badge."""
    badge = f'<span class="code">{label_code}</span>' if label_code else ''
    return f'<div class="shot"><img class="big" src="{src}" alt="{alt}" width="{w}" height="{w}">{badge}</div>'


def views(im, alt):
    """The tile at 64 px: enlarged with hard pixels, and at true size on a 1920 px wide screen."""
    s = uri(tile(im, PX))
    t = round(PX * TRUE)
    return f'''<div class="small">
    <div><img class="px" src="{s}" alt="{alt} at 64 px per tile, enlarged" width="{PX}" height="{PX}"><span>enlarged</span></div>
    <div><img class="true" src="{s}" alt="{alt} at true size on a 1920 px wide screen" width="{t}" height="{t}"><span>true size</span></div>
  </div>'''


def card(im, label, title, pick=False, label_code=None):
    big = uri(im.crop(CLOSE).resize((768, 768), Image.LANCZOS), 'JPEG')
    tag = ' <span class="pick">your pick</span>' if pick else ''
    return f'''<figure class="card{' picked' if pick else ''}">
  <figcaption>{label}{tag}</figcaption>
  {shot(big, f'{title}, {label}: close-up' + (f' ({label_code})' if label_code else ''), 768, label_code)}
  {views(im, f'{title}, {label},')}
</figure>'''


def ladder_col(im, label, sub, pick, tag_text='my pick', who='Peacekeeper', label_code=None):
    big = uri(im.crop(CLOSE).resize((480, 480), Image.LANCZOS), 'JPEG')
    tag = f'<span class="pick">{tag_text}</span>' if pick else ''
    return f'''<figure class="rung{' picked' if pick else ''}">
  <figcaption><b>{label}</b> · {sub} {tag}</figcaption>
  {shot(big, f'{who}, {label.lower()}, {sub}: close-up' + (f' ({label_code})' if label_code else ''), 480, label_code)}
  {views(im, f'{who}, {sub},')}
</figure>'''


def lineup(out, model, label, px=PX):
    """One strip of the four units; model None takes each unit's pick."""
    strip = Image.new('RGB', (px * len(UNITS), px))
    codes = []
    for i, (u, *_r) in enumerate(UNITS):
        if model is None and u in FINAL:
            rnd, stem = FINAL[u]
            im = Image.open(sorted(glob.glob(os.path.join(out, rnd, f'{stem}_0.*')))[0]).convert('RGB')
            codes.append(code(rnd, 'gemini-3-pro-image', u, stem.rsplit('_', 1)[1]))
        else:
            im = painting(out, latest(u)[0], model or PICKS[u], u)
            codes.append(code(latest(u)[0], model or PICKS[u], u))
        if im:
            strip.paste(tile(im, px), (i * px, 0))
    names = ', '.join(t for _, t, *_r in UNITS)
    spans = ''.join(f'<span>{t}<code>{c}</code></span>' for (_, t, *_r), c in zip(UNITS, codes))
    src = uri(strip)
    tw = round(px * len(UNITS) * TRUE)
    return f'''<figure class="lineup">
  <figcaption>{label}</figcaption>
  <img class="px" src="{src}" alt="{label} at 64 px per tile, enlarged: {names}" width="{px * len(UNITS)}" height="{px}">
  <div class="names" aria-hidden="true">{spans}</div>
  <img class="true" src="{src}" alt="{label} at true size on a 1920 px wide screen: {names}" width="{tw}" height="{round(px * TRUE)}">
  <span class="truelabel">true size</span>
</figure>'''


def main(out):
    rungs = ''.join(ladder_col(painting(out, rnd, LADDER_MODEL, u), label, sub, i == PICK,
                               label_code=code(rnd, LADDER_MODEL, u))
                    for i, (rnd, u, label, sub) in enumerate(LADDER))
    rows = ''.join(lineup(out, m, label) for m, label in MODELS)
    picks = lineup(out, None, 'Your picks')
    guns = ''.join(ladder_col(Image.open(sorted(glob.glob(os.path.join(out, rnd, f'{stem}_0.*')))[0]).convert('RGB'),
                              label, sub, i == GUN_PICK, 'your pick',
                              label_code=code(rnd, 'gemini-3-pro-image', 'peacekeeper', stem[4:]) if stem.startswith('gun_')
                              else code(rnd, 'gemini-3.1-flash-image', 'peacekeeper'))
                   for i, (rnd, stem, label, sub) in enumerate(GUN))
    woman = ''.join(ladder_col(Image.open(sorted(glob.glob(os.path.join(out, rnd, f'{stem}_0.*')))[0]).convert('RGB'),
                               label, sub, i == WOMAN_PICK, 'your pick', 'Drone Operator',
                               label_code=code(rnd, 'gemini-3-pro-image', 'drone_operator', stem[6:])
                               if stem.startswith('woman_') else code(rnd, 'gemini-3.1-flash-image', 'drone_operator'))
                    for i, (rnd, stem, label, sub) in enumerate(WOMAN))
    units = []
    for key, title, role, desc in UNITS:
        rnd, inputs = latest(key)
        cards = [card(Image.open(os.path.join(out, inputs, f'{key}.png')).convert('RGB'), 'Our block-out', title,
                      label_code=code(rnd, None, key))]
        for m, label in MODELS:
            im = painting(out, rnd, m, key)
            if im:
                cards.append(card(im, label, title, pick=PICKS.get(key) == m, label_code=code(rnd, m, key)))
        change = ''
        if key in REVISED:
            cards.append(card(painting(out, ROUND, MODELS[0][0], key), f'Before · {MODELS[0][1]}', title,
                              label_code=code(ROUND, MODELS[0][0], key)))
            change = f'<p class="change">{REVISED[key]}</p>'
        grid = 'trio quad' if len(cards) == 4 else 'trio'
        units.append(f'''<section class="unit" aria-labelledby="u-{key}">
  <div class="unithead"><h3 id="u-{key}">{title}</h3><span class="size">{role}</span></div>
  <p class="desc">{desc}</p>
  {change}
  <div class="{grid}">{''.join(cards)}</div>
</section>''')
    notes = ''.join(f'<li>{n}</li>' for n in NOTES)
    html = f'''<title>GDO Infantry Concepts</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* Layout: a review sheet. The height question first (the Peacekeeper at four builds), then the four GDO infantry at
   game size, notes, and one band per unit with its block-out and both paintings. */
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
.ladder {{ display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px }}
.ladder.three {{ grid-template-columns: repeat(3, minmax(0, 1fr)) }}
.rung {{ margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 10px; display: grid; gap: 8px; min-width: 0; align-content: start }}
.rung.picked, .card.picked {{ border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent) }}
.picks {{ max-width: calc((100% - 14px) / 2) }}
@media (max-width: 860px) {{ .picks {{ max-width: 100% }} }}
.rung figcaption {{ font-size: .85rem; color: var(--muted) }}
.rung figcaption b {{ color: var(--fg); font-weight: 600 }}
.pick {{ font: 500 .7rem var(--mono); letter-spacing: .06em; text-transform: uppercase; color: var(--accent); border: 1px solid var(--accent); border-radius: 999px; padding: 0 7px; margin-left: 4px; white-space: nowrap }}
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
.trio.quad {{ grid-template-columns: repeat(4, minmax(0, 1fr)) }}
.change {{ border-left: 3px solid var(--accent); padding: 2px 0 2px 12px }}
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
@media (max-width: 860px) {{ .trio, .lineups {{ grid-template-columns: minmax(0, 1fr) }} .ladder, .trio.quad {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · GDO · rounds 2 and 3 · picked</p>
    <h1>GDO Infantry Concepts</h1>
    <p>The GDO's four infantry, thinner and more realistic as you asked: about seven heads tall, with real limb thickness and gear at its real size. The Rocketman wears no armour, so he is the slimmest. Round 3 makes your two changes: the Field Engineer's toolbox on his shoulder, and a more prominent drone on the Drone Operator's back. As before, I built clay figures at the game camera and two image models painted over them; each painting is one tile of ground, and shrunk to 64 pixels per tile, the scale you chose, it is what players will see.</p>
    <p class="ask"><b>Picked</b> (2026-12-16): you chose one painting per unit, marked <i>your pick</i> below. They are the references for the models, at 35 su tall and 64 px per tile.</p>
    <p class="ask"><b>Drone Operator</b> (2026-12-16): a woman, as you asked; you took 2, which keeps the eyepiece and adds a ponytail. It is now her reference, and the line-up of your picks shows her and the Peacekeeper's new gun.</p>
    <p class="ask"><b>Gun</b> (2026-12-16): you chose 1, a third longer in the same dark finish; the lighter one looked wrong to you. It is now the Peacekeeper's reference.</p>
  </div>
  <section aria-labelledby="woman">
    <h2 id="woman">The Drone Operator as a woman</h2>
    <p class="muted">Edits of the painting you picked, so only the person changes: her face, a slightly narrower build. At 64 px per tile the three look the same; she reads as a woman up close, and the 3D model will give her a woman's build.</p>
    <div class="ladder three">{woman}</div>
  </section>
  <section aria-labelledby="gun">
    <h2 id="gun">The Peacekeeper's gun</h2>
    <p class="muted">You asked for a more prominent gun. These are edits of the painting you picked, so only the gun changes. At game size, size alone barely shows; the lighter finish reads more, but looked wrong to you.</p>
    <div class="ladder">{guns}</div>
  </section>
  <section aria-labelledby="height">
    <h2 id="height">How tall?</h2>
    <p class="muted">The design limits how wide infantry are seen from above: they stay inside their 27 su circle. It doesn't limit how tall they are. A slim figure at round 1's height shrinks on screen, so I'd make them taller and keep their size in the game. Below, the Peacekeeper at each build, painted by Nano Banana 2.</p>
    <div class="ladder">{rungs}</div>
  </section>
  <section aria-labelledby="lineup">
    <h2 id="lineup">The four at game size, 35 su tall</h2>
    <p class="muted">One tile per unit at 64 px per tile, enlarged to inspect; under each strip, the same at true size, as a 1920 px wide screen shows them (28 tiles across). First your picks together, then each model's four.</p>
    <div class="picks">{picks}</div>
    <div class="lineups">{rows}</div>
  </section>
  <section aria-labelledby="notes">
    <h2 id="notes">What I see</h2>
    <ul>{notes}</ul>
  </section>
  {''.join(units)}
  <footer>
    <p>Concept images are reference only and never ship in the game. Made 2026-12-16 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code> over Blender block-outs; scripts and prompts in <code>art/studies/0005_infantry/</code> (<code>figures_r2.py</code>, <code>figures_r3.py</code>, <code>prompts_r2/</code>, <code>prompts_r3/</code>). Sizes are placeholders until the design settles them. Round 1, all four factions: <a href="https://claude.ai/artifact/Gs6Kou5mPXMiND9ddMGKMN">Infantry Concepts</a>.</p>
  </footer>
</main>
'''
    path = os.path.join(out, 'gdo_infantry.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])
