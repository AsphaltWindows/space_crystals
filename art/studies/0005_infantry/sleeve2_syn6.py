"""Study 0005, Syndicate round 6: the Grenadier's mount refined on O-GR52.

The user, 2026-12-17, picking O-GR52 with my suggestion (the hand inside the sleeve, the barrel lengthened about
halfway toward P-GR53's): "Your suggestion is good but we should make the sleeve a little more sophisticated also you
can imagine that the trigger should be inside a sleeve and we need a drum that probably gets loaded from the side of
the other hand".

The block-out (figures_syn6.mount) got a tapered, closed sleeve over the forearm and the hand, which grips the trigger
inside, with a cuff, a spine, two bands and an amber readout; a coiled trigger line down the strut; a revolving drum
under the barrel's line, its loading gate on the inner side, where the left hand reaches; the barrel past the collar
1.3 times the strut-to-collar length (S6-B-GR54 at 1.1, S6-B-GR58 at 1.3). Nano Banana 2 and Gemini 3 Pro then edited
O-GR52 to that mount (prompts_syn6/gq_*, references: the block-out at the same view and the mount alone from the same
side; OpenAI's safety filter refused the prompt): S6-N-GR55/56 and S6-P-GR57 on S6-B-GR54 (the barrels came out
longer than P-GR53's; 56 grew a stand to the ground, 57 kept the fist out of the sleeve), S6-N-GR59..61 on S6-B-GR58,
held to the block-out's barrel (60 long again, 61 a stand to the ground). N-GR59 is laid over O-GR52 inside the
mount's box, where it changed, tone-fitted on the dirt and its blue brought to the Syndicate's: S6-C-GR62.

Then the user, on that sleeve: "Can we make the sleeve look a little bit less like a metal condom. If nothing else makes
sense here that looks good maybe we can have the hand be free on the end of the tube holding onto some joystick-type
thing with button to shoot under the thumb or w.e", and: "We also need to give this gun a distinctive look that will
help identify the unit as compared to the Agent [...] maybe the yellow light thing should be bigger and along side the
base of the barrel". Block-outs (figures_syn6.mount, style 'closed' and 'grip'): a faceted, segmented sleeve with a
hinge, latches and a flat bevelled front, the hand inside (A, S6-B-GR63); or ending at the wrist, the hand out round a
stick with the fire button under the thumb, on a bracket that also carries the collar (B, S6-B-GR64); in both the amber
moved off the sleeve to a bigger drum, long windows down its sides glowing with the grenades' lights. Edits of C-GR62
(prompts_syn6/gr_*): Nano Banana 2 A1..3 (S6-N-GR65..67), B1..3 (S6-N-GR68..70), Pro B (S6-P-GR71); B1 lost the stick
and B2 flattened the barrel. A2, A3, B3 and Pro's B laid over C-GR62: S6-C-GR72..75.

python3 sleeve2_syn6.py OUT_DIR   (writes OUT_DIR/syn6c/S6-B-GR54.png, S6-B-GR58.png, the edits' copies S6-N-GR55,
56, 59..61 and S6-P-GR57, S6-C-GR62; S6-B-GR63/64, S6-N-GR65..70, S6-P-GR71 and S6-C-GR72..75)
"""
import os
import shutil
import sys

import numpy as np
from PIL import Image, ImageFilter

from gdo_colour import blue_of, match_blue
from legs_syn6 import feather, ground, load, masks, ncc, shift
from pick_syn6 import CHOSEN

BOX = (520, 140, 900, 500)    # the sleeve, the strut, the trigger line, the drum and the barrel: x0, y0, x1, y1
COPIES = {'S6-B-GR54': 'blk6b/inputs_syn6/grenadier_f0.png', 'S6-B-GR58': 'blk6c/inputs_syn6/grenadier_f0.png',
          'S6-N-GR55': 'syn6h/gq_1_0.jpg', 'S6-N-GR56': 'syn6h/gq_2_0.jpg', 'S6-P-GR57': 'syn6h_pro/gq_1_0.jpg',
          'S6-N-GR59': 'syn6i/gq_1_0.jpg', 'S6-N-GR60': 'syn6i/gq_2_0.jpg', 'S6-N-GR61': 'syn6i/gq_3_0.jpg',
          'S6-B-GR63': 'blk6d/inputs_syn6/grenadier_f0.png', 'S6-B-GR64': 'blk6d/inputs_syn6/grenadier_grip_f0.png',
          'S6-N-GR65': 'syn6j/gr_a1_0.jpg', 'S6-N-GR66': 'syn6j/gr_a2_0.jpg', 'S6-N-GR67': 'syn6j/gr_a3_0.jpg',
          'S6-N-GR68': 'syn6j/gr_b1_0.jpg', 'S6-N-GR69': 'syn6j/gr_b2_0.jpg', 'S6-N-GR70': 'syn6j/gr_b3_0.jpg',
          'S6-P-GR71': 'syn6j_pro/gr_b1_0.jpg'}
LAY = {  # code: (base, edit), in order: a composite can be the next one's base
    'S6-C-GR62': ('syn6c/S6-O-GR52.png', 'syn6i/gq_1_0.jpg'),
    'S6-C-GR72': ('syn6c/S6-C-GR62.png', 'syn6j/gr_a2_0.jpg'),
    'S6-C-GR73': ('syn6c/S6-C-GR62.png', 'syn6j/gr_a3_0.jpg'),
    'S6-C-GR74': ('syn6c/S6-C-GR62.png', 'syn6j/gr_b3_0.jpg'),
    'S6-C-GR75': ('syn6c/S6-C-GR62.png', 'syn6j_pro/gr_b1_0.jpg'),
}


def main(out):
    for code, p in COPIES.items():
        Image.open(os.path.join(out, p)).convert('RGB').resize((1024, 1024), Image.LANCZOS).save(
            os.path.join(out, 'syn6c', code + '.png'))
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    x0, y0, x1, y1 = BOX
    box = np.zeros((1024, 1024), bool)
    box[y0:y1, x0:x1] = True
    for code, (base_path, p) in LAY.items():
        base = load(out, base_path)
        g = base.mean(axis=2)
        fig, sh = masks(base)
        dirt = ~fig & ~sh
        e = load(out, p)
        ge = e.mean(axis=2)
        sc = [(ncc(ge[150 + dy:450 + dy, 380 + dx:540 + dx], g[150:450, 380:540]), dx, dy)
              for dy in range(-8, 9) for dx in range(-8, 9)]
        _, dx, dy = max(sc)
        e = shift(e, -dx, -dy, ground(e))
        e = e * (base[dirt].mean(axis=0) / np.maximum(e[dirt].mean(axis=0), 1))
        e = match_blue(Image.fromarray(np.clip(e, 0, 255).round().astype(np.uint8)), blue)
        ch = ((np.abs(e - base).mean(axis=2) > 24) & box).astype(np.uint8) * 255
        ch = np.asarray(Image.fromarray(ch).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(15))) > 0
        m = feather(ch & box, 3)[..., None]
        res = base * (1 - m) + e * m
        Image.fromarray(np.clip(res, 0, 255).round().astype(np.uint8)).save(os.path.join(out, 'syn6c', code + '.png'))
        print(f'{code}: {p} laid over {base_path[6:-4]} by ({dx:+d}, {dy:+d}) inside {BOX}; changed {int(ch.sum())} px')


if __name__ == '__main__':
    main(sys.argv[1])
