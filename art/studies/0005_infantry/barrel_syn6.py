"""Study 0005, Syndicate round 6: the Grenadier's barrel half as long again, on the Grenadier with N-GU7's legs.

The user, 2026-12-16: "Let's extend the length of the barrell for the grenadier", then, on twice as long and in light
steel: "The steel look is really bad and the length extension kind of overdid it". So: half as long again, in its own
dark steel (prompts_syn6/bb_1), painted on S6-C-GR21 (legs_syn6.py) by Nano Banana 2 (syn6b/) and by OpenAI
(syn6b_oai/). Each edit's change inside the launcher's box (the barrel and its shadow) is copied back into C-GR21, so
nothing else drifts: S6-C-GR22 (Nano Banana 2's barrel) and S6-C-GR23 (OpenAI's).

python3 barrel_syn6.py OUT_DIR
"""
import os
import sys

import numpy as np
from PIL import Image

from gdo_colour import combine, load

BASE = 'syn6c/S6-C-GR21.png'
BOX = (540, 230, 920, 470)   # the launcher, its longer barrel and their shadow
EDITS = {'S6-C-GR22': 'syn6b/bb_1_0.jpg', 'S6-C-GR23': 'syn6b_oai/bb_1_0.png'}


def main(out):
    base = load(out, BASE)
    for code, p in EDITS.items():
        res, found = combine(base, load(out, p), base, BOX)
        Image.fromarray(np.clip(res, 0, 255).round().astype(np.uint8)).save(os.path.join(out, 'syn6c', code + '.png'))
        print(code, 'change copied from', found)


if __name__ == '__main__':
    main(sys.argv[1])
