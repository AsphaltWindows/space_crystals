"""Study 0005, Syndicate round 6: the Grenadier's launcher worn as a sleeve over the forearm, like the Guard's laser.

The user, 2026-12-16: "For grenadier can we make the attachment point something you stick your arm into like for the
Guard's laser", then "And then from underneath where you stick your hand there's the angle attachment which allows for
the launcher to have an upwards tilt while the forearm is horizontal".

Edits of S6-C-GR33 (aim_syn6.py: the launcher at about 55 degrees on a pivot with a graduated half-disc, the forearm
level), by Nano Banana 2 and OpenAI:
- prompts_syn6/sl_*, my first reading, the pivot in front of the sleeve: a long sleeve (1), a short squared housing
  (2), and OpenAI shown the Guard S6-C-GU13 as a reference for the way it is worn (3); syn6s/, syn6s_oai/.
- prompts_syn6/su_*, the user's layout, the angle mount under the sleeve, below the hand: the same three; syn6u/,
  syn6u_oai/.
Each is laid over C-GR33 as the Agent's pick edits were (pick_syn6.lay_over): the approved legs are kept below the
hips, except where the edit puts a new object in front of them.

python3 sleeve_syn6.py OUT_DIR   (writes OUT_DIR/syn6c/S6-C-GR34..47.png, those whose edit exists)
"""
import os
import sys

from PIL import Image

from gdo_colour import blue_of
from pick_syn6 import CHOSEN, lay_over

BASE = 'syn6c/S6-C-GR33.png'
EDITS = {  # code: (path in OUT_DIR, what it is)
    'S6-C-GR34': ('syn6s/sl_1_0.jpg', 'long sleeve, the pivot in front of it, Nano Banana 2'),
    'S6-C-GR35': ('syn6s_oai/sl_1_0.png', 'long sleeve, the pivot in front of it, OpenAI'),
    'S6-C-GR36': ('syn6s/sl_2_0.jpg', 'squared housing, the pivot in front of it, Nano Banana 2'),
    'S6-C-GR37': ('syn6s_oai/sl_2_0.png', 'squared housing, the pivot in front of it, OpenAI'),
    'S6-C-GR38': ('syn6s_oai/sl_3_0.png', "worn as the Guard wears its laser (shown), the pivot in front, OpenAI"),
    'S6-C-GR39': ('syn6u/su_1_0.jpg', 'long sleeve, the angle mount under it, Nano Banana 2'),
    'S6-C-GR40': ('syn6u_oai/su_1_0.png', 'long sleeve, the angle mount under it, OpenAI'),
    'S6-C-GR41': ('syn6u/su_2_0.jpg', 'squared housing, the angle mount under it, Nano Banana 2'),
    'S6-C-GR42': ('syn6u_oai/su_2_0.png', 'squared housing, the angle mount under it, OpenAI'),
    'S6-C-GR43': ('syn6u_oai/su_3_0.png', "worn as the Guard wears its laser (shown), the angle mount under it, OpenAI"),
    # the user: "Maybe instead of it being from the pivot (whatever you mean by that) it can come from underneath the part
    # where the arm is already inserted into/covered by the attachment, so it doesn't have to have a convoluted thing at
    # the end which in practice would add a lot of torque and make aiming harder": the launcher fixed under the part
    # covering the arm on a short wedge bracket with protractor marks, nothing past the hand but the barrel; edits of
    # the long sleeve C-GR40 (prompts_syn6/sw_*) and of the ribbed housing C-GR42 (sx_*); syn6w/, syn6w_oai/
    'S6-C-GR44': ('syn6w/sw_1_0.jpg', 'launcher under the long sleeve (C-GR40), Nano Banana 2'),
    'S6-C-GR45': ('syn6w_oai/sw_1_0.png', 'launcher under the long sleeve (C-GR40), OpenAI'),
    'S6-C-GR46': ('syn6w/sx_2_0.jpg', 'launcher under the ribbed housing (C-GR42), Nano Banana 2'),
    'S6-C-GR47': ('syn6w_oai/sx_2_0.png', 'launcher under the ribbed housing (C-GR42), OpenAI'),
}


def main(out):
    blue = blue_of(*(Image.open(os.path.join(out, p)).convert('RGB') for p in CHOSEN))
    lay_over(out, BASE, {c: v for c, v in EDITS.items() if os.path.exists(os.path.join(out, v[0]))}, blue)


if __name__ == '__main__':
    main(sys.argv[1])
