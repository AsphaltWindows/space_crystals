"""Render study 0005's infantry block-outs as paint-over inputs: one tile across at 1024 px, facing 315 deg
(towards the camera's lower right), in blue, plus a shadow pass.

blender -b --factory-startup --python render.py -- OUT_DIR [--round r2] [--lift SU] [--facing DEG] [--mark P,P]
    [unit ...]
Round 1 (figures.py) writes OUT_DIR/raw/<unit>/{obj,shadow}.png; round 2 (figures_r2.py, scaled to each unit's
height) writes OUT_DIR/raw_r2/<unit>/. make_inputs.py composites them on dirt. Prints each figure's height and how
far it reaches from its centre, to check against its Silhouette (core/art_direction.md > Drawn Size).
--lift raises the camera's aim by SU space units, so the figure sits lower in the frame: headroom for a part
standing up above the head (the Slinger's stowed launcher, round col11).
--facing turns the figure (degrees; 315 by default, the paint-overs' view; 0 shows its right side), writing
raw_<round>/<unit>_f<DEG>/.
--mark paints the parts whose names start with one of the given prefixes a pale, plain colour (its lights excepted),
writing raw_<round>/<unit>[_f<DEG>]_mark/: a reference that shows an edit model exactly where a dark part sits, how big
it is and which way it points (the Grenadier's launcher at 315, 2026-12-17).
"""
import importlib
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', '0001_faction_identity'))
import bpy  # noqa: E402
import stage  # noqa: E402
from figures import BLUE  # noqa: E402

stage.SS = 32  # one tile = 32 native px, rendered at 32x = 1024 px
FACING = 315

argv = sys.argv[sys.argv.index('--') + 1:]
out, rest = argv[0], argv[1:]
rnd = 'r1'
if rest[:1] == ['--round']:
    rnd, rest = rest[1], rest[2:]
lift = 0.0
if rest[:1] == ['--lift']:
    lift, rest = float(rest[1]), rest[2:]
facing = FACING
if rest[:1] == ['--facing']:
    facing, rest = int(rest[1]), rest[2:]
mark = ()
if rest[:1] == ['--mark']:
    mark, rest = tuple(rest[1].split(',')), rest[2:]
only = rest
figs = importlib.import_module('figures' if rnd == 'r1' else f'figures_{rnd}')
raw = 'raw' if rnd == 'r1' else f'raw_{rnd}'

for entry in figs.UNITS:
    key, title, faction, build = entry[:4]
    if only and key not in only:
        continue
    d = os.path.join(out, raw, (key if facing == FACING else f'{key}_f{facing}') + ('_mark' if mark else ''))
    os.makedirs(d, exist_ok=True)
    stage.reset()
    stage.clear_mats()
    sc = stage.setup_scene(frame_px=32, aim_h=0.06 + lift / 64)
    sc.cycles.samples = 32 if rnd != 'r1' else 64
    sc.cycles.use_denoising = True
    root = stage.empty('Root')
    build(root)
    stage.set_team(BLUE)
    if mark:
        pale = bpy.data.materials.new('mark')
        pale.use_nodes = True
        bsdf = pale.node_tree.nodes['Principled BSDF']
        bsdf.inputs['Base Color'].default_value = (0.78, 0.72, 0.6, 1)
        bsdf.inputs['Roughness'].default_value = 0.55
        for o in sc.objects:
            if o.type == 'MESH' and o.name.startswith(mark) and 'light' not in o.name:
                for slot in o.material_slots:
                    slot.link = 'OBJECT'
                    slot.material = pale
    if len(entry) > 4:
        s = entry[4] / figs.BASE_H
        root.scale = (s, s, s)
    parts = [o for o in sc.objects if o.type == 'MESH' and o.name != 'Ground']
    bpy.context.view_layer.update()
    top, reach, far = 0.0, 0.0, ''
    for o in parts:
        for v in o.data.vertices:
            w = o.matrix_world @ v.co
            top = max(top, w.z)
            r = math.hypot(w.x, w.y)
            if r > reach:
                reach, far = r, o.name
    print(f'SIZE {key}: top {top * 64:.1f} su, reach {reach * 64:.1f} su ({far})', flush=True)
    ground = bpy.data.objects['Ground']
    root.rotation_euler = (0, 0, math.radians(facing))
    ground.hide_render = True
    sc.render.filepath = os.path.join(d, 'obj.png')
    bpy.ops.render.render(write_still=True)
    ground.hide_render = False
    for o in parts:
        o.visible_camera = False
    sc.render.filepath = os.path.join(d, 'shadow.png')
    bpy.ops.render.render(write_still=True)
    print('DONE', key, flush=True)
