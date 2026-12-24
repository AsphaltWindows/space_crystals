"""A full-turn turret's hull caster (tests/assets/test_tank_caster), run inside Blender by `run.py`."""
import math
import os
import unittest
from unittest import mock

import numpy as np

import render
from test_render import ASSETS, SUN_AZIMUTH, cells, part, render_asset, to_screen


CASTER = os.path.join(ASSETS, 'test_tank_caster')
_caster = {}


def caster_tank(mode):
    """test_tank_caster at one facing: with its `turret_caster` ('caster'), without ('plain'), or without it and with
    no casters at all ('alone')."""
    if mode not in _caster:
        with mock.patch.dict(os.environ, {'TURRET_CASTER': '1'} if mode == 'caster' else {}, clear=False):
            if mode == 'alone':
                with mock.patch.object(render.config, 'casters', lambda part, parts: []):
                    _caster[mode] = render_asset(CASTER, 'test_tank_caster_' + mode, '--facings', '1')
            else:
                _caster[mode] = render_asset(CASTER, 'test_tank_caster_' + mode, '--facings', '1')
    return _caster[mode]


def deck_mean(out, data, points):
    """The mean brightness (sRGB, 0 to 255) of the hull's first cell at the deck's world `points` (z = 0.5)."""
    entry = part(data, 'hull')
    cell = cells(out, entry)[0][0]
    ax, ay = entry['anchor']
    vals = []
    for p in points:
        sx, sy = to_screen((p[0], p[1], 0.5))
        vals.append(cell[int(math.floor(ay + sy)), int(math.floor(ax + sx)), :3].mean())
    return float(np.mean(vals))


class TurretCaster(unittest.TestCase):
    """test_tank_caster (tests/assets/test_tank_caster/model.py): a barrel a metre long ahead of the turret, and a
    `turret_caster` cylinder (radius 0.2) at the pivot, or not."""

    # The deck under the barrel's line, ahead of the turret's foot, where the barrel's shadow falls.
    AHEAD = [(x, y) for x in np.linspace(0.48, 0.56, 5) for y in np.linspace(0.02, 0.05, 4)]
    # The ring round the turret's foot, on the side away from the sun (azimuth 215): inside the cylinder's shadow.
    RING = [(0.1 + r * math.cos(math.radians(a)), r * math.sin(math.radians(a)))
            for r in (0.22, 0.25, 0.28) for a in (SUN_AZIMUTH - 180 + d for d in (-10, 0, 10))]

    def test_the_caster_shades_the_ring_and_not_the_barrel_streak(self):
        alone, plain, caster = (deck_mean(*caster_tank(m), pts) for m, pts in
                                (('alone', self.AHEAD), ('plain', self.AHEAD), ('caster', self.AHEAD)))
        self.assertGreater(alone - plain, 15, 'without a turret_caster the barrel shades the deck ahead')
        self.assertLess(abs(alone - caster), 3, 'the barrel streak is gone')
        ring_alone = deck_mean(*caster_tank('alone'), self.RING)
        ring_caster = deck_mean(*caster_tank('caster'), self.RING)
        self.assertGreater(ring_alone - ring_caster, 15, 'the ring round the foot is shaded')

    def test_the_caster_changes_nothing_of_the_turret(self):
        (out_a, data_a), (out_b, data_b) = caster_tank('caster'), caster_tank('plain')
        a, b = part(data_a, 'turret'), part(data_b, 'turret')
        for mask in (False, True):
            np.testing.assert_array_equal(cells(out_a, a, mask), cells(out_b, b, mask), err_msg=f'mask {mask}')

    def test_the_caster_adds_nothing_to_a_canvas_nor_a_point(self):
        (_, data_a), (_, data_b) = caster_tank('caster'), caster_tank('plain')
        self.assertEqual(data_a, data_b)

