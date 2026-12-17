"""Study 0005, Syndicate round 6: the picked launcher (S6-C-GR159) on the Grenadier at the concepts' facing, 315.

The user, 2026-12-17, on C-GR159 (module_syn6.py, drawn from the side, facing 0): "Ok but can we angle the grenadier
to face the same direction as the other 2 units?". The block-out's launcher squared like C-GR159
(figures_syn6.module) and rendered at 315 (S6-B-GR160, `grenadier_mod20`); edits of C-GR21 (the Grenadier at 315,
S5-P-GR9's body on the canon legs; prompts_syn6/fa_*), the block-out for the arrangement and a close-up of
C-GR159's launcher for the look: Nano Banana 2 S6-N-GR161..164. (No OpenAI: its moderation blocks the launcher's
wording, and rewording a prompt to get past a provider's filter is not done.)

The user on C-GR167: "The gun looks obnoxiously large and also isn't facing in the direction that the unit is facing".
The close-up of the side view had set the launcher's scale (about twice the block-out's) and its angle (up and to the
right, as seen from the side). So the block-out at 315 with the launcher marked pale (render.py --mark: S6-B-GR169)
was the only reference, and the size said against the body: edits of C-GR167 to shrink and turn it (prompts_syn6/fc_*,
Nano Banana 2 S6-N-GR170..173: smaller, but pointing right along C-GR167's sleeve, which had itself turned toward the
side view; not laid in) and of C-GR21 anew (fd_*, S6-N-GR174..177: pointing where the unit faces, to the lower right
along the forearm, about the old launcher's size), laid in as C-GR178..181. C-GR181 (fd4) the best: compact, the
receiver's amber strip, the arc on the sleeve; still about twice the block-out's bulk, so shrunk toward it in edits
of C-GR181 (fe_*, S6-N-GR182..185), laid in as C-GR186..189.

Each edit is laid over C-GR21 where it changed, inside the right arm's and the launchers' zone (the old launcher
and the new, the right forearm, the sleeve) and the ground to the right (the old barrel's shadow), tone-fitted on the
dirt, its blue the Syndicate's; the head, the body and the legs below the hips stay C-GR21's. LAY: composite: edit.

python3 face315_syn6.py OUT_DIR
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

from gdo_colour import blue_of, match_blue
from glow_syn6 import save
from legs_syn6 import feather, ground, load, masks, ncc, shift
from pick_syn6 import CHOSEN

BASE = 'syn6c/S6-C-GR21.png'
ZONE = (400, 190, 800, 480)        # the right arm and the launchers, old and new: x0, y0, x1, y1
SHADOW = (640, 150, 1024, 650)     # the ground to the right, with the old barrel's shadow
COPIES = {'S6-B-GR160': 'blk6h/inputs_syn6/grenadier_mod20.png',
          'S6-N-GR161': 'syn6w2/fa_1_0.jpg', 'S6-N-GR162': 'syn6w2/fa_2_0.jpg',
          'S6-N-GR163': 'syn6w2/fa_3_0.jpg', 'S6-N-GR164': 'syn6w2/fa_4_0.jpg',
          'S6-B-GR169': 'blk6h/inputs_syn6/grenadier_mod20_mark.png',
          'S6-N-GR170': 'syn6aa/fc_1_0.jpg', 'S6-N-GR171': 'syn6aa/fc_2_0.jpg',
          'S6-N-GR172': 'syn6aa/fc_3_0.jpg', 'S6-N-GR173': 'syn6aa/fc_4_0.jpg',
          'S6-N-GR174': 'syn6ab/fd_1_0.jpg', 'S6-N-GR175': 'syn6ab/fd_2_0.jpg',
          'S6-N-GR176': 'syn6ab/fd_3_0.jpg', 'S6-N-GR177': 'syn6ab/fd_4_0.jpg',
          'S6-N-GR182': 'syn6ac/fe_1_0.jpg', 'S6-N-GR183': 'syn6ac/fe_2_0.jpg',
          'S6-N-GR184': 'syn6ac/fe_3_0.jpg', 'S6-N-GR185': 'syn6ac/fe_4_0.jpg'}
LAY = {'S6-C-GR165': 'S6-N-GR161', 'S6-C-GR166': 'S6-N-GR162', 'S6-C-GR167': 'S6-N-GR163', 'S6-C-GR168': 'S6-N-GR164',
       'S6-C-GR178': 'S6-N-GR174', 'S6-C-GR179': 'S6-N-GR175', 'S6-C-GR180': 'S6-N-GR176', 'S6-C-GR181': 'S6-N-GR177',
       'S6-C-GR186': 'S6-N-GR182', 'S6-C-GR187': 'S6-N-GR183', 'S6-C-GR188': 'S6-N-GR184', 'S6-C-GR189': 'S6-N-GR185'}


def main(out):
    for code, p in COPIES.items():
        Image.open(os.path.join(out, p)).convert('RGB').resize((1024, 1024), Image.LANCZOS).save(
            os.path.join(out, 'syn6c', code + '.png'))
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    base = load(out, BASE)
    g = base.mean(axis=2)
    fig, sh = masks(base)
    dirt = ~fig & ~sh
    region = np.zeros((1024, 1024), bool)
    for x0, y0, x1, y1 in (ZONE, SHADOW):
        region[y0:y1, x0:x1] = True
    for code, src in LAY.items():
        e = load(out, f'syn6c/{src}.png')
        ge = e.mean(axis=2)
        sc = [(ncc(ge[40 + dy:200 + dy, 420 + dx:600 + dx], g[40:200, 420:600]), dx, dy)     # on the head
              for dy in range(-8, 9) for dx in range(-8, 9)]
        _, dx, dy = max(sc)
        e = shift(e, -dx, -dy, ground(e))
        e = e * (base[dirt].mean(axis=0) / np.maximum(e[dirt].mean(axis=0), 1))
        e = match_blue(Image.fromarray(np.clip(e, 0, 255).round().astype(np.uint8)), blue)
        ch = ((np.abs(e - base).mean(axis=2) > 20) & region).astype(np.uint8) * 255
        ch = np.asarray(Image.fromarray(ch).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(15))) > 0
        m = feather(ch & region, 4)[..., None]
        save(out, code, base * (1 - m) + e * m)
        print(f'{code}: {src} laid over C-GR21 by ({dx:+d}, {dy:+d})')


if __name__ == '__main__':
    main(sys.argv[1])
