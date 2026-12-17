"""Study 0005, Syndicate round 6: the Grenadier's drum made longer and slimmer, on the 3b barrel.

The user, 2026-12-17, on C-GR88/89 (barrel_dress_syn6.py: N-GR83's fluted barrel, "I like 3b", as painted and fitted
to the agreed length): "Can we make the drum a little longer and a little narrower?". Edits of C-GR88 asking for a
drum about a quarter longer along the barrel and a fifth smaller across: first by words alone (prompts_syn6/gt_*;
Nano Banana 2 S6-N-GR91..93, Pro S6-P-GR94: all made the drum longer but also fatter), then with the block-out's drum
made 1.3 times longer and 0.8 times the diameter as a reference (figures_syn6 DRUM_L, DRUM_R; S6-B-GR90;
prompts_syn6/gu_*): Nano Banana 2 S6-N-GR95..97 (longer, no slimmer), OpenAI S6-O-GR98/99 (longer and slimmer, as
asked). OpenAI's drums are laid over C-GR88 and C-GR89 inside the drum's box, where they changed and over the old
drum, tone-fitted on the dirt: S6-C-GR100/101 (O-GR98 on C-GR88/89), S6-C-GR102/103 (O-GR99 on C-GR88/89).

python3 drum_syn6.py OUT_DIR
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

from gdo_colour import blue_of, match_blue
from legs_syn6 import feather, ground, load, masks, ncc, shift
from pick_syn6 import CHOSEN

BOX = (505, 262, 668, 425)      # the drum, old and new, with the strut's foot: x0, y0, x1, y1
COPIES = {'S6-B-GR90': 'blk6e/inputs_syn6/grenadier_f0.png',
          'S6-N-GR91': 'syn6l/gt_1_0.jpg', 'S6-N-GR92': 'syn6l/gt_2_0.jpg', 'S6-N-GR93': 'syn6l/gt_3_0.jpg',
          'S6-P-GR94': 'syn6l_pro/gt_1_0.jpg',
          'S6-N-GR95': 'syn6m2/gu_1_0.jpg', 'S6-N-GR96': 'syn6m2/gu_2_0.jpg', 'S6-N-GR97': 'syn6m2/gu_3_0.jpg',
          'S6-O-GR98': 'syn6m2_oai/gu_1_0.png', 'S6-O-GR99': 'syn6m2_oai/gu_2_0.png'}
LAY = {'S6-C-GR100': ('S6-C-GR88', 'S6-O-GR98'), 'S6-C-GR101': ('S6-C-GR89', 'S6-O-GR98'),
       'S6-C-GR102': ('S6-C-GR88', 'S6-O-GR99'), 'S6-C-GR103': ('S6-C-GR89', 'S6-O-GR99')}


def amber(a):
    """The drum's lit windows: bright, saturated orange-yellow."""
    hsv = np.asarray(Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)).convert('HSV')).astype(float)
    return (hsv[..., 0] > 15) & (hsv[..., 0] < 45) & (hsv[..., 1] > 110) & (hsv[..., 2] > 150)


def grow(m, px):
    return np.asarray(Image.fromarray(m.astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(px))) > 0


def main(out):
    for code, p in COPIES.items():
        Image.open(os.path.join(out, p)).convert('RGB').resize((1024, 1024), Image.LANCZOS).save(
            os.path.join(out, 'syn6c', code + '.png'))
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    x0, y0, x1, y1 = BOX
    box = np.zeros((1024, 1024), bool)
    box[y0:y1, x0:x1] = True
    for code, (bcode, ecode) in LAY.items():
        base = load(out, f'syn6c/{bcode}.png')
        g = base.mean(axis=2)
        fig, sh = masks(base)
        dirt = ~fig & ~sh
        e = load(out, f'syn6c/{ecode}.png')
        ge = e.mean(axis=2)
        sc = [(ncc(ge[150 + dy:450 + dy, 380 + dx:540 + dx], g[150:450, 380:540]), dx, dy)
              for dy in range(-8, 9) for dx in range(-8, 9)]
        _, dx, dy = max(sc)
        e = shift(e, -dx, -dy, ground(e))
        e = e * (base[dirt].mean(axis=0) / np.maximum(e[dirt].mean(axis=0), 1))
        e = match_blue(Image.fromarray(np.clip(e, 0, 255).round().astype(np.uint8)), blue)
        ch = (np.abs(e - base).mean(axis=2) > 28) & box
        ch = np.asarray(Image.fromarray(ch.astype(np.uint8) * 255).filter(ImageFilter.MinFilter(3))) > 0
        drum = grow(amber(base) & box, 25) | grow(amber(e) & box, 25)   # the old and the new drum, with a margin
        m = feather((grow(ch, 11) | drum) & box, 4)[..., None]
        res = base * (1 - m) + e * m
        Image.fromarray(np.clip(res, 0, 255).round().astype(np.uint8)).save(os.path.join(out, 'syn6c', code + '.png'))
        print(f'{code}: {ecode}\'s drum laid over {bcode} by ({dx:+d}, {dy:+d})')


if __name__ == '__main__':
    main(sys.argv[1])
