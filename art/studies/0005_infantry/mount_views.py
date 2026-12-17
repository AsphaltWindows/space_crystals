"""Study 0005, Syndicate round 6: close views of the Grenadier's mount block-out (figures_syn6), to check the
mechanism in 3D: a true side view (the camera level, at the unit's right) at several tilts, and the game camera's
view (orthographic, 53.13 degrees down) at two facings, framed on the arm.

blender -b --factory-startup --python mount_views.py -- OUT_DIR [--range | --full | --style closed|grip
    [--launcher drum|revolver|module] [--angle DEG]]
writes OUT_DIR/side_35_<style>.png (from its right side, the camera level), mount_out_<style>.png and
mount_in_<style>.png (the mount alone from its outer and its inner side) (the game's camera, facing 0); with --range, side_<angle>.png at 20, 35 and 45
degrees and game_<facing>.png at 315 and 0; with --full, the whole figure from its right side, the camera level
(OUT_DIR/full_side.png), to check the legs' stance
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

MOUNT = ('recv', 'sleeve', 'band0', 'band1', 'grip', 'hand_r', 'strut', 'barrel', 'muzzle', 'drum', 'hinge', 'collar_', 'top_strap',
         'trigger')  # the names they start with
SPAN = 20.0  # space units across the frame
SU = 1 / 64


def view(out, name, angle, facing, elev, span=SPAN, parts=MOUNT, alone=False, style='closed', launcher='drum'):
    stage.reset()
    stage.clear_mats()
    sc = stage.setup_scene(frame_px=20)
    sc.cycles.samples = 24
    sc.cycles.use_denoising = True
    sc.render.resolution_x = sc.render.resolution_y = 640
    root = stage.empty('Root')
    figures_syn6.grenadier(root, angle, style, launcher)
    stage.set_team(BLUE)
    root.rotation_euler = (0, 0, math.radians(facing))
    bpy.context.view_layer.update()
    if alone:   # the mount on its own, the figure hidden
        for o in sc.objects:
            if o.type == 'MESH' and not o.name.startswith(parts):
                o.hide_render = True
    pts = [o.matrix_world @ Vector(c) for o in sc.objects if o.type == 'MESH' and o.name != 'Ground'
           and (parts is None or o.name.startswith(parts)) for c in o.bound_box]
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
elif '--range' in args:
    for a in (20, 35, 45):
        view(out, f'side_{a}', a, 0, 0.0)
    for f in (315, 0):
        view(out, f'game_{f}', 35, f, math.degrees(stage.PHI))
else:
    st = args[args.index('--style') + 1] if '--style' in args else 'closed'
    ln = args[args.index('--launcher') + 1] if '--launcher' in args else 'drum'   # drum | revolver | module
    ang = float(args[args.index('--angle') + 1]) if '--angle' in args else 35.0
    sfx = st if ln == 'drum' else f'{st}_{ln}'
    sfx += '' if ang == 35.0 else f'_{ang:g}'
    sp = SPAN * 1.35 if ln == 'revolver' else SPAN                               # the revolver's barrel is longer
    view(out, f'side_{ang:g}_{sfx}', ang, 0, 0.0, span=sp, style=st, launcher=ln)
    view(out, f'mount_out_{sfx}', ang, 0, 0.0, span=sp, alone=True, style=st, launcher=ln)
    view(out, f'mount_in_{sfx}', ang, 180, 0.0, span=sp, alone=True, style=st, launcher=ln)
