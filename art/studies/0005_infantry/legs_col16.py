"""Study 0005, Colonists round 16: the raised Slinger's legs made the Legionnaire's.

The user, 2026-12-16, on round 15's pair: "the left leg on the slinger holding the missile launcher still looks kind of
weird". On L10-P-SM30 round 15's edit had given the leg on the image's right (his left) a bulky pale knee pad and a wide
shin plate, and the thigh on the image's left, beside the holstered gun, kept a pale strip and plate the Legionnaire
doesn't have.

The raised Slinger was painted over the same block-out pose as the Legionnaire (Sabre), L3-N-LC28, with the gun holstered
in the same place. Its legs lie exactly over LC28's, moved 96 px down the frame. So LC28's legs are copied in, tone-fitted
per channel on areas both share (as round 15 did from L5-N-LG7): the right leg from the knee down, and the whole left
leg below the hand and the gun. A first pass copied only the lower legs (L10-P-SM31) and had Nano Banana 2 repaint the
left thigh (prompts_col16e/th: SM32-34); LC28's own thigh lies over this one too, and was used instead.

python3 legs_col16.py OUT_DIR   (OUT_DIR/col15f/L10-P-SM30.jpg + OUT_DIR/col9e/L3-N-LC28.jpg -> OUT_DIR/col16/L10-P-SM35.png)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

LIFT = 96
COPY = {  # in this painting's frame
    'right leg, the knee down': [(547, 503), (605, 503), (607, 560), (602, 628), (642, 646), (655, 690), (642, 704),
                                 (590, 699), (558, 684), (550, 640), (548, 560)],
    'left leg, below the hand': [(451, 497), (475, 497), (477, 522), (511, 522), (512, 545), (500, 565), (480, 586),
                                 (474, 618), (492, 648), (503, 690), (484, 712), (438, 708), (416, 662), (419, 620),
                                 (428, 586), (448, 583), (450, 530)],
}
FIT = [(500, 600, 540, 700), (610, 560, 660, 620), (430, 640, 470, 690), (580, 650, 630, 685)]  # for the tone fit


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


def main(out):
    sm = np.asarray(Image.open(os.path.join(out, 'col15f', 'L10-P-SM30.jpg')).convert('RGB')).astype(float)
    lc28 = np.asarray(Image.open(os.path.join(out, 'col9e', 'L3-N-LC28.jpg')).convert('RGB')).astype(float)
    src = np.zeros_like(sm)
    src[LIFT:] = lc28[:-LIFT]
    fitted = fit(src, sm, FIT)
    res = sm.copy()
    for pts in COPY.values():
        m = poly(sm.shape, pts, 2.0)
        res = res * (1 - m) + fitted * m
    os.makedirs(os.path.join(out, 'col16'), exist_ok=True)
    path = os.path.join(out, 'col16', 'L10-P-SM35.png')
    Image.fromarray(np.clip(res, 0, 255).astype(np.uint8)).save(path)
    print(path)


if __name__ == '__main__':
    main(sys.argv[1])
