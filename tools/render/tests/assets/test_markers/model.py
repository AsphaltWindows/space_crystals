"""The render tool's projection markers: small cubes centred on known points, far enough apart on screen to be
told apart. tools/render/tests/test_render.py relies on these positions."""
import bpy

SIZE = 0.2
MARKERS = {
    'body': (0, 0, 0),         # the origin: on the anchor
    'east': (1, 0, 0),
    'north': (0, 1, 0),
    'west': (-1, 0, 0),
    'west_up': (-1, 0, 1),     # 1 GU above `west`
}


def cube(name, centre, parent):
    h = SIZE / 2
    verts = [(x, y, z) for x in (-h, h) for y in (-h, h) for z in (-h, h)]
    faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    o.parent = parent
    o.location = centre
    return o


asset = bpy.data.objects.new('Asset', None)
bpy.context.scene.collection.objects.link(asset)
body = cube('body', MARKERS['body'], asset)
for name, centre in MARKERS.items():
    if name != 'body':
        cube(name, centre, body)   # the body sits at the origin, so its children's locations are world positions
