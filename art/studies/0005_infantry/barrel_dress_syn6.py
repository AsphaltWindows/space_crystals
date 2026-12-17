"""Study 0005, Syndicate round 6: the Grenadier's barrel dressed, on C-GR72 (sleeve2_syn6.py).

The user, 2026-12-17: "Can we embellish the barrell a little? It's just a pipe currently". Edits of C-GR72
(prompts_syn6/gs_*) by Nano Banana 2 (twice each) and Gemini 3 Pro: (1) cooling fins between the drum and the collar,
two bands, a slotted muzzle brake; (2) a slotted heat shroud over the front half, a flared muzzle; (3) long flutes, a
top rib, bands, a vented muzzle. Codes: 1 S6-N-GR76/77, S6-P-GR78; 2 S6-N-GR79/80, S6-P-GR81; 3 S6-N-GR82/83, S6-P-GR84.

Every edit added its muzzle device past the old muzzle, lengthening the gun the user had agreed at about halfway
between O-GR52's and P-GR53's. So, for the chosen edits, the barrel in front of the collar is compressed along its
axis until the tip lands on C-GR72's (from T_S to the edit's tip into T_S to T0), the ground beyond is C-GR72's, and the
result is laid over C-GR72 inside a band round the barrel, where it changed, tone-fitted on the dirt, its blue the
Syndicate's: S6-C-GR85 (from P-GR78), C-GR86 (P-GR81), C-GR87 (P-GR84).

The user, shown those: "I like 3b" (N-GR83, Nano Banana 2's thick fluted barrel with the big vented muzzle, as
painted about half as long again as the agreed length). Laid over C-GR72 as painted, S6-C-GR88, and fitted to the
agreed length, S6-C-GR89, for the user to choose.

python3 barrel_dress_syn6.py OUT_DIR
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

from gdo_colour import blue_of, match_blue
from legs_syn6 import feather, ground, load, masks, ncc, shift
from pick_syn6 import CHOSEN

BASE = 'syn6c/S6-C-GR72.png'
A0 = np.array([588.0, 302.0])                    # the barrel's axis at the drum's front (x, y in the 1024 frame)
U = np.array([728.0 - 588.0, 202.0 - 302.0])
U /= np.linalg.norm(U)                           # along the barrel, toward the muzzle
N = np.array([-U[1], U[0]])                      # square to it
T0 = float((np.array([726.0, 202.0]) - A0) @ U)  # C-GR72's muzzle tip
T_S = 58.0                                       # in front of the collar: the barrel is compressed from here on
HALF = 26                                        # the band's half width round the axis, px
SLEEVE = (500, 185, 660, 276)                    # the sleeve's front end, above the barrel: kept out of the
                                                 # compression, which dragged its corner into a ghost line
COPIES = {'S6-N-GR76': 'syn6k/gs_1a_0.jpg', 'S6-N-GR77': 'syn6k/gs_1b_0.jpg', 'S6-P-GR78': 'syn6k_pro/gs_1_0.jpg',
          'S6-N-GR79': 'syn6k/gs_2a_0.jpg', 'S6-N-GR80': 'syn6k/gs_2b_0.jpg', 'S6-P-GR81': 'syn6k_pro/gs_2_0.jpg',
          'S6-N-GR82': 'syn6k/gs_3a_0.jpg', 'S6-N-GR83': 'syn6k/gs_3b_0.jpg', 'S6-P-GR84': 'syn6k_pro/gs_3_0.jpg'}
LAY = {  # code: (edit, fitted to C-GR72's length, the band's half width)
    'S6-C-GR85': ('S6-P-GR78', True, HALF), 'S6-C-GR86': ('S6-P-GR81', True, HALF),
    'S6-C-GR87': ('S6-P-GR84', True, HALF), 'S6-C-GR88': ('S6-N-GR83', False, 32),
    'S6-C-GR89': ('S6-N-GR83', True, 32)}


def coords():
    ys, xs = np.mgrid[0:1024, 0:1024].astype(float)
    rel = np.stack([xs - A0[0], ys - A0[1]], axis=-1)
    return rel @ U, rel @ N                       # along the barrel, across it


def sample(a, x, y):
    """a at the points (x, y), bilinear."""
    x = np.clip(x, 0, a.shape[1] - 1.001)
    y = np.clip(y, 0, a.shape[0] - 1.001)
    x0, y0 = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = (x - x0)[..., None], (y - y0)[..., None]
    return (a[y0, x0] * (1 - fx) * (1 - fy) + a[y0, x0 + 1] * fx * (1 - fy)
            + a[y0 + 1, x0] * (1 - fx) * fy + a[y0 + 1, x0 + 1] * fx * fy)


def keep_sleeve(sq, s):
    """sq without the sleeve's front: the pixels in its box more than a barrel's half width above the axis."""
    x0, y0, x1, y1 = SLEEVE
    box = np.zeros_like(sq)
    box[y0:y1, x0:x1] = True
    return sq & ~(box & (s < -16))


def tip(e, t, s):
    """How far along the axis the edit's barrel reaches: its farthest solid pixel near the axis."""
    fig, _ = masks(e)
    m = fig & (np.abs(s) < 12) & (t > T_S)
    m = np.asarray(Image.fromarray(m.astype(np.uint8) * 255).filter(ImageFilter.MinFilter(3))) > 0
    return float(t[m].max())


def main(out):
    for code, p in COPIES.items():
        Image.open(os.path.join(out, p)).convert('RGB').resize((1024, 1024), Image.LANCZOS).save(
            os.path.join(out, 'syn6c', code + '.png'))
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    base = load(out, BASE)
    g = base.mean(axis=2)
    fig, sh = masks(base)
    dirt = ~fig & ~sh
    t, s = coords()
    for code, (src, fit, half) in LAY.items():
        e = load(out, f'syn6c/{src}.png')
        ge = e.mean(axis=2)
        sc = [(ncc(ge[150 + dy:450 + dy, 380 + dx:540 + dx], g[150:450, 380:540]), dx, dy)
              for dy in range(-8, 9) for dx in range(-8, 9)]
        _, dx, dy = max(sc)
        e = shift(e, -dx, -dy, ground(e))
        e = e * (base[dirt].mean(axis=0) / np.maximum(e[dirt].mean(axis=0), 1))
        e = match_blue(Image.fromarray(np.clip(e, 0, 255).round().astype(np.uint8)), blue)
        te = tip(e, t, s)
        k = (te + 4 - T_S) / (T0 + 4 - T_S) if fit else 1.0   # > 1: the edit's barrel is that much longer
        band = np.abs(s) < half
        res = e.copy()
        if fit:
            sq = keep_sleeve(band & (t >= T_S) & (t <= T0 + 4), s)
            ts = T_S + (t - T_S) * k
            src_xy = A0[None, None, :] + ts[..., None] * U + s[..., None] * N
            res[sq] = sample(e, src_xy[..., 0], src_xy[..., 1])[sq]
            beyond = band & (t > T0 + 4) & (t <= te + 40)
            res[beyond] = base[beyond]
        end = (T0 if fit else te) + 16
        ch = ((np.abs(res - base).mean(axis=2) > 24) & band & (t > -14) & (t < end)).astype(np.uint8) * 255
        ch = np.asarray(Image.fromarray(ch).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(9))) > 0
        m = feather(ch & band, 2)[..., None]
        out_im = base * (1 - m) + res * m
        Image.fromarray(np.clip(out_im, 0, 255).round().astype(np.uint8)).save(os.path.join(out, 'syn6c', code + '.png'))
        print(f'{code}: {src} laid over C-GR72 by ({dx:+d}, {dy:+d}); its tip at {te:.0f} px along the barrel, C-GR72\'s '
              f'at {T0:.0f}: ' + (f'in front of the collar compressed x{1 / k:.2f}' if fit else 'as painted'))


if __name__ == '__main__':
    main(sys.argv[1])
