"""The Colonist's sabre (component): the Legionnaire's two-handed energy sabre.

Look: the seven views the user approved on 2026-12-18 (assets.md > The Colonist's views approved): a long dark hilt
with a ball pommel and a small disc guard, and a curved blade of violet light with a brighter core, slim, rising in
one smooth curve to a point. Measured on the side view (the whole sabre 17.0 su): the blade 12.6 su from the guard,
straight for its first third, then curving up to its tip 3.0 su above the hilt's line; about 0.8 su wide at the
guard, 0.9 at two thirds of its length, narrowing to the point in one curve; the grip 0.56 across, 3.85 long, the
pommel a ball 0.72 across at its end, the guard a disc 1.32 across (2.3 times the grip in every view) and 0.36
thick, guard and pommel a light steel. The white of its
core runs along the convex cutting edge, a third of the blade's width, and the last 1.4 su are white.

The sabre's own frame: origin at the guard, +X along the hilt toward the tip, +Z the side the blade curves to, +Y
across its flat; base su. The approved top view shows the blade's flat as the side view does, which one blade
cannot; the side view governs, and the blade is made thick enough (0.4 su at most, half its width) to read from
above and end on, where the views show it broad. FISTS are where the two fists close on the hilt (the leading one under the guard).
"""
import math

import bmesh
from mathutils import Matrix, Vector

from kit import geo
from kit.components.forms import ell, field, mesh

HILT_LEN = 3.85
POMMEL = (-HILT_LEN, 0.0, 0.0)
POMMEL_BALL = (-4.05, 0.0, 0.0)                    # the pommel's centre, just past the hilt's end
FISTS = ((-0.85, 0.0, 0.0), (-2.5, 0.0, 0.0))      # the leading fist under the guard, the other below it
# The blade's middle line (x, z) and half its width there, measured on the side view.
BLADE = [(0.0, -0.02, 0.40), (0.84, -0.02, 0.41), (4.2, 0.06, 0.44), (5.88, 0.25, 0.45), (7.56, 0.56, 0.45),
         (9.24, 1.01, 0.43), (10.92, 1.67, 0.35), (11.76, 2.19, 0.28), (12.2, 2.58, 0.16), (12.6, 3.04, 0.02)]
THIN = 0.45                                         # the blade's thickness over its width (below)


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


EDGE = 75.0                                         # degrees round the convex edge its white runs on both flats
WHITE_TIP = 11.2                                    # past here the whole blade is white (the views)


def blade_mesh(U, M, frame, name='sabre', segs=16, thin=THIN):
    """The blade, an edged lens in section whose width follows BLADE; the white of its core runs along the convex
    (lower) cutting edge to the tip, painted on the blade's own faces (a light material shows only its surface)."""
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
        rings.append([bm.verts.new(c + w * math.cos(a_) * up + w * thin * math.sin(a_) * across)
                      for a_ in (2 * math.pi * k / segs for k in range(segs))])
    for i, (ra, rb) in enumerate(zip(rings, rings[1:])):
        for k in range(segs):
            f = bm.faces.new((ra[k], ra[(k + 1) % segs], rb[(k + 1) % segs], rb[k]))
            mid = math.degrees(2 * math.pi * (k + 0.5) / segs)       # 0 the concave edge, 180 the convex one
            f.material_index = 1 if abs(mid - 180.0) < EDGE or line[i].x > WHITE_TIP else 0
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    bm.normal_update()
    bmesh.ops.transform(bm, matrix=frame, verts=bm.verts)
    return [mesh(U, name + '_blade', bm, [M['sabre_blade'], M['blade_core']])]


def sabre(sk, M, frame=None, name='sabre', thin=THIN):
    """The sabre placed by `frame` (a 4x4 matrix, base su: the sabre's frame in the model's), on the skeleton `sk`'s
    units; returns its objects (not yet hung on a joint)."""
    U = sk.u
    frame = frame or Matrix.Identity(4)
    hilt = geo.limb(name + '_grip', U.p(frame @ Vector(POMMEL)), U.p(frame @ Vector((-0.05, 0, 0))), U.s(0.28),
                    U.s(0.28), M['gun_dark'], segs=14)
    for p in hilt.data.polygons:
        p.use_smooth = p.loop_total == 4        # its side smooth, its end caps flat (a cylinder, not a taper)
    pommel = field(U, name + '_pommel', [ell(POMMEL_BALL, (0.36, 0.36, 0.36))], res=0.04)
    guard = field(U, name + '_guard', [ell((0.0, 0, 0), (0.18, 0.66, 0.66))], res=0.03)
    for bm in (pommel, guard):
        bmesh.ops.transform(bm, matrix=frame, verts=bm.verts)
    out = [hilt, mesh(U, name + '_pommel', pommel, [M['sabre_steel']]), mesh(U, name + '_guard', guard, [M['sabre_steel']])]
    return out + blade_mesh(U, M, frame, name, thin=thin)


def build(sk, M):
    """For the live runner: the sabre in its own frame at the model's origin, on the skeleton's part."""
    objs = sabre(sk, M)
    for o in objs:
        o.parent = sk.part
    return objs
