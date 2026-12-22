"""Builds a component in the live Blender (the Blender MCP's), for modelling and its reviews; never in the render
tool. In the live Blender:

    import sys, importlib; sys.path.insert(0, '/home/iv/dev/space_crystals/art')
    from kit.components import live; importlib.reload(live); live.show('colonist_body')

Each component lands in its own collection `cmp_<name>` (made afresh at each run) in the scene `components`, on a
skeleton of its own, posed as the approved views stand (`pose='views'`: the arms a little out, the feet apart) or at
rest. `compare(name, views, out)` renders it orthographically from the front, both sides, the back and above, at a
known scale, to be laid beside and over the approved views. `read_factory_settings` is never called here: it
would unload the MCP's add-on.
"""
import importlib
import math
import os
import sys

import bpy
from mathutils import Matrix, Vector

SCENE = 'components'
FACTIONS = {   # the materials' module, the scale, the module whose JOINTS are extra joints (or None), and whether the
               # materials' module has its own `skeleton(body)` (the Syndicate's legs don't fit the biped's places)
    'colonist': ('kit.legionnaire', 1.1, 'kit.components.colonist_tail', False),
    'syndicate': ('kit.syndicate', 1.0, None, True),
}
ITEM_VIEWS = {                 # a weapon in its own frame (+X the muzzle or tip): direction to the eye, image's up
    'side': ((0, -1, 0), (0, 0, 1)),          # the muzzle to the right
    'otherside': ((0, 1, 0), (0, 0, 1)),
    'top': ((0, 0, 1), (1, 0, 0)),            # the muzzle to the top of the image
    'front': ((1, 0, 0), (0, 0, 1)),          # end-on from the muzzle
    'back': ((-1, 0, 0), (0, 0, 1)),          # end-on from the butt
}
VIEWS = {                      # direction from the figure to the eye, and the image's up
    'front': ((1, 0, 0), (0, 0, 1)),
    'right': ((0, -1, 0), (0, 0, 1)),
    'back': ((-1, 0, 0), (0, 0, 1)),
    'left': ((0, 1, 0), (0, 0, 1)),
    'top': ((0, 0, 1), (-1, 0, 0)),           # the figure's front toward the bottom of the image
}
GAME_ELEVATION = 53.13       # the game camera's (core/art_direction.md > Projection)
for _n, _az in (('g_front', 0), ('g_fl', 45), ('g_left', 90), ('g_bl', 135), ('g_back', 180), ('g_br', 225),
                ('g_right', 270), ('g_fr', 315)):     # eight of the game's facings, the camera's azimuth round the figure
    _e, _a = math.radians(GAME_ELEVATION), math.radians(_az)
    VIEWS[_n] = ((math.cos(_e) * math.cos(_a), math.cos(_e) * math.sin(_a), math.sin(_e)),
                 (-math.sin(_e) * math.cos(_a), -math.sin(_e) * math.sin(_a), math.cos(_e)))


def _reload(names):
    for n in names:
        if n in sys.modules:
            importlib.reload(sys.modules[n])
        else:
            importlib.import_module(n)


def scene():
    """The components scene: a grey world, a soft key light from the front-left above, EEVEE."""
    scn = bpy.data.scenes.get(SCENE) or bpy.data.scenes.new(SCENE)
    if scn.world is None:
        w = bpy.data.worlds.new('view_world')
        w.use_nodes = True
        bg = next(n for n in w.node_tree.nodes if n.type == 'BACKGROUND')
        bg.inputs[0].default_value = (0.42, 0.42, 0.44, 1.0)
        bg.inputs[1].default_value = 0.9
        scn.world = w
    if 'view_key' not in scn.objects:
        sun = bpy.data.lights.new('view_key', 'SUN')
        sun.energy = 3.0
        sun.angle = math.radians(20)
        o = bpy.data.objects.new('view_key', sun)
        o.rotation_euler = (math.radians(40), 0, math.radians(35))
        scn.collection.objects.link(o)
    if 'view_cam' not in scn.objects:
        cam = bpy.data.cameras.new('view_cam')
        cam.type = 'ORTHO'
        o = bpy.data.objects.new('view_cam', cam)
        scn.collection.objects.link(o)
        scn.camera = o
    for engine in ('BLENDER_EEVEE', 'BLENDER_EEVEE_NEXT'):
        try:
            scn.render.engine = engine
            break
        except TypeError:
            pass
    scn.view_settings.view_transform = 'Standard'
    return scn


def _materials(module, component=None, prefix='cmp:'):
    """The faction's materials, shared by its components (named `cmp:<key>`), with the component's own if it has a
    `materials()` (keys prefixed with its name); made afresh on every build, the old ones' users moved onto the new,
    so a change to a material shows on every component in the scene. A faction other than the Colonists names its
    own `cmp:<faction>:<key>` (`prefix`), so the factions' like-named keys (team, gun, suit, glove) don't remap
    each other's."""
    M = module.materials()
    if component is not None and hasattr(component, 'materials'):
        M.update(component.materials())
    for k, m in M.items():
        old = bpy.data.materials.get(prefix + k)
        if old is not None:
            old.user_remap(m)
            bpy.data.materials.remove(old)
        m.name = prefix + k
    team = next(n for n in M['team'].node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    team.inputs['Base Color'].default_value = (0.03, 0.09, 0.6, 1.0)    # a player's blue (the render tool sets its own)
    return M


def clear(name):
    coll = bpy.data.collections.get('cmp_' + name)
    if coll is None:
        return
    for o in list(coll.all_objects):
        data = o.data
        bpy.data.objects.remove(o, do_unlink=True)
        if isinstance(data, bpy.types.Mesh) and data.users == 0:
            bpy.data.meshes.remove(data)
    bpy.data.collections.remove(coll)


def views_pose(sk, arms=(11.0, 12.0), legs=(5.0, 3.0)):
    """The approved views' stance (measured on them): each arm turned out and forward (degrees), each leg out and
    back."""
    for side, s in (('l', 1), ('r', -1)):
        sk.turn('shoulder_' + side, (1, 0, 0), s * arms[0])
        sk.turn('shoulder_' + side, (0, 1, 0), -arms[1])
        sk.turn('hip_' + side, (1, 0, 0), s * legs[0])
        sk.turn('hip_' + side, (0, 1, 0), legs[1])


def show(name, faction='colonist', pose='views', at=(0.0, 0.0, 0.0), tag=None, src=None, **opts):
    """Builds component `name` (kit.components.<name>) into its collection, `cmp_<tag or name>` (a tag shows one
    module built two ways side by side: a unit's two forms); returns the root empty. `src`: the module's file when it
    is not in the repository yet (a helper's draft in scratch), loaded as kit.components.<name>."""
    key = tag or name
    art = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    if art not in sys.path:
        sys.path.insert(0, art)
    mod_name, scale, joints_from, own_skeleton = FACTIONS[faction]
    here = os.path.dirname(os.path.abspath(__file__))
    others = sorted(n for n in sys.modules if n.startswith('kit.components.') and n not in
                    ('kit.components.live', 'kit.components.forms', 'kit.components.' + name, joints_from or '')
                    and os.path.dirname(os.path.abspath(getattr(sys.modules[n], '__file__', '') or '')) == here)
    _reload(['kit.geo', 'kit.rig', 'kit.biped', 'kit.components.forms', mod_name] + ([joints_from] if joints_from else [])
            + others +
            ([] if src else ['kit.components.' + name]))     # the components a unit is built of, before the unit
    if src:         # a helper's draft (outside the package): executed afresh, after what it builds on
        import importlib.util
        spec = importlib.util.spec_from_file_location('kit.components.' + name, src)
        mod = importlib.util.module_from_spec(spec)
        sys.modules['kit.components.' + name] = mod
        spec.loader.exec_module(mod)
    extra = sys.modules[joints_from].JOINTS if joints_from else []
    geo, biped = sys.modules['kit.geo'], sys.modules['kit.biped']
    scn = scene()
    clear(key)
    coll = bpy.data.collections.new('cmp_' + key)
    scn.collection.children.link(coll)
    before = set(bpy.data.objects)
    M = _materials(sys.modules[mod_name], sys.modules['kit.components.' + name],
                   'cmp:' if faction == 'colonist' else f'cmp:{faction}:')
    root = geo.empty('cmp_' + key)
    body = geo.empty('cmp_' + key + '_body', parent=root)
    if own_skeleton:
        sk = sys.modules[mod_name].skeleton(body)
        for j, at, parent in extra:
            sk.joint(j, at, parent)
    else:
        sk = biped.skeleton(body, geo.Units(scale), extra=extra)
    try:
        sys.modules['kit.components.' + name].build(sk, M, **opts)
    except Exception:   # what the failed build made goes with it (nothing else is touched: others share the scene)
        for o in set(bpy.data.objects) - before:
            bpy.data.objects.remove(o, do_unlink=True)
        raise
    if pose == 'views':
        views_pose(sk)
    for o in set(bpy.data.objects) - before:
        for c in list(o.users_collection):
            c.objects.unlink(o)
        coll.objects.link(o)
    root.location = Vector(at) * geo.SU
    for w in bpy.context.window_manager.windows:
        w.scene = scn
    return root


def compare(name, views, out, px_per_su=14.0, height_su=35.0, centre=(0.45, 0.0), item=None, size=44.0):
    """Renders component `name` from each of `views` (names in VIEWS, or ITEM_VIEWS round the point `item` for a
    weapon in its own frame) at `px_per_su` pixels per base su, `size` su across,
    with a transparent background, to `out`/<view>.png (laid beside and over the approved views outside Blender:
    the views are scaled so the figure, the helmet's top to the soles, is `height_su` tall)."""
    geo = sys.modules['kit.geo']
    scn = scene()
    k = geo.SU * 1.1
    cam = scn.objects['view_cam']
    r = scn.render  # the shared settings this call changes, restored at the end (other builders share the scene)
    saved = (r.resolution_x, r.resolution_y, r.film_transparent, cam.data.type, cam.data.ortho_scale, scn.camera,
             cam.location.copy(), cam.rotation_euler.copy())
    cam.data.type = 'ORTHO'
    cam.data.ortho_scale = size * k
    scn.render.resolution_x = scn.render.resolution_y = int(size * px_per_su)
    scn.render.film_transparent = True
    scn.render.image_settings.file_format = 'PNG'
    scn.render.image_settings.color_mode = 'RGBA'
    scn.camera = cam
    os.makedirs(out, exist_ok=True)
    root = bpy.data.objects['cmp_' + name]
    mid = root.location + (Vector(item) if item else Vector((centre[0], centre[1], height_su / 2))) * k
    table = ITEM_VIEWS if item else VIEWS
    hidden = {c: c.hide_render for c in scn.collection.children}
    try:
        for c in hidden:
            c.hide_render = c.name != 'cmp_' + name
        for view in views:
            d, up = (Vector(v) for v in table[view])
            x = up.cross(d)
            cam.location = mid + d * 60 * k
            cam.rotation_euler = Matrix((x, up, d)).transposed().to_euler()
            scn.render.filepath = os.path.join(out, view + '.png')
            bpy.ops.render.render(write_still=True, scene=scn.name)
    finally:
        for c, h in hidden.items():
            c.hide_render = h
        r = scn.render
        (r.resolution_x, r.resolution_y, r.film_transparent, cam.data.type, cam.data.ortho_scale, scn.camera,
         cam.location, cam.rotation_euler) = saved
    return [os.path.join(out, v + '.png') for v in views]
