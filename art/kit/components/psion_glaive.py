"""The Psion's glaive (component): his one weapon, a long staff with a curved blade of light.

Look: the seven views the user approved on 2026-12-18 (views/psion/glaive_final: side, otherside, top, front, back,
threequarter, and the crop of the chosen painting L3-N-PS22). A long, straight, dark violet shaft; at the butt a
pearl cap, a bullet-shaped dome with two ring lines on a sleeve, and a pearl collar ring just above it; at the head a
pearl socket (two beads, a waist, a trumpet flare) opening into a round guard: a disc with a rim band, cupped toward
the blade, two terraces on its face round the blade's root (the front view); a long, slim, single-edged blade of
light, straight off the guard and curving up to its point, glowing pale violet: white along its convex, lower cutting
edge with a paler band beside it, the white widening over the tip, its back near-white seen from above and a violet
line seen from the side (the top and side views). The fittings are the faction's pearl (M['pearl']: in the unit the
Psion's satin pearl, psion_materials; the views' violet on the guard is the painting's glow spilling onto it, and the
blade's lights light nothing), the shaft its own dark violet; the blade's lights are fixed colours (`glow_material`,
`light_material`).

Which views govern (the user's notes at approval): the side views fix the shape, the top view the blade's
thickness; the blade's length follows the concept painting and the brief (below). The front view looks along the
blade's cutting edge (from the blade's end, about 35 degrees below the shaft's line), not end-on, and the back view
sees the butt at an angle (near end-on, in perspective): both are matched only roughly, by oblique renders. The front
view's lighting makes the shaft look longer and bent: it is straight, as long as the side views draw it.

Measures (base su), from the side view at 56.2 px per su: the scale keeps the earlier glaive's handle (colonists.py
`glaive`: the butt 9.4 su below the right fist, the fists 7.9 apart, the socket 3.3 above the left; from the cap's
end to the guard's face 22.3 su), so the fists and the butt land where they did. The side view's profile: the butt
cap 0.84 long, its sleeve to 2.2, the collar at 2.25-2.6; the shaft from 2.5 to 20.3; the socket's beads at
20.22-20.95, its waist, its flare to 21.62; the guard's back to 21.95, its rim band to its face at 22.3, centred 0.11
above the shaft's line as both side views draw it (on the blade's middle). The blade, measured on the side view from
the guard's face to its tip at (35.66, 3.74): 1.37 su wide at the guard, 1.3 through its middle, 1.46 at its widest
(three quarters of its length), then narrowing to the point as its lower edge sweeps up.

Departures, each for a reason:
- The blade's length: the side views draw it 13.9 su along its back, the handle (butt point to socket, 20.6) 1.48
  times it; the concept painting, the brief ("about 16.5 su along its curve", "the handle about 1.25 times the blade",
  the user: "Need a higher blade to handle ratio") and the earlier glaive (16.2 su along its back) want it longer, and
  the painting governs the length (the Art Director, after the Opus review: the side views fix the blade's shape, not
  the ratio the user set before). So the blade is the view's, scaled BLADE_SCALE (1.185) in length and width about
  its base, not in thickness: 16.5 su along its back, 1.6-1.7 su wide, its tip at BLADE_TIP; the handle 1.25 times it.
- Game size (the contract's hard alpha: a native pixel is opaque where half its 4x4 block is covered, so lines under
  about 0.94 native px break into dashes): the blade is THICK 1.0 su (the top view draws about 0.56 su beside a 0.68
  shaft) and the shaft 1.0 su across (the views: 0.68; the earlier approved glaive's staff 0.92; both were 0.85 and
  0.86 until the assembled Psion's run broke them at 64 px, 2026-12-22), the fittings round the
  shaft grown with it (`_grow`: x1.27 up to the flare, easing to the guard's rim, grown to 3.0 su so the guard is
  again 1.8 times the blade's width at it, as in the side view and the painting: still the brief's small guard). At the
  game's camera, in the idle hold, the glaive then stays one piece at all 16 facings. In the top view the blade is
  about as thick as the shaft (the view: 0.8 of it).
- The top view draws the blade shorter than the side views and the butt cap longer: the side views govern lengths.
- The painting's dark ink outline and soft halo round the blade are not modelled (hard-alpha sprites).

The glaive's own frame: origin at the butt cap's end, +X along the shaft toward the blade (the shaft on the X axis),
+Z the side the blade curves toward (its back, the spine, toward +Z; its cutting edge below), +Y across the blade's
flat. For the assembly: +Z is the world vertical's part across the shaft, so the blade curves up in the plane of the
shaft and the vertical (the earlier glaive's `n`); +Y = +Z x +X. HANDS are where the fists close on the shaft in the
painting (the right fist the lower, by the butt; the left under the socket): measured along the painting's shaft at
0.48 and 0.83 of the cap-to-guard length (10.7 and 18.5 su), they match the earlier glaive's GLAIVE_FISTS (10.55 and
18.45), which are kept; the left fist (about 2 su long) stays 0.8 su clear of SOCKET.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from kit import geo
from kit import legionnaire as leg
from kit.components.forms import merge, mesh

BUTT = (0.0, 0.0, 0.0)                              # the cap's end
HANDS = ((10.55, 0.0, 0.0), (18.45, 0.0, 0.0))      # the right fist (lower, by the butt), the left (under the socket)
SOCKET = (20.22, 0.0, 0.0)                          # where the socket starts (its first bead)
GUARD_LIFT = 0.11       # the guard's centre above the shaft's line (both side views)
GUARD = (22.3, 0.0, GUARD_LIFT)                     # the middle of the guard's face, where the blade begins
BLADE_BASE = (22.3, 0.0, GUARD_LIFT)                # the blade's middle at the guard's face
BLADE_SCALE = 1.185     # the blade's length and width over the side views': 16.5 su along its back (the brief and the
                        # painting; the earlier glaive's 16.2), the handle (butt point to socket, 20.6) 1.25 times it
_TIP_VIEW = (35.66, 0.0, 3.74)                      # the tip as the side view draws it (BLADE's end)
BLADE_TIP = tuple(b + (t - b) * k for b, t, k in zip(BLADE_BASE, _TIP_VIEW, (BLADE_SCALE, 1.0, BLADE_SCALE)))
LENGTH = BLADE_TIP[0]                               # 38.13
SHAFT_R = 0.5           # 1.0 across, the Colonists' least section (the Legionnaire's blade, tail): 0.86 broke in the
                        # assembled Psion's run where the shaft stands near-vertical on screen (2026-12-22; the views: 0.68)
SHAFT = (2.5, 20.3)
GROW = SHAFT_R / 0.338  # the fittings round the shaft grow with it (the views' proportions); the guard to 3.0 su

# Lathe profiles round the X axis, (x, radius), measured on the side view, the radii as the views draw them (grown by
# `_grow` when built). The dome's two ring lines, the crease where the flare turns into the guard's back and the one
# where the back meets the rim band are small steps, so they shade as the views' lines; the guard's face is a cup
# with two terraces round the blade's root, at about 0.73 and 0.52 of its radius (the front view's two rings, sized
# round the thicker blade).
BUTT_CAP = [(0.0, 0.0), (0.02, 0.1), (0.05, 0.19), (0.12, 0.27), (0.2, 0.33), (0.27, 0.385), (0.34, 0.425),
            (0.38, 0.44), (0.39, 0.425), (0.41, 0.45), (0.48, 0.465), (0.57, 0.472), (0.58, 0.457), (0.6, 0.472),
            (0.7, 0.472), (0.77, 0.452), (0.81, 0.425), (0.84, 0.39),
            (0.88, 0.375), (2.2, 0.375), (2.24, 0.41), (2.29, 0.47), (2.34, 0.5), (2.5, 0.5), (2.55, 0.465),
            (2.59, 0.4), (2.62, 0.34), (2.63, 0.3)]
SOCKET_GUARD = [(20.22, 0.3), (20.27, 0.4), (20.32, 0.47), (20.4, 0.51), (20.5, 0.52), (20.57, 0.5), (20.62, 0.465),
                (20.66, 0.5), (20.72, 0.54), (20.82, 0.55), (20.89, 0.53), (20.95, 0.47), (21.0, 0.43),
                (21.08, 0.43), (21.18, 0.46), (21.28, 0.51), (21.4, 0.57), (21.52, 0.63), (21.62, 0.7),
                (21.63, 0.78), (21.7, 0.96), (21.8, 1.1), (21.9, 1.2), (21.95, 1.25),       # the back, a flat cone
                (21.97, 1.272), (22.02, 1.283), (22.25, 1.285), (22.29, 1.27), (22.31, 1.22),   # the rim band
                (22.31, 1.12), (22.25, 1.04), (22.2, 0.96), (22.2, 0.75),        # into the cup, its floor
                (22.25, 0.745), (22.25, 0.545), (22.29, 0.535), (22.29, 0.0)]    # the two terraces
# The blade's back (top) and cutting edge (bottom), (x, z top, z bottom), measured on the side view; both end at the
# tip. It starts inside the guard. Below x 32 both columns smoothed (two passes of a 1-2-1 filter: the measurement's
# jitter out, no point moved more than 0.021 su), so the colour bands run in smooth lines.
BLADE = [(22.1, 0.8, -0.6), (22.35, 0.81, -0.58), (22.95, 0.829, -0.525), (23.55, 0.848, -0.477),
         (24.15, 0.869, -0.438), (24.75, 0.896, -0.4), (25.35, 0.929, -0.363), (25.95, 0.969, -0.326),
         (26.55, 1.014, -0.286), (27.15, 1.067, -0.239), (27.75, 1.126, -0.187), (28.35, 1.194, -0.131),
         (28.95, 1.274, -0.067), (29.55, 1.368, 0.006), (30.15, 1.476, 0.088), (30.75, 1.599, 0.181),
         (31.35, 1.737, 0.296), (31.95, 1.892, 0.441), (32.55, 2.06, 0.61), (33.3, 2.34, 0.93), (33.6, 2.48, 1.11),
         (33.9, 2.62, 1.31), (34.2, 2.77, 1.54), (34.5, 2.94, 1.82), (34.8, 3.14, 2.16), (35.05, 3.3, 2.48),
         (35.25, 3.44, 2.78), (35.4, 3.57, 3.05), (35.52, 3.67, 3.34), (35.6, 3.73, 3.59)]
THICK = 1.0             # the blade's thickness across its flat, the least section (was 0.85: the blade seen edge-on
                        # from behind-right broke at 64 px in the assembled Psion, 2026-12-22; the top view draws about 0.56)
TAPER = 2.3             # su before the tip (the side view's) where the thickness starts to taper (the top view)
BACK = 2.2              # the section's back half a superellipse of this power: a broad, rounded back (pale from above;
                        # 3.5, squarer, made a slab of the blade up close)
EDGE = [(32.4, 38.0), (35.66, 120.0)]   # (x, degrees round the cutting edge its white runs on both flats): widening
                                        # over the last three su, eased in, until only the back's line at the tip
                                        # is violet
PALE = 30.0             # degrees more of a paler light past the white: the views' blade pales toward its edge
BACK_BAND = 40.0        # degrees either way round the back of its own light (the top view's pale back)


def materials():
    return {
        # the shaft: dark violet, a little sheen (the views: about 60-70 lit)
        'psion_glaive_shaft': geo.material('psion_glaive_shaft', '#36264a', rough=0.32, metal=0.35),
        # the blade's light: pale violet where it faces the eye, deeper violet as it turns to its outline
        # (the rim light, not deep violet: the flats seen at a glancing angle by the game's camera stay light)
        'psion_glaive_blade': leg.glow_material('psion_glaive_blade', '#d9b5f7', '#b88ef0',
                                                edges=((0.0, 0.0), (0.25, 0.45), (0.6, 1.0))),
        # the white along the cutting edge and over the tip, and the paler light beside it
        'psion_glaive_edge': geo.light_material('psion_glaive_edge', '#fbf3ff'),
        'psion_glaive_pale': geo.light_material('psion_glaive_pale', '#e6cdfb'),
        # the back: near-white where it faces the eye (the top view), violet as it turns away (its line in the side
        # views)
        'psion_glaive_back': leg.glow_material('psion_glaive_back', '#f4e4fd', '#a470e2',
                                               edges=((0.0, 0.0), (0.3, 0.5), (0.7, 1.0))),
    }


def _sharpen(bm, angle=35.0):
    """Edges where the faces meet at more than `angle` degrees shade sharp (the fittings' steps, the caps)."""
    bm.normal_update()
    lim = math.radians(angle)
    for e in bm.edges:
        if len(e.link_faces) == 2 and e.link_faces[0].normal.angle(e.link_faces[1].normal, 0.0) > lim:
            e.smooth = False


def lathe(profile, slot=0, segs=32, lift=None):
    """A surface of revolution round the X axis through (x, radius) points (base su); ends of radius 0 are points,
    others are closed flat. `lift(x)`: each ring raised that much along Z. A BMesh."""
    bm = bmesh.new()
    angs = [2 * math.pi * k / segs for k in range(segs)]
    rings = []
    for x, r in profile:
        z = lift(x) if lift else 0.0
        if r < 1e-6:
            rings.append([bm.verts.new((x, 0.0, z))])
        else:
            rings.append([bm.verts.new((x, r * math.cos(a), z + r * math.sin(a))) for a in angs])
    for ra, rb in zip(rings, rings[1:]):
        if len(ra) == 1 and len(rb) == 1:
            continue
        for k in range(segs):
            k1 = (k + 1) % segs
            if len(ra) == 1:
                bm.faces.new((ra[0], rb[k], rb[k1]))
            elif len(rb) == 1:
                bm.faces.new((ra[k], rb[0], ra[k1]))
            else:
                bm.faces.new((ra[k], rb[k], rb[k1], ra[k1]))
    for ring in (rings[0], rings[-1]):
        if len(ring) > 1:
            bm.faces.new(ring)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index = slot
    _sharpen(bm)
    return bm


def _spline(points, per=8):
    """A Catmull-Rom spline through 2D points (Vectors), `per` samples a span."""
    P = [points[0] * 2 - points[1]] + list(points) + [points[-1] * 2 - points[-2]]
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for k in range(per):
            t = k / per
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    out.append(P[-2])
    return out


def _at(line, cum, s):
    """The point at arc length `s` along a polyline with cumulative lengths `cum`."""
    for i in range(1, len(line)):
        if cum[i] >= s:
            f = (s - cum[i - 1]) / max(cum[i] - cum[i - 1], 1e-9)
            return line[i - 1].lerp(line[i], f)
    return line[-1]


def _edge_angle(x):
    """EDGE at `x`: the white's half arc round the cutting edge (degrees)."""
    (x0, e0), (x1, e1) = EDGE
    t = min(1.0, max(0.0, (x - x0) / (x1 - x0)))
    return e0 + (e1 - e0) * t * t                  # eased in: the white's border leaves the edge without a kink


def blade_mesh(stations=64, n_white=8, n_pale=3, n_violet=6, n_back=4):
    """The blade: its back and edge from BLADE, paired by their share of each one's length (so each section lies
    across the blade), each section THICK across (tapering over the last TAPER su), its back half squared (BACK), its
    edge half an ellipse. Round each section from the cutting edge: the white (slot 1) EDGE degrees either way, then
    the pale band (slot 2) PALE degrees more, then the violet light (slot 0) over the flats, and over the back BACK_BAND
    degrees either way its own light (slot 3: pale from above, violet seen from the side); the rings' points fall on
    those bounds, so they run along the blade as smooth lines. Built in the side view's coordinates, then scaled
    BLADE_SCALE in length and width (not thickness) about BLADE_BASE. A BMesh."""
    tip = Vector(_TIP_VIEW[0::2])
    top = _spline([Vector((x, t)) for x, t, b in BLADE] + [tip])
    bot = _spline([Vector((x, b)) for x, t, b in BLADE] + [tip])
    lines = []
    for line in (top, bot):
        cum = [0.0]
        for a, b in zip(line, line[1:]):
            cum.append(cum[-1] + (b - a).length)
        lines.append((line, cum))
    zones = [(n_pale, 2), (n_white, 1), (n_pale, 2), (n_violet, 0), (n_back, 3), (n_violet, 0)]
    slots = [slot for n, slot in zones for _ in range(n)]          # the face after each ring point
    bm = bmesh.new()
    rings = []
    for i in range(stations + 1):
        u = i / stations
        t = 1 - (1 - u) ** 1.5                       # closer near the tip, where the edge sweeps up
        T = _at(lines[0][0], lines[0][1], t * lines[0][1][-1])
        B = _at(lines[1][0], lines[1][1], t * lines[1][1][-1])
        c = (T + B) / 2
        a = (T - B).length / 2
        if a < 1e-4:
            rings.append([bm.verts.new((c.x, 0.0, c.y))])
            continue
        d = (T - B).normalized()
        up = Vector((d.x, 0.0, d.y))
        h = 0.5 * THICK * min(1.0, max(0.0, (_TIP_VIEW[0] - c.x) / TAPER)) ** 0.8
        h = min(h, 0.6 * a * BLADE_SCALE)          # never thicker than 0.6 of the (scaled) width, near the point
        C = Vector((c.x, 0.0, c.y))
        e = _edge_angle(c.x)
        p = min(PALE, 165.0 - e)
        bounds = [180 - e - p, 180 - e, 180 + e, 180 + e + p, 360 - BACK_BAND, 360 + BACK_BAND, 540 - e - p]
        # (degrees: 0 the back, 180 the cutting edge)
        angs = []
        for (n, _), lo, hi in zip(zones, bounds, bounds[1:]):
            angs += [lo + (hi - lo) * j / n for j in range(n)]
        ring = []
        for th in angs:
            co, si = math.cos(math.radians(th)), math.sin(math.radians(th))
            k = 2.0 / BACK if co > 0 else 1.0                       # the back squarer, the edge half an ellipse
            ring.append(bm.verts.new(C + a * math.copysign(abs(co) ** k, co) * up
                                     + h * math.copysign(abs(si) ** k, si) * Vector((0, 1, 0))))
        rings.append(ring)
    n = len(slots)
    for ra, rb in zip(rings, rings[1:]):
        for k in range(n):
            k1 = (k + 1) % n
            f = bm.faces.new((ra[k], ra[k1], rb[0]) if len(rb) == 1 else (ra[k], ra[k1], rb[k1], rb[k]))
            f.material_index = slots[k]
    base = bm.faces.new(list(reversed(rings[0])))
    base.material_index = 0
    # the ring points crowding near the point: their degenerate edges and faces dissolved (merging the points by
    # distance instead leaves edges shared by three faces)
    bmesh.ops.dissolve_degenerate(bm, dist=0.002, edges=[e for e in bm.edges if min(v.co.x for v in e.verts) > 35.0])
    piv = Vector(BLADE_BASE)
    S = Matrix.Diagonal((BLADE_SCALE, 1.0, BLADE_SCALE, 1.0))
    bmesh.ops.transform(bm, matrix=Matrix.Translation(piv) @ S @ Matrix.Translation(-piv), verts=bm.verts)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def _guard_lift(x):
    """Both side views draw the socket's flare and the guard centred on the blade's middle, GUARD_LIFT above the
    shaft's line: the rise eased in from the socket's waist to the guard."""
    t = min(1.0, max(0.0, (x - 21.0) / 0.9))
    return GUARD_LIFT * t * t * (3 - 2 * t)


def _grow(r, knee=0.75, rim=1.285, rim_to=1.5):
    """A profile radius grown with the shaft: x GROW up to `knee`, then easing to the guard's rim (monotone)."""
    if r <= knee:
        return r * GROW
    a = knee * GROW
    return a + (r - knee) * (rim_to - a) / (rim - knee)


def handle_mesh():
    """The butt cap and collar, the shaft and the socket with its guard: one BMesh, the pearl slot 0, the shaft 1."""
    shaft = lathe([(SHAFT[0], SHAFT_R), (SHAFT[1], SHAFT_R)], slot=1, segs=24)
    return merge(lathe([(x, _grow(r)) for x, r in BUTT_CAP]), shaft,
                 lathe([(x, _grow(r)) for x, r in SOCKET_GUARD], segs=48, lift=_guard_lift))


def glaive(sk, M, frame=None, name='psion_glaive'):
    """The glaive placed by `frame` (a 4x4 matrix, base su: the glaive's frame in the model's), on the skeleton
    `sk`'s units; returns its objects (not yet hung on a joint)."""
    U = sk.u
    frame = frame or Matrix.Identity(4)
    handle, blade = handle_mesh(), blade_mesh()
    for bm in (handle, blade):
        bmesh.ops.transform(bm, matrix=frame, verts=bm.verts)
    return [mesh(U, name + '_handle', handle, [M['pearl'], M['psion_glaive_shaft']]),
            mesh(U, name + '_blade', blade, [M['psion_glaive_blade'], M['psion_glaive_edge'], M['psion_glaive_pale'],
                                                 M['psion_glaive_back']])]


def build(sk, M):
    """For the live runner: the glaive in its own frame at the model's origin, on the skeleton's part."""
    objs = glaive(sk, M)
    for o in objs:
        o.parent = sk.part
    return objs
