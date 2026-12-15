"""Render study 0003: the GDO Raptor's three looks with the detail layer, at 192 px per tile (as study 0002),
so 0002's post.py reduces them to 32, 48, 64 and 96 px per tile.

blender -b --factory-startup --python render.py -- OUT_DIR [styles ...]
Writes OUT_DIR/raw/gdo_<style>_detail/{obj_<team>_<deg>,shadow_<deg>}.png.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', '0001_faction_identity'))
sys.path.insert(0, HERE)
import bpy  # noqa: E402
import stage  # noqa: E402
from variants import raptor  # noqa: E402
from detail import raptor_detail  # noqa: E402

stage.SS = 6
TEAMS = {'blue': '#2f6fe0', 'red': '#d8342c'}
FACINGS = [0, 45, 90, 135, 180, 225, 270, 315]

argv = sys.argv[sys.argv.index('--') + 1:]
out = argv[0]
styles = argv[1:] or ['A', 'B', 'C']

for style in styles:
    key = f'gdo_{style}_detail'
    d = os.path.join(out, 'raw', key)
    os.makedirs(d, exist_ok=True)
    stage.reset()
    stage.clear_mats()
    sc = stage.setup_scene()
    raptor(style)
    raptor_detail(style)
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
