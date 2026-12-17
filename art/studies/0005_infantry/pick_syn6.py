"""Study 0005, Syndicate round 6: the Agent's pickaxe moved to its right hand, a miner's size, on the approved legs.

The user, 2026-12-16, on C-AG20 (legs_syn6.py): "Ok actually the massive pickaxe just looks silly let's start by
transferring it to the other hand like it is for all other equipment". The Syndicate carry their gear on the right
arm (factions/syndicate/overview.md > Look (infantry kit)), the near arm at this camera; the Agent held its pick in
the left. Edits by Nano Banana 2 and OpenAI: the pick in the right hand, a sturdy miner's pick, the left arm hanging
empty; hanging at its side (1), across the body at the ready (2), on the right shoulder (3).

First painted on C-AG20 (prompts_syn6/pk_*, the pick also made smaller; syn6p/, syn6p_oai/: C-AG21..26), whose hips
the user then rejected ("Wtf happened to that hip hinge", "Please! Fix those legs before I can look at the pickaxe");
again on the rebuilt Agent C-AG27 (prompts_syn6/pq_*, its pick kept at its normal size; syn6q/, syn6q_oai/:
C-AG28..33).

Each edit is laid over its base, tone-fitted on the dirt and its blue brought to the Syndicate's; inside the approved
legs and their shadows (below HIPS) the base is kept, except where the edit puts a new solid object in front of them
(the pick hanging at the side): a strong change, opened so that edges re-drawn a pixel off don't count.

python3 pick_syn6.py OUT_DIR   (writes OUT_DIR/syn6c/S6-C-AG21..26.png and S6-C-AG28..33.png)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

from gdo_colour import blue_of, match_blue
from legs_syn6 import feather, ground, grow, load, masks, ncc, shift

HIPS, LEGS_X = 410, (380, 690)   # the bases' legs (N-GU7's) below the hips, and their columns
JOBS = {  # base: {code: (path in OUT_DIR, what it is)}
    'syn6c/S6-C-AG20.png': {
        'S6-C-AG21': ('syn6p/pk_1_0.jpg', 'pick at its side, Nano Banana 2 (left in the left hand)'),
        'S6-C-AG22': ('syn6p_oai/pk_1_0.png', 'pick hanging from the right hand at its side, OpenAI'),
        'S6-C-AG23': ('syn6p/pk_2_0.jpg', 'pick across the body, Nano Banana 2'),
        'S6-C-AG24': ('syn6p_oai/pk_2_0.png', 'pick across the body, OpenAI'),
        'S6-C-AG25': ('syn6p/pk_3_0.jpg', 'pick on the right shoulder, Nano Banana 2'),
        'S6-C-AG26': ('syn6p_oai/pk_3_0.png', 'pick on the right shoulder, OpenAI'),
    },
    'syn6c/S6-C-AG27.png': {
        'S6-C-AG28': ('syn6q/pq_1_0.jpg', 'pick hanging at its side, Nano Banana 2'),
        'S6-C-AG29': ('syn6q_oai/pq_1_0.png', 'pick hanging at its side, OpenAI'),
        'S6-C-AG30': ('syn6q/pq_2_0.jpg', 'pick across the body, Nano Banana 2'),
        'S6-C-AG31': ('syn6q_oai/pq_2_0.png', 'pick across the body, OpenAI'),
        'S6-C-AG32': ('syn6q/pq_3_0.jpg', 'pick on the right shoulder, Nano Banana 2'),
        'S6-C-AG33': ('syn6q_oai/pq_3_0.png', 'pick on the right shoulder, OpenAI'),
    },
}
CHOSEN = ('syn5e/S5-N-AG2.png', 'syn5e/S5-N-GU4.png', 'syn5e/S5-P-GR9.png')


def lay_over(out, base_path, edits, blue):
    """Each edit (code: (path in OUT_DIR, what)) laid over the base and saved as OUT_DIR/syn6c/<code>.png."""
    base = load(out, base_path)
    g = base.mean(axis=2)
    fig, sh = masks(base)
    zone = np.zeros(g.shape, bool)
    zone[HIPS:, LEGS_X[0]:LEGS_X[1]] = True
    legs = (grow(fig & zone, 9) | grow(sh & zone, 9)) & zone
    name = os.path.basename(base_path)[3:-4]
    for code, (p, what) in edits.items():
        e = load(out, p)
        ge = e.mean(axis=2)
        sc = [(ncc(ge[470 + dy:640 + dy, 400 + dx:680 + dx], g[470:640, 400:680]), dx, dy)
              for dy in range(-10, 11) for dx in range(-10, 11)]
        _, dx, dy = max(sc)
        e = shift(e, -dx, -dy, ground(e))
        dirt = ~fig & ~sh
        e = e * (base[dirt].mean(axis=0) / np.maximum(e[dirt].mean(axis=0), 1))
        e = match_blue(Image.fromarray(np.clip(e, 0, 255).round().astype(np.uint8)), blue)
        diff = (np.abs(e - base).mean(axis=2) > 50).astype(np.uint8) * 255
        new = np.asarray(Image.fromarray(diff).filter(ImageFilter.MinFilter(7)).filter(ImageFilter.MaxFilter(13))) > 0
        keep = feather(legs & ~new, 3)[..., None]          # where the base's legs stay
        res = base * keep + e * (1 - keep)
        Image.fromarray(np.clip(res, 0, 255).round().astype(np.uint8)).save(os.path.join(out, 'syn6c', code + '.png'))
        print(f'{code}: {what}; laid over {name} by ({dx:+d}, {dy:+d}); new object over the legs: '
              f'{int((legs & new).sum())} px')


def main(out):
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    for base_path, edits in JOBS.items():
        lay_over(out, base_path, edits, blue)


if __name__ == '__main__':
    main(sys.argv[1])
