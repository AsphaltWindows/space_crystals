"""A limited-arc turret's hull holdout (tests/assets/test_tank_holdout), run inside Blender by `run.py`."""
import contextlib
import os
import unittest
from unittest import mock

import numpy as np

import render
from test_render import ASSETS, cells, part, render_asset


HOLDOUT = os.path.join(ASSETS, 'test_tank_holdout')
FACINGS = 4
_holdout = {}


def holdout_tank(mode):
    """test_tank_holdout at 4 facings: with its `turret_holdout` ('holdout'), without ('plain'), without it and with no
    casters at all ('alone'), or without it and with the frame in the turret ('whole')."""
    if mode not in _holdout:
        load = render.config.load_asset
        with contextlib.ExitStack() as stack:
            if mode != 'holdout':
                stack.enter_context(mock.patch.object(render.config, 'load_asset',
                                                      lambda d: {**load(d), 'turret_holdout': False}))
            if mode == 'alone':
                stack.enter_context(mock.patch.object(render.config, 'casters', lambda part, parts: []))
            if mode == 'whole':
                stack.enter_context(mock.patch.dict(os.environ, {'WHOLE_MODEL': '1'}))
            _holdout[mode] = render_asset(HOLDOUT, 'test_tank_holdout_' + mode, '--facings', str(FACINGS))
    return _holdout[mode]


def turret_cells(mode, mask=False, to='plain'):
    """The turret's cells of one column, a row per facing, cut to the canvas of `to`'s turret with the anchors on
    each other (the frame in the turret widens the whole model's canvas)."""
    out, data = holdout_tank(mode)
    entry, onto = part(data, 'turret'), part(holdout_tank(to)[1], 'turret')
    dx, dy = (a - b for a, b in zip(entry['anchor'], onto['anchor']))
    w, h = onto['cell']
    return [row[0][dy:dy + h, dx:dx + w].astype(int) for row in cells(out, entry, mask)]


class TurretHoldout(unittest.TestCase):
    """test_tank_holdout (tests/assets/test_tank_holdout/model.py): a low turret behind a raised team-coloured frame
    on the hull's deck, which hides the middle of the turret's front face at facing 0 and shades the face east of it."""

    def hidden(self, r):
        """Row `r`'s pixels where the whole model shows the frame and nothing else in front of the turret, and the
        pixels with any of the frame: the team share 255 and above 0 in the whole model's mask."""
        team = turret_cells('whole', mask=True)[r][..., 0]
        under = turret_cells('alone')[r][..., 3] > 0
        return (team == 255) & under, team > 0

    def test_the_hull_uncovers_the_turret_where_it_is_in_front(self):
        flagged, plain = turret_cells('holdout'), turret_cells('plain')
        hidden = 0
        for r in range(FACINGS):
            front, _ = self.hidden(r)
            hidden += front.sum()
            self.assertLessEqual(np.count_nonzero(front & (flagged[r][..., 3] > 0)), 2, f'facing {r}: uncovered')
            self.assertEqual(np.count_nonzero(front & (plain[r][..., 3] > 0)), front.sum(), f'facing {r}: covered')
        self.assertGreater(hidden, 50, 'the frame hides part of the turret')

    def test_the_rest_of_the_turret_as_without_the_flag(self):
        for mask in (False, True):
            flagged, plain = turret_cells('holdout', mask), turret_cells('plain', mask)
            for r in range(FACINGS):
                _, touched = self.hidden(r)
                diff = np.abs(flagged[r] - plain[r])[~touched]
                self.assertLessEqual(diff.max(), 1, f'facing {r}, mask {mask}')

    def test_the_hull_still_shades_the_turret_where_it_does_not_hide_it(self):
        plain, alone = turret_cells('plain'), turret_cells('alone')
        _, touched = self.hidden(0)
        lit = (plain[0][..., 3] > 0) & ~touched
        darker = (alone[0][..., :3].mean(axis=-1) - plain[0][..., :3].mean(axis=-1))[lit]
        self.assertGreater(np.count_nonzero(darker > 15), 20, 'the frame shades the front face east of it')

    def test_the_ground_shadow_the_hull_and_the_canvases_unchanged(self):
        flagged, plain = turret_cells('holdout', mask=True), turret_cells('plain', mask=True)
        for r in range(FACINGS):
            np.testing.assert_array_equal(flagged[r][..., 1], plain[r][..., 1], err_msg=f'facing {r}')
        (out_a, data_a), (out_b, data_b) = holdout_tank('holdout'), holdout_tank('plain')
        hull = part(data_a, 'hull')
        for key in ('sheet', 'mask'):
            with open(os.path.join(out_a, hull[key]), 'rb') as a, open(os.path.join(out_b, hull[key]), 'rb') as b:
                self.assertEqual(a.read(), b.read(), hull[key])
        self.assertEqual(data_a, data_b)
