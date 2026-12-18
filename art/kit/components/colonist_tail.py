"""The Colonist's tail (component): slim, tapering, the grey-blue scaled skin of the neck, from a pearl collar at the
base of the spine, just above the seat. Every Colonist has it.

Look: the views the user approved on 2026-12-18 (assets.md > The Colonist's views approved), with the user's earlier
words (insights.md > The Colonists' heads and tails, Where the tail starts): slim and tapering ("the tail is too
thick"), arcing out and curving down to a thin tip just off the ground. Its root is where the approved back view puts
it, in a thin pearl ring at the point of the band round the hips (z 19.7, higher than the old kit's 15.6: the views
came later and govern); seen from the side no pearl shows there. Its line, measured on the views (base su): from the
root it drops behind the right thigh, leaves it at about knee height going out to the right and back, and comes down
outside the right foot, its tip at about 8.2 su to the right and 7.2 behind, 0.7 su up. The front view governs where
the lower half lies (the back view has it 0.8 to 1.2 su less far right). Seen from above it is nearly straight on the
diagonal, where the top view draws an arc: the side and back views fix it. About 1.0 su thick seen from the side,
1.6 across from behind.

Animation: the tip clears the ground at the idle. The run's lowered hips would need it lifted about 5.5 degrees per
su of drop about the axis (-0.83, 0.55, 0), which swings the whole rigid tail's tip about 2 su out twice a stride; a
small swing (about 3 degrees per su) is the better trade, the tip sinking under half a pixel at the lowest frames. In
the run's first frames the trailing right thigh comes close to the tail's upper part: check it at native size.

The tube hangs on its own `tail` joint at the root (a child of the pelvis), so a run can swing it; the collar is part
of the suit's band round the hips and hangs on the pelvis. Places in base su at the biped's rest pose: front +X, the
figure's left +Y.
"""
from kit import geo
import math

import bmesh
from mathutils import Vector

from kit.components.forms import ell, field, mesh

ROOT = (-1.6, 0.0, 19.7)             # inside the body, in the pearl ring at the point of the band round the hips
PATH = [ROOT, (-2.3, -0.15, 19.0), (-2.95, -0.5, 17.4), (-3.9, -1.5, 14.6), (-4.85, -3.1, 12.3), (-6.2, -5.4, 10.0),
        (-7.3, -7.3, 8.0), (-7.85, -8.4, 6.0), (-7.95, -8.8, 4.0), (-7.6, -8.6, 2.2), (-7.2, -8.2, 0.7)]
RADIUS = (0.68, 0.22)                 # at the root and at the tip, seen from the side
FLAT = 1.35                           # and 1.35 times as wide across it (the back view's 1.6 to 1.8 su)
RING = ((-1.75, 0.0, 19.6), 0.95, 0.16)   # the pearl ring round the root (the back view): centre, radius, its tube's
JOINTS = [('tail', ROOT, 'pelvis')]  # the extra joint the tail needs on the biped's skeleton


def ring_mesh(segs=32, sides=10):
    """The ring round the root, square to the tail's first run: a torus, BMesh in base su."""
    (cx, cy, cz), rad, tube = RING
    c = Vector((cx, cy, cz))
    n = (Vector(PATH[1]) - Vector(PATH[0])).normalized()
    u = n.cross(Vector((0, 1, 0))).normalized()
    v = n.cross(u).normalized()
    bm = bmesh.new()
    rings = []
    for i in range(segs):
        t = 2 * math.pi * i / segs
        d = math.cos(t) * u + math.sin(t) * v                  # outward in the ring's plane
        rings.append([bm.verts.new(c + d * (rad + tube * math.cos(a)) + n * tube * math.sin(a))
                      for a in (2 * math.pi * k / sides for k in range(sides))])
    for i in range(segs):
        ra, rb = rings[i], rings[(i + 1) % segs]
        for k in range(sides):
            bm.faces.new((ra[k], rb[k], rb[(k + 1) % sides], ra[(k + 1) % sides]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def build(sk, M):
    """The tail on the skeleton `sk` (rest pose; it needs the joint in JOINTS); returns its meshes."""
    U = sk.u
    # The section's frame keeps one reference, forward (+X), which the tail never runs along: with the default (up)
    # the rings spun round the hook near the tip and sheared the faces.
    tube = geo.tube('tail', [U.p(q) for q in PATH], U.s(RADIUS[0]), U.s(RADIUS[1]), M['skin'], segs=16, steps=6,
                    power=0.8, flat=FLAT, up=(1.0, 0.0, 0.0))
    sk.attach(tube, 'tail')
    r = RADIUS[1] * 1.15
    tip = mesh(U, 'tail_tip', field(U, 'tail_tip', [ell(PATH[-1], (r, r * FLAT, r))], res=0.05), [M['skin']])
    sk.attach(tip, 'tail')
    collar = mesh(U, 'tail_collar', ring_mesh(), [M['pearl']])
    sk.attach(collar, 'pelvis')
    return [tube, tip, collar]
