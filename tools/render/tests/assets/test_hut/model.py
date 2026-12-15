"""The render tool's test hut: a 2 × 2 building, symmetry AAAB, its door on the odd side (B, the left: west in
the default orientation) and a TeamColor band."""
import bpy


def material(name, rgb, rough=0.6):
    m = bpy.data.materials.new(name)
    if m.node_tree is None or not m.node_tree.nodes:
        m.use_nodes = True
    p = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    p.inputs['Base Color'].default_value = (*rgb, 1.0)
    p.inputs['Roughness'].default_value = rough
    return m


def box(name, size, loc, mat, parent):
    """A box centred at `loc` (in its parent's space)."""
    hx, hy, hz = (s / 2 for s in size)
    verts = [(x, y, z) for x in (-hx, hx) for y in (-hy, hy) for z in (-hz, hz)]
    faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    o.parent = parent
    o.location = loc
    return o


asset = bpy.data.objects.new('Asset', None)
bpy.context.scene.collection.objects.link(asset)
body = box('body', (1.8, 1.8, 1.0), (0, 0, 0.5), material('wall', (0.55, 0.5, 0.4)), asset)
box('band', (1.84, 1.84, 0.1), (0, 0, 0.35), material('TeamColor', (0.1, 0.3, 0.8)), body)
box('door', (0.06, 0.5, 0.6), (-0.92, 0, -0.2), material('door', (0.08, 0.06, 0.05)), body)
