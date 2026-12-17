"""The GDO's infantry: the Peacekeeper (shield down and up), the Rocketman, the Field Engineer and the Drone Operator,
one module (art/kit/README.md).

Look: artifacts/art_director/style_guide.md > GDO; the concepts the user chose on 2026-12-16, artifacts/art_director/
previews/<unit>/concept.jpg (the Peacekeeper G7-O-PK3, the Rocketman G7-N-RM7, the Field Engineer G3-P-FE, the Drone
Operator G7-N-DO2). Briefs: artifacts/art_director/briefs/<unit>.md. Proportions: the block-outs those concepts were
painted over (art/studies/0005_infantry/figures_r2.py, figures_r3.py): ordinary humans 35 su to the top of the head,
the biped's proportions at scale 1.0. Front +X, the figure's left +Y, places in base su. The skeleton, the idle stance
and the run are the shared biped's (art/kit/biped.py).

The GDO look: hired operators in dark grey, gunmetal armour where they wear armour, and the player's colour as trims,
rims and bands that show from many angles (the user, 2026-12-16: "not enough player color", then no blue helmet, no
whole sleeves or vests): the Peacekeeper's pauldron trims and broad shield rim, the Rocketman's two launcher bands,
goggles lining and shoulder pads, the Field Engineer's toolbox lid and vest stripes (his concept has no shoulder
pads), the Drone Operator's shoulder pads and vest piping.
"""
import math

import bmesh
from mathutils import Euler, Matrix, Vector

from kit import biped, geo
from kit.biped import ANKLE_Z, ELBOW_DZ, HIP, KNEE_Z, PELVIS, SHOULDER, WRIST_DZ

U = geo.Units(1.0)
p, s_ = U.p, U.s

# MaxSpeed, su/s (the design docs). The Field Engineer and the Drone Operator are not in the numbers pass yet: their
# docs give "4 su/frame", the Peacekeeper's speed before it was set to 144 su/s ("Movement as the Peacekeeper").
SPEED = {'peacekeeper': 144, 'peacekeeper_shielded': 72, 'rocketman': 128, 'field_engineer': 144,
         'drone_operator': 144}


# ------------------------------------------------------------------------------------------------------ helpers

def frame(origin, rot=None):
    """A placement: turned by `rot` (Euler degrees, XYZ, or a 3x3 matrix), its origin at `origin` (base su)."""
    if rot is None:
        m = Matrix.Identity(4)
    elif isinstance(rot, Matrix):
        m = rot.to_4x4()
    else:
        m = Euler([math.radians(a) for a in rot]).to_matrix().to_4x4()
    m.translation = Vector(origin)
    return m


def bu(f):
    """A placement in base su as Blender units."""
    m = f.copy()
    m.translation = U.p(f.translation)
    return m


def at(f, local):
    """A local point (base su) of placement `f`, in base su."""
    return tuple(f @ Vector(local))


def put(objs, f):
    """Moves meshes built at a local origin (Blender units) to placement `f` (base su)."""
    m = bu(f)
    for o in objs:
        o.data.transform(m)
    return objs


def box(name, centre, size, mat, bevel=0.0, rot=None, taper=(1.0, 1.0), segs=2):
    """geo.rbox in base su, centred at `centre`."""
    return geo.rbox(name, p(centre), tuple(s_(v) for v in size), mat, bevel=s_(bevel), rot=rot, taper=taper,
                    segs=segs)


def ball(name, centre, radii, mat, rot=None, segs=16, rings=10):
    return geo.ellipsoid(name, p(centre), tuple(s_(v) for v in radii), mat, rot=rot, segs=segs, rings=rings)


def rod(name, a, b, ra, rb, mat, segs=12):
    return geo.limb(name, p(a), p(b), s_(ra), s_(rb), mat, segs=segs)


def rounded(points, r, n=4):
    """A polygon [(y, z), ...] with each corner rounded by an arc of radius r (or (r, ...) per corner)."""
    rs = r if isinstance(r, (list, tuple)) else [r] * len(points)
    out = []
    m = len(points)
    for i in range(m):
        a, b, c = Vector(points[i - 1]), Vector(points[i]), Vector(points[(i + 1) % m])
        if rs[i] <= 0:
            out.append(tuple(b))
            continue
        u, v = (a - b).normalized(), (c - b).normalized()
        half = math.acos(max(-1.0, min(1.0, u.dot(v)))) / 2
        d = rs[i] / math.tan(half)
        p0, p1 = b + u * d, b + v * d
        centre = b + (u + v).normalized() * (rs[i] / math.sin(half))
        a0 = math.atan2(*(p0 - centre).yx)
        a1 = math.atan2(*(p1 - centre).yx)
        da = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        for j in range(n + 1):
            t = a0 + da * j / n
            out.append((centre.x + rs[i] * math.cos(t), centre.y + rs[i] * math.sin(t)))
    return out


def slab(name, outline, depth, mat, f=None, x0=0.0):
    """A flat plate: the outline [(y, z), ...] (base su, in the plate's plane) extruded `depth` su along X, centred on
    x = x0; placed by `f` (base su). Flat shaded."""
    k = U.k
    bm = bmesh.new()
    front = [bm.verts.new(((x0 + depth / 2) * k, y * k, z * k)) for y, z in outline]
    back = [bm.verts.new(((x0 - depth / 2) * k, y * k, z * k)) for y, z in outline]
    bm.faces.new(front)
    bm.faces.new(list(reversed(back)))
    n = len(outline)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((back[i], back[j], front[j], front[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if f is not None:
        bmesh.ops.transform(bm, matrix=bu(f), verts=bm.verts)
    return geo._object(name, bm, mat, smooth=False)


def ring(name, radii, r, mat, f, segs=28, tsegs=8, flat=1.0):
    """A ring: a tube of radius r (su; `flat` times as thick along Z) round an ellipse of radii (rx, ry) in the XY
    plane of placement `f` (base su)."""
    k = U.k
    bm = bmesh.new()
    loops = []
    for i in range(segs):
        a = 2 * math.pi * i / segs
        c = Vector((radii[0] * math.cos(a), radii[1] * math.sin(a), 0.0))
        n = Vector((math.cos(a) / radii[0], math.sin(a) / radii[1], 0.0)).normalized()
        loops.append([bm.verts.new((c + r * math.cos(b) * n + r * flat * math.sin(b) * Vector((0, 0, 1))) * k)
                      for b in (2 * math.pi * j / tsegs for j in range(tsegs))])
    for i in range(segs):
        la, lb = loops[i], loops[(i + 1) % segs]
        for j in range(tsegs):
            bm.faces.new((la[j], la[(j + 1) % tsegs], lb[(j + 1) % tsegs], lb[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bmesh.ops.transform(bm, matrix=bu(f), verts=bm.verts)
    return geo._object(name, bm, mat)


def cylinder(name, f, r, length, mat, segs=16, r2=None):
    """A cylinder (a cone with r2) along the local X of placement `f`, from x = 0 to x = length."""
    return geo.limb(name, U.p(at(f, (0, 0, 0))), U.p(at(f, (length, 0, 0))), s_(r), s_(r if r2 is None else r2),
                    mat, segs=segs)


# ------------------------------------------------------------------------------------------------------ materials

def materials():
    return {
        'armour': geo.material('armour', '#726963', rough=0.4, metal=0.1),    # gunmetal plates, polished
        'suit': geo.material('suit', '#2e3135', rough=0.8),                    # the fitted suit, fatigues
        'dark': geo.material('dark', '#2a2d31', rough=0.6),                    # gloves, straps, belts, pouches
        'boot': geo.material('boot', '#26282c', rough=0.55),
        'gun': geo.material('gun', '#2c2f34', rough=0.45, metal=0.35),
        'visor': geo.material('visor', '#14191f', rough=0.12, metal=0.3),
        'glass': geo.material('glass', '#8a949c', rough=0.15, metal=0.3),
        'skin': geo.material('skin', '#c49a7c', rough=0.7),
        'fatigue': geo.material('fatigue', '#24262a', rough=0.85),             # the Rocketman's fatigues
        'vest': geo.material('vest', '#323438', rough=0.7),
        'helmet': geo.material('helmet', '#6f6a63', rough=0.45, metal=0.1),
        'tube': geo.material('tube', '#5a594b', rough=0.5, metal=0.2),         # the launcher, olive grey
        'coverall': geo.material('coverall', '#2e2d2c', rough=0.85),           # the Field Engineer's
        'workvest': geo.material('workvest', '#42403d', rough=0.7),
        'hardhat': geo.material('hardhat', '#4c4a47', rough=0.4, metal=0.1),
        'glove': geo.material('glove', '#7d6e5a', rough=0.75),
        'steel': geo.material('steel', '#8a8a88', rough=0.35, metal=0.6),
        'brass': geo.material('brass', '#a8874d', rough=0.35, metal=0.8),
        'box': geo.material('box', '#3b3d40', rough=0.55, metal=0.1),
        'latch': geo.material('latch', '#9a9da0', rough=0.35, metal=0.6),
        'lamp': geo.light_material('lamp', '#fff2d0'),
        'flame': geo.light_material('flame', '#ffb04a'),
        'drone': geo.material('drone', '#958f88', rough=0.4, metal=0.3),        # the Drone Operator's drone
        'hair': geo.material('hair', '#2b211b', rough=0.7),
        'do_suit': geo.material('do_suit', '#4a4a4b', rough=0.8),             # the Drone Operator's suit and vest
        'do_vest': geo.material('do_vest', '#8a857e', rough=0.38, metal=0.1),
        'team': geo.team_material(rough=0.4),
    }


# ------------------------------------------------------------------------------------------------------ the body

def side_rest(side):
    s = 1 if side == 'l' else -1
    x, sy, z = SHOULDER
    return s, (x, s * sy, z), (x, s * (sy + 0.3), z - ELBOW_DZ), (x, s * (sy + 0.4), z - ELBOW_DZ - WRIST_DZ)


def human(sk, M, k=1.0, legs='suit', boots='boot', trunk='suit', arms='suit', hands='dark', neck='suit',
          head='skin', woman=False):
    """A slim adult at rest (figures_r2.human's sizes), every mesh on its joint. `k` slims the body (not the head,
    hands or boots). Materials by region (keys of M; None leaves a region out, for a garment built over it)."""
    for side in 'lr':
        s, sh, el, wr = side_rest(side)
        y = s * HIP
        hip, knee, ankle = (PELVIS[0], y, PELVIS[2]), (PELVIS[0], y, KNEE_Z), (PELVIS[0], y, ANKLE_Z)
        if legs:
            sk.attach(rod(f'thigh_{side}', hip, knee, 1.6 * k, 1.15 * k, M[legs]), f'hip_{side}')
            sk.attach(ball(f'knee_{side}', (0.2, y, KNEE_Z), (1.15 * k, 1.15 * k, 1.2), M[legs]), f'knee_{side}')
            sk.attach(rod(f'shin_{side}', knee, (PELVIS[0], y, 3.8), 1.15 * k, 0.85 * k, M[legs]), f'knee_{side}')
        if boots:
            sk.attach(rod(f'boot_shaft_{side}', (0.15, y, 4.8), (0.15, y, 1.0), 1.05, 1.0, M[boots]),
                      f'ankle_{side}')
            sk.attach(box(f'boot_{side}', (1.25, y, 0.95), (4.9, 1.95, 1.9), M[boots], bevel=0.6, segs=3),
                      f'ankle_{side}')
        if arms:
            sk.attach(ball(f'delt_{side}', (0.1, s * 3.75 * k, 27.6), (1.25 * k, 1.2 * k, 1.35 * k), M[arms]),
                      f'shoulder_{side}')
            sk.attach(rod(f'upper_arm_{side}', sh, el, 1.0 * k, 0.83 * k, M[arms]), f'shoulder_{side}')
            sk.attach(ball(f'elbow_{side}', el, (0.85 * k,) * 3, M[arms]), f'elbow_{side}')
            sk.attach(rod(f'forearm_{side}', el, wr, 0.83 * k, 0.62 * k, M[arms]), f'elbow_{side}')
        if hands:
            sk.attach(ball(f'hand_{side}', (wr[0] + 0.05, wr[1], wr[2] - 0.85), (0.8, 0.62, 0.95), M[hands]),
                      f'wrist_{side}')
    if trunk:
        w = 0.93 if woman else 1.0
        kh = k * (1.06 if woman else 1.0)
        sk.attach(box('hips', (0.15, 0, 17.4), (3.9 * kh, 5.9 * kh, 3.6), M[legs or trunk], bevel=0.8, segs=3),
                  'pelvis')
        sk.attach(box('waist', (0.15, 0, 21.8), (3.4 * k, 5.3 * k * w, 6.4), M[trunk], bevel=0.8,
                      taper=(1.18, 1.3 / w ** 2), segs=3), 'spine')
        sk.attach(box('chest', (0.2, 0, 26.6), (4.0 * k, 6.9 * k, 3.6), M[trunk], bevel=1.0, taper=(0.92, 0.86),
                      segs=3), 'chest')
    if neck:
        sk.attach(rod('neck', (0.3, 0, 28.0), (0.4, 0, 30.6), 0.95 * k, 0.9 * k, M[neck]), 'neck')
    if head:
        sk.attach(ball('head', (0.4, 0, 32.4), (2.15, 1.75, 2.5), M[head], segs=20, rings=12), 'head')


def shoulder_pad(sk, M, side, centre, radii, tilt, shell=None, trim=0.0):
    """A rounded pad on the shoulder (on the chest, so it stays as the arm moves): a shell of `shell` (or player
    colour) and, with `trim` (su), a player-colour ring round its lower edge."""
    s = 1 if side == 'l' else -1
    f = frame((centre[0], s * centre[1], centre[2]), (s * -tilt, 0, 0))
    objs = [geo.ellipsoid(f'pad_{side}', Vector((0, 0, 0)), tuple(s_(v) for v in radii),
                          M[shell] if shell else M['team'], segs=20, rings=12)]
    put(objs, f)
    if trim:
        f2 = f @ frame((0, 0, -radii[2] * 0.42))
        objs.append(ring(f'pad_trim_{side}', (radii[0] * 0.93, radii[1] * 0.93), trim, M['team'], f2, flat=1.3))
    for o in objs:
        sk.attach(o, 'chest')
    return objs


# ------------------------------------------------------------------------------------------------- Peacekeeper

def peacekeeper_figure(sk, M):
    """Corporate private security: gunmetal plates over a dark suit, a closed helmet with a full dark visor, big
    shoulder plates with a thick player-colour trim (G7-O-PK3)."""
    A, D = M['armour'], M['dark']
    human(sk, M, 1.0, legs='suit', boots='boot', trunk='suit', arms='suit', hands='dark', neck='suit', head=None)
    for side in 'lr':
        s, sh, el, wr = side_rest(side)
        y = s * HIP
        # Legs: a plate down the front and one down the outside of each thigh, knee pads, shin guards.
        sk.attach(box(f'thigh_plate_{side}', (1.55, y + s * 0.15, 14.7), (0.8, 2.7, 5.4), A, bevel=0.35),
                  f'hip_{side}')
        sk.attach(box(f'thigh_side_{side}', (0.1, y + s * 1.45, 15.3), (2.7, 0.7, 4.6), A, bevel=0.3),
                  f'hip_{side}')
        sk.attach(ball(f'knee_pad_{side}', (1.25, y, 10.5), (0.9, 1.15, 1.35), A), f'knee_{side}')
        sk.attach(box(f'shin_guard_{side}', (1.1, y, 6.6), (0.8, 2.0, 5.6), A, bevel=0.35, taper=(1.0, 1.1)),
                  f'knee_{side}')
        sk.attach(box(f'toe_cap_{side}', (2.6, y, 1.45), (2.0, 1.9, 1.2), A, bevel=0.5), f'ankle_{side}')
        # Arms: armoured bracers and elbow pads.
        sk.attach(rod(f'bracer_{side}', el, wr, 0.95, 0.78, A), f'elbow_{side}')
        sk.attach(ball(f'elbow_pad_{side}', (el[0] - 0.2, el[1], el[2]), (0.95, 0.9, 0.95), A), f'elbow_{side}')
        # The shoulder plates: gunmetal shells, a thick player-colour trim round their lower edge.
        shoulder_pad(sk, M, side, (0.1, 4.2, 28.5), (2.05, 1.75, 1.35), 14, shell='armour', trim=0.62)
    # Trunk: chest and abdomen plates, a belt with pouches, the collar, a pack on the back.
    sk.attach(box('chest_plate', (0.35, 0, 25.7), (4.9, 7.0, 4.9), A, bevel=1.3, taper=(0.95, 0.9), segs=3), 'chest')
    sk.attach(box('abdomen_plate', (0.3, 0, 21.4), (4.3, 6.0, 3.8), A, bevel=0.9, taper=(1.08, 1.12), segs=3),
              'spine')
    sk.attach(box('belt', (0.2, 0, 18.9), (4.4, 6.3, 1.1), D, bevel=0.3), 'pelvis')
    for y in (-1.6, 1.6):
        sk.attach(box(f'pouch_{y}', (2.35, y, 18.2), (0.9, 1.2, 1.4), D, bevel=0.2), 'pelvis')
    sk.attach(rod('collar', (0.3, 0, 27.6), (0.35, 0, 29.3), 1.75, 1.45, A), 'chest')
    sk.attach(box('back_pack', (-2.75, 0, 24.3), (1.7, 4.3, 4.6), D, bevel=0.35), 'chest')
    # The closed helmet: a gunmetal shell, a full dark visor over the face, a chin guard.
    sk.attach(ball('helmet', (0.3, 0, 32.7), (2.45, 2.1, 2.45), A, segs=24, rings=14), 'head')
    sk.attach(ball('visor', (1.2, 0, 32.1), (1.85, 1.92, 1.55), M['visor'], segs=20, rings=10), 'head')
    sk.attach(ball('chin_guard', (1.2, 0, 30.45), (1.45, 1.5, 0.95), A), 'head')


def carbine(M, f, muzzle_point):
    """The Peacekeeper's gun: a compact, ergonomic bullpup carbine, a third longer than the block-out's (the user's
    pick, 2026-12-16: "a little more prominent", the same dark finish). Built along +X (muzzle forward), its grip
    down, the origin at the top of the grip; placed by `f` (base su). With `muzzle_point`, the empty `muzzle`."""
    k = U.k
    G = M['gun']
    parts = [
        ('butt', (-2.9, 0, 0.75), (1.6, 1.15, 2.3), 0.3),
        ('receiver', (0.6, 0, 0.9), (6.6, 1.2, 2.0), 0.3),
        ('handguard', (5.0, 0, 1.0), (2.6, 1.05, 1.5), 0.25),
        ('rail', (1.2, 0, 2.05), (6.4, 0.5, 0.3), 0.1),
        ('optic', (1.0, 0, 2.55), (2.2, 0.75, 0.85), 0.2),
        ('grip', (0.05, 0, -0.75), (0.85, 0.75, 1.8), 0.2),
        ('mag', (-1.7, 0, -0.55), (1.2, 0.8, 1.7), 0.15),
    ]
    objs = [geo.rbox(f'carbine_{n}', Vector(c) * k, tuple(s_(v) for v in size), G, bevel=s_(b))
            for n, c, size, b in parts]
    objs.append(geo.limb('carbine_barrel', Vector((6.2, 0, 1.05)) * k, Vector((8.3, 0, 1.05)) * k, s_(0.32),
                         s_(0.3), G, segs=10))
    put(objs, f)
    if muzzle_point:
        objs.append(geo.empty('muzzle', U.p(at(f, (8.4, 0, 1.05)))))
    return objs


SHIELD_W, SHIELD_H, SHIELD_RIM = 9.6, 18.0, 1.45


def riot_shield(M, f):
    """The riot shield (the same in both forms): a tall, round-cornered rectangle with a broad player-colour rim
    ("I like the outer rim of the shield being played color because that would be visible from many angles"), a
    dark face, a window near the top and a player-colour band across it just below (G7-O-PK3). Local frame: +X out
    of its face, +Y across, +Z up, the origin at its middle; placed by `f` (base su)."""
    w, h, r = SHIELD_W / 2, SHIELD_H / 2, SHIELD_RIM
    outer = rounded([(-w, -h), (w, -h), (w, h), (-w, h)], 1.5, 5)
    inner = rounded([(-w + r, -h + r), (w - r, -h + r), (w - r, h - r), (-w + r, h - r)], 0.8, 5)
    face = geo.material('shield_face', '#262c36', rough=0.35, metal=0.2)
    objs = [slab('shield_rim', outer, 0.75, M['team']), slab('shield_face', inner, 0.85, face)]
    # The window: its top 1.8 su below the shield's top, 3.6 wide, 4.4 tall; a dark frame round dark glass.
    wz = h - 1.8 - 2.2
    objs.append(slab('shield_window_frame', rounded([(-2.1, wz - 2.5), (2.1, wz - 2.5), (2.1, wz + 2.5),
                                                     (-2.1, wz + 2.5)], 0.5, 3), 0.95, M['dark']))
    objs.append(slab('shield_window', rounded([(-1.65, wz - 2.05), (1.65, wz - 2.05), (1.65, wz + 2.05),
                                               (-1.65, wz + 2.05)], 0.35, 3), 1.05, M['glass']))
    bz = wz - 2.2 - 1.6
    objs.append(slab('shield_band', [(-w + r * 0.5, bz - 0.7), (w - r * 0.5, bz - 0.7), (w - r * 0.5, bz + 0.7),
                                     (-w + r * 0.5, bz + 0.7)], 0.95, M['team']))
    # The grip behind it, where the hand holds it.
    objs.append(geo.rbox('shield_grip', Vector((-0.9, 0, 0.6)) * U.k, (s_(0.9), s_(0.6), s_(2.4)), M['dark'],
                         bevel=s_(0.2)))
    put(objs, f)
    return objs


def shield_frame(shielded):
    """Shield down (the concept's): at the left front, square to the front, leaning back a little, from mid-shin to
    the shoulder (figures_r2.py; turned square as the painting shows it). Shield up: raised square in front of the
    middle of the body, the window at eye level, its top above the helmet, so the two forms differ at a glance."""
    if shielded:
        return frame((6.4, -0.3, 27.5), Matrix.Rotation(math.radians(0), 3, 'Z') @
                     Matrix.Rotation(math.radians(-3), 3, 'Y'))
    return frame((7.2, 3.6, 20.4), Matrix.Rotation(math.radians(0), 3, 'Z') @
                 Matrix.Rotation(math.radians(-6), 3, 'Y'))


def carbine_frame(shielded):
    """The carbine in the right hand: level at the waist, pointing forward (the concept); shield up, lowered along
    the right thigh, the muzzle down and forward (it cannot fire)."""
    if shielded:
        return frame((4.0, -3.6, 20.2), Matrix.Rotation(math.radians(38), 3, 'Y'))
    return frame((5.5, -2.85, 23.4))


def hold_peacekeeper(shielded):
    gf, sf = carbine_frame(shielded), shield_frame(shielded)
    grip_r = at(gf, (0.05, 0, -0.9))
    grip_l = at(sf, (-1.0, 0, 0.6))
    return {'r': (grip_r, (-6.0, -9.0, 19.0)), 'l': (grip_l, (-3.0, 10.0, 18.0))}


# --------------------------------------------------------------------------------------------------- Rocketman

RM_K = 0.92      # slimmer than the Peacekeeper: "mostly lacking combat armor" (the user, 2026-12-16)


def rocketman_figure(sk, M):
    """A demolitions specialist rather than a soldier: no plates, dark fatigues with cargo pockets, a tactical vest
    with pouches, a light helmet with goggles lined in player colour, player-colour shoulder pads, laced boots, and a
    pack with two spare missiles standing up behind the shoulders (G7-N-RM7; figures_r2.rocketman)."""
    k = RM_K
    F, V, D = M['fatigue'], M['vest'], M['dark']
    human(sk, M, k, legs='fatigue', boots='boot', trunk='fatigue', arms='fatigue', hands='dark', neck='skin',
          head='skin')
    for side in 'lr':
        s = 1 if side == 'l' else -1
        y = s * HIP
        sk.attach(box(f'cargo_{side}', (0.25, y + s * 1.35, 13.6), (2.3, 0.8, 2.7), F, bevel=0.35), f'hip_{side}')
        sk.attach(box(f'boot_lace_{side}', (1.0, y, 3.6), (1.3, 1.7, 2.2), M['boot'], bevel=0.4), f'ankle_{side}')
        shoulder_pad(sk, M, side, (0.1, 3.75, 28.25), (1.75, 1.4, 1.05), 10)
    # The tactical vest over the chest and upper belly, pouches across its front, a belt.
    sk.attach(box('vest', (0.25, 0, 23.9), (4.3, 6.2, 6.6), V, bevel=1.0, taper=(0.97, 0.92), segs=3), 'chest')
    for y in (-1.55, 0.0, 1.55):
        sk.attach(box(f'pouch_{y}', (2.45, y, 21.7), (0.9, 1.25, 1.6), D, bevel=0.2), 'chest')
    for y in (-2.6, 2.6):
        sk.attach(box(f'side_pouch_{y}', (0.6, y * 1.05, 18.0), (1.4, 0.8, 1.5), D, bevel=0.2), 'pelvis')
    sk.attach(box('belt', (0.15, 0, 18.7), (3.9, 5.7, 0.9), D, bevel=0.25), 'pelvis')
    # The light helmet: a shell over the top and back of the head, a dark strap round it, the goggles on its brow
    # (dark lenses in a player-colour frame: "a blue lining on his goggles").
    sk.attach(ball('helmet', (0.2, 0, 33.35), (2.45, 2.1, 1.85), M['helmet'], segs=24, rings=12), 'head')
    sk.attach(ring('helmet_strap', (2.42, 2.08), 0.22, D, frame((0.2, 0, 32.95))), 'head')
    sk.attach(box('goggles', (2.35, 0, 33.05), (0.8, 3.0, 1.05), M['team'], bevel=0.35, segs=3), 'head')
    for y in (-0.7, 0.7):
        sk.attach(ball(f'goggle_lens_{y}', (2.72, y, 33.05), (0.32, 0.55, 0.38), M['glass']), 'head')
    # The pack, two spare missiles standing in it behind the shoulders, their dark noses above.
    sk.attach(box('pack', (-3.0, 0, 22.4), (2.2, 4.6, 6.0), D, bevel=0.4), 'chest')
    for y in (-1.15, 1.15):
        sk.attach(rod(f'spare_{y}', (-3.45, y, 22.0), (-3.45, y, 29.6), 0.85, 0.85, M['tube']), 'chest')
        sk.attach(rod(f'spare_nose_{y}', (-3.45, y, 29.6), (-3.45, y, 31.6), 0.85, 0.15, D), 'chest')


# The launcher on the right shoulder, level and pointing forward (figures_r2.rocketman), 23.5 su from the rear flare
# to the mouth; the two wide bands where G7-N-RM7 paints them: a tenth to three tenths from the back and two thirds to
# nine tenths along.
LAUNCHER = frame((-8.8, -3.35, 30.45))
L_LEN = 23.5


def launcher(M, f):
    """The launcher, the same tube front to back: built along +X from its rear (x = 0), placed by `f`; the empty
    `muzzle` at its mouth."""
    T, D, B = M['tube'], M['dark'], M['team']

    def seg(name, x0, x1, r0, r1, mat, segs=20):
        return cylinder(name, f @ frame((x0, 0, 0)), r0, x1 - x0, mat, segs=segs, r2=r1)
    objs = [
        seg('launcher_flare', 0.0, 2.2, 1.55, 1.3, D),
        seg('launcher_band_rear', 2.2, 6.8, 1.3, 1.3, B),
        seg('launcher_tube', 6.8, 15.5, 1.2, 1.2, T),
        seg('launcher_band_front', 15.5, 20.7, 1.3, 1.3, B),
        seg('launcher_mouth', 20.7, L_LEN, 1.4, 1.5, D),
    ]
    sight = f @ frame((12.2, 1.6, 0.55))
    objs.append(geo.rbox('launcher_sight', U.p(sight.translation), (s_(2.6), s_(1.0), s_(1.4)), D, bevel=s_(0.25)))
    for name, x, length in (('launcher_grip', 12.4, 1.9), ('launcher_fore_grip', 15.0, 1.6)):
        objs.append(rod(name, at(f, (x, 0, -1.2)), at(f, (x - 0.2, 0, -1.2 - length)), 0.42, 0.45, D))
    objs.append(geo.empty('muzzle', U.p(at(f, (L_LEN + 0.1, 0, 0)))))
    return objs


HOLD_ROCKETMAN = {   # the hands' middles on the grips, the elbows' poles
    'r': (at(LAUNCHER, (12.3, 0, -2.2)), (-5.0, -9.0, 20.0)),
    'l': (at(LAUNCHER, (14.9, 0, -2.0)), (3.0, 7.0, 17.0)),
}


# ---------------------------------------------------------------------------------------------- Field Engineer

FE_K = 0.97


def field_engineer_figure(sk, M):
    """Repairs and builds, carries no weapon: dark coveralls, a work vest with two player-colour stripes, a hard hat
    with a lamp and ear defenders, bulky work gloves, a gas bottle on a pack on his back with a hose to the repair torch
    in his right hand (G3-P-FE; figures_r3.field_engineer). No shoulder pads: the concept has none."""
    k = FE_K
    C, V, D = M['coverall'], M['workvest'], M['dark']
    human(sk, M, k, legs='coverall', boots='boot', trunk='coverall', arms='coverall', hands='glove', neck='skin',
          head='skin')
    for side in 'lr':
        s = 1 if side == 'l' else -1
        y = s * HIP
        sk.attach(box(f'knee_patch_{side}', (1.2, y, 10.4), (0.6, 1.9, 2.2), C, bevel=0.25), f'knee_{side}')
        _, _, _, wr = side_rest(side)
        sk.attach(rod(f'glove_cuff_{side}', (wr[0], wr[1], wr[2] + 0.6), (wr[0], wr[1], wr[2] - 0.3), 0.85, 0.85,
                      M['glove']), f'wrist_{side}')
    # The work vest, two player-colour stripes round it ("the toolbox and vest stripes").
    sk.attach(box('vest', (0.2, 0, 23.5), (4.4, 6.6, 6.6), V, bevel=1.0, taper=(0.97, 0.93), segs=3), 'chest')
    for z in (22.5, 24.75):
        sk.attach(box(f'stripe_{z}', (0.2, 0, z), (4.62, 6.86, 0.95), M['team'], bevel=0.3,
                      taper=(0.995, 0.99)), 'chest')
    sk.attach(box('tool_belt', (0.15, 0, 18.5), (4.1, 6.1, 1.1), D, bevel=0.3), 'pelvis')
    for y in (-1.8, 1.8):
        sk.attach(box(f'pouch_{y}', (2.2, y, 17.8), (1.0, 1.3, 1.7), D, bevel=0.2), 'pelvis')
    sk.attach(box('holster_pouch', (0.4, 3.35, 17.4), (1.6, 0.9, 2.4), D, bevel=0.25), 'pelvis')
    # The hard hat: a shell, a brim all round, the lamp on its front (a fixed warm light that lights nothing), ear
    # defenders.
    sk.attach(ball('hardhat', (0.25, 0, 33.55), (2.4, 2.1, 1.65), M['hardhat'], segs=24, rings=12), 'head')
    sk.attach(ball('brim', (0.45, 0, 32.95), (2.95, 2.55, 0.24), M['hardhat'], segs=24, rings=6), 'head')
    sk.attach(ball('lamp_housing', (2.45, 0, 33.6), (0.5, 0.75, 0.68), D, segs=12, rings=8), 'head')
    sk.attach(ball('lamp', (2.85, 0, 33.6), (0.28, 0.6, 0.55), M['lamp'], segs=12, rings=8), 'head')
    for s in (1, -1):
        sk.attach(ball(f'ear_defender_{s}', (0.25, s * 1.95, 32.0), (0.8, 0.55, 0.95), D), 'head')
    # The pack on the back, the gas bottle on its right with a valve and gauge on top.
    sk.attach(box('pack', (-2.75, 0, 22.6), (1.7, 4.4, 6.0), D, bevel=0.45), 'chest')
    sk.attach(rod('bottle', (-3.9, -1.25, 19.6), (-3.9, -1.25, 27.6), 1.1, 1.1, M['steel']), 'chest')
    sk.attach(ball('bottle_top', (-3.9, -1.25, 27.6), (1.1, 1.1, 0.7), M['steel']), 'chest')
    sk.attach(rod('bottle_valve', (-3.9, -1.25, 28.2), (-3.9, -1.25, 29.2), 0.35, 0.35, M['brass']), 'chest')
    sk.attach(ball('bottle_gauge', (-3.9, -1.85, 29.1), (0.45, 0.2, 0.45), M['latch']), 'chest')
    # The hose from the valve, down the right side of the back and round to the torch's tail in the right hand.
    hose = [(-3.9, -1.5, 29.0), (-4.3, -2.6, 27.0), (-3.6, -4.2, 22.5), (-2.4, -5.0, 18.0), (-1.2, -5.2, 15.4),
            (0.3, -4.9, 15.0), TORCH_TAIL]
    sk.attach(geo.tube('hose', [p(q) for q in hose], s_(0.33), s_(0.33), D, segs=8), 'chest')


# The torch in the right hand, low by the thigh, pointing forward and down; its tail, where the hose joins, behind the
# hand. Local frame: +X along the torch to the nozzle, the origin at the middle of the grip.
TORCH = frame((2.1, -4.15, 17.2), Matrix.Rotation(math.radians(-8), 3, 'Z') @
              Matrix.Rotation(math.radians(32), 3, 'Y'))
TORCH_TAIL = at(TORCH, (-1.9, 0, 0))


def torch(M):
    St, B = M['steel'], M['brass']
    objs = [
        rod('torch_grip', at(TORCH, (-1.9, 0, 0)), at(TORCH, (1.3, 0, 0)), 0.45, 0.42, St),
        rod('torch_neck', at(TORCH, (1.3, 0, 0)), at(TORCH, (3.7, 0, 0.1)), 0.24, 0.22, B),
        rod('torch_tip', at(TORCH, (3.7, 0, 0.1)), at(TORCH, (4.5, 0, -0.6)), 0.22, 0.18, B),
        ball('torch_valve', at(TORCH, (-1.0, 0, 0.5)), (0.28, 0.28, 0.28), B),
        ball('torch_flame', at(TORCH, (4.75, 0, -0.85)), (0.3, 0.3, 0.3), M['flame']),
    ]
    return objs


# The toolbox on his left shoulder, carried with his left hand (the user, 2026-12-16: "a little bigger", on his
# shoulder, carried with one hand; G3-P-FE paints it on the left shoulder, bigger than round 3's block-out): its
# long side front to back, its front end turned 20 degrees outward (so it shows long from the front right, as
# painted), leaning a little away from the head. Local frame: +X its length, +Z up, the origin at the middle of its
# bottom.
BOX_L, BOX_W, BOX_H, LID_H = 8.4, 3.7, 4.4, 2.0
TOOLBOX = frame((0.6, 4.75, 28.6), Matrix.Rotation(math.radians(20), 3, 'Z') @
                Matrix.Rotation(math.radians(-12), 3, 'X'))


def toolbox(M):
    """The toolbox: a dark body, a player-colour lid (the upper half), a handle on top, latches at the seam."""
    T = M['team']
    l, w, h, lid = BOX_L, BOX_W, BOX_H, LID_H
    body_h = h - lid
    objs = [
        geo.rbox('toolbox_body', Vector((0, 0, body_h / 2)) * U.k, (s_(l), s_(w), s_(body_h)), M['box'],
                 bevel=s_(0.3)),
        geo.rbox('toolbox_lid', Vector((0, 0, body_h + lid / 2)) * U.k, (s_(l + 0.1), s_(w + 0.1), s_(lid)), T,
                 bevel=s_(0.35)),
        geo.rbox('toolbox_handle', Vector((0, 0, h + 0.55)) * U.k, (s_(3.4), s_(0.55), s_(0.4)), M['dark'],
                 bevel=s_(0.12)),
    ]
    for x in (-1.5, 1.5):
        objs.append(geo.rbox(f'toolbox_post_{x}', Vector((x, 0, h + 0.2)) * U.k, (s_(0.5), s_(0.5), s_(0.6)),
                             M['dark']))
    for x in (-2.4, 2.4):
        for y in (-1, 1):
            objs.append(geo.rbox(f'toolbox_latch_{x}_{y}', Vector((x, y * (w / 2 + 0.05), body_h)) * U.k,
                                 (s_(0.7), s_(0.3), s_(0.9)), M['latch'], bevel=s_(0.08)))
    put(objs, TOOLBOX)
    return objs


HOLD_FIELD_ENGINEER = {
    'r': (at(TORCH, (0.0, 0, 0.1)), (-7.0, -6.0, 23.0)),
    'l': (at(TOOLBOX, (2.4, BOX_W / 2 + 0.75, 2.6)), (1.0, 10.0, 22.0)),
}


# ---------------------------------------------------------------------------------------------- Drone Operator

DO_K = 0.9      # a woman (the user, 2026-12-16: "Lets make the drone operator a woman"): slimmer, a narrower waist


def drone_operator_figure(sk, M):
    """She carries one explosive drone, launches it and flies it; no weapon (drone_operator.md). A light grey armour
    vest with player-colour piping and a player-colour edge on the groin flap, player-colour shoulder pads, a mid-grey
    suit with light grey knee pads, a light grey helmet, a clear visor band over the eyes, a ponytail, the controller
    in both hands, the folded drone upright on her back, its four rotor guards standing out past her shoulders and
    hips (G7-N-DO2, lighter than the Peacekeeper as painted; figures_r3.drone_operator)."""
    k = DO_K
    A, D, T = M['do_vest'], M['dark'], M['team']
    human(sk, M, k, legs='do_suit', boots='boot', trunk='do_suit', arms='do_suit', hands='dark', neck='skin',
          head='skin', woman=True)
    for side in 'lr':
        s = 1 if side == 'l' else -1
        y = s * HIP
        sk.attach(ball(f'knee_pad_{side}', (1.2, y, 10.5), (0.85, 1.05, 1.25), A), f'knee_{side}')
        sk.attach(box(f'cargo_{side}', (0.25, y + s * 1.3, 13.8), (2.2, 0.75, 2.6), M['do_suit'], bevel=0.35),
                  f'hip_{side}')
        shoulder_pad(sk, M, side, (0.1, 3.75, 28.2), (1.95, 1.55, 1.15), 12)
    # The armour vest: a chest piece and a belly piece, player-colour piping round their edges, up the front, round
    # the collar.
    sk.attach(box('vest_chest', (0.3, 0, 25.1), (4.4, 6.1, 4.8), A, bevel=1.1, taper=(0.95, 0.88), segs=3), 'chest')
    sk.attach(box('vest_belly', (0.3, 0, 21.2), (3.9, 5.3, 3.4), A, bevel=0.8, taper=(1.08, 1.12), segs=3), 'spine')
    sk.attach(ring('piping_chest', (2.27, 3.08), 0.34, T, frame((0.3, 0, 22.85))), 'chest')
    sk.attach(ring('piping_belly', (2.0, 2.7), 0.34, T, frame((0.3, 0, 19.6))), 'spine')
    sk.attach(ring('piping_collar', (1.35, 1.45), 0.34, T, frame((0.35, 0, 27.55))), 'chest')
    for y in (-0.8, 0.8):
        sk.attach(box(f'piping_front_{y}', (2.5, y, 24.9), (0.4, 0.6, 4.2), T, bevel=0.15, rot=(0, -9, 0)),
                  'chest')
    # The flap over the groin, hung from the belt, its edge in player colour (the painting's blue V).
    flap = frame((2.25, 0, 16.9), (0, -6, 0))
    outer = [(-1.35, 1.5), (1.35, 1.5), (1.15, -0.5), (0, -1.75), (-1.15, -0.5)]
    sk.attach(slab('flap_edge', outer, 0.5, T, flap), 'pelvis')
    sk.attach(slab('flap', [(y * 0.72, z * 0.72 + 0.2) for y, z in outer], 0.62, A, flap), 'pelvis')
    sk.attach(box('belt', (0.2, 0, 18.7), (3.9, 5.7, 0.9), D, bevel=0.25), 'pelvis')
    # The helmet, a clear visor band over the eyes, the ponytail out under its back.
    sk.attach(ball('helmet', (0.25, 0, 33.4), (2.45, 2.1, 1.95), A, segs=24, rings=12), 'head')
    sk.attach(box('visor_band', (2.35, 0, 32.15), (0.6, 3.3, 0.8), M['glass'], bevel=0.25, rot=(0, -12, 0)), 'head')
    pony = [(-1.6, 0, 32.4), (-2.5, 0, 31.4), (-2.85, 0, 29.6), (-2.7, 0, 27.6)]
    sk.attach(geo.tube('ponytail', [p(q) for q in pony], s_(0.6), s_(0.28), M['hair'], segs=8), 'head')


# The controller in both hands at the chest, tilted toward her face. Local frame: +Y across, +Z out of its face.
CONTROLLER = frame((4.1, -0.2, 22.6), Matrix.Rotation(math.radians(-50), 3, 'Y'))


def controller(M):
    objs = [geo.rbox('controller', Vector((0, 0, 0)) * U.k, (s_(1.8), s_(3.9), s_(0.75)), M['gun'], bevel=s_(0.3)),
            geo.rbox('controller_screen', Vector((0.15, 0, 0.36)) * U.k, (s_(1.0), s_(1.8), s_(0.1)), M['glass'],
                     bevel=s_(0.05))]
    for y in (-1.6, 1.6):
        objs.append(geo.limb(f'controller_antenna_{y}', Vector((-0.6, y, 0.3)) * U.k, Vector((-0.9, y, 2.3)) * U.k,
                             s_(0.14), s_(0.12), M['dark'], segs=6))
    put(objs, CONTROLLER)
    return objs


def stowed_drone(sk, M):
    """The folded drone upright on its carrier frame on her back (not the flying Drone, its own asset): a light grey
    body, a player-colour strap round it, four arms to round rotor guards (a light rim, a hub, a blade) standing out
    past the shoulders and the hips."""
    G, D, T = M['drone'], M['dark'], M['team']
    sk.attach(box('drone_frame', (-2.85, 0, 23.8), (1.0, 4.0, 7.6), D, bevel=0.3), 'chest')
    sk.attach(box('drone_body', (-4.6, 0, 25.4), (2.6, 3.6, 10.6), G, bevel=0.9, segs=3), 'chest')
    sk.attach(box('drone_strap', (-4.0, 0, 25.4), (3.9, 3.85, 1.3), T, bevel=0.3), 'chest')
    for s in (1, -1):
        for name, z0, z1 in (('top', 29.0, 32.6), ('bottom', 22.0, 19.0)):
            c = (-4.8, s * 4.9, z1)
            sk.attach(rod(f'drone_arm_{name}_{s}', (-4.6, s * 1.6, z0), c, 0.42, 0.42, G), 'chest')
            sk.attach(ring(f'rotor_guard_{name}_{s}', (2.45, 2.45), 0.36, G, frame(c), flat=1.4), 'chest')
            sk.attach(rod(f'rotor_hub_{name}_{s}', (c[0], c[1], c[2] - 0.35), (c[0], c[1], c[2] + 0.45), 0.42, 0.32,
                          D), 'chest')
            sk.attach(box(f'rotor_blade_{name}_{s}', (c[0], c[1], c[2] + 0.35), (4.1, 0.45, 0.14), D,
                          rot=(0, 0, 35 * s)), 'chest')


HOLD_DRONE_OPERATOR = {
    'r': (at(CONTROLLER, (0.25, -1.75, -0.2)), (-3.0, -9.0, 19.0)),
    'l': (at(CONTROLLER, (0.25, 1.75, -0.2)), (-3.0, 9.0, 19.0)),
}


# ------------------------------------------------------------------------------------------------------ build

REACH = 0.85     # the hand's middle past the wrist, along the forearm (human: the hand mesh)


def wrist_place(side, hand, pole):
    """The wrist place (base su) that puts the hand's middle at `hand` at the idle, the elbow bending toward `pole`:
    the rig's two-bone IK (rig.Skeleton.ik) solved from the idle's shoulder, a few times over, since the hand hangs
    along the forearm the IK chooses."""
    s = 1 if side == 'l' else -1
    S = Vector((SHOULDER[0], s * SHOULDER[1], SHOULDER[2] - biped.PELVIS_DROP))
    l1 = math.hypot(0.3, ELBOW_DZ)
    l2 = math.hypot(0.1, WRIST_DZ)
    H, P = Vector(hand), Vector(pole)
    W = H.copy()
    for _ in range(6):
        d = W - S
        dist = min(max(d.length, 1e-6), (l1 + l2) * 0.9999)
        u = d.normalized()
        w = P - S
        w = (w - w.dot(u) * u).normalized()
        cos_a = max(-1.0, min(1.0, (l1 * l1 + dist * dist - l2 * l2) / (2 * l1 * dist)))
        E = S + l1 * (cos_a * u + math.sqrt(1 - cos_a * cos_a) * w)
        W = H - REACH * (W - E).normalized()
    return tuple(W)


def hand_holds(holds):
    """{side: (hand's middle, elbow pole)} to the biped's {side: (wrist place, elbow pole)}."""
    return {side: (wrist_place(side, hand, pole), pole) for side, (hand, pole) in holds.items()}


def build(kind):
    """The model for one kind: `Asset` with the one part `body`. Timeline frame 1 is the idle; frames 2 to 9 the move
    (asset.toml)."""
    asset = geo.empty('Asset')
    body = geo.empty('body', parent=asset)
    M = materials()
    sk, hold, attach, chest_turn = BUILDERS[kind](body, M)
    biped.animate(sk, U, hold, chest_turn, attach=attach, speed=SPEED[kind])
    return asset


def _peacekeeper(shielded):
    def builder(body, M):
        sk = biped.skeleton(body, U)
        peacekeeper_figure(sk, M)

        def attach():
            for o in carbine(M, carbine_frame(shielded), muzzle_point=not shielded):
                sk.attach_posed(o, 'wrist_r')
            for o in riot_shield(M, shield_frame(shielded)):
                sk.attach_posed(o, 'wrist_l')
        return sk, hand_holds(hold_peacekeeper(shielded)), attach, 0.0
    return builder


def _rocketman(body, M):
    sk = biped.skeleton(body, U)
    rocketman_figure(sk, M)

    def attach():
        for o in launcher(M, LAUNCHER):
            sk.attach_posed(o, 'chest')
    return sk, hand_holds(HOLD_ROCKETMAN), attach, 0.0


def _field_engineer(body, M):
    sk = biped.skeleton(body, U)
    field_engineer_figure(sk, M)

    def attach():
        for o in torch(M):
            sk.attach_posed(o, 'wrist_r')
        for o in toolbox(M):
            sk.attach_posed(o, 'chest')
    return sk, hand_holds(HOLD_FIELD_ENGINEER), attach, 0.0


def _drone_operator(body, M):
    sk = biped.skeleton(body, U)
    drone_operator_figure(sk, M)
    stowed_drone(sk, M)

    def attach():
        for o in controller(M):
            sk.attach_posed(o, 'wrist_r')
    return sk, hand_holds(HOLD_DRONE_OPERATOR), attach, 0.0


BUILDERS = {
    'drone_operator': _drone_operator,
    'field_engineer': _field_engineer,
    'peacekeeper': _peacekeeper(False),
    'peacekeeper_shielded': _peacekeeper(True),
    'rocketman': _rocketman,
}
