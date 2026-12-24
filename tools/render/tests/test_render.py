"""The render tool end to end, in Blender: the projection, the test tank and hut, the `.blend` path, the refusals.

Every render at 8 samples and 2 threads, written under tests/.out/ (ignored).
"""
import json
import math
import os
import shutil
import subprocess
import unittest
from unittest import mock

import bpy
import numpy as np

import render
from render_tool import sheet
from render_tool import scene as scene_mod
from render_tool.config import ToolError

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.join(HERE, 'assets')
TANK = os.path.join(ASSETS, 'test_tank')
STAGE = os.path.join(HERE, 'stage.toml')
OUT = os.path.join(HERE, '.out')
FAST = ['--samples', '8', '--threads', '2']
PHI = 53.130102           # tests/stage.toml
COT = 1 / math.tan(math.radians(PHI))
SUN_AZIMUTH = 215         # tests/stage.toml: towards the light


def render_asset(asset_dir, name, *extra):
    """Renders `asset_dir` into `.out/<name>` with the test stage; returns the out folder and `sprite.json`."""
    out = os.path.join(OUT, name)
    shutil.rmtree(out, ignore_errors=True)
    data = render.run([asset_dir, out, '--stage', STAGE, *FAST, *extra])
    return out, data


_tank = []


def tank():
    """test_tank at 4 facings, rendered once for every test that reads it."""
    if not _tank:
        _tank.append(render_asset(TANK, 'test_tank', '--facings', '4'))
    return _tank[0]


_alone = []


def tank_alone():
    """test_tank as `tank` renders it, but each part with no casters (`config.casters` patched)."""
    if not _alone:
        with mock.patch.object(render.config, 'casters', lambda part, parts: []):
            _alone.append(render_asset(TANK, 'test_tank_alone', '--facings', '4'))
    return _alone[0]


def part(data, name):
    return next(p for p in data['parts'] if p['name'] == name)


def cells(out, entry, mask=False):
    """The part's sheet cut into `[row][column]` cells."""
    img, _ = sheet.read_png(os.path.join(out, entry['mask' if mask else 'sheet']))
    w, h = entry['cell']
    return [[img[r * h:(r + 1) * h, c * w:(c + 1) * w] for c in range(entry['columns'])]
            for r in range(entry['rows'])]


def screen_px(cell, entry, where):
    """The screen positions (right, down; from the anchor) of the centres of the cell's pixels where `where`."""
    ys, xs = np.nonzero(where)
    ax, ay = entry['anchor']
    return np.stack([xs + 0.5 - ax, ys + 0.5 - ay], axis=-1)


def to_screen(p):
    """A world point on screen from the origin's projection, native px (right, down), by the contract's numbers
    (`artifacts/director/art/contract.md > The stage`), not the tool's."""
    x, y, z = p
    return np.array([64 * x, -64 * y - 64 * COT * z])


def turned(p, heading_deg):
    """A model point turned for sim heading θ: by −θ about +Z (`artifacts/director/art/contract.md > Space`)."""
    a = -math.radians(heading_deg)
    x, y, z = p
    return (x * math.cos(a) - y * math.sin(a), x * math.sin(a) + y * math.cos(a), z)


class Projection(unittest.TestCase):
    """Small cubes at known points: each lands where the contract's projection puts it, within a pixel."""

    @classmethod
    def setUpClass(cls):
        cls.out, cls.data = render_asset(os.path.join(ASSETS, 'test_markers'), 'test_markers', '--facings', '1')
        cls.entry = part(cls.data, 'body')
        cls.cell = cells(cls.out, cls.entry)[0][0]

    def centre(self, p):
        """The centroid of the opaque pixels within 16 px (a quarter GU: the whole marker) of where `p` should land."""
        pts = screen_px(self.cell, self.entry, self.cell[..., 3] > 0)
        near = pts[np.abs(pts - to_screen(p)).max(axis=1) < 16]
        self.assertGreater(len(near), 10, f'no marker near {p}')
        return near.mean(axis=0)

    def test_the_origin_on_the_anchor(self):
        np.testing.assert_allclose(self.centre((0, 0, 0)), (0, 0), atol=1.0)

    def test_one_gu_east_is_64_px_right(self):
        np.testing.assert_allclose(self.centre((1, 0, 0)) - self.centre((0, 0, 0)), (64, 0), atol=1.0)

    def test_one_gu_north_is_64_px_up(self):
        np.testing.assert_allclose(self.centre((0, 1, 0)) - self.centre((0, 0, 0)), (0, -64), atol=1.0)

    def test_one_gu_up_is_64_cot_phi_px_up(self):
        np.testing.assert_allclose(self.centre((-1, 0, 1)) - self.centre((-1, 0, 0)), (0, -64 * COT), atol=1.0)

    def test_the_point_less_part_has_one_row(self):
        self.assertEqual((self.entry['rows'], self.entry['facings'], self.entry['points']), (1, 1, {}))


class Tank(unittest.TestCase):
    """test_tank (tests/assets/test_tank/model.py) at 4 facings, end to end."""

    @classmethod
    def setUpClass(cls):
        cls.out, cls.data = tank()

    def test_the_files(self):
        names = sorted(os.listdir(self.out))
        self.assertEqual(names, ['hull.mask.png', 'hull.png', 'sprite.json', 'turret.mask.png', 'turret.png'])
        with open(os.path.join(self.out, 'sprite.json')) as f:
            self.assertEqual(json.load(f), json.loads(json.dumps(self.data)))
        self.assertEqual((self.data['contract'], self.data['kind'], self.data['class']), (1, 'test_tank', 'vehicle'))
        self.assertEqual([p['name'] for p in self.data['parts']], ['hull', 'turret'])

    def test_the_sheet_sizes(self):
        for entry in self.data['parts']:
            self.assertEqual((entry['rows'], entry['columns'], entry['facings']), (4, 3, 4))
            w, h = entry['cell']
            for key in ('sheet', 'mask'):
                img, kinds = sheet.read_png(os.path.join(self.out, entry[key]))
                self.assertEqual(img.shape, (4 * h, 3 * w, 4), entry[key])
                self.assertEqual('sRGB' in kinds, key == 'sheet', entry[key])   # the mask is linear
            self.assertEqual(entry['animations'], [
                {'name': 'idle', 'column': 0, 'frames': 1, 'fps': 8, 'loop': True, 'clock': 'time'},
                {'name': 'move', 'column': 1, 'frames': 2, 'fps': 8, 'loop': True, 'clock': 'time'},
            ])

    def check_point(self, entry, name, radius_gu, heights_gu):
        pts = entry['points'][name]
        for i, row in enumerate(pts):
            theta = math.radians(i * 90)
            for c, (dx, dy, h) in enumerate(row):
                r = 64 * radius_gu
                np.testing.assert_allclose((dx, dy, h), (r * math.cos(theta), r * math.sin(theta),
                                                         64 * COT * heights_gu[c]), atol=0.01,
                                           err_msg=f'{name} facing {i} column {c}')

    def test_the_pivot_turns_with_the_hull(self):
        # The pivot: 0.1 GU ahead of the hull's origin, 0.5 GU up; the move animation's frame 3 bobs 0.06 higher.
        hull = part(self.data, 'hull')
        self.assertEqual(sorted(hull['points']), ['turret_pivot'])   # `_helper` ignored
        self.check_point(hull, 'turret_pivot', 0.1, (0.5, 0.5, 0.56))

    def test_the_muzzle_turns_with_the_turret(self):
        # The muzzle: 0.75 GU ahead of the turret's origin (the ground under the pivot), 0.6 GU up.
        self.check_point(part(self.data, 'turret'), 'muzzle', 0.75, (0.6, 0.6, 0.66))

    def test_the_team_share_only_within_the_stripe(self):
        hull = part(self.data, 'hull')
        masks = cells(self.out, hull, mask=True)
        lift = (0.0, 0.0, 0.06)
        for i in range(4):
            for c in range(3):
                # The stripe: 0.2 × 0.6 × 0.02 GU centred at (−0.35, 0, 0.51), bobbing with the hull.
                corners = [to_screen(turned((-0.35 + sx * 0.1, sy * 0.3, 0.51 + sz * 0.01 + lift[c]), i * 90))
                           for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
                lo, hi = np.min(corners, axis=0) - 1, np.max(corners, axis=0) + 1
                red = screen_px(masks[i][c], hull, masks[i][c][..., 0] > 0)
                self.assertGreater(len(red), 20, f'facing {i} column {c}: no team share')
                inside = ((red >= lo) & (red <= hi)).all(axis=1)
                self.assertTrue(inside.all(), f'facing {i} column {c}: team share at {red[~inside][:5]}, '
                                              f'outside {lo}..{hi}')

    def test_the_shadow_falls_away_from_the_sun(self):
        hull = part(self.data, 'hull')
        colours, masks = cells(self.out, hull), cells(self.out, hull, mask=True)
        a = math.radians(SUN_AZIMUTH + 180)
        away = np.array([math.cos(a), -math.sin(a)])   # on screen, +y down
        for i in range(4):
            green = screen_px(masks[i][0], hull, masks[i][0][..., 1] > 0)
            body = screen_px(colours[i][0], hull, colours[i][0][..., 3] > 0)
            self.assertGreater(len(green), 20, f'facing {i}: no shadow')
            self.assertGreater(green.mean(axis=0) @ away, body.mean(axis=0) @ away + 5, f'facing {i}')
            self.assertGreater(green.mean(axis=0)[0], 0, f'facing {i}: the shadow west of the origin')

    def test_the_mask_alpha(self):
        for entry in self.data['parts']:
            check_mask_alpha(self.out, entry)

    def test_the_turret_shades_the_hull_s_deck(self):
        # The hull rendered with its turret as a caster: its deck darker under the turret and in its shadow than
        # the hull's alone, by more than 0.2 of full brightness (sRGB) over more than 2000 pixels of every facing's
        # three frames (some 4300 to 5000 measured).
        out, data = tank_alone()
        shaded, alone = cells(self.out, part(self.data, 'hull')), cells(out, part(data, 'hull'))
        for i in range(4):
            drop = [alone[i][c][..., :3].mean(axis=-1) - shaded[i][c][..., :3].mean(axis=-1) for c in range(3)]
            darker = sum(np.count_nonzero(d > 0.2 * 255) for d in drop)
            self.assertGreater(darker, 2000, f'facing {i}: {darker} pixels darker')

    def test_a_caster_changes_no_part_s_alpha_nor_its_ground_shadow(self):
        out, data = tank_alone()
        for name in ('hull', 'turret'):
            shaded, alone = part(self.data, name), part(data, name)
            self.assertEqual((shaded['cell'], shaded['anchor']), (alone['cell'], alone['anchor']), name)
            for mask in (False, True):
                a, b = cells(self.out, shaded, mask), cells(out, alone, mask)
                for i in range(4):
                    for c in range(3):
                        channel = 1 if mask else 3    # the mask's green, the sheet's alpha
                        np.testing.assert_array_equal(a[i][c][..., channel], b[i][c][..., channel],
                                                      err_msg=f'{name} facing {i} column {c} mask {mask}')


def check_mask_alpha(out, entry):
    """The mask's alpha: 255 where red, green or blue is set, else 0."""
    img, _ = sheet.read_png(os.path.join(out, entry['mask']))
    np.testing.assert_array_equal(img[..., 3], np.where((img[..., :3] > 0).any(axis=-1), 255, 0))


# tests/assets/test_figure/model.py: each box's world centre and size, and the channel its colour is in.
FIGURE = {
    'torso': ((0, 0, 0.25), (0.3, 0.4, 0.5), 0),
    'head': ((0, 0, 0.6), (0.2, 0.2, 0.2), 1),
    'gun': ((0.3, -0.25, 0.3), (0.5, 0.08, 0.08), 2),
}
MUZZLE = (0.55, -0.25, 0.32)


class Figure(unittest.TestCase):
    """test_figure (tests/assets/test_figure/model.py) at 4 facings: one part, an empty whose boxes and muzzle
    lie two levels down."""

    @classmethod
    def setUpClass(cls):
        cls.out, cls.data = render_asset(os.path.join(ASSETS, 'test_figure'), 'test_figure', '--facings', '4')
        cls.entry = part(cls.data, 'body')

    def test_each_box_shows_its_colour_where_it_projects(self):
        for i, row in enumerate(cells(self.out, self.entry)):
            for c, cell in enumerate(row):
                rgb = cell[..., :3].astype(int)
                for name, (centre, size, k) in FIGURE.items():
                    others = np.maximum(*(rgb[..., j] for j in range(3) if j != k))
                    pts = screen_px(cell, self.entry, (cell[..., 3] > 0) & (rgb[..., k] > 2 * others))
                    corners = [to_screen(turned(np.add(centre, np.multiply((sx, sy, sz), size) / 2), i * 90))
                               for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
                    lo, hi = np.min(corners, axis=0) - 1, np.max(corners, axis=0) + 1
                    where = f'{name}, facing {i} column {c}'
                    self.assertGreater(len(pts), 20, f'{where}: not drawn')
                    inside = ((pts >= lo) & (pts <= hi)).all(axis=1)
                    self.assertTrue(inside.all(), f'{where}: its colour at {pts[~inside][:5]}, outside {lo}..{hi}')

    def test_the_muzzle_two_levels_down(self):
        rows = self.entry['points']['muzzle']
        self.assertEqual((len(rows), sorted(self.entry['points'])), (4, ['muzzle']))
        for i, row in enumerate(rows):
            x, y, z = turned(MUZZLE, i * 90)
            for c, point in enumerate(row):
                np.testing.assert_allclose(point, (*to_screen((x, y, 0)), 64 * COT * z), atol=0.01,
                                           err_msg=f'facing {i} column {c}')

    def test_the_move_on_the_stride_clock(self):
        self.assertEqual([(a['name'], a['frames'], a['loop'], a['clock']) for a in self.entry['animations']],
                         [('idle', 1, True, 'time'), ('move', 2, True, 'stride')])

    def test_the_mask_alpha(self):
        check_mask_alpha(self.out, self.entry)


class Glow(unittest.TestCase):
    """test_glow (tests/assets/test_glow/model.py) at facing 0: a TeamColorGlow strip over a TeamColor box's lit
    top (above the anchor on screen) and down its south face (below it)."""

    @classmethod
    def setUpClass(cls):
        cls.out, cls.data = render_asset(os.path.join(ASSETS, 'test_glow'), 'test_glow', '--facings', '1')
        cls.entry = part(cls.data, 'body')

    def test_the_glow_white_and_unshaded(self):
        colour, mask = cells(self.out, self.entry)[0][0], cells(self.out, self.entry, mask=True)[0][0]
        full = mask[..., 2] == 255
        y = screen_px(mask, self.entry, full)[:, 1]
        self.assertGreater((y < 0).sum(), 50, 'no full glow share on the top')
        self.assertGreater((y > 0).sum(), 50, 'no full glow share on the south face')
        np.testing.assert_array_equal(colour[full], 255)
        np.testing.assert_array_equal(mask[full, 0], 0)

    def test_the_mask_alpha(self):
        mask = cells(self.out, self.entry, mask=True)[0][0]
        self.assertEqual([bool((mask[..., k] > 0).any()) for k in range(3)], [True] * 3)   # team, shadow, glow
        check_mask_alpha(self.out, self.entry)


class Blend(unittest.TestCase):
    """test_tank saved to a `.blend` and rendered from there gives the same sheets."""

    def test_the_blend_path(self):
        out, data = tank()
        src = os.path.join(OUT, 'test_tank_blend_src')
        shutil.rmtree(src, ignore_errors=True)
        os.makedirs(src)
        shutil.copy(os.path.join(TANK, 'asset.toml'), src)
        scene_mod.reset()
        scene_mod.load_model(os.path.join(TANK, 'model.py'), TANK, render.ART)
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(src, 'model.blend'), copy=True)
        out2, data2 = render_asset(src, 'test_tank_blend', '--facings', '4')
        self.assertEqual(data2['parts'], data['parts'])
        for entry in data['parts']:
            for key in ('sheet', 'mask'):
                a, _ = sheet.read_png(os.path.join(out, entry[key]))
                b, _ = sheet.read_png(os.path.join(out2, entry[key]))
                np.testing.assert_array_equal(a, b, err_msg=entry[key])


class Hut(unittest.TestCase):
    """test_hut: symmetry AAAB, its door on the B side (west in the default orientation)."""

    @classmethod
    def setUpClass(cls):
        cls.out, cls.data = render_asset(os.path.join(ASSETS, 'test_hut'), 'test_hut')
        cls.entry = part(cls.data, 'body')

    def test_four_rows(self):
        self.assertEqual((self.entry['rows'], self.entry['columns']), (4, 1))
        self.assertEqual(self.data['symmetry'], 'AAAB')
        self.assertNotIn('facings', self.entry)

    def test_the_orientations_map_by_the_b_side(self):
        # Where each sim orientation (`Orientation::ALL`: identity, 90°, 180°, 270° clockwise, then the mirror
        # east-west and its rotations) puts the west side; rows in order of first appearance.
        b_side = ['west', 'north', 'east', 'south', 'east', 'north', 'west', 'south']
        rows = list(dict.fromkeys(b_side))
        self.assertEqual(self.entry['orientations'], [rows.index(s) for s in b_side])

    def test_each_row_shows_the_door_on_its_side(self):
        # The door (a dark box on the B wall) shows full on the south wall, as a sliver of its top on the east
        # or west, and not at all behind the north wall.
        for row, side in enumerate(['west', 'north', 'east', 'south']):
            cell = cells(self.out, self.entry)[row][0]
            team = cells(self.out, self.entry, mask=True)[row][0][..., 0]
            luma = cell[..., :3].astype(float).mean(axis=-1)
            # The door's south face is about 56 in sRGB at the test stage, the walls' darkest face above 100. The
            # band's rim in the wall's shadow is as dark, so the TeamColor pixels are left out.
            dark = screen_px(cell, self.entry, (cell[..., 3] > 0) & (luma < 80) & (team == 0))
            msg = f'row {row} ({side}): {len(dark)} dark px, centroid {dark.mean(axis=0) if len(dark) else None}'
            if side == 'south':
                self.assertGreater(len(dark), 60, msg)
                cx, cy = dark.mean(axis=0)
                self.assertLess(abs(cx), 3, msg)
                self.assertGreater(cy, 10, msg)
            elif side == 'north':
                self.assertLess(len(dark), 5, msg)
            elif len(dark):
                cx = dark.mean(axis=0)[0]
                self.assertTrue(cx < -20 if side == 'west' else cx > 20, msg)


class Refusals(unittest.TestCase):
    """Each refusal through `run()`, and one through Blender's exit code."""

    GOOD = 'contract = 1\nclass = "vehicle"\nparts = ["hull", "turret"]\n[animations.idle]\nframes = [1, 1]\n'

    def asset(self, toml, model=None):
        d = os.path.join(OUT, 'refusal')
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d)
        with open(os.path.join(d, 'asset.toml'), 'w') as f:
            f.write(toml)
        if model is None:
            shutil.copy(os.path.join(TANK, 'model.py'), d)
        else:
            with open(os.path.join(d, 'model.py'), 'w') as f:
                f.write(model)
        return d

    def refused(self, d, words, *extra):
        with self.assertRaises(ToolError) as e:
            render_asset(d, 'refusal_out', *extra)
        self.assertIn(words, str(e.exception))

    def test_no_asset(self):
        self.refused(self.asset(self.GOOD, model='import bpy\n'), 'no object named Asset')

    def test_a_missing_part(self):
        self.refused(self.asset(self.GOOD.replace('"turret"', '"wing"')), "part 'wing'")

    def test_an_unknown_class(self):
        self.refused(self.asset(self.GOOD.replace('vehicle', 'boat')), 'class')

    def test_a_building_without_a_symmetry(self):
        self.refused(self.asset(self.GOOD.replace('vehicle', 'building')), 'symmetry')

    def test_no_idle(self):
        self.refused(self.asset(self.GOOD.replace('animations.idle', 'animations.move')), 'idle')

    def test_contract_version_2(self):
        self.refused(self.asset(self.GOOD.replace('contract = 1', 'contract = 2')), 'contract')

    def test_a_missing_stage(self):
        d = self.asset(self.GOOD)
        with self.assertRaises(ToolError) as e:
            render.run([d, os.path.join(OUT, 'refusal_out'), '--stage', os.path.join(d, 'missing.toml')])
        self.assertIn('missing.toml', str(e.exception))

    def test_blender_exits_non_zero(self):
        d = self.asset(self.GOOD.replace('contract = 1', 'contract = 2'))
        p = subprocess.run([bpy.app.binary_path, '-b', '--factory-startup', '--python',
                            os.path.join(os.path.dirname(HERE), 'render.py'), '--',
                            d, os.path.join(OUT, 'refusal_out'), '--stage', STAGE],
                           capture_output=True, text=True, timeout=300)
        self.assertNotEqual(p.returncode, 0, p.stdout[-500:])
        self.assertIn('render.py: error:', p.stderr)
