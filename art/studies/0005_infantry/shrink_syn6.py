"""Study 0005, Syndicate round 6: the Grenadier's launcher at 315 made smaller, by eye.

The user, 2026-12-17, on C-GR167: "The gun looks obnoxiously large and also isn't facing in the direction that the
unit is facing". The direction was fixed in the edits of C-GR21 (face315_syn6.py: C-GR181, C-GR187), but Nano Banana
2 shrinks a part by a tenth at most when asked for two thirds (C-GR186..189). So the size is set here instead: a
clean plate, C-GR187 with its launcher painted out (prompts_syn6/ff_*: Nano Banana 2 S6-N-GR190, the one used, and
S6-N-GR191, which grew a hand at the sleeve's front), gives the legs and the dirt behind the launcher; C-GR187's
launcher (the block with the amber strip and the muzzle ring, under the sleeve: POLY, hugging it, so that no dirt
or leg from round it is scaled with it) is cut out and the plate laid
in one piece under the sleeve's lower edge (REGION: the plate's legs, redrawn behind the launcher, are whole down to
where they meet C-GR187's again, about y 410; laid only where it changed, they came out in ragged pieces, dark on
dark), and ahead of the sleeve's front corner the dirt beside it (RING_TOP: the old ring's top edge, where the plate
lengthened the sleeve's corner; shaped to clear C-GR187's own corner); then the launcher laid back scaled by K about its back corner under the sleeve (ANCHOR), so it
stays tucked under the forearm, pointing the same way. SIZES: composite code: K.

python3 shrink_syn6.py OUT_DIR
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from glow_syn6 import save
from legs_syn6 import feather, ground, load, masks, ncc, shift

BASE, PLATE = 'syn6c/S6-C-GR187.png', 'syn6c/S6-N-GR190.png'
COPIES = {'S6-N-GR190': 'syn6ad/ff_1_0.jpg', 'S6-N-GR191': 'syn6ad/ff_2_0.jpg'}
POLY = [(511, 331), (540, 336), (575, 341), (600, 339), (615, 341), (627, 349), (634, 362), (633, 378), (625, 390),
        (610, 394), (594, 391), (586, 388), (550, 381), (515, 374), (508, 366), (508, 340)]   # the launcher: x, y
ANCHOR = (512, 332)                               # its back corner, under the sleeve, by the mount block
REGION = (503, 645, 418)                          # the plate under the sleeve: x0, x1, its foot's y
CORNER = 600                                      # the sleeve's front corner's x
RING_TOP = [(CORNER + 1, 339), (604, 339), (612, 331), (642, 331), (642, 353), (CORNER + 1, 353)]  # ahead of it
DIRT_DX = 40                                      # the dirt that covers the old ring's top edge: DIRT_DX to the right
SIZES = {'S6-C-GR192': 0.8, 'S6-C-GR193': 0.65}


def poly_mask(poly=POLY):
    m = Image.new('L', (1024, 1024), 0)
    ImageDraw.Draw(m).polygon(poly, fill=255)
    return m


def under_sleeve():
    """REGION: below the sleeve's lower edge (POLY's top edge to the sleeve's front corner, below RING_TOP past it)."""
    y, x = np.mgrid[0:1024, 0:1024]
    line = np.where(x < CORNER, 325 + (x - 504) * 14 / 94, 344)      # past the corner: under RING_TOP's dirt
    x0, x1, foot = REGION
    return (y > line) & (x >= x0) & (x < x1) & (y < foot)


def scaled(im, k, resample):
    """im scaled by k about ANCHOR (PIL maps each output pixel back to the input)."""
    ax, ay = ANCHOR
    return im.transform(im.size, Image.AFFINE, (1 / k, 0, ax - ax / k, 0, 1 / k, ay - ay / k), resample=resample)


def main(out):
    for code, p in COPIES.items():
        Image.open(os.path.join(out, p)).convert('RGB').resize((1024, 1024), Image.LANCZOS).save(
            os.path.join(out, 'syn6c', code + '.png'))
    base = load(out, BASE)
    g = base.mean(axis=2)
    fig, sh = masks(base)
    dirt = ~fig & ~sh
    plate = load(out, PLATE)
    gp = plate.mean(axis=2)
    sc = [(ncc(gp[40 + dy:200 + dy, 420 + dx:600 + dx], g[40:200, 420:600]), dx, dy)      # on the head
          for dy in range(-8, 9) for dx in range(-8, 9)]
    _, dx, dy = max(sc)
    plate = shift(plate, -dx, -dy, ground(plate))
    plate = plate * (base[dirt].mean(axis=0) / np.maximum(plate[dirt].mean(axis=0), 1))
    cut = poly_mask()
    m0 = feather(under_sleeve(), 3)[..., None]
    empty = base * (1 - m0) + plate * m0                       # C-GR187 without its launcher
    mb = feather(np.asarray(poly_mask(RING_TOP)) > 0, 1.5)[..., None]
    beside = np.roll(base, -DIRT_DX, axis=1)                   # the dirt DIRT_DX px to the right
    empty = empty * (1 - mb) + beside * mb
    src = Image.fromarray(np.clip(base, 0, 255).round().astype(np.uint8))
    for code, k in SIZES.items():
        lm = scaled(cut, k, Image.BILINEAR).filter(ImageFilter.GaussianBlur(0.7))
        m = np.asarray(lm, float)[..., None] / 255
        launcher = np.asarray(scaled(src, k, Image.BICUBIC), float)
        save(out, code, empty * (1 - m) + launcher * m)
        print(f'{code}: C-GR187 with its launcher at {k:.2f} of its size (the plate laid by ({dx:+d}, {dy:+d}))')


if __name__ == '__main__':
    main(sys.argv[1])
