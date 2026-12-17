"""Study 0005, Syndicate round 6: close views of the Grenadier's mount block-out (figures_syn6), to check the
mechanism in 3D: a true side view (the camera level, at the unit's right) at several tilts, and the game camera's
view (orthographic, 53.13 degrees down) at two facings, framed on the arm.

blender -b --factory-startup --python mount_views.py -- OUT_DIR [--full]
writes OUT_DIR/side_<angle>.png, OUT_DIR/game_<facing>.png; with --full, the whole figure from its right side, the
camera level (OUT_DIR/full_side.png), to check the legs' stance
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', '0001_faction_identity'))
import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402
import stage  # noqa: E402
from figures import BLUE  # noqa: E402
import figures_syn6  # noqa: E402

MOUNT = ('sleeve', 'band0', 'band1', 'strut_head', 'strut_outer', 'strut_rod', 'barrel', 'muzzle', 'drum', 'hinge',
         'collar_bracket', 'collar_ring', 'collar_pin')
SPAN = 20.0  # space units across the frame
SU = 1 / 64


def view(out, name, angle, facing, elev, span=SPAN, parts=MOUNT):
    stage.reset()
    stage.clear_mats()
    sc = stage.setup_scene(frame_px=20)
    sc.cycles.samples = 24
    sc.cycles.use_denoising = True
    sc.render.resolution_x = sc.render.resolution_y = 640
    root = stage.empty('Root')
    figures_syn6.grenadier(root, angle)
    stage.set_team(BLUE)
    root.rotation_euler = (0, 0, math.radians(facing))
    bpy.context.view_layer.update()
    pts = [o.matrix_world @ Vector(c) for o in sc.objects if o.type == 'MESH' and o.name != 'Ground'
           and (parts is None or o.name in parts) for c in o.bound_box]
    t = sum(pts, Vector()) / len(pts)
    cam = sc.camera
    cam.data.ortho_scale = span * SU
    e = math.radians(elev)
    cam.location = t + Vector((0, -20 * math.cos(e), 20 * math.sin(e)))
    cam.rotation_euler = (math.pi / 2 - e, 0, 0)
    sc.render.pixel_aspect_x = 1.0 / math.sin(e) if elev > 1 else 1.0
    bpy.data.objects['Ground'].hide_render = True
    sc.render.filepath = os.path.join(out, f'{name}.png')
    bpy.ops.render.render(write_still=True)
    print('DONE', name, flush=True)


args = sys.argv[sys.argv.index('--') + 1:]
out = args[0]
os.makedirs(out, exist_ok=True)
if '--full' in args:
    view(out, 'full_side', figures_syn6.ANGLE, 0, 0.0, span=56, parts=None)
else:
    for a in (20, 35, 45):
        view(out, f'side_{a}', a, 0, 0.0)
    for f in (315, 0):
        view(out, f'game_{f}', 35, f, math.degrees(stage.PHI))
