"""Study 0005, Syndicate round 6: the Grenadier's launcher mount, reinforced: a telescopic strut and a front collar.

The user, 2026-12-16, on the drop diagram (mount_diagram.py): "Ok so this is the mechanical principle, but now imagine
you're reinforcing it ... more importantly the barrel can be supported by the edge of the sleeve with some mobile
attachment. Perhaps the angle can then be adjusted by the extension or contraction of the (now still perfectly
vertical offset) the barrel of course now has to be sufficiently long to safely extend past the rest of the mechanism,
but it will still be relatively close to the body, minimizing torque on the elbow joint and allowing for easier
aiming".

So, two supports: a collar on a hinge under the sleeve's front edge, which the barrel tilts and slides in; and the
vertical strut by the elbow, telescopic, its foot hinged to the barrel's rear (the drum there). Lengthening the strut
lowers the rear and steepens the barrel; shortening it flattens it. Drawn at ANGLE, with outlines at FLAT and STEEP.

python3 mount_diagram_strut.py OUT.png [ANGLE FLAT STEEP]   (degrees; default 35 20 45)
"""
import math
import sys

from PIL import Image, ImageDraw

from mount_diagram import (ARM, BG, BLUE, BODY, EDGE, FB, FIRE, INK, K, MID, P, PIN, STEEL, H, W1, W2, fire, rod,
                           text)

SLEEVE = (175, 290, 420, 350)
STRUT_X = 205
COLLAR = (410, 374)
BEYOND = 165            # the barrel past the collar (the user: "stick out a little farther ... just to be safe")
OUTER = (350, 430)      # the strut's fixed outer cylinder, under the sleeve
GHOST = (150, 154, 160)


def hinge_y(angle):
    return COLLAR[1] + (COLLAR[0] - STRUT_X) * math.tan(math.radians(angle))


def barrel_pts(angle, w=22, back=14):
    hy = hinge_y(angle)
    ux, uy = math.cos(math.radians(angle)), -math.sin(math.radians(angle))
    nx, ny = -uy, ux
    length = math.hypot(COLLAR[0] - STRUT_X, COLLAR[1] - hy) + BEYOND
    a, b = (STRUT_X - back * ux, hy - back * uy), (STRUT_X + length * ux, hy + length * uy)
    pts = [(a[0] + nx * w / 2, a[1] + ny * w / 2), (b[0] + nx * w / 2, b[1] + ny * w / 2),
           (b[0] - nx * w / 2, b[1] - ny * w / 2), (a[0] - nx * w / 2, a[1] - ny * w / 2)]
    return pts, b, (ux, uy), hy


def main(out, angle=35.0, flat=20.0, steep=45.0):
    im = Image.new('RGB', ((W1 + W2) * K, H * K), BG)
    d = ImageDraw.Draw(im)
    ox = 0
    d.rounded_rectangle([P(60, 80, ox), P(140, 640, ox)], radius=30 * K, fill=BODY)
    d.ellipse([P(70, 20, ox), P(130, 80, ox)], fill=BODY)
    rod(d, (150, 140), (150, 320), 40, BLUE, ox)
    rod(d, (150, 320), (370, 320), 34, ARM, ox)
    # the other settings, as outlines behind
    for g in (flat, steep):
        pts, b, u, hy = barrel_pts(g)
        a = (STRUT_X, hy)
        n = int(math.hypot(b[0] - a[0], b[1] - a[1]) // 8)
        for i in range(0, n - 1, 2):          # the barrel's centre line, dashed
            t0, t1 = i / n, (i + 1) / n
            d.line([P(a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0, ox),
                    P(a[0] + (b[0] - a[0]) * t1, a[1] + (b[1] - a[1]) * t1, ox)], fill=GHOST, width=2 * K)
        d.ellipse([P(STRUT_X - 6, hy - 6, ox), P(STRUT_X + 6, hy + 6, ox)], outline=GHOST, width=2 * K)
    d.rounded_rectangle([P(*SLEEVE[:2], ox), P(*SLEEVE[2:], ox)], radius=14 * K, fill=STEEL, outline=EDGE, width=2 * K)
    pts, m, u, hy = barrel_pts(angle)
    # the strut: a fixed outer cylinder and a rod sliding out of it, graduated
    d.rectangle([P(STRUT_X - 6, OUTER[1] - 6, ox), P(STRUT_X + 6, hy, ox)], fill=(96, 100, 106), outline=EDGE, width=1 * K)
    for y in range(OUTER[1] + 6, int(hy) - 10, 12):
        d.line([P(STRUT_X - 6, y, ox), P(STRUT_X + 1, y, ox)], fill=(230, 232, 236), width=1 * K)
    d.rectangle([P(STRUT_X - 11, OUTER[0], ox), P(STRUT_X + 11, OUTER[1], ox)], fill=MID, outline=EDGE, width=2 * K)
    # the barrel, the drum at its rear, the hinge at the strut's foot
    d.polygon([P(*p, ox) for p in pts], fill=STEEL, outline=EDGE, width=2 * K)
    ux, uy = u
    nx, ny = -uy, ux
    c = (STRUT_X + 44 * ux, hy + 44 * uy)
    drum = [(c[0] + s * ux * 39 + t * nx * 27, c[1] + s * uy * 39 + t * ny * 27) for s, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    d.polygon([P(*p, ox) for p in drum], fill=(70, 74, 80), outline=EDGE, width=2 * K)
    d.ellipse([P(STRUT_X - 8, hy - 8, ox), P(STRUT_X + 8, hy + 8, ox)], fill=PIN)
    # the front support: a bracket under the sleeve's front edge, a hinged collar round the barrel
    d.rectangle([P(COLLAR[0] - 7, SLEEVE[3], ox), P(COLLAR[0] + 7, COLLAR[1] - 10, ox)], fill=MID, outline=EDGE, width=2 * K)
    d.ellipse([P(COLLAR[0] - 17, COLLAR[1] - 17, ox), P(COLLAR[0] + 17, COLLAR[1] + 17, ox)], outline=(200, 204, 210), width=4 * K)
    d.ellipse([P(COLLAR[0] - 4, COLLAR[1] - 4, ox), P(COLLAR[0] + 4, COLLAR[1] + 4, ox)], fill=PIN)
    fire(d, m, u, ox)
    text(d, (14, 14), f'Side view (the unit faces right); set at {angle:.0f} degrees', ox, FB)
    text(d, (182, 252), 'sleeve: the forearm and hand go in; level', ox)
    text(d, (440, 392), 'front support: a collar on a hinge', ox)
    text(d, (440, 410), "under the sleeve's front edge; the", ox)
    text(d, (440, 428), 'barrel tilts and slides in it', ox)
    d.line([P(438, 398, ox), P(COLLAR[0] + 18, COLLAR[1] + 4, ox)], fill=INK, width=1 * K)
    text(d, (250, 596), 'strut: straight down by the elbow; it slides', ox)
    text(d, (250, 614), 'longer or shorter to set the angle', ox)
    d.line([P(248, 602, ox), P(STRUT_X + 8, 470, ox)], fill=INK, width=1 * K)
    text(d, (300, 540), "hinge and drum at the strut's foot", ox)
    d.line([P(298, 546, ox), P(STRUT_X + 10, hy + 6, ox)], fill=INK, width=1 * K)
    pf, bf, _, hf = barrel_pts(flat)
    ps, bs, _, hs = barrel_pts(steep)
    text(d, (bf[0] + 8, bf[1] - 4), f'{flat:.0f}: strut shorter', ox, c=(110, 114, 120))
    text(d, (bs[0] - 14, bs[1] - 30), f'{steep:.0f}: strut longer', ox, c=(110, 114, 120))
    text(d, (522, 196), 'line of fire', ox, c=FIRE)
    text(d, (14, 650), 'Two supports, the strut by the elbow and the collar at the hand: the weight', ox, FB)
    text(d, (14, 672), "stays close to the body, and the strut's length sets the angle.", ox, FB)
    # front view
    ox = W1
    d.line([P(0, 0, ox), P(0, H, ox)], fill=(180, 184, 188), width=2 * K)
    text(d, (20, 14), 'Front view', ox, FB)
    d.rounded_rectangle([P(150, 80, ox), P(260, 640, ox)], radius=30 * K, fill=BODY)
    d.ellipse([P(175, 20, ox), P(235, 80, ox)], fill=BODY)
    rod(d, (120, 140), (120, 300), 40, BLUE, ox)
    d.ellipse([P(88, 288, ox), P(152, 352, ox)], fill=STEEL, outline=EDGE, width=2 * K)
    d.rectangle([P(114, 352, ox), P(126, hy, ox)], fill=(96, 100, 106), outline=EDGE, width=1 * K)
    d.rectangle([P(109, 352, ox), P(131, 430, ox)], fill=MID, outline=EDGE, width=2 * K)
    d.rounded_rectangle([P(109, 310, ox), P(131, hy, ox)], radius=4 * K, fill=STEEL, outline=EDGE, width=2 * K)
    d.ellipse([P(103, COLLAR[1] - 17, ox), P(137, COLLAR[1] + 17, ox)], outline=(200, 204, 210), width=4 * K)
    d.ellipse([P(106, 296, ox), P(134, 324, ox)], fill=(30, 32, 36), outline=EDGE, width=2 * K)
    d.ellipse([P(93, hy - 27, ox), P(147, hy + 27, ox)], fill=(70, 74, 80), outline=EDGE, width=2 * K)
    d.ellipse([P(112, hy - 8, ox), P(128, hy + 8, ox)], fill=PIN)
    text(d, (165, 260), 'muzzle, in front', ox)
    text(d, (165, 278), 'of the hand', ox)
    text(d, (165, COLLAR[1] - 8), 'collar', ox)
    text(d, (165, hy - 25), 'strut foot, hinge', ox)
    text(d, (165, hy - 7), 'and drum below', ox)
    text(d, (20, 590), 'Strut, collar, drum and barrel all hang', ox)
    text(d, (20, 608), 'in one line under the forearm.', ox)
    im.resize((W1 + W2, H), Image.LANCZOS).save(out)


if __name__ == '__main__':
    a = [float(x) for x in sys.argv[2:5]] if len(sys.argv) > 4 else [35.0, 20.0, 45.0]
    main(sys.argv[1], *a)
