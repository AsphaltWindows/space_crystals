"""Study 0005, Colonists round 11: the Slinger's launcher, slimmer and rounded, on a hinge with a handle.

The user, 2026-12-16, on round 10's pair: "let's make it a bit less boxy, when holding the gun it should be just
pointing up with a handle up near that shoulder, then when being used the slinger can pull on the handle allowing him
to position and aim the launcher. Right now it looks like a giant boombox."

Here: a slim, rounded launcher of three tubes in one casing (one tube for each missile of a salvo), a player-colour
band behind its mouths, on a hinge behind the left shoulder (the gun hand is the right). A handle stands out from its
front. The rifle form stows it pointing straight up, the handle up by the shoulder, beside the head. In the missile
form the Slinger has pulled the handle forward and down, swinging the launcher forward over the shoulder to aim up at
the sky; the left hand holds the handle, and the three mouths glow.

The rest is round 10's (figures_col10.py): the Legionnaire's body, closed helmet and tail without the sabre; the
missile form holsters the gun down the right thigh, the rifle form fires it from the right shoulder.
Built at 35 su (BASE_H) and scaled to 38.5 su, as the Legionnaire. Front = +X, left = +Y, space units.
"""
import math

from mathutils import Matrix

import figures_col2 as c2
import figures_col4 as c4
import figures_col6 as c6
import figures_col10 as c10
from figures import P, S, SU, seg
from stage import _finish, _mesh_obj, ball, box, mat

BASE_H = 35
PIVOT = (-2.2, 4.8, 28.7)  # the hinge, behind and above the left shoulder pad
REAR, FRONT = 2.4, 6.2     # the launcher's reach behind and ahead of the hinge, along its length
RADIUS = 1.3               # the casing's radius
HANDLE_AT, HANDLE_OUT = 3.6, 3.6  # the grip: how far along from the hinge, and how far out from the axis
TILT_MISSILE = 38          # degrees forward from upright when in use: aimed about 50 degrees above the horizon


def tube(name, p0, p1, r, m, parent, r1=None, n=16):
    """A round tube from p0 to p1, radius r (r1 at p1 when given), smooth along its sides."""
    a, b = P(*p0), P(*p1)
    ax = b - a
    r0, r1 = r * SU, (r if r1 is None else r1) * SU
    ring = [(math.cos(2 * math.pi * i / n), math.sin(2 * math.pi * i / n)) for i in range(n)]
    v = [(r0 * c, r0 * s, 0) for c, s in ring] + [(r1 * c, r1 * s, ax.length) for c, s in ring]
    f = [tuple(range(n - 1, -1, -1)), tuple(range(n, 2 * n))]
    f += [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    o = _mesh_obj(name, v, f)
    for poly in o.data.polygons[2:]:
        poly.use_smooth = True
    o.matrix_world = Matrix.Translation(a) @ ax.normalized().to_track_quat('Z', 'Y').to_matrix().to_4x4()
    return _finish(o, m, parent, 0.0)


def frame(tilt):
    """The launcher's axis (towards its mouths) and its front side (where the handle is), tilted forward by `tilt`."""
    t = math.radians(tilt)
    return (math.sin(t), 0.0, math.cos(t)), (math.cos(t), 0.0, -math.sin(t))


def at(tilt, s, k=0.0, y=0.0):
    """The point s along the launcher from the hinge, k out towards its front side and y to the left."""
    d, f = frame(tilt)
    return tuple(p + s * a + k * b + (y if i == 1 else 0.0) for i, (p, a, b) in enumerate(zip(PIVOT, d, f)))


def grip(tilt):
    return at(tilt, HANDLE_AT, HANDLE_OUT)


def launcher(root, M, tilt, lit):
    """The slim three-tube launcher on its hinge, tilted forward by `tilt`; its mouths glow violet when `lit`."""
    tube('launcher_rear', at(tilt, -REAR - 0.5), at(tilt, -REAR), RADIUS * 0.55, M['suit'], root, r1=RADIUS * 0.95)
    tube('launcher_body', at(tilt, -REAR), at(tilt, FRONT - 1.6), RADIUS * 0.95, M['suit'], root, r1=RADIUS)
    tube('launcher_band', at(tilt, FRONT - 1.6), at(tilt, FRONT - 0.7), RADIUS * 1.05, M['tc'], root)
    tube('launcher_nose', at(tilt, FRONT - 0.7), at(tilt, FRONT), RADIUS, M['suit'], root, r1=RADIUS * 0.92)
    for i, (y, k) in enumerate(((0.5, 0.3), (-0.5, 0.3), (0.0, -0.55))):
        ball(f'launcher_mouth{i}', S(0.4, 0.4, 0.4), P(*at(tilt, FRONT + 0.02, k, y)), M['blade'] if lit else M['gun'],
             root, segs=8, rings=4)
    box('launcher_mount', S(1.4, 1.2, 1.9), P(-1.6, 4.4, 27.6), M['gun'], root)
    ball('launcher_hinge', S(0.75, 0.9, 0.75), P(*PIVOT), M['gun'], root)
    seg('launcher_handle_arm', at(tilt, HANDLE_AT, RADIUS * 0.8), at(tilt, HANDLE_AT, HANDLE_OUT), 0.45, 0.45, M['gun'], root)
    seg('launcher_handle', at(tilt, HANDLE_AT - 0.7, HANDLE_OUT), at(tilt, HANDLE_AT + 0.7, HANDLE_OUT), 0.6, 0.6,
        M['gun'], root)


def base(root, tilt, lit):
    M = c2.mats()
    M['visor'] = mat('visor', '#221c30', rough=0.25, metal=0.3)
    c2.body(root, M, tail_w=c4.TAIL_W, sabre=False)
    c4.skull(root, M)
    c4.closed_helmet(root, M)
    launcher(root, M, tilt, lit)
    return M


def missile(root):
    M = base(root, TILT_MISSILE, True)
    c2.arm(root, M, 'l', (2.2, 7.0, 24.4), grip(TILT_MISSILE))  # elbow out and down, the hand on the handle
    c2.arm(root, M, 'r', (0.0, -5.4, 22.2), (1.2, -4.0, 18.4))   # relaxed, the hand by the holstered gun
    c10.holstered_rifle(root, M)


def rifle(root):
    M = base(root, 0, False)
    c2.arm(root, M, 'r', (0.7, -5.8, 22.5), (4.3, -2.4, 26.0))  # as the Legionnaire (Rifle), figures_col6
    c2.arm(root, M, 'l', (3.9, 1.9, 23.9), (7.6, -2.0, 26.7))
    c6.rifle(root, M)


# key, title, faction, build, height (su)
UNITS = [
    ('slinger_missile11', 'Slinger (Missile)', 'Colonists', missile, 38.5),
    ('slinger_rifle11', 'Slinger (Rifle)', 'Colonists', rifle, 38.5),
]
