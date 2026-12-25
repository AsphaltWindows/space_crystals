"""The Blender side of the render tool: the model, the stage, the passes (`artifacts/director/art/contract.md >
The stage`, `> Parts, facings and orientations`, `> The sprites`).

Every object the tool adds is named with the `_sc_` prefix, and an empty `_sc_rig` is made the parent of `Asset`:
a part's row (its facing, orientation or turret placement) is the rig's transform, so the model's own animation
is left alone.
"""
import math
import os
import runpy
import sys

import bpy
import numpy as np
from mathutils import Matrix, Vector

from . import exr, layout
from .config import TURRET, ToolError

PREFIX = '_sc_'
AOV = 'sc_team'
GLOW_AOV = 'sc_glow'
TEAM_MATERIAL = 'TeamColor'
GLOW_MATERIAL = 'TeamColorGlow'
TERRAIN_MATERIAL = 'Terrain'
TERRAIN_AOV = 'sc_terrain'
LIFT_AOV = 'sc_lift'
PIVOT = 'turret_pivot'
SS = 4
CAMERA_DISTANCE = 100.0
GEOMETRY = {'MESH', 'CURVE', 'SURFACE', 'META', 'FONT', 'CURVES', 'POINTCLOUD', 'VOLUME', 'GREASEPENCIL'}
# The rays a shadow caster hides from: every one but the shadow rays (`Stage.render`).
UNSEEN_BY = ('visible_camera', 'visible_diffuse', 'visible_glossy', 'visible_transmission', 'visible_volume_scatter')


def srgb_to_linear(hex_color):
    h = hex_color.lstrip('#')
    out = []
    for i in (0, 2, 4):
        c = int(h[i:i + 2], 16) / 255
        out.append(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4)
    return (*out, 1.0)


def reset():
    """An empty scene, Blender's factory settings."""
    bpy.ops.wm.read_factory_settings(use_empty=True)


def descendants(obj):
    out = [obj]
    for c in obj.children:
        out.extend(descendants(c))
    return out


def load_model(model_path, asset_dir, art_dir):
    """Runs `model.py` in the empty scene (the asset's folder and `art/` on `sys.path`), or appends `Asset` and
    its children from `model.blend`. Returns the `Asset` object."""
    scene = bpy.context.scene
    if model_path.endswith('.py'):
        for d in (art_dir, asset_dir):
            if d not in sys.path:
                sys.path.insert(0, d)
        runpy.run_path(model_path, run_name='__main__')
        scene = bpy.context.scene
    else:
        with bpy.data.libraries.load(model_path, link=False) as (src, dst):
            if 'Asset' not in src.objects:
                raise ToolError(f'{model_path}: no object named Asset')
            dst.objects = list(src.objects)
        asset = bpy.data.objects.get('Asset')
        keep = set(o.name for o in descendants(asset))
        for o in list(dst.objects):
            if o is None:
                continue
            if o.name in keep:
                scene.collection.objects.link(o)
            else:
                bpy.data.objects.remove(o)
    asset = bpy.data.objects.get('Asset')
    if asset is None or asset.name not in scene.objects:
        raise ToolError(f'{model_path}: the model leaves no object named Asset in the scene')
    show_as_rendered(asset)
    return asset


def show_as_rendered(asset):
    """Shows the model in the viewport as the render shows it. The geometry `world_corners` and `world_position` read
    is the viewport's, but the render ignores what the modeller hid from the viewport alone: an object or collection
    hidden there, a modifier or subdivision level shown in the render only. Unmatched, a part could render beyond its
    predicted canvas."""
    layer = bpy.context.view_layer
    for o in descendants(asset):
        o.hide_viewport = False
        if o.name in layer.objects:
            o.hide_set(False)
        for m in getattr(o, 'modifiers', ()):
            m.show_viewport = m.show_render
            if hasattr(m, 'render_levels') and hasattr(m, 'levels'):
                m.levels = m.render_levels
    for c in bpy.data.collections:
        c.hide_viewport = c.hide_render

    def unhide(lc):
        lc.hide_viewport = False
        for child in lc.children:
            unhide(child)

    unhide(layer.layer_collection)


def check_parts(asset, parts):
    """The part objects, each a child of `Asset`; and the turret pivot if a `turret` is listed."""
    objs = {}
    for name in parts:
        o = bpy.data.objects.get(name)
        if o is None or o.parent != asset:
            raise ToolError(f'part {name!r} (asset.toml) is not a child of Asset')
        objs[name] = o
    pivot = None
    if TURRET in parts:
        pivot = bpy.data.objects.get(PIVOT)
        below = {o.name for name, p in objs.items() if name != TURRET for o in descendants(p)}
        if pivot is None or pivot.type != 'EMPTY' or pivot.name not in below:
            raise ToolError(f'a {TURRET} part needs an empty named {PIVOT} under another part (the hull)')
    return objs, pivot


def points_of(part_obj):
    """The part's points: the empties under it, but those whose name begins with `_`, by name."""
    return sorted((o for o in descendants(part_obj)[1:] if o.type == 'EMPTY' and not o.name.startswith('_')),
                  key=lambda o: o.name)


class Stage:
    """The camera, sun, world and shadow catcher of `stage` (`config.load_stage`), and the rig over `Asset`."""

    def __init__(self, stage, asset, threads, team_grey, terrain_grey):
        self.stage = stage
        self.phi = math.radians(stage['phi_deg'])
        sc = self.scene = bpy.context.scene
        self.view_layer = bpy.context.view_layer
        sc.render.engine = 'CYCLES'
        cy = sc.cycles
        cy.device = 'CPU'
        cy.samples = stage['samples']
        cy.use_denoising = False
        cy.use_adaptive_sampling = False
        cy.seed = 0
        self.max_bounces = cy.max_bounces
        sc.render.film_transparent = True
        sc.render.use_single_layer = True
        sc.render.use_compositing = False
        sc.render.use_sequencer = False
        sc.view_settings.view_transform = 'Standard'
        sc.view_settings.look = 'None'
        sc.render.resolution_percentage = 100
        # The ground draws 1:1: a native pixel is 1 / PX_PER_GU GU across and sin φ / PX_PER_GU GU high in the
        # camera's view.
        sc.render.pixel_aspect_x = 1.0 / math.sin(self.phi)
        sc.render.pixel_aspect_y = 1.0
        if threads:
            sc.render.threads_mode = 'FIXED'
            sc.render.threads = threads
        im = sc.render.image_settings
        im.media_type = 'MULTI_LAYER_IMAGE'
        im.file_format = 'OPEN_EXR_MULTILAYER'
        im.exr_codec = 'NONE'
        im.color_depth = '32'
        for name in (AOV, GLOW_AOV):
            aov = self.view_layer.aovs.add()
            aov.name = name
            aov.type = 'VALUE'

        cam = bpy.data.cameras.new(PREFIX + 'camera')
        cam.type = 'ORTHO'
        cam.sensor_fit = 'HORIZONTAL'
        cam.clip_start = 1.0
        cam.clip_end = 2 * CAMERA_DISTANCE
        self.camera = bpy.data.objects.new(PREFIX + 'camera', cam)
        sc.collection.objects.link(self.camera)
        self.camera.rotation_euler = (math.pi / 2 - self.phi, 0.0, 0.0)
        sc.camera = self.camera

        sun = stage['sun']
        light = bpy.data.lights.new(PREFIX + 'sun', 'SUN')
        light.energy = sun['energy']
        light.angle = math.radians(sun['angle_deg'])
        so = bpy.data.objects.new(PREFIX + 'sun', light)
        sc.collection.objects.link(so)
        self.to_light = layout.to_light(sun['azimuth_deg'], sun['elevation_deg'])
        # A sun shines along its local −Z.
        so.rotation_euler = Vector(self.to_light).to_track_quat('Z', 'Y').to_euler()

        world = bpy.data.worlds.new(PREFIX + 'world')
        sc.world = world
        if world.node_tree is None:
            world.use_nodes = True
        self.background = next(n for n in world.node_tree.nodes if n.type == 'BACKGROUND')
        self.background.inputs['Color'].default_value = srgb_to_linear(stage['world']['color'])
        self.world_strength = stage['world']['strength']

        size = 1000.0
        me = bpy.data.meshes.new(PREFIX + 'ground')
        me.from_pydata([(-size, -size, 0), (size, -size, 0), (size, size, 0), (-size, size, 0)], [], [(0, 1, 2, 3)])
        self.ground = bpy.data.objects.new(PREFIX + 'ground', me)
        self.ground.is_shadow_catcher = True
        sc.collection.objects.link(self.ground)

        self.rig = bpy.data.objects.new(PREFIX + 'rig', None)
        sc.collection.objects.link(self.rig)
        asset.parent = self.rig
        asset.matrix_parent_inverse = Matrix.Identity(4)
        # The `Terrain` passes only for a model that has the material, so that any other renders as it would without
        # them.
        self.terrain = prepare_materials(team_grey, terrain_grey)
        if self.terrain:
            for name in (TERRAIN_AOV, LIFT_AOV):
                aov = self.view_layer.aovs.add()
                aov.name = name
                aov.type = 'VALUE'

    def set_canvas(self, width, height, ax, ay):
        """A `width × height` native canvas (rendered at 4×) with the world origin at its pixel corner
        `(ax, ay)` from the top left."""
        sc = self.scene
        sc.render.resolution_x = SS * width
        sc.render.resolution_y = SS * height
        self.camera.data.ortho_scale = width / layout.PX_PER_GU
        s, c = math.sin(self.phi), math.cos(self.phi)
        right, up, forward = Vector((1, 0, 0)), Vector((0, s, c)), Vector((0, c, -s))
        a = (width / 2 - ax) / layout.PX_PER_GU
        b = (ay - height / 2) * s / layout.PX_PER_GU
        self.camera.location = a * right + b * up - CAMERA_DISTANCE * forward

    def set_rig(self, m):
        """The rig's transform: a 4×4 matrix (rows), a reflection allowed."""
        mat = Matrix([list(r) for r in m])
        self.rig.matrix_world = mat
        got = np.array(self.rig.matrix_world)
        if not np.allclose(got, np.array(mat), atol=1e-5):
            raise ToolError(f'the rig did not take its transform: {np.round(got, 4).tolist()}')

    def show(self, names):
        """Hides every object of the model but `names` from the render."""
        for o in self.scene.objects:
            if not o.name.startswith(PREFIX):
                o.hide_render = o.name not in names

    def render(self, path, names, shadow, casters=(), holdout=False):
        """Renders one pass to an EXR at `path` and reads it back: `(rgb premultiplied, alpha, team share, glow
        share, ground)` for the colour pass, `ground` the `Terrain` share and its share-weighted height in GU when the
        model has `Terrain` (else None); the shadow catcher's alpha for the shadow pass (sun only, the part unseen).
        The objects named in `casters` only block light on the part in the colour pass, unseen by any ray but the
        shadow rays, and are hidden from the shadow pass, so that the part's ground shadow stays its own. With
        `holdout` the camera sees them too, as holdouts: holes where they hide the part, in every channel."""
        sc = self.scene
        for o in sc.objects:
            if o.name in names:
                o.visible_camera = not shadow
        self.ground.hide_render = not shadow
        self.background.inputs['Strength'].default_value = 0.0 if shadow else self.world_strength
        sc.cycles.max_bounces = 0 if shadow else self.max_bounces
        sc.render.filepath = path
        cast = [] if shadow else [o for o in sc.objects if o.name in casters]
        saved = [(o, o.hide_render, o.is_holdout, [getattr(o, ray) for ray in UNSEEN_BY]) for o in cast]
        try:
            for o in cast:
                o.hide_render = False
                for ray in UNSEEN_BY:
                    setattr(o, ray, False)
                if holdout:
                    o.visible_camera = o.is_holdout = True
            bpy.ops.render.render(write_still=True)
        finally:
            for o, hidden, held, seen in saved:
                o.hide_render, o.is_holdout = hidden, held
                for ray, v in zip(UNSEEN_BY, seen):
                    setattr(o, ray, v)
        ch = exr.read_exr(path)
        os.remove(path)
        vl = self.view_layer.name
        alpha = ch[f'{vl}.Combined.A']
        if shadow:
            return alpha
        rgb = np.stack([ch[f'{vl}.Combined.{c}'] for c in 'RGB'], axis=-1)
        ground = (ch[f'{vl}.{TERRAIN_AOV}.X'], ch[f'{vl}.{LIFT_AOV}.X']) if self.terrain else None
        return rgb, alpha, ch[f'{vl}.{AOV}.X'], ch[f'{vl}.{GLOW_AOV}.X'], ground


def prepare_materials(team_grey, terrain_grey):
    """Adds the share AOVs to every material (the team share 1 in `TeamColor`, the glow share 1 in
    `TeamColorGlow`, both 0 elsewhere), sets `TeamColor`'s base colour to the neutral grey (linear), its other
    inputs kept, and gives `TeamColorGlow` the tool's own surface (`glow_surface`). When a material is named
    `Terrain`: also its base colour set to `terrain_grey`, and the `Terrain` AOVs in every material (`terrain_aovs`);
    returns whether it did."""
    terrain = any(m.name == TERRAIN_MATERIAL for m in bpy.data.materials)
    for m in bpy.data.materials:
        if m.node_tree is None:
            m.use_nodes = True
        nt = m.node_tree
        if m.name == GLOW_MATERIAL:
            glow_surface(m)
        for key, aov_name, owner in (('team', AOV, TEAM_MATERIAL), ('glow', GLOW_AOV, GLOW_MATERIAL)):
            node = nt.nodes.new('ShaderNodeOutputAOV')
            node.name = PREFIX + key
            node.aov_name = aov_name
            node.inputs['Value'].default_value = 1.0 if m.name == owner else 0.0
        if m.name == TEAM_MATERIAL:
            neutral_base(m, team_grey)
        if terrain:
            terrain_aovs(m)
        if m.name == TERRAIN_MATERIAL:
            neutral_base(m, terrain_grey)
    return terrain


def neutral_base(m, grey):
    """Sets the base colour of every Principled BSDF of `m` to the linear `grey`, unlinked; refuses a material
    with none."""
    nt = m.node_tree
    bsdfs = [n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED']
    if not bsdfs:
        raise ToolError(f'the {m.name} material has no Principled BSDF to set its base colour on')
    for n in bsdfs:
        inp = n.inputs['Base Color']
        for link in list(inp.links):
            nt.links.remove(link)
        inp.default_value = (grey, grey, grey, 1.0)


def terrain_aovs(m):
    """The `Terrain` AOVs of `m`: its share (1 in `Terrain`, 0 elsewhere) and its height, the shading point's world
    z in GU in `Terrain` (the ground is at 0, and the rig only turns and shifts the model in plan), 0 elsewhere.
    Both are premultiplied by coverage as Cycles writes them, so the height over the share is the mean height of
    the `Terrain` sub-pixels."""
    nt = m.node_tree
    share = nt.nodes.new('ShaderNodeOutputAOV')
    share.name = PREFIX + 'terrain'
    share.aov_name = TERRAIN_AOV
    share.inputs['Value'].default_value = 1.0 if m.name == TERRAIN_MATERIAL else 0.0
    lift = nt.nodes.new('ShaderNodeOutputAOV')
    lift.name = PREFIX + 'lift'
    lift.aov_name = LIFT_AOV
    lift.inputs['Value'].default_value = 0.0
    if m.name == TERRAIN_MATERIAL:
        geometry = nt.nodes.new('ShaderNodeNewGeometry')
        geometry.name = PREFIX + 'geometry'
        xyz = nt.nodes.new('ShaderNodeSeparateXYZ')
        xyz.name = PREFIX + 'xyz'
        nt.links.new(geometry.outputs['Position'], xyz.inputs['Vector'])
        nt.links.new(xyz.outputs['Z'], lift.inputs['Value'])


def uses_material(names, material):
    """Whether any object named in `names` has a slot holding the material named `material`."""
    return any(s.material is not None and s.material.name == material
               for o in bpy.data.objects if o.name in names for s in o.material_slots)


def glow_surface(m):
    """`TeamColorGlow`'s surface, its own settings dropped: white emission of strength 1 to camera rays, so the
    colour sheet shows it white whatever the light; black to every other ray and never sampled as a light, so it
    lights nothing else (the client draws its light)."""
    nt = m.node_tree
    nt.nodes.clear()
    out = nt.nodes.new('ShaderNodeOutputMaterial')
    out.is_active_output = True
    path = nt.nodes.new('ShaderNodeLightPath')
    black = nt.nodes.new('ShaderNodeBsdfDiffuse')
    black.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    emit = nt.nodes.new('ShaderNodeEmission')
    emit.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
    emit.inputs['Strength'].default_value = 1.0
    mix = nt.nodes.new('ShaderNodeMixShader')
    nt.links.new(path.outputs['Is Camera Ray'], mix.inputs['Fac'])
    nt.links.new(black.outputs['BSDF'], mix.inputs[1])
    nt.links.new(emit.outputs['Emission'], mix.inputs[2])
    nt.links.new(mix.outputs['Shader'], out.inputs['Surface'])
    m.cycles.emission_sampling = 'NONE'


def world_corners(names):
    """The world corners of the bounding boxes of the evaluated geometry of the objects `names` (instances
    included), as an (n, 3) array."""
    dg = bpy.context.evaluated_depsgraph_get()
    out = []
    for inst in dg.object_instances:
        src = inst.parent.original if inst.is_instance else inst.object.original
        if src.name not in names or inst.object.type not in GEOMETRY:
            continue
        m = np.array(inst.matrix_world)
        bb = np.array([tuple(c) for c in inst.object.bound_box])
        out.append(bb @ m[:3, :3].T + m[:3, 3])
    return np.concatenate(out) if out else np.zeros((0, 3))


def world_position(obj):
    dg = bpy.context.evaluated_depsgraph_get()
    return np.array(obj.evaluated_get(dg).matrix_world.translation)
