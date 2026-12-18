"""The Colonist's sabre (component): the Legionnaire's two-handed energy sabre.

Look: the seven views the user approved on 2026-12-18 (assets.md > The Colonist's views approved): a long dark hilt
with a ball pommel and a small disc guard, and a curved blade of violet light with a brighter core, slim, rising in
one smooth curve to a point. Measured on the side view (the hilt the kit's 4.2 su, so the whole sabre 16.8): the blade
12.6 su from the guard, straight for its first third, then curving up to its tip 3.0 su above the hilt's line; about
0.65 su wide at the guard, 0.8 at two thirds of its length, narrowing to the point; the grip 0.56 across, the pommel
0.64, the guard 0.88.

The sabre's own frame: origin at the guard, +X along the hilt toward the tip, +Z the side the blade curves to, +Y
across its flat; base su. The approved top view shows the blade's flat as the side view does, which one blade
cannot; the side view governs, and the blade is made a little thick (0.24 su at most) so it still reads from above. FISTS are where the two fists close on the hilt (the leading one under the guard).
"""
import math

import bmesh
from mathutils import Matrix, Vector

from kit import geo
from kit.components.forms import ell, field, mesh

HILT_LEN = 4.2
POMMEL = (-HILT_LEN, 0.0, 0.0)
FISTS = ((-0.75, 0.0, 0.0), (-2.45, 0.0, 0.0))     # the leading fist under the guard, the other below it
# The blade's middle line (x, z) and half its width there, measured on the side view.
BLADE = [(0.0, 0.0, 0.32), (0.84, 0.0, 0.33), (4.2, 0.09, 0.36), (5.88, 0.28, 0.38), (7.56, 0.59, 0.4),
         (9.24, 1.03, 0.4), (10.92, 1.67, 0.35), (11.76, 2.19, 0.28), (12.6, 3.04, 0.02)]
THIN = 0.3                                          # the blade's thickness over its width (below)


def _blade_line(per=6):
    """BLADE through a Catmull-Rom spline: (x, z, half width) every 1/`per` of a measured step."""
    P = [Vector(q) for q in BLADE]
    P = [2 * P[0] - P[1]] + P + [2 * P[-1] - P[-2]]
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for k in range(per):
            t = k / per
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    out.append(P[-2])
    return out


def blade_mesh(U, M, frame, name='sabre', segs=16):
    """The blade, an edged lens in section whose width follows BLADE, and its brighter core, a line down each flat."""
    line = _blade_line()
    bm = bmesh.new()
    rings = []
    for i, q in enumerate(line):
        a, b = line[max(i - 1, 0)], line[min(i + 1, len(line) - 1)]
        t = Vector((b.x - a.x, 0, b.y - a.y)).normalized()
        up = Vector((0, 0, 1)) - t.z * t
        up.normalize()
        across = t.cross(up)
        c, w = Vector((q.x, 0, q.y)), q.z
        rings.append([bm.verts.new(c + w * math.cos(a_) * up + w * THIN * math.sin(a_) * across)
                      for a_ in (2 * math.pi * k / segs for k in range(segs))])
    for ra, rb in zip(rings, rings[1:]):
        for k in range(segs):
            bm.faces.new((ra[k], ra[(k + 1) % segs], rb[(k + 1) % segs], rb[k]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    bm.normal_update()
    bmesh.ops.transform(bm, matrix=frame, verts=bm.verts)
    blade = mesh(U, name + '_blade', bm, [M['blade']])
    core_pts = [(q.x, 0.0, q.y) for q in line[:-4:3]]
    core = geo.tube(name + '_core', [U.p(frame @ Vector(p)) for p in core_pts], U.s(0.11), U.s(0.04), M['blade_core'],
                    segs=10, flat=1.9, up=tuple((frame.to_3x3() @ Vector((0, 0, 1))).normalized()), steps=4, power=1.2)
    return [blade, core]


def sabre(sk, M, frame=None, name='sabre'):
    """The sabre placed by `frame` (a 4x4 matrix, base su: the sabre's frame in the model's), on the skeleton `sk`'s
    units; returns its objects (not yet hung on a joint)."""
    U = sk.u
    frame = frame or Matrix.Identity(4)
    hilt = geo.limb(name + '_grip', U.p(frame @ Vector(POMMEL)), U.p(frame @ Vector((-0.05, 0, 0))), U.s(0.28),
                    U.s(0.28), M['gun_dark'], segs=14)
    pommel = field(U, name + '_pommel', [ell(POMMEL, (0.32, 0.32, 0.32))], res=0.04)
    guard = field(U, name + '_guard', [ell((0.0, 0, 0), (0.08, 0.44, 0.44))], res=0.03)
    for bm in (pommel, guard):
        bmesh.ops.transform(bm, matrix=frame, verts=bm.verts)
    out = [hilt, mesh(U, name + '_pommel', pommel, [M['gun']]), mesh(U, name + '_guard', guard, [M['gun']])]
    return out + blade_mesh(U, M, frame, name)


def build(sk, M):
    """For the live runner: the sabre in its own frame at the model's origin, on the skeleton's part."""
    objs = sabre(sk, M)
    for o in objs:
        o.parent = sk.part
    return objs
