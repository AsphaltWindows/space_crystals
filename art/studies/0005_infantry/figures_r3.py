"""Study 0005, round 3: the user's changes to two GDO looks (2026-12-16).

- Field Engineer: the toolbox "a little bigger" and carried on his shoulder, steadied with one hand.
- Drone Operator: the drone on his back "a little more prominent": a bigger, lighter body, its four rotor guards
  standing out beyond the shoulders and hips.
The user liked that the two wear different outfits over the chest (a striped work vest, an armour vest): kept.
Everything else as round 2 (figures_r2.py).
"""
from figures import P, S, seg, chain
from figures_r2 import BASE_H, R, SU, arm, human  # noqa: F401
from stage import mat, team_mat, tbox, box, cyl, ball


def field_engineer(root):
    """As round 2, but the toolbox is bigger and rides on his right shoulder, his right hand steadying it."""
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
    ball('hardhat', S(2.4, 2.1, 1.55), P(0.25, 0, 33.4), vest, root, segs=14, rings=7)
    ball('brim', S(2.95, 2.5, 0.22), P(0.5, 0, 33.4), vest, root, segs=16, rings=4)
    cyl('lamp', 0.5 * SU, 0.5 * SU, P(2.6, 0, 34.0), lamp, root, axis='X', verts=10)
    for s in (1, -1):
        ball(f'ear{s}', S(0.75, 0.5, 0.9), P(0.2, s * 1.85, 32.3), dark, root, segs=10, rings=5)
    box('toolpack', S(2.8, 5.0, 7.2), P(-3.5, 0, 18.6), dark, root, bevel=0.4 * SU)
    cyl('bottle', 1.0 * SU, 6.5 * SU, P(-5.3, 1.3, 22.6), steel, root, verts=12)
    chain('hose', [(-3.6, 2.0, 19.8), (-2.4, 3.8, 16.4), (1.0, 4.2, 16.0), (3.4, 3.0, 19.4), (4.5, 2.1, 22.3)],
          0.5, 0.5, dark, root)
    # Left hand: the repair torch, forward and down (as round 2).
    arm(root, 'l', k, (1.8, 5.2, 22.3), (5.4, 2.2, 22.6), coverall, dark)
    seg('torch', (4.6, 2.0, 22.9), (8.6, 1.4, 21.4), 0.9, 1.1, steel, root)
    seg('nozzle', (8.6, 1.4, 21.4), (9.9, 1.2, 20.8), 0.45, 0.45, dark, root)
    # The toolbox on the right shoulder, about 1.4 times round 2's in each direction, leaning a little away from
    # the head; the lid, handle and posts ride on it. The right hand steadies its outer side, the elbow out and down.
    tb = box('toolbox', S(6.2, 2.7, 3.4), P(0.3, -3.9, 28.9), dark, root, bevel=0.25 * SU, rot=(R(10), 0, 0))
    box('toolbox_lid', S(6.3, 2.8, 0.7), P(0, 0, 3.4), tc, tb, bevel=0.1 * SU)
    box('toolbox_handle', S(3.0, 0.5, 0.45), P(0, 0, 4.55), dark, tb)
    for x in (-1.3, 1.3):
        box(f'toolbox_post{x}', S(0.45, 0.45, 0.5), P(x, 0, 4.1), dark, tb)
    arm(root, 'r', k, (1.3, -8.2, 23.8), (1.9, -6.0, 29.6), coverall, dark)


def drone_operator(root):
    """As round 2, but the drone is bigger and lighter, its rotor guards standing out beside the head and hips."""
    k = 0.97
    armor = mat('armor', '#5d6266', rough=0.4, metal=0.25)
    suit = mat('suit', '#3b4045', rough=0.8)
    dark = mat('dark', '#2a2d31', rough=0.6)
    glass = mat('visor', '#16202a', rough=0.12, metal=0.3)
    skin = mat('skin', '#c49a7c', rough=0.7)
    drone = mat('drone', '#7d848c', rough=0.4, metal=0.4)
    tc = team_mat(rough=0.4)
    human(root, k, suit, dark, suit, skin, skin)
    tbox('vest', S(4.4, 6.7, 6.0), P(0.15, 0, 22.0), armor, root, tx=0.98, ty=1.02, bevel=0.3 * SU)
    box('belt', S(4.0, 6.0, 1.0), P(0.15, 0, 18.4), dark, root)
    for s in (1, -1):
        ball(f'pad{s}', S(1.8, 1.4, 1.05), P(0.1, s * 4.2, 28.3), tc, root, segs=12, rings=6)
    ball('helmet', S(2.45, 2.1, 2.1), P(0.2, 0, 33.2), armor, root)
    box('eyepiece', S(0.9, 1.4, 1.0), P(2.3, -0.8, 31.9), glass, root, bevel=0.15 * SU)
    seg('antenna', (-0.6, 1.6, 34.4), (-1.4, 2.0, 38.5), 0.25, 0.25, dark, root)
    # The folded drone, upright on its carrier frame: a bigger, lighter body with a player-colour band, and four
    # round rotor guards (a light rim, a dark opening, a blade) standing out past the shoulders and hips.
    box('frame', S(1.0, 4.2, 7.0), P(-2.9, 0, 20.0), dark, root)
    box('drone_body', S(2.6, 3.8, 10.0), P(-4.5, 0, 19.5), drone, root, bevel=0.5 * SU)
    box('drone_band', S(2.7, 3.9, 1.1), P(-4.5, 0, 25.2), tc, root)
    for s in (1, -1):
        for z0, z1 in ((28.0, 31.8), (21.0, 18.6)):
            c = (-4.7, s * 4.6, z1)
            seg(f'drone_arm{s}{z0}', (-4.5, s * 1.8, z0), c, 0.8, 0.8, drone, root)
            cyl(f'guard{s}{z0}', 2.25 * SU, 0.6 * SU, P(*c), drone, root, verts=20)
            cyl(f'opening{s}{z0}', 1.8 * SU, 0.66 * SU, P(*c), dark, root, verts=20)
            cyl(f'hub{s}{z0}', 0.4 * SU, 0.9 * SU, P(*c), drone, root, verts=10)
            box(f'blade{s}{z0}', S(3.4, 0.45, 0.12), P(c[0], c[1], c[2] + 0.2), drone, root, rot=(0, 0, R(35 * s)))
    # The controller in both hands at chest height, tilted towards the face (as round 2).
    box('controller', S(0.8, 3.8, 2.6), P(4.2, -0.2, 22.4), dark, root, bevel=0.2 * SU, rot=(0, R(-35), 0))
    for y in (1.2, -1.6):
        seg(f'ctl_antenna{y}', (4.4, y, 24.6), (4.0, y, 26.6), 0.2, 0.2, dark, root)
    arm(root, 'l', k, (1.2, 5.0, 22.2), (4.0, 1.9, 23.6), suit, dark)
    arm(root, 'r', k, (1.2, -5.2, 22.2), (4.0, -2.3, 23.6), suit, dark)


# key, title, faction, build, height (su, head top)
UNITS = [
    ('field_engineer', 'Field Engineer', 'GDO', field_engineer, 35),
    ('drone_operator', 'Drone Operator', 'GDO', drone_operator, 35),
]
