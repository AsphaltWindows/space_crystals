"""Study 0005, Syndicate round 6: the Guard N-GU7's legs copied into the Agent and the Grenadier.

The user, 2026-12-16, after the stance rounds (syn6.py): "Make everyone's legs look like O-GU12", then "Actually even
better N-GU7 they have longer (I think) stilts but still looks right", and for the Agent "N-AG12 pickaxe".

N-GU7 is Nano Banana 2's Guard posed after the Grenadier O-GR19: hips locked, knees slightly bent, on the toes, on the
Grenadier's longer stilts (the design's "longer-legged" chassis of the Grenadier and the Agent). Its legs come out as
long in the picture as the Agent's and the Grenadier's straight ones, so they are copied without scaling, only moved:
the shift that best lays N-GU7's upper thighs (below its laser) over the target's, found by normalised correlation
(the Grenadier S5-P-GR9: 28 px up; the Agent N-AG12, whose body OpenAI's stance had lowered: 4 px down, and the
finished Agent is then lifted so that its ground pads stand where S5-N-AG2's did).

Below a cut under the hips (the Agent's: under its pistol holster), the target's legs and their shadows are replaced by
N-GU7's, tone-fitted per channel on the dirt around them; the target's own weapon (the Agent's pickaxe) is kept in
front. The zone is the union of both paintings' legs and leg shadows, widened and feathered.

python3 legs_syn6.py OUT_DIR   (reads OUT_DIR/syn6c/S6-N-GU7.png, S6-N-AG12.png and OUT_DIR/syn5e/S5-P-GR9.png,
S5-N-AG2.png, S5-N-GU4.png; writes OUT_DIR/syn6c/S6-C-AG20.png (its hip hinge: replaced by S6-C-AG27, cut at the hips on O-AG9), S6-C-GR21.png and S6-C-GU13 (N-GU7 lifted onto
the chosen Guard's ground line), C for a composite)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

SOURCE = 'syn6c/S6-N-GU7.png'
BAND = (390, 372, 580, 440)   # N-GU7's upper thighs, below the laser: x0, y0, x1, y1
JOBS = {  # code: (target, cut y in the target, weapon box kept in front or None, lift to the original pads or None)
    'S6-C-GR21': ('syn5e/S5-P-GR9.png', 405, None, None),
    'S6-C-AG20': ('syn6c/S6-N-AG12.png', 440, (645, 250, 800, 500), 'syn5e/S5-N-AG2.png'),  # the pick's head
    # the user: "Wtf happened to that hip hinge": C-AG20 kept N-AG12's own thighs, tilted forward by OpenAI's stance;
    # rebuilt on O-AG9 (straight, hips locked), cut at the hips as the Grenadier, N-GU7's thighs too
    'S6-C-AG27': ('syn6c/S6-O-AG9.png', 405, (660, 250, 800, 480), None),
}
ZONE_X = (360, 800)           # the legs and their shadows lie within these columns


def load(out, p):
    im = Image.open(os.path.join(out, p)).convert('RGB')
    return np.asarray(im if im.size == (1024, 1024) else im.resize((1024, 1024), Image.LANCZOS)).astype(float)


def ground(a):
    return np.median(a[880:].reshape(-1, 3), axis=0)


def ncc(a, b):
    a, b = a - a.mean(), b - b.mean()
    return (a * b).sum() / np.sqrt((a * a).sum() * (b * b).sum() + 1e-9)


def best_shift(src, dst):
    """(dx, dy) laying src's BAND over dst, by normalised correlation of the grey images."""
    g = lambda a: a.mean(axis=2)
    x0, y0, x1, y1 = BAND
    s, d = g(src)[y0:y1, x0:x1], g(dst)
    scores = [(ncc(s, d[y0 + dy:y1 + dy, x0 + dx:x1 + dx]), dx, dy)
              for dy in range(-70, 31, 2) for dx in range(-20, 41, 2)]
    return max(scores)[1:]


def shift(a, dx, dy, fill):
    """a moved by (dx, dy), the uncovered edge filled with the ground colour."""
    out = np.empty_like(a)
    out[:] = fill
    h, w = a.shape[:2]
    out[max(dy, 0):h + min(dy, 0), max(dx, 0):w + min(dx, 0)] = a[max(-dy, 0):h - max(dy, 0), max(-dx, 0):w - max(dx, 0)]
    return out


def masks(a):
    """The figure (far from the dirt's colour) and its shadow (the dirt's hue, darker)."""
    g = ground(a)
    fig = np.linalg.norm(a - g, axis=2) > 60
    lum, glum = a.mean(axis=2), g.mean()
    chroma = np.linalg.norm(a / np.maximum(a.sum(axis=2, keepdims=True), 1) - g / g.sum(), axis=2)
    shadow = ~fig & (lum < glum - 12) & (chroma < 0.04)
    return fig, shadow


def grow(m, px):
    im = Image.fromarray(m.astype(np.uint8) * 255)
    return np.asarray(im.filter(ImageFilter.MaxFilter(px))) > 0


def feather(m, r):
    return np.asarray(Image.fromarray(m.astype(np.uint8) * 255).filter(ImageFilter.GaussianBlur(r))).astype(float) / 255


def pads_y(a):
    """The lowest rows of the dark steel and rubber at the feet (the ground pads)."""
    hsv = np.asarray(Image.fromarray(a.astype(np.uint8)).convert('HSV')).astype(float)
    m = ((hsv[..., 2] < 95) & (hsv[..., 1] < 70)).astype(np.uint8) * 255
    m = np.asarray(Image.fromarray(m).filter(ImageFilter.MinFilter(5)).filter(ImageFilter.MaxFilter(5))) > 0
    m[:420] = False
    m[:, :250] = False
    m[:, 800:] = False
    ys = np.where(m)[0]
    return np.percentile(ys, 99.7)


def tone_fit(src, dst, ring):
    """src's channels scaled to dst's over the ring's pixels (plain dirt), a gain per channel: an offset fitted on
    the dirt's narrow range of tones would flatten the legs to its colour."""
    gain = dst[ring].mean(axis=0) / np.maximum(src[ring].mean(axis=0), 1)
    print('  tone gains', np.round(gain, 3))
    return src * gain


def compose(out, code, target, cut, weapon, lift_to):
    T, N = load(out, target), load(out, SOURCE)
    dx, dy = best_shift(N, T)
    Ns = shift(N, dx, dy, ground(N))
    fig_t, sh_t = masks(T)
    fig_n, sh_n = masks(Ns)
    zone = np.zeros(T.shape[:2], bool)
    zone[cut:, ZONE_X[0]:ZONE_X[1]] = True
    legs = grow((fig_t | fig_n) & zone, 13)
    shadows = grow((sh_t | sh_n) & zone, 9)
    L = (legs | shadows) & zone
    if weapon:
        x0, y0, x1, y1 = weapon
        keep = np.zeros_like(L)
        keep[y0:y1, x0:x1] = True
        keep &= grow(fig_t, 5)          # the weapon itself, a little widened, stays the target's
        L &= ~keep
    m = feather(L, 3)
    m[:cut] = 0
    ramp = np.clip((np.arange(1024) - cut) / 10.0, 0, 1)[:, None]   # a soft seam under the hips
    m *= ramp
    ring = grow(L, 25) & ~grow(L, 5) & ~fig_t & ~sh_t & zone
    Nf = tone_fit(Ns, T, ring)
    res = T * (1 - m[..., None]) + Nf * m[..., None]
    lift = 0
    if lift_to:
        lift = int(round(pads_y(load(out, lift_to)) - pads_y(res)))
        res = shift(res, 0, lift, ground(res))
    Image.fromarray(np.clip(res, 0, 255).round().astype(np.uint8)).save(os.path.join(out, 'syn6c', code + '.png'))
    print(f'{code}: N-GU7 moved by ({dx:+d}, {dy:+d}), cut at y {cut}, lifted {lift:+d}')


def main(out):
    for code, job in JOBS.items():
        compose(out, code, *job)
    # the Guard itself: N-GU7 stands on the longer stilts, its pads lower in the frame; lifted onto S5-N-GU4's
    N = load(out, SOURCE)
    lift = int(round(pads_y(load(out, 'syn5e/S5-N-GU4.png')) - pads_y(N)))
    Image.fromarray(np.clip(shift(N, 0, lift, ground(N)), 0, 255).round().astype(np.uint8)).save(
        os.path.join(out, 'syn6c', 'S6-C-GU13.png'))
    print(f'S6-C-GU13: N-GU7 lifted {lift:+d}')


if __name__ == '__main__':
    main(sys.argv[1])
