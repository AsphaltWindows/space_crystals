"""The client's walker fixture, rendered to crates/game/tests/fixtures/sprites/rifle_legionnaire: the render tool's
test figure (tools/render/tests/assets/test_figure), its one part, `body`, an empty holding boxes of distinct
colours, the same in every frame."""
import bpy


def material(name, rgb):
    m = bpy.data.materials.new(name)
    if m.node_tree is None or not m.node_tree.nodes:
        m.use_nodes = True
    p = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    p.inputs['Base Color'].default_value = (*rgb, 1.0)
    p.inputs['Roughness'].default_value = 1.0
    return m


def link(obj, parent):
    bpy.context.scene.collection.objects.link(obj)
    obj.parent = parent
    return obj


def box(name, size, loc, rgb, parent):
    """A box centred at `loc` (in its parent's space)."""
    hx, hy, hz = (s / 2 for s in size)
    verts = [(x, y, z) for x in (-hx, hx) for y in (-hy, hy) for z in (-hz, hz)]
    faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.materials.append(material(name, rgb))
    o = link(bpy.data.objects.new(name, me), parent)
    o.location = loc
    return o


def empty(name, loc, parent):
    o = link(bpy.data.objects.new(name, None), parent)
    o.location = loc
    return o


asset = empty('Asset', (0, 0, 0), None)
body = empty('body', (0, 0, 0), asset)
torso = box('torso', (0.3, 0.4, 0.5), (0, 0, 0.25), (0.8, 0.03, 0.03), body)       # red, world z 0 to 0.5
box('head', (0.2, 0.2, 0.2), (0, 0, 0.35), (0.03, 0.8, 0.03), torso)               # green, world z 0.5 to 0.7
gun = box('gun', (0.5, 0.08, 0.08), (0.3, -0.25, 0.3), (0.03, 0.03, 0.8), body)    # blue, world x 0.05 to 0.55
empty('muzzle', (0.25, 0, 0.02), gun)                                              # world (0.55, -0.25, 0.32)
