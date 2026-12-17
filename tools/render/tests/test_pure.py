"""The render tool's pure parts: the reduction, the facings, the orientation classes, the files, the configs."""
import os
import shutil
import tempfile
import unittest

import numpy as np

from render_tool import config, layout, reduce, sheet
from render_tool.config import ToolError

HERE = os.path.dirname(os.path.abspath(__file__))
STAGE = os.path.join(HERE, 'stage.toml')
OUT = os.path.join(HERE, '.out')


def block(covered, value=1.0):
    """A 4×4 block with its first `covered` sub-pixels covered."""
    a = np.zeros(16)
    a[:covered] = value
    return a.reshape(4, 4)


def cell(alpha, rgb=None, team=None, glow=None, shadow=None, coverage=reduce.OPAQUE):
    rgb = np.zeros(alpha.shape + (3,)) if rgb is None else rgb
    team = np.zeros(alpha.shape) if team is None else team
    glow = np.zeros(alpha.shape) if glow is None else glow
    shadow = np.zeros(alpha.shape) if shadow is None else shadow
    return reduce.reduce_cell(rgb * alpha[..., None], alpha, team, glow, shadow, coverage=coverage)


class Reduction(unittest.TestCase):
    def test_half_covered_is_opaque_seven_sixteenths_transparent(self):
        colour, _ = cell(block(8))
        self.assertEqual(colour[0, 0, 3], 255)
        colour, _ = cell(block(7))
        self.assertEqual(colour[0, 0, 3], 0)
        self.assertEqual(colour.shape, (1, 1, 4))

    def test_the_stages_coverage(self):
        bar = np.zeros((4, 4))
        bar[:, 1] = 1.0   # a bar one sub-pixel wide: 4 of the block's 16
        colour, _ = cell(bar, np.ones((4, 4, 3)), coverage=0.25)
        self.assertEqual(tuple(colour[0, 0]), (255, 255, 255, 255))
        colour, _ = cell(bar, np.ones((4, 4, 3)))
        self.assertEqual(colour[0, 0, 3], 0)

    def test_glow_share_in_blue(self):
        _, mask = cell(block(12), glow=block(6))   # 6 of the 12 covered sub-pixels are TeamColorGlow
        self.assertEqual(tuple(mask[0, 0]), (0, 0, 128, 255))
        _, mask = cell(block(7), glow=block(7))   # transparent: no share
        self.assertEqual(tuple(mask[0, 0]), (0, 0, 0, 0))

    def test_colour_averages_the_covered_sub_pixels_in_linear_light(self):
        alpha = np.ones((4, 4))
        rgb = np.zeros((4, 4, 3))
        rgb[:2] = 1.0   # sRGB 255 on half the block, sRGB 0 on the other half
        colour, _ = cell(alpha, rgb)
        self.assertNotEqual(colour[0, 0, 0], 128)
        self.assertEqual(colour[0, 0, 0], 188)   # linear 0.5
        # Uncovered sub-pixels don't darken it: 12 covered white ones stay white.
        colour, _ = cell(block(12), np.ones((4, 4, 3)))
        self.assertEqual(tuple(colour[0, 0]), (255, 255, 255, 255))

    def test_team_share_among_the_covered_sub_pixels(self):
        alpha = block(12)
        team = block(6)   # 6 of the 12 covered sub-pixels are TeamColor
        _, mask = cell(alpha, team=team)
        self.assertEqual((mask[0, 0, 0], mask[0, 0, 3]), (128, 255))
        _, mask = cell(block(7), team=block(7))   # transparent: no share
        self.assertEqual((mask[0, 0, 0], mask[0, 0, 3]), (0, 0))
        _, mask = cell(block(12))   # opaque, no share, no shadow: nothing set, alpha 0
        self.assertEqual(tuple(mask[0, 0]), (0, 0, 0, 0))

    def test_shadow_threshold_and_exclusion_under_the_object(self):
        alpha = np.zeros((4, 8))
        _, mask = cell(alpha, shadow=np.concatenate([block(6), block(5)], axis=1))
        self.assertEqual((mask[0, 0, 1], mask[0, 1, 1]), (255, 0))   # 6/16 >= 1/3 > 5/16
        self.assertEqual((mask[0, 0, 3], mask[0, 1, 3]), (255, 0))
        _, mask = cell(block(8), shadow=np.ones((4, 4)))
        self.assertEqual(mask[0, 0, 1], 0)   # under the object: no shadow
        _, mask = cell(block(7), shadow=np.ones((4, 4)))
        self.assertEqual(mask[0, 0, 1], 255)   # the object doesn't cover it

    def test_even_box(self):
        self.assertEqual(reduce.even_box((1, 2, 4, 5), 10, 10), (1, 2, 5, 6))
        self.assertEqual(reduce.even_box((7, 7, 10, 10), 10, 10), (6, 6, 10, 10))
        self.assertEqual(reduce.even_box(None, 10, 8), (4, 3, 6, 5))


class Facings(unittest.TestCase):
    def test_facing_i_of_n_is_heading_i_times_360_over_n(self):
        for n in (16, 32):
            for i in range(n):
                self.assertAlmostEqual(layout.heading_deg(i, n), i * 360 / n)

    def test_facing_8_of_32_turns_the_front_to_south(self):
        m = np.array(layout.facing_matrix(8, 32))
        np.testing.assert_allclose(m @ [1, 0, 0], [0, -1, 0], atol=1e-12)

    def test_counts(self):
        self.assertEqual(layout.FACINGS, {'infantry': 16, 'vehicle': 32, 'aircraft': 32})
        asset = {'class': 'infantry', 'symmetry': None}
        self.assertEqual(config.part_rows(asset, 'body'), ('facings', 16))
        self.assertEqual(config.part_rows(asset, 'turret'), ('facings', 32))
        self.assertEqual(config.part_rows(asset, 'body', 4), ('facings', 4))


class OrientationClasses(unittest.TestCase):
    COUNTS = {'AAAA': 1, 'ABAB': 2, 'AABB': 4, 'AAAB': 4, 'ABAC': 4, 'AABC': 8, 'ABCD': 8}

    def test_the_designs_count_of_renders(self):
        for sym, n in self.COUNTS.items():
            row_of, reps = layout.orientation_rows(sym)
            self.assertEqual(len(reps), n, sym)
            self.assertEqual(sorted(set(row_of)), list(range(n)), sym)

    def test_each_orientation_maps_to_a_row_with_the_same_letters_on_the_same_sides(self):
        for sym in self.COUNTS:
            row_of, reps = layout.orientation_rows(sym)
            for o, row in zip(layout.ORIENTATIONS, row_of):
                self.assertEqual(layout.placed_letters(sym, o), layout.placed_letters(sym, reps[row]), (sym, o))

    def test_the_sims_orientations(self):
        # ROTATE_90 turns east to south; MIRROR_X east to west (crates/sim/src/symmetry.rs).
        self.assertEqual(layout.apply_orientation(layout.ORIENTATIONS[1], (1, 0)), (0, 1))
        self.assertEqual(layout.apply_orientation(layout.ORIENTATIONS[4], (1, 0)), (-1, 0))
        # The left side (B of AAAB) goes on top after a quarter turn clockwise.
        self.assertEqual(layout.placed_letters('AAAB', layout.ORIENTATIONS[1]), 'BAAA')

    def test_blender_matrices(self):
        # Sim south is Blender −Y: ROTATE_90 turns Blender +X to −Y; a mirror has a negative determinant.
        m = np.array(layout.orientation_matrix(layout.ORIENTATIONS[1]))
        np.testing.assert_allclose(m @ [1, 0, 0], [0, -1, 0])
        for i, o in enumerate(layout.ORIENTATIONS):
            self.assertEqual(np.linalg.det(np.array(layout.orientation_matrix(o))) < 0, i >= 4)


class Projection(unittest.TestCase):
    def test_the_stage_mapping(self):
        phi = 53.130102
        np.testing.assert_allclose(layout.project((1, 0, 0), phi), [64, 0, 0], atol=1e-4)
        np.testing.assert_allclose(layout.project((0, 1, 0), phi), [0, -64, 0], atol=1e-4)
        np.testing.assert_allclose(layout.project((0, 0, 1), phi), [0, 0, 48], atol=1e-4)


class Files(unittest.TestCase):
    def setUp(self):
        os.makedirs(OUT, exist_ok=True)
        self.dir = tempfile.mkdtemp(dir=OUT)

    def tearDown(self):
        shutil.rmtree(self.dir)

    def test_png_round_trip(self):
        rgba = np.random.default_rng(1).integers(0, 256, (5, 7, 4), dtype=np.uint8)
        path = os.path.join(self.dir, 'a.png')
        sheet.write_png(path, rgba, srgb=True)
        back, kinds = sheet.read_png(path)
        np.testing.assert_array_equal(back, rgba)
        self.assertIn('sRGB', kinds)
        sheet.write_png(path, rgba, srgb=False)
        self.assertNotIn('sRGB', sheet.read_png(path)[1])

    def test_pack(self):
        cells = [[np.full((2, 4, 4), 10 * r + c, np.uint8) for c in range(3)] for r in range(2)]
        s = sheet.pack(cells)
        self.assertEqual(s.shape, (4, 12, 4))
        self.assertEqual(s[3, 9, 0], 12)

    def write(self, name, text):
        with open(os.path.join(self.dir, name), 'w') as f:
            f.write(text)

    def test_asset_refusals(self):
        self.write('model.py', '')
        good = 'contract = 1\nclass = "vehicle"\nparts = ["hull"]\n[animations.idle]\nframes = [1, 1]\n'
        self.write('asset.toml', good)
        self.assertEqual(config.load_asset(self.dir)['class'], 'vehicle')
        bad = {
            'contract': good.replace('contract = 1', 'contract = 2'),
            'class': good.replace('vehicle', 'boat'),
            'symmetry': good.replace('vehicle', 'building'),
            'idle': good.replace('animations.idle', 'animations.move'),
        }
        for what, text in bad.items():
            self.write('asset.toml', text)
            with self.assertRaises(ToolError, msg=what) as e:
                config.load_asset(self.dir)
            self.assertIn(what, str(e.exception))
        # Before the first table: after `[animations.idle]` the key would belong to that table.
        self.write('asset.toml', good.replace('"vehicle"', '"building"\nsymmetry = "AAAB"'))
        self.assertEqual(config.load_asset(self.dir)['symmetry'], 'AAAB')
        # The stride clock: an infantry's `move` only, always looping; every other animation on the time clock.
        infantry = good.replace('vehicle', 'infantry').replace('hull', 'body')
        stride = '[animations.move]\nframes = [2, 3]\nclock = "stride"\n'
        self.write('asset.toml', infantry + stride)
        clocks = {a['name']: a['clock'] for a in config.load_asset(self.dir)['animations']}
        self.assertEqual(clocks, {'idle': 'time', 'move': 'stride'})
        idle_on = 'frames = [1, 1]\nclock = '
        for what, text, why in (
                ('an unknown clock', good.replace('frames = [1, 1]', idle_on + '"tick"'), 'must be "time" or "stride"'),
                ('a vehicle', good + stride, 'for an infantry `move`'),
                ('an idle', infantry.replace('frames = [1, 1]', idle_on + '"stride"'), 'for an infantry `move`'),
                ('loop = false', infantry + stride + 'loop = false\n', 'always loops')):
            self.write('asset.toml', text)
            with self.assertRaises(ToolError, msg=what) as e:
                config.load_asset(self.dir)
            self.assertIn(why, str(e.exception))

    def test_stage(self):
        s = config.load_stage(STAGE)
        self.assertEqual((s['phi_deg'], s['samples'], s['sun']['azimuth_deg']), (53.130102, 48, 215))
        self.assertEqual(s['reduce']['coverage'], 0.5)   # not given
        with self.assertRaises(ToolError):
            config.load_stage(os.path.join(self.dir, 'missing.toml'))
        with open(STAGE) as f:
            text = f.read()
        path = os.path.join(self.dir, 'stage.toml')
        for coverage, refused in ((0.25, False), (1, False), (0, True), (1.5, True)):
            self.write('stage.toml', f'{text}\n[reduce]\ncoverage = {coverage}\n')
            if refused:
                with self.assertRaises(ToolError, msg=coverage) as e:
                    config.load_stage(path)
                self.assertIn('coverage', str(e.exception))
            else:
                self.assertEqual(config.load_stage(path)['reduce']['coverage'], coverage)


class Version(unittest.TestCase):
    def test_only_blender_5_3_1(self):
        import render
        render.check_blender((5, 3, 1))
        for v in ((5, 3, 0), (5, 4, 1), (4, 3, 1)):
            with self.assertRaises(ToolError, msg=v) as e:
                render.check_blender(v)
            self.assertIn('5.3.1', str(e.exception))
