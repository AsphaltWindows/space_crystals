"""The render tool's test mound: a 2 × 2 building, symmetry AAAA, a plain box 0.7 GU square and 1 GU tall standing
in a `Terrain` mound, a frustum 1.9 GU square at the ground and 1 GU square at its flat top, 0.35 GU high."""
import bpy

BOX_HALF, BOX_HEIGHT = 0.35, 1.0
FOOT_HALF, TOP_HALF, MOUND_HEIGHT = 0.95, 0.5, 0.35


def material(name, rgb, rough=0.6):
    m = bpy.data.materials.new(name)
    if m.node_tree is None or not m.node_tree.nodes:
        m.use_nodes = True
    p = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    p.inputs['Base Color'].default_value = (*rgb, 1.0)
    p.inputs['Roughness'].default_value = rough
    return m


def solid(name, bottom_half, top_half, height, mat, parent):
    """A square frustum standing on the ground at its parent's origin (a box when the halves are equal)."""
    verts = [(sx * h, sy * h, z) for z, h in ((0.0, bottom_half), (height, top_half))
             for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    faces = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    o.parent = parent
    return o


asset = bpy.data.objects.new('Asset', None)
bpy.context.scene.collection.objects.link(asset)
body = solid('body', BOX_HALF, BOX_HALF, BOX_HEIGHT, material('wall', (0.55, 0.5, 0.4)), asset)
# Its base colour is the tool's to replace.
solid('mound', FOOT_HALF, TOP_HALF, MOUND_HEIGHT, material('Terrain', (0.6, 0.3, 0.1), rough=0.9), body)
