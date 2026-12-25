"""The render tool's test rig: test_tank's hull and turret with a long barrel, hinged at the turret's front, raised
33 degrees in `idle` and level in `move`; its turret is declared `raised` in `idle` alone. Pointing south, the raised
barrel reaches down the screen past a unit standing beside the hull. Points: `breech` at the hinge, `muzzle` at the
barrel's end.
tools/render/tests/test_render_layers.py relies on these sizes and positions."""
import math

import bpy

BARREL = 3.0                  # the barrel's length from its hinge
RAISED = math.radians(33)     # its pitch in idle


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
box('stripe', (0.2, 0.6, 0.02), (-0.35, 0, 0.21), team, hull)
empty('turret_pivot', (0.1, 0, 0.2), hull)                            # world (0.1, 0, 0.5)
turret = box('turret', (0.5, 0.5, 0.2), (0.1, 0, 0.6), steel, asset)  # world z 0.5 to 0.7
gun = empty('_gun', (0.2, 0, 0.05), turret)                           # the barrel's hinge: world (0.3, 0, 0.65)
box('barrel', (BARREL, 0.08, 0.08), (BARREL / 2, 0, 0), steel, gun)
empty('breech', (0, 0, 0), gun)
empty('muzzle', (BARREL, 0, 0), gun)                                  # raised: world (2.816, 0, 2.284)

# idle: frame 1, the barrel raised; move: frame 2, level.
gun.rotation_mode = 'XYZ'
for frame, pitch in ((1, RAISED), (2, 0.0)):
    gun.rotation_euler = (0.0, -pitch, 0.0)
    gun.keyframe_insert('rotation_euler', index=1, frame=frame)
bpy.context.scene.frame_set(1)
