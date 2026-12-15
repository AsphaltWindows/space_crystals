"""Render study 0001: every variant at 8 facings, in two team colours, plus a shadow pass.

blender -b --factory-startup --python render.py -- OUT_DIR [variant-filter ...]
Writes OUT_DIR/raw/<faction>_<style>/{obj_<team>_<deg>,shadow_<deg>}.png at 4x; post.py reduces them.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy  # noqa: E402
import stage  # noqa: E402
from variants import VARIANTS  # noqa: E402

TEAMS = {'blue': '#2f6fe0', 'red': '#d8342c'}
FACINGS = [0, 45, 90, 135, 180, 225, 270, 315]

argv = sys.argv[sys.argv.index('--') + 1:]
out = argv[0]
only = argv[1:]

for faction, vehicle, style, build, title, _ in VARIANTS:
    key = f'{faction}_{style}'
    if only and key not in only:
        continue
    d = os.path.join(out, 'raw', key)
    os.makedirs(d, exist_ok=True)
    stage.reset()
    stage.clear_mats()
    sc = stage.setup_scene()
    build(style)
    root = bpy.data.objects['Root']
    parts = [o for o in sc.objects if o.type == 'MESH' and o.name != 'Ground']
    ground = bpy.data.objects['Ground']
    for deg in FACINGS:
        root.rotation_euler = (0, 0, math.radians(deg))
        # object pass: ground hidden
        ground.hide_render = True
        for o in parts:
            o.visible_camera = True
        for team, hexc in TEAMS.items():
            stage.set_team(hexc)
            sc.render.filepath = os.path.join(d, f'obj_{team}_{deg:03d}.png')
            bpy.ops.render.render(write_still=True)
        # shadow pass: parts cast shadows but are not seen
        ground.hide_render = False
        for o in parts:
            o.visible_camera = False
        sc.render.filepath = os.path.join(d, f'shadow_{deg:03d}.png')
        bpy.ops.render.render(write_still=True)
    print('DONE', key, flush=True)
