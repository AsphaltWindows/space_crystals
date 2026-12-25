"""A tank whose low turret sits behind a raised, team-coloured frame on the hull's deck: at facing 0 the frame hides
the middle of the turret's front face and shades the face to its east. When the environment variable WHOLE_MODEL is
set, the frame belongs to the turret instead, the whole model as the camera sees it in the turret's sheet.
tools/render/tests/test_render_holdout.py relies on these sizes and positions."""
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
pale = material('pale', (0.7, 0.7, 0.7))

asset = empty('Asset', (0, 0, 0), None)
hull = box('hull', (1.2, 0.8, 0.4), (0, 0, 0.3), olive, asset)         # world z 0.1 to 0.5
empty('turret_pivot', (0, 0, 0.2), hull)                               # world (0, 0, 0.5)
turret = box('turret', (0.4, 0.3, 0.2), (0, 0, 0.6), pale, asset)      # world x -0.2 to 0.2, y -0.15 to 0.15
holder = turret if os.environ.get('WHOLE_MODEL') else hull
box('frame', (0.12, 0.1, 0.4), (-0.05, -0.3, 0.7 - holder.location.z), team, holder)  # world z 0.5 to 0.9
bpy.context.scene.frame_set(1)
