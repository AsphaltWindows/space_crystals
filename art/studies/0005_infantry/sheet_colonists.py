"""Study 0005, Colonists: the chosen Legionnaire and the current Slinger, the concept paintings only, side by side.

The user, 2026-12-16: "Can you show me the agreed on Legionnaire and slinger next to each other only the concept art
pieces". All four are cropped from their 1024 px frames (one tile across) with the same box, so they share one scale,
and the feet stand on one line. The Slinger's paintings sit 96 px lower in their frame (render.py --lift 8), so the
Legionnaire's box is 96 px higher, its top edge extended with mirrored dirt.

python3 sheet_colonists.py OUT_DIR   (reads OUT_DIR/col9e, col8e, col15f, col16f; writes OUT_DIR/legionnaire_slinger.html)
"""
import base64
import io
import os
import sys

import numpy as np
from PIL import Image

LIFT = 96                    # the Slinger's frame sits this much lower
BOX = (240, 24, 800, 750)    # in the Slinger's frame: the stowed launcher's top to below the feet, the tail to the gun
UNITS = [
    ('Legionnaire', 'Chosen 16 Dec', [('Sabre', 'L3-N-LC28', 'col9e/L3-N-LC28.jpg', 0),
                                      ('Rifle', 'L5-N-LG7', 'col8e/L5-N-LG7.jpg', 0)]),
    ('Slinger', 'Round 16 · in review', [('Missile', 'L10-P-SM35', 'col16f/L10-P-SM35.jpg', LIFT),
                                         ('Rifle', 'L5-N-LG52', 'col15f/L5-N-LG52.jpg', LIFT)]),
]


def crop(path, lift):
    a = np.asarray(Image.open(path).convert('RGB'))
    pad = LIFT - lift
    if pad:  # extend the top with the dirt above the figure, mirrored, so both frames share the box
        a = np.concatenate([a[pad - 1::-1], a], axis=0)
    x0, y0, x1, y1 = BOX
    return Image.fromarray(a[y0:y1, x0:x1])


def uri(im):
    buf = io.BytesIO()
    im.save(buf, 'JPEG', quality=90, optimize=True)
    return 'data:image/jpeg;base64,' + base64.b64encode(buf.getvalue()).decode()


def main(out):
    w, h = BOX[2] - BOX[0], BOX[3] - BOX[1]
    groups = []
    for unit, status, forms in UNITS:
        figs = ''.join(
            f'<figure><img src="{uri(crop(os.path.join(out, f), lift))}" width="{w}" height="{h}" '
            f'alt="{unit} ({form}), concept painting {code}"><figcaption><span class="form">{form}</span>'
            f'<code>{code}</code></figcaption></figure>'
            for form, code, f, lift in forms)
        groups.append(f'<section class="unit" aria-label="{unit}"><header><h2>{unit}</h2>'
                      f'<span class="status">{status}</span></header><div class="pair">{figs}</div></section>')
    html = f'''<title>Legionnaire and Slinger</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@600&family=IBM+Plex+Sans:wght@400;500&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* A line-up: four paintings at one scale, their feet on one line, in two pairs (one per unit). */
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
main {{ max-width: 1440px; margin: 0 auto; display: grid; gap: 20px }}
.intro {{ display: grid; gap: 6px }}
.eyebrow {{ margin: 0; font: 500 .78rem var(--mono); letter-spacing: .08em; text-transform: uppercase; color: var(--accent) }}
h1, h2 {{ font-family: var(--display); font-weight: 600; margin: 0; letter-spacing: .01em; text-wrap: balance }}
h1 {{ font-size: 1.9rem }}
h2 {{ font-size: 1.3rem }}
.lead {{ margin: 0; color: var(--muted); max-width: 65ch }}
.lineup {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 20px }}
.unit {{ display: grid; gap: 10px; min-width: 0 }}
.unit header {{ display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 12px; border-bottom: 1px solid var(--line); padding-bottom: 6px }}
.status {{ font: 500 .75rem var(--mono); letter-spacing: .06em; text-transform: uppercase; color: var(--muted) }}
.pair {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px }}
figure {{ margin: 0; display: grid; gap: 6px; min-width: 0 }}
figure img {{ display: block; width: 100%; max-width: 100%; height: auto; border-radius: 4px }}
figcaption {{ display: flex; flex-wrap: wrap; justify-content: space-between; gap: 2px 8px }}
.form {{ font-weight: 500 }}
code {{ font: .78rem var(--mono); color: var(--muted) }}
@media (max-width: 900px) {{ .lineup {{ grid-template-columns: minmax(0, 1fr) }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Colonists · concept paintings</p>
    <h1>Legionnaire and Slinger</h1>
    <p class="lead">Each unit in its two forms, all four at one scale with their feet on one line.</p>
  </div>
  <div class="lineup">{''.join(groups)}</div>
</main>
'''
    path = os.path.join(out, 'legionnaire_slinger.html')
    open(path, 'w').write(html)
    print(path, f'{len(html) // 1024} KB')


if __name__ == '__main__':
    main(sys.argv[1])
