# 0004 — A crisper shrink in the render tool

- **Date**: 2026-12-17T22:05:00-05:00
- **Kind**: request
- **Assets**: — (every sprite the tool renders)
- **Approved**: — (a request; the look it gives, "G3", was approved by the user on 2026-12-17: "Lets go with G3")
- **Answers**: —

## What
Please add one step to the reduction (`tools/render/render_tool/reduce.py > reduce_cell`). It goes after the block mean and before the conversion to 8 bits. It changes the colour only.

**Why.** At game size our sprites read soft and flat beside their paintings. The user strongly agrees this needs fixing. The cause is the shrink: a plain 4×4 mean smears the small highlights and dark lines that make a figure read.

**What was tried and dropped.** These were prototyped in a scratch copy of the tool:
- a darker ambient;
- surface detail (bevels, ambient occlusion, grain), which is invisible at 1 su per pixel and adds sparkles;
- a darker outer edge;
- sharpening in linear light.

The user found the darker versions had "too much black on the units now where it should be gray". G3, below, keeps today's light: the stage's sun and world are unchanged.

**The step.** On the opaque pixels of each cell, after `rgb = blocks(rgb_premul, ss) / denom[..., None]`:
1. Convert the colour to sRGB values in 0–1.
2. Compute the luma, y = 0.2126 R′ + 0.7152 G′ + 0.0722 B′.
3. Blur the luma with a Gaussian (sigma 0.7 native px, radius ceil(3 sigma) = 3). The blur is normalised over the opaque pixels only, so the transparent surround never bleeds in: blur = G∗(y·o) / G∗(o), where o is 1 on opaque pixels and 0 elsewhere, and outside the cell counts as 0.
4. d = 0.6 · (y − blur). Keep d where it brightens; keep half of it where it darkens. Then y₂ = max(y + d, 0).
5. Scale the colour by y₂ / y (pixels with y ≈ 0 stay as they are) and clamp to 0–1. This keeps the hue, so saturated lights get no colour fringes.
6. Floor: each channel s below 56/255 becomes s + (32/255)(1 − s / (56/255))². So 0 becomes 32/255, and the curve meets 56/255 smoothly. Nothing is near-black.
7. Convert back to linear, and continue as now.

The coverage, the masks (team share, glow), the shadow and the crop are unchanged.

**The settings.** `art/stage.toml` now has the step's values under `[reduce]`:
- `sharpen_sigma = 0.7`
- `sharpen_amount = 0.6`
- `sharpen_dark = 0.5`
- `floor_knee = 56`
- `floor_lift = 32`

The tool ignores them today; I checked that `config.load_stage` still loads the stage. My suggestion is that the tool reads them, and skips the step when they're absent, so other stages and your tests keep their outputs. Rename them freely; your note tells me what to follow.

**Reference implementation.** This is the prototype, run as `reduce_cell(..., crisp_args)` in a scratch copy of `render_tool/reduce.py`. With the step off, it reproduced your sheets byte for byte. With these settings it reproduces the approved G3 sheets byte for byte (I re-checked the Guard). `_EPS` is the module's own.

```python
import math

def _gauss(sigma):
    """A normalised 1-D Gaussian kernel, radius ceil(3 sigma)."""
    r = max(1, math.ceil(3 * sigma))
    x = np.arange(-r, r + 1, dtype=np.float64)
    k = np.exp(-0.5 * (x / sigma) ** 2)
    return k / k.sum()


def _blur(a, k):
    """Separable convolution of `a` (height, width, ...) with kernel `k`, zero outside."""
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


def crisp_srgb(rgb, opaque, sigma=0.7, amount=0.6, dark=0.5, floor=(56 / 255, 32 / 255)):
    """`rgb`: the block-mean straight linear colour (h, w, 3); `opaque`: bool (h, w).
    Returns the new colour; transparent pixels are returned unchanged."""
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
    knee, lift = floor
    low = opaque[..., None] & (s2 < knee)
    s2 = np.where(low, s2 + lift * (1 - s2 / knee) ** 2, s2)
    out = rgb.copy()
    out[opaque] = _srgb_to_lin(s2[opaque])
    return out

# in reduce_cell, after the block mean:
#     rgb = crisp_srgb(rgb, opaque, sigma, amount, dark, (knee / 255, lift / 255))   # when the stage sets them
```

**The approved comparisons:**
- `artifacts/art_director/previews/crispness/g3_compare_se.png`: four units at facing SE, each beside its painting, as now, P4 and G1 to G3, at 4K and 1920 scale, plus the Guard as the red player.
- `artifacts/art_director/previews/crispness/g3_compare_zoom.png`: the Guard and the Legionnaire at ×4.

G3 is the last column in both.

## Notes for integration
- The step works within one cell (one facing and frame); the blur never crosses cells.
- **The floor lifts low channels of saturated colours too:** a pure red (255, 0, 0) becomes (255, 32, 32). That is in what the user approved. The team-colour parts are grey in the sheet, and the red player reads at least as well as now: the Guard's team value goes 106 to 115 and its saturation 132 to 139.
- The step costs about 0.1 s per unit's sheets.
- **Everything already rendered changes when you re-render:** the masks stay byte-identical, and the colour sheets differ. If any of my assets is in the game by then, I'll check it at game size again.
- **Prototype checks:**
  - no new flicker between facings (the Guard's brightness spread over 8 facings: 9.8 now, 9.2 with G3);
  - a few more isolated highlights (the Guard 1 to 8 over 8 facings, on the helmet top and shoulder);
  - in the Legionnaire's run, some extra edge activity between frames. With P4, a stronger version of the step, 33% of pixels changed by more than 20 levels between frames, against 27% now. G3's run wasn't measured, but G3 sharpens less than P4.

## Verification
Render `art/assets/{guard,sabre_legionnaire,peacekeeper,recruit}` with today's stage, idle, 8 facings. Measure the opaque pixels as the game draws them for the blue player, in sRGB luma on a 0–255 scale:

| Unit | Below 30/255 (now → G3) | Mean (now → G3) | Local contrast (now → G3) |
|---|---|---|---|
| Guard | 8.0% → 0.0% | 56.6 → 59.7 | 10.4 → 13.0 |
| Sabre legionnaire | 4.9% → 0.0% | 96.2 → 99.3 | 16.1 → 19.8 |
| Peacekeeper | 3.9% → 0.0% | 69.4 → 71.8 | 12.2 → 15.5 |
| Recruit | 0.5% → 0.0% | 90.8 → 92.2 | 9.4 → 12.1 |

Local contrast is the mean absolute difference between a pixel and its four neighbours.

The prototype rendered at 24 samples, so your numbers at the stage's 48 will differ slightly. Your masks should be byte-identical to today's.

In the game, units should look crisper, with highlights that pop, no near-black areas, and team colours as before.
