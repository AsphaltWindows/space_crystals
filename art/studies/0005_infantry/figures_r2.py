"""Study 0005, round 2: the GDO infantry with realistic proportions.

The user found round 1 "too thick" (2026-12-16) and asked for thinner, a little more realistic figures, one
faction at a time, starting here with the GDO. So: a slim, athletic adult about seven heads tall, with real limb
thickness and gear at its real size. The Rocketman is slimmer still, since he wears almost no armour (user,
2026-12-16).

Built at a human height of 35 su (head top; BASE_H) and scaled uniformly for the height ladder: the design caps how
wide infantry are from above (inside the 27 su Silhouette, thin parts overhanging by up to 8 su:
core/art_direction.md > Drawn Size), not how tall they are, so height is a look choice. Round 1 was 28 su.

Front = +X, left = +Y; every position is in space units at BASE_H. Looks: the unit docs (peacekeeper.md,
rocketman.md); the Field Engineer's and Drone Operator's looks are the Art Director's proposals within the GDO look
(the docs give none).
"""
import math

from figures import P, S, seg, chain  # noqa: F401
from stage import mat, team_mat, tbox, box, cyl, ball

SU = 1 / 64
R = math.radians
BASE_H = 35

# Stance: weight on both feet, the left a little forward (joint centres).
HIPS = {'l': (0.3, 1.7, 18.0), 'r': (0.0, -1.7, 18.0)}
KNEES = {'l': (2.0, 2.1, 10.0), 'r': (-0.6, -2.0, 9.9)}
ANKLES = {'l': (2.4, 2.4, 1.5), 'r': (-1.8, -2.4, 1.5)}
TOE_OUT = {'l': 8, 'r': -12}
SHOULDER_Y = 3.75
SHOULDER_Z = 27.9


def limb(name, a, b, wa, wb, m, root, dr=1.0):
    """A tapered limb from a to b: wa across at a, wb at b; depth = width x dr."""
    seg(name, a, b, wa, wa * dr, m, root, taper=wb / wa)


def joint(name, p, r, m, root):
    ball(name, S(r, r, r), P(*p), m, root, segs=10, rings=6)


def human(root, k, m_legs, m_boots, m_torso, m_neck, m_head):
    """Legs, hips, torso, shoulders, neck and head of a slim adult. k < 1 slims the body (not the head or boots)."""
    for side in 'lr':
        hip, knee, ankle = HIPS[side], KNEES[side], ANKLES[side]
        limb(f'thigh_{side}', hip, knee, 3.2 * k, 2.3 * k, m_legs, root, dr=1.08)
        joint(f'knee_{side}', knee, 1.15 * k, m_legs, root)
        limb(f'shin_{side}', knee, ankle, 2.3 * k, 1.5 * k, m_legs, root, dr=1.05)
        cyl(f'boot_shaft_{side}', 1.0 * SU, 3.0 * SU, P(ankle[0], ankle[1], 3.0), m_boots, root, verts=12)
        box(f'boot_{side}', S(5.0, 1.9, 1.9), P(ankle[0] + 1.3, ankle[1], 0), m_boots, root, bevel=0.35 * SU,
            rot=(0, 0, R(TOE_OUT[side])))
    tbox('pelvis', S(3.9 * k, 5.9 * k, 3.6), P(0.15, 0, 15.6), m_legs, root, ty=1.03, bevel=0.3 * SU)
    tbox('torso', S(3.4 * k, 5.3 * k, 6.4), P(0.15, 0, 18.6), m_torso, root, tx=1.18, ty=1.3, bevel=0.3 * SU)
    tbox('chest', S(4.0 * k, 6.9 * k, 3.6), P(0.2, 0, 24.8), m_torso, root, tx=0.92, ty=0.86, bevel=0.4 * SU)
    for s in (1, -1):
        ball(f'delt{s}', S(1.25 * k, 1.2 * k, 1.35 * k), P(0.1, s * SHOULDER_Y * k, SHOULDER_Z), m_torso, root,
             segs=10, rings=6)
    cyl('neck', 0.95 * k * SU, 2.2 * SU, P(0.3, 0, 29.3), m_neck, root, verts=10)
    ball('head', S(2.15, 1.75, 2.5), P(0.4, 0, 32.4), m_head, root)


def shoulder(side, k):
    return (0.1, (1 if side == 'l' else -1) * SHOULDER_Y * k, SHOULDER_Z)


def arm(root, side, k, elbow, hand, m_arm, m_hand, m_fore=None):
    """Upper arm and forearm from the shoulder through the elbow to a gloved hand."""
    sh = shoulder(side, k)
    limb(f'upper_{side}', sh, elbow, 2.0 * k, 1.65 * k, m_arm, root)
    joint(f'elbow_{side}', elbow, 0.85 * k, m_fore or m_arm, root)
    d = [h - e for h, e in zip(hand, elbow)]
    n = math.sqrt(sum(c * c for c in d)) or 1
    wrist = tuple(h - c / n * 0.6 for h, c in zip(hand, d))
    limb(f'fore_{side}', elbow, wrist, 1.65 * k, 1.25 * k, m_fore or m_arm, root)
    ball(f'hand_{side}', S(0.85, 0.7, 0.9), P(*hand), m_hand, root, segs=10, rings=6)


# --------------------------------------------------------------------------------------------- GDO: Peacekeeper
def peacekeeper(root):
    """Hired operator, corporate private security: plate armour over a fitted suit, a closed helmet, a compact
    one-handed weapon, a ballistic shield on the left arm."""
    k = 1.0
    armor = mat('armor', '#5d6266', rough=0.4, metal=0.25)
    dark = mat('dark', '#2a2d31', rough=0.6)
    suit = mat('suit', '#3b4045', rough=0.8)
    glass = mat('visor', '#16202a', rough=0.12, metal=0.3)
    tc = team_mat(rough=0.4)
    human(root, k, suit, dark, suit, suit, dark)
    tbox('plates', S(4.8, 7.0, 6.8), P(0.15, 0, 21.4), armor, root, tx=0.98, ty=1.04, bevel=0.35 * SU)
    cyl('collar', 1.5 * SU, 1.0 * SU, P(0.25, 0, 28.6), armor, root, verts=14)
    box('belt', S(4.3, 6.2, 1.0), P(0.15, 0, 18.4), dark, root, bevel=0.2 * SU)
    for y in (-1.5, 1.5):
        box(f'pouch{y}', S(1.0, 1.2, 1.4), P(2.4, y, 17.9), dark, root, bevel=0.2 * SU)
    box('radio', S(1.6, 4.2, 4.4), P(-3.1, 0, 21.8), dark, root, bevel=0.3 * SU)
    for side in 'lr':
        kx, ky, kz = KNEES[side]
        ball(f'kneepad_{side}', S(1.0, 1.1, 1.25), P(kx + 1.05, ky, kz + 0.3), armor, root, segs=10, rings=6)
    for s in (1, -1):
        ball(f'pad{s}', S(2.0, 1.55, 1.2), P(0.1, s * 4.3, 28.4), tc, root, segs=12, rings=6, rot=(s * R(-12), 0, 0))
    ball('helmet', S(2.55, 2.15, 2.25), P(0.2, 0, 33.1), armor, root)
    tbox('visor', S(1.1, 3.5, 1.7), P(2.0, 0, 31.0), glass, root, tx=0.7, bevel=0.25 * SU)
    ball('mask', S(1.5, 1.45, 1.1), P(1.0, 0, 30.7), dark, root, segs=12, rings=6)
    # Shield arm (left): the shield on its forearm, angled to cover the front, leaning back a little.
    arm(root, 'l', k, (2.0, 5.4, 22.2), (6.0, 3.6, 24.0), suit, dark, m_fore=armor)
    shield = tbox('shield', S(0.7, 9.4, 17.0), P(7.0, 3.2, 12.4), armor, root, bevel=0.3 * SU,
                  rot=(0, R(-6), R(15)))
    box('shield_band', S(0.8, 9.6, 1.6), P(0, 0, 9.6), tc, shield)
    box('shield_window', S(0.8, 5.0, 2.2), P(0, 0, 13.0), glass, shield)
    # Weapon arm (right): a compact one-handed weapon at chest height, pointing forward.
    arm(root, 'r', k, (0.6, -5.5, 22.0), (5.0, -3.2, 24.8), suit, dark, m_fore=armor)
    seg('gun', (3.4, -3.25, 25.4), (9.8, -3.1, 25.3), 1.0, 1.6, dark, root)
    seg('gun_barrel', (9.8, -3.1, 25.6), (12.2, -3.05, 25.6), 0.55, 0.55, dark, root)
    seg('gun_grip', (5.0, -3.25, 25.2), (4.8, -3.25, 23.8), 0.8, 0.9, dark, root)
    box('gun_mag', S(0.9, 0.7, 1.8), P(6.8, -3.2, 22.9), dark, root)
    box('gun_optic', S(1.6, 0.7, 0.8), P(5.8, -3.2, 26.1), dark, root)


# ---------------------------------------------------------------------------------------------- GDO: Rocketman
def rocketman(root):
    """Demolitions specialist: no body armour (slimmer than the Peacekeeper; user, 2026-12-16), a light helmet with
    goggles, a thin utility vest, a shoulder-fired launcher at its real size, two spare missiles on his back."""
    k = 0.92
    vest = mat('vest', '#5d6266', rough=0.55, metal=0.15)
    cloth = mat('cloth', '#474c51', rough=0.85)
    dark = mat('dark', '#2a2d31', rough=0.6)
    tube = mat('tube', '#3a3f44', rough=0.5, metal=0.3)
    skin = mat('skin', '#c49a7c', rough=0.7)
    glass = mat('goggles', '#2a3a44', rough=0.15, metal=0.3)
    tc = team_mat(rough=0.45)
    human(root, k, cloth, dark, cloth, skin, skin)
    tbox('vest', S(3.9, 6.3, 5.6), P(0.15, 0, 22.4), vest, root, tx=0.97, ty=1.0, bevel=0.2 * SU)
    for y in (-1.4, 0.0, 1.4):
        box(f'pouch{y}', S(0.8, 1.2, 1.4), P(2.3, y, 21.2), dark, root, bevel=0.15 * SU)
    box('belt', S(3.8, 5.6, 0.9), P(0.15, 0, 18.4), dark, root)
    for s in (1, -1):
        ball(f'pad{s}', S(1.6, 1.25, 0.9), P(0.1, s * 3.9, 28.3), tc, root, segs=12, rings=6)
    ball('helmet', S(2.3, 1.95, 1.55), P(0.15, 0, 33.5), vest, root, segs=14, rings=7)
    for s in (1, -1):
        cyl(f'goggle{s}', 0.55 * SU, 0.5 * SU, P(2.35, s * 0.7, 32.6), glass, root, axis='X', verts=10)
    # The launcher on the right shoulder: two thirds of it forward, a player-colour band near the mouth.
    ly, lz = -3.3, 30.4
    cyl('launcher', 1.35 * SU, 22 * SU, P(3.5, ly, lz), tube, root, axis='X', verts=16)
    cyl('venturi', 1.75 * SU, 1.6 * SU, P(-8.0, ly, lz), dark, root, axis='X', verts=16, r2=1.35 * SU)
    cyl('mouth', 1.5 * SU, 1.0 * SU, P(14.2, ly, lz), dark, root, axis='X', verts=16)
    cyl('launcher_band', 1.45 * SU, 1.8 * SU, P(11.6, ly, lz), tc, root, axis='X', verts=16)
    box('sight', S(2.6, 1.0, 1.4), P(4.6, -1.8, 30.9), dark, root, bevel=0.2 * SU)
    seg('grip', (4.4, ly, 29.1), (4.2, ly, 27.4), 0.8, 0.9, dark, root)
    seg('fore_grip', (8.4, ly, 29.1), (8.3, ly, 27.8), 0.7, 0.8, dark, root)
    arm(root, 'r', k, (1.0, -5.3, 21.9), (4.3, -3.4, 27.3), cloth, dark)
    arm(root, 'l', k, (4.6, 1.9, 24.0), (8.3, -2.6, 27.6), cloth, dark)
    # Backpack with two spare missiles standing up behind the shoulders.
    box('backpack', S(2.2, 4.6, 6.0), P(-3.1, 0, 19.8), dark, root, bevel=0.3 * SU)
    for s in (1, -1):
        cyl(f'spare{s}', 0.85 * SU, 8.5 * SU, P(-3.4, s * 1.2, 26.0), tube, root, verts=12)
        cyl(f'spare_tip{s}', 0.85 * SU, 1.8 * SU, P(-3.4, s * 1.2, 31.15), dark, root, verts=12, r2=0.25 * SU)


# ------------------------------------------------------------------------------------------ GDO: Field Engineer
def field_engineer(root):
    """Repairs vehicles and buildings, builds Bunkers and First Aid Tents; carries no weapon (field_engineer.md).
    Look (proposal): work coveralls, a vest with player-colour stripes, a hard hat, a tool pack with a hose to a
    repair torch, a toolbox."""
    k = 0.97
    coverall = mat('coverall', '#4a5056', rough=0.85)
    vest = mat('vest', '#5d6266', rough=0.55, metal=0.15)
    dark = mat('dark', '#2a2d31', rough=0.6)
    skin = mat('skin', '#c49a7c', rough=0.7)
    steel = mat('steel', '#7a8087', rough=0.35, metal=0.7)
    lamp = mat('lamp', '#fff4d6', rough=0.2, emit='#fff0c8', emit_strength=3)
    tc = team_mat(rough=0.5)
    human(root, k, coverall, dark, coverall, skin, skin)
    tbox('vest', S(4.1, 6.6, 6.0), P(0.15, 0, 22.0), vest, root, tx=0.97, ty=1.0, bevel=0.2 * SU)
    for z in (23.4, 25.8):
        tbox(f'stripe{z}', S(4.3, 6.8, 0.6), P(0.15, 0, z), tc, root, tx=0.985, ty=0.99)
    box('toolbelt', S(4.0, 6.0, 1.0), P(0.15, 0, 18.3), dark, root)
    for y in (-1.7, 1.7):
        box(f'pouch{y}', S(1.0, 1.3, 1.6), P(2.2, y, 17.6), dark, root, bevel=0.15 * SU)
    # Hard hat with a brim and a lamp; ear defenders.
    ball('hardhat', S(2.4, 2.1, 1.55), P(0.25, 0, 33.4), vest, root, segs=14, rings=7)
    ball('brim', S(2.95, 2.5, 0.22), P(0.5, 0, 33.4), vest, root, segs=16, rings=4)
    cyl('lamp', 0.5 * SU, 0.5 * SU, P(2.6, 0, 34.0), lamp, root, axis='X', verts=10)
    for s in (1, -1):
        ball(f'ear{s}', S(0.75, 0.5, 0.9), P(0.2, s * 1.85, 32.3), dark, root, segs=10, rings=5)
    # Tool pack and gas bottle on the back; a hose to the torch.
    box('toolpack', S(2.8, 5.0, 7.2), P(-3.5, 0, 18.6), dark, root, bevel=0.4 * SU)
    cyl('bottle', 1.0 * SU, 6.5 * SU, P(-5.3, 1.3, 22.6), steel, root, verts=12)
    chain('hose', [(-3.6, 2.0, 19.8), (-2.4, 3.8, 16.4), (1.0, 4.2, 16.0), (3.4, 3.0, 19.4), (4.5, 2.1, 22.3)],
          0.5, 0.5, dark, root)
    # Left hand: the repair torch, forward and down. Right hand: a toolbox with a player-colour lid.
    arm(root, 'l', k, (1.8, 5.2, 22.3), (5.4, 2.2, 22.6), coverall, dark)
    seg('torch', (4.6, 2.0, 22.9), (8.6, 1.4, 21.4), 0.9, 1.1, steel, root)
    seg('nozzle', (8.6, 1.4, 21.4), (9.9, 1.2, 20.8), 0.45, 0.45, dark, root)
    arm(root, 'r', k, (-0.3, -4.7, 21.6), (0.2, -4.9, 15.9), coverall, dark)
    box('toolbox', S(4.4, 1.9, 3.0), P(0.2, -5.1, 11.8), dark, root, bevel=0.2 * SU)
    box('toolbox_lid', S(4.5, 2.0, 0.6), P(0.2, -5.1, 14.6), tc, root, bevel=0.1 * SU)
    seg('toolbox_handle', (-0.8, -5.1, 15.6), (1.2, -5.1, 15.6), 0.4, 0.4, dark, root)


# ------------------------------------------------------------------------------------------ GDO: Drone Operator
def drone_operator(root):
    """Carries one explosive drone, launches it and flies it; no other weapon (drone_operator.md). Look (proposal):
    a light vest, a helmet with an eyepiece and antenna, the folded drone upright on a back frame, a controller."""
    k = 0.97
    armor = mat('armor', '#5d6266', rough=0.4, metal=0.25)
    suit = mat('suit', '#3b4045', rough=0.8)
    dark = mat('dark', '#2a2d31', rough=0.6)
    glass = mat('visor', '#16202a', rough=0.12, metal=0.3)
    skin = mat('skin', '#c49a7c', rough=0.7)
    drone = mat('drone', '#6b7178', rough=0.4, metal=0.4)
    tc = team_mat(rough=0.4)
    human(root, k, suit, dark, suit, skin, skin)
    tbox('vest', S(4.4, 6.7, 6.0), P(0.15, 0, 22.0), armor, root, tx=0.98, ty=1.02, bevel=0.3 * SU)
    box('belt', S(4.0, 6.0, 1.0), P(0.15, 0, 18.4), dark, root)
    for s in (1, -1):
        ball(f'pad{s}', S(1.8, 1.4, 1.05), P(0.1, s * 4.2, 28.3), tc, root, segs=12, rings=6)
    ball('helmet', S(2.45, 2.1, 2.1), P(0.2, 0, 33.2), armor, root)
    box('eyepiece', S(0.9, 1.4, 1.0), P(2.3, -0.8, 31.9), glass, root, bevel=0.15 * SU)
    seg('antenna', (-0.6, 1.6, 34.4), (-1.4, 2.0, 38.5), 0.25, 0.25, dark, root)
    # The folded drone, upright on a carrier frame: its upper rotor pods rise beside the head.
    box('frame', S(1.0, 4.0, 6.5), P(-2.9, 0, 20.5), dark, root)
    box('drone_body', S(2.0, 3.2, 9.4), P(-4.2, 0, 19.6), drone, root, bevel=0.4 * SU)
    box('drone_band', S(2.1, 3.3, 0.8), P(-4.2, 0, 25.4), tc, root)
    for s in (1, -1):
        for z0, z1 in ((27.0, 30.2), (21.0, 19.0)):
            seg(f'drone_arm{s}{z0}', (-4.2, s * 1.4, z0), (-4.4, s * 3.0, z1), 0.6, 0.6, drone, root)
            cyl(f'rotor{s}{z0}', 1.6 * SU, 0.6 * SU, P(-4.4, s * 3.0, z1), dark, root, verts=16)
    # The controller in both hands at chest height, tilted towards the face.
    box('controller', S(0.8, 3.8, 2.6), P(4.2, -0.2, 22.4), dark, root, bevel=0.2 * SU, rot=(0, R(-35), 0))
    for y in (1.2, -1.6):
        seg(f'ctl_antenna{y}', (4.4, y, 24.6), (4.0, y, 26.6), 0.2, 0.2, dark, root)
    arm(root, 'l', k, (1.2, 5.0, 22.2), (4.0, 1.9, 23.6), suit, dark)
    arm(root, 'r', k, (1.2, -5.2, 22.2), (4.0, -2.3, 23.6), suit, dark)


# key, title, faction, build, height (su, head top)
UNITS = [
    ('peacekeeper', 'Peacekeeper', 'GDO', peacekeeper, 35),
    ('rocketman', 'Rocketman', 'GDO', rocketman, 35),
    ('field_engineer', 'Field Engineer', 'GDO', field_engineer, 35),
    ('drone_operator', 'Drone Operator', 'GDO', drone_operator, 35),
    ('peacekeeper_h28', 'Peacekeeper, 28 su tall', 'GDO', peacekeeper, 28),
    ('peacekeeper_h42', 'Peacekeeper, 42 su tall', 'GDO', peacekeeper, 42),
]
