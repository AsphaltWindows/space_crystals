"""Study 0005, Colonists round 10: the Slinger, as a pair (missile form and rifle form).

The design (factions/colonists/units/slinger_missile.md > Look, user 2026-12-16): armour similar to the Legionnaire's,
with an over-the-shoulder missile launcher; it must look distinct from a Legionnaire, above all a Legionnaire (Rifle),
since both hold a rifle: the launcher's angle, and its protruding past the shoulder on the side opposite the rifle
hand, are the main indicator; the launcher stays on the shoulder in both forms. The Slinger (Rifle) carries the same
bulky rifle as the Legionnaire (Rifle) (slinger_rifle.md). A salvo is 3 antimatter missiles, at air targets only.

Here: the Legionnaire's body, closed helmet and tail (the block-outs behind its chosen concept, L3-N-LC28 + L5-N-LG7),
without the sabre. On the left shoulder (the rifle hand is the right), a three-tube launcher pod over the shoulder pad,
reaching past the shoulder behind and in front, a player-colour band round it. The missile form tilts it steeply up at
the sky (air targets only), its three mouths glowing, holsters the rifle down the right thigh as the Legionnaire's
sword form does, and steadies the launcher with its left hand. The rifle form lowers it, its mouths dark, and fires
the rifle from the right shoulder (figures_col6). So the forms differ in the launcher's angle and glow as well as in
the rifle.

Built at 35 su (BASE_H) and scaled to 38.5 su, as the Legionnaire. Front = +X, left = +Y, space units.
"""
import math

import figures_col2 as c2
import figures_col4 as c4
import figures_col6 as c6
from figures import P, S, seg
from stage import mat, ball, box

BASE_H = 35
PIVOT = (-0.2, 4.9, 30.4)  # over the left shoulder pad
BACK, FRONT = 4.0, 5.0      # the pod's reach behind and in front of the pivot
UP_MISSILE, UP_RIFLE = 55, 25  # its elevation in each form, degrees


def launcher(root, M, angle, lit):
    """A pearl three-tube pod over the left shoulder, tilted up by `angle`; its mouths glow violet when `lit`."""
    a = math.radians(angle)
    d = (math.cos(a), 0.0, math.sin(a))
    at = lambda t: tuple(b + t * k for b, k in zip(PIVOT, d))
    seg('launcher_pod', at(-BACK), at(FRONT), 3.0, 3.0, M['suit'], root)
    seg('launcher_band', at(0.0), at(1.5), 3.2, 3.2, M['tc'], root)
    box('launcher_mount', S(1.8, 1.4, 1.6), P(-0.1, 4.6, 29.4), M['gun'], root)
    up = (-math.sin(a), 0.0, math.cos(a))  # across the front face, upward
    front = at(FRONT + 0.05)
    for i, (dy, du) in enumerate(((0.75, -0.55), (-0.75, -0.55), (0.0, 0.7))):
        c = tuple(f + dy * e + du * u for f, e, u in zip(front, (0, 1, 0), up))
        ball(f'launcher_tube{i}', S(0.45, 0.45, 0.45), P(*c), M['blade'] if lit else M['gun'], root, segs=8, rings=4)


def holstered_rifle(root, M):
    """The rifle in a holster snug down the outside of the right thigh, its stock up by the hip, muzzle down."""
    seg('holster_stock', (1.3, -4.35, 20.2), (1.0, -4.45, 18.2), 1.0, 1.5, M['gun'], root)
    seg('holster_rifle', (1.0, -4.45, 18.4), (0.3, -4.75, 10.6), 1.7, 2.0, M['gun'], root)


def base(root, angle, lit):
    M = c2.mats()
    M['visor'] = mat('visor', '#221c30', rough=0.25, metal=0.3)
    c2.body(root, M, tail_w=c4.TAIL_W, sabre=False)
    c4.skull(root, M)
    c4.closed_helmet(root, M)
    launcher(root, M, angle, lit)
    return M


def missile(root):
    M = base(root, UP_MISSILE, True)
    c2.arm(root, M, 'l', (3.2, 6.6, 25.0), (2.5, 5.0, 31.0))    # elbow forward and down, hand on a grip under the pod
    c2.arm(root, M, 'r', (0.0, -5.4, 22.2), (1.2, -4.0, 18.4))  # relaxed, the hand by the holstered rifle's stock
    holstered_rifle(root, M)


def rifle(root):
    M = base(root, UP_RIFLE, False)
    c2.arm(root, M, 'r', (0.7, -5.8, 22.5), (4.3, -2.4, 26.0))  # as the Legionnaire (Rifle), figures_col6
    c2.arm(root, M, 'l', (3.9, 1.9, 23.9), (7.6, -2.0, 26.7))
    c6.rifle(root, M)


# key, title, faction, build, height (su)
UNITS = [
    ('slinger_missile10', 'Slinger (Missile)', 'Colonists', missile, 38.5),
    ('slinger_rifle10', 'Slinger (Rifle)', 'Colonists', rifle, 38.5),
]
