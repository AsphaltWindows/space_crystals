"""Study 0005, GDO player colour: the user, 2026-12-16, on the infantry review: "maybe not enough player color in
general on some of those models".

Round 6 (prompts_gdo_pc/): one rule for all four, in colour-only edits: 1 the helmet, 2 the shoulders and upper arms,
3 the garment over the chest, 4 = 1 + 2. Dropped: "I think all of these kind of look weird", and "Full blue helmet on
the peace keeper is definitely the weirdest part of it."

Round 7 (prompts_gdo7/), the user's own changes per unit, each painted by Nano Banana 2 (gdo7/) and by OpenAI's
gpt-image-2.6-sunburst (gdo7_oai/): the Peacekeeper's shoulder trim and shield rim thicker (pk_1); a second blue band
at the rear end of the Rocketman's launcher (rm_1); the Drone Operator's drone casing blue (do_1) or blue piping on
her armour vest (do_2); the Field Engineer as chosen ("looks mostly fine"). Her stock holds one drone and she is
without it while it flies and while the next is built, so this script also puts do_1's casing into do_2
(gdo7/do_3_0.png): the change of one edit, inside a box, copied into another edit of the same painting.

Then, on the user's word: "maybe some player color lining on rocketman goggles" (rm_2), put with the launcher band
into gdo7/rm_3_0.png the same way; and "Peacekeeper does look a little too bright. But I like the outer rim of the
shield being played color", so OpenAI's Peacekeeper with its new blue brought to the painting's own (its median hue,
saturation and brightness, the shading kept): gdo7/pk_2_0.png; and, since his own blue is the darkest of the four
units' and the rim then reads weakly at game size, brought to the four's pooled blue: gdo7/pk_3_0.png; and, the
user: "maybe something a little in-between those two", to the mean of the two: gdo7/pk_4_0.png; then "V133 S 176
looks good I think": pk_3 chosen. The user chose the Drone Operator with the chest piping only (G7-N-DO2).

The Rocketman, "maybe still not player-colored enough?": a blue stripe along the launcher (rm_4) and blue piping on his
vest (rm_5), both edits of rm_3, and the two together (gdo7/rm_6_0.png). Then "let's not do the long blue strip on the
rocket launcher but make the 2 blue linings thicker": rm_7, the two bands wider, by both models; OpenAI's in the four
units' blue (gdo7/rm_8_0.png), and Nano Banana 2's with rm_5's piping (gdo7/rm_9_0.png).

python3 gdo_colour.py OUT_DIR   (reads the paintings and the edits in OUT_DIR/gdo7, gdo7_oai; writes OUT_DIR/gdo7/
do_3_0.png, rm_3_0.png, rm_6_0.png, rm_8_0.png, rm_9_0.png and pk_2_0.png to pk_4_0.png)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

from review_infantry import team_weight

DO_BASE, CASING, VEST = 'r5/woman_2_0.jpg', 'gdo7/do_1_0.jpg', 'gdo7/do_2_0.jpg'
CASING_BOX = (360, 20, 540, 260)   # the drone's casing, behind her head, in the 1024 frame
RM_BASE, BAND, GOGGLES = 'r2/gemini-3-pro-image_rocketman_0.jpg', 'gdo7/rm_1_0.jpg', 'gdo7/rm_2_0.jpg'
GOGGLES_BOX = (480, 115, 590, 210)  # the goggles on his helmet
STRIPE, PIPING = 'gdo7/rm_4_0.jpg', 'gdo7/rm_5_0.jpg'  # edits of rm_3
WIDER, WIDER_OAI = 'gdo7/rm_7_0.jpg', 'gdo7_oai/rm_7_0.png'  # the two bands wider, edits of rm_3
PIPING_BOX = (380, 200, 640, 620)   # his vest and webbing
PK_BASE, PK_BRIGHT = 'r4/gun_1_0.jpg', 'gdo7_oai/pk_1_0.png'
FOUR = (PK_BASE, RM_BASE, 'r3/gemini-3-pro-image_field_engineer_0.jpg', DO_BASE)  # the chosen paintings
CHANGED = 18                       # levels (mean of the channels, after a 2 px blur) that count as the edit's change


def load(out, p):
    im = Image.open(os.path.join(out, p)).convert('RGB')
    return np.asarray(im if im.size == (1024, 1024) else im.resize((1024, 1024), Image.LANCZOS)).astype(float)


def combine(base, a, b, box):
    """b with a's change (where a differs from base) inside box copied in, feathered."""
    d = Image.fromarray(np.clip(np.abs(a - base).mean(axis=2), 0, 255).astype(np.uint8))
    ch = np.asarray(d.filter(ImageFilter.GaussianBlur(2))) > CHANGED
    keep = np.zeros_like(ch)
    x0, y0, x1, y1 = box
    keep[y0:y1, x0:x1] = True
    ch &= keep
    m = Image.fromarray(ch.astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(7)).filter(ImageFilter.GaussianBlur(2))
    m = np.asarray(m).astype(float)[..., None] / 255.0
    ys, xs = np.where(ch)
    return b * (1 - m) + a * m, (xs.min(), ys.min(), xs.max(), ys.max()) if len(xs) else None


def blue_of(*images):
    """The median hue, saturation and brightness of the player-colour blue in the images, pooled."""
    px = np.concatenate([np.asarray(im.convert('HSV')).astype(float)[team_weight(im) > 0.8] for im in images])
    return np.median(px, axis=0)


def match_blue(img, target):
    """img with its player-colour blue brought to target (median hue, saturation, brightness), its shading kept."""
    w = team_weight(img)
    hsv = np.asarray(img.convert('HSV')).astype(float)
    h, sat, v = blue_of(img)
    dh, ks, kv = target[0] - h, target[1] / sat, target[2] / v
    new = [(hsv[..., 0] + dh) % 256, np.clip(hsv[..., 1] * ks, 0, 255), np.clip(hsv[..., 2] * kv, 0, 255)]
    new = Image.merge('HSV', [Image.fromarray(c.round().astype(np.uint8)) for c in new]).convert('RGB')
    a, n = np.asarray(img.convert('RGB')).astype(float), np.asarray(new).astype(float)
    print(f'  hue {dh:+.0f}, saturation x{ks:.2f}, brightness x{kv:.2f}')
    return a * (1 - w[..., None]) + n * w[..., None]


def save(res, out, name, found=None):
    path = os.path.join(out, 'gdo7', name)
    Image.fromarray(np.clip(res, 0, 255).astype(np.uint8)).save(path)
    print(path, f'change copied from {found}' if found else '')


def main(out):
    save(*combine(load(out, DO_BASE), load(out, CASING), load(out, VEST), CASING_BOX)[:1], out, 'do_3_0.png')
    res, found = combine(load(out, RM_BASE), load(out, GOGGLES), load(out, BAND), GOGGLES_BOX)
    save(res, out, 'rm_3_0.png', found)
    res, found = combine(load(out, 'gdo7/rm_3_0.png'), load(out, PIPING), load(out, STRIPE), PIPING_BOX)
    save(res, out, 'rm_6_0.png', found)
    res, found = combine(load(out, 'gdo7/rm_3_0.png'), load(out, PIPING), load(out, WIDER), PIPING_BOX)
    save(res, out, 'rm_9_0.png', found)
    img = lambda p: Image.fromarray(load(out, p).astype(np.uint8))
    bright = img(PK_BRIGHT)
    save(match_blue(bright, blue_of(img(PK_BASE))), out, 'pk_2_0.png')                     # his own blue
    own, four = blue_of(img(PK_BASE)), blue_of(*(img(p) for p in FOUR))
    save(match_blue(bright, four), out, 'pk_3_0.png')                                     # the four units' blue
    save(match_blue(bright, (own + four) / 2), out, 'pk_4_0.png')                         # between the two
    save(match_blue(img(WIDER_OAI), four), out, 'rm_8_0.png')                             # OpenAI's wider bands


if __name__ == '__main__':
    main(sys.argv[1])
