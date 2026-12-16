"""Study 0005, Cults round 7: the Disciple's augmented looks.

The Disciple's concept, chosen by the user on 2026-12-16: C6-N-DS2, the base Recruit in C2-P-RH1's long hood and shawl
in player colour, the sash and patch, one cloth bag of sand at the front of the sash (the sand it throws for Shroud),
and a plain wooden staff in its right hand with a raw crystal bound to its top (C6-N-DS's stick). Like every Cults
infantry unit it has four looks, one per augmentation combination (factions/cults/augmentation.md): here the
Recruit's augmented bodies (figures_cul3; both as figures_cul5: the Metabolism crouch with the Constitution build, as
C3-P-RB2) with the Disciple's dress and staff. The staff and the right arm move with the right shoulder, the hand on
the staff; the left arm keeps the augmented Recruit's pose: hanging (Constitution), open and ready in front
(Metabolism, both). Built at 35 su (head top when upright). Front = +X, left = +Y, space units.
"""
import figures_cul3
import figures_cul4 as c4
import figures_cul5 as c5
import figures_cul6 as c6
from figures import P, S, seg
from figures_cul2 import mats
from stage import ball, box

BASE_H = 35
BASE = c4.look(c6.LEAN, {})  # the base Disciple's body (figures_cul6)
HAND_Z = 18.5  # the base Disciple's right hand on the staff (figures_cul6)


def right_shoulder(L):
    return c5.shoulder(L)[0]


def staff(root, M, foot, top):
    """figures_cul6's staff from foot to top: the bindings under the crystal, the crystal bound to its top."""
    seg('staff', foot, top, 0.8, 0.8, M['wood'], root, taper=0.8)
    for i, dz in enumerate((1.6, 0.7)):
        t = (top[2] - dz) / top[2]
        box(f'binding{i}', S(1.2, 1.2, 0.7), P(*(f + t * (tp - f) for f, tp in zip(foot, top))), M['wrap'], root)
    c6.crystal(root, M, (top[0], top[1], top[2] - 0.5), 1.05)


def bag(root, M, L):
    """The one cloth bag of sand at the front of the sash, just right of the knot (figures_cul3's sash)."""
    kk = max(1.0, L['k'] * 0.95)
    sash_z = 14.0 - L['drop'] * 0.6 + 3.8
    x, y, z = 0.2 + L['lean'] * 0.25 + 2.5 * kk + 0.2, -1.3 * kk, sash_z - 1.7
    ball('bag', S(1.15, 1.0, 1.5), P(x, y, z), M['sack'], root, segs=12, rings=6)
    ball('bag_neck', S(0.5, 0.5, 0.45), P(x + 0.05, y, z + 1.45), M['sack'], root, segs=8, rings=4)
    seg('bag_cord', (x + 0.05, y, z + 1.6), (x - 0.1, y, sash_z - 0.2), 0.22, 0.22, M['rope'], root)


def disciple(root, body):
    L = c5.BODIES[body]
    dx, dy, dz = (a - b for a, b in zip(right_shoulder(L), right_shoulder(BASE)))
    foot = (c6.STAFF_FOOT[0] + dx, c6.STAFF_FOOT[1] + dy, 0.0)
    top = (c6.STAFF_TOP[0] + dx, c6.STAFF_TOP[1] + dy, c6.STAFF_TOP[2])
    z = HAND_Z + dz
    hand = tuple(f + z / top[2] * (tp - f) for f, tp in zip(foot, top))
    elbow = c4.moved(c6.STAFF_ARM[0], (dx, dy, dz))
    if body == 'con':
        left = L['arms']['l']
    else:  # the Metabolism Recruit's left arm, moved out with a wider body's shoulder
        wy = right_shoulder(c5.BODIES['met'])[1] - right_shoulder(L)[1]
        left = tuple(c4.moved(p, (0, wy, 0)) for p in c5.BODIES['met']['arms']['l'])
    key = f'disciple_{body}'
    figures_cul3.LOOKS[key] = dict(L, hood='long', arms={'r': (elbow, hand), 'l': left})
    figures_cul3.recruit(root, key)
    M = mats()
    bag(root, M, L)
    staff(root, M, foot, top)


# key, title, faction, build, height (su)
UNITS = [
    ('disciple_con', 'Disciple, Enhanced Constitution', 'Cults', lambda r: disciple(r, 'con'), 35),
    ('disciple_met', 'Disciple, Improved Metabolism', 'Cults', lambda r: disciple(r, 'met'), 35),
    ('disciple_both', 'Disciple, both augmentations', 'Cults', lambda r: disciple(r, 'both'), 35),
]
