"""The Colonist's helmet (component): the closed pearl helmet over the head, built of plates. A dome, its brow
plate coming down to a point between the eyes, over a dark visor recessed under it. The two glowing eyes behind the
visor, each lighting it blue around itself. The grey-blue snout below the visor, framed by pearl cheek guards that
close to a hard jaw. An ear-shaped fin at each temple. A seam ridge over the crown and down the back to the rim
above the nape. Every Colonist soldier wears it (the Legionnaire, the Slinger).

Look: the views the user approved on 2026-12-18 (assets.md > The Colonist's views approved), measured on a half-su
grid laid over them in the model's frame (base su, the figure 35 tall):
- The dome's top is at 35.0, 1.6 su each side at 33.5. From the side it runs from 1.8 behind the head's axis.
- The face is a prow at the eyes: two panes meeting at x 2.8 in front, running back to x 1.0 at 1.4 each side. So
  the eyes, at 0.65 each side and z 32.2, sit about 0.9 su behind the brow's tip.
- The visor is 1.28 su each side. Its top is at 32.6 at the sides, dipping to a point at 32.37 under the brow. Its
  bottom is about 32.05 at the sides. It is set back 0.15 under the brow, the cheek guards and the temples.
- The snout's top is a chevron peaking at 31.92. It narrows from 0.65 each side to a muzzle 0.3 each side at 30.2.
  Below the visor the face slopes back to it.
- The cheek guards narrow to the jaw, 0.5 + 0.7 (z - 30.4) each side. They are cut flat along the jaw line, which
  rises from the muzzle (2.1, 30.35) back to (-0.3, 31.75).
- The fins are thin ear plates, 2.0 long, tilted 44 degrees, centred near (-0.45, 1.64, 32.58).
- The back stops at a flat rim at 31.75 above the nape, where the neck shows. A seam ridge runs over the crown and
  down the back to it.
- Departure: from the side the visor's tip stops at x 0.9, where the view has it at 0.5. It closes on the prow's
  panes, which keeps the front view's width; it would have to wrap round the temple to reach 0.5.

How: the forms are metaballs. The prow, the jaw and the muzzle are clamped flat, each along one axis only, so a
crease stays a crease. The visor's and the snout's edges are sliced along the views' lines, so they are clean
lines. The two are then extruded inward, toward the head's axis, so each is set back behind matte walls.

All of it hangs on the `head` joint. Places in base su at the biped's rest pose: front +X, the figure's left +Y.
"""
import math

import bmesh
from mathutils import Vector

from kit import geo
from kit.components.forms import ell, field, mesh, offset_region, paint, ramp, slice_line, surface, trim

PEARL, VISOR, SNOUT, RIM = 0, 1, 2, 3     # RIM: the walls of the recesses, matte
RES = 0.06               # a finer surface than the body's: the head is small and seen close in the views
VISOR_DEPTH = 0.15       # su the visor is set back under the brow and the temple plates: the brow's ledge
SNOUT_DEPTH = 0.06       # and the snout under the cheek guards


# The visor's edges as drawn on the front view, [(|y|, z), ...]: its top, the brow's lower edge, a V to the point
# between the eyes; its bottom at the sides, meeting the top at the temple. Between the eyes its bottom is the
# snout's chevron. The prow carries them back, so from the side the visor is a wedge pointing to the temple.
VISOR_TOP = [(0.0, 32.37), (0.3, 32.45), (1.28, 32.6), (1.45, 32.66)]
VISOR_BOTTOM = [(0.62, 31.73), (1.28, 32.05), (1.45, 32.66)]
# The snout: its top a chevron, z = 31.92 - 0.3 |y|; its sides narrowing to the muzzle, |y| = 0.3 + 0.23 (z - 30.2).
CHEVRON = [(0.0, 31.92), (0.62, 31.73)]
SNOUT_SIDE = [(0.3, 30.2), (0.652, 31.73)]
# The lower edge: the cheek guards' jaw line, rising back from the muzzle (side view), and the back's rim.
JAW = ((2.1, 0.0, 30.35), (-0.3, 0.0, 31.75))
NAPE_RIM = 31.75


def _front(c):
    return c.x > 0.45


def shell_elems():
    """The shell's forms before the prow is pressed flat: the dome; the brow; the face round the visor, out past the
    prow's planes; the cheek guards, a broad block below the visor standing forward of its sides; the snout, a beak
    between them."""
    return [
        ell((0.2, 0, 33.05), (2.1, 1.72, 1.95)),          # the dome
        ell((1.7, 0, 32.72), (1.42, 1.45, 0.55)),         # the brow
        ell((1.5, 0, 32.1), (1.5, 1.5, 0.9)),             # the face round the visor
        ell((1.2, 0, 31.25), (0.95, 1.35, 0.95)),         # the cheek guards
        ell((2.0, 0, 31.2), (0.5, 0.5, 0.85), (0, -12, 0)),   # the snout
    ]


# The face is a prow, a V in plan: two flat panes meeting at the front (x 2.85 at y 0), running back to the temples
# (x 1.0 at 1.4 each side), so the eyes at 0.65 each side sit 0.9 su behind the brow's tip (the side views).
PROW_TIP, PROW_SIDE = (2.8, 0.0), (1.0, 1.4)
# Below the visor the face slopes back to the muzzle (the side view): x <= 2.45 + 0.2 (z - 31.6).
def muzzle_x(c):
    return 2.45 + 0.2 * (c.z - 31.6)


def prow_x(c):
    """The prow's panes: x at the point's |y|."""
    return PROW_TIP[0] + (PROW_SIDE[0] - PROW_TIP[0]) * abs(c.y) / PROW_SIDE[1]


def clamp(bm, axis, limit, where, weight=lambda c: 1.0):
    """Bring the vertices `where` accepts no further out along `axis` (0: x, 1: |y|) than `limit(c)`, by `weight`
    (1: onto it): a flat pane. Only that coordinate moves, so a crease where two panes meet stays where it is (a
    press along a pane's normal would carry vertices across it and fold the faces)."""
    for v in bm.verts:
        c = v.co
        if not where(c):
            continue
        lim = limit(c)
        if axis == 0 and c.x > lim:
            c.x -= (c.x - lim) * weight(c)
        elif axis == 1 and abs(c.y) > lim:
            c.y -= math.copysign((abs(c.y) - lim) * weight(c), c.y)


# The prow is the eye band's: full from the visor's foot to just above it, fading out over the cheek guards below
# and over the brow above.
PROW_Z = (31.2, 31.8, 32.95, 33.4)


# The cheek guards narrow to the jaw (the front view): |y| <= 0.5 + 0.7 (z - 30.4).
def jaw_y(c):
    return max(0.05, 0.5 + 0.7 * (c.z - 30.4))


def _prow_weight(c):
    return ramp(c.z, [(PROW_Z[0], 0.0), (PROW_Z[1], 1.0), (PROW_Z[2], 1.0), (PROW_Z[3], 0.0)])


def paint_shell(c, n):
    ay = abs(c.y)
    if not _front(c) or n.x < -0.3 or ay > VISOR_TOP[-1][0]:
        return PEARL
    if c.z < ramp(ay, VISOR_TOP):
        if ay > CHEVRON[-1][0]:
            if c.z > ramp(ay, VISOR_BOTTOM):
                return VISOR
        elif c.z > ramp(ay, CHEVRON):
            return VISOR
        elif ay < ramp(c.z, [(z, y) for y, z in SNOUT_SIDE]):
            return SNOUT
    return PEARL


def _seam(hit):
    """Points of the seam ridge on the shell: over the crown from above the brow, down the back to the rim."""
    pts = []
    for k in range(25):
        phi = math.radians(k * 6.5)                          # from the crown round to the back
        d = Vector((-math.sin(phi), 0.0, math.cos(phi)))
        p, _ = hit(Vector((0.2, 0.0, 33.05)) + d * 6.0, -d)
        if p is not None and p.z > 31.75:
            pts.append(p)
    return pts


def build(sk, M):
    """The helmet on the skeleton `sk` (rest pose), hung on the `head` joint; returns its meshes."""
    U = sk.u
    out = []

    def put(name, bm, mats, flat=()):
        o = mesh(U, name, bm, mats, flat=flat)
        sk.attach(o, 'head')
        out.append(o)
        return o

    shell = field(U, 'helmet', shell_elems(), res=RES)
    clamp(shell, 0, prow_x, lambda c: c.x > 0.6 and PROW_Z[0] < c.z < PROW_Z[-1], _prow_weight)
    clamp(shell, 1, jaw_y, lambda c: c.z < 32.0)
    clamp(shell, 0, muzzle_x, lambda c: c.x > 1.2 and c.z < 32.0)
    (jx, _, jz), (rx, _, rz) = JAW
    trim(shell, (jx, 0.0, jz), (jz - rz, 0.0, -(jx - rx)), where=lambda c: c.x > rx)    # the jaw line, cut flat
    trim(shell, (0.0, 0.0, NAPE_RIM), (0.0, 0.0, -1.0), where=lambda c: c.x <= rx)           # the rim above the nape
    for s in (1, -1):
        for line in (VISOR_TOP, VISOR_BOTTOM, CHEVRON, SNOUT_SIDE):
            slice_line(shell, line, s, _front)
    paint(shell, paint_shell)
    for slot, depth in ((VISOR, VISOR_DEPTH), (SNOUT, SNOUT_DEPTH)):
        offset_region(shell, [f for f in shell.faces if f.material_index == slot], -depth, axis=(0.2, 0.0),
                      wall=RIM)
    hit = surface(shell)
    seam = _seam(hit)
    put('helmet', shell, [M['pearl'], M['visor'], M['snout'], M['visor_rim']], flat=(VISOR, RIM))
    o = geo.tube('helmet_seam', [U.p(q) for q in seam], U.s(0.05), U.s(0.05), M['pearl'], segs=8, up=(0.0, 1.0, 0.0))
    sk.attach(o, 'head')
    out.append(o)

    for side, s in (('l', 1), ('r', -1)):
        put(f'fin_{side}', field(U, 'fin_' + side, [ell((-0.45, s * 1.64, 32.58), (1.0, 0.09, 0.44), (0, 44, -s * 6))],
                                 res=0.03), [M['pearl']])
        p, nrm = hit((9.0, s * 0.65, 32.2), (-1, 0, 0))     # the eye on the visor, 0.9 su behind the brow's tip
        rot = (0, -math.degrees(math.asin(max(-1.0, min(1.0, nrm.z)))), math.degrees(math.atan2(nrm.y, nrm.x)))
        put(f'eye_{side}', field(U, 'eye_' + side, [ell(p - nrm * 0.03, (0.06, 0.17, 0.11), rot)], res=0.025),
            [M['eyes']])
        for k, (r, back) in enumerate(((0.38, 0.012), (0.24, 0.008))):    # the glow: a wide dim disc, a brighter one
            put(f'eye_halo{k}_{side}', field(U, f'eye_halo{k}_' + side, [ell(p - nrm * back, (0.02, r, r * 0.72), rot)],
                                             res=0.025), [M['eye_ring'] if k == 0 else M['eye_glow']])
    return out
