"""Study 0005, Colonists round 13: set the full-size cage launcher into the Slinger (Rifle) painting L5-N-LG23.

The image models would not draw the stowed launcher large behind the far (left) shoulder. Asked to enlarge it, they
moved it to the gun shoulder every time (eight tries, mirrored or not, with a block-out or without). So it is placed
here by hand:
- LG23's small launcher is painted out with the dirt beside it;
- the launcher rendered alone and whole (figures_col13 slinger_rifle13_launcher) goes behind the left shoulder, under
  the painted figure, which hides the cage behind the back;
- its shadow is laid on the ground;
- the painted head, shoulder and body go back in front of it.
The launcher's look is the block-out's until the image model repaints its surface in the painting's style.

python3 composite_col13.py OUT_DIR   (reads OUT_DIR/col12f/L5-N-LG23.jpg and OUT_DIR/raw_col13/slinger_rifle13_launcher/;
writes OUT_DIR/col13/composite_LG23.png)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

SHIFT_X = 37                   # the render's launcher axis (x 528) to behind the left shoulder pad (x 565)
SHADOW_K = 0.38                # LG23's painted shadow is about 0.62 of the lit dirt
HEAD = (479, 187, 565, 293)    # the helmet's bounding ellipse in LG23
OLD = (510, 76, 608, 214)      # the box round the small launcher, above the helmet
DIRT_DX = 200                  # clean dirt this far to the right of the small launcher, on the same rows


def grow(mask, px):
    im = Image.fromarray((mask * 255).astype(np.uint8))
    return np.asarray(im.filter(ImageFilter.MaxFilter(2 * px + 1))) > 127


def feather(mask, px):
    im = Image.fromarray((mask * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(px))
    return np.asarray(im).astype(float) / 255


def shifted(a, dx):
    out = np.zeros_like(a)
    out[:, dx:] = a[:, :-dx]
    return out


def main(out):
    lg = np.asarray(Image.open(os.path.join(out, 'col12f', 'L5-N-LG23.jpg')).convert('RGB')).astype(float)
    h, w, _ = lg.shape
    dirt = np.median(lg[40:80, 700:900].reshape(-1, 3), axis=0)
    nondirt = np.abs(lg - dirt).sum(axis=2) > 45

    head_im = Image.new('L', (w, h), 0)
    ImageDraw.Draw(head_im).ellipse(HEAD, fill=255)
    head = np.asarray(head_im) > 127

    # The small launcher: what isn't dirt in its box, outside the helmet; grown to take its glow and edges.
    old = np.zeros((h, w), bool)
    x0, y0, x1, y1 = OLD
    old[y0:y1, x0:x1] = nondirt[y0:y1, x0:x1]
    old = grow(old, 6) & ~head
    fill = lg.copy()
    fill[:, :-DIRT_DX] = lg[:, DIRT_DX:]
    m = feather(old, 2.5)[..., None]
    base = lg * (1 - m) + fill * m

    # The launcher's shadow, on lit ground only (shadows don't stack).
    sh = np.asarray(Image.open(os.path.join(out, 'raw_col13', 'slinger_rifle13_launcher', 'shadow.png')))
    sh_a = shifted(sh[..., 3].astype(float) / (65535.0 if sh.max() > 255 else 255.0), SHIFT_X)
    lum = base @ (0.3, 0.59, 0.11)
    lit = (lum > 0.85 * (dirt @ (0.3, 0.59, 0.11))) & ~nondirt
    base = np.where(lit[..., None], base * (1 - SHADOW_K * sh_a)[..., None], base)

    # The launcher, then the painted figure back in front of it.
    L = np.asarray(Image.open(os.path.join(out, 'raw_col13', 'slinger_rifle13_launcher', 'obj.png')).convert('RGBA'))
    L = shifted(L.astype(float), SHIFT_X)
    la = L[..., 3:] / 255
    comp = base * (1 - la) + L[..., :3] * la
    front = (nondirt & ~old) | head
    fm = feather(front, 0.8)[..., None]
    comp = comp * (1 - fm) + lg * fm

    os.makedirs(os.path.join(out, 'col13'), exist_ok=True)
    path = os.path.join(out, 'col13', 'composite_LG23.png')
    Image.fromarray(np.clip(comp, 0, 255).astype(np.uint8)).save(path)
    print(path)


if __name__ == '__main__':
    main(sys.argv[1])
