"""Draws the render tool's sprites as the game does, for review (docs/architecture/art-pipeline.md > In the client).

The colour sheet tinted by the mask: `rgb × mix(1, team / team_grey, red)` in linear light, the owner's colour
mixed in by the mask's blue (the glow), the ground shadow (the mask's green) drawn black at the client's
`look.sprite_shadow_alpha`, on a flat ground of the game's placeholder terrain colours. Player colours are the
client's (`object_render.rs` PLAYER_COLORS).

python3 art/tools/sprite_preview.py SPRITE_DIR OUT.png [--scale N]   (every row and column, blue then red)
"""
import json
import os
import sys

import numpy as np
from PIL import Image

PLAYERS = {'blue': (0.30, 0.55, 1.00), 'red': (1.00, 0.35, 0.30), 'green': (0.35, 0.85, 0.40),
           'yellow': (1.00, 0.85, 0.25), 'purple': (0.75, 0.45, 1.00), 'cyan': (0.30, 0.90, 0.90),
           'orange': (1.00, 0.60, 0.20), 'pink': (1.00, 0.50, 0.80)}
GROUNDS = {'plane': (0.42, 0.49, 0.32), 'rugged': (0.47, 0.38, 0.26), 'dirt': (0.43, 0.36, 0.25)}
SHADOW_ALPHA = 0.35


def to_lin(c):
    c = np.asarray(c, float)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def to_srgb(c):
    c = np.clip(np.asarray(c, float), 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


class Sprites:
    def __init__(self, folder):
        self.folder = folder
        self.meta = json.load(open(os.path.join(folder, 'sprite.json')))
        self.parts = {}
        for p in self.meta['parts']:
            col = np.asarray(Image.open(os.path.join(folder, p['sheet'])).convert('RGBA'), float) / 255
            mask = np.asarray(Image.open(os.path.join(folder, p['mask'])).convert('RGBA'), float) / 255
            self.parts[p['name']] = (p, col, mask)

    def part(self, name='body'):
        return self.parts[name][0]

    def cell(self, row, column, name='body'):
        p, col, mask = self.parts[name]
        w, h = p['cell']
        sl = (slice(row * h, (row + 1) * h), slice(column * w, (column + 1) * w))
        return col[sl], mask[sl]

    def draw(self, row, column, player='blue', ground='dirt', name='body', pad=0):
        """One cell drawn over the ground with its shadow, as sRGB floats (h, w, 3), and the anchor's pixel."""
        c, m = self.cell(row, column, name)
        team = to_lin(PLAYERS.get(player, player) if isinstance(player, str) else player)
        grey = self.meta['team_grey']
        rgb = to_lin(c[..., :3])
        red, shadow, blue, alpha = m[..., 0:1], m[..., 1:2], m[..., 2:3], c[..., 3:4]
        rgb = rgb * (1 - red + red * team / grey)
        rgb = rgb * (1 - blue) + team * blue
        g = to_lin(GROUNDS.get(ground, ground) if isinstance(ground, str) else ground)
        out = np.broadcast_to(g, rgb.shape).copy()
        out = out * (1 - SHADOW_ALPHA * shadow * (1 - alpha))
        out = out * (1 - alpha) + rgb * alpha
        out = to_srgb(out)
        if pad:
            gs = to_srgb(g)
            big = np.broadcast_to(gs, (out.shape[0] + 2 * pad, out.shape[1] + 2 * pad, 3)).copy()
            big[pad:-pad, pad:-pad] = out
            out = big
        ax, ay = self.part(name)['anchor']
        return out, (ax + pad, ay + pad)


def image(a, scale=1):
    im = Image.fromarray((np.clip(a, 0, 1) * 255).round().astype(np.uint8))
    return im.resize((im.width * scale, im.height * scale), Image.NEAREST) if scale > 1 else im


def sheet(folder, scale=4, players=('blue', 'red'), ground='dirt', name='body'):
    sp = Sprites(folder)
    p = sp.part(name)
    w, h = p['cell']
    rows = []
    for player in players:
        for r in range(p['rows']):
            rows.append([image(sp.draw(r, c, player, ground, name)[0], scale) for c in range(p['columns'])])
    out = Image.new('RGB', (p['columns'] * w * scale, len(rows) * h * scale))
    for i, row in enumerate(rows):
        for j, im in enumerate(row):
            out.paste(im, (j * w * scale, i * h * scale))
    return out


if __name__ == '__main__':
    args = sys.argv[1:]
    scale = 4
    if '--scale' in args:
        i = args.index('--scale')
        scale = int(args[i + 1])
        del args[i:i + 2]
    sheet(args[0], scale).save(args[1])
