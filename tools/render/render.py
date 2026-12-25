"""The render tool: an asset's model to the game's sprite sheets and `sprite.json`, by the asset contract
(`artifacts/director/art/contract.md`; docs/architecture/art-pipeline.md).

blender -b --factory-startup --python tools/render/render.py -- <asset dir> <out dir>
    [--stage <toml>] [--facings N] [--samples N] [--threads N]

For each part, alone: a row per facing or distinct building orientation, a column per animation frame. Each cell is
rendered twice at 4× (the colour with the team and glow share AOVs; the shadow, sun only, the part unseen by the
camera), reduced to native pixels at the stage's coverage, and cropped to the smallest cell fitting every row and frame.
"""
import argparse
import math
import os
import shutil
import sys
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)
REPO = os.path.dirname(os.path.dirname(HERE))
ART = os.path.join(REPO, 'art')
DEFAULT_STAGE = os.path.join(ART, 'stage.toml')
BLENDER = (5, 3, 1)
TEAM_GREY = 0.5   # TeamColor's linear base colour: a mid grey leaves headroom for the shading's highlights
TERRAIN_GREY = 0.5   # Terrain's, likewise
MARGIN = 2        # native px of canvas around the predicted extent (the pixel filter, the sun's penumbra)

import numpy as np  # noqa: E402

from render_tool import config, layout, reduce, sheet  # noqa: E402
from render_tool.config import HULL, TURRET, TURRET_CASTER, ToolError  # noqa: E402


def parse_args(argv):
    p = argparse.ArgumentParser(prog='render.py', description='Renders an asset into sprite sheets.')
    p.add_argument('asset_dir', help='the asset folder: asset.toml and model.py or model.blend')
    p.add_argument('out_dir', help='where the sheets and sprite.json go')
    p.add_argument('--stage', help=f'the stage (default: {os.path.relpath(DEFAULT_STAGE, REPO)})')
    p.add_argument('--facings', type=int, help='facings of every turning part (tests and previews)')
    p.add_argument('--samples', type=int, help="samples per pixel instead of the stage's (tests and previews)")
    p.add_argument('--threads', type=int, help='render threads (default: all)')
    a = p.parse_args(argv)
    for k in ('facings', 'samples', 'threads'):
        if getattr(a, k) is not None and getattr(a, k) < 1:
            raise ToolError(f'--{k} must be at least 1')
    return a


def _mat4(m3=None, t=(0.0, 0.0, 0.0)):
    m = np.eye(4)
    if m3 is not None:
        m[:3, :3] = np.array(m3)
    m[:3, 3] = t
    return m


def _apply(m, pts):
    return pts @ m[:3, :3].T + m[:3, 3]


def _screen(pts, phi_deg):
    """World points to screen px from the origin's projection (right, down)."""
    hp = layout.height_px_per_gu(phi_deg)
    return np.stack([layout.PX_PER_GU * pts[:, 0], -layout.PX_PER_GU * pts[:, 1] - hp * pts[:, 2]], axis=-1)


def _shadows(pts, light):
    k = pts[:, 2:3] / light[2]
    out = pts - k * np.array(light)
    out[:, 2] = 0.0
    return out


def render_part(st, scene_mod, asset, name, part_obj, pivot_obj, caster_objs, facings, out_dir, work):
    """Renders one part's sheets, shaded by the parts `caster_objs` as the rig poses them with it (`Stage.render`),
    a turret also hidden where they hide it when the asset sets `turret_holdout`; returns its `sprite.json` entry."""
    phi = st.stage['phi_deg']
    names = {o.name for o in scene_mod.descendants(part_obj)} - {TURRET_CASTER}
    casters = {o.name for c in caster_objs for o in scene_mod.descendants(c)}
    if name == HULL and TURRET_CASTER in casters:
        casters = {TURRET_CASTER}    # a full-turn turret's solid of revolution shades the hull, not its barrels
    holdout = name == TURRET and asset['turret_holdout']
    points = scene_mod.points_of(part_obj)
    frames = [f for a in asset['animations'] for f in range(a['first'], a['last'] + 1)]
    kind, rows = config.part_rows(asset, name, facings)
    if kind == 'facings':
        turns = [layout.facing_matrix(i, rows) for i in range(rows)]
    else:
        turns = [layout.orientation_matrix(o) for o in rows[1]]

    # The model at each frame, unturned: its geometry's corners, its points, the turret's ground origin.
    corners, positions, origins = [], [], []
    st.set_rig(np.eye(4))
    for f in frames:
        st.scene.frame_set(f)
        corners.append(scene_mod.world_corners(names))
        positions.append({p.name: scene_mod.world_position(p) for p in points})
        o = scene_mod.world_position(pivot_obj) if name == TURRET else np.zeros(3)
        origins.append(np.array([o[0], o[1], 0.0]))
    if not any(len(c) for c in corners):
        raise ToolError(f'part {name!r} has no geometry')
    rigs = [[_mat4(t) @ _mat4(t=-origins[c]) for c in range(len(frames))] for t in turns]

    # The canvas: every row's and frame's geometry and its shadow on the ground, with a margin.
    ext = []
    for r in rigs:
        for c, m in enumerate(r):
            w = _apply(m, corners[c])
            ext.append(_screen(np.concatenate([w, _shadows(w, st.to_light)]), phi))
    ext = np.concatenate(ext)
    x0, y0 = math.floor(ext[:, 0].min()) - MARGIN, math.floor(ext[:, 1].min()) - MARGIN
    x1, y1 = math.ceil(ext[:, 0].max()) + MARGIN, math.ceil(ext[:, 1].max()) + MARGIN
    width, height, ax, ay = x1 - x0, y1 - y0, -x0, -y0
    st.set_canvas(width, height, ax, ay)
    st.show(names)
    print(f'render.py: {name}: {len(rigs)} rows x {len(frames)} columns, canvas {width}x{height}', flush=True)

    # A part with `Terrain` surfaces also gets its ground layer (`reduce.reduce_ground`).
    terrain = st.terrain and scene_mod.uses_material(names, scene_mod.TERRAIN_MATERIAL)
    colours, masks, grounds = [], [], []
    path = os.path.join(work, 'pass.exr')
    for r in rigs:
        colours.append([])
        masks.append([])
        grounds.append([])
        for c, f in enumerate(frames):
            st.scene.frame_set(f)
            st.set_rig(r[c])
            rgb, alpha, team, glow, ground = st.render(path, names, shadow=False, casters=casters, holdout=holdout)
            shadow = st.render(path, names, shadow=True)
            coverage = st.stage['reduce']['coverage']
            col, mask = reduce.reduce_cell(rgb, alpha, team, glow, shadow, coverage, sharpen=st.stage['reduce'])
            colours[-1].append(col)
            masks[-1].append(mask)
            if terrain:
                try:
                    grounds[-1].append(reduce.reduce_ground(alpha, *ground, layout.height_px_per_gu(phi), coverage))
                except ValueError as e:
                    raise ToolError(f'part {name!r}: {e}') from None
    every = [c for row in colours for c in row] + [m for row in masks for m in row]
    used = reduce.used_box(every)
    if used and (used[0] == 0 or used[1] == 0 or used[2] == width or used[3] == height):
        raise ToolError(f'part {name!r} reaches the edge of its canvas: its extent was underestimated')
    bx0, by0, bx1, by1 = reduce.even_box(used, width, height)
    colour_sheet = sheet.pack([[c[by0:by1, bx0:bx1] for c in row] for row in colours])
    mask_sheet = sheet.pack([[m[by0:by1, bx0:bx1] for m in row] for row in masks])
    sheet.write_png(os.path.join(out_dir, f'{name}.png'), colour_sheet, srgb=True)
    sheet.write_png(os.path.join(out_dir, f'{name}.mask.png'), mask_sheet, srgb=False)

    entry = {
        'name': name,
        'sheet': f'{name}.png',
        'mask': f'{name}.mask.png',
    }
    if terrain:
        ground_sheet = sheet.pack([[g[by0:by1, bx0:bx1] for g in row] for row in grounds])
        sheet.write_png(os.path.join(out_dir, f'{name}.ground.png'), ground_sheet, srgb=False)
        entry['ground'] = f'{name}.ground.png'
    entry.update({
        'cell': [bx1 - bx0, by1 - by0],
        'anchor': [ax - bx0, ay - by0],
        'rows': len(rigs),
        'columns': len(frames),
    })
    if kind == 'facings':
        entry['facings'] = rows
    else:
        entry['orientations'] = rows[0]
    # A part declared in a drawing layer has it named in the animations it holds in (`config.load_layers`).
    layer, layered = asset['layers'].get(name, (None, []))
    column, anims = 0, []
    for a in asset['animations']:
        n = a['last'] - a['first'] + 1
        anims.append({'name': a['name'], 'column': column, 'frames': n, 'fps': a['fps'], 'loop': a['loop'],
                      'clock': a['clock']})
        if a['name'] in layered:
            anims[-1]['layer'] = layer
        column += n
    entry['animations'] = anims
    entry['points'] = {
        p.name: [[sheet.rounded(layout.project(_apply(r[c], positions[c][p.name][None])[0], phi))
                  for c in range(len(frames))] for r in rigs]
        for p in points
    }
    return entry


def check_blender(version):
    """Refuses any Blender but `BLENDER` (`artifacts/director/art/contract.md > Folders`)."""
    if tuple(version) != BLENDER:
        raise ToolError(f'Blender {".".join(map(str, version))}: the tool needs Blender '
                        f'{".".join(map(str, BLENDER))}')


def run(argv):
    """Renders the asset `argv` names; returns the `sprite.json` written. Raises `ToolError` on a refusal."""
    import bpy
    check_blender(tuple(bpy.app.version))
    args = parse_args(argv)
    stage = config.load_stage(os.path.abspath(args.stage or DEFAULT_STAGE))
    asset_dir = os.path.abspath(args.asset_dir)
    out_dir = os.path.abspath(args.out_dir)
    asset = config.load_asset(asset_dir)
    if args.samples:
        stage['samples'] = args.samples

    from render_tool import scene as scene_mod
    scene_mod.reset()
    asset_obj = scene_mod.load_model(asset['model'], asset_dir, ART)
    parts, pivot = scene_mod.check_parts(asset_obj, asset['parts'])
    st = scene_mod.Stage(stage, asset_obj, args.threads, TEAM_GREY, TERRAIN_GREY)

    os.makedirs(out_dir, exist_ok=True)
    work = os.path.join(out_dir, '.work')
    os.makedirs(work, exist_ok=True)
    try:
        entries = [render_part(st, scene_mod, asset, name, parts[name], pivot,
                               [parts[c] for c in config.casters(name, asset['parts'])], args.facings, out_dir, work)
                   for name in asset['parts']]
    finally:
        shutil.rmtree(work, ignore_errors=True)
    data = {
        'contract': config.CONTRACT,
        'kind': os.path.basename(asset_dir),
        'class': asset['class'],
    }
    if asset['symmetry']:
        data['symmetry'] = asset['symmetry']
    data.update({
        'blender': bpy.app.version_string,
        'stage': stage,
        'team_grey': TEAM_GREY,
    })
    if any('ground' in e for e in entries):
        data['terrain_grey'] = TERRAIN_GREY
    data.update({
        'px_per_gu': layout.PX_PER_GU,
        'height_px_per_gu': sheet.rounded(layout.height_px_per_gu(stage['phi_deg']), 6),
        'parts': entries,
    })
    sheet.write_json(os.path.join(out_dir, 'sprite.json'), data)
    print(f'render.py: wrote {out_dir}', flush=True)
    return data


def main():
    argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    try:
        run(argv)
    except ToolError as e:
        print(f'render.py: error: {e}', file=sys.stderr, flush=True)
        sys.exit(1)
    except Exception:
        # Blender would print the traceback and exit 0.
        traceback.print_exc()
        sys.exit(1)


if __name__ == '__main__':
    main()
