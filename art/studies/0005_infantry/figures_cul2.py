"""Study 0005, Cults round 2: the Recruit, the base of every Cults infantry unit.

The user (2026-12-16): "We want baggy clothing, pants in particular kind of desert-vibes. Rugged looking sometimes
ripped clothes", then "Let's go with just recruit for now probably, since that's the base model. Once we agree on
that we'll go over what changes to apply for the others".

The design: the Recruit is the Cults' worker (it gathers, builds and repairs, with a melee attack for self-defence),
and every other Cults infantry unit is trained from one (factions/cults/units/recruit.md). It "starts off as a
frail-looking cult member" and grows more ferocious and vigorous with augmentation: four looks, one per augmentation
combination (factions/cults/augmentation.md > Augmented looks). This round is the unaugmented look.

One body in two variants of what it wears on top, which also decides where the player colour sits:
- recruit: a head wrap and a scarf round the neck;
- recruit_hood: a hooded shawl over the head and shoulders.
Both: a thin, slightly stooped adult in a ragged, hip-length sleeveless tunic belted with rope, over a loose shirt
with rolled sleeves; baggy trousers (the tunic stops at the hips so they show), ripped at the left knee and patched
on the right shin, bunched above cloth wraps at the ankles; sandals. A short shovel over the right shoulder (to dig
crystals, build, and fight with when it must; not a pickaxe, the Syndicate Agent's tool), a cloth sack for crystals
at the left hip on a strap across the chest, and a crystal shard on a cord, the cult's token, in the client's
placeholder crystal colour (the crystals' own look isn't chosen yet).

Built at 35 su (head top), as the GDO's light infantry. Front = +X, left = +Y, space units.
"""
import math

from figures import P, S, seg, chain
from figures_r2 import ANKLES, HIPS, KNEES, SHOULDER_Y, SHOULDER_Z, SU, TOE_OUT, R, joint, limb
from stage import mat, team_mat, tbox, box, ball

BASE_H = 35
CRYSTAL = '#5ce6fa'  # the client's placeholder crystal colour (srgb 0.36, 0.90, 0.98)


def mats():
    return {
        'linen': mat('linen', '#c9b995', rough=0.95),        # the tunic, sun-bleached
        'shirt': mat('shirt', '#9d8e74', rough=0.95),        # the shirt under it, greyer
        'trousers': mat('trousers', '#4f4537', rough=0.95),  # dusty dark brown
        'patch': mat('patch', '#8a5233', rough=0.95),        # rust-red mending
        'wrap': mat('wrap', '#8b7b5f', rough=0.95),          # ankle wraps
        'rope': mat('rope', '#7d6646', rough=0.9),
        'sack': mat('sack', '#9a8558', rough=0.95),
        'leather': mat('leather', '#3f3024', rough=0.8),
        'skin': mat('skin', '#a8785a', rough=0.7),
        'wood': mat('wood', '#6a4a2e', rough=0.75),
        'rust': mat('rust', '#6c5444', rough=0.6, metal=0.4),
        'crystal': mat('crystal', CRYSTAL, rough=0.2, emit=CRYSTAL, emit_strength=4.0),
        'tc': team_mat(rough=0.9),
    }


def legs(root, M):
    """Baggy trousers, wide from hip to shin and bunched above cloth wraps at the ankle; sandals."""
    for side in 'lr':
        hip, knee, ankle = HIPS[side], KNEES[side], ANKLES[side]
        top = (ankle[0], ankle[1], ankle[2] + 2.6)
        limb(f'thigh_{side}', hip, knee, 4.0, 3.5, M['trousers'], root)
        joint(f'knee_{side}', knee, 1.75, M['trousers'], root)
        limb(f'shin_{side}', knee, top, 3.5, 3.2, M['trousers'], root)
        ball(f'bunch_{side}', S(1.65, 1.65, 0.9), P(*top), M['trousers'], root, segs=12, rings=6)
        limb(f'wrap_{side}', top, (ankle[0], ankle[1], 0.7), 1.7, 1.5, M['wrap'], root)
        rot = (0, 0, R(TOE_OUT[side]))
        box(f'sole_{side}', S(4.6, 1.9, 0.45), P(ankle[0] + 1.2, ankle[1], 0), M['leather'], root, rot=rot)
        box(f'foot_{side}', S(3.6, 1.45, 1.0), P(ankle[0] + 1.0, ankle[1], 0.45), M['wrap'], root,
            bevel=0.3 * SU, rot=rot)
    kx, ky, kz = KNEES['l']
    ball('rip', S(0.75, 0.95, 0.95), P(kx + 1.45, ky, kz + 0.2), M['skin'], root, segs=10, rings=6)
    box('mend', S(0.4, 1.9, 2.3), P(0.75, -2.25, 5.0), M['patch'], root, rot=(0, R(-8), R(-10)))


def arm(root, M, side, sh, elbow, hand, k):
    """A loose shirt sleeve rolled to the elbow, a thin bare forearm and hand."""
    limb(f'sleeve_{side}', sh, elbow, 2.6 * k, 2.3 * k, M['shirt'], root)
    joint(f'cuff_{side}', elbow, 1.3 * k, M['shirt'], root)
    d = [h - e for h, e in zip(hand, elbow)]
    n = math.sqrt(sum(c * c for c in d)) or 1
    wrist = tuple(h - c / n * 0.6 for h, c in zip(hand, d))
    limb(f'fore_{side}', elbow, wrist, 1.45 * k, 1.1 * k, M['skin'], root)
    ball(f'hand_{side}', S(0.85, 0.7, 0.9), P(*hand), M['skin'], root, segs=10, rings=6)


def shovel(root, M, grip, u, shaft=14.0, blade=5.5):
    """A short shovel: a D grip at the hand, the shaft along u, a rusty blade at the far end."""
    n = math.sqrt(sum(c * c for c in u))
    u = tuple(c / n for c in u)
    end = tuple(g + shaft * c for g, c in zip(grip, u))
    tip = tuple(e + blade * c for e, c in zip(end, u))
    seg('shaft', grip, end, 0.7, 0.7, M['wood'], root)
    gx, gy, gz = grip
    seg('d_grip', (gx + 0.1, gy - 0.9, gz - 0.2), (gx + 0.1, gy + 0.9, gz - 0.2), 0.55, 0.55, M['wood'], root)
    seg('blade', end, tip, 3.6, 0.35, M['rust'], root, taper=0.75)


def recruit(root, top='wrap'):
    k, st = 0.88, 0.7  # thinness; stoop (moves the chest, shoulders, neck and head forward and down)
    M = mats()
    legs(root, M)
    sx, sy, sz = 0.1 + 0.9 * st, SHOULDER_Y * k, SHOULDER_Z - 0.4 * st
    hx, hz = 0.4 + 1.6 * st, 32.4 - 0.6 * st
    # The shirt's chest and shoulders show above the tunic, which stops at the hips so the trousers show.
    tbox('chest', S(4.0 * k, 6.9 * k, 3.6), P(0.2 + 0.7 * st, 0, 24.6 - 0.2 * st), M['shirt'], root,
         tx=0.92, ty=0.86, bevel=0.4 * SU, rot=(0, R(10 * st), 0))
    for s in (1, -1):
        ball(f'delt{s}', S(1.35 * k, 1.3 * k, 1.4 * k), P(sx, s * sy, sz), M['shirt'], root, segs=10, rings=6)
    tbox('tunic', S(5.2, 7.4, 12.0), P(0.15, 0, 14.0), M['linen'], root, tx=0.78, ty=0.88, dx=0.4 * st * SU,
         bevel=0.3 * SU)
    for i, (x, y) in enumerate([(2.75, -2.4), (2.75, 0.6), (2.75, 2.8), (1.2, 3.75), (-1.0, -3.75), (-2.45, 1.5)]):
        ox = 0.25 if x > 2 else (-0.25 if x < -2 else 0)
        oy = 0.25 if y > 3.5 else (-0.25 if y < -3.5 else 0)
        seg(f'fray{i}', (x, y, 14.15), (x + ox, y + oy, 12.1 - 0.3 * (i % 2)), 0.9, 0.3, M['linen'], root,
            taper=0.6)
    box('belt', S(4.95, 7.2, 0.6), P(0.25, 0, 18.0), M['rope'], root)
    seg('belt_end', (2.6, 1.4, 18.0), (2.85, 1.8, 15.4), 0.5, 0.4, M['rope'], root)
    seg('neck', (0.5 + 0.9 * st, 0, 28.0 - 0.3 * st), (0.7 + 1.5 * st, 0, 30.6 - 0.5 * st), 1.8 * k, 1.8 * k,
        M['skin'], root)
    ball('head', S(2.15, 1.75, 2.5), P(hx, 0, hz), M['skin'], root)
    # Gear: a strap from the right shoulder across the chest to the sack at the left hip; the crystal token.
    chain('strap', [(0.3, -3.0, 28.9), (2.9, -1.0, 26.0), (2.85, 1.6, 21.5), (1.4, 4.4, 16.6)], 0.8, 0.3,
          M['leather'], root)
    ball('sack', S(1.7, 1.5, 2.1), P(0.3, 4.85, 13.4), M['sack'], root, segs=12, rings=6)
    ball('sack_neck', S(0.7, 0.7, 0.6), P(0.6, 4.75, 15.6), M['sack'], root, segs=10, rings=5)
    token = (2.95, 0.35, 24.4) if top == 'wrap' else (2.75, 0.4, 22.0)
    box('token', S(0.55, 0.45, 0.95), P(*token), M['crystal'], root, rot=(0, 0, R(30)))
    # Arms: the right hand on the shovel's grip in front, the shaft over the right shoulder, the blade behind;
    # the left arm hangs, the hand at the sack.
    arm(root, M, 'r', (sx, -sy, sz), (1.0, -5.4, 21.7), (6.0, -3.6, 22.9), k)
    shovel(root, M, (6.4, -3.55, 22.4), (-0.64, -0.05, 0.766))
    arm(root, M, 'l', (sx, sy, sz), (0.5, 4.9, 21.6), (1.3, 4.75, 16.5), k)
    if top == 'wrap':
        # Player colour: a head wrap with its loose end down the back, a scarf round the neck with one end down
        # the chest.
        ball('head_wrap', S(2.35, 2.0, 1.9), P(hx - 0.7, 0, hz + 0.9), M['tc'], root, segs=14, rings=7)
        seg('wrap_tail', (hx - 2.2, 0.4, hz + 0.4), (hx - 3.4, 1.0, hz - 4.2), 1.5, 0.5, M['tc'], root, taper=0.7)
        seg('scarf', (0.3 + 0.9 * st, 0, 27.6), (0.6 + 1.2 * st, 0, 29.0), 4.0, 3.6, M['tc'], root, taper=0.85)
        seg('scarf_end', (2.9, 1.0, 28.0), (3.35, 1.5, 23.6), 1.5, 0.4, M['tc'], root, taper=0.8)
    else:
        # Player colour: a hood shading the face, and a shawl over the shoulders and upper arms to mid-chest.
        ball('hood', S(2.5, 2.2, 2.7), P(hx - 0.75, 0, hz + 0.25), M['tc'], root, segs=16, rings=8)
        tbox('shawl', S(5.6, 9.6, 5.8), P(0.35 + 0.5 * st, 0, 23.4), M['tc'], root, tx=0.55, ty=0.42,
             bevel=0.4 * SU, rot=(0, R(8 * st), 0))


# key, title, faction, build, height (su)
UNITS = [
    ('recruit', 'Recruit, head wrap', 'Cults', lambda r: recruit(r, 'wrap'), 35),
    ('recruit_hood', 'Recruit, hood and shawl', 'Cults', lambda r: recruit(r, 'hood'), 35),
]
