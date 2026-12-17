"""Study 0005, Colonists round 18: the raised Slinger's own left thigh is the Legionnaire (Rifle)'s.

The user, 2026-12-16, on round 17: "I was talking about his own left", then "But what you did is good too, but it was
just less of a blatant problem". So his own left thigh, the one on the image's right, is copied from L5-N-LG7's own
left thigh, as round 17 did for his right one, which stays. On L10-P-SM36 this thigh was still round 15's repaint: a
long pale plate, and above the knee the top of the bulky pad that round 15 had added and round 16 cut off at the knee.

LG7 moved 96 px down its frame lies over this leg (at the knee: no shift). Nothing covers this thigh in either
painting: his arm on this side is raised to the launcher in one and holds the rifle in the other. The thigh is copied
from the hip to the top of the knee, tone-matched (THIGH); the knee and the rest of the leg stay as round 16 made them,
the Legionnaire (Sabre)'s.

python3 thigh_col18.py OUT_DIR   (reads OUT_DIR/col8e/L5-N-LG7.jpg and col17f/L10-P-SM36.jpg;
writes OUT_DIR/col18/L10-P-SM37.png)
"""
import os
import sys

import numpy as np
from PIL import Image

from thighs_col17 import LEGS, LIFT, fit, load, poly

THIGH = [(540, 424), (590, 424), (599, 448), (602, 475), (600, 500), (597, 523), (556, 525), (550, 500), (544, 472),
         (538, 446)]   # his left thigh, hip to knee, in the Slinger's frame


def main(out):
    lg7 = load(os.path.join(out, 'col8e', 'L5-N-LG7.jpg'), LIFT)
    sm = load(os.path.join(out, 'col17f', 'L10-P-SM36.jpg'))
    m = poly(sm.shape, THIGH, 1.5)
    res = sm * (1 - m) + fit(lg7, sm, LEGS) * m
    os.makedirs(os.path.join(out, 'col18'), exist_ok=True)
    path = os.path.join(out, 'col18', 'L10-P-SM37.png')
    Image.fromarray(np.clip(res, 0, 255).astype(np.uint8)).save(path)
    print(path)


if __name__ == '__main__':
    main(sys.argv[1])
