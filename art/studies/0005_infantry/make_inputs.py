"""Study 0005 inputs: each infantry block-out composited on plain dirt with its shadow, as the image the image
model paints over (1024 px = one tile, 16 px per su), plus a contact sheet with game-size versions.

python3 make_inputs.py OUT_DIR [r2]   (OUT_DIR holds raw/<unit>/ from render.py, or raw_r2/ for round 2; writes
OUT_DIR/inputs/<unit>.png, or inputs_r2/)
"""
import os
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
UNITS = ['peacekeeper', 'rocketman', 'militant', 'guard', 'legionnaire']


def compose(d, seed=5):
    obj = Image.open(os.path.join(d, 'obj.png')).convert('RGBA')
    sh = np.asarray(Image.open(os.path.join(d, 'shadow.png'))).astype(np.float64)
    sh_a = sh[..., 3] / (65535.0 if sh.max() > 255 else 255.0)
    n = obj.size[0]
    rng = np.random.default_rng(seed)
    ground = np.zeros((n, n, 3)) + (128, 112, 86)
    ground += rng.normal(0, 4, (n, n, 1))
    ground *= (1 - 0.45 * sh_a)[..., None]
    img = Image.fromarray(np.clip(ground, 0, 255).astype(np.uint8)).convert('RGBA')
    img.alpha_composite(obj)
    return img.convert('RGB')


def main(out, rnd='r1'):
    sfx = '' if rnd == 'r1' else f'_{rnd}'
    raw, inputs = os.path.join(out, 'raw' + sfx), os.path.join(out, 'inputs' + sfx)
    os.makedirs(inputs, exist_ok=True)
    units = UNITS if rnd == 'r1' else sorted(os.listdir(raw))
    ims = []
    for u in units:
        d = os.path.join(raw, u)
        if not os.path.exists(os.path.join(d, 'shadow.png')):
            continue
        im = compose(d)
        im.save(os.path.join(inputs, f'{u}.png'))
        ims.append(im)
    # Contact sheet: 384 px views, and under them 64 px per tile (1 tile = 64 px) shown at 3x.
    cell = 384
    sheet = Image.new('RGB', (cell * len(ims), cell + 200), (20, 20, 20))
    for i, im in enumerate(ims):
        sheet.paste(im.resize((cell, cell), Image.LANCZOS), (i * cell, 0))
        small = im.resize((64, 64), Image.BOX).resize((192, 192), Image.NEAREST)
        sheet.paste(small, (i * cell + (cell - 192) // 2, cell + 4))
    sheet.save(os.path.join(out, f'blockouts{sfx}_sheet.jpg'), quality=90)


if __name__ == '__main__':
    main(*sys.argv[1:3])
