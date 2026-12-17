"""The render tool's glow test: a TeamColor box with a TeamColorGlow strip over its lit top and down its south
face. tools/render/tests/test_render.py relies on these sizes and positions."""
import bpy


def material(name, rgb):
    m = bpy.data.materials.new(name)
    if m.node_tree is None or not m.node_tree.nodes:
        m.use_nodes = True
    p = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    p.inputs['Base Color'].default_value = (*rgb, 1.0)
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
glow = material('TeamColorGlow', (0.1, 0.4, 0.9))   # its colour is ignored: drawn white, unshaded
body = box('body', (0.8, 0.6, 0.4), (0, 0, 0.2), material('TeamColor', (0.8, 0.1, 0.1)), asset)   # world z 0 to 0.4
box('strip_top', (0.2, 0.6, 0.02), (0, 0, 0.21), glow, body)          # world z 0.4 to 0.42
box('strip_south', (0.2, 0.02, 0.42), (0, -0.31, 0.01), glow, body)   # world y -0.32 to -0.3, z 0 to 0.42
