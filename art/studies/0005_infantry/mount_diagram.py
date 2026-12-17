"""Study 0005, Syndicate round 6: the Grenadier's launcher mount as a plain diagram (side and front view).

The user, 2026-12-16, after the painted mounts (C-GR34 to GR47: "absolutely terrible and make no sense"): "Put the
thing that controls the angle way under the forearm close to the elbow"; on my first diagram (the tube along the outer
side of the forearm): "it's wrong for the torque reason", and "What it needs is a significant vertical offset
downwards from [where] the launcher begins". So: the forearm and hand in a level sleeve; a drop straight down under the
forearm, by the elbow; at its bottom the hinge with the angle marks and the drum; the tube rising from there under
the forearm, clearing the fist; all in one line under the arm.

python3 mount_diagram.py OUT.png [ANGLE]   (the tube's tilt in degrees, default 35)
"""
import math
import sys

from PIL import Image, ImageDraw, ImageFont

K = 2
FB = ImageFont.truetype('/usr/share/fonts/liberation-sans-fonts/LiberationSans-Bold.ttf', 17 * K)
FR = ImageFont.truetype('/usr/share/fonts/liberation-sans-fonts/LiberationSans-Regular.ttf', 14 * K)
BG, ARM, STEEL, MID = (238, 240, 238), (120, 124, 130), (52, 56, 62), (78, 82, 88)
EDGE, INK, FIRE, BLUE, BODY, PIN = (160, 166, 174), (29, 35, 33), (208, 128, 40), (40, 90, 200), (205, 208, 212), (205, 208, 214)
W1, W2, H = 660, 380, 700


def P(x, y, ox):
    return ((x + ox) * K, y * K)


def rod(d, a, b, w, fill, ox):
    d.line([P(*a, ox), P(*b, ox)], fill=fill, width=w * K)
    for c in (a, b):
        d.ellipse([P(c[0] - w / 2, c[1] - w / 2, ox), P(c[0] + w / 2, c[1] + w / 2, ox)], fill=fill)


def bar(d, c, ang, back, front, w, ox, fill):
    ux, uy = math.cos(math.radians(ang)), -math.sin(math.radians(ang))
    nx, ny = -uy, ux
    a, b = (c[0] - back * ux, c[1] - back * uy), (c[0] + front * ux, c[1] + front * uy)
    d.polygon([P(a[0] + nx * w / 2, a[1] + ny * w / 2, ox), P(b[0] + nx * w / 2, b[1] + ny * w / 2, ox),
               P(b[0] - nx * w / 2, b[1] - ny * w / 2, ox), P(a[0] - nx * w / 2, a[1] - ny * w / 2, ox)],
              fill=fill, outline=EDGE, width=2 * K)
    return b, (ux, uy)


def marks(d, c, r, a0, a1, ox):
    d.pieslice([P(c[0] - r, c[1] - r, ox), P(c[0] + r, c[1] + r, ox)], start=-a1, end=-a0, fill=MID, outline=EDGE, width=2 * K)
    for a in range(a0, a1 + 1, 10):
        t = math.radians(a)
        d.line([P(c[0] + (r - 8) * math.cos(t), c[1] - (r - 8) * math.sin(t), ox),
                P(c[0] + r * math.cos(t), c[1] - r * math.sin(t), ox)], fill=(230, 232, 236), width=1 * K)


def fire(d, m, u, ox):
    pts = [(m[0] + u[0] * 170 * t, m[1] + u[1] * 170 * t + 150 * t * t) for t in [i * 0.03 for i in range(80)]]
    pts = [p for p in pts if p[0] < W1 - 20 and p[1] < H - 60]
    for i in range(0, len(pts) - 1, 2):
        d.line([P(*pts[i], ox), P(*pts[i + 1], ox)], fill=FIRE, width=3 * K)


def text(d, xy, t, ox, f=FR, c=INK):
    d.text(P(*xy, ox), t, fill=c, font=f)


def main(out, angle=35.0):
    im = Image.new('RGB', ((W1 + W2) * K, H * K), BG)
    d = ImageDraw.Draw(im)
    # side view; the unit faces right
    ox = 0
    sleeve_front, sleeve_bottom, hx = 420, 350, 205
    # the drop needed for the tube's top edge to pass under the sleeve's front end
    hy = sleeve_bottom + 10 + (sleeve_front - hx) * math.tan(math.radians(angle)) + 12 / math.cos(math.radians(angle))
    length = (sleeve_front + 31 - hx) / math.cos(math.radians(angle))
    d.rounded_rectangle([P(60, 80, ox), P(140, 640, ox)], radius=30 * K, fill=BODY)
    d.ellipse([P(70, 20, ox), P(130, 80, ox)], fill=BODY)
    rod(d, (150, 140), (150, 320), 40, BLUE, ox)
    rod(d, (150, 320), (370, 320), 34, ARM, ox)
    d.rounded_rectangle([P(175, 290, ox), P(sleeve_front, sleeve_bottom, ox)], radius=14 * K, fill=STEEL, outline=EDGE, width=2 * K)
    d.rectangle([P(hx - 9, sleeve_bottom, ox), P(hx + 9, hy - 10, ox)], fill=MID, outline=EDGE, width=2 * K)
    marks(d, (hx, hy), 42, 180, 270, ox)
    bar(d, (hx, hy), angle, 10, 78, 54, ox, (70, 74, 80))
    m, u = bar(d, (hx, hy), angle, 14, length, 24, ox, STEEL)
    d.ellipse([P(hx - 8, hy - 8, ox), P(hx + 8, hy + 8, ox)], fill=PIN)
    fire(d, m, u, ox)
    text(d, (14, 14), f'Side view (the unit faces right); tilt {angle:.0f} degrees', ox, FB)
    text(d, (432, 282), 'sleeve: the forearm and', ox)
    text(d, (432, 300), 'hand go in; level', ox)
    text(d, (hx + 22, sleeve_bottom + 14), 'drop: straight down,', ox)
    text(d, (hx + 22, sleeve_bottom + 32), 'by the elbow', ox)
    text(d, (30, hy + 60), 'hinge + angle marks at the bottom:', ox)
    text(d, (30, hy + 78), 'they set the tilt', ox)
    d.line([P(150, hy + 58, ox), P(hx - 15, hy + 23, ox)], fill=INK, width=1 * K)
    text(d, (300, hy + 10), 'drum (the heavy part): low,', ox)
    text(d, (300, hy + 28), 'by the elbow', ox)
    d.line([P(298, hy + 15, ox), P(hx + 57, hy - 25, ox)], fill=INK, width=1 * K)
    text(d, (m[0] + 4, m[1] + 19), 'tube: rises under the', ox)
    text(d, (m[0] + 4, m[1] + 37), 'forearm, clears the fist', ox)
    text(d, (505, 190), 'line of fire', ox, c=FIRE)
    text(d, (14, 650), 'All in line under the arm: nothing twists it sideways. The drop lets the', ox, FB)
    text(d, (14, 672), 'tube tilt up and still pass under the hand.', ox, FB)
    # front view: the unit faces the viewer, its right arm on the viewer's left
    ox = W1
    d.line([P(0, 0, ox), P(0, H, ox)], fill=(180, 184, 188), width=2 * K)
    text(d, (20, 14), 'Front view', ox, FB)
    d.rounded_rectangle([P(150, 80, ox), P(260, 640, ox)], radius=30 * K, fill=BODY)
    d.ellipse([P(175, 20, ox), P(235, 80, ox)], fill=BODY)
    rod(d, (120, 140), (120, 300), 40, BLUE, ox)
    d.ellipse([P(88, 288, ox), P(152, 352, ox)], fill=STEEL, outline=EDGE, width=2 * K)
    d.rectangle([P(111, 352, ox), P(129, hy - 10, ox)], fill=MID, outline=EDGE, width=2 * K)
    d.rounded_rectangle([P(108, 372, ox), P(132, hy, ox)], radius=4 * K, fill=STEEL, outline=EDGE, width=2 * K)
    d.ellipse([P(106, 360, ox), P(134, 388, ox)], fill=(30, 32, 36), outline=EDGE, width=2 * K)
    d.ellipse([P(93, hy - 27, ox), P(147, hy + 27, ox)], fill=(70, 74, 80), outline=EDGE, width=2 * K)
    d.ellipse([P(112, hy - 8, ox), P(128, hy + 8, ox)], fill=PIN)
    text(d, (165, 300), 'sleeve', ox)
    text(d, (165, 372), 'muzzle', ox)
    text(d, (165, hy - 25), 'drum and hinge,', ox)
    text(d, (165, hy - 7), 'straight below', ox)
    text(d, (20, 590), 'The drop, the hinge, the drum and the tube', ox)
    text(d, (20, 608), 'all hang in one line under the forearm.', ox)
    im.resize((W1 + W2, H), Image.LANCZOS).save(out)


if __name__ == '__main__':
    main(sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 35.0)
