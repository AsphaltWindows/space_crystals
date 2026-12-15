"""Study 0004 inputs: study 0003's detailed Raptor (facing SE, blue) composited on plain dirt with its shadow,
enlarged 3x to 1008 px, as the image the image model paints over.

python3 make_inputs.py S0003_OUT_DIR OUT_DIR   (S0003_OUT_DIR holds raw/gdo_<style>_detail/ from study 0003's render.py)
"""
import os
import sys

import numpy as np
from PIL import Image


def main(src, out):
    os.makedirs(out, exist_ok=True)
    rng = np.random.default_rng(5)
    for style in 'ABC':
        d = os.path.join(src, 'raw', f'gdo_{style}_detail')
        obj = Image.open(os.path.join(d, 'obj_blue_315.png')).convert('RGBA')
        sh = np.asarray(Image.open(os.path.join(d, 'shadow_315.png'))).astype(np.float64)
        sh_a = sh[..., 3] / (65535.0 if sh.max() > 255 else 255.0)
        n = obj.size[0]
        ground = np.zeros((n, n, 3)) + (128, 112, 86)
        ground += rng.normal(0, 4, (n, n, 1))
        ground *= (1 - 0.45 * sh_a)[..., None]
        img = Image.fromarray(np.clip(ground, 0, 255).astype(np.uint8)).convert('RGBA')
        img.alpha_composite(obj)
        img.convert('RGB').resize((n * 3, n * 3), Image.LANCZOS).save(os.path.join(out, f'raptor_{style}_se.png'))


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])
