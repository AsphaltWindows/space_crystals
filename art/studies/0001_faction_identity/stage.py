"""Provisional look-development stage (study 0001): camera, light, materials and shape helpers.

Provisional until the Director's asset contract and render tool exist (core/art_direction.md > Projection):
- 1 Blender unit = 1 grid unit = 64 su = 32 native px.
- Square-grid 3/4 view drawn as an oblique projection: the ground plane maps 1:1 to the screen (a tile is a
  32x32 square) and height is drawn up the screen at HEIGHT_FACTOR px per px. Rendered with an orthographic
  camera at elevation PHI and non-square pixels (pixel height = sin(PHI) x pixel width), which is the same image.
- One sun from the front-left (south-west), high; a soft uniform ambient.
"""
import math
import bpy
import bmesh

PX_PER_BU = 32
PHI = math.atan2(4, 3)  # camera elevation 53.13 deg: sin 0.8, cos 0.6 -> height drawn at 0.75 px per px
HEIGHT_FACTOR = math.cos(PHI) / math.sin(PHI)
SS = 4  # supersampling: render at 4x, reduce to native in post


def srgb(h):
    """'#rrggbb' -> linear RGBA for node inputs."""
    h = h.lstrip('#')
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    lin = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]
    return (*lin, 1.0)


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def setup_scene(frame_px=56, aim_h=0.3):
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.device = 'CPU'
    sc.cycles.samples = 48
    sc.cycles.use_denoising = False
    try:
        sc.cycles.filter_width = 1.5
    except AttributeError:
        pass
    sc.render.film_transparent = True
    sc.view_settings.view_transform = 'Standard'
    sc.view_settings.look = 'None'
    res = frame_px * SS
    sc.render.resolution_x = res
    sc.render.resolution_y = res
    sc.render.resolution_percentage = 100
    sc.render.pixel_aspect_x = 1.0 / math.sin(PHI)
    sc.render.pixel_aspect_y = 1.0
    sc.render.image_settings.file_format = 'PNG'
    sc.render.image_settings.color_mode = 'RGBA'
    sc.render.image_settings.color_depth = '16'

    cam = bpy.data.cameras.new('Cam')
    cam.type = 'ORTHO'
    cam.sensor_fit = 'HORIZONTAL'
    cam.ortho_scale = frame_px / PX_PER_BU
    cam.clip_start = 0.1
    cam.clip_end = 100
    co = bpy.data.objects.new('Cam', cam)
    sc.collection.objects.link(co)
    d = 20.0
    co.location = (0, -d * math.cos(PHI), aim_h + d * math.sin(PHI))
    co.rotation_euler = (math.pi / 2 - PHI, 0, 0)
    sc.camera = co

    # Sun from the front-left (south-west), high: azimuth 215 deg, elevation 55 deg.
    az, el = math.radians(215), math.radians(55)
    to_light = (math.cos(az) * math.cos(el), math.sin(az) * math.cos(el), math.sin(el))
    sun = bpy.data.lights.new('Sun', 'SUN')
    sun.energy = 2.7
    sun.angle = math.radians(3)
    so = bpy.data.objects.new('Sun', sun)
    sc.collection.objects.link(so)
    # A sun shines along its local -Z: point -Z away from the light.
    from mathutils import Vector
    so.rotation_euler = Vector(to_light).to_track_quat('Z', 'Y').to_euler()

    world = bpy.data.worlds.new('World')
    sc.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes['Background']
    bg.inputs['Color'].default_value = srgb('#9aa7b8')
    bg.inputs['Strength'].default_value = 0.5

    # Ground: a shadow catcher, hidden in the object pass.
    bpy.ops.mesh.primitive_plane_add(size=6, location=(0, 0, 0))
    g = bpy.context.object
    g.name = 'Ground'
    g.is_shadow_catcher = True
    return sc


_mats = {}


def mat(name, color, metal=0.0, rough=0.5, emit=None, emit_strength=0.0):
    if name in _mats:
        return _mats[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    p = m.node_tree.nodes['Principled BSDF']
    p.inputs['Base Color'].default_value = srgb(color) if isinstance(color, str) else color
    p.inputs['Metallic'].default_value = metal
    p.inputs['Roughness'].default_value = rough
    if emit:
        p.inputs['Emission Color'].default_value = srgb(emit)
        p.inputs['Emission Strength'].default_value = emit_strength
    _mats[name] = m
    return m


def team_mat(rough=0.45, metal=0.1):
    """The team-colour material; its colour is set per render (set_team)."""
    return mat('TeamColor', '#808080', metal=metal, rough=rough)


def set_team(color_hex):
    m = bpy.data.materials.get('TeamColor')
    if m:
        m.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = srgb(color_hex)


def clear_mats():
    _mats.clear()


def _finish(obj, m, parent, bevel, segs=2):
    if m is not None:
        obj.data.materials.append(m)
    if bevel:
        b = obj.modifiers.new('Bevel', 'BEVEL')
        b.width = bevel
        b.segments = segs
        b.limit_method = 'ANGLE'
    if parent is not None:
        obj.parent = parent
    for p in obj.data.polygons:
        p.use_smooth = False
    return obj


def empty(name, loc=(0, 0, 0), parent=None):
    e = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(e)
    e.location = loc
    if parent is not None:
        e.parent = parent
    return e


def _mesh_obj(name, verts, faces):
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    me.update()
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def tbox(name, size, loc, m, parent=None, tx=1.0, ty=1.0, dx=0.0, bevel=0.0, rot=(0, 0, 0)):
    """A box whose top face is scaled (tx, ty) and shifted forward (dx): slanted hulls and wedges."""
    sx, sy, sz = size
    hx, hy = sx / 2, sy / 2
    tx_, ty_ = hx * tx, hy * ty
    v = [(-hx, -hy, 0), (hx, -hy, 0), (hx, hy, 0), (-hx, hy, 0),
         (-tx_ + dx, -ty_, sz), (tx_ + dx, -ty_, sz), (tx_ + dx, ty_, sz), (-tx_ + dx, ty_, sz)]
    f = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    o = _mesh_obj(name, v, f)
    o.location = loc
    o.rotation_euler = rot
    return _finish(o, m, parent, bevel)


def box(name, size, loc, m, parent=None, bevel=0.0, rot=(0, 0, 0)):
    """A box with its base centred at loc."""
    return tbox(name, size, loc, m, parent, bevel=bevel, rot=rot)


def prism(name, profile, width, loc, m, parent=None, bevel=0.0, rot=(0, 0, 0)):
    """A side profile [(x, z), ...] (counter-clockwise) extruded across y, centred."""
    n = len(profile)
    hy = width / 2
    v = [(x, -hy, z) for x, z in profile] + [(x, hy, z) for x, z in profile]
    f = [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))]
    for i in range(n):
        j = (i + 1) % n
        f.append((i, j, n + j, n + i))
    o = _mesh_obj(name, v, f)
    o.location = loc
    o.rotation_euler = rot
    return _finish(o, m, parent, bevel)


def cyl(name, r, depth, loc, m, parent=None, axis='Z', verts=16, bevel=0.0, r2=None):
    """A cylinder (or a cone when r2 is given) along an axis, centred at loc."""
    if r2 is None:
        bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=r, depth=depth, location=(0, 0, 0))
    else:
        bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r, radius2=r2, depth=depth, location=(0, 0, 0))
    o = bpy.context.object
    o.name = name
    rot = {'Z': (0, 0, 0), 'X': (0, math.pi / 2, 0), 'Y': (math.pi / 2, 0, 0)}[axis]
    o.rotation_euler = rot
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)
    o.location = loc
    return _finish(o, m, parent, bevel)


def ball(name, scale, loc, m, parent=None, segs=16, rings=8, smooth=True, rot=(0, 0, 0)):
    """An ellipsoid with radii `scale`."""
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segs, ring_count=rings, radius=1, location=(0, 0, 0))
    o = bpy.context.object
    o.name = name
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    o.location = loc
    o.rotation_euler = rot
    _finish(o, m, parent, 0)
    if smooth:
        for p in o.data.polygons:
            p.use_smooth = True
    return o


def wheel(name, loc, r, w, tire, hub, parent=None, verts=14):
    cyl(name, r, w, loc, tire, parent, axis='Y', verts=verts, bevel=min(r, w) * 0.25)
    hy = loc[1] + (w / 2 + 0.002) * (1 if loc[1] >= 0 else -1)
    cyl(name + '_hub', r * 0.5, 0.01, (loc[0], hy, loc[2]), hub, parent, axis='Y', verts=10)
