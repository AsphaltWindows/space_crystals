"""Study 0005, Syndicate round 6: the Grenadier on its agreed launcher mount, painted over a 3D block-out seen from
its right side.

The mount, agreed with the user 2026-12-17 as a diagram (mount_diagram_strut.py, grenadier_mount_diagram3.png), was
built in 3D (figures_syn6.py, with the canon legs rebuilt for the side view) and rendered at the game's camera at
facing 0, the unit's right side to the camera (render.py --facing 0): at the concepts' facing (315) the forearm points
at the viewer and the mount hides behind the sleeve. The user, shown both: "It looks really low quality at this point
but I guess?".

Paint-overs of that block-out (prompts_syn6/gp_*; the look from C-GR23's head and shoulders, the legs from C-GU13's)
by Nano Banana 2 (syn6g/), OpenAI (syn6g_oai/) and Gemini 3 Pro (syn6g_pro/): the mount in dark steel with worn
edges (1) or a shade lighter than the jumpsuit (2). Each is tone-fitted to the block-out's dirt, a gain per channel,
and its blue brought to the Syndicate's.

python3 side_syn6.py OUT_DIR   (writes OUT_DIR/syn6c/S6-B-GR48.png, the block-out, and S6-{N,O,P}-GR49..53.png)
"""
import os
import sys

import numpy as np
from PIL import Image

from gdo_colour import blue_of, match_blue
from legs_syn6 import load, masks
from pick_syn6 import CHOSEN

BLOCK = ('S6-B-GR48', 'blk6/inputs_syn6/grenadier_f0.png')
EDITS = {  # code: (path in OUT_DIR, what it is)
    'S6-N-GR49': ('syn6g/gp_1_0.jpg', 'Nano Banana 2, dark steel (a gun with a grip and a drum in front; no sleeve)'),
    'S6-N-GR50': ('syn6g/gp_2_0.jpg', 'Nano Banana 2, lighter (the hand holds the barrel; no sleeve)'),
    'S6-O-GR51': ('syn6g_oai/gp_1_0.png', 'OpenAI, dark steel'),
    'S6-O-GR52': ('syn6g_oai/gp_2_0.png', 'OpenAI, lighter'),
    'S6-P-GR53': ('syn6g_pro/gp_1_0.jpg', 'Gemini 3 Pro, dark steel (the barrel lengthened; the sleeve reads as a tube)'),
}


def save(out, code, a):
    Image.fromarray(np.clip(a, 0, 255).round().astype(np.uint8)).save(os.path.join(out, 'syn6c', code + '.png'))


def main(out):
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    base = load(out, BLOCK[1])
    save(out, BLOCK[0], base)
    fig, sh = masks(base)
    dirt = base[~fig & ~sh].mean(axis=0)
    for code, (p, what) in EDITS.items():
        e = load(out, p)
        fe, she = masks(e)
        gain = dirt / np.maximum(e[~fe & ~she].mean(axis=0), 1)
        e = match_blue(Image.fromarray(np.clip(e * gain, 0, 255).round().astype(np.uint8)), blue)
        save(out, code, e)
        print(f'{code}: {what}; dirt gains {np.round(gain, 3)}')


if __name__ == '__main__':
    main(sys.argv[1])
