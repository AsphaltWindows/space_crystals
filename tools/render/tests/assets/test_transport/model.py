"""The render tool's test transport: a box body the size of the Subterranean Transport's Silhouette and a rear
ramp, a part of its own hinged at the body's rear bottom edge. Closed (`move`), the ramp stands as the rear face; over
`idle`, held at its end, it lowers until its far edge lies on the ground behind the body: the client, which plays
`idle` and `move` alone, draws it lowered under a standing unit. Its three leaves lower as a modeller would animate
them, each hidden from the viewport alone in its own way, which the render ignores: the middle one by its object's
rotation (in a collection hidden in the viewport), the left one by an armature's bone (the modifier shown in the render
only), the right one by a shape key (the object hidden in the viewport).
tools/render/tests/test_render_layers.py relies on these sizes and positions."""
import math

import bpy

LENGTH, WIDTH, BOTTOM, TOP = 2.0, 1.375, 0.1, 0.57    # the Subterranean Transport's Silhouette, 128 x 88 su
RAMP = 0.47        # the ramp's length from the hinge
LEAF = 0.3         # each leaf's width
THICK = 0.03
HINGE = (-LENGTH / 2, BOTTOM)    # world (x, z) of the hinge
# Lowered, the ramp's far edge touches the ground: turned about +Y by this angle from upright.
LOWERED = -math.pi + math.acos(BOTTOM / RAMP)
DOWN = 3           # the last frame of `idle`, whose first shows the ramp partly lowered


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


def box(name, x, y, z, mat, parent):
    """A box spanning `x`, `y` and `z` (each a (low, high) pair) in its parent's space."""
    verts = [(a, b, c) for a in x for b in y for c in z]
    faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.materials.append(mat)
    return link(bpy.data.objects.new(name, me), parent)


def leaf(name, y, parent):
    """A closed leaf of the ramp, in a space whose origin is the hinge: upright, behind the rear face."""
    return box(name, (-THICK, 0.0), (y - LEAF / 2, y + LEAF / 2), (0.0, RAMP), steel, parent)


def lowered(t):
    """Keys `t(angle)` closed in `move` and lowered at the end of `idle`."""
    for f, a in ((1, 0.0), (DOWN, LOWERED)):
        t(a, f)


olive = material('olive', (0.25, 0.3, 0.15))
steel = material('steel', (0.35, 0.35, 0.37), rough=0.4, metal=0.5)
team = material('TeamColor', (0.8, 0.1, 0.1), rough=0.45)

asset = link(bpy.data.objects.new('Asset', None), None)
body = box('body', (-LENGTH / 2, LENGTH / 2), (-WIDTH / 2, WIDTH / 2), (BOTTOM, TOP), olive, asset)
box('stripe', (0.0, 0.2), (-0.3, 0.3), (TOP, TOP + 0.02), team, body)
ramp = link(bpy.data.objects.new('ramp', None), asset)

# The middle leaf: its object turns about the hinge.
mid = leaf('leaf_rotated', 0.0, ramp)
hidden = bpy.data.collections.new('hidden_in_viewport')
bpy.context.scene.collection.children.link(hidden)
hidden.hide_viewport = True
hidden.objects.link(mid)
bpy.context.scene.collection.objects.unlink(mid)
mid.location = (HINGE[0], 0.0, HINGE[1])
mid.rotation_mode = 'XYZ'


def turn_object(a, f):
    mid.rotation_euler = (0.0, a, 0.0)
    mid.keyframe_insert('rotation_euler', index=1, frame=f)


lowered(turn_object)

# The left leaf: deformed by an armature whose one bone stands on the hinge.
arm = link(bpy.data.objects.new('ramp_rig', bpy.data.armatures.new('ramp_rig')), ramp)
arm.location = (HINGE[0], 0.0, HINGE[1])
bpy.context.view_layer.objects.active = arm
bpy.ops.object.mode_set(mode='EDIT')
bone = arm.data.edit_bones.new('hinge')
bone.head, bone.tail, bone.roll = (0.0, 0.0, 0.0), (0.0, 0.0, RAMP), 0.0
bpy.ops.object.mode_set(mode='OBJECT')
left = leaf('leaf_boned', -LEAF, arm)
group = left.vertex_groups.new(name='hinge')
group.add(list(range(len(left.data.vertices))), 1.0, 'REPLACE')
rig = left.modifiers.new('rig', 'ARMATURE')
rig.object = arm
rig.show_viewport = False
pose = arm.pose.bones['hinge']
pose.rotation_mode = 'XYZ'
# The bone points up +Z: its own X is the world's +X and its Z the world's -Y, so the hinge's turn about +Y is a turn
# about the bone's -Z.


def turn_bone(a, f):
    pose.rotation_euler = (0.0, 0.0, -a)
    pose.keyframe_insert('rotation_euler', index=2, frame=f)


lowered(turn_bone)

# The right leaf: a shape key holds it lowered.
right = leaf('leaf_keyed', LEAF, ramp)
right.location = (HINGE[0], 0.0, HINGE[1])
right.hide_viewport = True
right.shape_key_add(name='Basis')
down = right.shape_key_add(name='lowered')
c, s = math.cos(LOWERED), math.sin(LOWERED)
for v in down.data:
    x, y, z = v.co
    v.co = (x * c + z * s, y, -x * s + z * c)


def turn_key(a, f):
    down.value = a / LOWERED
    down.keyframe_insert('value', frame=f)


lowered(turn_key)

bpy.context.scene.frame_set(1)
