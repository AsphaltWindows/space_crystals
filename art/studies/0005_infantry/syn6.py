"""Study 0005, Syndicate round 6, from the infantry review (2026-12-16).

The user: "I feel like they all look a little lame because of the stilts so maybe they could be in a more athletic
stance, taking advantage of the exoskeleton, so more forward shin angle and knees slightly bent so that the body still
remain upright but the legs look shorter and more ready for action"; "I also agree that grenadier and agent look very
similar"; "Let's extend the length of the barrell for the grenadier and the size of the pick axe for the agent".

Edits (prompts_syn6/), each by Nano Banana 2 (N) and OpenAI's gpt-image-2.6-sunburst (O), in order:
  ag, gu, gr 1-2 (AG1-2, GU1-2, GR1-2): the stance, slightly and clearly bent, on the chosen S5-N-AG2, S5-N-GU4,
    S5-P-GR9. "In all of those images with the agent getting into a more athletic stance it looks like his neck is a
    bit crooked uncannily so"; "Openai definitely overdid it".
  mk 1-3 (GR3-5, on S5-P-GR9): the Grenadier's launcher in light steel, its drum lit amber, a brass bandolier.
  pa 1-2 (AG3-4, on O-AG1): the pickaxe half as large again, twice as large.
  br 1-2 (GR6-7, on O-GR1): the barrel twice as long, and also in light steel. "The steel look is really bad and the
    length extension kind of overdid it".
  ah 3-4 (AG5-6), gu 3-4 (GU3-4), gr 3-4 (GR8-9): milder, about 15 and 25 degrees, the Agent's head set straight.
    "OpenAi15 and openai25 seem good for neck posture not sure which one is better" (O-AG5, O-AG6); but "in a lot of
    these the leg-extension aspect is completely removed which isn't good, since it's supposed to let them run
    faster", "everything except NB2 25 deg grenadier [N-GR9] totally just removed the leg extension aspect". My
    prompts had asked for "the feet flat", and the models stood the boots on the ground.
  pa 1 (AG7-8, on O-AG5, O-AG6) and br 3 (GR10-11, on O-GR8, O-GR9): the pickaxe half as large again, the barrel half
    as long again in its own dark steel (on stances that lost the extension: for the sizes only).
  hd 1 (O-AG9, on S5-N-AG2): the Agent's head set straight, nothing else.
  xa, xu, xr 1-2 (AG10-11, GU5-6, GR12-13): the stances at 15 and 25 degrees with the extension described and kept
    (each boot on a footplate held above the ground by a post and a leaf spring); the Agent's head straight. OpenAI's
    from the chosen paintings; Nano Banana 2's Agent from O-AG9, its others from the chosen.
  pb 1 (AG12-13, on O-AG10, O-AG11) and bb 1 (GR14-15, on O-GR12, O-GR13): the pickaxe half as large again, the barrel
    half as long again, on the stances that keep the extension (OpenAI refused O-GR15: "moderation_blocked").
    "Ok all of these knee bends look terrible and uncomfortable for some reason..."; "Proportions also seem off the
    back leg somehow seems longer than the front"; "Actually NB2 15 may be passable" (N-AG10, N-GU5, N-GR12, which
    hardly bend); "It's ok. We can expect it to look uncomfortable in the sense of pressure on the knee because the
    exoskeleton is supposed to help support that. It's just weird that the moment the knees are bent the back leg
    looks longer than the front". My reading: the models drew the bent legs with both feet level, as in a side view,
    where at this camera the back foot stands higher in the picture.
  ln, sp, bl 1 (GR16-18, on S5-P-GR9): the lower leg rigid with the boot (no fold at the ankle), soft knees; one foot a
    step ahead; straight legs on running blades. "1 rigid nb2 looks good for the front leg but the back looks like
    it's still flat/straight" (N-GR16).
  bk 1-2 (GR19-20, on N-GR16): the back leg bent like the front, its pad kept higher in the picture. Meanwhile: "I
    think maybe the hips are not supposed to be flexed but knees are supposed to be slightly flexed with it being as
    if they're on their toes"; "It actually makes sense. The hips should probably be extended, it doesn't look like
    theres a mechanism helping with hip extension, so they should be locked". O-GR19 does that.
  ta 1-2 (AG14-15, on O-AG9) and tu 1-2 (GU7-8, on S5-N-GU4): that pose, hips locked, knees slightly bent, on the toes;
    1 with O-GR19 as the pose reference, 2 in words only. Nano Banana 2 took the Grenadier's launcher from the
    reference (N-AG14) or hardly moved the legs; OpenAI's bent them, but put the back leg's pad 21 to 36 px lower in
    the picture than the front's (where O-GR19's is 56 px higher): the back leg looks longer.
  la 1-2 (AG16-17, on O-AG9) and lu 1-2 (GU9-10, on S5-N-GU4): two samples each of ln 1 by Nano Banana 2 (the front
    leg), then bk 1 by OpenAI on each (AG18-19, GU11-12): O-GR19's two steps. "Make everyone's legs look like
    O-GU12"; "Actually even better N-GU7 they have longer (I think) stilts but still looks right"; "N-AG12 pickaxe".
    So N-GU7's legs are copied into N-AG12 and S5-P-GR9 (legs_syn6.py: C-AG20, C-GR21; the Guard itself lifted onto
    its ground line, C-GU13), and the Grenadier's barrel made half as long again (barrel_syn6.py: C-GR23, OpenAI's;
    Nano Banana 2's became a rotary cluster of barrels, C-GR22). C marks a composite.
OpenAI brightens the blue a little with each pass (the Grenadier's from 118 to 144 of 255), so this script brings every
edit's player colour back to the Syndicate's own (the three chosen paintings' pooled blue), shading kept, into syn6c/
under its code, with CODES.txt.

python3 syn6.py OUT_DIR
"""
import os
import sys

import numpy as np
from PIL import Image

from gdo_colour import blue_of, match_blue

CHOSEN = {'ag': 'syn5e/S5-N-AG2.png', 'gu': 'syn5e/S5-N-GU4.png', 'gr': 'syn5e/S5-P-GR9.png'}
NB2, OAI = 'Nano Banana 2', 'OpenAI'
EDITS = {}  # code: (path in OUT_DIR, what it is)


def both(unit, num, nb2, oai, what):
    """An edit by both models: N from nb2, O from oai (either may be None)."""
    for maker, path, name in (('N', nb2, NB2), ('O', oai, OAI)):
        if path:
            EDITS[f'S6-{maker}-{unit}{num}'] = (path, f'{what}, {name}')


both('AG', 1, 'syn6/ag_1_0.jpg', 'syn6_oai/ag_1_0.png', 'Agent, stance slightly bent')
both('AG', 2, 'syn6/ag_2_0.jpg', 'syn6_oai/ag_2_0.png', 'Agent, stance clearly bent')
both('GU', 1, 'syn6/gu_1_0.jpg', 'syn6_oai/gu_1_0.png', 'Guard, stance slightly bent')
both('GU', 2, 'syn6/gu_2_0.jpg', 'syn6_oai/gu_2_0.png', 'Guard, stance clearly bent')
both('GR', 1, 'syn6/gr_1_0.jpg', 'syn6_oai/gr_1_0.png', 'Grenadier, stance slightly bent')
both('GR', 2, 'syn6/gr_2_0.jpg', 'syn6_oai/gr_2_0.png', 'Grenadier, stance clearly bent')
both('GR', 3, 'syn6/mk_1_0.jpg', 'syn6_oai/mk_1_0.png', 'Grenadier, launcher in light steel')
both('GR', 4, 'syn6/mk_2_0.jpg', 'syn6_oai/mk_2_0.png', 'Grenadier, drum lit amber')
both('GR', 5, 'syn6/mk_3_0.jpg', 'syn6_oai/mk_3_0.png', 'Grenadier, brass bandolier')
both('AG', 3, 'syn6/pa_1_0.jpg', 'syn6_oai/pa_1_0.png', 'Agent O-AG1, pickaxe x1.5')
both('AG', 4, 'syn6/pa_2_0.jpg', 'syn6_oai/pa_2_0.png', 'Agent O-AG1, pickaxe x2')
both('GR', 6, 'syn6/br_1_0.jpg', 'syn6_oai/br_1_0.png', 'Grenadier O-GR1, barrel x2')
both('GR', 7, 'syn6/br_2_0.jpg', 'syn6_oai/br_2_0.png', 'Grenadier O-GR1, barrel x2 in light steel')
both('AG', 5, 'syn6/ah_3_0.jpg', 'syn6_oai/ah_3_0.png', 'Agent, stance 15 degrees, head straight')
both('AG', 6, 'syn6/ah_4_0.jpg', 'syn6_oai/ah_4_0.png', 'Agent, stance 25 degrees, head straight')
both('GU', 3, 'syn6/gu_3_0.jpg', 'syn6_oai/gu_3_0.png', 'Guard, stance 15 degrees')
both('GU', 4, 'syn6/gu_4_0.jpg', 'syn6_oai/gu_4_0.png', 'Guard, stance 25 degrees')
both('GR', 8, 'syn6/gr_3_0.jpg', 'syn6_oai/gr_3_0.png', 'Grenadier, stance 15 degrees')
both('GR', 9, 'syn6/gr_4_0.jpg', 'syn6_oai/gr_4_0.png', 'Grenadier, stance 25 degrees')
both('AG', 7, 'syn6w3/pa_1_0.jpg', 'syn6w3_oai/pa_1_0.png', 'Agent O-AG5, pickaxe x1.5')
both('AG', 8, 'syn6w4/pa_1_0.jpg', 'syn6w4_oai/pa_1_0.png', 'Agent O-AG6, pickaxe x1.5')
both('GR', 10, 'syn6w3/br_3_0.jpg', 'syn6w3_oai/br_3_0.png', 'Grenadier O-GR8, barrel x1.5')
both('GR', 11, 'syn6w4/br_3_0.jpg', 'syn6w4_oai/br_3_0.png', 'Grenadier O-GR9, barrel x1.5')
both('AG', 9, None, 'syn6x_oai/hd_1_0.png', 'Agent, head straight only')
both('AG', 10, 'syn6x/xa_1_0.jpg', 'syn6x_oai/xa_1_0.png', 'Agent, stance 15 degrees, extension kept, head straight')
both('AG', 11, 'syn6x/xa_2_0.jpg', 'syn6x_oai/xa_2_0.png', 'Agent, stance 25 degrees, extension kept, head straight')
both('GU', 5, 'syn6x/xu_1_0.jpg', 'syn6x_oai/xu_1_0.png', 'Guard, stance 15 degrees, extension kept')
both('GU', 6, 'syn6x/xu_2_0.jpg', 'syn6x_oai/xu_2_0.png', 'Guard, stance 25 degrees, extension kept')
both('GR', 12, 'syn6x/xr_1_0.jpg', 'syn6x_oai/xr_1_0.png', 'Grenadier, stance 15 degrees, extension kept')
both('GR', 13, 'syn6x/xr_2_0.jpg', 'syn6x_oai/xr_2_0.png', 'Grenadier, stance 25 degrees, extension kept')
both('AG', 12, 'syn6y1/pb_1_0.jpg', 'syn6y1_oai/pb_1_0.png', 'Agent O-AG10, pickaxe x1.5')
both('AG', 13, 'syn6y2/pb_1_0.jpg', 'syn6y2_oai/pb_1_0.png', 'Agent O-AG11, pickaxe x1.5')
both('GR', 14, 'syn6y1/bb_1_0.jpg', 'syn6y1_oai/bb_1_0.png', 'Grenadier O-GR12, barrel x1.5')
both('GR', 15, 'syn6y2/bb_1_0.jpg', None, 'Grenadier O-GR13, barrel x1.5')
both('GR', 16, 'syn6z/ln_1_0.jpg', 'syn6z_oai/ln_1_0.png', 'Grenadier, lower legs rigid with the boots, soft knees')
both('GR', 17, 'syn6z/sp_1_0.jpg', 'syn6z_oai/sp_1_0.png', 'Grenadier, one foot a step ahead')
both('GR', 18, 'syn6z/bl_1_0.jpg', 'syn6z_oai/bl_1_0.png', 'Grenadier, straight legs on running blades')
both('GR', 19, 'syn6k/bk_1_0.jpg', 'syn6k_oai/bk_1_0.png', 'Grenadier N-GR16, the back leg bent like the front')
both('GR', 20, 'syn6k/bk_2_0.jpg', None, 'Grenadier N-GR16, the back leg bent like the front (other wording)')
both('AG', 14, 'syn6t/ta_1_0.jpg', 'syn6t_oai/ta_1_0.png', 'Agent O-AG9, legs posed like O-GR19 (its reference)')
both('AG', 15, 'syn6t/ta_2_0.jpg', 'syn6t_oai/ta_2_0.png', 'Agent O-AG9, hips locked, knees slightly bent, on the toes')
both('GU', 7, 'syn6t/tu_1_0.jpg', 'syn6t_oai/tu_1_0.png', 'Guard, legs posed like O-GR19 (its reference)')
both('GU', 8, 'syn6t/tu_2_0.jpg', 'syn6t_oai/tu_2_0.png', 'Guard, hips locked, knees slightly bent, on the toes')
both('AG', 16, 'syn6l/la_1_0.jpg', None, 'Agent O-AG9, lower legs rigid with the boots, soft knees')
both('AG', 17, 'syn6l/la_2_0.jpg', None, 'Agent O-AG9, lower legs rigid with the boots, soft knees (2nd sample)')
both('GU', 9, 'syn6l/lu_1_0.jpg', None, 'Guard, lower legs rigid with the boots, soft knees')
both('GU', 10, 'syn6l/lu_2_0.jpg', None, 'Guard, lower legs rigid with the boots, soft knees (2nd sample)')
both('AG', 18, None, 'syn6l_la_1/bk_1_0.png', 'Agent N-AG16, the back leg bent like the front')
both('AG', 19, None, 'syn6l_la_2/bk_1_0.png', 'Agent N-AG17, the back leg bent like the front')
both('GU', 11, None, 'syn6l_lu_1/bk_1_0.png', 'Guard N-GU9, the back leg bent like the front')
both('GU', 12, None, 'syn6l_lu_2/bk_1_0.png', 'Guard N-GU10, the back leg bent like the front')


def load(out, p):
    im = Image.open(os.path.join(out, p)).convert('RGB')
    return im if im.size == (1024, 1024) else im.resize((1024, 1024), Image.LANCZOS)


def main(out):
    target = blue_of(*(load(out, p) for p in CHOSEN.values()))
    print('the Syndicate blue: hue %.0f, saturation %.0f, brightness %.0f' % tuple(target))
    os.makedirs(os.path.join(out, 'syn6c'), exist_ok=True)
    with open(os.path.join(out, 'syn6c', 'CODES.txt'), 'w') as codes:
        for code, (p, what) in EDITS.items():
            dst = os.path.join(out, 'syn6c', code + '.png')
            if not os.path.exists(os.path.join(out, p)):
                print('missing', code, p)
                continue
            if not os.path.exists(dst) or os.path.getmtime(dst) < os.path.getmtime(os.path.join(out, p)):
                res = match_blue(load(out, p), target)
                Image.fromarray(np.clip(res, 0, 255).round().astype(np.uint8)).save(dst)
            codes.write(f'{code}\t{p}\t{what}\n')


if __name__ == '__main__':
    main(sys.argv[1])
