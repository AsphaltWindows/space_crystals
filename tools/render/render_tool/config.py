"""`asset.toml` and the stage's `stage.toml`, read and checked (`artifacts/director/art/contract.md > asset.toml`,
`> The stage`). Plain Python, no Blender."""
import os
import re
import tomllib

from . import layout, reduce

CONTRACT = 1
DEFAULT_FPS = 8
DEFAULT_LOOP = True
DEFAULT_COVERAGE = 0.5
CLOCKS = ('time', 'stride')    # `artifacts/director/art/contract.md > Parts, facings and orientations`
STRIDE_CLASS, STRIDE_ANIMATION = 'infantry', 'move'
HULL, TURRET = 'hull', 'turret'
TURRET_CASTER = 'turret_caster'    # the turret's optional mesh that shades the hull, in place of the turret
LAYERS = ('raised', 'ground')      # `artifacts/director/art/contract.md > asset.toml`: a part's drawing layer


class ToolError(Exception):
    """A refusal: its message names what is wrong."""


def _load(path, what):
    if not os.path.isfile(path):
        raise ToolError(f'{what} not found: {path}')
    try:
        with open(path, 'rb') as f:
            return tomllib.load(f)
    except tomllib.TOMLDecodeError as e:
        raise ToolError(f'{path}: {e}') from e


def _number(table, key, where, positive=False):
    v = table.get(key)
    if isinstance(v, bool) or not isinstance(v, (int, float)):
        raise ToolError(f'{where}: `{key}` must be a number')
    if positive and v <= 0:
        raise ToolError(f'{where}: `{key}` must be positive')
    return float(v)


def load_stage(path):
    """The stage's values, checked."""
    t = _load(path, 'the stage')
    where = path
    stage = {
        'phi_deg': _number(t, 'phi_deg', where, positive=True),
        'engine': t.get('engine'),
        'samples': int(_number(t, 'samples', where, positive=True)),
    }
    if not stage['phi_deg'] < 90:
        raise ToolError(f'{where}: `phi_deg` must be below 90')
    if stage['engine'] != 'CYCLES':
        raise ToolError(f'{where}: engine {stage["engine"]!r}: the tool renders with CYCLES only (its shader AOV '
                        'and shadow catcher)')
    sun = t.get('sun')
    if not isinstance(sun, dict):
        raise ToolError(f'{where}: no [sun] table')
    stage['sun'] = {k: _number(sun, k, f'{where} [sun]') for k in ('azimuth_deg', 'elevation_deg', 'energy',
                                                                    'angle_deg')}
    if not 0 < stage['sun']['elevation_deg'] <= 90:
        raise ToolError(f'{where} [sun]: `elevation_deg` must be in (0, 90]')
    world = t.get('world')
    if not isinstance(world, dict):
        raise ToolError(f'{where}: no [world] table')
    color = world.get('color')
    if not isinstance(color, str) or not re.fullmatch(r'#[0-9a-fA-F]{6}', color):
        raise ToolError(f'{where} [world]: `color` must be "#rrggbb"')
    stage['world'] = {'color': color, 'strength': _number(world, 'strength', f'{where} [world]')}
    red = t.get('reduce', {})
    if not isinstance(red, dict):
        raise ToolError(f'{where}: `reduce` must be a table')
    coverage = _number(red, 'coverage', f'{where} [reduce]') if 'coverage' in red else DEFAULT_COVERAGE
    if not 0 < coverage <= 1:
        raise ToolError(f'{where} [reduce]: `coverage` must be in (0, 1]')
    stage['reduce'] = {'coverage': coverage}
    for key in reduce.SHARPEN_KEYS:    # the sharpen step's values: kept only if the stage gives them
        if key in red:
            stage['reduce'][key] = _number(red, key, f'{where} [reduce]', positive=key == 'sharpen_sigma')
    return stage


def load_asset(asset_dir):
    """The asset's `asset.toml`, checked, with its model file: a dict with `contract`, `class`, `parts`,
    `symmetry` (buildings) or None, `turret_holdout` (true or false), `animations` (a list of dicts: name, first,
    last, fps, loop, clock), `layers` (`load_layers`) and `model` (the path of `model.py` or `model.blend`)."""
    path = os.path.join(asset_dir, 'asset.toml')
    t = _load(path, 'asset.toml')
    contract = t.get('contract')
    if contract != CONTRACT:
        raise ToolError(f'{path}: contract {contract!r}: this tool renders contract {CONTRACT} only')
    cls = t.get('class')
    if cls not in layout.CLASSES:
        raise ToolError(f'{path}: unknown class {cls!r} (one of {", ".join(layout.CLASSES)})')
    parts = t.get('parts')
    if not isinstance(parts, list) or not parts or not all(isinstance(p, str) and p for p in parts):
        raise ToolError(f'{path}: `parts` must be a non-empty list of names')
    if len(set(parts)) != len(parts):
        raise ToolError(f'{path}: a part is listed twice')
    turret_holdout = t.get('turret_holdout', False)
    if not isinstance(turret_holdout, bool):
        raise ToolError(f'{path}: `turret_holdout` must be true or false')
    if turret_holdout and not all(p in parts for p in (HULL, TURRET)):
        raise ToolError(f'{path}: `turret_holdout` needs a `{HULL}` and a `{TURRET}` part')
    symmetry = t.get('symmetry')
    if cls == 'building':
        if symmetry not in layout.SYMMETRIES:
            raise ToolError(f'{path}: a building needs a `symmetry`, one of {", ".join(layout.SYMMETRIES)} '
                            f'(found {symmetry!r})')
    elif symmetry is not None:
        raise ToolError(f'{path}: `symmetry` is for buildings only')
    anims = t.get('animations')
    if not isinstance(anims, dict) or 'idle' not in anims:
        raise ToolError(f'{path}: no `[animations.idle]` (every asset needs an idle animation)')
    animations = []
    for name, a in anims.items():
        where = f'{path} [animations.{name}]'
        frames = a.get('frames') if isinstance(a, dict) else None
        if (not isinstance(frames, list) or len(frames) != 2 or not all(type(f) is int for f in frames)
                or frames[0] > frames[1]):
            raise ToolError(f'{where}: `frames` must be [first, last] timeline frames, first <= last')
        fps = a.get('fps', DEFAULT_FPS)
        if isinstance(fps, bool) or not isinstance(fps, (int, float)) or fps <= 0:
            raise ToolError(f'{where}: `fps` must be a positive number')
        loop = a.get('loop', DEFAULT_LOOP)
        if not isinstance(loop, bool):
            raise ToolError(f'{where}: `loop` must be true or false')
        clock = a.get('clock', CLOCKS[0])
        if clock not in CLOCKS:
            raise ToolError(f'{where}: `clock` must be "time" or "stride" (found {clock!r})')
        if clock == 'stride' and (cls, name) != (STRIDE_CLASS, STRIDE_ANIMATION):
            raise ToolError(f'{where}: `clock = "stride"` is for an {STRIDE_CLASS} `{STRIDE_ANIMATION}` '
                            'animation only')
        if clock == 'stride' and not loop:
            raise ToolError(f'{where}: an animation on the stride clock always loops (no `loop = false`)')
        animations.append({'name': name, 'first': frames[0], 'last': frames[1], 'fps': fps, 'loop': loop,
                           'clock': clock})
    models = [m for m in ('model.py', 'model.blend') if os.path.isfile(os.path.join(asset_dir, m))]
    if len(models) != 1:
        raise ToolError(f'{asset_dir}: needs exactly one of model.py and model.blend (found {models or "none"})')
    layers = load_layers(t.get('layers', {}), parts, [a['name'] for a in animations], path)
    return {'contract': contract, 'class': cls, 'parts': parts, 'symmetry': symmetry,
            'turret_holdout': turret_holdout, 'animations': animations, 'layers': layers,
            'model': os.path.join(asset_dir, models[0])}


def load_layers(table, parts, animations, path):
    """The `[layers.<part>]` tables, checked: `{part: (layer, animations)}`, the animations those in which the part
    is drawn in its layer, all of them unless the table names some. A part not in it keeps the plain order."""
    if not isinstance(table, dict):
        raise ToolError(f'{path}: `layers` must be a table of parts')
    out = {}
    for name, t in table.items():
        where = f'{path} [layers.{name}]'
        if name not in parts:
            raise ToolError(f'{where}: no part {name!r} in `parts`')
        if not isinstance(t, dict):
            raise ToolError(f'{where}: must be a table')
        unknown = sorted(set(t) - {'layer', 'animations'})
        if unknown:
            raise ToolError(f'{where}: unknown key {unknown[0]!r} (`layer`, `animations`)')
        layer = t.get('layer')
        if layer not in LAYERS:
            raise ToolError(f'{where}: unknown layer {layer!r} (one of {", ".join(LAYERS)})')
        named = t.get('animations', animations)
        if not isinstance(named, list) or not named or not all(isinstance(a, str) for a in named):
            raise ToolError(f'{where}: `animations` must be a non-empty list of animation names')
        for a in named:
            if a not in animations:
                raise ToolError(f'{where}: unknown animation {a!r} (not in `[animations]`)')
        if len(set(named)) != len(named):
            raise ToolError(f'{where}: an animation is named twice')
        out[name] = (layer, [a for a in animations if a in named])
    return out


def casters(part, parts):
    """The parts that shade `part` as shadow casters the camera doesn't see, among the asset's `parts`
    (`artifacts/director/art/contract.md > Parts, facings and orientations`): a turreted vehicle's `hull` and `turret`
    each the other; any other part none."""
    pair = (HULL, TURRET)
    if part in pair and all(p in parts for p in pair):
        return [p for p in pair if p != part]
    return []


def part_rows(asset, part, facings_override=None):
    """How a part's rows go: `('facings', n)` or `('orientations', (row_of, representatives))`. A part named
    `turret` turns on its own: 32 facings, on a building too."""
    if part == TURRET:
        return 'facings', facings_override or layout.TURRET_FACINGS
    if asset['class'] == 'building':
        return 'orientations', layout.orientation_rows(asset['symmetry'])
    return 'facings', facings_override or layout.FACINGS[asset['class']]
