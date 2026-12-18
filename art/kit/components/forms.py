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


def mesh(U, name, bm, mats, smooth=True):
    """An object from a BMesh in base su: its vertices where they stand (Blender units), the object at the origin."""
    bm = bm.copy()
    bmesh.ops.scale(bm, vec=Vector((U.k, U.k, U.k)), verts=bm.verts)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for p in me.polygons:
        p.use_smooth = smooth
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
    """One BMesh from several (each keeps its faces' material slots)."""
    out = bmesh.new()
    for b in bms:
        me = bpy.data.meshes.new('_merge')
        b.to_mesh(me)
        out.from_mesh(me)
        bpy.data.meshes.remove(me)
        b.free()
    return out
