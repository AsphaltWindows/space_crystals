"""Study 0005: light a painting's goggle lens, as a local paint-over that leaves the rest of the painting untouched.

The user on S5-P-GR (2026-12-16): "make the light a little brighter on the eye piece", then picked the stronger of
two strengths (S5-P-GR2), then "let's make the eye-piece color a green light and see how that looks".

python3 eye_light.py IN OUT [--colour amber|green] [--strength 1|2] [--window X0 Y0 X1 Y1] [--lens X Y R]

Finds the warm (amber) lens pixels inside the window, then fills the lens with the colour, adds a hot centre and a soft
glow round it (screen blend). Green first greys out the old amber, keeping its brightness. Strength 1 is S5-P-GR1, 2 is
S5-P-GR2. The default window is the near lens of the Grenadier in S5-P-GR and its edits (1024 px paintings).
--lens gives the lens centre and radius instead, for an edit that dulled the lens (S5-P-GR7 and 8: 527.6 108.9 3.6,
as found on the launcher edit before it).
"""
import argparse
import colorsys

import numpy as np
from PIL import Image, ImageFilter

COLOURS = {  # lens fill, hot centre, glow tint
    'amber': ((1.0, 0.66, 0.22), (1.0, 0.9, 0.62), (1.0, 0.55, 0.15)),
    'green': ((0.35, 1.0, 0.45), (0.85, 1.0, 0.85), (0.2, 1.0, 0.35)),
}
STRENGTHS = {  # fill, centre, glow, glow radius (sigma, px)
    1: (0.5, 0.35, 0.32, 4.0),
    2: (0.8, 0.7, 0.6, 6.0),
}


def find_lens(a, window):
    x0, y0, x1, y1 = window
    pts = []
    for y in range(y0, y1):
        for x in range(x0, x1):
            h, s, v = colorsys.rgb_to_hsv(*a[y, x])
            if 0.03 < h < 0.15 and s > 0.35 and v > 0.35:
                pts.append((x, y, v))
    if len(pts) < 8:
        raise SystemExit(f'no amber lens in the window {window}; give --lens X Y R')
    pts = np.array(pts)
    w = pts[:, 2]
    cx, cy = (pts[:, 0] * w).sum() / w.sum(), (pts[:, 1] * w).sum() / w.sum()
    r = max(np.percentile(np.hypot(pts[:, 0] - cx, pts[:, 1] - cy), 90), 3.5)
    return cx, cy, r


def light(src, dst, colour='amber', strength=2, window=(505, 90, 550, 130), lens=None):
    a = np.asarray(Image.open(src).convert('RGB')).astype(np.float32) / 255
    cx, cy, r = lens or find_lens(a, window)
    print(f'{src}: lens at ({cx:.1f}, {cy:.1f}), radius {r:.1f} px')
    yy, xx = np.mgrid[0:a.shape[0], 0:a.shape[1]]
    d = np.hypot(xx - cx, yy - cy)

    def disc(rad):
        return np.clip((rad - d) + 0.5, 0, 1)[..., None]

    fill_c, hot_c, glow_c = (np.array(c) for c in COLOURS[colour])
    fill, core, glow, sigma = STRENGTHS[strength]
    if colour != 'amber':  # grey out the old amber round the lens
        mx, mn = a.max(-1, keepdims=True), a.min(-1, keepdims=True)
        warm = ((a[..., :1] >= a[..., 1:2]) & (a[..., 1:2] >= a[..., 2:3]) & (mx - mn > 0.08)).astype(np.float32)
        lum = (a * np.array([0.3, 0.59, 0.11])).sum(-1, keepdims=True)
        k = warm * disc(r + 4)
        a = a * (1 - k) + lum * k
    out = a * (1 - disc(r) * fill) + fill_c * disc(r) * fill
    out = out * (1 - disc(r * 0.45) * core) + hot_c * disc(r * 0.45) * core
    g = Image.fromarray((disc(r)[..., 0] * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(sigma))
    g = np.asarray(g).astype(np.float32)[..., None] / 255
    out = 1 - (1 - out) * (1 - g / g.max() * glow * glow_c)
    Image.fromarray((np.clip(out, 0, 1) * 255 + 0.5).astype(np.uint8)).save(dst)


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('src')
    p.add_argument('dst')
    p.add_argument('--colour', choices=sorted(COLOURS), default='amber')
    p.add_argument('--strength', type=int, choices=sorted(STRENGTHS), default=2)
    p.add_argument('--window', type=int, nargs=4, default=(505, 90, 550, 130))
    p.add_argument('--lens', type=float, nargs=3, metavar=('X', 'Y', 'R'))
    o = p.parse_args()
    light(o.src, o.dst, o.colour, o.strength, tuple(o.window), tuple(o.lens) if o.lens else None)
