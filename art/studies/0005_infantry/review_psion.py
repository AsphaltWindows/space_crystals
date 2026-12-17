"""Study 0005, Colonists: the Psion's review page, round 1.

The user, 2026-12-16: "Let's do Psion", then, while round 1 was being made: "His armor can look different since he's more
of an elite fighter" and "But maybe we can keep A regular helmet but without the face mask".

Round 1 edits the chosen Legionnaire (Sabre), L3-N-LC28, by Nano Banana Pro (prompts_col19e/): the sabre becomes a
glaive (the design's psionic glaive, a long-hafted blade), the holstered gun goes (it is the Psion's one weapon), and
the face is uncovered (the design: open-faced helmet or bare head). Then three elite armours (ar) on the dreadlocks
head, and the Legionnaire's helmet without its face mask (hm) on those and on the Legionnaire's armour.

python3 review_psion.py OUT_DIR   (reads OUT_DIR/col19e and col9e; writes OUT_DIR/col19f (coded copies, CODES.txt)
and OUT_DIR/psion.html)
"""
import base64
import io
import os
import sys

from PIL import Image

from review import tile

BOX = (180, 20, 900, 760)        # the figure and the whole glaive, in the Legionnaire's frame
HEAD = (430, 70, 630, 270)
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
]
MAIN = ['L3-N-PS9', 'L3-N-PS10', 'L3-N-PS11', 'L3-N-PS12']
EARLIER = ['L3-N-PS2', 'L3-N-PS3', 'L3-N-PS4', 'L3-N-PS5', 'L3-N-PS6', 'L3-N-PS7', 'L3-N-PS8']
LEGION = ('L3-N-LC28', 'col9e/L3-N-LC28.jpg', 'The Legionnaire (Sabre), chosen')


def uri(im, fmt='JPEG'):
    buf = io.BytesIO()
    im.save(buf, fmt, **({'quality': 86, 'optimize': True} if fmt == 'JPEG' else {}))
    return f'data:image/{fmt.lower()};base64,' + base64.b64encode(buf.getvalue()).decode()


def card(im, code, label, box, cls=''):
    c = im.crop(box)
    return (f'<figure class="{cls}"><img src="{uri(c)}" width="{c.width}" height="{c.height}" alt="{label}, {code}">'
            f'<figcaption><span>{label}</span><code>{code}</code></figcaption></figure>')


def game(im, code, label):
    t = tile(im, 64)
    big = t.resize((256, 256), Image.NEAREST)
    return (f'<figure class="gs"><div class="gsrow"><img class="px" src="{uri(big, "PNG")}" width="256" height="256" '
            f'alt="{label} at game size, four times enlarged"><img class="px one" src="{uri(t, "PNG")}" width="64" '
            f'height="64" alt="{label} at game size"></div><figcaption><span>{label}</span><code>{code}</code>'
            f'</figcaption></figure>')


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
    lc = Image.open(os.path.join(out, LEGION[1])).convert('RGB')
    main_cards = ''.join(card(ims[c][0], c, ims[c][1], BOX) for c in MAIN)
    heads = ''.join(card(ims[c][0], c, ims[c][1], HEAD, 'head') for c in MAIN) + card(lc, LEGION[0], LEGION[2], HEAD, 'head')
    games = ''.join(game(ims[c][0], c, ims[c][1]) for c in MAIN) + game(lc, LEGION[0], LEGION[2])
    earlier = ''.join(card(ims[c][0], c, ims[c][1], BOX, 'small') for c in EARLIER)
    html = f'''<title>Psion Concepts</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@600&family=IBM+Plex+Sans:wght@400;500&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* A review sheet: the four candidates large, then their heads, then at game size, then what came before. */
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
.muted {{ color: var(--muted) }}
.ask {{ background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 10px 14px }}
section {{ display: grid; gap: 12px }}
section > header {{ display: grid; gap: 4px; border-bottom: 1px solid var(--line); padding-bottom: 6px }}
.grid {{ display: grid; gap: 10px; grid-template-columns: repeat(4, minmax(0, 1fr)) }}
.grid.five {{ grid-template-columns: repeat(5, minmax(0, 1fr)) }}
.grid.seven {{ grid-template-columns: repeat(7, minmax(0, 1fr)) }}
figure {{ margin: 0; display: grid; gap: 6px; min-width: 0; align-content: start }}
figure img {{ display: block; width: 100%; max-width: 100%; height: auto; border-radius: 4px }}
figcaption {{ display: flex; flex-wrap: wrap; justify-content: space-between; gap: 2px 8px; font-size: .9rem }}
figcaption span {{ font-weight: 500 }}
.small figcaption {{ font-size: .8rem }}
code {{ font: .75rem var(--mono); color: var(--muted) }}
.gsrow {{ display: flex; align-items: end; gap: 10px; flex-wrap: wrap }}
.px {{ image-rendering: pixelated; border-radius: 0 }}
.gs .px {{ width: auto; max-width: 100% }}
.gs .px.one {{ width: 64px; height: 64px }}
@media (max-width: 1000px) {{ .grid, .grid.five {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} .grid.seven {{ grid-template-columns: repeat(3, minmax(0, 1fr)) }} }}
@media (max-width: 520px) {{ .grid.seven {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Colonists · the Psion, round 1</p>
    <h1>Psion Concepts</h1>
    <p>The Psion is drawn over your Legionnaire (Sabre), so it stands at the same size and in the same pose. The sabre is now the design's glaive: a long dark staff with a curved blade glowing pale violet. The holstered gun is gone, since the glaive is the Psion's only weapon. As you asked, each one wears the Legionnaire's helmet without its face mask, and the armour varies, since he is an elite fighter.</p>
    <p class="ask"><b>To answer:</b> which armour? And at game size his dusky face with glowing eyes reads much like the Legionnaire's dark visor (see "At game size"). Is that all right, or should more of the face show?</p>
  </div>
  <section aria-labelledby="armour">
    <header><h2 id="armour">Four armours, the helmet without its face mask</h2></header>
    <div class="grid">{main_cards}</div>
  </section>
  <section aria-labelledby="heads">
    <header><h2 id="heads">Up close, beside the Legionnaire</h2></header>
    <div class="grid five">{heads}</div>
  </section>
  <section aria-labelledby="game">
    <header><h2 id="game">At game size</h2><p class="muted">One tile is 64 px: four times enlarged, then at true size.</p></header>
    <div class="grid five">{games}</div>
  </section>
  <section aria-labelledby="earlier">
    <header><h2 id="earlier">Tried first: bare heads, another helmet, the armours with dreadlocks</h2><p class="muted">Made before your note about the helmet, on the Legionnaire's armour. The armours were tried on the dreadlocks head first.</p></header>
    <div class="grid seven">{earlier}</div>
  </section>
  <p class="muted">Edits by Nano Banana Pro of L3-N-LC28; scripts and prompts in <code>art/studies/0005_infantry/</code> (<code>review_psion.py</code>, <code>prompts_col19e/</code>).</p>
</main>
'''
    path = os.path.join(out, 'psion.html')
    open(path, 'w').write(html)
    print(path, f'{len(html) // 1024} KB')


if __name__ == '__main__':
    main(sys.argv[1])
