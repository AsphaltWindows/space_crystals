"""The test tank with a barrel a metre long and, when the environment variable TURRET_CASTER is set, a `turret_caster`
cylinder at the pivot. tools/render/tests/test_render_caster.py relies on these sizes and positions."""
import math
import os

import bpy


def material(name, rgb, rough=0.5, metal=0.0):
    m = bpy.data.materials.new(name)
    if m.node_tree is None or not m.node_tree.nodes:
        m.use_nodes = True
    p = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    p.inputs['Base Color'].default_value = (*rgb, 1.0)
    p.inputs['Roughness'].default_value = rough
    p.inputs['Metallic'].default_value = metal
    return m


def link(obj, parent):
    bpy.context.scene.collection.objects.link(obj)
    obj.parent = parent
    return obj


def box(name, size, loc, mat, parent):
    """A box centred at `loc` (in its parent's space)."""
    hx, hy, hz = (s / 2 for s in size)
    verts = [(x, y, z) for x in (-hx, hx) for y in (-hy, hy) for z in (-hz, hz)]
    faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.materials.append(mat)
    o = link(bpy.data.objects.new(name, me), parent)
    o.location = loc
    return o


def empty(name, loc, parent):
    o = link(bpy.data.objects.new(name, None), parent)
    o.location = loc
    return o


team = material('TeamColor', (0.8, 0.1, 0.1), rough=0.45)
olive = material('olive', (0.25, 0.3, 0.15))
steel = material('steel', (0.2, 0.2, 0.22), rough=0.35, metal=0.6)

asset = empty('Asset', (0, 0, 0), None)
hull = box('hull', (1.2, 0.8, 0.4), (0, 0, 0.3), olive, asset)        # world z 0.1 to 0.5
box('stripe', (0.2, 0.6, 0.02), (-0.35, 0, 0.21), team, hull)         # world (-0.35, 0, 0.51)
empty('turret_pivot', (0.1, 0, 0.2), hull)                            # world (0.1, 0, 0.5)
empty('_helper', (0.5, 0, 0), hull)                                   # ignored: its name begins with _
turret = box('turret', (0.5, 0.5, 0.2), (0.1, 0, 0.6), steel, asset)  # world z 0.5 to 0.7
box('barrel', (1.0, 0.1, 0.1), (0.5, 0, 0), steel, turret)            # world x 0.1 to 1.1, z 0.55 to 0.65
empty('muzzle', (1.0, 0, 0), turret)                                  # world (1.1, 0, 0.6)


def cylinder(name, radius, depth, loc, mat, parent, sides=32):
    """An upright cylinder centred at `loc` (in its parent's space)."""
    verts = [(radius * math.cos(2 * math.pi * i / sides), radius * math.sin(2 * math.pi * i / sides), z)
             for z in (-depth / 2, depth / 2) for i in range(sides)]
    faces = [(i, (i + 1) % sides, sides + (i + 1) % sides, sides + i) for i in range(sides)]
    faces += [tuple(reversed(range(sides))), tuple(range(sides, 2 * sides))]
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.materials.append(mat)
    o = link(bpy.data.objects.new(name, me), parent)
    o.location = loc
    return o


if os.environ.get('TURRET_CASTER'):
    cylinder('turret_caster', 0.2, 0.2, (0, 0, 0), steel, turret)     # world z 0.5 to 0.7 about the pivot's vertical

# idle: frame 1; move: frames 2 and 3, the hull and turret 0.06 higher at 3.
for obj, z in ((hull, 0.3), (turret, 0.6)):
    for frame, dz in ((1, 0.0), (2, 0.0), (3, 0.06)):
        obj.location.z = z + dz
        obj.keyframe_insert('location', index=2, frame=frame)
bpy.context.scene.frame_set(1)
