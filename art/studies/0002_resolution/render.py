"""Render study 0002 (native resolution): study 0001's twelve variants at 192 px per tile, so post.py can
reduce the same render to 32, 48, 64 and 96 px per tile (blocks of 6, 4, 3 and 2).

blender -b --factory-startup --python render.py -- OUT_DIR [variant-filter ...]
Writes OUT_DIR/raw/<faction>_<style>/{obj_<team>_<deg>,shadow_<deg>}.png (336 x 336, a 56 px frame at 6x).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', '0001_faction_identity'))
import bpy  # noqa: E402
import stage  # noqa: E402
from variants import VARIANTS  # noqa: E402

stage.SS = 6  # 56 px frame -> 336 px render = 192 px per tile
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
        ground.hide_render = True
        for o in parts:
            o.visible_camera = True
        for team, hexc in TEAMS.items():
            stage.set_team(hexc)
            sc.render.filepath = os.path.join(d, f'obj_{team}_{deg:03d}.png')
            bpy.ops.render.render(write_still=True)
        ground.hide_render = False
        for o in parts:
            o.visible_camera = False
        sc.render.filepath = os.path.join(d, f'shadow_{deg:03d}.png')
        bpy.ops.render.render(write_still=True)
    print('DONE', key, flush=True)
