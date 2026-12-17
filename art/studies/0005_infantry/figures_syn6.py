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

from figures import P, S, SU, chain, seg
from figures_r2 import joint, limb
from figures_syn3 import belt
from figures_syn4 import add, exo_arm, length, mul, perp, sub, unit
from figures_syn5 import base, head
from stage import _finish, ball, box, cyl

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


OLD_LEGS = ('thigh_{s}', 'knee_{s}', 'shin_{s}', 'boot_shaft_{s}', 'boot_{s}', 'hip_act_{s}', 'thigh_strut_{s}',
            'knee_act_{s}', 'shin_strut_{s}', 'thigh_cuff_{s}', 'shin_cuff_{s}', 'footplate_{s}', 'stilt_{s}', 'foot_{s}',
            'spring_{s}0', 'spring_{s}1', 'spring_{s}2', 'spring_{s}_j0', 'spring_{s}_j1')


def lerp(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def canon_legs(body, M, E, k=0.92):
    """The canon legs and stance (the user, 2026-12-16; style guide, Syndicate, Legs and stance; the painted N-GU7
    legs on S6-C-GU13, C-GR21, C-AG32), built anew in place of round 5's: the feet side by side, both legs alike;
    the hips extended and locked, the thighs near upright; the knees slightly bent; the shin sloping back to the
    ankle; the boot pitched toe-down on its footplate, the heel up; a post straight down from under the ball of the
    foot to a rubber pad on the ground; and a curved blade from the knee down behind the calf and the heel, bending
    forward into the pad's back. Front = +X, left = +Y, space units in the Body (z = 0 the old sole line; the
    ground at z = -E)."""
    gone = {n.format(s=side) for n in OLD_LEGS for side in 'lr'}
    for o in list(body.children):
        if o.name in gone:
            bpy.data.objects.remove(o, do_unlink=True)
    F, g = M['frame'], -E
    for side in 'lr':
        s = 1 if side == 'l' else -1
        hip, knee, ankle = (0.15, s * 1.7, 18.0), (1.0, s * 2.0, 10.2), (-2.1, s * 2.3, 2.7)
        heel, toe = (-2.5, s * 2.3, 2.4), (1.9, s * 2.4, 0.9)
        limb(f'thigh_{side}', hip, knee, 3.2 * k, 2.3 * k, M['cloth'], body, dr=1.08)
        joint(f'knee_{side}', knee, 1.15 * k, M['cloth'], body)
        limb(f'shin_{side}', knee, ankle, 2.3 * k, 1.5 * k, M['cloth'], body, dr=1.05)
        seg(f'boot_shaft_{side}', lerp(ankle, knee, 0.33), lerp(ankle, heel, 0.5), 2.1, 2.1, M['rubber'], body)
        seg(f'boot_{side}', heel, toe, 1.9, 2.0, M['rubber'], body, taper=0.55)
        u = unit(sub(toe, heel))
        nd = (u[2], 0.0, -u[0])                                   # square to the foot, downward
        plate0, plate1 = add(heel, mul(nd, 1.25)), add(toe, mul(nd, 0.8))
        seg(f'footplate_{side}', add(plate0, mul(u, -0.3)), add(plate1, mul(u, 0.4)), 2.6, 0.45, F, body)
        ball_x = 1.1
        top = lerp(plate0, plate1, (ball_x - plate0[0]) / (plate1[0] - plate0[0]))
        seg(f'post_{side}', top, (ball_x, s * 2.3, g + 0.6), 0.8, 0.8, F, body)
        box(f'foot_{side}', S(3.6, 2.2, 0.7), P(ball_x, s * 2.3, g), M['rubber'], body, bevel=0.2 * SU)
        hip_a, knee_a = (0.15, s * 3.8, 18.0), (1.0, s * 3.6, 10.2)
        cyl(f'hip_act_{side}', 1.0 * SU, 0.8 * SU, P(*hip_a), F, body, axis='Y', verts=14)
        seg(f'thigh_strut_{side}', hip_a, knee_a, 0.6, 0.6, F, body)
        cyl(f'knee_act_{side}', 0.9 * SU, 0.8 * SU, P(*knee_a), F, body, axis='Y', verts=14)
        chain(f'blade_{side}', [knee_a, (-1.6, s * 3.0, 6.2), (-3.5, s * 2.5, 2.4), (-3.9, s * 2.3, -1.4),
                                (-3.1, s * 2.3, -4.4), (-1.4, s * 2.3, g + 0.75), (0.0, s * 2.3, g + 0.7)],
              1.0, 0.75, F, body, taper=0.85)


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
    canon_legs(body, M, 7.0, k)


# key, title, faction, build
UNITS = [
    ('grenadier', 'Grenadier', 'Syndicate', grenadier),
]
