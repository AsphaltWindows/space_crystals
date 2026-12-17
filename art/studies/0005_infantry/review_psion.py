"""Study 0005, Colonists: the Psion's review page, rounds 1 and 2.

Round 1 (the user, 2026-12-16: "Let's do Psion", then "His armor can look different since he's more of an elite
fighter" and "But maybe we can keep A regular helmet but without the face mask"): Nano Banana Pro edits of the chosen
Legionnaire (Sabre), L3-N-LC28 (prompts_col19e/): the sabre made a glaive (the design's psionic glaive, a long-hafted
blade), the holstered gun gone (its one weapon), the face uncovered (ps: four heads); three elite armours on the
dreadlocks head (ar); the Legionnaire's helmet without its face mask on four armours (hm).

Round 2, the user on round 1: "I like the layered guards but maybe they're just a tad too wide, maybe we can make them a
little more form fitting. But I definitely like the removal of spherical shoulders"; "I think the handle of the weapon
is too long. Need a higher blade to handle ratio"; "Let's try the dreadlocks version but with some front protection
semi helmet/headband over the forehead". On L3-N-PS12 (the layered guards): the guards closer (gd, Pro); on the first
of those, L3-N-PS13: the dreadlocks with a forehead guard (hd, Nano Banana 2, with the round-1 dreadlocks cut out as
the reference) and a shorter handle (gl, gc, Nano Banana 2: Pro's daily quota was spent). My picks put together by
combine_col19.py.

python3 review_psion.py OUT_DIR   (reads OUT_DIR/col19e, col19 and col9e; writes OUT_DIR/col19f (coded copies,
CODES.txt) and OUT_DIR/psion.html)
"""
import base64
import io
import os
import sys

from PIL import Image

from review import tile

BOX = (180, 20, 900, 760)          # the figure and the whole glaive
SHOULDERS = (360, 140, 700, 480)
HEAD = (420, 60, 660, 300)
CODES = [  # (code, source, label)
    ('L3-N-PS1', 'col19e/ps_1_0.jpg', 'Open-faced helmet (first try: took a pack from its reference)'),
    ('L3-N-PS2', 'col19e/ps_2_0.jpg', 'Bare head, dreadlocks'),
    ('L3-N-PS3', 'col19e/ps_3_0.jpg', 'Bare head, fine tendrils'),
    ('L3-N-PS4', 'col19e/ps_4_0.jpg', 'Bare head, thick hair in a knot'),
    ('L3-N-PS5', 'col19e/ps_5_0.jpg', 'Open-faced helmet with a blue crest'),
    ('L3-N-PS6', 'col19e/ar_1_0.jpg', 'Lean plates, blue sash'),
    ('L3-N-PS7', 'col19e/ar_2_0.jpg', 'Psionic lines'),
    ('L3-N-PS8', 'col19e/ar_3_0.jpg', 'Layered shoulder guards'),
    ('L3-N-PS9', 'col19e/hm0_1_0.jpg', "The Legionnaire's armour"),
    ('L3-N-PS10', 'col19e/hm1_1_0.jpg', 'Lean plates, blue sash'),
    ('L3-N-PS11', 'col19e/hm2_1_0.jpg', 'Psionic lines'),
    ('L3-N-PS12', 'col19e/hm3_1_0.jpg', 'Layered shoulder guards'),
    ('L3-N-PS13', 'col19e/gd_1_0.jpg', 'Plates curved to the arm'),
    ('L3-N-PS14', 'col19e/gd_2_0.jpg', 'A third narrower'),
    ('L3-N-PS15', 'col19e/gd_3_0.jpg', 'Three plates'),
    ('L3-N-PS16', 'col19e/hd_1_0.jpg', 'Headband with a pearl plate'),
    ('L3-N-PS17', 'col19e/hd_2_0.jpg', 'Half helmet'),
    ('L3-N-PS18', 'col19e/hd_3_0.jpg', 'Blue headband'),
    ('L3-N-PS19', 'col19e/gl_1_0.jpg', 'Cut to the knees'),
    ('L3-N-PS20', 'col19e/gc_1_0.jpg', 'Cut to the hand at his hip'),
    ('L3-N-PS21', 'col19e/gl_3_0.jpg', 'Cut to the knees, a longer blade'),
    ('L3-N-PS22', 'col19/comb_hd1_gl3.png', 'PS13 guards, PS16 headband, PS21 glaive'),
]
LEGION = ('L3-N-LC28', 'col9e/L3-N-LC28.jpg', 'The Legionnaire (Sabre), chosen')
RATIO = {'L3-N-PS13': '2.8', 'L3-N-PS19': '2.3', 'L3-N-PS20': '1.8', 'L3-N-PS21': '1.2'}  # handle / blade, measured


def uri(im, fmt='JPEG'):
    buf = io.BytesIO()
    im.save(buf, fmt, **({'quality': 86, 'optimize': True} if fmt == 'JPEG' else {}))
    return f'data:image/{fmt.lower()};base64,' + base64.b64encode(buf.getvalue()).decode()


def caption(code, label, note=''):
    note = f'<small>{note}</small>' if note else ''
    return f'<figcaption><span>{label}</span><code>{code}</code>{note}</figcaption>'


def card(im, code, label, box, cls='', note=''):
    c = im.crop(box)
    return (f'<figure class="{cls}"><img src="{uri(c)}" width="{c.width}" height="{c.height}" alt="{label}, {code}">'
            f'{caption(code, label, note)}</figure>')


def game(im, code, label):
    t = tile(im, 64)
    big = t.resize((256, 256), Image.NEAREST)
    return (f'<figure class="gs"><div class="gsrow"><img class="px" src="{uri(big, "PNG")}" width="256" height="256" '
            f'alt="{label} at game size, four times enlarged"><img class="px one" src="{uri(t, "PNG")}" width="64" '
            f'height="64" alt="{label} at game size"></div>{caption(code, label)}</figure>')


def section(sid, title, note, cols, body):
    note = f'<p class="muted">{note}</p>' if note else ''
    return (f'<section aria-labelledby="{sid}"><header><h2 id="{sid}">{title}</h2>{note}</header>'
            f'<div class="grid c{cols}">{body}</div></section>')


def main(out):
    os.makedirs(os.path.join(out, 'col19f'), exist_ok=True)
    ims = {}
    with open(os.path.join(out, 'col19f', 'CODES.txt'), 'w') as f:
        for code, src, label in CODES:
            im = Image.open(os.path.join(out, src)).convert('RGB')
            if im.size != (1024, 1024):
                im = im.resize((1024, 1024), Image.LANCZOS)
            im.save(os.path.join(out, 'col19f', code + '.jpg'), quality=95)
            ims[code] = (im, label)
            f.write(f'{code}\t{src}\t{label}\n')
    ims[LEGION[0]] = (Image.open(os.path.join(out, LEGION[1])).convert('RGB'), LEGION[2])

    def row(codes, box, cls='', notes=None, labels=None):
        return ''.join(card(ims[c][0], c, (labels or {}).get(c, ims[c][1]), box, cls, (notes or {}).get(c, ''))
                       for c in codes)

    def games(codes, labels=None):
        return ''.join(game(ims[c][0], c, (labels or {}).get(c, ims[c][1])) for c in codes)

    guard_labels = {'L3-N-PS12': 'Round 1: layered guards'}
    glaive_labels = {'L3-N-PS13': 'Before: the full handle'}
    together = ['L3-N-PS12', 'L3-N-PS22', 'L3-N-LC28']
    tog_labels = {'L3-N-PS12': 'Round 1: layered guards', 'L3-N-PS22': 'Round 2: my picks together'}
    guards = ['L3-N-PS12', 'L3-N-PS13', 'L3-N-PS14', 'L3-N-PS15']
    heads = ['L3-N-PS16', 'L3-N-PS17', 'L3-N-PS18', 'L3-N-PS8']
    head_labels = {'L3-N-PS8': 'Round 1: the dreadlocks'}
    glaives = ['L3-N-PS13', 'L3-N-PS19', 'L3-N-PS20', 'L3-N-PS21']
    ratio = {c: f'handle about {r} times the blade' for c, r in RATIO.items()}
    body = (
        section('together', 'My picks, put together', 'The guards of PS13, the headband of PS16 and the glaive of '
                'PS21 in one painting, beside round 1 and the Legionnaire. The rows below show each change on its own.',
                3, row(together, BOX, labels=tog_labels) + games(together, tog_labels))
        + section('guards', '1. Shoulder guards, closer to the body', 'No round shoulder pads in any of them. PS13 '
                  'keeps the blue top plate. PS14 and PS15 fit closer, but the blue shrinks to the cords and an edge, '
                  'and the guards start to look round. Putting the blue back on PS14 gave a round blue dome, so it is '
                  'not shown.', 4, row(guards, SHOULDERS, labels=guard_labels) + games(guards, guard_labels))
        + section('heads', '2. Dreadlocks with a forehead guard', 'Painted on PS13. At game size the half helmet '
                  'reads as a pale head, much like the helmet. The headband leaves the head dark with a pale spot. The '
                  'blue band puts player colour on the head, but its tails stream out to the side and the face was '
                  'repainted a little.', 4, row(heads, HEAD, labels=head_labels) + games(heads, head_labels))
        + section('glaive', '3. A shorter handle', 'Painted on PS13 with its helmet: the glaive is the same whatever '
                  'the head. Lengths measured along the painting, from the cap at the lower end to the blade\'s '
                  'fitting.', 4, row(glaives, BOX, notes=ratio, labels=glaive_labels) + games(glaives, glaive_labels))
        + section('round1', 'Round 1: four armours, the helmet without its face mask', '', 4,
                  row(['L3-N-PS9', 'L3-N-PS10', 'L3-N-PS11', 'L3-N-PS12'], BOX, 'small'))
        + section('earlier', 'Round 1, tried first: bare heads, another helmet, the armours with dreadlocks', '', 7,
                  row(['L3-N-PS2', 'L3-N-PS3', 'L3-N-PS4', 'L3-N-PS5', 'L3-N-PS6', 'L3-N-PS7', 'L3-N-PS8'], BOX,
                      'small')))
    html = f'''<title>Psion Concepts</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@600&family=IBM+Plex+Sans:wght@400;500&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* A review sheet: the picks together, then one row per change to choose from, then the earlier round. */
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
main {{ max-width: 1440px; margin: 0 auto; display: grid; gap: 28px }}
.intro {{ display: grid; gap: 8px; max-width: 75ch }}
.eyebrow {{ margin: 0; font: 500 .78rem var(--mono); letter-spacing: .08em; text-transform: uppercase; color: var(--accent) }}
h1, h2 {{ font-family: var(--display); font-weight: 600; margin: 0; letter-spacing: .01em; text-wrap: balance }}
h1 {{ font-size: 1.9rem }}
h2 {{ font-size: 1.3rem }}
p {{ margin: 0 }}
.muted {{ color: var(--muted); max-width: 95ch }}
.ask {{ background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 10px 14px }}
section {{ display: grid; gap: 12px }}
section > header {{ display: grid; gap: 4px; border-bottom: 1px solid var(--line); padding-bottom: 6px }}
.grid {{ display: grid; gap: 10px }}
.c3 {{ grid-template-columns: repeat(3, minmax(0, 1fr)) }}
.c4 {{ grid-template-columns: repeat(4, minmax(0, 1fr)) }}
.c7 {{ grid-template-columns: repeat(7, minmax(0, 1fr)) }}
figure {{ margin: 0; display: grid; gap: 6px; min-width: 0; align-content: start }}
figure img {{ display: block; width: 100%; max-width: 100%; height: auto; border-radius: 4px }}
figcaption {{ display: flex; flex-wrap: wrap; justify-content: space-between; gap: 2px 8px; font-size: .9rem }}
figcaption span {{ font-weight: 500 }}
figcaption small {{ flex-basis: 100%; color: var(--accent); font: 500 .8rem var(--mono); font-variant-numeric: tabular-nums }}
.small figcaption {{ font-size: .8rem }}
code {{ font: .75rem var(--mono); color: var(--muted) }}
.gsrow {{ display: flex; align-items: end; gap: 10px; flex-wrap: wrap }}
.px {{ image-rendering: pixelated; border-radius: 0 }}
.gs .px {{ width: auto; max-width: 100% }}
.gs .px.one {{ width: 64px; height: 64px }}
@media (max-width: 1000px) {{ .c4 {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} .c7 {{ grid-template-columns: repeat(3, minmax(0, 1fr)) }} }}
@media (max-width: 620px) {{ .c3 {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} }}
@media (max-width: 520px) {{ .c7 {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Colonists · the Psion, round 2</p>
    <h1>Psion Concepts</h1>
    <p>Your three notes on round 1: the layered guards a little narrower and closer to the body, with no round shoulder pads; the dreadlocks with a guard over the forehead; and a shorter handle, so the blade makes up more of the glaive. Each change is shown on its own over the same painting, so you can choose each separately. My picks are put together first.</p>
    <p class="ask"><b>To answer:</b> one choice in each numbered row: the guards, the forehead guard and the glaive. My picks are PS13, PS16 and PS21.</p>
  </div>
  {body}
  <p class="muted">Edits of L3-N-LC28 by Nano Banana Pro (round 1, the guards) and Nano Banana 2 (the heads and handles: Pro's daily quota was spent). Scripts and prompts in <code>art/studies/0005_infantry/</code> (<code>review_psion.py</code>, <code>combine_col19.py</code>, <code>prompts_col19e/</code>).</p>
</main>
'''
    path = os.path.join(out, 'psion.html')
    open(path, 'w').write(html)
    print(path, f'{len(html) // 1024} KB')


if __name__ == '__main__':
    main(sys.argv[1])
