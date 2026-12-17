"""Study 0005, Colonists round 15: the upright Slinger made one with the Legionnaire and with the raised Slinger.

The user, 2026-12-16, on the side-by-side page: "Can we give the slinger legionnaire's eye glow and normalize their leg
platings", then "Also the missile launcher handle for the slinger".

The upright Slinger, L5-N-LG44, is the Legionnaire (Rifle) L5-N-LG7 moved 96 px down its frame and edited (the sabre
taken away, the launcher added). Its figure still lies exactly over LG7's. So:
1. handle: Nano Banana 2 gave the stowed launcher the raised one's grip, a rail along the barrels with a handle
   standing out (hd_2, prompts_col15e/hd). Its handle came out lower than where the raised hand holds it. It is moved
   up HANDLE_DY px here, and the rail is rebuilt where it was.
2. legs and eyes: LG7's pixels are copied in, tone-matched to the painting. Copied: both shins and boots, the right
   thigh, and the visor with its blue eyes. Not the left thigh: LG7's sheathed sabre lies across it, and the Slinger
   carries none. That thigh is repainted to match in a separate edit.

python3 normalize_col15.py OUT_DIR   (reads OUT_DIR/col15e/hd_2_0.jpg and OUT_DIR/col8e/L5-N-LG7.jpg;
writes OUT_DIR/col15/hm.png, the handle moved, and OUT_DIR/col15/tp.png, with LG7's legs and eyes too)
python3 normalize_col15.py OUT_DIR thigh EDIT   (sets EDIT's left thigh, a Nano Banana 2 repaint of tp.png
(prompts_col15e/lt), into tp.png, tone-matched: OUT_DIR/col15/L5-N-LG52.png)
python3 normalize_col15.py OUT_DIR visor EDIT   (the raised Slinger, after Nano Banana 2 gave it blue eyes
(prompts_col15e/ey): its visor toned to the Legionnaire's, a slate blue round a soft glow, where the repaint made it
a saturated royal blue: OUT_DIR/col15/L10-P-SM30.png)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

LIFT = 96
# 1. The handle (hd_2's coordinates): its outline with 2 px to spare, a part of it over the rail.
HANDLE = [(587, 148), (601, 150), (613, 159), (628, 171), (641, 173), (651, 177), (652, 220), (636, 223), (626, 213),
          (611, 203), (598, 192), (587, 189)]
HANDLE_DY = 22               # up: its root from about 170 to 148, as far behind the band as the raised hand
RAIL_X = (574, 598)          # the rail's columns
RAIL_ROW = 204               # a clean row of the rail, below the handle
DIRT_DX = 80                 # clean dirt this far to the right, on the same rows
# 2. What is copied from LG7 (in this painting's frame).
COPY = {
    'right leg': [(540, 430), (598, 430), (604, 520), (588, 600), (600, 640), (650, 660), (668, 690), (656, 712),
                  (600, 700), (560, 680), (548, 600), (538, 520)],
    'left shin': [(430, 548), (500, 548), (520, 560), (500, 640), (520, 690), (500, 712), (440, 705), (425, 660),
                  (432, 600)],
    'visor': [(494, 246), (522, 244), (548, 247), (566, 252), (568, 268), (560, 286), (530, 290), (505, 284), (493, 266)],
}
FIT = [(492, 200, 580, 245), (540, 600, 600, 640), (450, 650, 520, 700)]  # unchanged areas for the tone fit
# 3. The left thigh, from the hip to the knee, taken from the repaint.
THIGH = [(436, 424), (515, 424), (517, 470), (509, 549), (470, 558), (438, 551), (431, 500)]
THIGH_FIT = (380, 560, 540, 720)  # round the knee and shin, unchanged by the repaint: for its tone and its shift
# 4. The raised Slinger's visor (L10-P-SM29's coordinates) and the Legionnaire's colours, measured on L3-N-LC28 and the
# copied LG7 visor: the band's mean and the glow's mean (the brightest tenth).
VISOR = (500, 248, 567, 284)
BAND, GLOW = (33, 45, 102), (156, 179, 216)          # SM29
BAND_TO, GLOW_TO = (54, 64, 98), (138, 152, 188)     # the Legionnaire


def poly(shape, pts, blur):
    m = Image.new('L', (shape[1], shape[0]), 0)
    ImageDraw.Draw(m).polygon(pts, fill=255)
    return np.asarray(m.filter(ImageFilter.GaussianBlur(blur))).astype(float)[..., None] / 255.0


def move_handle(im):
    h, w, _ = im.shape
    xx = np.arange(w)[None, :, None]
    fill = im.copy()
    fill[:, :w - DIRT_DX] = im[:, DIRT_DX:]
    rail = np.repeat(im[RAIL_ROW:RAIL_ROW + 1], h, axis=0)
    fill = np.where((xx >= RAIL_X[0]) & (xx < RAIL_X[1]), rail, fill)
    a = poly(im.shape, HANDLE, 0.7)
    base = im * (1 - a) + fill * a
    g = np.zeros_like(im)
    g[:h - HANDLE_DY] = im[HANDLE_DY:]
    ga = poly(im.shape, [(x, y - HANDLE_DY) for x, y in HANDLE], 0.7)
    return base * (1 - ga) + g * ga


def copy_lg7(im, lg7):
    src = np.zeros_like(im)
    src[LIFT:] = lg7[:-LIFT]
    # tone fit per channel, on areas the edits left alone: out = a * lg7 + b
    xs, ys = [], []
    for x0, y0, x1, y1 in FIT:
        xs.append(src[y0:y1, x0:x1].reshape(-1, 3))
        ys.append(im[y0:y1, x0:x1].reshape(-1, 3))
    xs, ys = np.concatenate(xs), np.concatenate(ys)
    fitted = src.copy()
    for c in range(3):
        a, b = np.polyfit(xs[:, c], ys[:, c], 1)
        fitted[..., c] = a * src[..., c] + b
        print(f'tone fit ch{c}: {a:.3f} x + {b:.1f}')
    out = im.copy()
    for name, pts in COPY.items():
        m = poly(im.shape, pts, 3.0 if name != 'visor' else 1.5)
        out = out * (1 - m) + fitted * m
    return out


def set_thigh(tp, edit):
    """The repaint's left thigh into tp, shifted onto it and tone-matched."""
    x0, y0, x1, y1 = THIGH_FIT
    ref = tp[y0:y1, x0:x1]
    best = min((np.abs(edit[y0 + dy:y1 + dy, x0 + dx:x1 + dx] - ref).mean(), dy, dx)
               for dy in range(-3, 4) for dx in range(-3, 4))
    _, dy, dx = best
    e = np.roll(edit, (-dy, -dx), axis=(0, 1))
    fitted = e.copy()
    for c in range(3):
        a, b = np.polyfit(e[y0:y1, x0:x1, c].ravel(), ref[..., c].ravel(), 1)
        fitted[..., c] = a * e[..., c] + b
    print(f'thigh: shift {dy},{dx}')
    m = poly(tp.shape, THIGH, 2.5)
    return tp * (1 - m) + fitted * m


def tone_visor(im):
    """Map the visor's blues so its band and glow take the Legionnaire's colours, channel by channel."""
    out = im.copy()
    for c in range(3):
        a = (GLOW_TO[c] - BAND_TO[c]) / (GLOW[c] - BAND[c])
        out[..., c] = a * im[..., c] + BAND_TO[c] - a * BAND[c]
    m = Image.new('L', (im.shape[1], im.shape[0]), 0)
    ImageDraw.Draw(m).ellipse(VISOR, fill=255)
    m = np.asarray(m.filter(ImageFilter.GaussianBlur(3))).astype(float) / 255.0
    blue = np.clip((im[..., 2] - im[..., 0] - 15) / 20, 0, 1)  # only the blue of the visor, not the pale helmet
    w = (m * blue)[..., None]
    return im * (1 - w) + out * w


def main(out):
    if sys.argv[2:3] == ['visor']:
        im = np.asarray(Image.open(sys.argv[3]).convert('RGB')).astype(float)
        path = os.path.join(out, 'col15', 'L10-P-SM30.png')
        Image.fromarray(np.clip(tone_visor(im), 0, 255).astype(np.uint8)).save(path)
        print(path)
        return
    if sys.argv[2:3] == ['thigh']:
        tp = np.asarray(Image.open(os.path.join(out, 'col15', 'tp.png')).convert('RGB')).astype(float)
        edit = np.asarray(Image.open(sys.argv[3]).convert('RGB')).astype(float)
        res = set_thigh(tp, edit)
        path = os.path.join(out, 'col15', 'L5-N-LG52.png')
        Image.fromarray(np.clip(res, 0, 255).astype(np.uint8)).save(path)
        print(path)
        return
    hd = np.asarray(Image.open(os.path.join(out, 'col15e', 'hd_2_0.jpg')).convert('RGB')).astype(float)
    lg7 = np.asarray(Image.open(os.path.join(out, 'col8e', 'L5-N-LG7.jpg')).convert('RGB')).astype(float)
    os.makedirs(os.path.join(out, 'col15'), exist_ok=True)
    hm = move_handle(hd)
    Image.fromarray(np.clip(hm, 0, 255).astype(np.uint8)).save(os.path.join(out, 'col15', 'hm.png'))
    tp = copy_lg7(hm, lg7)
    Image.fromarray(np.clip(tp, 0, 255).astype(np.uint8)).save(os.path.join(out, 'col15', 'tp.png'))
    print('written', os.path.join(out, 'col15'))


if __name__ == '__main__':
    main(sys.argv[1])
