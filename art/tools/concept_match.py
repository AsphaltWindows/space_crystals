"""Compares a rendered model with its concept at game size: brightness, player colour, side by side.

python3 art/tools/concept_match.py SPRITE_DIR CONCEPT_64PX.png OUT.png [--row R] [--column C] [--part NAME]

The model's cell (default: the facing the concepts show, south-east, sim heading 45°: row rows/8; the idle's column)
is drawn as the game draws it (sprite_preview.py) on the dirt ground in a 64 px window, its ground point where the
concept tiles stand their figures (the middle, 3/4 down). Both figures are measured the same way: `figure_mask`
keeps what differs from the ground, shadows left out. Printed: the brightness (HSV value, 0-255) of the figure's
pixels that are not player colour, at the 25th/50th/75th/90th percentiles, the mean colour of its brightest fifth
(the lit armour or cloth), and the share of the figure in player colour. Match the model's numbers to the concept's
within about 10 (the lesson of the Legionnaire, 2026-12-17: its first armour came out a fifth brighter than the
painting at game size, though it looked right up close). Writes OUT.png: the concept, the model in blue, the model
in red, each 4x.
"""
import argparse
import os
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sprite_preview import Sprites, image  # noqa: E402

TEAM_HUE, TEAM_HALF = 155, 18     # the concepts' player-colour blue on PIL's 0-255 hue scale (about 218°), measured


def figure_mask(im):
    """The figure: what differs from the ground (the median of the bottom rows), shadows left out."""
    a = np.asarray(im.convert('RGB')).astype(float)
    g = np.median(a[int(a.shape[0] * 0.86):].reshape(-1, 3), axis=0)
    chroma = a / (a.sum(axis=2, keepdims=True) + 1)
    shadow = (np.abs(chroma - g / (g.sum() + 1)).sum(axis=2) < 0.05) & (a.sum(axis=2) < g.sum())
    return (np.linalg.norm(a - g, axis=2) > 45) & ~shadow


def painted_team(im):
    """How much each pixel of a painting is player colour: the blue's hue, saturated and not too dark."""
    h, s, v = (np.asarray(c).astype(float) for c in im.convert('HSV').split())
    d = np.abs((h - TEAM_HUE + 128) % 256 - 128)
    return np.clip((TEAM_HALF - d) / 6, 0, 1) * np.clip((s - 60) / 50, 0, 1) * np.clip((v - 30) / 30, 0, 1)


def model_window(sp, row, column, player, part='body'):
    """The cell drawn on dirt in a 64 px window round its ground point, and its mask's red (player colour) there."""
    p = sp.part(part)
    w, h = p['cell']
    pad = 64 + max(w, h)
    a, (bx, by) = sp.draw(row, column, player, 'dirt', part, pad=pad)
    box = (bx - 32, by - 48, bx + 32, by + 16)
    im = image(a).crop(box)
    c, m = sp.cell(row, column, part)
    red = np.zeros((h + 2 * pad, w + 2 * pad))
    red[pad:-pad, pad:-pad] = m[..., 0] * (c[..., 3] > 0.5)
    return im, red[box[1]:box[3], box[0]:box[2]]


def stats(im, team):
    fig = figure_mask(im)
    plain = fig & (team < 0.5)
    a = np.asarray(im.convert('RGB')).astype(float)[plain]
    v = a.max(axis=1)
    return {'pct': np.percentile(v, [25, 50, 75, 90]).round().astype(int).tolist(),
            'lit': a[v >= np.percentile(v, 80)].mean(axis=0).round().astype(int).tolist(),
            'team': float(team[fig].sum() / max(fig.sum(), 1)), 'px': int(fig.sum())}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('sprites')
    ap.add_argument('concept')
    ap.add_argument('out')
    ap.add_argument('--row', type=int)
    ap.add_argument('--column', type=int)
    ap.add_argument('--part', default='body')
    a = ap.parse_args()
    sp = Sprites(a.sprites)
    p = sp.part(a.part)
    row = a.row if a.row is not None else p['rows'] // 8
    col = a.column if a.column is not None else next(x['column'] for x in p['animations'] if x['name'] == 'idle')
    concept = Image.open(a.concept).convert('RGB')
    cs = stats(concept, painted_team(concept))
    blue, team = model_window(sp, row, col, 'blue', a.part)
    red, _ = model_window(sp, row, col, 'red', a.part)
    ms = stats(blue, team)
    for name, s in (('concept', cs), ('model', ms)):
        print(f"{name:8s} figure {s['px']:4d} px  value p25/50/75/90 {s['pct']}  lit colour {s['lit']}  "
              f"player colour {s['team'] * 100:.0f}%")
    out = Image.new('RGB', (3 * 256 + 16, 256), (20, 20, 20))
    for i, im in enumerate((concept, blue, red)):
        out.paste(im.resize((256, 256), Image.NEAREST), (i * 264, 0))
    out.save(a.out)
    print(a.out)


if __name__ == '__main__':
    main()
