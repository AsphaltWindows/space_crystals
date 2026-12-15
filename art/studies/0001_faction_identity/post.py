"""Reduce study 0001's 4x renders to native pixel sprites and strip sheets.

python3 post.py OUT_DIR
For each variant and team: OUT_DIR/sheets/<faction>_<style>_<team>.png, 8 facings side by side, native size.
Object pixels are opaque where at least half the 4x4 block is covered (hard alpha, as pixel art); shadow pixels
are a flat translucent dark where the shadow covers at least a third of the block and no object pixel is.
"""
import os
import sys
import numpy as np
from PIL import Image

SS = 4
FACINGS = [0, 45, 90, 135, 180, 225, 270, 315]
SHADOW = np.array([10, 14, 24, 110], dtype=np.uint8)


def load(p):
    a = np.asarray(Image.open(p)).astype(np.float64)
    return a / (65535.0 if a.max() > 255 else 255.0)


def to_lin(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def to_srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def blocks(a):
    h, w = a.shape[:2]
    return a.reshape(h // SS, SS, w // SS, SS, *a.shape[2:]).mean(axis=(1, 3))


def reduce(obj_png, shadow_png):
    o = load(obj_png)
    s = load(shadow_png)
    alpha = o[..., 3]
    prem = to_lin(o[..., :3]) * alpha[..., None]
    a_n = blocks(alpha)
    rgb_n = blocks(prem) / np.maximum(a_n[..., None], 1e-6)
    sh_n = blocks(s[..., 3])
    out = np.zeros((*a_n.shape, 4), dtype=np.uint8)
    shadow = (sh_n >= 0.33) & (a_n < 0.5)
    out[shadow] = SHADOW
    solid = a_n >= 0.5
    out[solid, :3] = (to_srgb(rgb_n[solid]) * 255 + 0.5).astype(np.uint8)
    out[solid, 3] = 255
    return out


def main(out):
    raw = os.path.join(out, 'raw')
    sheets = os.path.join(out, 'sheets')
    os.makedirs(sheets, exist_ok=True)
    for key in sorted(os.listdir(raw)):
        d = os.path.join(raw, key)
        for team in ('blue', 'red'):
            frames = [reduce(os.path.join(d, f'obj_{team}_{deg:03d}.png'), os.path.join(d, f'shadow_{deg:03d}.png'))
                      for deg in FACINGS]
            Image.fromarray(np.concatenate(frames, axis=1)).save(os.path.join(sheets, f'{key}_{team}.png'))
        print('sheet', key)


if __name__ == '__main__':
    main(sys.argv[1])
