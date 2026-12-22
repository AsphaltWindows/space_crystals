"""The Grenadier's grenade launcher (component): the Syndicate Grenadier's forearm launcher on its mount, one rigid
part riding the right forearm.

Look: the views the user approved on 2026-12-18 (views/grenadier/launcher_final: the painting's crop, side (the
outer side), other side (the inner side), three-quarter, top, front, back). The painting (C-GR187) sets the size,
the views the shape (the rule for held items). The user's notes at approval are binding: the side views fix the
shape. Back to front: the forearm and the hand inside a level, faceted sleeve of two segments joined by a dark rubber
joint (two rounded ridges side by side); at its back a squared, faceted cuff with a squared opening where the forearm
goes in (nothing round at the back); a spine along the top from the cuff to the front segment, where it steps down to
a plate carrying the ladder sight, folded up (a leaning A-frame of two rails, four rungs across); the front segment
closed (the hand inside), its sides narrowing a little in plan and its underside cut back parallel to the barrel, so
it ends in a long slanted wedge down toward the barrel, the front face leaning forward to a blunt nose; latches on
both sides, light metal clips on dark plates (two by the joint on the rear segment, one low on the front segment, as
both side views draw them); on the outer side of the rear segment the graduated arc (the quadrant: a narrow pale
quarter ring in a dark rim, short dark ticks along its inner edge, a dart pointer hanging from its top end) draped over the
side face and the upper facet. Under the sleeve's rear, on a short squared vertical strut from a foot plate, the
squared receiver: a lower rear block (the strut's foot, the cable's socket on its back) and a taller front block with
a toothed rail on top; a thin cable loops from the sleeve's underside to the receiver's back. From the receiver's
front the flat-sided squared housing rises 20 degrees, its top rear corner chamfered down onto the receiver; two dark
bands round it; the amber ready light between them, the views' round-ended slot: a dark bezel, the lit face set in
it, a hot core along it, on the outer side as the views draw it and, the user's change at review (2026-12-22), the
same light mirrored on the inner side (LIGHT_SIDES); a round lug on its top just ahead of the rear band holds it under the
sleeve's front (the collar), showing in a 0.25 su gap between them (GAP) as the side views draw it; past the housing a dark step and the short round muzzle ring, a dark bore. The finish
(HELPER_RULES, "Syndicate finish"): the metal parts' bevel strips in the faction's `bright` steel (worn edges), the
flat faces shaded flat with sharp edges, the strips smooth.

Which views govern: the side views, for the shape of every part (measured on side.jpg at 93 px per su, 12.0 su from
the cuff's back to the muzzle's face); the top view for the widths (the sleeve about 2.6 su across, its front
narrowing in plan; the top view is approximate: it draws the sight lying flat, the model keeps it folded up as the
side views draw it); the front view draws the housing round and the receiver off to one side: the model keeps the
side views' squared housing and the receiver centred under the sleeve, all in one line under the arm (the agreed
mount). The size (SIZE, set_size): the side views' sections are slimmer than C-GR187's, and no one scale meets both:
at the side views' proportions and 12.0 su long the launcher covers about 80% of the painting's screen area at its
facing (the Opus review, round 1). The default, SIZE = (1.15, 0.95), makes the sections 1.15 times the side view's
(heights, widths, radii) and the length 0.95 (11.4 su from the cuff's back to the muzzle's face), about 88% of the
painted area, the tilt kept at 20 degrees; at it the forearm and the fist sit inside the sleeve with clearance
(fit()). The amber light is drawn 1.2 by 0.24 su at mid-height; at the game camera the outer side is foreshortened to
0.6, so drawn that size it tints a native pixel at best: it is lit 1.7 by 0.36 su (LIGHT). In the stage light on the
idle hold (the figure in place) the outer light makes an amber native pixel at facings 0 to 3 at every sub-pixel offset
(red minus blue 56 to 74 at the worst offset), the inner one at 7 to 10 (60 to 77), and 6, 11 and 15 at some offsets:
after the contract's reduction (red minus blue over 50) 11 of the 16 facings show amber at native size and 13 at 4K
size (with the outer light alone, 5 and 7). The figure does not hide the inner light; it stays at the mirrored place.

Measures (su) at SIZE (1, 1), in the launcher's own frame: origin at the cuff's back face on the forearm's axis, +X
along the level forearm toward the hand, +Z up, +Y the launcher's left (the figure's left: the inner side, toward
the body; the outer side, with the quadrant and the light, is -Y). The sleeve: bottom -1.17, top flat 1.17 (1.3
across), the spine's top 1.38, 2.6 across; the cuff 0 to 0.77, 0.13 proud all round, its opening 2.0 by 1.9, 0.6
deep; the rear segment to 5.15; the joint 5.15 to 5.67; the front segment to the nose at 10.72, the top's front
corner at 10.13. The strut x 3.17 to 3.58 from z -1.17 to the receiver at -2.08; the receiver 2.73 to 5.90, its
bottom at -3.39. The housing's axis through (8.30, 0, -1.49), rising 20 degrees, 1.76 tall and 1.72 across, its face
2.69 su along the axis from that point; the muzzle ring 1.18 across, its face 3.80 along. set_size(ks, kl) scales
every height, width and radius by ks and every station along X or along the tube by kl.

Points for the assembly: the forearm's axis is the X axis (FOREARM_AXIS); ELBOW, WRIST and HAND (the fist's middle)
are where the forearm and hand sit (the elbow 1.1 su behind the cuff's back face, so the upper arm rises clear behind
the cuff; the earlier kit had the cuff's back 0.3 su behind the elbow, and the upper arm came up through the cuff's
top); STRUT_FOOT, the strut's foot on the receiver (the mount's hinge); MUZZLE, the contract's `muzzle` point, 0.1 su
past the muzzle's face on the tube's axis, MUZZLE_DIR its direction (rising TILT degrees). `on_forearm(elbow, wrist,
up)` gives launcher()'s frame that puts ELBOW at the model's elbow with the X axis along the forearm. For the
integrator: the earlier kit's launcher goes, its `muzzle` empty with it (a leftover would be a second shot point,
`muzzle.001`), and its pack cable (`launcher_cable`) ends in the receiver's rear socket (CABLE_SOCKET) or goes; the
brief's muzzle point (11.08, -1.57, 27.25) becomes (12.42, -0.93, 28.98) on the idle hold (GREN_HOLD) at the default
SIZE, measured on the built `muzzle` empty (at SIZE (1, 1) with the old elbow, -0.3, it was (12.22, -1.00, 29.27)).

Colour: one base metal, the material `grenadier_launcher_metal`, brushed (WEAR: low, coarse streaks along X in the
launcher's own space; at native size its median stays where the plain metal's was) (METAL_HEX, the views' warm grey; PAINTING_HEX is
the painting's blue-grey, sampled on crop.png, the alternative: at game size it matches the painted launcher, the warm
grey stands out more from the suit), its bevel strips the faction's `bright`; the faction's dark steel for the bands, the latches' plates and the quadrant's rim, rubber for the
joint, the opening, the bore, the light's bezel and the cable; its amber light, and the light's hot core
(`grenadier_launcher_hot`).
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from kit import geo
from kit.components.forms import merge, prism, subtract, trim

METAL, DARK, RUBBER, FRAME, EDGE, BRIGHT, AMBER, HOT = range(8)

METAL_HEX = '#6d6359'          # the views' warm grey (the brief's lighter gunmetal is #605d59)
PAINTING_HEX = '#4f525a'       # C-GR187's blue-grey (crop.png's lit faces: #4b4d54, #474750, #585b62)
HOT_HEX = '#ffcf5a'            # the light's hot core
# The metal's brushed wear (after the approved pickaxe's `_worn`, kit/components/agent_pickaxe.py): a noise in the
# object's space (the launcher's own frame: it moves with the arm, not between facings), streaked along X; the colour
# from `sink` through `mid` to `lift` times the metal's (linear), the scuffs a little smoother. Coarser than the
# pickaxe's (scale per Blender unit: 90 is about 1.4 streaks per su across, so they still show at 2 px per su, the
# 4K sprites; the pickaxe's 260 reads as wood grain on these broad faces) and low: `mid` below 1 keeps the median.
WEAR = dict(scale=90.0, detail=4.0, stretch=(0.15, 1.0, 1.0), sink=0.80, mid=0.93, lift=1.55, stops=(0.38, 0.5, 0.64))

SIZE = (1.15, 0.95)            # the default: sections x1.15, length x0.95 (the painting's size; see the docstring)
TILT = 20.0                    # the barrel's rise, degrees
_T = math.radians(TILT)
UAX = Vector((math.cos(_T), 0.0, math.sin(_T)))       # along the tube
NAX = Vector((-math.sin(_T), 0.0, math.cos(_T)))      # square to it, up
YAX = Vector((0.0, 1.0, 0.0))

# The light: middle (s, along the tube, x kl), lit length and height, bezel, hot core (length, height); drawn 1.25 by
# 0.24: made to read at game size. Not scaled with the size.
LIGHT = (0.20, 1.70, 0.36, 0.05, (1.40, 0.12))
# The sides that carry it: the views draw it on the outer side (-1) only; the user asked for it on both sides at the
# launcher's review (2026-12-22: "Can we add the yellow light to both sides also"): the inner side's (+1) is the outer
# one mirrored, at the same place.
LIGHT_SIDES = (-1, 1)
GAP = 0.25                     # the sleeve's underside above the housing's top (the side views: the lug shows)
FOREARM_AXIS = ((0.0, 0.0, 0.0), (1.0, 0.0, 0.0))
ELBOW = (-1.1, 0.0, 0.0)
WRIST = (ELBOW[0] + 5.1, 0.0, 0.0)
HAND = (WRIST[0] + 1.2, 0.0, 0.0)
FOREARM_R = (0.92, 0.72)       # the forearm's radius at the elbow and the wrist (kit/syndicate.arms, k 0.92)

KS = KL = 1.0


def X(v):
    return v * KL


def Z(v):
    return v * KS


def set_size(ks, kl):
    """Rebinds the module's measures for sections x`ks` and length x`kl` (the tilt kept)."""
    global KS, KL, W, ZT, ZB, TOP_HW, ZC, ZL, LOW_IN, AXIS_O, HOUSING, MUZZLE, MUZZLE_DIR, STRUT_FOOT, CABLE_SOCKET
    KS, KL = ks, kl
    W, ZT, ZB, TOP_HW, ZC, ZL, LOW_IN = (Z(v) for v in (1.30, 1.17, -1.17, 0.65, 0.32, -0.68, 0.50))
    AXIS_O = Vector((X(8.30), 0.0, Z(-1.49)))           # a point on the tube's axis (s = 0 along it)
    HOUSING = (Z(0.88), Z(0.86), Z(0.22), X(2.69))      # half height, half width, corner cut, its face (s)
    MUZZLE = tuple(AXIS_O + UAX * (X(3.80) + 0.1))
    MUZZLE_DIR = tuple(UAX)
    STRUT_FOOT = (X(3.375), 0.0, Z(-2.08))
    CABLE_SOCKET = (X(2.73) - 0.09, 0.0, Z(-2.77))     # the cable's socket on the receiver's back


set_size(*SIZE)


def wear_colours(hexc, wear=None):
    """The worn metal's three colours (linear RGBA) for the metal `hexc`: sunk, as is, lifted."""
    w = wear or WEAR
    base = geo.lin(hexc)
    return [tuple(min(1.0, c * k) for c in base[:3]) + (1.0,) for k in (w['sink'], w['mid'], w['lift'])]


def _worn(key, hexc, rough, metal, wear=None):
    """The base metal with brushed wear (WEAR): deterministic (the noise is a function of the position); it averages
    out at native size and shows up close and at 4K."""
    w = wear or WEAR
    m = geo.material(key, hexc, rough=rough, metal=metal)
    nt = m.node_tree
    b = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    tc, mp, nz = (nt.nodes.new('ShaderNodeTexCoord'), nt.nodes.new('ShaderNodeMapping'),
                  nt.nodes.new('ShaderNodeTexNoise'))
    mp.inputs['Scale'].default_value = w['stretch']
    nz.inputs['Scale'].default_value, nz.inputs['Detail'].default_value = w['scale'], w['detail']
    nt.links.new(tc.outputs['Object'], mp.inputs['Vector'])
    nt.links.new(mp.outputs['Vector'], nz.inputs['Vector'])
    rp = nt.nodes.new('ShaderNodeValToRGB')
    e = rp.color_ramp.elements
    e.new(0.5)
    for el, pos, col in zip(e, w['stops'], wear_colours(hexc, w)):
        el.position, el.color = pos, col
    nt.links.new(nz.outputs['Fac'], rp.inputs['Fac'])
    nt.links.new(rp.outputs['Color'], b.inputs['Base Color'])
    mr = nt.nodes.new('ShaderNodeMapRange')
    mr.inputs['From Min'].default_value, mr.inputs['From Max'].default_value = 0.3, 0.7
    mr.inputs['To Min'].default_value, mr.inputs['To Max'].default_value = rough + 0.08, rough - 0.04
    nt.links.new(nz.outputs['Fac'], mr.inputs['Value'])
    nt.links.new(mr.outputs['Result'], b.inputs['Roughness'])
    return m


def materials():
    """The launcher's own: its base metal, brushed (_worn), and the light's hot core."""
    return {'grenadier_launcher_metal': _worn('grenadier_launcher_metal', METAL_HEX, rough=0.4, metal=0.5),
            'grenadier_launcher_hot': geo.light_material('grenadier_launcher_hot', HOT_HEX)}


# -- shapes ---------------------------------------------------------------------------------------------------------

def _tint(bm, slot, smooth=False):
    for f in bm.faces:
        f.material_index = slot
        f.smooth = smooth
    return bm


def _finish(bm, slot, bevel, segs, edge):
    """Bevels every edge by `bevel`, then tints: the faces `slot`, flat, their edges sharp; the bevel strips smooth,
    in `edge` if given (a metal part's bright worn edges)."""
    strips = set()
    if bevel > 0:
        ret = bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, offset_type='OFFSET', segments=segs,
                              profile=0.5, affect='EDGES', clamp_overlap=True)
        strips = set(ret['faces'])
    for f in bm.faces:
        strip = f in strips
        f.material_index = edge if (strip and edge is not None) else slot
        f.smooth = strip
    for e in bm.edges:
        if not all(f in strips for f in e.link_faces):
            e.smooth = False
    return bm


def _metal_edge(slot):
    return BRIGHT if slot == METAL else None


def convex(planes, slot, bevel=0.0, segs=2):
    """The convex solid inside every plane (a point, an outward normal; su), its edges rounded by `bevel`."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=60.0)
    for co, no in planes:
        trim(bm, Vector(co), Vector(no))
    bmesh.ops.dissolve_degenerate(bm, dist=1e-4, edges=bm.edges)
    return _finish(bm, slot, bevel, segs, _metal_edge(slot))


def block(profile, width, slot, bevel=0.0, y=0.0, segs=2):
    """A prism across Y on a side-view polygon [(x, z)], its edges rounded."""
    return _finish(prism(profile, width, 0.0, y), slot, bevel, segs, _metal_edge(slot))


def box(x0, x1, z0, z1, width, slot, bevel=0.0, y=0.0, segs=2):
    return block([(x0, z0), (x1, z0), (x1, z1), (x0, z1)], width, slot, bevel, y, segs)


def _off(plane, d):
    co, no = Vector(plane[0]), Vector(plane[1]).normalized()
    return (co + no * d, no)


def section(off=0.0, taper=False):
    """The sleeve's faceted section as planes along X (offset `off` su outward); `taper`: the front segment's sides
    narrowing in plan."""
    pl = [((0, 0, ZT), (0, 0, 1)), ((0, 0, ZB), (0, 0, -1))]
    k, x0 = 0.10 * KS / KL, X(6.10)
    for s in (1, -1):
        pl.append(((0, s * W, 0), (0, s, 0)))
        pl.append(((0, s * TOP_HW, ZT), (0, s * (ZT - ZC), W - TOP_HW)))
        pl.append(((0, s * W, ZL), (0, s * (ZL - ZB), -LOW_IN)))
        if taper:
            pl.append(((x0, s * W, 0), (k, s, 0)))
            pl.append(((x0, s * W, ZL), (k * (ZL - ZB), s * (ZL - ZB), -LOW_IN)))
    return [_off(p, off) for p in pl]


def _between(x0, x1):
    return [((x1, 0, 0), (1, 0, 0)), ((x0, 0, 0), (-1, 0, 0))]


def _side(z):
    """Half the sleeve's width at height z (the rear segment)."""
    if z > ZC:
        return TOP_HW + (ZT - z) * (W - TOP_HW) / (ZT - ZC)
    if z < ZL:
        return W - (ZL - z) * LOW_IN / (ZL - ZB)
    return W


def drape(bm, thick, gap=0.03):
    """A plate built across y from -0.5 (its face) to +0.5 (its back), laid on the sleeve's outer side (-Y): its back
    `gap` su inside the surface, its face `thick` proud of it, bent over the crease."""
    for v in bm.verts:
        t = 0.5 - v.co.y
        v.co.y = -(_side(v.co.z) - gap + t * (thick + gap))
    bm.normal_update()
    return bm


def ribbon(pairs, slot):
    """A strip from (outer, inner) point pairs in the side view [(x, z), ...], across y from -0.5 to 0.5."""
    bm = bmesh.new()
    rows = [[bm.verts.new((p[0], y, p[1])) for p in pair for y in (0.5, -0.5)] for pair in pairs]
    for a, b in zip(rows, rows[1:]):          # each row: outer back, outer face, inner back, inner face
        bm.faces.new((a[0], a[2], b[2], b[0]))
        bm.faces.new((a[1], b[1], b[3], a[3]))
        bm.faces.new((a[0], b[0], b[1], a[1]))
        bm.faces.new((a[2], a[3], b[3], b[2]))
    bm.faces.new((rows[0][0], rows[0][1], rows[0][3], rows[0][2]))
    bm.faces.new((rows[-1][0], rows[-1][2], rows[-1][3], rows[-1][1]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return _tint(bm, slot)


def _sharpen(bm, angle=40.0):
    lim = math.radians(angle)
    bm.normal_update()
    for e in bm.edges:
        if len(e.link_faces) == 2 and e.link_faces[0].normal.angle(e.link_faces[1].normal, 0.0) > lim:
            e.smooth = False


def lathe(profile, segs=24):
    """A solid of revolution round the X axis: [(x, r, slot), ...] from axis to axis; the faces from each point to
    the next take its slot."""
    bm = bmesh.new()
    rings = []
    for x, r, _ in profile:
        if r < 1e-6:
            rings.append([bm.verts.new((x, 0.0, 0.0))])
        else:
            rings.append([bm.verts.new((x, r * math.cos(a), r * math.sin(a)))
                          for a in (2 * math.pi * (i + 0.5) / segs for i in range(segs))])
    for (a, b), (_, _, slot) in zip(zip(rings, rings[1:]), profile):
        if len(a) == 1 and len(b) == 1:
            continue
        if len(a) == 1 or len(b) == 1:
            c, ring = (a[0], b) if len(a) == 1 else (b[0], a)
            fs = [bm.faces.new((c, ring[i], ring[(i + 1) % segs])) for i in range(segs)]
        else:
            fs = [bm.faces.new((a[i], a[(i + 1) % segs], b[(i + 1) % segs], b[i])) for i in range(segs)]
        for f in fs:
            f.material_index = slot
            f.smooth = True
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    _sharpen(bm)
    return bm


def _tube_frame():
    """The tube's frame: x along it, y across, z square to it up; origin AXIS_O."""
    return Matrix.Translation(AXIS_O) @ Matrix((UAX, YAX, NAX)).transposed().to_4x4()


def housing_planes(grow=0.0):
    hh, hw, c, _ = HOUSING
    hh, hw = hh + grow, hw + grow
    pl = [(AXIS_O + NAX * hh, NAX), (AXIS_O - NAX * hh, -NAX), (AXIS_O + YAX * hw, YAX), (AXIS_O - YAX * hw, -YAX)]
    for sn in (1, -1):
        for sy in (1, -1):
            pl.append((AXIS_O + NAX * sn * hh + YAX * sy * (hw - c), (NAX * sn + YAX * sy).normalized()))
    return pl


def underside():
    """The sleeve's front underside: parallel to the tube, GAP above the housing's top (a point, an outward normal)."""
    return (AXIS_O + NAX * (HOUSING[0] + GAP), -NAX)


def nose():
    """Where the front face (from the top's front corner, leaning forward) meets the underside: (x, z)."""
    p0, d = Vector((X(10.13), 0, ZT)), Vector((X(0.59), 0, -Z(0.73)))
    co, no = underside()
    t = no.dot(co - p0) / no.dot(d)
    p = p0 + d * t
    return p.x, p.z


def cable(points, r, slot, segs=8, steps=5):
    """A thin round cable through `points` (su), a Catmull-Rom curve."""
    p = [Vector(q) for q in points]
    ext = [2 * p[0] - p[1]] + p + [2 * p[-1] - p[-2]]
    pts = []
    for i in range(1, len(ext) - 2):
        p0, p1, p2, p3 = ext[i - 1], ext[i], ext[i + 1], ext[i + 2]
        for j in range(steps):
            t = j / steps
            pts.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t * t * t))
    pts.append(p[-1])
    bm = bmesh.new()
    rings = []
    for i, c in enumerate(pts):
        t = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        n = YAX - YAX.dot(t) * t
        n.normalize()
        b = t.cross(n)
        rings.append([bm.verts.new(c + r * (math.cos(a) * n + math.sin(a) * b))
                      for a in (2 * math.pi * k / segs for k in range(segs))])
    for ra, rb in zip(rings, rings[1:]):
        for k in range(segs):
            bm.faces.new((ra[k], ra[(k + 1) % segs], rb[(k + 1) % segs], rb[k]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return _tint(bm, slot, smooth=True)


def cyl(a, b, r, slot, segs=16):
    """A round post from a to b (su)."""
    a, b = Vector(a), Vector(b)
    d = b - a
    bm = lathe([(0.0, 0.0, slot), (0.0, r, slot), (d.length, r, slot), (d.length, 0.0, slot)], segs)
    rot = Vector((1, 0, 0)).rotation_difference(d.normalized()).to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(a) @ rot, verts=bm.verts)
    return bm


# -- the parts ------------------------------------------------------------------------------------------------------

def front_planes():
    nx, nz = nose()
    tf = (X(10.13), ZT)
    return section(taper=True) + [((X(5.67), 0, 0), (-1, 0, 0)), underside(),
                                  ((tf[0], 0, tf[1]), (ZT - nz, 0, nx - tf[0]))]


def opening_planes():
    hw, hh, c, depth = Z(1.0), Z(0.95), Z(0.30), X(0.60)
    return ([((0, hw, 0), (0, 1, 0)), ((0, -hw, 0), (0, -1, 0)), ((0, 0, hh), (0, 0, 1)), ((0, 0, -hh), (0, 0, -1))] +
            [((0, sy * (hw - c), sz * hh), (0, sy, sz)) for sy in (1, -1) for sz in (1, -1)] +
            _between(-1.0, depth))


def sleeve():
    """The cuff (with its opening), the two segments, the joint, the spine and the sight's plate."""
    b = []
    cuff = convex(section(Z(0.13)) + _between(0.0, X(0.77)), METAL, 0.07)
    hole = convex(opening_planes(), RUBBER)
    subtract(cuff, hole)
    hole.free()
    b.append(cuff)
    b.append(convex(section() + _between(X(0.77), X(5.15)), METAL, 0.06))
    j0, j1 = X(5.15), X(5.67)
    b.append(convex(section(-0.08) + _between(j0 - 0.03, j1 + 0.03), RUBBER, 0.03))
    for r0, r1 in ((j0 + 0.01, j0 + 0.255), (j1 - 0.255, j1 - 0.01)):   # its two rounded ridges, side by side
        b.append(convex(section(0.0) + _between(r0, r1), RUBBER, 0.1, segs=3))
    b.append(convex(front_planes(), METAL, 0.06))
    b.append(block([(X(x), Z(z)) for x, z in ((0.86, 1.10), (7.62, 1.10), (7.30, 1.38), (1.08, 1.38))],
                   Z(0.40), METAL, 0.04))                                                   # the spine
    b.append(block([(X(x), Z(z)) for x, z in ((7.62, 1.10), (9.95, 1.10), (9.85, 1.31), (7.78, 1.31))],
                   Z(0.62), METAL, 0.04))                                                   # the sight's plate
    return b


def sight():
    """The ladder sight, folded up: two leaning rails (a back post, a slanted front strut, a rung between, a cap),
    four rungs across, on a base bolted to the plate."""
    zb = Z(1.31)

    def zz(z):                       # heights above the plate, scaled
        return zb + Z(z - 1.31)
    b = [box(X(8.80), X(9.45), zz(1.28), zz(1.43), Z(0.52), METAL, 0.04)]
    for s in (1, -1):
        y = s * Z(0.16)
        b.append(box(X(8.86), X(8.95), zz(1.40), zz(2.38), 0.08, METAL, 0.02, y=y))         # back post
        b.append(block([(X(9.27), zz(1.40)), (X(9.38), zz(1.40)), (X(9.03), zz(2.38)), (X(8.94), zz(2.38))], 0.08,
                       METAL, 0.02, y=y))                                                    # front strut
        b.append(box(X(8.90), X(9.27), zz(1.63), zz(1.71), 0.08, METAL, 0.02, y=y))         # middle rung
        b.append(box(X(8.90), X(9.06), zz(2.20), zz(2.38), 0.08, METAL, 0.02, y=y))         # cap
    for z in (1.50, 1.78, 2.04, 2.30):
        b.append(box(X(8.87), X(8.96), zz(z) - 0.04, zz(z) + 0.04, Z(0.40), METAL, 0.015))   # rungs across
    return b


def quadrant():
    """The graduated arc on the outer side: a narrow pale quarter ring from straight back to straight up in a dark
    rim, short ticks along its inner edge, a dart pointer at its top end and a foot at its back end; draped on the
    sleeve."""
    cx, cz, R, r = X(3.19), Z(-0.50), Z(1.47), Z(1.19)
    pairs, rim = [], []
    for i in range(25):
        a = math.radians(90 + 90 * i / 24)
        pairs.append(((cx + R * math.cos(a), cz + R * math.sin(a)), (cx + r * math.cos(a), cz + r * math.sin(a))))
        a = math.radians(88 + 94 * i / 24)
        rim.append(((cx + (R + 0.06) * math.cos(a), cz + (R + 0.06) * math.sin(a)),
                    (cx + (r - 0.06) * math.cos(a), cz + (r - 0.06) * math.sin(a))))
    b = [drape(ribbon(rim, DARK), 0.05), drape(ribbon(pairs, BRIGHT), 0.08)]     # a dark rim round a pale plate
    for i in range(9):
        a = math.radians(98 + 74 * i / 8)
        ca, sa, w = math.cos(a), math.sin(a), 0.02
        q = [(cx + rr * ca - ss * w * sa, cz + rr * sa + ss * w * ca)
             for rr, ss in ((r + 0.01, -1), (r + 0.13, -1), (r + 0.13, 1), (r + 0.01, 1))]
        b.append(drape(_tint(prism(q, 1.0), DARK), 0.095))
    b.append(drape(_tint(prism([(cx - 0.04, cz + R + 0.03), (cx + 0.17, cz + R - 0.03), (cx + 0.03, cz + r - 0.33)],
                               1.0), BRIGHT), 0.1))                       # the dart pointer, hanging from the top end
    b.append(drape(_tint(prism([(cx - R, cz), (cx - r, cz), (cx - r + 0.22, cz - 0.15)], 1.0), BRIGHT), 0.1))
    return b


def latches():
    """Light metal clips on dark plates, on both sides."""
    b = []
    for x0, x1, z0, z1 in ((4.62, 4.84, 0.0, 0.30), (4.62, 4.84, -0.62, -0.30), (6.00, 6.22, -0.62, -0.30)):
        x0, x1, z0, z1 = X(x0), X(x1), Z(z0), Z(z1)
        for s in (1, -1):
            b.append(box(x0 - 0.03, x1 + 0.03, z0 - 0.03, z1 + 0.03, 0.10, DARK, 0.02, y=s * (W + 0.02)))
            b.append(box(x0, x1, z0, z1, 0.12, METAL, 0.03, y=s * (W + 0.07)))
            b.append(box(x0 + 0.05, x1 - 0.05, z1 - 0.16, z1 - 0.02, 0.1, METAL, 0.02, y=s * (W + 0.15)))
    return b


def mount():
    """The strut and its foot plate, the receiver (rear and front blocks, the toothed rail), the cable."""
    rr = (X(2.73), X(3.97), Z(-3.30), Z(-2.08), Z(1.70))
    rf = (X(3.97), X(5.90), Z(-3.39), Z(-1.81), Z(1.80))
    b = [box(X(3.17), X(3.58), rr[3] - 0.04, ZB + 0.05, Z(0.42), METAL, 0.04),                 # strut
         box(X(2.98), X(3.91), ZB - Z(0.13), ZB + 0.07, Z(0.95), METAL, 0.04),                # its foot plate
         box(*rr[:4], rr[4], METAL, 0.1), box(*rf[:4], rf[4], METAL, 0.1)]
    x0, x1, z0, z1, zt, w = X(4.16), X(5.67), rf[3], rf[3] + Z(0.11), rf[3] + Z(0.22), Z(0.70)
    top = []
    for i in reversed(range(5)):
        t0 = x0 + X(0.10 + i * 0.30)
        top += [(t0 + X(0.16), z1), (t0 + X(0.16), zt), (t0, zt), (t0, z1)]
    b.append(block([(x0, z0), (x1, z0), (x1, z1)] + top + [(x0, z1)], w, METAL, 0.015))       # the toothed rail
    pts = [(2.62, -1.17), (2.47, -1.48), (2.34, -1.98), (2.38, -2.48), (2.55, -2.72), (2.70, -2.77)]
    b.append(cable([(X(x), 0, Z(z)) for x, z in pts], 0.06, RUBBER))
    b.append(cyl((X(2.62), 0, ZB + 0.07), (X(2.62), 0, ZB - 0.10), 0.11, DARK, segs=10))     # its sockets
    b.append(cyl((rr[0] - 0.09, 0, Z(-2.77)), (rr[0] + 0.03, 0, Z(-2.77)), 0.12, DARK, segs=10))
    return b


def _capsule(s0, ln, ht, n=8):
    a, r = (ln - ht) / 2, ht / 2
    pts = [(s0 + a + r * math.cos(t), r * math.sin(t)) for t in (-math.pi / 2 + math.pi * i / n for i in range(n + 1))]
    return pts + [(s0 - a + r * math.cos(t), r * math.sin(t)) for t in (math.pi / 2 + math.pi * i / n for i in range(n + 1))]


def _on_side(s, h, y):
    return AXIS_O + UAX * s + NAX * h + Vector((0.0, y, 0.0))


def _slab(outline, y0, y1, slot, hole=None):
    """A flat solid on the housing's outer side over `outline` [(s, h)] from y0 to y1; with `hole` (as many
    points), a ring."""
    bm = bmesh.new()
    A = [bm.verts.new(_on_side(s, h, y0)) for s, h in outline]
    B = [bm.verts.new(_on_side(s, h, y1)) for s, h in outline]
    n = len(outline)
    if hole is None:
        bm.faces.new(A)
        bm.faces.new(B)
        for i in range(n):
            bm.faces.new((A[i], A[(i + 1) % n], B[(i + 1) % n], B[i]))
    else:
        Ai = [bm.verts.new(_on_side(s, h, y0)) for s, h in hole]
        Bi = [bm.verts.new(_on_side(s, h, y1)) for s, h in hole]
        for i in range(n):
            j = (i + 1) % n
            for q in ((B[i], B[j], Bi[j], Bi[i]), (A[j], A[i], Ai[i], Ai[j]), (A[i], A[j], B[j], B[i]),
                      (Ai[j], Ai[i], Bi[i], Bi[j])):
                bm.faces.new(q)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return _tint(bm, slot)


def light(s0, ln, ht, bezel, core):
    """The ready light as painted: a round-ended slot in a dark bezel, a hot core along it (the Opus review's)."""
    s0 = X(s0)
    face = -HOUSING[1]
    top = face - 0.035                                   # the bezel's face
    lit = _capsule(s0, ln, ht)
    out = [_slab(_capsule(s0, ln + 2 * bezel, ht + 2 * bezel), face + 0.03, top, RUBBER, hole=lit),
           _slab(lit, face + 0.03, top + 0.02, AMBER)]
    if core:
        out.append(_slab(_capsule(s0, *core), face + 0.03, top + 0.016, HOT))
    if 1 in LIGHT_SIDES:                                 # the inner side's: mirrored across the launcher's mid-plane
        for bm in [o.copy() for o in out]:
            bmesh.ops.scale(bm, vec=Vector((1.0, -1.0, 1.0)), verts=bm.verts)
            bmesh.ops.reverse_faces(bm, faces=bm.faces)
            out.append(bm)
    if -1 not in LIGHT_SIDES:
        out = out[3 if core else 2:]
    return out


def barrel(light_spec=None):
    """The housing (squared, flat-sided, its top rear chamfered onto the receiver), its two bands, the light, the
    collar's lug, the muzzle's step and ring and the bore."""
    hh, hw, c, face = HOUSING
    ax, az = X(5.90), Z(-1.81)                                  # the receiver's top front corner
    bx = X(6.69)
    bz = AXIS_O.z + hh / math.cos(_T) + (bx - AXIS_O.x) * math.tan(_T)      # the housing's top there
    shoulder = ((ax, 0, az), (-(bz - az), 0, bx - ax))
    b = [convex(housing_planes() + [(AXIS_O + UAX * face, UAX), ((X(5.85), 0, 0), (-1, 0, 0)), shoulder],
                METAL, 0.05)]
    for s0, s1 in ((-1.19, -0.77), (1.86, 2.28)):
        b.append(convex(housing_planes(0.07) + [(AXIS_O + UAX * X(s1), UAX), (AXIS_O + UAX * X(s0), -UAX)], DARK,
                        0.03))
    b += light(*(light_spec or LIGHT))
    ls, lr = X(-0.40), Z(0.30)
    b.append(cyl(AXIS_O + UAX * ls + NAX * (hh - 0.2), AXIS_O + UAX * ls + NAX * (hh + GAP + 0.2), lr, METAL))
    m0, m1, mr = X(2.84), X(3.80), Z(0.59)
    st0, sr = X(2.62), Z(0.72)
    br, bd = Z(0.42), X(0.42)
    mz = lathe([(st0, 0.0, DARK), (st0, sr, DARK), (m0, sr, DARK), (m0, mr, METAL), (m1 - 0.12, mr, METAL),
                (m1 - 0.1, mr + 0.03, BRIGHT), (m1, mr + 0.03, METAL), (m1, br, RUBBER), (m1 - bd, br, RUBBER),
                (m1 - bd, 0.0, RUBBER)], segs=24)
    bmesh.ops.transform(mz, matrix=_tube_frame(), verts=mz.verts)
    b.append(mz)
    return b


def parts(light_spec=None):
    """The launcher's parts, one BMesh in its own frame, its faces' slots set."""
    return merge(*sleeve(), *sight(), *quadrant(), *latches(), *mount(), *barrel(light_spec))


def _inside(planes, p):
    """How far `p` lies inside the convex solid (negative: outside)."""
    return min(Vector(n).normalized().dot(Vector(c) - p) for c, n in planes)


def fit():
    """The forearm's and the fist's least clearance (su): through the cuff's opening (its sides, as deep as it goes),
    then inside the sleeve's outer surface; the fist and knuckles as the kit builds them (hidden in the sleeve)."""
    segs = [(0.0, X(0.60), opening_planes()[:-2]), (X(0.60), X(5.67), section()), (X(5.67), 99.0, front_planes())]

    def clear(p):
        if p.x < 0.0:
            return None
        for x0, x1, pl in segs:
            if x0 <= p.x < x1:
                return _inside(pl, p)
    arm, fist = [], []
    for i in range(41):
        t = i / 40
        x = ELBOW[0] + t * (WRIST[0] - ELBOW[0])
        r = FOREARM_R[0] + t * (FOREARM_R[1] - FOREARM_R[0])
        for k in range(24):
            a = 2 * math.pi * k / 24
            arm.append(Vector((x, r * math.cos(a), r * math.sin(a))))
    for c, half, bev in (((WRIST[0] + 1.2, 0, 0.12), (1.1, 0.775, 0.925), 0.58),
                         ((WRIST[0] + 1.5, 0, 0.88), (0.575, 0.725, 0.275), 0.22)):
        inner = Vector(half) - Vector((bev,) * 3)
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for dz in (-1, 0, 1):
                    d = Vector((dx, dy, dz))
                    if d.length:
                        fist.append(Vector(c) + Vector((dx * inner.x, dy * inner.y, dz * inner.z)) + d.normalized() * bev)
    a = [v for v in (clear(p) for p in arm) if v is not None]
    f = [v for v in (clear(p) for p in fist) if v is not None]
    return round(min(a), 3), round(min(f), 3)


def on_forearm(elbow, wrist, up=(0.0, 0.0, 1.0)):
    """launcher()'s frame (base su, the model's) putting ELBOW at `elbow`, the X axis along the forearm to `wrist`
    and +Z toward `up`."""
    x = (Vector(wrist) - Vector(elbow)).normalized()
    z = Vector(up)
    z = (z - z.dot(x) * x).normalized()
    R = Matrix((x, z.cross(x), z)).transposed().to_4x4()
    return Matrix.Translation(Vector(elbow)) @ R @ Matrix.Translation(-Vector(ELBOW))


def _object(U, name, bm, mats):
    bm = bm.copy()
    bmesh.ops.scale(bm, vec=Vector((U.k, U.k, U.k)), verts=bm.verts)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for m in mats:
        me.materials.append(m)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def launcher(sk, M, frame=None, name='grenadier_launcher', light_spec=None, size=None):
    """The launcher placed by `frame` (a 4x4 matrix, base su: its frame in the model's; on_forearm() gives it), on
    the skeleton `sk`'s units, at `size` (ks, kl; SIZE if None); returns its objects (not yet hung on a joint): the
    body and the `muzzle` point (its X axis along the shot). The module's measures (MUZZLE, STRUT_FOOT,
    CABLE_SOCKET...) are back at SIZE afterwards, whatever `size` was."""
    set_size(*(size or SIZE))
    try:
        U = sk.u
        frame = frame or Matrix.Identity(4)
        bm = parts(light_spec)
        muzzle = Vector(MUZZLE)
    finally:
        set_size(*SIZE)
    bmesh.ops.transform(bm, matrix=frame, verts=bm.verts)
    mats = [M['grenadier_launcher_metal'], M['dark'], M['rubber'], M['frame'], M['edge'], M['bright'], M['amber'],
            M['grenadier_launcher_hot']]
    body = _object(U, name, bm, mats)
    bm.free()
    mz = geo.empty('muzzle', U.p(frame @ muzzle))
    mz.rotation_euler = (frame.to_3x3() @ Matrix.Rotation(-_T, 3, 'Y')).to_euler()
    return [body, mz]


def build(sk, M, light_spec=None, size=None):
    """For the live runner: the launcher in its own frame at the model's origin, on the skeleton's part."""
    objs = launcher(sk, M, light_spec=light_spec, size=size)
    for o in objs:
        o.parent = sk.part
    return objs
