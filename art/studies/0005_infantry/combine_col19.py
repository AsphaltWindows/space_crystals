"""Study 0005, Colonists round 19: one Psion painting with the head of one edit and the glaive of another.

Both edits start from the same painting (BASE, the closer-guards Psion, col19e/gd_1_0.jpg) and line up with it exactly
(measured: no shift on the legs, chest and tail). The glaive edit's changes are found by comparing it with BASE (the
blade grown down the staff, the staff's lower end gone and the ground painted where it was), kept outside the head,
widened a little and feathered, and copied into the head edit.

python3 combine_col19.py OUT_DIR HEAD GLAIVE OUT   (paths relative to OUT_DIR, e.g.
    python3 combine_col19.py $S col19e/hd_1_0.jpg col19e/gl_3_0.jpg col19/comb_hd1_gl3.png)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from thighs_col17 import load

BASE = 'col19e/gd_1_0.jpg'
HEAD = (430, 50, 620, 250)    # the head and dreadlocks: always the head edit's
CHANGED = 14                  # levels (mean of the channels, after a 3 px blur) that count as the glaive edit's change


def main(out, head_path, glaive_path, dest):
    base, head, glaive = (load(os.path.join(out, p)) for p in (BASE, head_path, glaive_path))
    d = Image.fromarray(np.clip(np.abs(glaive - base).mean(axis=2), 0, 255).astype(np.uint8))
    ch = np.asarray(d.filter(ImageFilter.GaussianBlur(3))) > CHANGED
    keep = Image.new('L', d.size, 0)
    ImageDraw.Draw(keep).rectangle(HEAD, fill=255)
    ch &= np.asarray(keep) == 0
    m = Image.fromarray(ch.astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(15)).filter(ImageFilter.GaussianBlur(4))
    m = np.asarray(m).astype(float)[..., None] / 255.0
    res = head * (1 - m) + glaive * m
    path = os.path.join(out, dest)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    Image.fromarray(np.clip(res, 0, 255).astype(np.uint8)).save(path)
    print(path)


if __name__ == '__main__':
    main(*sys.argv[1:5])
