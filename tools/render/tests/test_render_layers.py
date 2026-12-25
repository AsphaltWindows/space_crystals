"""A part reaching past the body when animated (tests/assets/test_transport's lowered ramp): its canvas holds it at
every facing. A part's drawing layer (`[layers.<part>]`): written to `sprite.json` per animation (test_rig's raised
barrel in `idle`, test_transport's ramp on the ground), refused when unknown, and a model without one rendered byte
for byte as by a tool without layers. Run inside Blender by `run.py`
(`artifacts/director/art/contract.md > asset.toml`, `> The sprites`)."""
import hashlib
import math
import os
import shutil
import unittest
from unittest import mock

import numpy as np

import render
from render_tool.config import ToolError
from render_tool import scene
from test_render import ASSETS, COT, OUT, cells, part, render_asset, tank, to_screen, turned

TRANSPORT = os.path.join(ASSETS, 'test_transport')
RIG = os.path.join(ASSETS, 'test_rig')
FACINGS = 4    # facing 0 (east) and 3 (north), where the shadows give the canvas no room behind the ramp
# test_transport's model.py: the hinge (world x, z), the ramp's length, a leaf's width and thickness, the leaves'
# centres across the body, and the lowered ramp's turn about +Y from upright.
HINGE = (-1.0, 0.1)
RAMP, LEAF, THICK = 0.47, 0.3, 0.03
LEAVES = (-0.3, 0.0, 0.3)
LOWERED = -math.pi + math.acos(0.1 / 0.47)


def lowered_far_corners():
    """The world corners of the lowered ramp's far edge, every leaf's, on the ground (the inner face's sink below it,
    where the ground hides them)."""
    c, s = math.cos(LOWERED), math.sin(LOWERED)
    out = []
    for y in LEAVES:
        for x in (-THICK, 0.0):
            for dy in (-LEAF / 2, LEAF / 2):
                z = RAMP
                out.append((HINGE[0] + x * c + z * s, y + dy, HINGE[1] - x * s + z * c))
    return [p for p in out if p[2] > -1e-9]


class Canvas(unittest.TestCase):
    """The ramp, lowered over `idle` by an object's turn, an armature and a shape key, whole at every facing, though
    the model hides each leaf's lowering from the viewport."""

    @classmethod
    def setUpClass(cls):
        cls.boxes = {}
        even_box = render.reduce.even_box

        def spy(box, width, height):
            cls.boxes[len(cls.boxes)] = (box, width, height)
            return even_box(box, width, height)

        with mock.patch.object(render.reduce, 'even_box', spy):
            cls.out, cls.data = render_asset(TRANSPORT, 'test_transport', '--facings', str(FACINGS))
        cls.ramp = part(cls.data, 'ramp')

    def test_no_pixel_on_the_canvas_edge(self):
        self.assertEqual(len(self.boxes), 2)
        for (x0, y0, x1, y1), width, height in self.boxes.values():
            self.assertTrue(x0 > 0 and y0 > 0 and x1 < width and y1 < height, (x0, y0, x1, y1, width, height))

    def test_every_cell_holds_the_whole_lowered_ramp(self):
        idle = next(a for a in self.ramp['animations'] if a['name'] == 'idle')
        column = idle['column'] + idle['frames'] - 1
        ax, ay = self.ramp['anchor']
        w, h = self.ramp['cell']
        far = lowered_far_corners()
        for row, facing in enumerate(cells(self.out, self.ramp)):
            cell = facing[column]
            ys, xs = np.nonzero(cell[..., 3])
            heading = row * 360 / FACINGS
            for p in far:
                sx, sy = to_screen(turned(p, heading)) + (ax, ay)
                self.assertTrue(0 <= sx <= w and 0 <= sy <= h, f'facing {row}: {p} at {(sx, sy)} outside {(w, h)}')
                d = np.hypot(xs + 0.5 - sx, ys + 0.5 - sy).min()
                self.assertLess(d, 1.5, f'facing {row}: no ramp pixel near the far corner {p}')

    def test_the_ramp_stands_closed_in_move(self):
        # Closed, at facing 0 (east) nothing of it lies more than its thickness behind the rear face.
        move = next(a for a in self.ramp['animations'] if a['name'] == 'move')
        ax, _ = self.ramp['anchor']
        _, xs = np.nonzero(cells(self.out, self.ramp)[0][move['column']][..., 3])
        self.assertGreater((xs + 0.5 - ax).min(), 64 * (HINGE[0] - THICK) - 2)


    def test_the_viewport_alone_underestimates_the_canvas(self):
        # Predicted from what the viewport shows, the lowered leaves reach past the canvas, and the tool refuses.
        with mock.patch.object(scene, 'show_as_rendered', lambda asset: None):
            with self.assertRaises(ToolError) as e:
                render_asset(TRANSPORT, 'test_transport_viewport', '--facings', '1')
        self.assertIn("part 'ramp' reaches the edge of its canvas", str(e.exception))


    def test_the_ramp_is_on_the_ground_in_every_animation(self):
        self.assertEqual({a['name']: a.get('layer') for a in self.ramp['animations']},
                         {'idle': 'ground', 'move': 'ground'})
        self.assertFalse(any('layer' in a for a in part(self.data, 'body')['animations']))


class Raised(unittest.TestCase):
    """test_rig: its turret raised in `idle` alone."""

    @classmethod
    def setUpClass(cls):
        cls.out, cls.data = render_asset(RIG, 'test_rig', '--facings', '4')

    def test_the_layer_in_the_animations_named(self):
        layers = {p['name']: {a['name']: a.get('layer') for a in p['animations']} for p in self.data['parts']}
        self.assertEqual(layers, {'hull': {'idle': None, 'move': None}, 'turret': {'idle': 'raised', 'move': None}})

    def test_the_barrel_is_raised_in_idle_and_level_in_move(self):
        # The muzzle's height as screen lift: the raised one's 0.65 + 3 sin 33° gu, the level one's 0.65 gu.
        lift = 64 * COT
        muzzle = part(self.data, 'turret')['points']['muzzle'][0]
        self.assertAlmostEqual(muzzle[0][2], (0.65 + 3.0 * math.sin(math.radians(33))) * lift, delta=1.0)
        self.assertAlmostEqual(muzzle[1][2], 0.65 * lift, delta=1.0)

    def test_an_unknown_layer_or_animation_is_refused(self):
        with open(os.path.join(RIG, 'asset.toml')) as f:
            good = f.read()
        for bad, words in ((good.replace('"raised"', '"over"'), "unknown layer 'over'"),
                           (good.replace('["idle"]', '["deployed"]'), "unknown animation 'deployed'")):
            d = os.path.join(OUT, 'layers_refusal')
            shutil.rmtree(d, ignore_errors=True)
            os.makedirs(d)
            with open(os.path.join(d, 'asset.toml'), 'w') as f:
                f.write(bad)
            shutil.copy(os.path.join(RIG, 'model.py'), d)
            with self.assertRaises(ToolError) as e:
                render_asset(d, 'layers_refusal_out')
            self.assertIn(words, str(e.exception))


# test_hut's and test_tank's files as the tool renders them without the layers, with the same arguments, Blender,
# stage and settings: SHA-256 of each file.
UNCHANGED = {
    'test_hut': {
        'body.png': '0bd34b1c02b0106a1fed614bc7ab5343f3049adf49606b860ad013bcf9b4b52a',
        'body.mask.png': '213b6cc44d36a29e9c4546282a5046d27f05867854859151aa4dd0510ccccd9b',
        'sprite.json': 'a7e7323aa1ecf1b51f6723694b7681f83cdba9b77b8cc87d93c72cf3b738a71f',
    },
    'test_tank': {
        'hull.png': '2a7937aa475220c2ff94b389791fd7dc8be0e8c69dfa840f3b61ed73f0553435',
        'hull.mask.png': '76ad9ab2792ac7fd098b77e03e2d7643e4ae935ed1cd2fa46380872bfe22e923',
        'turret.png': '228670f2ecf13d0155fa7bd1a04d752af2229effbef35a7d97f8f12e10dcde45',
        'turret.mask.png': 'd25d7f847f6f47f3fbde9c4c137d488b0cbabf2e7cba1a217326fb6116f1a057',
        'sprite.json': 'fe6fe3934b8c77bcd8fe196253fa86e5d5588f6b9675a283637678cf21a01f03',
    },
}


class Unchanged(unittest.TestCase):
    """A model without a layer declaration: the same files, byte for byte, as the tool without the feature writes."""

    def check(self, name, out):
        for f, digest in UNCHANGED[name].items():
            with open(os.path.join(out, f), 'rb') as fh:
                self.assertEqual(hashlib.sha256(fh.read()).hexdigest(), digest, f'{name} {f}')
        self.assertEqual(sorted(UNCHANGED[name]), sorted(os.listdir(out)))

    def test_hut(self):
        out, _ = render_asset(os.path.join(ASSETS, 'test_hut'), 'test_hut_layers')
        self.check('test_hut', out)

    def test_tank(self):
        self.check('test_tank', tank()[0])


if __name__ == '__main__':
    unittest.main()
