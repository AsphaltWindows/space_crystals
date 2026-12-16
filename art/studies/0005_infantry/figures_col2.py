"""Study 0005, Colonists round 2: the Legionnaire, the base of the Colonists' look.

The user (2026-12-16), on round 1's Legionnaire (figures.py): "I think you made them a little too pale and smooth in
the original art". The design (factions/colonists/overview.md > Look (species); units/legionnaire_sabre.md): aliens
with a tail; pale, bluish, mostly smooth skin (now less pale and less smooth: the user); a little taller than humans by
their natural size, the armour adding little; a mouth, eyes that can glow a bit; a functional tail matching or a little
exceeding arm's reach; crystal and psionics clean and controlled, some glowing veins; sleek, form-fitting combat suits,
futuristic, no branding. The Legionnaire: a two-handed curved energy sabre; a bulky, thick gun holstered in Sabre form.

This round gives it the realistic proportions of the other factions' round 2 (figures_r2): slim and long-limbed, 10%
taller than the humans' 35 su (38.5 su to the head top). The skull sweeps back; the tail leaves the lower back, curves
back and out to its right and nearly reaches the ground. Player colour: the shoulder pads and a chest panel, as round 1.
The skin is the prompts' business (prompts_col2/: three treatments on the same block-out).

Built at 35 su (BASE_H) and scaled to 38.5 su. Front = +X, left = +Y, space units.
"""
from figures import P, S, seg, chain
from figures_r2 import SU, R, limb, joint
from stage import mat, team_mat, tbox, box, cyl, ball

BASE_H = 35
K = 0.92  # slim

HIPS = {'l': (0.3, 1.8, 18.2), 'r': (-0.1, -1.8, 18.2)}
KNEES = {'l': (2.6, 2.5, 10.3), 'r': (-1.0, -2.6, 10.1)}
ANKLES = {'l': (3.0, 2.9, 1.5), 'r': (-2.8, -3.1, 1.5)}
TOE_OUT = {'l': 10, 'r': -18}
SHOULDER = (0.2, 3.7, 27.8)


def mats():
    return {
        'skin': mat('skin', '#7d90aa', rough=0.6),        # bluish, mid-toned (the painting decides)
        'suit': mat('suit', '#d9d6e0', rough=0.35, metal=0.2),  # pearl-white armour plates
        'under': mat('under', '#3a3150', rough=0.6),      # dark violet bodysuit
        'gun': mat('gun', '#4a4560', rough=0.45, metal=0.4),
        'blade': mat('blade', '#efe7ff', rough=0.2, emit='#d9c8ff', emit_strength=4),
        'eyes': mat('eyes', '#d6ecff', emit='#bfe3ff', emit_strength=6),
        'tc': team_mat(rough=0.35),
    }


def arm(root, M, side, elbow, hand):
    s = 1 if side == 'l' else -1
    sh = (SHOULDER[0], s * SHOULDER[1], SHOULDER[2])
    limb(f'upper_{side}', sh, elbow, 2.0 * K, 1.6 * K, M['under'], root)
    joint(f'elbow_{side}', elbow, 0.85 * K, M['under'], root)
    wrist = tuple(e + 0.85 * (h - e) for e, h in zip(elbow, hand))
    limb(f'bracer_{side}', elbow, wrist, 1.75 * K, 1.4 * K, M['suit'], root)  # armoured forearm
    ball(f'hand_{side}', S(0.8, 0.65, 0.85), P(*hand), M['under'], root, segs=10, rings=6)


def body(root, M, tail_w=2.1, sabre=True):
    """Everything but the head and the holstered gun (figures_col3 to col5 reuse it; col4 thins the tail; col5's
    rifle form draws its own arms, sabre=False)."""
    # Legs: the dark bodysuit, armour plates on the thighs and shins, sleek armoured boots; a fighting stance.
    for side in 'lr':
        hip, knee, ankle = HIPS[side], KNEES[side], ANKLES[side]
        limb(f'thigh_{side}', hip, knee, 3.0 * K, 2.2 * K, M['under'], root, dr=1.08)
        joint(f'knee_{side}', knee, 1.1 * K, M['suit'], root)
        limb(f'shin_{side}', knee, ankle, 2.2 * K, 1.4 * K, M['under'], root, dr=1.05)
        mid = tuple(a + 0.45 * (b - a) for a, b in zip(hip, knee))
        seg(f'thigh_plate_{side}', (mid[0] + 1.1, mid[1], mid[2] + 2.5), (mid[0] + 1.3, mid[1], mid[2] - 2.5), 2.2, 0.7,
            M['suit'], root, taper=0.8)
        seg(f'shin_plate_{side}', (knee[0] + 0.9, knee[1], knee[2] - 0.8), (ankle[0] + 0.8, ankle[1], 3.2), 1.9, 0.7,
            M['suit'], root, taper=0.8)
        box(f'boot_{side}', S(4.8, 1.7, 1.6), P(ankle[0] + 1.2, ankle[1], 0), M['suit'], root, bevel=0.4 * SU,
            rot=(0, 0, R(TOE_OUT[side])))
    # Body: the bodysuit, a pearl armour plate over the chest with the player-colour panel, slim shoulder pads.
    tbox('pelvis', S(3.7 * K, 5.6 * K, 3.4), P(0.1, 0, 15.8), M['under'], root, ty=1.03, bevel=0.3 * SU)
    tbox('waist', S(3.2 * K, 4.8 * K, 6.4), P(0.1, 0, 18.6), M['under'], root, tx=1.2, ty=1.35, bevel=0.3 * SU)
    tbox('chest', S(4.2 * K, 7.0 * K, 4.2), P(0.25, 0, 24.2), M['suit'], root, tx=0.9, ty=0.85, bevel=0.5 * SU)
    box('chest_panel', S(0.5, 2.6, 2.4), P(2.25, 0, 25.0), M['tc'], root, bevel=0.2 * SU, rot=(0, R(-12), 0))
    for s in (1, -1):
        ball(f'pad{s}', S(2.0, 1.7, 1.15), P(SHOULDER[0] - 0.1, s * (SHOULDER[1] + 0.4), SHOULDER[2] + 0.5), M['tc'],
             root, segs=12, rings=6, rot=(R(s * -14), 0, 0))
    # A long neck (the head is figures_col2.head or figures_col3's).
    seg('neck', (0.2, 0, 27.8), (0.55, 0, 30.6), 1.7, 1.7, M['skin'], root)
    # The tail: from the lower back, back and out to its right, nearly to the ground (about an arm's reach).
    chain('tail', [(-2.0, 0, 15.6), (-5.4, -0.7, 13.2), (-8.4, -2.6, 10.0), (-10.4, -5.6, 6.6), (-11.0, -9.0, 3.6)],
          tail_w, tail_w, M['skin'], root, taper=0.3)
    if not sabre:
        return
    # The sabre in both hands at the ready, its curved blade up and forward.
    arm(root, M, 'r', (1.2, -5.2, 22.4), (4.9, -1.6, 19.4))
    arm(root, M, 'l', (2.6, 4.6, 22.8), (5.6, -0.6, 21.2))
    seg('hilt', (4.5, -2.0, 18.4), (6.1, 0.0, 22.2), 0.8, 0.8, M['gun'], root)
    chain('blade', [(6.1, 0.0, 22.2), (8.0, 0.9, 26.2), (9.5, 1.7, 30.0), (10.1, 2.3, 33.4)], 1.6, 0.45, M['blade'],
          root, taper=0.35)



def head(root, M):
    """Round 2's head: sweeping back into an elongated skull; faintly glowing eyes."""
    ball('head', S(1.95, 1.55, 2.3), P(0.75, 0, 32.0), M['skin'], root, segs=16, rings=10)
    ball('skull', S(1.5, 1.3, 2.1), P(-0.9, 0, 33.0), M['skin'], root, segs=16, rings=10, rot=(0, R(-64), 0))
    for s in (1, -1):
        ball(f'eye{s}', S(0.38, 0.45, 0.28), P(2.45, s * 0.7, 32.2), M['eyes'], root, segs=8, rings=4)


def gun(root, M):
    """The gun holstered across the back, from the left shoulder blade to the right hip."""
    seg('holstered_gun', (-3.0, 3.0, 26.0), (-3.3, -2.6, 18.8), 3.0, 2.6, M['gun'], root)
    seg('gun_muzzle', (-3.3, -2.6, 18.8), (-3.4, -3.6, 17.4), 2.0, 2.0, M['gun'], root)


def legionnaire(root):
    M = mats()
    body(root, M)
    head(root, M)
    gun(root, M)


# key, title, faction, build, height (su)
UNITS = [
    ('legionnaire', 'Legionnaire (Sabre)', 'Colonists', legionnaire, 38.5),
]
