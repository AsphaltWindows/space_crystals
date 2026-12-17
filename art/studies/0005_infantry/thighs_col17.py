"""Study 0005, Colonists round 17: both Slingers get the Legionnaire (Rifle)'s left thigh.

The user, 2026-12-16, on round 16: "Just copy the thighs from the legionnaire holding the gun to the slinger holding
the gun. And for the slinger holding the launcher's left thigh copy the left thigh from legionnaire holding the gun".

All three paintings' legs line up: L5-N-LG7 moved 96 px down its frame lies over both Slingers' legs (measured: no
shift at the knees, shins and boots). The upright Slinger's right thigh is LG7's already (round 15). The left thigh,
the one on the image's left, is copied from LG7 into both.

LG7's sabre crosses the top third of that thigh: the hilt, the pale scabbard over its outer side, and a dark holder
hanging from the hilt. So the thigh comes from a Nano Banana 2 edit of LG7 that takes the sabre off (prompts_col17e/sb),
aligned and tone-matched to LG7. Of three, L5-N-LG55 keeps the rest of the thigh closest to LG7 (3 to 5 levels apart
on average, where LG53 and LG54 are 6 to 18). Mixing LG7's own pixels in below the sabre left seams: the scabbard's
shadow and a tone step where the holder was. The thigh goes:
1. into the upright Slinger (L5-N-LG52), from the hip to the knee (THIGH): L5-N-LG56;
2. into the raised Slinger (L10-P-SM35), round his hand and the holstered gun, which stay in front (RAISED): L10-P-SM36.

python3 thighs_col17.py OUT_DIR SB   (SB: the edit, OUT_DIR/col17e/sb_3_0.jpg; reads OUT_DIR/col8e/L5-N-LG7.jpg,
col15f/L5-N-LG52.jpg and col16f/L10-P-SM35.jpg; writes OUT_DIR/col17/L5-N-LG56.png and OUT_DIR/col17/L10-P-SM36.png)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

LIFT = 96
# All in the Slingers' frame.
THIGH = [(450, 438), (519, 438), (521, 470), (519, 505), (516, 525), (509, 548), (480, 551), (455, 550), (446, 530),
         (446, 500), (448, 470)]                                     # the left thigh, hip to knee
RAISED = [(486, 457), (508, 455), (523, 462), (525, 490), (522, 515), (516, 532), (510, 550), (480, 553), (467, 551),
          (467, 497), (477, 497), (479, 512), (486, 521), (500, 522), (512, 519), (516, 510), (514, 500), (505, 496),
          (491, 493), (488, 480), (484, 465)]   # the raised one's thigh round the hand, right of the gun
LEGS = [(425, 580, 490, 640), (420, 645, 500, 705), (575, 560, 605, 640), (570, 645, 650, 700)]  # shins and boots
STEADY = [(540, 440, 640, 600), (420, 560, 500, 700)]   # left alone by the edit: the right leg, the left shin and boot
TONE = [(455, 505, 478, 545), (483, 485, 494, 535), (500, 515, 514, 545)] + LEGS  # the thigh below the sabre, shins, boots


def load(path, lift=0):
    a = np.asarray(Image.open(path).convert('RGB')).astype(float)
    if lift:
        b = np.zeros_like(a)
        b[lift:] = a[:-lift]
        a = b
    return a


def poly(shape, pts, blur):
    m = Image.new('L', (shape[1], shape[0]), 0)
    ImageDraw.Draw(m).polygon(pts, fill=255)
    return np.asarray(m.filter(ImageFilter.GaussianBlur(blur))).astype(float)[..., None] / 255.0


def fit(src, dst, boxes):
    """src's colours mapped to dst's, a line per channel fitted on the boxes."""
    xs = np.concatenate([src[y0:y1, x0:x1].reshape(-1, 3) for x0, y0, x1, y1 in boxes])
    ys = np.concatenate([dst[y0:y1, x0:x1].reshape(-1, 3) for x0, y0, x1, y1 in boxes])
    out = src.copy()
    for c in range(3):
        a, b = np.polyfit(xs[:, c], ys[:, c], 1)
        out[..., c] = a * src[..., c] + b
    return out


def align(src, ref, boxes, r=6):
    """src shifted by the whole pixels that best match ref on the boxes (normalized correlation, grey)."""
    g, h = src.mean(axis=2), ref.mean(axis=2)
    def score(dy, dx):
        s = 0.0
        for x0, y0, x1, y1 in boxes:
            a, b = h[y0:y1, x0:x1], g[y0 + dy:y1 + dy, x0 + dx:x1 + dx]
            s += (((a - a.mean()) / a.std()) * ((b - b.mean()) / b.std())).mean()
        return s
    _, dy, dx = max((score(dy, dx), dy, dx) for dy in range(-r, r + 1) for dx in range(-r, r + 1))
    print(f'edit aligned: shift {dy},{dx}')
    return np.roll(src, (-dy, -dx), axis=(0, 1))


def thigh(lg7, sb):
    """The edit without the sabre, on LG7: aligned, and its colours matched where the edit kept LG7."""
    sb = fit(align(sb, lg7, STEADY), lg7, TONE)
    for name, (x0, y0, x1, y1) in (('plate', TONE[1]), ('suit', TONE[0])):
        print(f'{name}: {np.abs(sb[y0:y1, x0:x1] - lg7[y0:y1, x0:x1]).mean():.1f} levels from LG7 on average')
    return sb


def main(out, sb_path):
    lg7 = load(os.path.join(out, 'col8e', 'L5-N-LG7.jpg'), LIFT)
    lg52 = load(os.path.join(out, 'col15f', 'L5-N-LG52.jpg'))
    sm35 = load(os.path.join(out, 'col16f', 'L10-P-SM35.jpg'))
    t = thigh(lg7, load(sb_path, LIFT))
    m = poly(lg52.shape, THIGH, 1.5)
    up = lg52 * (1 - m) + fit(t, lg52, LEGS) * m
    m = poly(sm35.shape, RAISED, 1.2)
    raised = sm35 * (1 - m) + fit(t, sm35, LEGS) * m
    os.makedirs(os.path.join(out, 'col17'), exist_ok=True)
    for img, code in ((up, 'L5-N-LG56'), (raised, 'L10-P-SM36')):
        path = os.path.join(out, 'col17', code + '.png')
        Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).save(path)
        print(path)


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])
