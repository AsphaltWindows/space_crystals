"""Study 0005, Syndicate round 6: the Grenadier's launcher on the mount agreed with the user (2026-12-17).

The mechanism (grenadier_mount_diagram3.png, mount_diagram_strut.py): the forearm and hand go into a level sleeve; a
telescopic strut hangs perfectly vertical under the forearm by the elbow, its foot hinged to the launcher's rear,
where the drum sits; a hinged collar under the sleeve's front edge holds the barrel, which tilts and slides in it; the
strut's length sets the angle (about 20 to 45 degrees); the barrel reaches well past the collar and the hand; all in
one line under the arm, the weight close to the body. The user: "the barrel can be supported by the edge of the sleeve
with some mobile attachment ... the angle can then be adjusted by the extension or contraction of the (now still
perfectly vertical offset)"; "barrel still maybe to stick out a little farther than this just to be safe".

The rest is round 5's Grenadier (figures_syn5), the right forearm held level. A block-out for the paint-over: the
parts' shapes, sizes and places, not their finish. Front = +X, left = +Y, space units, in the 'Body' empty.
"""
import math

import bpy
from mathutils import Matrix

from figures import P, S, SU, chain
from figures_syn3 import belt
from figures_syn4 import add, exo_arm, length, mul, perp, sub, unit
from figures_syn5 import base, head
from stage import _finish, ball, box

ANGLE = 35.0          # the barrel's tilt, degrees (the strut's length follows)
SLEEVE_R = 1.0        # the sleeve round the forearm and hand (1.35 read as a cannon of its own)
COLLAR_DROP = 1.1     # the collar's centre below the sleeve's underside
BEYOND = 0.66         # the barrel past the collar, as a share of the strut-to-collar length (the diagram's 165/250)
STRUT_AT = 1.6        # the strut's place along the forearm from the elbow (at 1.0 the elbow's parts hid it)


def rod(name, p0, p1, r, m, parent, verts=14):
    """A round bar from p0 to p1 (space units), radius r."""
    a, b = P(*p0), P(*p1)
    ax = b - a
    bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=r * SU, depth=ax.length, location=(0, 0, 0))
    o = bpy.context.object
    o.name = name
    o.matrix_world = Matrix.Translation((a + b) / 2) @ ax.normalized().to_track_quat('Z', 'Y').to_matrix().to_4x4()
    return _finish(o, m, parent, 0.0)


def mount(body, M, elbow, hand, angle=ANGLE):
    d = unit(sub(hand, elbow))                       # along the level forearm
    side = perp(d, (0, -1, 0))                       # square to it, outward (the hinge pins' axis)
    rod('sleeve', add(elbow, mul(d, 0.6)), add(hand, mul(d, 1.3)), SLEEVE_R, M['steel'], body, verts=18)
    for t, nm in ((0.15, 'band0'), (0.8, 'band1')):
        p = add(elbow, mul(sub(add(hand, mul(d, 1.3)), elbow), t))
        rod(nm, add(p, mul(d, -0.2)), add(p, mul(d, 0.2)), SLEEVE_R + 0.12, M['frame'], body, verts=18)
    top = add(add(elbow, mul(d, STRUT_AT)), (0, 0, -SLEEVE_R))            # the strut's head, under the sleeve
    collar = add(add(hand, mul(d, 0.9)), (0, 0, -SLEEVE_R - COLLAR_DROP))  # under the sleeve's front edge
    run = math.hypot(collar[0] - top[0], collar[1] - top[1])
    foot = (top[0], top[1], collar[2] - run * math.tan(math.radians(angle)))
    # the strut: a fixed outer cylinder and a rod sliding out of it, perfectly vertical
    mid = add(top, (0, 0, -1.6))
    box('strut_head', S(1.1, 1.1, 0.5), P(*add(top, (0, 0, -0.1))), M['frame'], body, bevel=0.1 * SU)
    rod('strut_outer', top, mid, 0.55, M['frame'], body)
    rod('strut_rod', mid, foot, 0.32, M['worn'], body)
    # the barrel, from the strut's foot through the collar and well past it
    u = unit(sub(collar, foot))
    span = length(sub(collar, foot))
    b0, b1 = add(foot, mul(u, -0.5)), add(collar, mul(u, span * BEYOND))
    rod('barrel', b0, b1, 0.5, M['steel'], body)
    rod('muzzle', b1, add(b1, mul(u, 0.55)), 0.66, M['worn'], body)
    rod('drum', add(foot, mul(u, 0.3)), add(foot, mul(u, 1.9)), 0.95, M['worn'], body, verts=10)
    rod('hinge', add(foot, mul(side, 0.75)), add(foot, mul(side, -0.75)), 0.36, M['frame'], body)
    # the front support: a bracket down from the sleeve's front edge, a hinged collar round the barrel
    box_top = add(collar, (0, 0, COLLAR_DROP))
    rod('collar_bracket', box_top, add(collar, (0, 0, 0.45)), 0.32, M['frame'], body)
    rod('collar_ring', add(collar, mul(u, -0.35)), add(collar, mul(u, 0.35)), 0.8, M['worn'], body, verts=16)
    rod('collar_pin', add(collar, mul(side, 0.95)), add(collar, mul(side, -0.95)), 0.24, M['frame'], body)
    return foot, collar, b1


def grenadier(root, angle=ANGLE):
    """Round 5's Grenadier, the right forearm level in the sleeve of the new mount."""
    k = 0.92
    M, body = base(root, 7.0, k)
    belt(body, M)
    chain('bandolier', [(1.7, 3.4, 27.8), (2.4, 0.0, 23.6), (2.0, -3.2, 19.4)], 0.9, 0.5, M['leather'], body)
    for i, (x, y, z) in enumerate([(2.3, 2.3, 26.6), (2.6, 0.9, 24.8), (2.6, -0.6, 22.8), (2.4, -2.0, 21.0)]):
        ball(f'grenade{i}', S(0.75, 0.75, 0.75), P(x + 0.4, y, z), M['steel'], body, segs=10, rings=6)
        ball(f'grenade_light{i}', S(0.25, 0.25, 0.25), P(x + 1.1, y, z + 0.2), M['glow'], body, segs=8, rings=4)
    head(body, M)
    elbow, hand = (0.9, -5.0, 23.0), (5.6, -4.0, 23.0)
    exo_arm(body, M, 'r', k, elbow, hand)
    mount(body, M, elbow, hand, angle)
    exo_arm(body, M, 'l', k, (0.4, 4.8, 21.8), (2.2, 4.2, 17.2))


# key, title, faction, build
UNITS = [
    ('grenadier', 'Grenadier', 'Syndicate', grenadier),
]
