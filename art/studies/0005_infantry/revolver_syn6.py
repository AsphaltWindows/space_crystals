"""Study 0005, Syndicate round 6: the first launcher's look, its barrel extended, with a support under the barrel.

The user, 2026-12-17, after the one-light barrels (light_syn6.py; prompts_syn6/gw_*: OpenAI S6-O-GR113..116, Nano
Banana 2 S6-N-GR117..120, not laid in): "Going back to how originally accepted grenade launcher looked. What if we take
that drum with that barrell, extend that barrell and add a support underneath that runs alongside the barrel back to
the drum and inside that support we put one strip of this yellow light thing". The block-out's launcher rebuilt so
(figures_syn6.revolver: the short, wide revolving cylinder, the plain barrel with its sight and muzzle ring, the
support beam under it, clamped, its one amber light in a slot down each side, the collar round both; S6-B-GR121 at
facing 0; the mount alone from its outer side, mount_views.py --launcher revolver, is the shape reference), the first
launcher's look from C-GR23 (a close-up of its launcher, refs6/launcher_first.png). Edits of C-GR109
(prompts_syn6/gx_*), keeping the barrel's angle and painted length: OpenAI S6-O-GR122/123, Nano Banana 2
S6-N-GR124..126 (Gemini 3 Pro's daily quota was spent: no P-GR127).

Each picked edit is laid over C-GR109 inside a band round the barrel and the support below it, and round the drum,
where it changed, tone-fitted on the dirt, its blue the Syndicate's; then fitted to the agreed length like C-GR110,
barrel and support compressed together in front of the collar. LAY: composite code: (edit, code of its fitted copy).

python3 revolver_syn6.py OUT_DIR
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

from barrel_dress_syn6 import A0, N, T0, T_S, U, coords, keep_sleeve, sample, tip
from drum_syn6 import BOX as DRUM_BOX
from gdo_colour import blue_of, match_blue
from glow_syn6 import save
from legs_syn6 import feather, ground, load, masks, ncc, shift
from pick_syn6 import CHOSEN

S_LO, S_HI = -40, 84          # the band across the barrel: above it (the sleeve's side), below it (the support's)
BASE, GROUND = 'syn6c/S6-C-GR109.png', 'syn6c/S6-C-GR72.png'
COPIES = {'S6-B-GR121': 'blk6f/inputs_syn6/grenadier_rev_f0.png',
          'S6-O-GR122': 'syn6r_oai/gx_1_0.png', 'S6-O-GR123': 'syn6r_oai/gx_2_0.png',
          'S6-N-GR124': 'syn6r/gx_1_0.jpg', 'S6-N-GR125': 'syn6r/gx_2_0.jpg', 'S6-N-GR126': 'syn6r/gx_3_0.jpg'}
LAY = {'S6-C-GR128': ('S6-O-GR122', 'S6-C-GR129'), 'S6-C-GR130': ('S6-O-GR123', 'S6-C-GR131'),
       'S6-C-GR132': ('S6-N-GR124', 'S6-C-GR133'), 'S6-C-GR134': ('S6-N-GR125', 'S6-C-GR135'),
       'S6-C-GR136': ('S6-N-GR126', 'S6-C-GR137')}


def fitted(a, grd, t, s):
    """a with its barrel and support in front of the collar compressed along the barrel so the tip lands on C-GR72's;
    the ground uncovered beyond it from grd."""
    te = tip(a, t, s)
    k = (te + 4 - T_S) / (T0 + 4 - T_S)
    band = (s > S_LO) & (s < S_HI)
    sq = keep_sleeve(band & (t >= T_S) & (t <= T0 + 4), s)
    ts = T_S + (t - T_S) * k
    xy = A0[None, None, :] + ts[..., None] * U + s[..., None] * N
    res = a.copy()
    res[sq] = sample(a, xy[..., 0], xy[..., 1])[sq]
    beyond = band & (t > T0 + 4) & (t <= te + 40)
    res[beyond] = grd[beyond]
    return res, te, k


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
    x0, y0, x1, y1 = DRUM_BOX
    for code, (src, fit_code) in LAY.items():
        e = load(out, f'syn6c/{src}.png')
        ge = e.mean(axis=2)
        sc = [(ncc(ge[150 + dy:450 + dy, 380 + dx:540 + dx], g[150:450, 380:540]), dx, dy)
              for dy in range(-8, 9) for dx in range(-8, 9)]
        _, dx, dy = max(sc)
        e = shift(e, -dx, -dy, ground(e))
        e = e * (base[dirt].mean(axis=0) / np.maximum(e[dirt].mean(axis=0), 1))
        e = match_blue(Image.fromarray(np.clip(e, 0, 255).round().astype(np.uint8)), blue)
        reach = max(tip(base, t, s), tip(e, t, s)) + 20
        region = (s > S_LO) & (s < S_HI) & (t > -40) & (t < reach)
        region[y0 - 10:y1 + 10, x0 - 10:x1 + 10] = True
        ch = ((np.abs(e - base).mean(axis=2) > 24) & region).astype(np.uint8) * 255
        ch = np.asarray(Image.fromarray(ch).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(13))) > 0
        m = feather(ch & region, 3)[..., None]
        res = base * (1 - m) + e * m
        save(out, code, res)
        fit, te, k = fitted(res, grd, t, s)
        save(out, fit_code, fit)
        print(f'{code}: {src} laid over C-GR109 by ({dx:+d}, {dy:+d}); {fit_code}: its tip from {te:.0f} px along the '
              f'barrel to {T0:.0f}, compressed x{1 / k:.2f} in front of the collar')


if __name__ == '__main__':
    main(sys.argv[1])
