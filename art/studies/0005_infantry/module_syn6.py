"""Study 0005, Syndicate round 6: the Grenadier's under-barrel launcher.

The user, 2026-12-17, on the first-launcher composites C-GR128..137 (revolver_syn6.py): "Ok this honestly looks
ridiculous. Let's scrap the drum. Scrap the current barrell. Look up M4A1 grenadier launcher and let's go from there.
The whole drum and barrell idea looks outright phallic at this point". The design already points there (grenadier.md:
"think of an under-barrel grenade launcher such as the M4A1's"): a short, wide-bore, single-shot tube about a forearm
long, a flat-sided receiver, a ladder sight and a quadrant sight. Built into the block-out as figures_syn6.module
(S6-B-GR138 at 35 degrees, S6-B-GR139 at 20, the strut shorter; the mount alone, mount_views.py --launcher module
[--angle 20], is the shape reference). Edits of C-GR72 (the agreed-length plain barrel, so less to clear;
prompts_syn6/gy_*): at 35 degrees Nano Banana 2 S6-N-GR144/145, at 20 S6-N-GR146/147 (OpenAI's moderation blocked
all four of its edits, the weapon wording: no O-GR140..143). The ribbed round tube angled up from the waist risked
the same reading as the drum launchers, so a variant with the tube in a flat-sided, squared housing, only the muzzle
ring round (prompts_syn6/gz_*, the prompt otherwise the same): Nano Banana 2 S6-N-GR152/153 at 35 degrees,
S6-N-GR154/155 at 20 (N-GR155 on a second try; the first returned only text).

Each picked edit is laid over C-GR72 where it changed, inside the launcher's zone (under the sleeve and in front of
the body: the old drum, strut and barrel, the new launcher, the sleeve's new sights) and the old barrel's shadow on
the ground (right of the figure), tone-fitted on the dirt, its blue the Syndicate's. LAY: composite code: edit.

python3 module_syn6.py OUT_DIR
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

from barrel_dress_syn6 import coords
from gdo_colour import blue_of, match_blue
from glow_syn6 import save
from legs_syn6 import feather, ground, load, masks, ncc, shift
from pick_syn6 import CHOSEN

BASE = 'syn6c/S6-C-GR72.png'
ZONE = (530, 170, 800, 470)        # the launcher, old and new, and the sleeve's front: x0, y0, x1, y1
SHADOW_X = 620                     # right of this, below the head: only the arm's front, the launcher and shadows
COPIES = {'S6-B-GR138': 'blk6g/inputs_syn6/grenadier_mod_f0.png',
          'S6-B-GR139': 'blk6g/inputs_syn6/grenadier_mod20_f0.png',
          'S6-O-GR140': 'syn6v_oai/gy_35a_0.png', 'S6-O-GR141': 'syn6v_oai/gy_35b_0.png',
          'S6-O-GR142': 'syn6v_oai/gy_20a_0.png', 'S6-O-GR143': 'syn6v_oai/gy_20b_0.png',
          'S6-N-GR144': 'syn6v/gy_35a_0.jpg', 'S6-N-GR145': 'syn6v/gy_35b_0.jpg',
          'S6-N-GR146': 'syn6v/gy_20a_0.jpg', 'S6-N-GR147': 'syn6v/gy_20b_0.jpg',
          'S6-N-GR152': 'syn6v2/gz_35a_0.jpg', 'S6-N-GR153': 'syn6v2/gz_35b_0.jpg',
          'S6-N-GR154': 'syn6v2/gz_20a_0.jpg', 'S6-N-GR155': 'syn6v2/gz_20b_0.jpg'}
LAY = {'S6-C-GR148': 'S6-N-GR144', 'S6-C-GR149': 'S6-N-GR145', 'S6-C-GR150': 'S6-N-GR146', 'S6-C-GR151': 'S6-N-GR147',
       'S6-C-GR156': 'S6-N-GR152', 'S6-C-GR157': 'S6-N-GR153', 'S6-C-GR158': 'S6-N-GR154', 'S6-C-GR159': 'S6-N-GR155'}


def main(out):
    for code, p in COPIES.items():
        if not os.path.exists(os.path.join(out, p)):
            print(f'{code}: {p} missing')
            continue
        Image.open(os.path.join(out, p)).convert('RGB').resize((1024, 1024), Image.LANCZOS).save(
            os.path.join(out, 'syn6c', code + '.png'))
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    base = load(out, BASE)
    g = base.mean(axis=2)
    fig, sh = masks(base)
    dirt = ~fig & ~sh
    t, s = coords()
    region = np.zeros((1024, 1024), bool)
    x0, y0, x1, y1 = ZONE
    region[y0:y1, x0:x1] = True
    region |= (np.abs(s) < 40) & (t > -60) & (t < 200)          # the old barrel, to past its tip
    region[120:720, SHADOW_X:] = True                            # the ground to the right, with the barrel's shadow
    for code, src in LAY.items():
        e = load(out, f'syn6c/{src}.png')
        ge = e.mean(axis=2)
        sc = [(ncc(ge[150 + dy:450 + dy, 380 + dx:540 + dx], g[150:450, 380:540]), dx, dy)
              for dy in range(-8, 9) for dx in range(-8, 9)]
        _, dx, dy = max(sc)
        e = shift(e, -dx, -dy, ground(e))
        e = e * (base[dirt].mean(axis=0) / np.maximum(e[dirt].mean(axis=0), 1))
        e = match_blue(Image.fromarray(np.clip(e, 0, 255).round().astype(np.uint8)), blue)
        ch = ((np.abs(e - base).mean(axis=2) > 20) & region).astype(np.uint8) * 255
        ch = np.asarray(Image.fromarray(ch).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(15))) > 0
        m = feather(ch & region, 4)[..., None]
        save(out, code, base * (1 - m) + e * m)
        print(f'{code}: {src} laid over C-GR72 by ({dx:+d}, {dy:+d})')


if __name__ == '__main__':
    main(sys.argv[1])
