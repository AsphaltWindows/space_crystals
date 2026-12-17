"""Study 0005, Syndicate round 6: the Grenadier's barrel with one long light.

The user, 2026-12-17, on the lit barrels C-GR109..112 (glow_syn6.py, every groove of the fluted barrel lit): "Just 1
long yellow light on the barrell. There's no reason to have that many segmented lights there's only 2 thing traveling
through the barrel at a time" (one grenade in the barrel at a time). Edits of C-GR109 (O-GR107's barrel, its grooves
lit end to end, unbroken by bands; the plain dark drum) keeping one light only, a single narrow amber strip from the
collar to the muzzle, the other grooves dark steel (prompts_syn6/gw_*): along the top of the barrel (1a, 1b) or along
the middle of its near side (2a, 2b); OpenAI S6-O-GR113..116, Nano Banana 2 S6-N-GR117..120.

Each picked edit is laid over C-GR109 inside a band round the barrel, only where the lights were or now are (the old
and the new amber, widened) and where it changed, tone-fitted on the dirt, its blue the Syndicate's; the drum, the
sleeve and the rest stay C-GR109's. Then fitted to the agreed length like C-GR110 (glow_syn6.fitted). LAY: composite
code: (edit, code of its fitted copy).

python3 light_syn6.py OUT_DIR
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

from barrel_dress_syn6 import coords, tip
from drum_syn6 import amber, grow
from gdo_colour import blue_of, match_blue
from glow_syn6 import HALF, fitted, save
from legs_syn6 import feather, ground, load, masks, ncc, shift
from pick_syn6 import CHOSEN

BASE, GROUND = 'syn6c/S6-C-GR109.png', 'syn6c/S6-C-GR72.png'
COPIES = {'S6-O-GR113': 'syn6o_oai/gw_1a_0.png', 'S6-O-GR114': 'syn6o_oai/gw_1b_0.png',
          'S6-O-GR115': 'syn6o_oai/gw_2a_0.png', 'S6-O-GR116': 'syn6o_oai/gw_2b_0.png',
          'S6-N-GR117': 'syn6o/gw_1a_0.jpg', 'S6-N-GR118': 'syn6o/gw_1b_0.jpg',
          'S6-N-GR119': 'syn6o/gw_2a_0.jpg', 'S6-N-GR120': 'syn6o/gw_2b_0.jpg'}
LAY = {}


def main(out):
    for code, p in COPIES.items():
        if not os.path.exists(os.path.join(out, p)):
            print(f'{code}: {p} missing')
            continue
        Image.open(os.path.join(out, p)).convert('RGB').resize((1024, 1024), Image.LANCZOS).save(
            os.path.join(out, 'syn6c', code + '.png'))
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    base, grd = load(out, BASE), load(out, GROUND)
    g = base.mean(axis=2)
    fig, sh = masks(base)
    dirt = ~fig & ~sh
    t, s = coords()
    band = (np.abs(s) < HALF) & (t > -14) & (t < tip(base, t, s) + 16)
    for code, (src, fit_code) in LAY.items():
        e = load(out, f'syn6c/{src}.png')
        ge = e.mean(axis=2)
        sc = [(ncc(ge[150 + dy:450 + dy, 380 + dx:540 + dx], g[150:450, 380:540]), dx, dy)
              for dy in range(-8, 9) for dx in range(-8, 9)]
        _, dx, dy = max(sc)
        e = shift(e, -dx, -dy, ground(e))
        e = e * (base[dirt].mean(axis=0) / np.maximum(e[dirt].mean(axis=0), 1))
        e = match_blue(Image.fromarray(np.clip(e, 0, 255).round().astype(np.uint8)), blue)
        region = band & grow(amber(base) | amber(e), 15)       # where the lights were or are, with their glow
        ch = ((np.abs(e - base).mean(axis=2) > 20) & region).astype(np.uint8) * 255
        ch = np.asarray(Image.fromarray(ch).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(9))) > 0
        m = feather(ch & region, 2)[..., None]
        res = base * (1 - m) + e * m
        save(out, code, res)
        fit, te, k = fitted(res, grd, t, s)
        save(out, fit_code, fit)
        print(f'{code}: {src} laid over C-GR109 by ({dx:+d}, {dy:+d}); {fit_code}: its tip from {te:.0f} px along the '
              f'barrel to the agreed length, compressed x{1 / k:.2f} in front of the collar')


if __name__ == '__main__':
    main(sys.argv[1])
