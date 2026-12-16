"""Render study 0005's infantry block-outs as paint-over inputs: one tile across at 1024 px, facing 315 deg
(towards the camera's lower right), in blue, plus a shadow pass.

blender -b --factory-startup --python render.py -- OUT_DIR [unit ...]
Writes OUT_DIR/raw/<unit>/{obj,shadow}.png; make_inputs.py composites them on dirt.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', '0001_faction_identity'))
import bpy  # noqa: E402
import stage  # noqa: E402
from figures import UNITS, BLUE  # noqa: E402

stage.SS = 32  # one tile = 32 native px, rendered at 32x = 1024 px
FACING = 315

argv = sys.argv[sys.argv.index('--') + 1:]
out, only = argv[0], argv[1:]

for key, title, faction, build in UNITS:
    if only and key not in only:
        continue
    d = os.path.join(out, 'raw', key)
    os.makedirs(d, exist_ok=True)
    stage.reset()
    stage.clear_mats()
    sc = stage.setup_scene(frame_px=32, aim_h=0.06)
    sc.cycles.samples = 64
    sc.cycles.use_denoising = True
    root = stage.empty('Root')
    build(root)
    stage.set_team(BLUE)
    parts = [o for o in sc.objects if o.type == 'MESH' and o.name != 'Ground']
    ground = bpy.data.objects['Ground']
    root.rotation_euler = (0, 0, math.radians(FACING))
    ground.hide_render = True
    sc.render.filepath = os.path.join(d, 'obj.png')
    bpy.ops.render.render(write_still=True)
    ground.hide_render = False
    for o in parts:
        o.visible_camera = False
    sc.render.filepath = os.path.join(d, 'shadow.png')
    bpy.ops.render.render(write_still=True)
    print('DONE', key, flush=True)
