"""The Colonist's helmet (component): the closed pearl helmet over the head, built of plates. A dome, its brow
plate coming down to a point between the eyes, over a dark visor recessed under it. The two glowing eyes behind the
visor, each lighting it blue around itself. The grey-blue snout below the visor, framed by pearl cheek guards that
close to a hard jaw. An ear-shaped fin at each temple. A seam ridge over the crown and down the back to the rim
above the nape. Every Colonist soldier wears it (the Legionnaire, the Slinger).

Look: the views the user approved on 2026-12-18 (assets.md > The Colonist's views approved), measured on a half-su
grid laid over them in the model's frame (base su, the figure 35 tall), and checked against the Fable review's
measures:
- The dome's top is at 35.0, 1.6 su each side at 33.5. From the side it runs from 1.8 behind the head's axis.
- The forehead and the brow, from the side: front-most at 2.27 (z 34), 2.54 (33.5), 2.72 (33.0), 2.83 (32.75); the
  model is within 0.05 of these. In plan, at z 33, the brow is blunter than the prow below it (0.47 each side 0.15
  behind its tip, 1.19 at 0.9); the model is about 0.1 wider.
- The face is a prow at the eyes: two panes meeting at x 2.8 in front, running back to x 1.0 at 1.4 each side, so the
  eyes, at 0.65 each side and z 32.2, sit about 0.9 su behind the brow's tip. The panes run from the jaw up to the
  brow plate's lower edge, 0.12 above the visor's top and falling past its tip toward the fin; above it the forehead
  is round.
- The visor: its top a V from 32.38 between the eyes to 32.62 at 1.15 each side; its bottom rising from the snout's
  chevron (0.45, 31.63) to meet the top in a rounded tip at 1.28 each side, z 32.5. It is set back 0.15 under the
  brow, the cheek guards and the temples.
- The snout stands proud below the visor, as far forward as the brow: its top a chevron peaking at 31.92; its sides
  0.53 each side, rounding to a chin 0.2 each side at 30.3; its front 2.75 at z 31.75, 2.44 at 30.5.
- The cheek guards narrow to the jaw, 0.5 + 0.7 (z - 30.4) each side.
- The underside is cut away and closed in flat dark caps: along the jaw line, rising from the chin (2.3, 30.22) at 0.6
  su per su; flat at 31.5 under the head, where the neck goes in; rising to the back behind x -0.94, 0.77 su per su.
- The fins are teardrop plates on the shell's sides, their round lobe at the top rear (-0.2, 32.85), tapering to a
  point toward the visor's tip (0.7, 31.72), tilted about 50 degrees.
- The eyes glow on the visor in two flat discs, a wide dim ring (0.6 by 0.42) and a brighter core (0.36 by 0.26).
- A seam ridge runs from just forward of the crown over it and down the back to the rim, sunk a little into the shell.
- Departure: from the side the visor's tip stops at x 1.15, where the side views have it at about 0.75, touching the
  fin; it closes on the prow's panes, which keeps the front view's width. The side views draw the visor taller
  than the front view does; the model follows the front.

How: the forms are metaballs. The prow, the jaw and the muzzle are clamped flat, each along one axis only, so a
crease stays a crease. The visor's and the snout's edges are sliced along the views' lines, so they are clean
lines; the visor is then extruded inward, toward the head's axis, so it is set back behind matte walls. The
underside is cut by an exact boolean, its caps flat.

All of it hangs on the `head` joint. Places in base su at the biped's rest pose: front +X, the figure's left +Y.
"""
import math

import bmesh
from mathutils import Vector

from kit import geo
from kit.components.forms import (ell, field, mesh, offset_region, paint, ramp, side_prism, slice_line, subtract,
                                  surface)

PEARL, VISOR, SNOUT, RIM = 0, 1, 2, 3     # RIM: the walls of the recesses and the underside, matte dark
RES = 0.06               # a finer surface than the body's: the head is small and seen close in the views
VISOR_DEPTH = 0.15       # su the visor is set back under the brow, the cheek guards and the temples
LIP = 0.12               # the brow's lip over the visor: the prow's panes end this far above the visor's top


# The visor's edges as drawn on the front view, [(|y|, z), ...]: its top, the brow's lower edge, a V to the point
# between the eyes; its bottom at the sides, rising to meet the top in a rounded tip. Between the eyes its bottom is
# the snout's chevron. The prow carries them back, so from the side the visor is a wedge pointing to the temple.
VISOR_TOP = [(0.0, 32.38), (0.25, 32.40), (0.7, 32.52), (1.15, 32.62), (1.28, 32.50)]
VISOR_BOTTOM = [(0.45, 31.63), (1.15, 32.28), (1.28, 32.50)]
CHEVRON = [(0.0, 31.92), (0.15, 31.90), (0.45, 31.63)]
# The snout's sides, [(z, |y|), ...] from its rounded chin up to the chevron's ends.
SNOUT_SIDE = [(30.3, 0.2), (30.75, 0.45), (31.0, 0.53), (31.5, 0.53), (31.63, 0.45)]
# The brow plate's lower edge: over the visor's top, then down past its tip towards the fin (the side views).
LIP_LINE = [(y, z + LIP) for y, z in VISOR_TOP[:-1]] + [(1.28, 32.62), (1.6, 32.2)]


# The underside (the side views): the jaw line, rising back from the chin, z = 30.22 + 0.6 (2.3 - x); flat under the
# head at 31.5, where the neck goes in; the rim behind it rising to the back, 0.77 su per su.
def under_z(x):
    if x >= 0.17:
        return 30.22 + 0.6 * (2.3 - x)
    return 31.5 if x >= -0.94 else 31.5 + 0.77 * (-0.94 - x)


UNDER = [(6.0, under_z(6.0)), (2.3 - 1.28 / 0.6, 31.5), (-0.94, 31.5), (-3.0, under_z(-3.0)), (-6.0, under_z(-3.0)),
         (-6.0, 26.0), (6.0, 26.0)]


def _front(c):
    return c.x > 0.45


def shell_elems():
    """The shell's forms before the face is clamped flat: the dome; the forehead and the brow, reaching forward to the
    brow's lip; the face round the visor, out past the prow's panes; the cheek guards below it; the snout, a beak."""
    return [
        ell((0.2, 0, 33.05), (2.1, 1.72, 1.95)),          # the dome
        ell((1.0, 0, 33.8), (0.95, 1.0, 0.7)),            # the forehead
        ell((1.1, 0, 33.0), (1.3, 0.95, 0.8)),            # the brow
        ell((1.5, 0, 32.1), (1.5, 1.5, 0.9)),             # the face round the visor
        ell((1.2, 0, 31.25), (0.95, 1.35, 0.95)),         # the cheek guards
        ell((2.3, 0, 31.2), (0.55, 0.55, 0.9), (0, -12, 0)),   # the snout
    ]


# The face is a prow, a V in plan: two flat panes meeting at the front (x 2.8 at y 0), running back to the temples
# (x 1.0 at 1.4 each side), so the eyes at 0.65 each side sit 0.9 su behind the brow's tip (the side views). It runs
# from the jaw up to the brow's lip over the visor; above that the forehead is round.
PROW_TIP, PROW_SIDE = (2.8, 0.0), (1.0, 1.4)


def muzzle_x(c):
    """Below the visor the snout stands forward to the muzzle (the side views): 2.75 at z 31.75, 2.44 at 30.5."""
    return 2.5 + 0.25 * (c.z - 30.75)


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


def _in_prow(c):
    """Up to the brow's lip over the visor, and fading out over a little above it, so the brow's edge is a slope and
    not a shelf; above the jaw (fading in from 30.8 to 31.3)."""
    return c.x > 0.0 and c.z <= ramp(abs(c.y), LIP_LINE) + LIP_FADE


def _prow_weight(c):
    return ramp(c.z, [(30.8, 0.0), (31.3, 1.0)]) * ramp(c.z - ramp(abs(c.y), LIP_LINE), [(0.0, 1.0), (LIP_FADE, 0.0)])


LIP_FADE = 0.25

# The cheek guards narrow to the jaw (the front view): |y| <= 0.5 + 0.7 (z - 30.4).
def jaw_y(c):
    return max(0.05, 0.5 + 0.7 * (c.z - 30.4))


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
    upper = ramp(ay, CHEVRON) if ay < CHEVRON[-1][0] else ramp(ay, VISOR_BOTTOM)
    if c.x > 1.2 and c.z < upper and ay < ramp(c.z, SNOUT_SIDE):
        return SNOUT
    return PEARL


def _seam(hit):
    """Points of the seam ridge, sunk a little into the shell: from just forward of the crown, over it and down the
    back to the rim; its first point under the surface, so it starts flush."""
    pts = []
    for k in range(27):
        phi = math.radians(-9.0 + k * 6.5)                   # from 0.3 su forward of the crown round to the back
        d = Vector((-math.sin(phi), 0.0, math.cos(phi)))
        p, _ = hit(Vector((0.2, 0.0, 33.05)) + d * 6.0, -d)
        if p is not None and p.z > under_z(p.x) + 0.08:
            pts.append(p - d * (0.06 if not pts else 0.02))
    return pts


def _cut_under(bm):
    """Cut the underside away (UNDER, a wedge below the jaw line and the flat), closed by flat dark caps."""
    subtract(bm, side_prism(UNDER, slot=RIM))


def _disc(centre, nrm, a, b, segs=24):
    """A flat elliptic disc (a decal) at `centre` facing `nrm`: `a` su along the surface horizontally, `b` up it."""
    u = nrm.cross(Vector((0, 0, 1))).normalized()
    v = u.cross(nrm).normalized()
    bm = bmesh.new()
    ring = [bm.verts.new(centre + u * a * math.cos(t) + v * b * math.sin(t))
            for t in (2 * math.pi * k / segs for k in range(segs))]
    f = bm.faces.new(ring)
    f.normal_update()
    if f.normal.dot(nrm) < 0:
        f.normal_flip()
    return bm


def _fin(s, hit):
    """A fin: a teardrop plate on the shell's side, its rounded lobe at the top rear, tapering to a point at the lower
    front (the views: x -0.75 to 0.8, z 31.6 to 33.0, about 1.7 long at 50 degrees, the head's widest point from the
    front)."""
    out = []
    chain = [((-0.2, 32.85), 0.38), ((0.25, 32.28), 0.25), ((0.7, 31.72), 0.12)]
    for i in range(len(chain) - 1):
        ((x0, z0), r0), ((x1, z1), r1) = chain[i], chain[i + 1]
        for t in ((0.0, 0.25, 0.5, 0.75) if i < len(chain) - 2 else (0.0, 0.25, 0.5, 0.75, 1.0)):
            x, z, r = x0 + (x1 - x0) * t, z0 + (z1 - z0) * t, r0 + (r1 - r0) * t
            p, _ = hit((x, s * 5.0, z), (0, -s, 0))
            out.append(ell((x, p.y + s * 0.05, z), (r * 1.1, 0.07, r), (0, 52, 0)))
    return out


def build(sk, M):
    """The helmet on the skeleton `sk` (rest pose), hung on the `head` joint; returns its meshes."""
    U = sk.u
    out = []

    def put(name, bm, mats, flat=(), smooth=True):
        o = mesh(U, name, bm, mats, flat=flat, smooth=smooth)
        sk.attach(o, 'head')
        out.append(o)
        return o

    shell = field(U, 'helmet', shell_elems(), res=RES)
    for s in (1, -1):
        slice_line(shell, LIP_LINE, s, lambda c: c.x > 0.0)      # the lip's edge, so the panes end on a clean line
    clamp(shell, 0, prow_x, _in_prow, _prow_weight)
    clamp(shell, 1, jaw_y, lambda c: c.z < 32.0)
    clamp(shell, 0, muzzle_x, lambda c: c.x > 1.2 and c.z < 32.0)
    for s in (1, -1):
        for line in (VISOR_TOP, VISOR_BOTTOM, CHEVRON):
            slice_line(shell, line, s, _front)
        slice_line(shell, [(y, z) for z, y in SNOUT_SIDE], s, _front)
    # the slices' slivers; no remove_doubles: the clamp lays layers of the side wall onto one pane, and welding
    # those would join unconnected faces
    bmesh.ops.dissolve_degenerate(shell, dist=0.004, edges=shell.edges)
    paint(shell, paint_shell)
    _cut_under(shell)                                         # after the paint: its caps keep their dark slot
    offset_region(shell, [f for f in shell.faces if f.material_index == VISOR], -VISOR_DEPTH, axis=(0.2, 0.0),
                  wall=RIM)
    hit = surface(shell)
    seam = _seam(hit)
    put('helmet', shell, [M['pearl'], M['visor_glass'], M['snout'], M['visor_rim']], flat=(VISOR, RIM))
    o = geo.tube('helmet_seam', [U.p(q) for q in seam], U.s(0.05), U.s(0.05), M['pearl'], segs=8, up=(0.0, 1.0, 0.0))
    sk.attach(o, 'head')
    out.append(o)

    for side, s in (('l', 1), ('r', -1)):
        put(f'fin_{side}', field(U, 'fin_' + side, _fin(s, hit), res=0.03), [M['pearl']])
        p, nrm = hit((9.0, s * 0.65, 32.22), (-1, 0, 0))    # the eye on the visor, 0.9 su behind the brow's tip
        rot = (0, -math.degrees(math.asin(max(-1.0, min(1.0, nrm.z)))), math.degrees(math.atan2(nrm.y, nrm.x)))
        put(f'eye_{side}', field(U, 'eye_' + side, [ell(p - nrm * 0.03, (0.06, 0.17, 0.11), rot)], res=0.025),
            [M['eyes']])
        put(f'eye_ring_{side}', _disc(p + nrm * 0.004, nrm, 0.60, 0.42), [M['eye_ring']], smooth=False)
        put(f'eye_glow_{side}', _disc(p + nrm * 0.008, nrm, 0.36, 0.26), [M['eye_glow']], smooth=False)
    return out
