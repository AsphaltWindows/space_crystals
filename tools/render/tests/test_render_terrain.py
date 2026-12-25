"""The `Terrain` material (tests/assets/test_mound) and its ground layer, and a model without it rendered as the tool
renders it without the feature; run inside Blender by `run.py`
(`artifacts/director/art/contract.md > The model's names`, `> The sprites`)."""
import hashlib
import os
import unittest

import numpy as np

import render
from render_tool import sheet
from test_render import ASSETS, COT, cells, part, render_asset

MOUND = os.path.join(ASSETS, 'test_mound')
# test_mound's model.py: the box's half side and height, the mound's half sides at its foot and top and its height.
BOX_HALF, BOX_HEIGHT = 0.35, 1.0
FOOT_HALF, TOP_HALF, MOUND_HEIGHT = 0.95, 0.5, 0.35
LIFT_PER_GU = 64 * COT
# A pixel this far from an edge between surfaces, native px, takes no share of the surface beyond it.
INSET = 2.0
# test_hut's sheets rendered as `Plain` renders them by the tool without the `Terrain` feature (the same Blender,
# stage and settings): SHA-256 of each file.
HUT_SHA256 = {
    'body.png': '0bd34b1c02b0106a1fed614bc7ab5343f3049adf49606b860ad013bcf9b4b52a',
    'body.mask.png': '213b6cc44d36a29e9c4546282a5046d27f05867854859151aa4dd0510ccccd9b',
}


class Mound(unittest.TestCase):
    """test_mound: its share 1 on the mound and 0 on the box, its lift that of the mound's slope."""

    @classmethod
    def setUpClass(cls):
        cls.out, cls.data = render_asset(MOUND, 'test_mound')
        cls.entry = part(cls.data, 'body')
        cls.colour = cells(cls.out, cls.entry)[0][0]
        ground, kinds = sheet.read_png(os.path.join(cls.out, cls.entry['ground']))
        cls.kinds = kinds
        w, h = cls.entry['cell']
        cls.ground = ground[:h, :w]
        ys, xs = np.mgrid[0:h, 0:w]
        ax, ay = cls.entry['anchor']
        cls.sx, cls.sy = xs + 0.5 - ax, ys + 0.5 - ay

    def test_the_files(self):
        self.assertEqual(self.entry['ground'], 'body.ground.png')
        self.assertEqual(self.data['terrain_grey'], render.TERRAIN_GREY)
        self.assertNotIn(b'sRGB', self.kinds)
        self.assertNotIn(b'gAMA', self.kinds)

    def test_the_ground_alpha_is_set_where_the_share_is(self):
        g = self.ground
        np.testing.assert_array_equal(g[..., 3] == 255, g[..., 0] > 0)
        np.testing.assert_array_equal(g[..., 3] == 0, g[..., 0] == 0)
        self.assertFalse((g[..., 0] > 0)[self.colour[..., 3] == 0].any(), 'a share on a transparent pixel')
        self.assertFalse((g[..., 1:3] > 0)[g[..., 0] == 0].any(), 'a lift without a share')
        self.assertFalse((g[..., 2] > 0).any(), 'blue set')

    def south_slope(self):
        """The pixels well inside the mound's south slope, which faces the camera: within the box's width (inside
        the slope at every height), clear of its foot and its top."""
        foot = 64 * FOOT_HALF
        top = 64 * TOP_HALF - LIFT_PER_GU * MOUND_HEIGHT
        return (abs(self.sx) < 64 * BOX_HALF - INSET) & (self.sy > top + INSET) & (self.sy < foot - INSET)

    def test_the_share_is_whole_on_the_mound(self):
        where = self.south_slope()
        self.assertGreater(where.sum(), 200)
        np.testing.assert_array_equal(self.ground[where, 0], 255)

    def test_the_share_is_none_on_the_box(self):
        # The box's south face above the mound's top, and its top.
        south = 64 * BOX_HALF
        where = ((abs(self.sx) < 64 * BOX_HALF - INSET) & (self.sy > south - LIFT_PER_GU * BOX_HEIGHT + INSET)
                 & (self.sy < south - LIFT_PER_GU * MOUND_HEIGHT - INSET))
        top = ((abs(self.sx) < 64 * BOX_HALF - INSET) & (self.sy > -south - LIFT_PER_GU * BOX_HEIGHT + INSET)
               & (self.sy < south - LIFT_PER_GU * BOX_HEIGHT - INSET))
        for name, w in (('south face', where), ('top', top)):
            self.assertGreater(w.sum(), 100, name)
            self.assertTrue((self.colour[w, 3] == 255).all(), name)
            np.testing.assert_array_equal(self.ground[w, 0], 0, err_msg=name)

    def test_the_lift_is_the_slope_s_projection(self):
        # A point of the south slope at height z: y = −(foot − z × run / rise), on screen 64 × foot − 64 × z × run /
        # rise − LIFT_PER_GU × z down from the anchor; its ground point is LIFT_PER_GU × z below it.
        run = FOOT_HALF - TOP_HALF
        where = self.south_slope()
        z = (64 * FOOT_HALF - self.sy[where]) / (64 * run / MOUND_HEIGHT + LIFT_PER_GU)
        lift = self.ground[where, 1].astype(float)
        self.assertLessEqual(np.abs(lift - LIFT_PER_GU * z).max(), 1.0)

    def test_the_lift_is_none_at_the_foot_and_grows_up_the_slope(self):
        where = self.south_slope() & (abs(self.sx) < 4)
        rows = sorted(set(self.sy[where].tolist()), reverse=True)    # from the foot up
        lifts = [self.ground[where & (self.sy == y), 1].mean() for y in rows]
        foot = self.ground[(abs(self.sx) < 4) & (self.ground[..., 0] > 0)]
        self.assertLessEqual(foot[:, 1].min(), 1, 'no lift near 0 at the foot')
        self.assertTrue(all(b >= a for a, b in zip(lifts, lifts[1:])), lifts)
        self.assertGreater(lifts[-1] - lifts[0], 0.5 * LIFT_PER_GU * MOUND_HEIGHT)

    def test_the_mound_is_grey(self):
        # Its brown base colour replaced by the neutral grey: the slope's channels as close as the light's own tint
        # leaves them, nothing like the brown's.
        rgb = self.colour[self.south_slope(), :3].astype(float)
        self.assertLess((rgb.max(axis=-1) - rgb.min(axis=-1)).mean(), 25)


class Plain(unittest.TestCase):
    """A model without `Terrain` (test_hut): the same sheets, byte for byte, as without the feature; no ground layer."""

    @classmethod
    def setUpClass(cls):
        cls.out, cls.data = render_asset(os.path.join(ASSETS, 'test_hut'), 'test_hut_plain')

    def test_no_ground_layer(self):
        self.assertNotIn('ground', part(self.data, 'body'))
        self.assertNotIn('terrain_grey', self.data)
        self.assertFalse(os.path.exists(os.path.join(self.out, 'body.ground.png')))

    def test_the_sheets_byte_for_byte(self):
        for name, digest in HUT_SHA256.items():
            with open(os.path.join(self.out, name), 'rb') as f:
                self.assertEqual(hashlib.sha256(f.read()).hexdigest(), digest, name)


if __name__ == '__main__':
    unittest.main()
