"""The render tool's test tank: a box hull with a TeamColor stripe, a turret with a barrel; the hull and turret
bob in `move`. tools/render/tests/test_render.py relies on these sizes and positions."""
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
box('barrel', (0.5, 0.08, 0.08), (0.5, 0, 0), steel, turret)          # world x 0.35 to 0.85
empty('muzzle', (0.75, 0, 0), turret)                                 # world (0.85, 0, 0.6)

# idle: frame 1; move: frames 2 and 3, the hull and turret 0.06 higher at 3.
for obj, z in ((hull, 0.3), (turret, 0.6)):
    for frame, dz in ((1, 0.0), (2, 0.0), (3, 0.06)):
        obj.location.z = z + dz
        obj.keyframe_insert('location', index=2, frame=frame)
bpy.context.scene.frame_set(1)
