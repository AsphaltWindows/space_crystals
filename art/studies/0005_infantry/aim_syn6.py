"""Study 0005, Syndicate round 6: the Grenadier's launcher aimed up, on the approved legs.

The user, 2026-12-16, on the set (C-AG20, C-GU13, C-GR23): "The Grenadier weapon doesn't exactly make sense with the
way it connects because will to be aimed higher up for a parabolic projectile launch. Btw I'm happy with rh legs but
just thinking about how to make the grenadier more distinct".

Edits of C-GR23 (prompts_syn6/am_*), by Nano Banana 2 (syn6a/) and OpenAI (syn6a_oai/): the right forearm raised so
the launcher points up, about 35 degrees (1) or 55 (2), like a mortar; and 45 with a round grenade drum on its back
feeding the launcher over the shoulder (3). The launcher stays clamped under the right forearm, its barrel past the
fist (factions/syndicate/overview.md > Look (infantry kit)). Each edit is laid over C-GR23 (the best shift on the legs),
tone-fitted on the dirt, its blue brought to the Syndicate's, and taken only above the thighs (y < CUT, feathered):
below, C-GR23's legs, which the user approved ("I'm happy with the legs"), stay as they are.

python3 aim_syn6.py OUT_DIR   (writes OUT_DIR/syn6c/S6-C-GR24..33.png)
"""
import os
import sys

import numpy as np
from PIL import Image

from gdo_colour import blue_of, match_blue
from legs_syn6 import ground, load, masks, ncc, shift

BASE = 'syn6c/S6-C-GR23.png'
CUT, FEATHER = 430, 12
EDITS = {  # code: (path in OUT_DIR, what it is)
    'S6-C-GR24': ('syn6a/am_1_0.jpg', 'launcher aimed up about 35 degrees, Nano Banana 2'),
    'S6-C-GR25': ('syn6a_oai/am_1_0.png', 'launcher aimed up about 35 degrees, OpenAI'),
    'S6-C-GR26': ('syn6a/am_2_0.jpg', 'launcher aimed up about 55 degrees, Nano Banana 2'),
    'S6-C-GR27': ('syn6a_oai/am_2_0.png', 'launcher aimed up about 55 degrees, OpenAI'),
    'S6-C-GR28': ('syn6a/am_3_0.jpg', 'launcher aimed up about 45 degrees, grenade drum on the back, Nano Banana 2'),
    'S6-C-GR29': ('syn6a_oai/am_3_0.png', 'launcher aimed up about 45 degrees, grenade drum on the back, OpenAI'),
    # the user: "we still want it to be a clip on thing. But maybe you clip it onto something where the angle of the
    # launcher is naturally angled, perhaps with some protractor-looking mechanism between where the arm enters and
    # the weapon begins": the forearm level as before, the launcher tilted up on a hinged mount with a graduated
    # half-disc and a locking lever (prompts_syn6/pm_*), about 40 (1) or 55 degrees (2)
    'S6-C-GR30': ('syn6m/pm_1_0.jpg', 'launcher on a protractor mount, about 40 degrees, Nano Banana 2'),
    'S6-C-GR31': ('syn6m_oai/pm_1_0.png', 'launcher on a protractor mount, about 40 degrees, OpenAI'),
    'S6-C-GR32': ('syn6m/pm_2_0.jpg', 'launcher on a protractor mount, about 55 degrees, Nano Banana 2'),
    'S6-C-GR33': ('syn6m_oai/pm_2_0.png', 'launcher on a protractor mount, about 55 degrees, OpenAI'),
}
CHOSEN = ('syn5e/S5-N-AG2.png', 'syn5e/S5-N-GU4.png', 'syn5e/S5-P-GR9.png')


def main(out):
    base = load(out, BASE)
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    g = base.mean(axis=2)
    for code, (p, what) in EDITS.items():
        e = load(out, p)
        ge = e.mean(axis=2)
        # the shift laying the edit's legs over the base's (the legs should be unchanged)
        sc = [(ncc(ge[460 + dy:640 + dy, 380 + dx:720 + dx], g[460:640, 380:720]), dx, dy)
              for dy in range(-10, 11) for dx in range(-10, 11)]
        _, dx, dy = max(sc)
        e = shift(e, -dx, -dy, ground(e))
        fig, sh = masks(base)
        dirt = ~fig & ~sh
        dirt[:, :] &= np.arange(1024)[:, None] < CUT       # the dirt above the cut, where the edit is taken
        e = e * (base[dirt].mean(axis=0) / np.maximum(e[dirt].mean(axis=0), 1))
        e = match_blue(Image.fromarray(np.clip(e, 0, 255).round().astype(np.uint8)), blue)
        m = np.clip((CUT - np.arange(1024)) / FEATHER, 0, 1)[:, None, None]   # 1 above the cut, 0 below
        res = e * m + base * (1 - m)
        Image.fromarray(np.clip(res, 0, 255).round().astype(np.uint8)).save(os.path.join(out, 'syn6c', code + '.png'))
        print(f'{code}: {what}; laid over C-GR23 by ({dx:+d}, {dy:+d})')


if __name__ == '__main__':
    main(sys.argv[1])
