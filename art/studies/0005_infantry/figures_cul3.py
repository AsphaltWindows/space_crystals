"""Study 0005, Cults round 3: how the Recruit changes with augmentation.

The user (2026-12-16): "Let's go over how the recruit changes with augmentations first. And then we can arm then with
weapons. The training into militant/gunner should primarily be a question of arming".

The design (factions/cults/augmentation.md): at the Altar, Cults infantry "consume Space Crystals and fuse them into
their flesh, permanently altering their physical capabilities". Enhanced Constitution: more MaxHP (and melee damage),
less speed; Improved Metabolism: more speed (and attack speed), less MaxHP; both: the sum. One look per combination
(unaugmented, Constitution, Metabolism, both), whatever the research level; a Recruit "starts as a frail-looking cult
member and becomes more ferocious and vigorous as its augmentations advance". Trained units keep their Recruit's
augmentations, so these looks carry over to the Militant, Gunner and Disciple.

My proposal, on the picked Recruit (C2-N-RE2: head wrap and scarf, sash and patch in player colour, no tool, the hands
wrapped):
- recruit_con (Constitution: tough and slow): heavy and powerful, upright on wide-set feet; crystal grown out through
  the skin as jagged plates on the shoulders, forearms and upper back; the shirt's sleeves torn off.
- recruit_met (Metabolism: fast, frailer): thinner still and wiry, in a low, animal-like, athletic crouch (the user,
  2026-12-16: "Metabolic augmentation should change the recruit into a slightly lower more animalistic/athletic
  stance"), the torso pitched forward, open hands ready in front; crystal in the blood: glowing veins on the forearms,
  neck and face, glowing eyes.
- recruit_both: powerful and wiry, crouched in a fighting stance with the fists up; shards and veins.
The crystal is the client's placeholder cyan (the crystals' own look isn't chosen yet).

Built at 35 su (head top when upright), as round 2. Front = +X, left = +Y, space units.
"""
import math

from figures import P, S, seg
from figures_cul2 import mats
from figures_r2 import SHOULDER_Y, SHOULDER_Z, SU, TOE_OUT, R, joint, limb
from stage import tbox, box, ball

BASE_H = 35

# k: body width; arm: arm and neck thickness; lean: shoulders forward (su); drop: shoulders lowered (su);
# joints: hips, knees, ankles (l, r); arms: (elbow, hand) per side; bare: the sleeves torn off.
LOOKS = {
    'con': dict(k=1.28, arm=1.45, lean=0.0, drop=0.0, bare=True, shards=True, veins=False,
                hips=((0.2, 2.3, 18.0), (0.0, -2.3, 18.0)), knees=((1.2, 3.3, 10.0), (-0.4, -3.3, 9.9)),
                ankles=((1.6, 3.9, 1.5), (-1.0, -3.9, 1.5)),
                arms={'r': ((0.2, -6.5, 21.8), (1.2, -6.4, 16.6)), 'l': ((0.4, 6.5, 21.8), (1.4, 6.4, 16.6))}),
    'met': dict(k=0.82, arm=0.85, lean=3.2, drop=3.0, bare=False, shards=False, veins=True,
                hips=((-0.4, 1.7, 15.0), (-0.8, -1.7, 15.0)), knees=((3.4, 2.3, 8.6), (2.0, -2.3, 8.0)),
                ankles=((2.0, 2.6, 1.5), (-2.8, -2.6, 1.5)),
                arms={'r': ((3.6, -4.8, 19.4), (7.6, -4.0, 16.4)), 'l': ((4.2, 4.6, 19.8), (8.2, 3.4, 17.6))}),
    'both': dict(k=1.2, arm=1.4, lean=1.8, drop=1.2, bare=True, shards=True, veins=True,
                 hips=((0.0, 2.2, 17.0), (-0.3, -2.2, 17.0)), knees=((2.7, 3.2, 9.5), (0.6, -3.1, 9.4)),
                 ankles=((2.4, 3.7, 1.5), (-2.2, -3.6, 1.5)),
                 arms={'r': ((2.2, -6.2, 21.2), (5.8, -4.4, 24.2)), 'l': ((3.0, 6.0, 21.8), (6.8, 3.6, 25.0))}),
}


def shard(name, base, d, length, thick, M, root):
    """A jagged crystal shard grown out of the body: from base along d, tapering to a point."""
    n = math.sqrt(sum(c * c for c in d))
    tip = tuple(b + length * c / n for b, c in zip(base, d))
    seg(name, base, tip, thick, thick * 0.8, M['crystal'], root, taper=0.12)


def vein(name, a, b, M, root):
    seg(name, a, b, 0.28, 0.28, M['crystal'], root)


def recruit(root, look):
    L = LOOKS[look]
    M = mats()
    k, ak, lean, drop = L['k'], L['arm'], L['lean'], L['drop']
    kk = max(1.0, k * 0.95)  # the tunic stretches over a bigger body
    # Legs: baggy trousers bunched above cloth wraps, sandals; the rip at the left knee, the blue patch on the right shin.
    for i, side in enumerate('lr'):
        hip, knee, ankle = L['hips'][i], L['knees'][i], L['ankles'][i]
        top = (ankle[0], ankle[1], ankle[2] + 2.6)
        limb(f'thigh_{side}', hip, knee, 4.0 * kk, 3.5 * kk, M['trousers'], root)
        joint(f'knee_{side}', knee, 1.75 * kk, M['trousers'], root)
        limb(f'shin_{side}', knee, top, 3.5 * kk, 3.2 * kk, M['trousers'], root)
        ball(f'bunch_{side}', S(1.65 * kk, 1.65 * kk, 0.9), P(*top), M['trousers'], root, segs=12, rings=6)
        limb(f'wrap_{side}', top, (ankle[0], ankle[1], 0.7), 1.7 * kk, 1.5 * kk, M['wrap'], root)
        rot = (0, 0, R(TOE_OUT[side]))
        box(f'sole_{side}', S(4.6, 1.9, 0.45), P(ankle[0] + 1.2, ankle[1], 0), M['leather'], root, rot=rot)
        box(f'foot_{side}', S(3.6, 1.45, 1.0), P(ankle[0] + 1.0, ankle[1], 0.45), M['wrap'], root,
            bevel=0.3 * SU, rot=rot)
        if side == 'l':
            ball('rip', S(0.75, 0.95, 0.95), P(knee[0] + 1.45 * kk, knee[1], knee[2] + 0.2), M['skin'], root,
                 segs=10, rings=6)
        else:
            mid = tuple(a + 0.45 * (b - a) for a, b in zip(knee, top))
            box('patch', S(0.4, 1.9, 2.3), P(mid[0] + 1.6 * kk, mid[1] - 0.2, mid[2] - 1.1), M['tc'], root,
                rot=(0, R(-8), R(-10)))
    # Torso: the shirt's chest and shoulders above the hip-length tunic; leaning forward by `lean`.
    tilt = (0, R(lean * 6), 0)
    sx, sy, sz = 0.1 + lean, SHOULDER_Y * k, SHOULDER_Z - drop
    hx, hz = 0.4 + lean * 1.35, 32.4 - drop * 1.2
    hip_z = 14.0 - drop * 0.6
    tbox('chest', S(4.0 * k, 6.9 * k, 3.6), P(0.2 + lean * 0.8, 0, 24.6 - drop), M['shirt'], root,
         tx=0.92, ty=0.86, bevel=0.4 * SU, rot=tilt)
    tbox('tunic', S(5.2 * kk, 7.4 * kk, 12.0 - drop * 0.4), P(0.15, 0, hip_z), M['linen'], root, tx=0.78 * k / kk,
         ty=0.88 * k / kk, dx=(0.3 + lean * 0.8) * SU, bevel=0.3 * SU)
    # The sash in player colour, knotted at the front, two ends hanging.
    sash_z = hip_z + 3.8
    box('sash', S(5.0 * kk, 7.3 * kk, 1.5), P(0.2 + lean * 0.25, 0, sash_z), M['tc'], root, bevel=0.2 * SU)
    fx = 0.2 + lean * 0.25 + 2.5 * kk
    ball('sash_knot', S(0.7, 0.8, 0.7), P(fx + 0.1, 0.4, sash_z + 0.7), M['tc'], root, segs=10, rings=5)
    seg('sash_end1', (fx + 0.1, 0.2, sash_z + 0.4), (fx + 0.5, 0.0, sash_z - 4.6), 1.2, 0.3, M['tc'], root, taper=0.8)
    seg('sash_end2', (fx + 0.1, 0.7, sash_z + 0.4), (fx + 0.4, 1.1, sash_z - 3.6), 1.1, 0.3, M['tc'], root, taper=0.8)
    for s in (1, -1):
        ball(f'delt{s}', S(1.35 * k * ak / 1.1, 1.3 * k * ak / 1.1, 1.4 * k * ak / 1.1), P(sx, s * sy, sz),
             M['skin'] if L['bare'] else M['shirt'], root, segs=10, rings=6)
    seg('neck', (0.5 + lean * 0.9, 0, 28.0 - drop), (0.7 + lean * 1.35, 0, 30.6 - drop * 1.1), 1.8 * ak,
        1.8 * ak, M['skin'], root)
    ball('head', S(2.15, 1.75, 2.5), P(hx, 0, hz), M['skin'], root)
    box('token', S(0.55, 0.45, 0.95), P(0.2 + lean * 0.8 + 2.3 * k, 0.35, 24.0 - drop), M['crystal'], root,
        rot=(0, 0, R(30)))
    if L.get('hood'):
        # The Disciple (figures_cul6): a hood shading the face and a shawl over the shoulders and upper arms, in
        # player colour, as round 2's recruit_hood, in place of the head wrap and the scarf. 'long' (figures_cul7,
        # after the concept the user chose, C6-N-DS2, with C2-P-RH1's hood): the hood rising to a soft peak, the
        # shawl longer.
        lng = L['hood'] == 'long'
        ball('hood', S(2.5, 2.2, 2.7), P(hx - 0.75, 0, hz + 0.25), M['tc'], root, segs=16, rings=8)
        if lng:
            seg('hood_peak', (hx - 1.0, 0, hz + 2.0), (hx - 1.7, 0, hz + 3.5), 2.0, 1.8, M['tc'], root, taper=0.25)
        sh = 7.0 if lng else 5.8
        tbox('shawl', S(5.6 * kk, 9.6 * k / 0.88, sh), P(0.35 + lean * 0.7, 0, 23.4 - drop - (sh - 5.8) / 2), M['tc'],
             root, tx=0.55, ty=0.42, bevel=0.4 * SU, rot=(0, R(5 + lean * 2), 0))
    else:
        # Player colour on the head: the wrap with its loose end down the back, the scarf round the neck.
        ball('head_wrap', S(2.35, 2.0, 1.9), P(hx - 0.7, 0, hz + 0.9), M['tc'], root, segs=14, rings=7)
        if L.get('tail', True):  # the base look picked later (C2-N-RE5) has none: figures_cul4
            seg('wrap_tail', (hx - 2.2, 0.4, hz + 0.4), (hx - 3.4, 1.0, hz - 4.2), 1.5, 0.5, M['tc'], root,
                taper=0.7)
        seg('scarf', (0.3 + lean * 0.9, 0, 27.6 - drop), (0.6 + lean * 1.2, 0, 29.0 - drop), 4.0 * max(1, ak * 0.9),
            3.6 * max(1, ak * 0.9), M['tc'], root, taper=0.85)
    # Arms: bare and thick where the sleeves are torn off, else rolled sleeves; hands wrapped in cloth.
    for side in 'rl':
        s = -1 if side == 'r' else 1
        sh = (sx, s * sy, sz)
        elbow, hand = L['arms'][side]
        if L['bare']:
            stub = tuple(a + 0.3 * (b - a) for a, b in zip(sh, elbow))
            limb(f'stub_{side}', sh, stub, 2.9 * ak, 2.8 * ak, M['shirt'], root)
            limb(f'upper_{side}', sh, elbow, 2.4 * ak, 2.1 * ak, M['skin'], root)
            joint(f'elbow_{side}', elbow, 1.05 * ak, M['skin'], root)
        else:
            limb(f'sleeve_{side}', sh, elbow, 2.6 * k, 2.3 * k, M['shirt'], root)
            joint(f'cuff_{side}', elbow, 1.3 * k, M['shirt'], root)
        d = [h - e for h, e in zip(hand, elbow)]
        n = math.sqrt(sum(c * c for c in d)) or 1
        wrist = tuple(h - c / n * 0.6 for h, c in zip(hand, d))
        limb(f'fore_{side}', elbow, wrist, 1.45 * ak, 1.1 * ak, M['skin'], root)
        hs = 1.0 if look == 'met' else 1.25
        ball(f'hand_{side}', S(0.85 * hs, 0.7 * hs, 0.9 * hs), P(*hand), M['wrap'], root, segs=10, rings=6)
        mid = tuple(a + 0.5 * (b - a) for a, b in zip(elbow, wrist))
        if L['shards']:
            shard(f'arm_shard_{side}', mid, (0.1, s * 1.0, 0.5), 2.2, 1.0, M, root)
            shard(f'arm_shard2_{side}', tuple(a + 0.2 * (b - a) for a, b in zip(elbow, wrist)),
                  (-0.3, s * 1.0, 0.8), 1.6, 0.8, M, root)
        if L['veins']:
            out = (0, s * 0.62 * ak, 0.35 * ak)
            vein(f'vein_{side}', tuple(e + o for e, o in zip(elbow, out)), tuple(w + o for w, o in zip(wrist, out)),
                 M, root)
    if L['shards']:
        for s in (1, -1):
            shard(f'sh_shard_a{s}', (sx - 0.2, s * (sy + 0.5), sz + 0.6), (-0.2, s * 0.55, 1.0), 3.2, 1.25, M, root)
            shard(f'sh_shard_b{s}', (sx - 1.1, s * (sy - 0.3), sz + 0.4), (-0.6, s * 0.35, 1.0), 2.5, 1.05, M, root)
        for i, z in enumerate((26.6, 24.6, 22.6)):
            bx = -2.2 * k + lean * (z - 18) / 10
            shard(f'back_shard{i}', (bx, 0.3 * (-1) ** i, z - drop), (-1.0, 0.2 * (-1) ** i, 0.55), 2.6 - 0.3 * i,
                  1.15, M, root)
    if L['veins']:
        for s in (1, -1):
            vein(f'neck_vein{s}', (0.9 + lean * 0.9, s * 0.75 * ak, 28.0 - drop),
                 (1.3 + lean * 1.35, s * 0.8, 30.2 - drop * 1.1), M, root)
            vein(f'face_vein{s}', (hx + 1.55, s * 1.0, hz - 1.1), (hx + 1.75, s * 0.75, hz + 0.3), M, root)
            ball(f'eye{s}', S(0.3, 0.32, 0.22), P(hx + 1.95, s * 0.62, hz + 0.25), M['crystal'], root, segs=8,
                 rings=4)


# key, title, faction, build, height (su)
UNITS = [
    ('recruit_con', 'Recruit, Enhanced Constitution', 'Cults', lambda r: recruit(r, 'con'), 35),
    ('recruit_met', 'Recruit, Improved Metabolism', 'Cults', lambda r: recruit(r, 'met'), 35),
    ('recruit_both', 'Recruit, both augmentations', 'Cults', lambda r: recruit(r, 'both'), 35),
]
