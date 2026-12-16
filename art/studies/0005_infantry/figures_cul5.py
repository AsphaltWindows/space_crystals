"""Study 0005, Cults round 5: the Militant and the Gunner in the three augmented looks.

The user (2026-12-16): the augmentations first, "And then we can arm then with weapons". The weapons were picked on
the base body (round 4): the Militant's cheap rifle low at the hip (C4-N-MI), the Gunner's heavy rifle over the
shoulder (C4-N-GS). Here each goes on the three augmented bodies picked in round 3: Enhanced Constitution (C3-P-RC:
heavy, upright, crystal plates), Improved Metabolism (C3-P-RM: thin, a low animal-like crouch, glowing veins and
eyes), both (C3-P-RB2: Metabolism's crouch with Constitution's build and crystal, bare from the waist up).

Each weapon rig is round 4's, moved with the body: the Gunner's rifle and right arm with the right shoulder (lifted
onto a bigger shoulder), the Militant's rifle with the shoulders' depth and height, each elbow with its own shoulder,
so that the arms keep about their lengths. Built at 35 su (head top) on figures_cul3's Recruit. Front = +X,
left = +Y, space units.
"""
import figures_cul3
import figures_cul4 as c4
from figures import P, S
from figures_cul2 import mats
from figures_r2 import SHOULDER_Y, SHOULDER_Z, R
from stage import box

BASE_H = 35
BASE = figures_cul3.LOOKS['militant']  # the base body round 4 was built on (lean 0.8, k 0.88, drop 0.3)
BODIES = {
    'con': figures_cul3.LOOKS['con'],
    'met': figures_cul3.LOOKS['met'],
    # both, as picked (C3-P-RB2, an edit of C3-P-RM): Metabolism's crouch with Constitution's bulk and crystal
    'both': dict(figures_cul3.LOOKS['met'], k=1.2, arm=1.4, bare=True, shards=True, veins=True),
}


def shoulder(L):
    """A body's right shoulder (figures_cul3.recruit) and the height of its deltoid's top above it."""
    return (0.1 + L['lean'], -SHOULDER_Y * L['k'], SHOULDER_Z - L['drop']), 1.4 * L['k'] * L['arm'] / 1.1


def shifts(L):
    """How far a body's right and left shoulders sit from the base body's, and how much higher its deltoid rises."""
    (x, y, z), h = shoulder(L)
    (bx, by, bz), bh = shoulder(BASE)
    return (x - bx, y - by, z - bz), (x - bx, by - y, z - bz), h - bh


def militant(root, body):
    L = BODIES[body]
    d_r, d_l, _ = shifts(L)
    d = (d_r[0], d_r[1] * 0.5, d_r[2])  # the rifle: with the shoulders' depth and height, halfway out to the right
    (er, hr), (el, hl) = BASE['arms']['r'], BASE['arms']['l']
    key = f'militant_{body}'
    figures_cul3.LOOKS[key] = dict(L, arms={'r': (c4.moved(er, d_r), c4.moved(hr, d)),
                                            'l': (c4.moved(el, (d[0], d[1] + 0.5 * d_l[1], d[2])), c4.moved(hl, d))})
    figures_cul3.recruit(root, key)
    M = mats()
    c4.militant_rifle(root, M, d)
    kk = max(1.0, L['k'] * 0.95)  # the spare magazine in the sash, at the front left (figures_cul3's sash)
    sash_z = 14.0 - L['drop'] * 0.6 + 3.8
    fx = 0.2 + L['lean'] * 0.25 + 2.5 * kk
    box('spare_mag', S(0.6, 0.9, 2.4), P(fx - 0.15, 2.0 * kk, sash_z + 1.1), M['rust'], root, rot=(0, R(-10), 0))


def gunner(root, body):
    L = BODIES[body]
    d_r, _, lift = shifts(L)
    d = (d_r[0], d_r[1], d_r[2] + lift)  # the rifle rests on top of a bigger shoulder
    er, hr = figures_cul3.LOOKS['gunner_shoulder']['arms']['r']
    key = f'gunner_{body}'
    figures_cul3.LOOKS[key] = dict(L, arms={'r': (c4.moved(er, d_r), c4.moved(hr, d)), 'l': L['arms']['l']})
    figures_cul3.recruit(root, key)
    M = mats()
    c4.shoulder_rifle(root, M, d)
    # The cartridge strap, moved with the chest: forward with the lean (more at the top), wider, lower.
    dk, dl, dd = L['k'] - BASE['k'], L['lean'] - BASE['lean'], L['drop'] - BASE['drop']
    strap = [(x + dl * (z - 18) / 10 + 2.0 * dk, y * L['k'] / BASE['k'], z - dd) for x, y, z in c4.GS_STRAP]
    c4.cartridges(root, M, strap)


# key, title, faction, build, height (su)
UNITS = [
    ('militant_con', 'Militant, Enhanced Constitution', 'Cults', lambda r: militant(r, 'con'), 35),
    ('militant_met', 'Militant, Improved Metabolism', 'Cults', lambda r: militant(r, 'met'), 35),
    ('militant_both', 'Militant, both augmentations', 'Cults', lambda r: militant(r, 'both'), 35),
    ('gunner_con', 'Gunner, Enhanced Constitution', 'Cults', lambda r: gunner(r, 'con'), 35),
    ('gunner_met', 'Gunner, Improved Metabolism', 'Cults', lambda r: gunner(r, 'met'), 35),
    ('gunner_both', 'Gunner, both augmentations', 'Cults', lambda r: gunner(r, 'both'), 35),
]
