"""Build study 0004's review page: python3 review.py OUT_DIR -> OUT_DIR/tone_concepts.html

Each concept is shown large, and shrunk to the game's size: the frame spans 1.75 tiles, so 112 px at 64 px per
tile and 56 px at 32 px per tile (box filter), drawn enlarged with hard pixels.
"""
import base64
import io
import os
import sys

from PIL import Image

MODELS = [('gemini-3-pro-image', 'Nano Banana Pro'), ('gemini-3.1-flash-image', 'Nano Banana 2')]
ROUNDS = [
    {
        'id': 'r4', 'title': 'Round 4: wheel size', 'pick': 1, 'pick_label': 'your pick',
        'ladder': [
            ('inputs/pick_r3_gunmetal_nb2.jpg', '1 · Current wheels (round 3 pick)'),
            ('t4/gemini-3-pro-image_1_0.jpg', '2 · Bigger · Nano Banana Pro'),
            ('t4/gemini-3-pro-image_2_0.jpg', '3 · Much bigger · Nano Banana Pro'),
            ('t4/gemini-3.1-flash-image_2_0.jpg', '4 · Extreme · Nano Banana 2'),
        ],
        'notes': [
            'The small wheels come from our block-out. The wheels are a fifth of the truck\'s length, but the body sits low over them, covering their top half, and they stand barely 1 su out from its sides. Every painting copied that.',
            'Here my round 3 pick is painted again with bigger wheels that stand further out from the body. Pro kept everything else as it was.',
            'At 64 px per tile, the four wheels read as separate wheels from 3 on. At 32 px per tile they are only a few dark pixels in all four, which is one more reason for 64.',
            '<b>You chose 2, bigger</b>; I had suggested 3. Every painting in rounds 1 to 3 is now also painted with bigger wheels: compare them with the Wheels buttons at the top. <b>4</b> is fun but toy-like, closer to the cartoon end than the darker tone you want.',
            'The 3D model gets this wheel size once the Raptor\'s size is settled with the Designer (question A0001).',
        ],
    },
    {
        'id': 'r3', 'title': 'Round 3: advanced military', 'dir': 't3', 'input': 'raptor_B_se.png',
        'pick': ('1', 'gemini-3.1-flash-image'),
        'ref': 'Our block-out: GDO B, military olive',
        'tones': [
            ('1', 'Gunmetal grey', 'Matte medium gunmetal with charcoal details.'),
            ('2', 'Desert tan', 'Two-tone: light desert tan body, dark grey armour details.'),
            ('3', 'Slate green-grey', 'A modern muted slate green-grey with dark grey details.'),
        ],
        'notes': [
            'All six read as a well-funded military contractor rather than a civilian truck. Nano Banana 2 went furthest: angular composite armour and an armoured front, which look the most advanced.',
            'At game size, <b>2, desert tan</b>, reads best because it is the lightest. But it sits close to the Cults\' sand-and-rust scrap from the first faction page.',
            '<b>1, gunmetal grey</b>, keeps the factions apart (the Syndicate is near-black, the Cults rust and sand, the Colonists pearl or violet) and still reads on darker ground, with the blue popping.',
            '<b>3, slate green-grey</b>, is the most distinct hue, but the quietest at game size.',
            'Whichever you pick, I would rebuild the Raptor block-out to match its shapes, and judge it again at game size on real terrain.',
        ],
    },
    {
        'id': 'r2', 'title': 'Round 2: corporate', 'dir': 't2', 'input': 'raptor_A_se.png',
        'ref': 'Our block-out: GDO A, corporate white',
        'tones': [
            ('1', 'Clean corporate', 'Showroom-fresh off-white with graphite trim, a logo, a light bar; bright daylight.'),
            ('2', 'Corporate in the field', 'The same kit after weeks beyond the border: dust, mud, scuffs, stencils, '
                  'hazard stripes; warm light with the sun still high; the truck kept lighter than a darker ground.'),
            ('3', 'Dark corporate', 'Executive graphite with off-white and orange accents, tinted windows, a glowing '
                  'light bar; cooler, darker light.'),
        ],
        'notes': [
            'White kit does the readability work by itself: at game size the white trucks are the clearest of all twelve paintings.',
            '<b>2</b> is the direction I would take, Pro\'s version especially: worn corporate kit on a darker, quieter ground, warm light, short shadows. It is round 1\'s B mood with A\'s clarity. (Pro turned the ground grey; in the game the terrain is its own asset, and the point is that it stays darker and quieter than the units.)',
            '<b>3</b> is stylish and a little sinister, but a dark unit leans on its accents and lights to read. Worth keeping in mind for a faction that should look like black ops.',
            '<b>1</b> is the brochure: clean and readable, but it says showroom rather than beyond the border.',
        ],
    },
    {
        'id': 'r1', 'title': 'Round 1: tone', 'dir': 't1', 'input': 'raptor_B_se.png',
        'ref': 'Our block-out: GDO B, military olive',
        'tones': [
            ('A', 'Bright and playful', 'Saturated colours, glossy paint, chunkier shapes, sunny daylight.'),
            ('B', 'Darker, with a touch of caricature', 'Worn matte paint, dust and scuffs, contractor markings, a muted '
                  'palette where only player colour and lights are strong, a low warm sun.'),
            ('C', 'Grounded and realistic', 'Real proportions and materials, factory paint, neutral daylight.'),
        ],
        'notes': [
            'Both models kept the camera, the truck\'s layout and the player-colour panels. Pro stays closer to the block-out; Nano Banana 2 invents more (red missile tips, a longer bed, headlight beams).',
            'At game size, <b>A</b> reads best: the truck is the brightest thing on screen.',
            '<b>B</b> has the mood, but the khaki truck melts into the brown ground; only the player colour and the headlights carry it. Its low sun also throws long shadows, which would make every unit look bigger than its footprint.',
            '<b>C</b> is the plainest; too dull for a game that doesn\'t take itself too seriously.',
        ],
    },
]


EXTRA_CSS = """
.toolbar { position: sticky; top: 0; z-index: 2; display: flex; flex-wrap: wrap; gap: 8px 10px; align-items: center; padding: 10px 0; background: var(--bg); border-bottom: 1px solid var(--line) }
.toolbar .tlabel { font: 600 .8rem var(--mono); letter-spacing: .05em; text-transform: uppercase; color: var(--muted) }
.toolbar button { font: 500 .95rem var(--body); min-height: 36px; padding: 6px 14px; border: 1px solid var(--line); border-radius: 6px; background: var(--panel); color: var(--fg); cursor: pointer }
.toolbar button[aria-pressed="true"] { background: var(--accent); border-color: var(--accent); color: var(--bg) }
.toolbar button:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px }
.toolbar .hint { color: var(--muted); font-size: .85rem }
.v { display: grid; gap: 10px }
main.wheels-big .v.orig, main:not(.wheels-big) .v.bigw { display: none }
"""

SCRIPT = """<script>
(() => {
  const main = document.querySelector('main');
  const buttons = [...document.querySelectorAll('.toolbar button')];
  const set = (w, save) => {
    main.classList.toggle('wheels-big', w === 'big');
    buttons.forEach(b => b.setAttribute('aria-pressed', String(b.dataset.w === w)));
    if (save) { try { localStorage.setItem('tone-wheels', w); } catch (e) {} }
  };
  let start = 'big';
  try { start = localStorage.getItem('tone-wheels') || 'big'; } catch (e) {}
  set(start, false);
  buttons.forEach(b => b.addEventListener('click', () => set(b.dataset.w, true)));
  document.addEventListener('keydown', e => {
    if ((e.key === 'w' || e.key === 'W') && !e.metaKey && !e.ctrlKey && !e.altKey) {
      set(main.classList.contains('wheels-big') ? 'orig' : 'big', true);
    }
  });
})();
</script>"""


def uri(img, fmt):
    b = io.BytesIO()
    if fmt == 'JPEG':
        img.convert('RGB').save(b, 'JPEG', quality=86, optimize=True)
        return 'data:image/jpeg;base64,' + base64.b64encode(b.getvalue()).decode()
    img.save(b, 'PNG', optimize=True)
    return 'data:image/png;base64,' + base64.b64encode(b.getvalue()).decode()


def variant(path, label):
    im = Image.open(path).convert('RGB')
    big = uri(im.resize((768, 768), Image.LANCZOS), 'JPEG')
    s64 = uri(im.resize((112, 112), Image.BOX), 'PNG')
    s32 = uri(im.resize((56, 56), Image.BOX), 'PNG')
    return f'''<img class="big" src="{big}" alt="{label}, full size" width="768" height="768">
  <div class="small">
    <div><img src="{s64}" alt="{label} at 64 px per tile" width="112" height="112"><span>64 px per tile</span></div>
    <div><img src="{s32}" alt="{label} at 32 px per tile" width="56" height="56"><span>32 px per tile</span></div>
  </div>'''


def figure(path, label, pick=False, alt=None, pick_label='my pick'):
    """A card: the painting, and under it the same image at game size. With `alt` (the same painting with bigger
    wheels) the card holds both, and the page's Wheels switch shows one of them."""
    cls, cap = ('card pick', f'{label} <b>· {pick_label}</b>') if pick else ('card', label)
    if alt:
        body = (f'<div class="v orig">{variant(path, label)}</div>\n'
                f'  <div class="v bigw">{variant(alt, label + ", bigger wheels")}</div>')
    else:
        body = variant(path, label)
    return f'''<figure class="{cls}">
  <figcaption>{cap}</figcaption>
  {body}
</figure>'''


def bigger(out, d, name):
    """The same painting with bigger wheels (run_wheels.sh), if it has been made."""
    p = os.path.join(out, d + 'w', name)
    return p if os.path.exists(p) else None


def main(out):
    blocks = []
    for rd in ROUNDS:
        notes = ''.join(f'<li>{n}</li>' for n in rd['notes'])
        if 'ladder' in rd:
            cards = ''.join(figure(os.path.join(out, path), label, i == rd.get('pick'),
                                   pick_label=rd.get('pick_label', 'my pick'))
                            for i, (path, label) in enumerate(rd['ladder']))
            blocks.append(f'''<section class="round" aria-labelledby="{rd['id']}">
  <h2 id="{rd['id']}">{rd['title']}</h2>
  <div class="notes"><h3>What I see</h3><ul>{notes}</ul></div>
  <div class="pair">{cards}</div>
</section>''')
            continue
        ref = figure(os.path.join(out, 'inputs', rd['input']), rd['ref'])
        rows = []
        for t, title, desc in rd['tones']:
            cards = ''.join(figure(os.path.join(out, rd['dir'], f'{m}_{t}_0.jpg'), label, rd.get('pick') == (t, m),
                                   alt=bigger(out, rd['dir'], f'{m}_{t}_0.jpg'))
                            for m, label in MODELS)
            rows.append(f'''<section class="tone" aria-labelledby="{rd['id']}t{t}">
  <div class="tonehead"><span class="letter">{t}</span><div><h3 id="{rd['id']}t{t}">{title}</h3><p>{desc}</p></div></div>
  <div class="pair">{cards}</div>
</section>''')
        blocks.append(f'''<section class="round" aria-labelledby="{rd['id']}">
  <h2 id="{rd['id']}">{rd['title']}</h2>
  <div class="refrow">
    {ref}
    <div class="notes"><h3>What I see</h3><ul>{notes}</ul></div>
  </div>
  {''.join(rows)}
</section>''')
    html = f'''<title>Tone Concepts</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* Layout: a review sheet. The block-out first, then one band per tone with both models side by side; each card
   shows the painting and the same painting shrunk to game size. */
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
h1, h2 {{ font-family: var(--display); font-weight: 600; text-wrap: balance; margin: 0; letter-spacing: .01em }}
h1 {{ font-size: 1.9rem }} h2 {{ font-size: 1.5rem }}
h3 {{ font-family: var(--display); font-weight: 600; font-size: 1.2rem; margin: 0; text-wrap: balance }}
.round {{ display: grid; gap: 22px; border-top: 2px solid var(--line); padding-top: 26px }}
p {{ margin: 0; max-width: 70ch }}
.intro {{ display: grid; gap: 10px }}
.ask {{ border-left: 3px solid var(--accent); padding: 4px 0 4px 12px }}
.refrow {{ display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 14px; align-items: start }}
.notes {{ display: grid; gap: 8px; align-content: start; max-width: 75ch }}
.notes h3 {{ font-size: 1.05rem }}
ul {{ margin: 0; padding-left: 20px; display: grid; gap: 6px }}
.tone {{ display: grid; gap: 12px; border-top: 1px solid var(--line); padding-top: 22px }}
.tonehead {{ display: flex; gap: 14px; align-items: flex-start }}
.tonehead p {{ color: var(--muted) }}
.letter {{ font: 600 1.6rem/1 var(--display); color: var(--accent); min-width: 1.2em }}
.pair {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px }}
.card {{ margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 12px; display: grid; gap: 10px; min-width: 0 }}
.card figcaption {{ font: 500 .8rem var(--mono); letter-spacing: .05em; text-transform: uppercase; color: var(--muted) }}
.card.pick {{ border: 2px solid var(--accent); padding: 11px }}
.card.pick figcaption, .card.pick figcaption b {{ color: var(--accent); font-weight: 600 }}
.big {{ width: 100%; height: auto; display: block; border-radius: 4px }}
.small {{ display: flex; gap: 12px; flex-wrap: wrap; align-items: flex-end }}
.small div {{ display: grid; gap: 4px; justify-items: start }}
.small img {{ width: 224px; max-width: 100%; height: auto; image-rendering: pixelated; border-radius: 2px }}
.small div:last-child img {{ width: 112px }}
.small span {{ font: .75rem var(--mono); color: var(--muted) }}
footer {{ color: var(--muted); font-size: .85rem; display: grid; gap: 6px; border-top: 1px solid var(--line); padding-top: 16px }}
code {{ font-family: var(--mono); font-size: .85em }}
@media (max-width: 720px) {{ .refrow, .pair {{ grid-template-columns: minmax(0, 1fr) }} }}
{EXTRA_CSS}</style>
<main class="wheels-big">
  <div class="intro">
    <h1>Tone Concepts</h1>
    <p>Our GDO Raptor block-out, painted over by Google's image models (two versions side by side). Under each painting is the same image shrunk to the game's size, at 64 and at 32 pixels per tile, because that is what players will see: the mood and colours survive, fine detail doesn't.</p>
    <p><b>Round 4</b> (first below): my round 3 pick with four wheel sizes. You chose <b>bigger</b>, and every earlier painting now has it too (Nano Banana Pro repainted each one). The <b>Wheels</b> buttons switch between the original and bigger wheels, and stay at the top as you scroll. <b>Round 3</b>: a more advanced, military version in three paint schemes, with the corporate edge kept to logos and stencils. <b>Round 2</b> tried the corporate white look, <b>round 1</b> three tones on the olive military look.</p>
    <p class="ask"><b>To answer:</b> which design do you like best with bigger wheels? Mine is still outlined: gunmetal grey (round 3, the right-hand picture in row 1). The Raptor's size goes to the Designer first (question A0001), before I model it.</p>
  </div>
  <div class="toolbar" role="group" aria-label="Wheel size in the paintings">
    <span class="tlabel">Wheels</span>
    <button type="button" data-w="orig" aria-pressed="false">Original</button>
    <button type="button" data-w="big" aria-pressed="true">Bigger</button>
    <span class="hint">Press W to switch. The block-outs keep their small wheels until the model is rebuilt.</span>
  </div>
  {''.join(blocks)}
  <footer>
    <p>Concept images are reference only and never ship in the game. Made 2026-12-15 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code>; prompts and scripts in <code>art/studies/0004_tone/</code>; terms in <code>art/CREDITS.md</code>.</p>
  </footer>
</main>
{SCRIPT}
'''
    path = os.path.join(out, 'tone_concepts.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])
