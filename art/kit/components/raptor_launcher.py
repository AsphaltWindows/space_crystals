"""The Raptor's launcher (component): what turns on the GDO's light missile truck, the contract's part `turret`
(artifacts/designer/design/factions/gdo/units/raptor.md: "a box of tubes, not an open rail launcher"; TurnAngle
+-30 degrees).

Look: the concept the user approved, RA7b (artifacts/art_director/previews/raptor/concept.jpg), and the views approved
on 2026-12-23 (previews/raptor/views.jpg; the paintings in scratch vehicles/views_raptor/paint/RAV1-C-*.png). A closed
box of six missile tubes in charcoal gunmetal a step lighter than the truck's (so it separates from the hull), its
chamfered edges a soft mid grey (#7c7e82, rough 0.6: they read without glinting), its back corners cut
off all round; the front face framed by a light grey trim with chamfered corners, six pale, rounded missile caps in
two rows of three set in dark tube mouths; a yellow-and-black warning band round the box just behind the face; plain
riveted panels on the sides and top; the back a closed plate with a riveted access panel and two vent slots; under
it a short, very dark round pedestal with a collar and a flange. The launcher sits level.

Which views govern (the Art Director's notes, 2026-12-23): the side views (RAV1-C-truck_left/right) govern its height
(its top at about 53 su; the truck's front view draws it 7 su higher) and length (about 29 su with its caps); the
launcher's own front, back and side views (RAV1-C-launcher) govern the pedestal and the ring under it (about 18 su
across, narrower than the box; the launcher's top view draws the ring wider than the box, overruled). Its width from
the truck's front and back views (22.8 with the band). The truck's views and RA7b draw it level (the launcher's own
side view and the block-out tilt it 6 degrees nose-up: not followed).

The turret's own frame (the contract): origin on the ground under the hull's `turret_pivot` (-24, 0, 32), +X the
launcher's line, +Z up, +Y its left; places in su (1 su = 1 native px at 64 px per tile, the model at its true size:
geo.Units(1.0)). `muzzle`, `muzzle.001` ... `muzzle.005`: one empty per tube, at its cap's tip, in the order the
tubes fire (top row left to right as the launcher looks forward, then the bottom row; each carries the custom
property `tube` 0-5): the Raptor fires one homing missile per attack, so each shot can leave from its own tube.
For the asset's model.py: the part is named `turret` (`name=`), a direct child of `Asset`, its empty at (-24, 0, 0).

Measures (su): the box 29.0 long over its caps (x -19.8 to +9.2 from the pivot), 22.0 wide (22.7 over the band and
trim), 14.7 tall at its body (z 39.3 to 54.0: the underside 1 su below the trim's, so it reads as a box over the deck;
the trim keeps z 40.3 to 54.0, 54.35 over the band); its back cut off by 2.0 all round; the band x +0.5 to +5.8
(5.3 wide; parallel diagonal stripes, 3.5 su each, 7 su apart along the band); the trim x +5.8 to +8.2, 2.3 su broad,
its corners cut 2.2, its front
outer edge chamfered 0.8 (so its corners clear the cab's back); the tubes
on a 5.8 x 4.6 grid, their mouths r 2.05, caps r 1.8 standing 1.6 proud; the pedestal r 5.0, z 34.6 to 39.3, with a
collar and a flange r 5.6. The fixed, bolted ring under it (r 9, z 32 to 34.6) belongs to the hull (raptor_hull.py).

Departures: the box sits 4.1 su further back over its pedestal than painted (its centre 4.5 behind the pivot; painted
0.7): with the painted place its front corners would sweep into the cab's back within the +-30 degree turn (the box's
bottom, z 39.3, is below the cab's roof, 44). The launcher stands 1 su higher than the views' 53 (its top 54.35): the
client draws it over the hull, and lower, the trim's lower corner, behind the cab in 3D, was drawn over the cab's roof
at the 33.75 degree facings (up to 11 px at 128; none now, with the box's underside lowered to 39.3 behind the
trim: the trim, not the box, was what the client drew over the roof). The bolted ring is the hull's, not the turret's (it doesn't turn): the
client draws the turret over the hull, and the ring, 9 su round the pivot at deck height, is hidden by the cab from the
facings that look over the bonnet.

Shape helpers (`cyl`, `blk`, `lug`, `torus`, `disc_ring`, `bolts`, `obj`: copied from the Seeker's seeker_gun.py; `loft`,
`sprism`, `clip_z`, `dome`, `octagon`) are shared with raptor_hull.py.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from kit import geo
from kit.components.forms import merge

U = geo.Units(1.0)          # true su

# -- the launcher's measures (su, the turret's frame: x from the pivot, z from the ground) ---------------------------
PIVOT_Z = 32.0
BOX_X = (-19.8, 5.8)        # the box (its front hidden behind the trim)
BOX_W, BOX_Z = 11.0, (40.3, 54.0)
BOX_LO = 39.3                # the box's and band's underside (the trim's stays at BOX_Z[0])
CORNER = 1.6                 # the box's long edges cut off
BACK_CUT = 2.0               # the back cut off all round
BAND_X, BAND_OUT = (0.5, 5.8), 0.35
TRIM_X, TRIM_C, TRIM_BEVEL = (5.8, 8.2), 2.2, 0.8
FACE = (9.0, 42.4, 51.9)     # the trim's opening: half width, bottom, top
TUBE_Y, TUBE_Z = (5.8, 0.0, -5.8), (49.45, 44.85)   # left to right as the launcher looks forward; top row first
TUBE_R, CAP_R, CAP_TIP = 2.05, 1.8, 9.2
PED_R, PED_Z = 5.0, (34.6, 39.3)


# -- materials --------------------------------------------------------------------------------------------------------

def _bsdf(m):
    return next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')


def stripes(name, c1, c2, period_su, rough=0.5):
    """Diagonal warning stripes of c1 and c2 (equal widths, `period_su` apart along each axis), in the object's own
    coordinates (they turn with the part): bands of constant x + y + z, so the two sides are mirror images and the top
    and bottom carry parallel diagonals (the views and RA7b)."""
    m = geo.material(name, c1, rough)
    nt = m.node_tree
    b = _bsdf(m)
    tc = nt.nodes.new('ShaderNodeTexCoord')
    sep = nt.nodes.new('ShaderNodeSeparateXYZ')
    nt.links.new(tc.outputs['Object'], sep.inputs[0])
    s1 = nt.nodes.new('ShaderNodeMath')
    s1.operation = 'ADD'
    nt.links.new(sep.outputs['X'], s1.inputs[0])
    nt.links.new(sep.outputs['Y'], s1.inputs[1])
    s2 = nt.nodes.new('ShaderNodeMath')
    s2.operation = 'ADD'
    nt.links.new(s1.outputs[0], s2.inputs[0])
    nt.links.new(sep.outputs['Z'], s2.inputs[1])
    dv = nt.nodes.new('ShaderNodeMath')
    dv.operation = 'DIVIDE'
    nt.links.new(s2.outputs[0], dv.inputs[0])
    dv.inputs[1].default_value = period_su * geo.SU
    fr = nt.nodes.new('ShaderNodeMath')
    fr.operation = 'FRACT'
    nt.links.new(dv.outputs[0], fr.inputs[0])
    lt = nt.nodes.new('ShaderNodeMath')
    lt.operation = 'LESS_THAN'
    nt.links.new(fr.outputs[0], lt.inputs[0])
    lt.inputs[1].default_value = 0.5
    mix = nt.nodes.new('ShaderNodeMix')
    mix.data_type = 'RGBA'
    ca, cb = [i for i in mix.inputs if i.type == 'RGBA'][:2]
    ca.default_value, cb.default_value = geo.lin(c2), geo.lin(c1)
    nt.links.new(lt.outputs[0], next(i for i in mix.inputs if i.type == 'VALUE'))
    nt.links.new(next(o for o in mix.outputs if o.type == 'RGBA'), b.inputs['Base Color'])
    return m


def materials():
    """The launcher's materials (named cmp:raptor_launcher_* in the live scene)."""
    m = geo.material
    return {
        'raptor_launcher_box': m('raptor_launcher_box', '#46484c', rough=0.5, metal=0.15),    # a step lighter than the body
        'raptor_launcher_edge': m('raptor_launcher_edge', '#7c7e82', rough=0.6, metal=0.1),   # its chamfers (diffuse)
        'raptor_launcher_ped': m('raptor_launcher_ped', '#1e1f22', rough=0.55, metal=0.3),    # the pedestal
        'raptor_launcher_trim': m('raptor_launcher_trim', '#a9adb2', rough=0.4, metal=0.35),  # the face's trim
        'raptor_launcher_cap': m('raptor_launcher_cap', '#d8d6cc', rough=0.45),               # the pale caps
        'raptor_launcher_mouth': m('raptor_launcher_mouth', '#17181a', rough=0.7),            # face, mouths, vents
        'raptor_launcher_band': stripes('raptor_launcher_band', '#e2ad14', '#1c1c1c', 7.0, rough=0.5),
    }


SLOTS = ('raptor_launcher_box', 'raptor_launcher_edge', 'raptor_launcher_ped', 'raptor_launcher_trim',
         'raptor_launcher_cap', 'raptor_launcher_mouth', 'raptor_launcher_band')
BOX, EDGE, PED, TRIM, CAP, MOUTH, BAND = range(len(SLOTS))


# -- shapes (su), shared with raptor_hull.py --------------------------------------------------------------------------

def frame_z(d):
    """A rotation taking +Z to the direction d."""
    z = Vector(d).normalized()
    a = Vector((1, 0, 0)) if abs(z.x) < 0.9 else Vector((0, 1, 0))
    x = a.cross(z).normalized()
    return Matrix((x, z.cross(x), z)).transposed()


def rot(r):
    """Euler degrees (x, y, z) or a 3x3 matrix, as a 3x3 matrix."""
    if r is None:
        return Matrix.Identity(3)
    if isinstance(r, Matrix):
        return r.to_3x3()
    from mathutils import Euler
    return Euler([math.radians(a) for a in r]).to_matrix()


def _flat(bm, s):
    for f in bm.faces:
        f.material_index, f.smooth = s, False
    return bm


def _bevel(bm, bevel, edge, edges=None, segs=1):
    """Chamfers `edges` (all by default) by `bevel`; the chamfers in slot `edge` if given; flat."""
    if bevel <= 0:
        return bm
    res = bmesh.ops.bevel(bm, geom=list(bm.edges) if edges is None else edges, offset=bevel, offset_type='OFFSET',
                          segments=segs, profile=0.5, affect='EDGES', clamp_overlap=True)
    for f in res['faces']:
        if edge is not None:
            f.material_index = edge
        f.smooth = False
    return bm


def cyl(a, b, r, s=0, segs=12, caps=True, r2=None, smooth=True):
    """A cylinder (or cone, `r2`) from a to b; its sides smooth, its caps flat."""
    a, b = Vector(a), Vector(b)
    d = b - a
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=caps, cap_tris=False, segments=segs, radius1=r,
                          radius2=r if r2 is None else r2, depth=d.length)
    bmesh.ops.transform(bm, matrix=Matrix.Translation((a + b) / 2) @ frame_z(d).to_4x4(), verts=bm.verts)
    for f in bm.faces:
        f.material_index = s
        f.smooth = smooth and len(f.verts) == 4
    return bm


def blk(c, size, s=0, r=None, bevel=0.0, edge=None, segs=1):
    """A box of `size` centred at c, turned by r (Euler degrees or a matrix), its edges chamfered by `bevel` (the
    chamfers in slot `edge` if given); flat shaded."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=Vector(size), verts=bm.verts)
    _flat(bm, s)
    _bevel(bm, bevel, s if edge is None else edge, segs=segs)
    bmesh.ops.transform(bm, matrix=Matrix.Translation(Vector(c)) @ rot(r).to_4x4(), verts=bm.verts)
    return bm


def lug(c, R, w, l, h, s=0, rc=1.0, ch=0.22, crown=0.12, n=3, sink=0.3):
    """A rounded tread lug (a pebble): a rounded rectangle w (local x) by l (local y), corner radius rc (n segments a
    corner), standing h tall along local z from c (its foot sunk `sink`), its top edge chamfered by ch and crowned by
    `crown`; turned by the 3x3 R. The sides smooth, the chamfer flat (it catches the light), the top softly round."""
    rc = min(rc, w / 2 - 0.05, l / 2 - 0.05)

    def outline(inset):
        hx, hy, r = w / 2 - inset, l / 2 - inset, max(rc - inset, 0.05)
        pts = []
        for cx, cy, a0 in ((hx - r, hy - r, 0), (-hx + r, hy - r, 90), (-hx + r, -hy + r, 180), (hx - r, -hy + r, 270)):
            for k in range(n + 1):
                a = math.radians(a0 + 90 * k / n)
                pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
        return pts
    o, t = outline(0.0), outline(ch)
    bm = bmesh.new()
    bot = [bm.verts.new((x, y, -sink)) for x, y in o]
    mid = [bm.verts.new((x, y, h - ch)) for x, y in o]
    top = [bm.verts.new((x, y, h)) for x, y in t]
    cen = bm.verts.new((0.0, 0.0, h + crown))
    N = len(o)
    for i in range(N):
        j = (i + 1) % N
        for vs, sm in (((bot[i], bot[j], mid[j], mid[i]), True), ((mid[i], mid[j], top[j], top[i]), False),
                       ((top[i], top[j], cen), True)):
            f = bm.faces.new(vs)
            f.material_index, f.smooth = s, sm
    bmesh.ops.transform(bm, matrix=Matrix.Translation(Vector(c)) @ rot(R).to_4x4(), verts=bm.verts)
    return bm


def torus(c, axis, R, r, s=0, segs=24, tsegs=8, squash=1.0):
    """A ring of radius R round `axis` through c, its tube r thick (`squash` scales the tube along the axis)."""
    F = frame_z(axis)
    c = Vector(c)
    bm = bmesh.new()
    rings = []
    for i in range(segs):
        a = 2 * math.pi * i / segs
        rad = Vector((math.cos(a), math.sin(a), 0))
        rings.append([bm.verts.new(c + F @ (rad * (R + r * math.cos(2 * math.pi * j / tsegs)) +
                                           Vector((0, 0, squash * r * math.sin(2 * math.pi * j / tsegs)))))
                      for j in range(tsegs)])
    for i in range(segs):
        r0, r1 = rings[i], rings[(i + 1) % segs]
        for j in range(tsegs):
            k = (j + 1) % tsegs
            f = bm.faces.new((r0[j], r0[k], r1[k], r1[j]))
            f.smooth, f.material_index = True, s
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def disc_ring(c, axis, r_out, r_in, h, s=0, segs=32):
    """A flat ring (a washer) of height h round `axis`, centred at c."""
    F = frame_z(axis)
    c = Vector(c)
    bm = bmesh.new()
    lay = []
    for z in (-h / 2, h / 2):
        lay.append(([bm.verts.new(c + F @ Vector((r_out * math.cos(2 * math.pi * i / segs),
                                                   r_out * math.sin(2 * math.pi * i / segs), z))) for i in range(segs)],
                    [bm.verts.new(c + F @ Vector((r_in * math.cos(2 * math.pi * i / segs),
                                                   r_in * math.sin(2 * math.pi * i / segs), z))) for i in range(segs)]))
    (o0, i0), (o1, i1) = lay
    for i in range(segs):
        k = (i + 1) % segs
        for quad, sm in (((o0[i], o0[k], o1[k], o1[i]), True), ((i0[i], i1[i], i1[k], i0[k]), True),
                         ((o1[i], o1[k], i1[k], i1[i]), False), ((o0[i], i0[i], i0[k], o0[k]), False)):
            f = bm.faces.new(quad)
            f.smooth, f.material_index = sm, s
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def bolts(c, axis, R, n, r, h, s=0, start=0.0, segs=6):
    """n bolt heads (hexagonal, r across, h tall) on a circle of radius R round `axis` through c, standing along it."""
    F = frame_z(axis)
    out = []
    for i in range(n):
        a = math.radians(start) + 2 * math.pi * i / n
        p = Vector(c) + F @ Vector((R * math.cos(a), R * math.sin(a), 0))
        out.append(cyl(p, p + F @ Vector((0, 0, h)), r, s, segs=segs))
    return merge(*out)


def dome(c, axis, r, depth, s=0, segs=14, rings=4):
    """A rounded cap (a rivet head, a missile's nose): a half ellipsoid of radius r standing `depth` along `axis`
    from its base circle at c; smooth, its base closed."""
    F = frame_z(axis)
    c = Vector(c)
    bm = bmesh.new()
    loops = []
    for k in range(rings):
        t = (math.pi / 2) * k / rings
        rr, zz = r * math.cos(t), depth * math.sin(t)
        loops.append([bm.verts.new(c + F @ Vector((rr * math.cos(2 * math.pi * i / segs),
                                                   rr * math.sin(2 * math.pi * i / segs), zz))) for i in range(segs)])
    tip = bm.verts.new(c + F @ Vector((0, 0, depth)))
    for l0, l1 in zip(loops, loops[1:]):
        for i in range(segs):
            k = (i + 1) % segs
            bm.faces.new((l0[i], l0[k], l1[k], l1[i]))
    for i in range(segs):
        bm.faces.new((loops[-1][i], loops[-1][(i + 1) % segs], tip))
    bm.faces.new(list(reversed(loops[0])))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index, f.smooth = s, len(f.verts) <= 4
    return bm


def rivets(pts, axis, s=0, r=0.45, depth=0.3):
    """Rivet heads (0.9 su across: the finish detail's floor is 0.5) at the points, standing along `axis`."""
    return merge(*[dome(p, axis, r, depth, s, segs=10, rings=3) for p in pts])


def octagon(w, z0, z1, c):
    """The (y, z) corners of a box section |y| <= w, z0..z1, its four corners cut off by c (counter-clockwise seen
    from +X)."""
    return [(w, z0 + c), (w, z1 - c), (w - c, z1), (-w + c, z1), (-w, z1 - c), (-w, z0 + c), (-w + c, z0), (w - c, z0)]


def loft(sections, s=0, caps=(True, True), bevel=0.0, edge=None):
    """A solid through sections [(x, [(y, z), ...]), ...] (each the same number of points, counter-clockwise seen
    from +X), capped at both ends; flat; its edges chamfered by `bevel` (chamfers in slot `edge`)."""
    bm = bmesh.new()
    rings = [[bm.verts.new((x, y, z)) for y, z in pts] for x, pts in sections]
    n = len(rings[0])
    for r0, r1 in zip(rings, rings[1:]):
        for i in range(n):
            k = (i + 1) % n
            bm.faces.new((r0[i], r0[k], r1[k], r1[i]))
    if caps[0]:
        bm.faces.new(list(reversed(rings[0])))
    if caps[1]:
        bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    _flat(bm, s)
    return _bevel(bm, bevel, s if edge is None else edge)


def sprism(profile, s=0, y=None, hw=None, bevel=0.0, edge=None, skip=None):
    """A block on the side-view polygon `profile` [(x, z), ...]: extruded across y from y[0] to y[1], or, with `hw`
    (a function of z, linear over the profile so its sides stay flat), symmetric between -hw(z) and +hw(z). Flat;
    its edges chamfered by `bevel` (chamfers in slot `edge`) except those `skip(edge)` names."""
    bm = bmesh.new()
    if hw is not None:
        L = [bm.verts.new((x, -hw(z), z)) for x, z in profile]
        R = [bm.verts.new((x, hw(z), z)) for x, z in profile]
    else:
        L = [bm.verts.new((x, y[0], z)) for x, z in profile]
        R = [bm.verts.new((x, y[1], z)) for x, z in profile]
    n = len(profile)
    bm.faces.new(R)
    bm.faces.new(list(reversed(L)))
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((L[i], L[j], R[j], R[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    _flat(bm, s)
    edges = [e for e in bm.edges if skip is None or not skip(e)]
    return _bevel(bm, bevel, s if edge is None else edge, edges)


def clip_z(poly, lo, hi):
    """The polygon [(x, z), ...] clipped to lo <= z <= hi (Sutherland-Hodgman)."""
    def cut(pts, keep, at):
        out = []
        for i in range(len(pts)):
            p, q = pts[i - 1], pts[i]
            kp, kq = keep(p), keep(q)
            if kq:
                if not kp:
                    out.append(at(p, q))
                out.append(q)
            elif kp:
                out.append(at(p, q))
        return out

    def at_z(z0):
        def f(p, q):
            t = (z0 - p[1]) / (q[1] - p[1])
            return (p[0] + t * (q[0] - p[0]), z0)
        return f
    pts = cut(list(poly), lambda p: p[1] >= lo, at_z(lo))
    if pts:
        pts = cut(pts, lambda p: p[1] <= hi, at_z(hi))
    return pts


def obj(name, bm, mats, parent=None):
    """An object from a BMesh in su (its faces' smooth flags kept), the object at its parent's origin; only the
    slots of `mats` its faces use, in that order."""
    used = sorted({f.material_index for f in bm.faces})
    remap = {k: i for i, k in enumerate(used)}
    for f in bm.faces:
        f.material_index = remap[f.material_index]
    bmesh.ops.scale(bm, vec=Vector((U.k, U.k, U.k)), verts=bm.verts)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for k in used:
        me.materials.append(mats[k])
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    o.parent = parent
    return o


# -- the launcher ----------------------------------------------------------------------------------------------------

def pedestal():
    """The short, very dark pedestal on the hull's ring: a collar at its foot, a flange under the box."""
    z0, z1 = PED_Z
    return merge(cyl((0, 0, z0), (0, 0, z1), PED_R, PED, segs=28),
                 cyl((0, 0, z0), (0, 0, z0 + 0.7), PED_R + 0.6, PED, segs=28),
                 cyl((0, 0, z1 - 0.7), (0, 0, z1), PED_R + 0.6, PED, segs=28),
                 bolts((0, 0, z1 - 0.7), (0, 0, -1), PED_R + 0.1, 8, 0.4, 0.3, PED, start=22.5))


def box():
    """The tube box: its long edges cut off, its back cut off all round, chamfers lighter; rivets on the plain
    side and top panels; on the back a riveted access panel and two vent slots; the warning band round it behind
    the face."""
    x0, x1 = BOX_X
    zt, z1 = BOX_Z
    z0 = BOX_LO
    w = BOX_W
    sec = octagon(w, z0, z1, CORNER)
    back = octagon(w - BACK_CUT, z0 + BACK_CUT, z1 - BACK_CUT, CORNER)
    # the box ends inside the band; the band's underside rises from the box's to the trim's
    b = [loft([(x0, back), (x0 + BACK_CUT, sec), (BAND_X[0] + 0.5, sec)], BOX, bevel=0.5, edge=EDGE)]
    o = BAND_OUT
    b.append(loft([(BAND_X[0], octagon(w + o, z0 - o, z1 + o, CORNER + 0.15)),
                   (BAND_X[1], octagon(w + o, zt - o, z1 + o, CORNER + 0.15))], BAND))
    # rivets: each side's four corners and two more along its middle, the top's four corners
    for sy in (1, -1):
        pts = [(x, sy * w, z) for x in (x0 + 3.6, -7.2, BAND_X[0] - 1.6) for z in (z0 + 2.2, z1 - 2.2)]
        b.append(rivets(pts, (0, sy, 0), BOX))
    b.append(rivets([(x, y, z1) for x in (x0 + 3.6, BAND_X[0] - 1.6) for y in (w - 2.4, -w + 2.4)], (0, 0, 1), BOX))
    # the back: the access panel with a bolt in each corner, two vent slots under it, a rivet in each corner
    xb = x0
    b.append(blk((xb - 0.2, 0, z0 + 8.4), (0.4, 9.0, 4.0), BOX, bevel=0.15, edge=EDGE))
    b.append(rivets([(xb - 0.4, y, z) for y in (3.7, -3.7) for z in (z0 + 6.9, z0 + 9.9)], (-1, 0, 0), BOX, r=0.35,
                    depth=0.22))
    for zz in (z0 + 3.4, z0 + 4.7):
        b.append(blk((xb - 0.04, 0, zz), (0.1, 5.6, 0.7), MOUTH))
    b.append(rivets([(xb, y, z) for y in (6.8, -6.8) for z in (z0 + 3.2, z1 - 3.2)], (-1, 0, 0), BOX))
    return merge(*b)


def face():
    """The face: the light trim with its corners cut, the dark face inside it, six dark tube mouths with pale,
    rounded missile caps."""
    t0, t1 = TRIM_X
    z0, z1 = BOX_Z
    o = BAND_OUT
    outer = octagon(BOX_W + o, z0 - o, z1 + o, TRIM_C)
    fw, f0, f1 = FACE
    inner = octagon(fw, f0, f1, 1.0)
    bm = bmesh.new()
    rings = [[bm.verts.new((x, y, z)) for y, z in pts] for x, pts in ((t0, outer), (t1, outer), (t1, inner),
                                                                       (t0, inner))]
    n = len(outer)
    for r0, r1 in zip(rings, rings[1:] + rings[:1]):
        for i in range(n):
            k = (i + 1) % n
            bm.faces.new((r0[i], r0[k], r1[k], r1[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    _flat(bm, TRIM)
    outer_front, inner_front = set(rings[1]), set(rings[2])
    _bevel(bm, TRIM_BEVEL, TRIM, [e for e in bm.edges if set(e.verts) <= outer_front])   # its front corners cut back
    _bevel(bm, 0.25, TRIM, [e for e in bm.edges if all(abs(v.co.x - t1) < 1e-4 and abs(v.co.y) <= fw + 1e-3 and
                                                       f0 - 1e-3 <= v.co.z <= f1 + 1e-3 for v in e.verts)])
    b = [bm, loft([(t0 - 0.2, inner), (t0 + 1.0, inner)], MOUTH)]
    for zz in TUBE_Z:
        for yy in TUBE_Y:
            b.append(cyl((t0 + 1.0, yy, zz), (t0 + 2.1, yy, zz), TUBE_R, MOUTH, segs=20))
            b.append(dome((t0 + 2.1 - 0.1, yy, zz), (1, 0, 0), CAP_R, CAP_TIP - (t0 + 2.0), CAP, segs=16, rings=4))
    return merge(*b)


def turret(M, parent=None, name='raptor_launcher'):
    """The turret's meshes under an empty `name` (the contract's part), in its own frame; returns the empty."""
    root = geo.empty(name)
    root.parent = parent
    mats = [M[k] for k in SLOTS]
    obj(name + '_pedestal', pedestal(), mats, root)
    obj(name + '_box', box(), mats, root)
    obj(name + '_face', face(), mats, root)
    i = 0
    for zz in TUBE_Z:
        for yy in TUBE_Y:
            e = geo.empty('muzzle' if i == 0 else f'muzzle.{i:03d}', U.p(CAP_TIP, yy, zz), parent=root)
            e['tube'] = i
            i += 1
    return root


def build(sk, M):
    """For the live runner: the turret in its own frame at the model's origin."""
    return turret(M, parent=sk.part)
