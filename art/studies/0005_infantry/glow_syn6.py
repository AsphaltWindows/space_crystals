"""Study 0005, Syndicate round 6: the Grenadier's amber light moved from the drum to the barrel.

The user, 2026-12-17, on C-GR100/101 (drum_syn6.py): "Ok. What about the yellow light is along the length of the
barrel and the drum goes back to being pure dark metal". Edits of C-GR100 (prompts_syn6/gv_*: the long grooves of the
fluted barrel glowing amber from inside along its whole length; the drum plain dark machined steel): Nano Banana 2
S6-N-GR104..106 (the barrel lit, but the drum fattened again), OpenAI S6-O-GR107/108 (both as asked, the drum keeping
its longer, slimmer shape). Each OpenAI edit is laid over C-GR100 inside the drum's box and a band round the barrel,
where it changed, tone-fitted on the dirt (S6-C-GR109 from O-GR107, S6-C-GR111 from O-GR108); then fitted to the agreed
length like C-GR89, the barrel in front of the collar compressed until its tip lands on C-GR72's (S6-C-GR110, 112).

python3 glow_syn6.py OUT_DIR
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

from barrel_dress_syn6 import A0, N, T0, T_S, U, coords, keep_sleeve, sample, tip
from drum_syn6 import BOX as DRUM_BOX
from gdo_colour import blue_of, match_blue
from legs_syn6 import feather, ground, load, masks, ncc, shift
from pick_syn6 import CHOSEN

HALF = 34                      # the fluted barrel's band, half width, px
COPIES = {'S6-N-GR104': 'syn6n/gv_1_0.jpg', 'S6-N-GR105': 'syn6n/gv_2_0.jpg', 'S6-N-GR106': 'syn6n/gv_3_0.jpg',
          'S6-O-GR107': 'syn6n_oai/gv_1_0.png', 'S6-O-GR108': 'syn6n_oai/gv_2_0.png'}
LAY = {'S6-C-GR109': ('S6-O-GR107', 'S6-C-GR110'), 'S6-C-GR111': ('S6-O-GR108', 'S6-C-GR112')}  # edit, fitted copy
BASE, GROUND = 'syn6c/S6-C-GR100.png', 'syn6c/S6-C-GR72.png'


def fitted(a, grd, t, s):
    """a with its barrel in front of the collar compressed so the tip lands on C-GR72's; the ground beyond from grd."""
    te = tip(a, t, s)
    k = (te + 4 - T_S) / (T0 + 4 - T_S)
    band = np.abs(s) < HALF
    sq = keep_sleeve(band & (t >= T_S) & (t <= T0 + 4), s)
    ts = T_S + (t - T_S) * k
    xy = A0[None, None, :] + ts[..., None] * U + s[..., None] * N
    res = a.copy()
    res[sq] = sample(a, xy[..., 0], xy[..., 1])[sq]
    beyond = band & (t > T0 + 4) & (t <= te + 40)
    res[beyond] = grd[beyond]
    return res, te, k


def save(out, code, a):
    Image.fromarray(np.clip(a, 0, 255).round().astype(np.uint8)).save(os.path.join(out, 'syn6c', code + '.png'))


def main(out):
    for code, p in COPIES.items():
        Image.open(os.path.join(out, p)).convert('RGB').resize((1024, 1024), Image.LANCZOS).save(
            os.path.join(out, 'syn6c', code + '.png'))
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    base, grd = load(out, BASE), load(out, GROUND)
    g = base.mean(axis=2)
    fig, sh = masks(base)
    dirt = ~fig & ~sh
    t, s = coords()
    x0, y0, x1, y1 = DRUM_BOX
    region = (np.abs(s) < HALF) & (t > -14) & (t < tip(base, t, s) + 16)
    region[y0:y1, x0:x1] = True
    for code, (src, fit_code) in LAY.items():
        e = load(out, f'syn6c/{src}.png')
        ge = e.mean(axis=2)
        sc = [(ncc(ge[150 + dy:450 + dy, 380 + dx:540 + dx], g[150:450, 380:540]), dx, dy)
              for dy in range(-8, 9) for dx in range(-8, 9)]
        _, dx, dy = max(sc)
        e = shift(e, -dx, -dy, ground(e))
        e = e * (base[dirt].mean(axis=0) / np.maximum(e[dirt].mean(axis=0), 1))
        e = match_blue(Image.fromarray(np.clip(e, 0, 255).round().astype(np.uint8)), blue)
        ch = ((np.abs(e - base).mean(axis=2) > 24) & region).astype(np.uint8) * 255
        ch = np.asarray(Image.fromarray(ch).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(13))) > 0
        m = feather(ch & region, 3)[..., None]
        res = base * (1 - m) + e * m
        save(out, code, res)
        fit, te, k = fitted(res, grd, t, s)
        save(out, fit_code, fit)
        print(f'{code}: {src} laid over C-GR100 by ({dx:+d}, {dy:+d}); {fit_code}: its tip from {te:.0f} to {T0:.0f} px '
              f'along the barrel, compressed x{1 / k:.2f} in front of the collar')


if __name__ == '__main__':
    main(sys.argv[1])
