"""The reduction of a 4× render to native pixel art (`artifacts/director/art/contract.md > The sprites`).

Pure numpy. Inputs are the render's linear passes at 4×: the colour premultiplied by its coverage (as Cycles writes
it), the coverage (alpha), the `TeamColor` and `TeamColorGlow` shares (shader AOVs, 1 on their material and 0
elsewhere, so also premultiplied by coverage) and the shadow (the shadow catcher's alpha, lit by the sun alone).
"""
import numpy as np

SS = 4
OPAQUE = 0.5          # the stage's `[reduce] coverage` unless given: the share of a block that makes it opaque
SHADOW = 1.0 / 3.0    # and in shadow where at least a third of its block is shadowed and it isn't opaque
_EPS = 1e-6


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


def reduce_cell(rgb_premul, alpha, team, glow, shadow, coverage=OPAQUE, ss=SS):
    """One native cell from a 4× render: `(colour, mask)`, both uint8 RGBA (height, width, 4).

    - colour: opaque where at least `coverage` of the block is covered, its colour the average of the covered
      sub-pixels in linear light, then sRGB; transparent elsewhere (no partial alpha).
    - mask: red and blue, the `TeamColor` and `TeamColorGlow` shares of the covered sub-pixels, on opaque pixels;
      green 255 where at least a third of the block is in shadow and the pixel isn't opaque; alpha 255 where any
      of the three is set (above 0), else 0.
    """
    cover = blocks(alpha, ss)
    opaque = cover >= coverage - _EPS
    denom = np.maximum(cover, _EPS)
    rgb = blocks(rgb_premul, ss) / denom[..., None]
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
