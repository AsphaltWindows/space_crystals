"""Study 0005, Colonists round 14: move the stowed launcher's grip in L5-N-LG43 further from the band.

The user, 2026-12-16, on the pair L10-P-SM19 + L5-N-LG43: "The handles are a different color and somewhat
differently distanced from the player color band ... I like the dark handle. And the slightly thinner launcher barrels"
on LG43. Measured along the barrels, with the band's distance from the mouths as the yardstick: the raised hand grips
about 1.9 times as far from the mouths as the band. LG43's grip root is about 1.6 times as far, right under the band.
So the grip (its arm and bar) is cut out and put back DY px lower. The dirt it leaves is filled from beside it,
the barrel under its root from the same columns lower down (the barrels are upright).

python3 grip_col14.py OUT_DIR   (reads OUT_DIR/col13f/L5-N-LG43.jpg, writes OUT_DIR/col14/L5-N-LG44.png)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

DY = 13                        # px down: the grip root from 27 to 40 px below the band's middle (LG43 at 1024 px)
# The grip in LG43, its arm and bar, with a px or two of margin. Its root starts just under the band's corner, so the
# band's own dark rim is left where it is.
GRIP = [(585, 123), (591, 126), (601, 131), (617, 133), (618, 173), (595, 173), (595, 146), (588, 141), (583, 139),
        (582, 128)]
BARREL_EDGE = 590              # left of this the grip lies over the barrels, right of it over dirt
DIRT_DX = 50                   # clean dirt this far to the right, on the same rows
BARREL_DY = 26                 # plain barrel this far below the old root, the same columns (the barrels are upright)


def poly(shape, pts, blur):
    m = Image.new('L', (shape[1], shape[0]), 0)
    ImageDraw.Draw(m).polygon(pts, fill=255)
    return np.asarray(m.filter(ImageFilter.GaussianBlur(blur))).astype(float)[..., None] / 255.0


def main(out):
    im = np.asarray(Image.open(os.path.join(out, 'col13f', 'L5-N-LG43.jpg')).convert('RGB')).astype(float)
    h, w, _ = im.shape
    xx = np.arange(w)[None, :, None]

    # 1. Fill where the grip was: dirt from the right, the barrel from below.
    fill = im.copy()
    fill[:, :w - DIRT_DX] = im[:, DIRT_DX:]
    below = im.copy()
    below[:h - BARREL_DY] = im[BARREL_DY:]
    fill = np.where(xx < BARREL_EDGE, below, fill)
    a = poly(im.shape, GRIP, 0.7)
    base = im * (1 - a) + fill * a

    # 2. The grip, DY px lower: the same pixels, over the same kinds of ground.
    moved = [(x, y + DY) for x, y in GRIP]
    g = np.zeros_like(im)
    g[DY:] = im[:h - DY]
    ga = poly(im.shape, moved, 0.7)
    res = base * (1 - ga) + g * ga

    os.makedirs(os.path.join(out, 'col14'), exist_ok=True)
    path = os.path.join(out, 'col14', 'L5-N-LG44.png')
    Image.fromarray(np.clip(res, 0, 255).astype(np.uint8)).save(path)
    print(path)


if __name__ == '__main__':
    main(sys.argv[1])
