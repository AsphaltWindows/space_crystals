"""Shapes for the components: smooth forms from metaballs, coloured by where their faces lie, cut into the segments
that hang on the joints; plates laid on a surface. Places and sizes in base su; `mesh` converts to Blender units.
"""
import math

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree

F = 0.575      # a lone metaball's visible radius per unit radius (stiffness 2, threshold 0.6)
RES = 0.11     # base su: the metaball surface's resolution
UP = 20.0      # metaballs are built this much larger, then shrunk: their resolution has a floor of 0.005 units



# -- metaballs ------------------------------------------------------------------------------------------------------

def ell(c, r, rot=None):
    """An ellipsoid element: centre, visible radii (su), turned by Euler degrees."""
    return ('ELLIPSOID', Vector(c), Vector(r), rot)


def cap(a, b, r):
    """A capsule element from a to b, visible radius r (su)."""
    return ('CAPSULE', (Vector(a), Vector(b)), r, None)


def lerp(a, b, t):
    return Vector(a).lerp(Vector(b), t)


def field(U, name, elems, res=RES):
    """The smooth surface through metaball elements, as a BMesh in base su, `res` su fine."""
    k = U.k
    mb = bpy.data.metaballs.new('mb_' + name)
    mb.resolution = mb.render_resolution = UP * res * k
    mb.threshold = 0.6
    for kind, co, r, rot in elems:
        e = mb.elements.new()
        e.stiffness = 2.0
        if kind == 'ELLIPSOID':
            e.type = 'ELLIPSOID'
            e.co = UP * k * co
            e.radius = UP * k
            e.size_x, e.size_y, e.size_z = (v / F for v in r)
            if rot:
                e.rotation = Euler([math.radians(a) for a in rot]).to_quaternion()
        else:
            a, b = co
            d = b - a
            e.type = 'CAPSULE'
            e.co = UP * k * (a + b) / 2
            e.radius = UP * k * r / F
            e.size_x = UP * k * d.length / 2
            e.rotation = Vector((1, 0, 0)).rotation_difference(d.normalized())
    ob = bpy.data.objects.new('mb_' + name, mb)
    bpy.context.scene.collection.objects.link(ob)
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(ob)
    bpy.data.metaballs.remove(mb)
    bm = bmesh.new()
    bm.from_mesh(me)
    bpy.data.meshes.remove(me)
    bmesh.ops.scale(bm, vec=Vector((1, 1, 1)) / (UP * k), verts=bm.verts)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=0.1 * res)         # no duplicate points or sliver faces
    bmesh.ops.dissolve_degenerate(bm, dist=0.1 * res, edges=bm.edges)
    return bm


def paint(bm, rule):
    """Sets each face's material slot by `rule(centre, normal)` (base su)."""
    for f in bm.faces:
        f.material_index = rule(f.calc_center_median(), f.normal)


def cut(bm, keep):
    """A copy of `bm` with only the faces whose centre `keep` accepts."""
    c = bm.copy()
    bmesh.ops.delete(c, geom=[f for f in c.faces if not keep(f.calc_center_median())], context='FACES')
    return c


def mesh(U, name, bm, mats, smooth=True, flat=()):
    """An object from a BMesh in base su: its vertices where they stand (Blender units), the object at the origin.
    Faces of the slots in `flat` are shaded flat (a glossy pane, no highlight smeared along its creases)."""
    bm = bm.copy()
    bmesh.ops.scale(bm, vec=Vector((U.k, U.k, U.k)), verts=bm.verts)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for p in me.polygons:
        p.use_smooth = smooth and p.material_index not in flat
    for m in mats:
        me.materials.append(m)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def around(c, axis_x, axis_y, s):
    """The angle (degrees) of a point round a vertical limb at (axis_x, axis_y): 0 the front, 90 its outside (side
    s: +1 left, -1 right), 180 the back, -90 the inside."""
    return math.degrees(math.atan2(s * (c.y - axis_y), c.x - axis_x))


def ramp(z, table):
    """Linear interpolation in [(z, value), ...] (z rising), held at the ends."""
    if z <= table[0][0]:
        return table[0][1]
    for (z0, v0), (z1, v1) in zip(table, table[1:]):
        if z <= z1:
            return v0 + (v1 - v0) * (z - z0) / (z1 - z0)
    return table[-1][1]


def surface(bm):
    """A ray caster on a BMesh (base su): (point, normal) where a ray from `origin` along `d` first meets it."""
    tree = BVHTree.FromBMesh(bm)

    def hit(origin, d):
        p, nrm, _, _ = tree.ray_cast(Vector(origin), Vector(d).normalized())
        return p, nrm
    return hit


def panel(name, at, normal, w_top, w_bottom, h, t, bevel):
    """A plate lying on a surface: `t` thick along `normal`, `h` tall, `w_top` wide at its top and `w_bottom` at its
    bottom, its edges rounded. A BMesh in base su."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:                                 # x: thickness, y: width, z: height
        v.co.x *= t
        v.co.z *= h
        v.co.y *= w_top if v.co.z > 0 else w_bottom
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, offset_type='OFFSET', segments=3, profile=0.5,
                    affect='EDGES', clamp_overlap=True)
    n = Vector(normal).normalized()
    up = Vector((0, 0, 1))
    up = (up - up.dot(n) * n).normalized()
    rot = Matrix((n, up.cross(n), up)).transposed()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(Vector(at)) @ rot.to_4x4(), verts=bm.verts)
    return bm


def prism(profile, width, bevel=0.0, y=0.0, segs=2):
    """A hard-surface block: the polygon `profile` [(x, z), ...] (counter-clockwise seen from +Y, base su) made
    `width` thick across Y, centred at `y`, its edges rounded by `bevel`. A BMesh in base su."""
    bm = bmesh.new()
    verts = [bm.verts.new((x, y - width / 2, z)) for x, z in profile]
    face = bm.faces.new(verts)
    face.normal_update()
    if face.normal.y > 0:
        face.normal_flip()
    ext = bmesh.ops.extrude_face_region(bm, geom=[face])
    moved = [v for v in ext['geom'] if isinstance(v, bmesh.types.BMVert)]
    bmesh.ops.translate(bm, vec=Vector((0, width, 0)), verts=moved)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if bevel > 0:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, offset_type='OFFSET', segments=segs, profile=0.5,
                        affect='EDGES', clamp_overlap=True)
    return bm


def box(x0, x1, z0, z1, width, bevel=0.0, y=0.0, segs=2):
    """`prism` of a rectangle."""
    return prism([(x0, z0), (x1, z0), (x1, z1), (x0, z1)], width, bevel, y, segs)


def merge(*bms):
    """One BMesh from several (each keeps its faces' material slots and smooth flags, its edges' smooth and seam
    flags), copied element by element: no temporary mesh datablocks (making and removing them by the hundred in the
    live Blender, which other helpers share, is the pattern behind its crash on 2026-12-18; checked equal to the old
    to_mesh/from_mesh copy). The kit's meshes carry no other layers."""
    out = bmesh.new()
    for b in bms:
        vmap = {v: out.verts.new(v.co) for v in b.verts}
        for e in b.edges:
            ne = out.edges.new((vmap[e.verts[0]], vmap[e.verts[1]]))
            ne.smooth, ne.seam = e.smooth, e.seam
        for f in b.faces:
            try:
                nf = out.faces.new([vmap[v] for v in f.verts])
            except ValueError:          # a duplicate face within one input: keep one
                continue
            nf.material_index, nf.smooth = f.material_index, f.smooth
        b.free()
    return out


def slice_plane(bm, co, no, where=lambda c: True):
    """Cut every face the plane (a point `co`, a normal `no`; base su) crosses, among those whose centre `where`
    accepts, so that each lies wholly on one side of it: a colour boundary along the plane comes out as a clean line,
    not a stair of whole faces."""
    faces = [f for f in bm.faces if where(f.calc_center_median())]
    verts = list({v for f in faces for v in f.verts})
    edges = list({e for f in faces for e in f.edges})
    bmesh.ops.bisect_plane(bm, geom=verts + edges + faces, dist=1e-5, plane_co=Vector(co),
                           plane_no=Vector(no).normalized())


def slice_line(bm, table, s, where=lambda c: True):
    """Slice along a line drawn on the front view, [(|y|, z), ...] on side s: each segment a plane along X."""
    for (y0, z0), (y1, z1) in zip(table, table[1:]):
        slice_plane(bm, (0.0, s * y0, z0), (0.0, -s * (z1 - z0), y1 - y0), where)


def trim(bm, co, no, where=lambda c: True):
    """A flat cut: remove what lies beyond the plane (the side `no` points to) among the faces whose centre `where`
    accepts, and close the opening with a flat face, so the edge is crisp."""
    faces = [f for f in bm.faces if where(f.calc_center_median())]
    verts = list({v for f in faces for v in f.verts})
    edges = list({e for f in faces for e in f.edges})
    bmesh.ops.bisect_plane(bm, geom=verts + edges + faces, dist=1e-5, plane_co=Vector(co),
                           plane_no=Vector(no).normalized(), clear_outer=True)
    holes = [e for e in bm.edges if e.is_boundary]
    if holes:
        bmesh.ops.holes_fill(bm, edges=holes, sides=0)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)


def plane3(a, b, c, up=(0, 0, 1)):
    """The plane through three points (base su): (a point, its normal turned toward `up`)."""
    a, b, c = Vector(a), Vector(b), Vector(c)
    n = (b - a).cross(c - a).normalized()
    if n.dot(Vector(up)) < 0:
        n = -n
    return a, n


def slice_side_line(bm, table, where=lambda c: True):
    """Slice along a line drawn on the side view, [(x, z), ...]: each segment a plane along Y."""
    for (x0, z0), (x1, z1) in zip(table, table[1:]):
        slice_plane(bm, (x0, 0.0, z0), (-(z1 - z0), 0.0, x1 - x0), where)


def offset_region(bm, faces, depth, axis=None, wall=None):
    """Extrude the region `faces` and move it `depth` su (negative: set in), so it stands proud of, or is set into,
    the faces round it, with walls along its boundary: a plate's crisp edge. It moves along its own normals, or, given
    `axis` (x, y) of a vertical axis, away from that axis in plan: on a sharp convex crease (a prow) the normals would
    cross and fold the region, the axis's directions don't. The walls take the slot `wall` if given (else the
    region's)."""
    faces = list(faces)
    if not faces:
        return
    slot = faces[0].material_index
    ret = bmesh.ops.extrude_face_region(bm, geom=faces)
    made = [f for f in ret['geom'] if isinstance(f, bmesh.types.BMFace)]
    bmesh.ops.delete(bm, geom=faces, context='FACES')            # the extrusion copies the region: drop the old one
    verts = [v for v in ret['geom'] if isinstance(v, bmesh.types.BMVert)]
    moved = set(verts)
    top = set()
    for f in set(made) | {f for v in verts for f in v.link_faces}:     # the result lists the region, not its walls
        if all(v in moved for v in f.verts):
            top.add(f)
            f.material_index = slot
        else:
            f.material_index = slot if wall is None else wall    # a wall: from the old boundary to the moved one
    bm.normal_update()
    moves = []
    for v in verts:
        if axis is None:
            n = sum(([f.normal for f in v.link_faces if f in top] or [v.normal]), Vector()).normalized()
        else:
            n = Vector((v.co.x - axis[0], v.co.y - axis[1], 0.0)).normalized()
        moves.append((v, n))
    for v, n in moves:
        v.co += n * depth


def side_prism(profile, half=6.0, slot=0):
    """A closed prism across Y (from -half to +half) on a polygon in the side view, [(x, z), ...] (base su), its faces
    in `slot`: a cutter."""
    bm = bmesh.new()
    a = [bm.verts.new((x, -half, z)) for x, z in profile]
    b = [bm.verts.new((x, half, z)) for x, z in profile]
    n = len(profile)
    bm.faces.new(a)
    bm.faces.new(list(reversed(b)))
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((a[i], b[i], b[j], a[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index = slot
    return bm


def subtract(bm, cutter):
    """`bm` minus the closed mesh `cutter`, in place, by Blender's exact boolean: the cut is closed by flat caps from
    the cutter's faces, which keep the cutter's slot (base su; temporary objects removed)."""
    scn = bpy.context.scene
    me, cme = bpy.data.meshes.new('_sub'), bpy.data.meshes.new('_cut')
    bm.to_mesh(me)
    cutter.to_mesh(cme)
    n = 1 + max([f.material_index for f in bm.faces] + [f.material_index for f in cutter.faces])
    slots = [bpy.data.materials.new(f'_slot{i}') for i in range(n)]   # the solver keeps indices only into real slots
    for m in (me, cme):
        for x in slots:
            m.materials.append(x)
    o, c = bpy.data.objects.new('_sub', me), bpy.data.objects.new('_cut', cme)
    scn.collection.objects.link(o)
    scn.collection.objects.link(c)
    mod = o.modifiers.new('sub', 'BOOLEAN')
    mod.operation, mod.solver, mod.object = 'DIFFERENCE', 'EXACT', c
    dg = bpy.context.evaluated_depsgraph_get()
    res = bmesh.new()
    res.from_object(o.evaluated_get(dg), dg)
    out = bpy.data.meshes.new('_res')
    res.to_mesh(out)
    res.free()
    bm.clear()
    bm.from_mesh(out)
    for x in (o, c):
        bpy.data.objects.remove(x, do_unlink=True)
    for m in (me, cme, out):
        bpy.data.meshes.remove(m)
    for x in slots:
        bpy.data.materials.remove(x)
