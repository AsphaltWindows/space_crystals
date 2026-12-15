"""Reduce study 0002's 192 px-per-tile renders to 32, 48, 64 and 96 px per tile, with the same treatment as
study 0001 (hard alpha, colours averaged in linear light, a flat translucent shadow).

python3 post.py OUT_DIR
Writes OUT_DIR/sheets/<faction>_<style>_<team>_<res>.png: 8 facings side by side, frame 56 * res / 32 px.
"""
import os
import sys
import numpy as np
from PIL import Image

RAW_PX_PER_TILE = 192
RESOLUTIONS = [32, 48, 64, 96]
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


def blocks(a, n):
    h, w = a.shape[:2]
    return a.reshape(h // n, n, w // n, n, *a.shape[2:]).mean(axis=(1, 3))


def reduce(o, s, n):
    alpha = o[..., 3]
    prem = to_lin(o[..., :3]) * alpha[..., None]
    a_n = blocks(alpha, n)
    rgb_n = blocks(prem, n) / np.maximum(a_n[..., None], 1e-6)
    sh_n = blocks(s[..., 3], n)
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
        if not os.path.exists(os.path.join(d, 'shadow_315.png')):
            continue
        for team in ('blue', 'red'):
            pairs = [(load(os.path.join(d, f'obj_{team}_{deg:03d}.png')), load(os.path.join(d, f'shadow_{deg:03d}.png')))
                     for deg in FACINGS]
            for res in RESOLUTIONS:
                n = RAW_PX_PER_TILE // res
                frames = [reduce(o, s, n) for o, s in pairs]
                Image.fromarray(np.concatenate(frames, axis=1)).save(os.path.join(sheets, f'{key}_{team}_{res}.png'))
        print('sheets', key)


if __name__ == '__main__':
    main(sys.argv[1])
