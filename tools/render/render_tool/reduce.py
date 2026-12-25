"""The reduction of a 4× render to native pixel art (`artifacts/director/art/contract.md > The sprites`).

Pure numpy. Inputs are the render's linear passes at 4×: the colour premultiplied by its coverage (as Cycles writes
it), the coverage (alpha), the `TeamColor` and `TeamColorGlow` shares (shader AOVs, 1 on their material and 0
elsewhere, so also premultiplied by coverage) and the shadow (the shadow catcher's alpha, lit by the sun alone); for
a model with `Terrain`, its share and height (`reduce_ground`).
"""
import math

import numpy as np

SS = 4
OPAQUE = 0.5          # the stage's `[reduce] coverage` unless given: the share of a block that makes it opaque
SHADOW = 1.0 / 3.0    # and in shadow where at least a third of its block is shadowed and it isn't opaque
_EPS = 1e-6
SHARPEN_KEYS = ('sharpen_sigma', 'sharpen_amount', 'sharpen_dark', 'floor_knee', 'floor_lift')


def blocks(a, ss=SS):
    """The mean of each `ss × ss` block of `a` (height, width, ...)."""
    h, w = a.shape[:2]
    return a.reshape(h // ss, ss, w // ss, ss, *a.shape[2:]).mean(axis=(1, 3))


def to_srgb8(lin):
    """Linear light to 8-bit sRGB."""
    c = np.clip(lin, 0.0, 1.0)
    s = np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1 / 2.4) - 0.055)
    return np.floor(s * 255 + 0.5).astype(np.uint8)


def to_linear(srgb8):
    """8-bit sRGB to linear light."""
    c = np.asarray(srgb8, dtype=np.float64) / 255
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def _gauss(sigma):
    """A normalised 1-D Gaussian kernel of radius ceil(3 sigma)."""
    r = max(1, math.ceil(3 * sigma))
    x = np.arange(-r, r + 1, dtype=np.float64)
    k = np.exp(-0.5 * (x / sigma) ** 2)
    return k / k.sum()


def _blur(a, k):
    """Separable convolution of `a` (height, width, ...) with the kernel `k`, zero outside."""
    r = len(k) // 2
    h, w = a.shape[:2]
    p = np.pad(a, [(r, r), (r, r)] + [(0, 0)] * (a.ndim - 2))
    t = sum(k[i] * p[:, i:i + w] for i in range(len(k)))
    return sum(k[i] * t[i:i + h] for i in range(len(k)))


def _lin_to_srgb(c):
    c = np.clip(c, 0.0, 1.0)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1 / 2.4) - 0.055)


def _srgb_to_lin(s):
    s = np.clip(s, 0.0, 1.0)
    return np.where(s <= 0.04045, s / 12.92, ((s + 0.055) / 1.055) ** 2.4)


def crisp(rgb, opaque, sigma, amount, dark, knee, lift):
    """The crisper shrink, on the block-mean straight linear colour `rgb` (height, width, 3), for the pixels `opaque`
    (bool, height × width); the transparent pixels are returned unchanged. In sRGB (0-1): the luma y is sharpened
    against its Gaussian blur (sigma in native px) taken among the opaque pixels only, `amount` of the difference
    where it brightens and `dark` of that where it darkens; the colour is scaled by the luma's ratio (the hue is
    kept); then each channel s below `knee` is eased up by `lift` (both in 0-1): s + lift * (1 - s / knee)^2."""
    o = opaque.astype(np.float64)
    k = _gauss(sigma)
    s = _lin_to_srgb(rgb.astype(np.float64))
    y = s @ np.array([0.2126, 0.7152, 0.0722])
    blur = _blur(y * o, k) / np.maximum(_blur(o, k), _EPS)
    d = amount * (y - blur)
    y2 = np.maximum(y + np.where(d < 0, dark * d, d), 0.0)
    ratio = np.where(y > _EPS, y2 / np.maximum(y, _EPS), 1.0)
    s2 = s.copy()
    s2[opaque] = np.clip(s[opaque] * ratio[opaque][:, None], 0.0, 1.0)
    low = opaque[..., None] & (s2 < knee)
    s2 = np.where(low, s2 + lift * (1 - s2 / knee) ** 2, s2)
    out = rgb.copy()
    out[opaque] = _srgb_to_lin(s2[opaque])
    return out


def reduce_cell(rgb_premul, alpha, team, glow, shadow, coverage=OPAQUE, ss=SS, sharpen=None):
    """One native cell from a 4× render: `(colour, mask)`, both uint8 RGBA (height, width, 4).

    - colour: opaque where at least `coverage` of the block is covered, its colour the average of the covered
      sub-pixels in linear light, then sRGB; transparent elsewhere (no partial alpha).
    - mask: red and blue, the `TeamColor` and `TeamColorGlow` shares of the covered sub-pixels, on opaque pixels;
      green 255 where at least a third of the block is in shadow and the pixel isn't opaque; alpha 255 where any
      of the three is set (above 0), else 0.
    - sharpen: the stage's `[reduce]` table; when it has all of `sharpen_sigma`, `sharpen_amount`, `sharpen_dark`,
      `floor_knee` and `floor_lift` (the last two in sRGB 0-255), the colour of the opaque pixels goes through
      `crisp` after the block mean and before the 8 bits; otherwise the step is skipped.
    """
    cover = blocks(alpha, ss)
    opaque = cover >= coverage - _EPS
    denom = np.maximum(cover, _EPS)
    rgb = blocks(rgb_premul, ss) / denom[..., None]
    if sharpen is not None and all(k in sharpen for k in SHARPEN_KEYS):
        rgb = crisp(rgb, opaque, sharpen['sharpen_sigma'], sharpen['sharpen_amount'], sharpen['sharpen_dark'],
                    sharpen['floor_knee'] / 255, sharpen['floor_lift'] / 255)
    share = np.clip(blocks(team, ss) / denom, 0.0, 1.0)
    glow_share = np.clip(blocks(glow, ss) / denom, 0.0, 1.0)
    shadowed = (blocks(shadow, ss) >= SHADOW - _EPS) & ~opaque
    h, w = cover.shape
    colour = np.zeros((h, w, 4), dtype=np.uint8)
    colour[opaque, :3] = to_srgb8(rgb[opaque])
    colour[opaque, 3] = 255
    mask = np.zeros((h, w, 4), dtype=np.uint8)
    mask[opaque, 0] = np.floor(share[opaque] * 255 + 0.5).astype(np.uint8)
    mask[shadowed, 1] = 255
    mask[opaque, 2] = np.floor(glow_share[opaque] * 255 + 0.5).astype(np.uint8)
    mask[(mask[..., :3] > 0).any(axis=-1), 3] = 255
    return colour, mask


def reduce_ground(alpha, terrain, height, lift_per_gu, coverage=OPAQUE, ss=SS):
    """A native cell's ground layer from a 4× render, uint8 RGBA (height, width, 4), linear: red, the share of the
    covered sub-pixels that are `Terrain`, on opaque pixels (as `reduce_cell` decides them); green, the screen lift
    from the pixel down to its ground point, native px rounded, the mean height of its `Terrain` sub-pixels times
    `lift_per_gu`; alpha 255 where red is set, else 0. `terrain` and `height` are the `Terrain` share and its height
    in GU, both premultiplied by coverage. Raises ValueError where a lift passes 255 px."""
    cover = blocks(alpha, ss)
    opaque = cover >= coverage - _EPS
    share_sum = blocks(terrain, ss)
    share = np.clip(share_sum / np.maximum(cover, _EPS), 0.0, 1.0)
    lift = lift_per_gu * np.maximum(blocks(height, ss), 0.0) / np.maximum(share_sum, _EPS)
    out = np.zeros(cover.shape + (4,), dtype=np.uint8)
    out[opaque, 0] = np.floor(share[opaque] * 255 + 0.5).astype(np.uint8)
    set_ = out[..., 0] > 0
    px = np.floor(lift[set_] + 0.5)
    if px.size and px.max() > 255:
        raise ValueError(f'a Terrain surface {px.max():.0f} px above its ground point (at most 255)')
    out[set_, 1] = px.astype(np.uint8)
    out[set_, 3] = 255
    return out


def used_box(cells):
    """The box `(x0, y0, x1, y1)` of the pixels any of `cells` (colour or mask, uint8 RGBA) sets, or None."""
    used = None
    for c in cells:
        u = c[..., 3] > 0
        used = u if used is None else used | u
    if used is None or not used.any():
        return None
    ys, xs = np.nonzero(used)
    return int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1


def even_box(box, width, height):
    """`box` grown by a pixel where its width or height is odd: to the right or down, or left or up at the
    canvas's edge. An empty box becomes the 2×2 at the canvas's centre."""
    if box is None:
        cx, cy = width // 2, height // 2
        return cx - 1, cy - 1, cx + 1, cy + 1
    x0, y0, x1, y1 = box
    if (x1 - x0) % 2:
        if x1 < width:
            x1 += 1
        else:
            x0 -= 1
    if (y1 - y0) % 2:
        if y1 < height:
            y1 += 1
        else:
            y0 -= 1
    return x0, y0, x1, y1
