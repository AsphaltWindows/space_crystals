"""Meshes and materials for the asset models (artifacts/director/art/contract.md > The model's names).

Places and sizes are given in space units (su) and converted here: 1 Blender unit = 1 grid unit = 64 su, the model
built at its true size. A figure family may build at a base size and scale every place by one factor (`Units`). Every
mesh is created with its vertices where they stand (world coordinates, rest pose) and its object at the origin, so
`rig.Skeleton.attach` can hang it on a joint.
"""
import math

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

SU = 1 / 64


class Units:
    """Converts a family's base su to Blender units: `k` scales every place and size (the Colonists are modelled at
    the humans' 35 su and drawn a tenth taller)."""

    def __init__(self, k=1.0):
        self.k = k * SU

    def p(self, x, y=None, z=None):
        if y is None:
            x, y, z = x
        return Vector((x * self.k, y * self.k, z * self.k))

    def s(self, v):
        return v * self.k

    def base(self, v):
        """Blender units back to base su."""
        return Vector(v) / self.k


def lin(hex_colour):
    """'#rrggbb' (sRGB) as linear RGBA."""
    h = hex_colour.lstrip('#')
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c) + (1.0,)


def material(name, colour, rough=0.5, metal=0.0, coat=0.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes['Principled BSDF']
    b.inputs['Base Color'].default_value = lin(colour)
    b.inputs['Roughness'].default_value = rough
    b.inputs['Metallic'].default_value = metal
    if coat:
        b.inputs['Coat Weight'].default_value = coat
    return m


def team_material(rough=0.4, metal=0.0):
    """The owner's colour, shaded by the light: the contract's `TeamColor` (the render tool sets its base colour)."""
    return material('TeamColor', '#808080', rough, metal)


def light_material(name, colour):
    """A light of one fixed colour (eyes, an energy blade, a muzzle): to the camera the colour as it is, whatever the
    sun; to every other ray black, so it lights nothing (the stage's sun and ambient stay the only light) and casts
    a shadow like any surface. Not the owner's colour: that is `TeamColorGlow`."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    out = nt.nodes.new('ShaderNodeOutputMaterial')
    path = nt.nodes.new('ShaderNodeLightPath')
    dark = nt.nodes.new('ShaderNodeBsdfDiffuse')
    dark.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    emit = nt.nodes.new('ShaderNodeEmission')
    emit.inputs['Color'].default_value = lin(colour)
    emit.inputs['Strength'].default_value = 1.0
    mix = nt.nodes.new('ShaderNodeMixShader')
    nt.links.new(path.outputs['Is Camera Ray'], mix.inputs['Fac'])
    nt.links.new(dark.outputs['BSDF'], mix.inputs[1])
    nt.links.new(emit.outputs['Emission'], mix.inputs[2])
    nt.links.new(mix.outputs['Shader'], out.inputs['Surface'])
    m.cycles.emission_sampling = 'NONE'
    return m


def empty(name, at=(0.0, 0.0, 0.0), parent=None):
    o = bpy.data.objects.new(name, None)
    o.empty_display_size = 0.03
    o.location = at
    o.parent = parent
    bpy.context.scene.collection.objects.link(o)
    return o


def _object(name, bm, mat, smooth=True):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for poly in me.polygons:
        poly.use_smooth = smooth
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def _place(bm, rot=None, at=None):
    m = Matrix.Identity(4)
    if rot is not None:
        m = (rot if isinstance(rot, Matrix) else Euler([math.radians(a) for a in rot]).to_matrix()).to_4x4()
    if at is not None:
        m = Matrix.Translation(at) @ m
    bmesh.ops.transform(bm, matrix=m, verts=bm.verts)


def ellipsoid(name, at, radii, mat, rot=None, segs=16, rings=10):
    """An ellipsoid of `radii` (Blender units) centred at `at`, turned by `rot` (Euler degrees or a matrix)."""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=1.0)
    bmesh.ops.scale(bm, vec=Vector(radii), verts=bm.verts)
    _place(bm, rot, at)
    return _object(name, bm, mat)


def limb(name, a, b, ra, rb, mat, segs=12):
    """A tapered cylinder from a (radius ra) to b (radius rb), Blender units."""
    a, b = Vector(a), Vector(b)
    d = b - a
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=ra, radius2=rb, depth=d.length)
    _place(bm, Vector((0, 0, 1)).rotation_difference(d.normalized()).to_matrix(), (a + b) / 2)
    return _object(name, bm, mat)


def rbox(name, at, size, mat, bevel=0.0, rot=None, taper=(1.0, 1.0), segs=2):
    """A box of `size` centred at `at`, its top scaled by `taper` (x, y), its edges rounded by `bevel` (all Blender
    units), turned by `rot`."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for vert in bm.verts:
        if vert.co.z > 0:
            vert.co.x *= taper[0]
            vert.co.y *= taper[1]
    bmesh.ops.scale(bm, vec=Vector(size), verts=bm.verts)
    if bevel > 0:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, offset_type='OFFSET', segments=segs, profile=0.5,
                        affect='EDGES', clamp_overlap=True)
    _place(bm, rot, at)
    return _object(name, bm, mat)


def _spline(points, steps):
    """A Catmull-Rom curve through `points`, `steps` samples per span."""
    p = [Vector(q) for q in points]
    ext = [2 * p[0] - p[1]] + p + [2 * p[-1] - p[-2]]
    out = []
    for i in range(1, len(ext) - 2):
        p0, p1, p2, p3 = ext[i - 1], ext[i], ext[i + 1], ext[i + 2]
        for j in range(steps):
            t = j / steps
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t * t * t))
    out.append(p[-1])
    return out


def tube(name, points, r0, r1, mat, segs=10, flat=1.0, up=(0.0, 0.0, 1.0), steps=4, power=1.0):
    """A tube along a smooth curve through `points` (Blender units), its radius running from r0 to r1 along its
    length (eased by `power`), its section an ellipse `flat` times as thick across `up` as along it (a blade: the
    edge toward `up`)."""
    pts = _spline(points, steps)
    lengths = [0.0]
    for a, b in zip(pts, pts[1:]):
        lengths.append(lengths[-1] + (b - a).length)
    total = lengths[-1]
    upv = Vector(up)
    bm = bmesh.new()
    rings = []
    for i, p in enumerate(pts):
        t = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        n = upv - upv.dot(t) * t
        if n.length < 1e-6:
            n = t.orthogonal()
        n.normalize()
        bn = t.cross(n)
        r = r0 + (r1 - r0) * (lengths[i] / total) ** power
        rings.append([bm.verts.new(p + r * math.cos(a) * n + r * flat * math.sin(a) * bn)
                      for a in (2 * math.pi * k / segs for k in range(segs))])
    for ra, rb in zip(rings, rings[1:]):
        for k in range(segs):
            bm.faces.new((ra[k], ra[(k + 1) % segs], rb[(k + 1) % segs], rb[k]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    bm.normal_update()
    return _object(name, bm, mat)
