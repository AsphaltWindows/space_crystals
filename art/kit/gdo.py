"""The GDO's infantry: the Peacekeeper (shield down and up), the Rocketman, the Field Engineer and the Drone Operator,
one module (art/kit/README.md).

Look: artifacts/art_director/style_guide.md > GDO; the concepts the user chose on 2026-12-16, artifacts/art_director/
previews/<unit>/concept.jpg (the Peacekeeper G7-O-PK3, the Rocketman G7-N-RM7, the Field Engineer G3-P-FE, the Drone
Operator G7-N-DO2). Briefs: artifacts/art_director/briefs/<unit>.md. Ordinary humans 35 su to the top of the head (the
paintings draw them about a third taller: their proportions are kept, not their size). Front +X, the figure's left +Y,
places in base su. The skeleton and the run are the shared biped's (art/kit/biped.py); the idle stance is the GDO's
own (`stance`: the paintings stand the feet closer than the biped's).

The fidelity pass (2026-12-17): the bodies follow the paintings part by part: solid soldiers in armour, padding and
fitted cargo trousers bloused over tall laced boots (lofted limbs and trunks, gloved fists), faces under the open
helmets, the Peacekeeper's closed helmet with its dark visor and his glossy segmented gunmetal plates over arms, chest
and legs, and the gear at the paintings' size and place. The critical round 2 matched the paintings' value structure
at the close-up (charcoal cloth with lit planes, gunmetal bright on its lit planes, the webbing lighter than the
fatigues), slimmed the trousers to the paintings' and gave the boots soles, toes, collars and laces. Round 3 kept the
cloth plain (the only folds are the painted ones: the bloused hems and the cuffs), took the knee pads off the trousers
that the paintings draw plain, and brought the Rocketman's pads and spare rockets, the Field Engineer's torch, gloves
and hard hat and the Peacekeeper's bracers to their paintings.

The GDO look: hired operators in dark grey, gunmetal armour where they wear armour, and the player's colour as trims,
rims and bands that show from many angles (the user, 2026-12-16: "not enough player color", then no blue helmet, no
whole sleeves or vests): the Peacekeeper's pauldron trims and broad shield rim, the Rocketman's two launcher bands,
goggles lining and shoulder pads, the Field Engineer's toolbox and vest stripes (his concept has no shoulder pads), the
Drone Operator's shoulder pads and vest piping.
"""
import math

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

from kit import biped, geo
from kit.biped import ELBOW_DZ, HIP, SHOULDER, WRIST_DZ

U = geo.Units(1.0)
p, s_ = U.p, U.s
X, Y, Z = Vector((1.0, 0.0, 0.0)), Vector((0.0, 1.0, 0.0)), Vector((0.0, 0.0, 1.0))

# MaxSpeed, su/s (the design docs). The Field Engineer and the Drone Operator are not in the numbers pass yet: their
# docs give "4 su/frame", the Peacekeeper's speed before it was set to 144 su/s ("Movement as the Peacekeeper"); A0005.
SPEED = {'peacekeeper': 144, 'peacekeeper_shielded': 72, 'rocketman': 128, 'field_engineer': 144,
         'drone_operator': 144}


# ------------------------------------------------------------------------------------------------------ placements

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


def rz(deg):
    return Matrix.Rotation(math.radians(deg), 3, 'Z')


def ry(deg):
    return Matrix.Rotation(math.radians(deg), 3, 'Y')


def rx(deg):
    return Matrix.Rotation(math.radians(deg), 3, 'X')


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


# ------------------------------------------------------------------------------------------------------ shapes

def box(name, centre, size, mat, bevel=0.0, rot=None, taper=(1.0, 1.0), segs=2):
    """geo.rbox in base su, centred at `centre`."""
    return geo.rbox(name, p(centre), tuple(s_(v) for v in size), mat, bevel=s_(bevel), rot=rot, taper=taper,
                    segs=segs)


def ball(name, centre, radii, mat, rot=None, segs=16, rings=10):
    return geo.ellipsoid(name, p(centre), tuple(s_(v) for v in radii), mat, rot=rot, segs=segs, rings=rings)


def rod(name, a, b, ra, rb, mat, segs=12):
    return geo.limb(name, p(a), p(b), s_(ra), s_(rb), mat, segs=segs)


def tube(name, pts, r0, r1, mat, segs=10, flat=1.0, up=(0.0, 0.0, 1.0)):
    return geo.tube(name, [p(q) for q in pts], s_(r0), s_(r1), mat, segs=segs, flat=flat, up=up)


def _obj(name, bm, mat, smooth=True, sharp=None):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for poly in me.polygons:
        poly.use_smooth = smooth
    if smooth and sharp:
        me.set_sharp_from_angle(angle=math.radians(sharp))
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def arc_pts(c, f, s, rf, rb, rl, rr, n, pw=2.0, a0=0.0, a1=360.0):
    """Points round centre c (base su) in the plane of unit vectors f (front) and s (left): a superellipse of exponent
    pw, radius rf toward +f, rb toward -f, rl toward +s, rr toward -s, from angle a0 to a1 (degrees from +f toward +s):
    n points round a whole turn, n + 1 along an arc."""
    whole = abs(a1 - a0) >= 360.0 - 1e-6
    out = []
    for i in range(n if whole else n + 1):
        t = math.radians(a0 + (a1 - a0) * i / n)
        ct, st = math.cos(t), math.sin(t)
        cx = math.copysign(abs(ct) ** (2.0 / pw), ct)
        cy = math.copysign(abs(st) ** (2.0 / pw), st)
        out.append(Vector(c) + Vector(f) * (cx * (rf if ct >= 0 else rb)) + Vector(s) * (cy * (rl if st >= 0 else rr)))
    return out


def loft(name, rings, mat, caps='fan', smooth=True, sharp=None, wrap=False):
    """A surface through successive rings (lists of base-su points, all the same length, each a loop). caps: 'fan'
    closes each end ring with a fan to its middle; 'band' closes the ends of a plate whose rings are an outer arc and
    the inner arc back (`plate`, `dome`); None leaves them open. wrap joins the last ring to the first."""
    bm = bmesh.new()
    vs = [[bm.verts.new(U.p(q)) for q in r] for r in rings]
    n = len(rings[0])
    pairs = list(zip(vs, vs[1:])) + ([(vs[-1], vs[0])] if wrap else [])
    for ra, rb in pairs:
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((ra[i], ra[j], rb[j], rb[i]))
    if not wrap and caps == 'fan':
        for ring in (vs[0], vs[-1]):
            c = bm.verts.new(sum((v.co for v in ring), Vector()) / n)
            for i in range(n):
                bm.faces.new((ring[i], ring[(i + 1) % n], c))
    elif not wrap and caps == 'band':
        h = n // 2
        for ring in (vs[0], vs[-1]):
            for i in range(h - 1):
                bm.faces.new((ring[i], ring[i + 1], ring[n - 2 - i], ring[n - 1 - i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return _obj(name, bm, mat, smooth, sharp)


def bone(A, B, front=(1.0, 0.0, 0.0)):
    """A limb's frame from A to B: its unit direction d, its front f (the given front made square to d), its left s."""
    A, B = Vector(A), Vector(B)
    d = (B - A).normalized()
    f = Vector(front)
    f = (f - f.dot(d) * d).normalized()
    return A, B, d, f, f.cross(d)


def limb(name, A, B, rows, mat, side=None, n=18, pw=2.0, front=(1.0, 0.0, 0.0), caps='fan', sharp=None):
    """A limb along A→B through sections rows (t, rf, rb, r_out, r_in[, df, d_out]): centred at A + t (B - A) moved df
    to the front and d_out outward, radius rf to the front, rb to the back, r_out outward, r_in inward. Outward is the
    side's ('l' +Y, 'r' -Y; None as 'l'), for a limb pointing down."""
    A, B, d, f, s = bone(A, B, front)
    L = (B - A).length
    sg = -1.0 if side == 'r' else 1.0
    rings = []
    for row in rows:
        t, rf, rb, ro, ri = row[:5]
        df, do = row[5:7] if len(row) > 5 else (0.0, 0.0)
        rl, rr = (ro, ri) if sg > 0 else (ri, ro)
        rings.append(arc_pts(A + d * (t * L) + f * df + s * (sg * do), f, s, rf, rb, rl, rr, n, pw))
    return loft(name, rings, mat, caps, sharp=sharp)


def plate(name, A, B, rows, arc, mat, side=None, n=10, pw=2.0, front=(1.0, 0.0, 0.0), sharp=40):
    """A curved plate round A→B: rows (t, rf, rb, r_out, r_in, thick[, df, d_out]) as `limb`'s, over the arc (a0, a1),
    degrees from the front toward the outside (the right side mirrored)."""
    A, B, d, f, s = bone(A, B, front)
    L = (B - A).length
    sg = -1.0 if side == 'r' else 1.0
    a0, a1 = (arc[0], arc[1]) if sg > 0 else (-arc[1], -arc[0])
    rings = []
    for row in rows:
        t, rf, rb, ro, ri, th = row[:6]
        df, do = row[6:8] if len(row) > 6 else (0.0, 0.0)
        rl, rr = (ro, ri) if sg > 0 else (ri, ro)
        c = A + d * (t * L) + f * df + s * (sg * do)
        outer = arc_pts(c, f, s, rf, rb, rl, rr, n, pw, a0, a1)
        inner = arc_pts(c, f, s, rf - th, rb - th, rl - th, rr - th, n, pw, a0, a1)
        rings.append(outer + inner[::-1])
    return loft(name, rings, mat, 'band', sharp=sharp)


def trunk(name, rows, mat, n=26, pw=2.0, caps='fan', sharp=None):
    """A body section through horizontal rings: rows (z, cx, rf, rb, rw) (half-depths to the front and back, half
    width)."""
    rings = [arc_pts((cx, 0.0, z), X, Y, rf, rb, rw, rw, n, pw) for z, cx, rf, rb, rw in rows]
    return loft(name, rings, mat, caps, sharp=sharp)


def band(name, rows, th, mat, n=26, pw=2.0, a=(-180.0, 180.0), sharp=50):
    """A horizontal band round the body (a belt, a stripe, piping): rows (z, cx, rf, rb, rw) its outer surface, `th`
    thick inward, over the angles a (degrees from the front toward the left; a whole turn by default)."""
    whole = abs(a[1] - a[0]) >= 360.0 - 1e-6
    outer = [arc_pts((cx, 0.0, z), X, Y, rf, rb, rw, rw, n, pw, a[0], a[1]) for z, cx, rf, rb, rw in rows]
    inner = [arc_pts((cx, 0.0, z), X, Y, rf - th, rb - th, rw - th, rw - th, n, pw, a[0], a[1])
             for z, cx, rf, rb, rw in rows]
    if whole:
        # a profile per angle (the outer surface up, the inner down), joined round
        prof = [[o[i] for o in outer] + [q[i] for q in inner][::-1] for i in range(n)]
        return loft(name, prof, mat, None, sharp=sharp, wrap=True)
    return loft(name, [o + q[::-1] for o, q in zip(outer, inner)], mat, 'band', sharp=sharp)


def interp(rows, z, grow=0.0):
    """A trunk row (z, cx, rf, rb, rw) at height z between rows, its radii grown by `grow`."""
    for (z0, *a), (z1, *b) in zip(rows, rows[1:]):
        if z0 <= z <= z1:
            t = (z - z0) / (z1 - z0)
            v = [x + (y - x) * t for x, y in zip(a, b)]
            return (z, v[0], v[1] + grow, v[2] + grow, v[3] + grow)
    raise ValueError(z)


def dome(name, c, radii, mat, az=(-180.0, 180.0), el=(-90.0, 89.0), thick=0.3, rot=None, nu=24, nv=8, sharp=None,
         el0=None, el1=None):
    """A patch of the ellipsoid of centre c and radii (rx, ry, rz), turned by `rot` (3x3): azimuth az (degrees from +X
    toward +Y), elevation el (el0(azimuth) and el1(azimuth) override its low and high ends), a shell `thick` su
    thick."""
    c = Vector(c)
    R = rot if rot is not None else Matrix.Identity(3)
    whole = abs(az[1] - az[0]) >= 360.0 - 1e-6
    rings = []
    for i in range(nu if whole else nu + 1):
        a_deg = az[0] + (az[1] - az[0]) * i / nu
        a = math.radians(a_deg)
        e0 = el0(a_deg) if el0 else el[0]
        e1 = el1(a_deg) if el1 else el[1]
        es = [math.radians(e0 + (e1 - e0) * j / nv) for j in range(nv + 1)]

        def pt(e, k):
            u = Vector((math.cos(e) * math.cos(a), math.cos(e) * math.sin(a), math.sin(e)))
            return c + R @ Vector((u.x * (radii[0] - k), u.y * (radii[1] - k), u.z * (radii[2] - k)))
        rings.append([pt(e, 0.0) for e in es] + [pt(e, thick) for e in reversed(es)])
    return loft(name, rings, mat, None if whole else 'band', sharp=sharp, wrap=whole)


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


def slab(name, outline, depth, mat, f=None, x0=0.0, smooth=False):
    """A flat plate: the outline [(y, z), ...] (base su, in the plate's plane) extruded `depth` su along X, centred on
    x = x0; placed by `f` (base su)."""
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
    return _obj(name, bm, mat, smooth=smooth, sharp=30 if smooth else None)


def ring(name, radii, r, mat, f, segs=28, tsegs=8, flat=1.0):
    """A ring: a tube of radius r (su; `flat` times as thick along Z) round an ellipse of radii (rx, ry) in the XY
    plane of placement `f` (base su)."""
    k = U.k
    bm = bmesh.new()
    loops = []
    for i in range(segs):
        a = 2 * math.pi * i / segs
        c = Vector((radii[0] * math.cos(a), radii[1] * math.sin(a), 0.0))
        nrm = Vector((math.cos(a) / radii[0], math.sin(a) / radii[1], 0.0)).normalized()
        loops.append([bm.verts.new((c + r * math.cos(b) * nrm + r * flat * math.sin(b) * Vector((0, 0, 1))) * k)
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


def lathe(name, f, prof, mat, segs=24, sharp=None, caps='fan'):
    """A solid of revolution along the local X of placement `f`: prof [(x, r), ...] (base su), closed at both ends
    (caps=None: open)."""
    rings = [arc_pts(at(f, (x, 0, 0)), Vector(at(f, (0, 0, 1))) - Vector(at(f, (0, 0, 0))),
                     Vector(at(f, (0, 1, 0))) - Vector(at(f, (0, 0, 0))), max(r, 1e-4), max(r, 1e-4),
                     max(r, 1e-4), max(r, 1e-4), segs) for x, r in prof]
    return loft(name, rings, mat, caps, sharp=sharp)


def ring_lathe(name, f, prof, mat, segs=24):
    """A ring of revolution along the local X of `f`: prof [(x, r), ...] round its outside and lip, open at its last
    point (a mouth)."""
    return lathe(name, f, prof, mat, segs, sharp=50, caps=None)


def scaled(rows, k, keep=1):
    """Section rows with their radii (after the first `keep` columns) scaled by k."""
    return [tuple(v if i < keep else v * k for i, v in enumerate(r)) for r in rows]


def section(rows, t, k=1.0, grow=0.0):
    """A limb's section (front, back, out, in) at t, interpolated from its rows (`limb`'s), scaled by k and grown by
    `grow` su: for plates over the limb."""
    for a, b in zip(rows, rows[1:]):
        if a[0] <= t <= b[0]:
            u = (t - a[0]) / (b[0] - a[0])
            return tuple(k * (x + (y - x) * u) + grow for x, y in zip(a[1:5], b[1:5]))
    raise ValueError(t)


# ------------------------------------------------------------------------------------------------------ materials

def materials():
    """The paintings' values at the close-up (the critical round 2, 2026-12-17): charcoal cloth (about 60 to 80 on its
    lit planes, its folds and pockets showing), glossy gunmetal plates bright on their lit planes over a darker suit,
    the webbing an olive-khaki lighter than the fatigues."""
    m = geo.material
    return {
        # the Peacekeeper: glossy gunmetal plates over a dark suit
        'armour': m('armour', '#706f72', rough=0.22, metal=0.6),      # the original gunmetal, restored
        'armour_dark': m('armour_dark', '#504f53', rough=0.26, metal=0.55),
        # the forearm guards: the armour's colour, rougher (the critical round 3: the gloss along their curve drew a
        # 2 px white dash at the game's size; at 0.6 the brightest pixel there is about 130)
        'bracer': m('bracer', '#706f72', rough=0.6, metal=0.6),
        'suit': m('suit', '#242426', rough=0.65),     # dark between the plates: their seams
        'pk_helmet': m('pk_helmet', '#999da4', rough=0.15, metal=0.55),   # the helmet and pauldrons: the brightest
        'pk_boot': m('pk_boot', '#4a494d', rough=0.26, metal=0.55),
        'visor': m('visor', '#0b0d10', rough=0.08, metal=0.5),
        'glove': m('glove', '#343433', rough=0.6),
        'sole': m('sole', '#1b1b1c', rough=0.8),
        'dark': m('dark', '#2b2d30', rough=0.6),
        'bore': m('bore', '#0c0c0d', rough=0.9),
        'gun': m('gun', '#2b2d31', rough=0.35, metal=0.45),
        'gun_light': m('gun_light', '#4a4d52', rough=0.35, metal=0.5),
        'glass': m('glass', '#8c969e', rough=0.1, metal=0.35),
        'shield_face': m('shield_face', '#262a31', rough=0.3, metal=0.25),
        'shield_panel': m('shield_panel', '#30353d', rough=0.3, metal=0.25),
        # faces
        'skin': m('skin', '#d2a283', rough=0.55),
        'eye': m('eye', '#1d1715', rough=0.3),
        'brow': m('brow', '#3a2a20', rough=0.8),
        'lip': m('lip', '#8a5446', rough=0.6),
        'hair': m('hair', '#2b211b', rough=0.7),
        # the Rocketman
        'fatigue': m('fatigue', '#51504d', rough=0.85),
        'vest': m('vest', '#2b2c2c', rough=0.75),
        'webbing': m('webbing', '#827d62', rough=0.8),          # olive-khaki pouches, lighter than the fatigues
        'helmet': m('helmet', '#6f736e', rough=0.38, metal=0.15),
        'tube': m('tube', '#57594c', rough=0.36, metal=0.3),      # the launcher, olive grey
        'tube_dark': m('tube_dark', '#232421', rough=0.45, metal=0.35),
        'muzzle_ring': m('muzzle_ring', '#555752', rough=0.3, metal=0.6),
        'lens': m('lens', '#151b22', rough=0.06, metal=0.6),
        'warhead': m('warhead', '#34363a', rough=0.4, metal=0.35),
        'laceboot': m('laceboot', '#363738', rough=0.55),
        # the Field Engineer
        'coverall': m('coverall', '#474744', rough=0.85),
        'workvest': m('workvest', '#4b4d4c', rough=0.7),
        'workboot': m('workboot', '#3d3a35', rough=0.55),
        'hardhat': m('hardhat', '#706859', rough=0.24, coat=0.6),   # grey-olive, glossy (the critical round 3)
        'gauntlet': m('gauntlet', '#706049', rough=0.6),     # brown leather, darker (the critical round 3)
        'steel': m('steel', '#9a9a98', rough=0.3, metal=0.65),
        'brass': m('brass', '#b08d50', rough=0.3, metal=0.8),
        'bottle': m('bottle', '#3f423f', rough=0.35, metal=0.4),
        'box': m('box', '#46443f', rough=0.45, metal=0.1),
        'label': m('label', '#b9b6ac', rough=0.6),
        'cup': m('cup', '#505256', rough=0.4, metal=0.1),
        'latch': m('latch', '#202123', rough=0.4, metal=0.4),
        'hose': m('hose', '#1d1e20', rough=0.6),
        'lamp': geo.light_material('lamp', '#fff4d6'),
        'flame': geo.light_material('flame', '#ffb04a'),
        # the Drone Operator
        'do_suit': m('do_suit', '#535351', rough=0.82),
        'do_pad': m('do_pad', '#3c3d41', rough=0.45),
        'do_vest': m('do_vest', '#91908c', rough=0.32, metal=0.2),
        'do_helmet': m('do_helmet', '#83827d', rough=0.32, metal=0.15),
        'drone': m('drone', '#85837d', rough=0.35, metal=0.3),
        'rotor': m('rotor', '#b3b0a9', rough=0.35, metal=0.2),
        'frame': m('frame', '#8f8d87', rough=0.35, metal=0.45),
        'team': geo.team_material(rough=0.35),
    }


# ------------------------------------------------------------------------------------------------------ the body

# The GDO stance (the idle): the paintings stand the right foot under the body, only a little back, and the feet a
# little closer than the biped's (art/kit/biped.py > ANKLES).
ANKLES = {'l': (3.0, 2.65, biped.ANKLE_Z), 'r': (-0.55, -2.2, biped.ANKLE_Z)}
TOE_OUT = {'l': 15.0, 'r': -8.0}    # the paintings: the left foot turned out more than the right


def side_rest(side):
    s = 1 if side == 'l' else -1
    x, sy, z = SHOULDER
    return s, (x, s * sy, z), (x, s * (sy + 0.3), z - ELBOW_DZ), (x, s * (sy + 0.4), z - ELBOW_DZ - WRIST_DZ)


# The legs: fitted trousers over tall boots (the critical round 2: the paintings' trousers are fitted, about 3.3 su
# across the thigh, 2.7 down the shin and 3.3 over the hem, ps2 at the model's scale), or the Peacekeeper's suit
# under armour. Rows (t, front, back, out, in) along the thigh (z 20 to 10) and the shin (z 10.6 down to just above
# the boot top); the hem then blouses the trousers over the boot top (the cargo trousers, G7-N-RM7, G7-N-DO2) or ends
# them in a turned-up cuff over it (the coveralls, G3-P-FE).
THIGH = [(0.0, 1.8, 2.0, 1.95, 1.7), (0.15, 1.88, 2.0, 2.0, 1.7), (0.4, 1.74, 1.72, 1.8, 1.52),
         (0.7, 1.58, 1.55, 1.62, 1.42), (1.0, 1.48, 1.48, 1.5, 1.38)]
SHIN = [(0.0, 1.47, 1.47, 1.49, 1.38), (0.3, 1.38, 1.56, 1.45, 1.35), (0.7, 1.32, 1.48, 1.4, 1.32),
        (1.0, 1.33, 1.46, 1.41, 1.32)]
HEM = {   # along the hem, from 1.8 su above the boot top to 0.4 below it
    'bloused': [(0.0, 1.29, 1.42, 1.37, 1.28), (0.25, 1.52, 1.6, 1.58, 1.48), (0.5, 1.66, 1.7, 1.7, 1.6),
                (0.72, 1.6, 1.64, 1.64, 1.55), (0.86, 1.45, 1.5, 1.5, 1.42), (1.0, 1.3, 1.34, 1.32, 1.28)],
    'cuff': [(0.0, 1.29, 1.42, 1.37, 1.28), (0.3, 1.46, 1.55, 1.53, 1.43), (0.38, 1.68, 1.74, 1.72, 1.62),
             (0.86, 1.7, 1.76, 1.74, 1.64), (1.0, 1.44, 1.5, 1.48, 1.4)],
}
# The plain trouser leg (the paintings' Rocketman and Field Engineer, the critical round 3): the thigh's last 0.8 su
# taper inside the shin, so no ledge shows where the slightly bent knee turns the shin back under it.
THIGH_PLAIN = THIGH[:-1] + [(0.92, 1.51, 1.5, 1.53, 1.4), (1.0, 1.28, 1.3, 1.3, 1.22)]
SUIT_THIGH = [(0.0, 1.75, 1.95, 1.9, 1.65), (0.2, 1.82, 1.98, 1.95, 1.68), (0.5, 1.7, 1.7, 1.78, 1.52),
              (0.8, 1.5, 1.5, 1.55, 1.4), (1.0, 1.42, 1.44, 1.46, 1.36)]
SUIT_SHIN = [(0.0, 1.42, 1.44, 1.46, 1.36), (0.3, 1.34, 1.55, 1.42, 1.34), (0.65, 1.24, 1.4, 1.3, 1.22),
             (1.0, 1.18, 1.25, 1.2, 1.16)]


def legs(sk, M, cfg):
    k = cfg.get('k_leg', 1.0)
    mat = M[cfg['legs']]
    hem = cfg.get('hem')                  # None: the suit, into the boot
    top = cfg.get('boot_top', 6.0)
    for side in 'lr':
        s = 1 if side == 'l' else -1
        y = s * HIP
        rows = (THIGH_PLAIN if 'knee' in cfg else THIGH) if hem else SUIT_THIGH
        sk.attach(limb(f'thigh_{side}', (0.1, y, 20.0), (0.1, y, 10.0), scaled(rows, k), mat, side), f'hip_{side}')
        # the knee: a ball filling the bend; `knee` (its radius) under the trousers' own, for the plain trouser legs
        # the paintings draw without pads (the critical round 3: a ball as wide as the leg read as a knee pad)
        kr = cfg.get('knee', 1.48) * k if hem else 1.42 * k
        sk.attach(ball(f'knee_{side}', (0.15, y, 10.3), (kr, kr, kr * 0.95), mat, segs=18, rings=10), f'knee_{side}')
        if hem:
            sk.attach(limb(f'shin_{side}', (0.1, y, 10.6), (0.1, y, top + 1.2), scaled(SHIN, k), mat, side),
                      f'knee_{side}')
            sk.attach(limb(f'hem_{side}', (0.1, y, top + 1.8), (0.1, y, top - 0.4), scaled(HEM[hem], k), mat, side),
                      f'knee_{side}')
        else:
            sk.attach(limb(f'shin_{side}', (0.1, y, 10.6), (0.1, y, 3.6), scaled(SUIT_SHIN, k), mat, side),
                      f'knee_{side}')
        if cfg.get('cargo'):
            # a cargo pocket on the outside of the thigh, turned a little to the front, its flap proud of it
            out = section(THIGH, 0.55, k)[2]
            sk.attach(box(f'cargo_{side}', (0.45, y + s * (out + 0.22), 14.2), (2.3, 0.75, 2.9), mat, bevel=0.3,
                          segs=2, rot=(0, 0, s * 18)), f'hip_{side}')
            sk.attach(box(f'cargo_flap_{side}', (0.5, y + s * (out + 0.5), 15.45), (2.45, 0.35, 0.85), mat,
                          bevel=0.12, rot=(0, 0, s * 18)), f'hip_{side}')
        boot(sk, M, side, cfg)


# The boots, tall (the paintings' reach halfway up the shin): a straight leg from the collar to the sole (its upper
# part goes with the shin, on the knee, so the hem stays over it in the run; the heel below the ankle with the foot),
# the forefoot out of its front, the instep sloping to a rounded toe lifted a little, a dark sole a little wider.
# The forefoot's sections, back to toe: (x from the ankle, half width, bottom, top). Legs: rows (t, front, back, out,
# in) from the boot top down to the ankle; the heel continues the last row down to the sole.
FOOT = [(-0.4, 1.08, 0.42, 2.5), (0.35, 1.14, 0.4, 2.45), (1.05, 1.19, 0.4, 2.1), (1.7, 1.21, 0.4, 1.82),
        (2.35, 1.17, 0.42, 1.58), (2.85, 1.05, 0.45, 1.42), (3.2, 0.82, 0.52, 1.26), (3.45, 0.46, 0.64, 1.08)]
SOLE = [(-1.45, 0.84, 0.0, 0.5), (-1.3, 1.12, 0.0, 0.52), (-0.5, 1.24, 0.0, 0.5), (0.8, 1.29, 0.0, 0.48),
        (1.8, 1.31, 0.0, 0.48), (2.6, 1.24, 0.05, 0.52), (3.1, 1.05, 0.16, 0.6), (3.47, 0.7, 0.32, 0.72),
        (3.62, 0.36, 0.46, 0.8)]
SHAFT = {
    'laced': [(0.0, 1.3, 1.38, 1.35, 1.27), (0.06, 1.35, 1.43, 1.4, 1.31), (0.14, 1.28, 1.36, 1.32, 1.25),
              (0.6, 1.2, 1.3, 1.25, 1.19), (1.0, 1.22, 1.34, 1.28, 1.22)],
    'pull': [(0.0, 1.48, 1.5, 1.5, 1.42), (0.06, 1.45, 1.48, 1.48, 1.4), (0.5, 1.36, 1.42, 1.4, 1.34),
             (1.0, 1.3, 1.4, 1.35, 1.29)],
    'armoured': [(0.0, 1.28, 1.34, 1.32, 1.25), (0.5, 1.22, 1.32, 1.26, 1.2), (1.0, 1.24, 1.36, 1.3, 1.24)],
}


def foot_top(x):
    """The forefoot's top (z) and half width at x (FOOT's x, unscaled)."""
    for (x0, w0, _, t0), (x1, w1, _, t1) in zip(FOOT, FOOT[1:]):
        if x0 <= x <= x1:
            u = (x - x0) / (x1 - x0)
            return t0 + (t1 - t0) * u, w0 + (w1 - w0) * u
    raise ValueError(x)


def boot(sk, M, side, cfg):
    s = 1 if side == 'l' else -1
    y = s * HIP
    B, S = M[cfg['boots']], M['sole']
    kind = cfg.get('boot_kind', 'laced')
    kl = cfg.get('boot_k', 1.0)
    top = cfg.get('boot_top', 6.0)
    rows = scaled(SHAFT[kind], kl)
    sk.attach(limb(f'boot_shaft_{side}', (0.08, y, top), (0.08, y, biped.ANKLE_Z), rows, B, side), f'knee_{side}')
    last = rows[-1][1:]
    heel = [(t, *(v * g for v in last)) for t, g in ((0.0, 1.005), (0.6, 1.02), (1.0, 1.025))]
    sk.attach(limb(f'boot_heel_{side}', (0.08, y, biped.ANKLE_Z + 0.8), (0.08, y, 0.42), heel, B, side),
              f'ankle_{side}')

    def ring(x, hw, z0, z1, pw, n=20):
        return arc_pts((0.1 + x * kl, y, (z0 + z1) / 2), Z, Y, (z1 - z0) / 2, (z1 - z0) / 2, hw * kl, hw * kl, n, pw)
    sk.attach(loft(f'boot_{side}', [ring(*r, 2.4) for r in FOOT], B), f'ankle_{side}')
    sk.attach(loft(f'sole_{side}', [ring(*r, 5.0) for r in SOLE], S), f'ankle_{side}')
    if kind == 'laced':
        # the laces: two zigzags crossing down the front of the leg and over the instep
        L = M['dark']
        zs = [top - 0.4 - 0.62 * i for i in range(int((top - 2.6) / 0.62) + 1)]
        xs = [1.05, 1.4, 1.75]
        for j in (0, 1):
            pts = []
            for i, z in enumerate(zs):
                t = (top - z) / (top - biped.ANKLE_Z)
                rf, _, ro, ri = section(SHAFT[kind], t, kl)
                w = 0.42 * (1 if (i + j) % 2 == 0 else -1)
                pts.append((0.08 + rf * math.sqrt(max(0.0, 1 - (w / min(ro, ri)) ** 2)) + 0.05, y + w, z))
            sk.attach(tube(f'laces_{side}_{j}', pts, 0.085, 0.085, L, segs=5), f'knee_{side}')
            pts = []
            for i, x in enumerate(xs):
                zt, hw = foot_top(x)
                w = 0.4 * hw / 1.2 * (1 if (i + j) % 2 == 0 else -1)
                pts.append((0.1 + x * kl, y + w * kl, zt - 0.02))
            sk.attach(tube(f'instep_laces_{side}_{j}', pts, 0.085, 0.085, L, segs=5), f'ankle_{side}')
    elif kind == 'pull':
        # pull-on work boots: a seam down the outside of the leg, a pull tab at the back of its top
        D = M['dark']
        rf, rb, ro, ri = section(SHAFT[kind], 0.3, kl)
        sk.attach(rod(f'boot_seam_{side}', (0.15, y + s * (ro + 0.02), top - 0.25), (0.15, y + s * 1.33 * kl, 1.8),
                      0.07, 0.07, D, segs=5), f'knee_{side}')
        sk.attach(box(f'boot_tab_{side}', (0.08 - rb - 0.05, y, top + 0.15), (0.2, 0.7, 0.8), B, bevel=0.08),
                  f'knee_{side}')


# The trunk: rows (z, x, front, back, half width).
HIPS = [(15.6, 0.15, 1.4, 1.5, 2.3), (16.4, 0.15, 2.0, 2.3, 3.25), (17.6, 0.12, 2.25, 2.55, 3.6),
        (19.0, 0.1, 2.2, 2.45, 3.55), (20.4, 0.1, 2.1, 2.25, 3.35)]
WAIST = [(19.6, 0.1, 2.1, 2.3, 3.4), (21.2, 0.12, 2.1, 2.15, 3.3), (22.8, 0.18, 2.3, 2.2, 3.45),
         (23.6, 0.2, 2.45, 2.25, 3.6)]
CHEST = [(23.0, 0.2, 2.35, 2.2, 3.5), (24.6, 0.25, 2.65, 2.35, 3.75), (26.0, 0.25, 2.7, 2.45, 3.85),
         (27.2, 0.22, 2.45, 2.4, 3.8), (28.0, 0.2, 2.0, 2.15, 3.25), (28.6, 0.22, 1.45, 1.6, 2.3),
         (29.0, 0.25, 1.05, 1.15, 1.35)]


def torso(sk, M, cfg):
    k = cfg.get('k_body', 1.0)
    waist = cfg.get('waist', 1.0)
    hips = cfg.get('hips', 1.0)
    T = M[cfg['trunk']]

    def rows(rr, kw):
        return [(z, x, f * k, b * k, w * k * kw) for z, x, f, b, w in rr]
    sk.attach(trunk('hips', rows(HIPS, hips), M[cfg.get('seat', cfg['legs'])], pw=2.3), 'pelvis')
    sk.attach(trunk('waist', rows(WAIST, waist), T, pw=2.3), 'spine')
    sk.attach(trunk('chest', rows(CHEST, 1.0), T, pw=2.3), 'chest')
    sk.attach(limb('neck', (0.25, 0, 27.6), (0.45, 0, 31.3), [(0.0, 1.0, 1.1, 1.05, 1.05), (1.0, 0.95, 1.05, 1.0, 1.0)],
                   M[cfg.get('neck', 'skin')]), 'neck')


UPPER_ARM = [(0.0, 1.6, 1.6, 1.65, 1.5), (0.3, 1.6, 1.55, 1.65, 1.48), (0.65, 1.45, 1.42, 1.5, 1.38),
             (1.0, 1.28, 1.28, 1.28, 1.22)]
FOREARM = [(0.0, 1.3, 1.3, 1.32, 1.26), (0.25, 1.36, 1.3, 1.38, 1.3), (0.7, 1.14, 1.1, 1.16, 1.1),
           (1.0, 0.95, 0.95, 0.95, 0.9)]
REACH = 1.05     # the fist's middle below the wrist, along the forearm


def arms(sk, M, cfg):
    k = cfg.get('k_arm', 1.0)
    mat = M[cfg['arms']]
    for side in 'lr':
        s = 1 if side == 'l' else -1
        dz = cfg.get('delt_dz', {}).get(side, 0.0)
        sk.attach(ball(f'delt_{side}', (0.15, s * 3.95, 27.5 + dz), (1.7 * k, 1.62 * k, 1.72 * k), mat, segs=18,
                       rings=10), f'shoulder_{side}')
        sk.attach(limb(f'upper_arm_{side}', (0.2, s * 3.75, 28.3), (0.2, s * 4.0, 21.9), scaled(UPPER_ARM, k), mat,
                       side), f'shoulder_{side}')
        sk.attach(ball(f'elbow_{side}', (0.15, s * 4.0, 22.1), (1.3 * k, 1.26 * k, 1.32 * k), mat), f'elbow_{side}')
        sk.attach(limb(f'forearm_{side}', (0.2, s * 4.0, 22.3), (0.2, s * 4.1, 17.3), scaled(FOREARM, k), mat, side),
                  f'elbow_{side}')
        fist(sk, M, side, cfg)


def fist(sk, M, side, cfg):
    """A gloved fist on the wrist: a cuff, the hand closed round what it holds, the thumb along the front."""
    s = 1 if side == 'l' else -1
    G = M[cfg.get('hands', 'glove')]
    C = M[cfg.get('cuffs', cfg.get('hands', 'glove'))]
    big = cfg.get('k_hand', 1.0)
    cr = cfg.get('cuff_r', 0.95)
    wx, wy, wz = 0.2, s * 4.1, 17.0
    sk.attach(limb(f'cuff_{side}', (wx, wy, wz + cfg.get('cuff_len', 0.9)), (wx, wy, wz - 0.35),
                   [(0.0, cr, cr, cr, cr), (1.0, 0.9 * big, 0.9 * big, 0.9 * big, 0.9 * big)], C, side, n=14),
              f'wrist_{side}')
    sk.attach(box(f'fist_{side}', (wx + 0.05, wy, wz - REACH), (2.0 * big, 1.5 * big, 2.2 * big), G, bevel=0.55,
                  segs=3), f'wrist_{side}')
    sk.attach(rod(f'thumb_{side}', (wx + 0.9, wy - s * 0.38, wz - 0.5), (wx + 1.1, wy - s * 0.48, wz - 1.5),
                  0.4 * big, 0.33 * big, G, segs=8), f'wrist_{side}')


def face(sk, M, woman=False):
    """The head under an open helmet: a skull, the jaw and chin, a brow ridge, a nose, eyes, brows and a mouth: at game
    size a light patch under the helmet's rim."""
    S = M['skin']
    j = 0.93 if woman else 1.0
    dx = 0.25
    sk.attach(ball('skull', (0.35 + dx, 0, 32.65), (2.1, 1.7, 2.25), S, segs=24, rings=14), 'head')
    sk.attach(ball('jaw', (0.95 + dx, 0, 31.45), (1.45 * j, 1.36 * j, 1.45), S, segs=20, rings=12), 'head')
    sk.attach(ball('cheeks', (1.55 + dx, 0, 32.0), (0.85, 1.45 * j, 0.7), S, segs=16, rings=8), 'head')
    sk.attach(ball('brow', (2.12 + dx, 0, 33.05), (0.45, 1.3, 0.34), S), 'head')
    sk.attach(box('nose', (2.5 + dx, 0, 32.15), (0.75, 0.55 * j, 1.0 * j), S, bevel=0.25, rot=(0, -12, 0)), 'head')
    for y in (-0.6, 0.6):
        sk.attach(ball(f'eye_{y}', (2.26 + dx, y, 32.62), (0.2, 0.3, 0.17), M['eye'], segs=10, rings=6), 'head')
        sk.attach(box(f'eyebrow_{y}', (2.5 + dx, y * 1.03, 33.0), (0.2, 0.72, 0.18 * j), M['brow'], bevel=0.06,
                      rot=(math.copysign(-8, y), 0, 0)), 'head')
    sk.attach(box('mouth', (2.36 + dx, 0, 31.25), (0.16, 0.74 * j, 0.13), M['lip'], bevel=0.05), 'head')
    for y in (-1.68, 1.68):
        sk.attach(ball(f'ear_{y}', (0.35 + dx, y, 32.35), (0.45, 0.3, 0.62), S), 'head')


def body(sk, M, cfg):
    legs(sk, M, cfg)
    torso(sk, M, cfg)
    arms(sk, M, cfg)
    if cfg.get('face', True):
        face(sk, M, cfg.get('woman', False))


def shoulder_pad(sk, M, side, centre, radii, mat, low=-50.0, high=15.0, tilt=12.0, rim=None, joint='chest'):
    """A rounded pad over the shoulder (on the chest, so it stays as the arm moves; or on `joint`): a shell over the
    top and the outside of the shoulder, reaching down the upper arm outside (to elevation `low`) and only to `high`
    on the side toward the neck; `rim`, a material, gives it a thicker lower edge."""
    s = 1 if side == 'l' else -1

    def el0(a):          # azimuth a from +X toward +Y: outward is +90 for the left pad, -90 for the right
        out = math.cos(math.radians(a - 90 * s))          # 1 outside, -1 inside
        return high + (low - high) * (0.5 + 0.5 * out) ** 1.3
    c = (centre[0], s * centre[1], centre[2])
    sk.attach(dome(f'pad_{side}', c, radii, mat, el=(0.0, 89.0), thick=0.38, rot=rx(-s * tilt), nu=28, nv=8, el0=el0),
              joint)
    if rim is not None:
        r2 = tuple(v + 0.12 for v in radii)
        sk.attach(dome(f'pad_rim_{side}', c, r2, rim, el=(0.0, 89.0), thick=0.5, rot=rx(-s * tilt), nu=28, nv=2,
                       el0=el0, el1=lambda a: el0(a) + 9.0), joint)


# ------------------------------------------------------------------------------------------------- Peacekeeper

def peacekeeper_figure(sk, M):
    """Corporate private security: glossy, segmented gunmetal plates over a dark suit, a closed helmet with a full dark
    visor and a brow ridge, big domed shoulder plates with a thick player-colour rim, heavy plated boots (G7-O-PK3)."""
    A, AD, D, T = M['armour'], M['armour_dark'], M['dark'], M['team']
    kl, ka = 0.95, 0.98
    cfg = dict(legs='suit', trunk='suit', arms='suit', hands='glove', boots='pk_boot', boot_kind='armoured',
               face=False, k_leg=kl, k_arm=ka, k_body=1.0, neck='suit', boot_top=6.0, boot_k=0.92, k_hand=1.1,
               cuff_r=1.15)
    body(sk, M, cfg)

    def over(rows, ts, grow, th, k=kl):
        return [(t, *section(rows, t, k, grow), th) for t in ts]
    for side in 'lr':
        s = 1 if side == 'l' else -1
        y = s * HIP
        tA, tB = (0.1, y, 20.0), (0.1, y, 10.0)
        # Thigh plates: a big one down the front, one down the outside, the suit showing between them.
        sk.attach(plate(f'thigh_front_{side}', tA, tB, over(SUIT_THIGH, (0.1, 0.45, 0.8), 0.3, 0.36), (-48, 40),
                        A, side, n=8), f'hip_{side}')
        sk.attach(plate(f'thigh_side_{side}', tA, tB, over(SUIT_THIGH, (0.14, 0.42, 0.7), 0.3, 0.36), (52, 124), A,
                        side, n=8), f'hip_{side}')
        # Knee cops: a domed plate over each knee, within the leg's width.
        sk.attach(dome(f'knee_pad_{side}', (0.5, y, 10.2), (1.42, 1.36, 1.58), A, az=(-82, 82), el=(-68, 70),
                       thick=0.4, nu=14, nv=8), f'knee_{side}')
        # Shin guards: the front and sides of the shin down over the boot shaft, a ridge down the front.
        sk.attach(plate(f'shin_guard_{side}', (0.1, y, 10.6), (0.1, y, 3.6),
                        over(SUIT_SHIN, (0.14, 0.5, 0.9), 0.3, 0.36), (-74, 78), A, side, n=10), f'knee_{side}')
        sk.attach(box(f'shin_ridge_{side}', (1.68, y, 7.0), (0.35, 0.4, 4.4), A, bevel=0.14), f'knee_{side}')
        # The boots' plates: a big plate over the instep and forefoot (the painting's lightest part of the boot), a
        # toe cap.
        sk.attach(dome(f'toe_cap_{side}', (2.0, y, 0.55), (1.35, 1.2, 1.35), AD, az=(-90, 90), el=(0, 85),
                       thick=0.3, nu=12, nv=6), f'ankle_{side}')
        sk.attach(plate(f'instep_{side}', (0.95, y, 1.2), (2.25, y, 0.62),
                        [(0.0, 1.2, 1.1, 1.22, 1.22, 0.3), (1.0, 1.1, 1.05, 1.15, 1.15, 0.3)], (-62, 62), A, side,
                        n=8, front=(0, 0, 1)), f'ankle_{side}')
        # Arms (the painting's are bulky in armour): a plate round the upper arm's front, outside and back, elbow
        # pads, forearm guards.
        sk.attach(plate(f'arm_plate_{side}', (0.2, s * 3.75, 28.3), (0.2, s * 4.0, 21.9),
                        over(UPPER_ARM, (0.25, 0.6, 0.92), 0.3, 0.34, ka), (-20, 170), A, side, n=10),
                  f'shoulder_{side}')
        sk.attach(dome(f'elbow_pad_{side}', (-0.35, s * 4.05, 22.1), (1.42, 1.38, 1.45), A, az=(100, 260),
                       el=(-65, 65), thick=0.4, nu=10, nv=6), f'elbow_{side}')
        sk.attach(plate(f'bracer_{side}', (0.2, s * 4.0, 22.3), (0.2, s * 4.1, 17.3),
                        over(FOREARM, (0.08, 0.5, 0.9), 0.36, 0.36, ka), (-160, 160), M['bracer'], side, n=12),
                  f'elbow_{side}')
        # The shoulder plates: gunmetal domes, a thick player-colour rim round their lower edge.
        c = (0.15, s * 4.4, 27.8) if side == 'r' else (0.3, 3.95, 27.0)
        tilt = rx(s * 20)
        sk.attach(dome(f'pauldron_{side}', c, (2.3, 2.15, 1.92), M['pk_helmet'], el=(4, 89), thick=0.38, rot=tilt,
                       nu=26, nv=8),
                  'chest')
        sk.attach(dome(f'pauldron_rim_{side}', c, (2.49, 2.35, 2.06), T, el=(-26, 8), thick=0.7, rot=tilt, nu=26,
                       nv=4), 'chest')
    # The trunk: a chest plate over the chest and back, two belly plates below it, a belt with pouches, a groin plate,
    # the gorget round the neck, a flat pack on the back.
    chest_plate = [(23.3, 0.3, 2.95, 2.7, 3.9), (24.6, 0.35, 3.3, 2.85, 4.15), (25.9, 0.35, 3.4, 2.9, 4.25),
                   (27.1, 0.3, 3.15, 2.85, 4.1), (27.9, 0.25, 2.65, 2.55, 3.6), (28.5, 0.25, 2.05, 2.1, 2.65),
                   (28.8, 0.25, 1.65, 1.75, 1.85)]
    sk.attach(trunk('chest_plate', chest_plate, A, pw=2.6), 'chest')
    for name, a in (('pec_l', (8, 68)), ('pec_r', (-68, -8))):
        sk.attach(band(name, [interp(chest_plate, z, 0.2) for z in (24.75, 25.9, 27.05)], 0.3, A, pw=2.6, a=a,
                       sharp=35), 'chest')
        # a dark seam along each pec plate's lower edge and up its outer side, as the painting's plate lines
        z, cx, rf, rb, rw = interp(chest_plate, 24.65, 0.16)
        edge = arc_pts((cx, 0, z), X, Y, rf, rb, rw, rw, 10, 2.6, a[0] - 4, a[1] + 4)
        sk.attach(tube(f'{name}_seam', [tuple(q) for q in edge], 0.13, 0.13, D, segs=6), 'chest')
    sk.attach(box('chest_ridge', (3.68, 0, 25.5), (0.4, 0.45, 3.4), A, bevel=0.18, rot=(0, 10, 0)), 'chest')
    sk.attach(trunk('belly_plate_1', [(21.95, 0.22, 2.62, 2.45, 3.55), (22.95, 0.25, 2.72, 2.52, 3.65)], A, pw=2.6),
              'spine')
    sk.attach(trunk('belly_plate_2', [(20.4, 0.15, 2.5, 2.4, 3.45), (21.6, 0.2, 2.6, 2.45, 3.55)], A, pw=2.6),
              'spine')
    sk.attach(band('belt', [(18.7, 0.12, 2.42, 2.65, 3.65), (19.8, 0.12, 2.4, 2.6, 3.6)], 0.6, D), 'pelvis')
    for y, c, size in ((-2.1, (2.35, 18.6), (1.0, 1.2, 1.5)), (2.1, (2.35, 18.6), (1.0, 1.2, 1.5)),
                       (-3.6, (0.2, 18.6), (1.6, 0.9, 1.5)), (3.6, (0.2, 18.6), (1.6, 0.9, 1.5))):
        sk.attach(box(f'pouch_{y}', (c[0], y, c[1]), size, D, bevel=0.22), 'pelvis')
    sk.attach(plate('groin_plate', (0.12, 0, 19.0), (0.12, 0, 15.9),
                    [(0.0, 2.6, 2.6, 3.0, 3.0, 0.4), (0.6, 2.45, 2.45, 2.2, 2.2, 0.4), (1.0, 2.0, 2.0, 1.4, 1.4, 0.4)],
                    (-48, 48), A, n=8), 'pelvis')
    sk.attach(limb('gorget', (0.25, 0, 27.9), (0.4, 0, 30.3),
                   [(0.0, 1.75, 1.8, 1.8, 1.8), (1.0, 1.42, 1.5, 1.45, 1.45)], AD), 'chest')
    sk.attach(box('back_pack', (-3.05, 0, 24.6), (1.5, 4.6, 5.2), D, bevel=0.45, segs=2), 'chest')
    # The closed helmet: a round gunmetal shell, a full dark visor across the face, a brow ridge over it, a jaw guard
    # below it, a ridge over the crown, round ear plates.
    hc = (0.6, 0, 32.55)
    R = (2.52, 2.3, 2.55)
    sk.attach(dome('helmet', hc, R, M['pk_helmet'], el=(-55, 89), thick=0.5, nu=28, nv=10), 'head')
    sk.attach(dome('visor', hc, (R[0] + 0.1, R[1] + 0.1, R[2] + 0.1), M['visor'], az=(-72, 72), el=(-46, 22),
                   thick=0.2, nu=18, nv=7), 'head')
    sk.attach(dome('brow_ridge', hc, (R[0] + 0.24, R[1] + 0.22, R[2] + 0.22), A, az=(-76, 76), el=(22, 30),
                   thick=0.32, nu=18, nv=2), 'head')
    sk.attach(dome('jaw_guard', hc, (R[0] + 0.16, R[1] + 0.14, R[2] + 0.14), A, az=(-74, 74), el=(-62, -46),
                   thick=0.3, nu=18, nv=3), 'head')
    sk.attach(ball('chin', (1.65, 0, 30.4), (1.25, 1.35, 0.85), A, segs=16, rings=8), 'head')
    crest = [tuple(Vector(hc) + Vector((R[0] * math.cos(math.radians(e)), 0, R[2] * math.sin(math.radians(e))))
                   * 1.0) for e in (28, 55, 80, 105, 135, 160)]
    sk.attach(tube('crest', crest, 0.24, 0.2, A, segs=8, flat=0.5, up=(0, 1, 0)), 'head')
    for y in (-1, 1):
        sk.attach(ball(f'ear_plate_{y}', (0.5, y * 2.32, 32.1), (0.95, 0.28, 0.95), AD), 'head')


def carbine(M, f, muzzle_point):
    """The Peacekeeper's gun: a chunky, compact carbine, a third longer than the block-out's (the user's pick,
    2026-12-16: "a little more prominent", the same dark finish). Built along +X (muzzle forward), its grip down, the
    origin at the top of the grip; placed by `f` (base su). With `muzzle_point`, the empty `muzzle`."""
    k = U.k
    G, GL = M['gun'], M['gun_light']
    parts = [
        ('butt', (-2.95, 0, 0.8), (1.7, 1.3, 2.5), 0.35, G),
        ('receiver', (0.7, 0, 1.0), (6.8, 1.45, 2.3), 0.35, G),
        ('handguard', (5.25, 0, 1.15), (2.9, 1.3, 1.75), 0.3, G),
        ('rail', (1.4, 0, 2.3), (6.6, 0.6, 0.35), 0.1, GL),
        ('optic', (1.1, 0, 2.85), (2.4, 0.95, 1.05), 0.25, GL),
        ('grip', (0.05, 0, -0.8), (0.95, 0.85, 1.9), 0.25, G),
        ('mag', (-1.75, 0, -0.65), (1.35, 0.95, 2.1), 0.2, G),
        ('ejector', (-0.4, 0, 1.0), (1.6, 1.55, 0.9), 0.12, GL),
    ]
    objs = [geo.rbox(f'carbine_{n}', Vector(c) * k, tuple(s_(v) for v in size), m, bevel=s_(b))
            for n, c, size, b, m in parts]
    objs.append(geo.limb('carbine_barrel', Vector((6.6, 0, 1.15)) * k, Vector((8.4, 0, 1.15)) * k, s_(0.38),
                         s_(0.36), G, segs=12))
    objs.append(geo.limb('carbine_muzzle', Vector((8.0, 0, 1.15)) * k, Vector((8.6, 0, 1.15)) * k, s_(0.48),
                         s_(0.48), GL, segs=12))
    put(objs, f)
    if muzzle_point:
        objs.append(geo.empty('muzzle', U.p(at(f, (8.65, 0, 1.15)))))
    return objs


SHIELD_W, SHIELD_H, SHIELD_RIM = 8.4, 18.0, 1.35


def riot_shield(M, f):
    """The riot shield (the same in both forms): a tall, round-cornered rectangle with a broad player-colour rim
    ("I like the outer rim of the shield being played color because that would be visible from many angles"), a dark
    face with a lighter inset panel, a window near the top in a dark frame and a player-colour band across the face
    below it (G7-O-PK3). Local frame: +X out of its face, +Y across, +Z up, the origin at its middle; placed by `f`."""
    w, h, r = SHIELD_W / 2, SHIELD_H / 2, SHIELD_RIM
    outer = rounded([(-w, -h), (w, -h), (w, h), (-w, h)], 1.4, 5)
    inner = rounded([(-w + r, -h + r), (w - r, -h + r), (w - r, h - r), (-w + r, h - r)], 0.7, 5)
    objs = [slab('shield_rim', outer, 0.9, M['team'], smooth=True), slab('shield_face', inner, 1.0, M['shield_face'])]
    objs.append(slab('shield_panel', rounded([(-w + r + 0.55, -h + r + 0.55), (w - r - 0.55, -h + r + 0.55),
                                               (w - r - 0.55, h - r - 0.55), (-w + r + 0.55, h - r - 0.55)], 0.5, 4),
                     1.06, M['shield_panel']))
    wz = h - 2.0 - 2.1
    objs.append(slab('shield_window_frame', rounded([(-2.0, wz - 2.3), (2.0, wz - 2.3), (2.0, wz + 2.3),
                                                     (-2.0, wz + 2.3)], 0.5, 3), 1.2, M['dark']))
    objs.append(slab('shield_window', rounded([(-1.55, wz - 1.85), (1.55, wz - 1.85), (1.55, wz + 1.85),
                                               (-1.55, wz + 1.85)], 0.35, 3), 1.3, M['glass']))
    bz = wz - 2.3 - 1.5
    objs.append(slab('shield_band', [(-w + r * 0.6, bz - 0.65), (w - r * 0.6, bz - 0.65), (w - r * 0.6, bz + 0.65),
                                     (-w + r * 0.6, bz + 0.65)], 1.16, M['team']))
    objs.append(geo.rbox('shield_grip', Vector((-0.95, 0, 0.6)) * U.k, (s_(0.9), s_(0.6), s_(2.6)), M['dark'],
                         bevel=s_(0.2)))
    put(objs, f)
    return objs


def shield_frame(shielded):
    """Shield down (the concept's): on the left forearm at the left front, from above the knee to the chin, its outer
    edge turned back a little and its top leaning back (G7-O-PK3, solved from the painting at the model's scale).
    Shield up: raised square in front of the middle of the body, the window at eye level, its top above the helmet."""
    if shielded:
        return frame((6.4, -0.3, 27.5), ry(-3))
    return frame(*SHIELD_DOWN)


SHIELD_DOWN = ((5.9, 3.35, 20.3), rz(8.5) @ ry(-5.5))


def carbine_frame(shielded):
    """The carbine in the right hand (G7-O-PK3): level at the chest, pointing forward, the stock at the right of the
    chest; shield up, lowered along the right thigh, the muzzle down and forward (it cannot fire)."""
    if shielded:
        return frame((4.2, -3.75, 20.6), ry(38))
    return frame((6.6, -3.05, 24.2), ry(3))


def hold_peacekeeper(shielded):
    gf, sf = carbine_frame(shielded), shield_frame(shielded)
    return {'r': (at(gf, (0.05, 0, -0.95)), (-6.0, -10.0, 19.0)),
            'l': (at(sf, (-1.05, 0, 0.6)), (-3.0, 10.0, 18.0))}


# --------------------------------------------------------------------------------------------------- Rocketman

RM_K = 0.94      # slimmer than the Peacekeeper: "mostly lacking combat armor" (the user, 2026-12-16)


def rocketman_figure(sk, M):
    """A demolitions specialist rather than a soldier: no plates, near-black fatigues with cargo pockets bloused into
    big laced boots, a dark tactical vest with pouches and olive-khaki webbing at the belt and side, player-colour
    shoulder pads on both shoulders, a combat helmet with goggles pushed up on it (player-colour frame, dark lenses),
    the face below, and a pack with two spare rockets whose dark warheads stand up behind the head (G7-N-RM7)."""
    k = RM_K
    F, V, D, W = M['fatigue'], M['vest'], M['dark'], M['webbing']
    cfg = dict(legs='fatigue', trunk='fatigue', arms='fatigue', hands='glove', boots='laceboot', hem='bloused',
               cargo=True, k_leg=1.0, k_arm=k, k_body=0.95, boot_top=6.0, boot_k=0.95, delt_dz={'r': -0.85},
               knee=1.32)
    body(sk, M, cfg)
    # The vest: front and back panels over the chest and belly, shoulder straps; three magazine pouches on the front.
    sk.attach(trunk('vest', [(20.4, 0.18, 2.55, 2.5, 3.5), (22.2, 0.2, 2.6, 2.5, 3.6), (24.2, 0.25, 2.95, 2.65, 3.8),
                             (26.2, 0.25, 3.0, 2.75, 3.75), (27.6, 0.22, 2.55, 2.6, 3.0), (28.2, 0.22, 2.0, 2.2, 1.9)],
                      V, pw=2.6), 'chest')
    for y in (-1.6, 0.0, 1.6):
        sk.attach(box(f'mag_pouch_{y}', (2.75, y, 22.2), (1.0, 1.4, 2.1), V, bevel=0.3, rot=(0, -6, 0)), 'chest')
        sk.attach(box(f'mag_flap_{y}', (3.2, y, 23.15), (0.4, 1.45, 0.5), D, bevel=0.12, rot=(0, -6, 0)), 'chest')
    # The belt with olive-khaki pouches; a bigger pouch and a canteen at the right side and back.
    sk.attach(band('belt', [(18.6, 0.12, 2.38, 2.6, 3.55), (19.6, 0.12, 2.36, 2.55, 3.5)], 0.6, W), 'pelvis')
    for y, x, size in ((-2.25, 1.75, (1.3, 1.4, 1.7)), (2.25, 1.75, (1.3, 1.4, 1.7)), (-3.55, -0.1, (2.3, 1.3, 2.5)),
                       (3.5, -0.6, (1.7, 1.1, 1.9)), (-2.4, -2.3, (1.4, 1.5, 1.9))):
        sk.attach(box(f'pouch_{y}', (x, y, 18.3), size, W, bevel=0.32), 'pelvis')
    sk.attach(box('side_pouch', (-1.5, -3.9, 21.5), (2.4, 1.4, 3.8), W, bevel=0.36), 'chest')
    # Player-colour shoulder pads on both shoulders (G7-N-RM7): shells over the top and outside of the shoulder; the
    # right one on the raised arm, lower and turned out, under the launcher resting on the shoulder. The left one
    # stands over the shoulder's ball (the critical round 3: the painting shows it mostly blue; round 2's sat under
    # the shoulder's top, which showed dark through it).
    shoulder_pad(sk, M, 'l', (0.15, 4.1, 27.4), (1.95, 2.0, 1.95), M['team'], low=-58.0, high=8.0, tilt=14)
    shoulder_pad(sk, M, 'r', (0.0, 4.1, 26.5), (1.62, 1.72, 1.5), M['team'], low=-60.0, high=10.0, tilt=45,
                 joint='shoulder_r')
    # The combat helmet: a shell over the top, back and ears, a rim at the brow, a dark strap round it, the goggles
    # pushed up on its front (a player-colour frame, "a blue lining on his goggles", dark lenses), a chin strap.
    hc = (0.3, 0, 32.95)

    def low(a):          # the rim: at the brow in front, over the ears at the sides, low at the back
        a = abs(a)
        return 12.0 - 40.0 * min(1.0, a / 90.0) + 3.0 * max(0.0, (a - 120.0) / 60.0)
    HR = (2.5, 2.35, 2.28)
    sk.attach(dome('helmet', hc, HR, M['helmet'], el=(0, 89), thick=0.45, nu=28, nv=9, el0=low), 'head')
    sk.attach(dome('helmet_strap', hc, (HR[0] + 0.07, HR[1] + 0.07, HR[2] + 0.07), D, el=(19, 27), thick=0.3, nu=28,
                   nv=2), 'head')
    sk.attach(dome('goggle_frame', hc, (HR[0] + 0.3, HR[1] + 0.29, HR[2] + 0.28), M['team'], az=(-58, 58),
                   el=(12, 38), thick=0.55, nu=14, nv=3), 'head')
    for a0, a1 in ((-50, -5), (5, 50)):
        sk.attach(dome(f'goggle_lens_{a0}', hc, (HR[0] + 0.42, HR[1] + 0.41, HR[2] + 0.38), M['lens'], az=(a0, a1),
                       el=(15.5, 34.5), thick=0.15, nu=6, nv=3), 'head')
    for y in (-1, 1):
        sk.attach(rod(f'chin_strap_{y}', (0.6, y * 2.0, 31.3), (1.5, y * 1.2, 29.9), 0.14, 0.14, D, segs=6), 'head')
    # The pack on the back, two spare rockets standing in it, their dark warheads up behind the head: as painted (the
    # critical round 3), two tall pointed tips rising side by side behind the helmet to about its middle.
    sk.attach(box('pack', (-3.1, -0.4, 23.0), (2.3, 4.8, 6.2), D, bevel=0.45, segs=2), 'chest')
    sk.attach(box('pack_flap', (-3.35, -0.4, 26.2), (2.1, 4.9, 0.8), V, bevel=0.3), 'chest')
    for y in (1.15, -1.15):
        base = (-3.55, y, 23.0)
        sk.attach(rod(f'spare_{y}', base, (-3.7, y, 28.2), 0.82, 0.82, M['tube'], segs=14), 'chest')
        sk.attach(rod(f'spare_band_{y}', (-3.69, y, 27.6), (-3.7, y, 28.3), 0.86, 0.86, M['tube_dark'], segs=14),
                  'chest')
        sk.attach(lathe(f'warhead_{y}', frame((-3.7, y, 28.25), ry(-90)),
                        [(0.0, 0.84), (0.5, 0.86), (1.4, 0.72), (2.6, 0.5), (3.8, 0.25), (4.6, 0.08), (4.9, 0.02)],
                        M['warhead'], segs=14), 'chest')


# The launcher on the right shoulder, pointing forward and a little in across the body, its front a little down
# (G7-N-RM7 at the model's scale: rear 8.8 su behind the middle, mouth 14.6 ahead; the critical round 2: lowered 1 su
# where it rests on the shoulder and pitched 2.5 degrees down, the mouth 1.6 su lower, as painted), 23.5 su from the
# rear bell to the mouth; the two wide bands where the painting has them: a tenth to three tenths from the back and
# two thirds to nine tenths along.
LAUNCHER = frame((-8.79, -4.749, 29.701), rz(4.4) @ ry(2.5))
L_LEN = 23.5
L_R = 1.0


def launcher(M, f):
    """The launcher, the same tube front to back (a dark olive-grey tube, an open flared bell at the rear, a thick
    muzzle ring at the front, a sight block with a short scope on its left, a pistol grip and a fore grip below, two
    wide player-colour bands): built along +X from its rear (x = 0), placed by `f`; the empty `muzzle` at its
    mouth."""
    T, TD, B = M['tube'], M['tube_dark'], M['team']
    R = L_R

    def seg(name, x0, x1, r0, r1, mat, segs=22):
        return cylinder(name, f @ frame((x0, 0, 0)), r0, x1 - x0, mat, segs=segs, r2=r1)
    objs = [
        lathe('launcher_bell', f, [(0.0, 1.27), (0.15, 1.4), (0.7, 1.32), (1.6, 1.1), (2.4, 1.06)], TD),
        lathe('launcher_bell_hole', f, [(-0.02, 1.05), (0.6, 0.88)], M['sole']),
        seg('launcher_band_rear', 2.0, 7.6, R + 0.04, R + 0.04, B),
        seg('launcher_tube', 7.5, 15.2, R, R, T),
        seg('launcher_band_front', 15.1, 20.6, R + 0.04, R + 0.04, B),
        # the mouth: a thick ring, open, the bore dark inside it (G7-N-RM7)
        ring_lathe('launcher_mouth', f, [(20.5, 1.0), (20.8, 1.3), (23.1, 1.3)], TD),
        ring_lathe('launcher_lip', f, [(23.05, 1.31), (23.42, 1.23), (23.52, 1.06), (23.52, 0.86)], M['muzzle_ring']),
        lathe('launcher_bore', f @ frame((21.2, 0, 0)), [(0.0, 0.0), (0.0, 0.84), (2.34, 0.86)], M['bore'],
              caps=None),
        seg('launcher_ring_rear', 7.5, 8.0, R + 0.12, R + 0.12, TD),
        seg('launcher_ring_front', 14.7, 15.2, R + 0.12, R + 0.12, TD),
    ]
    # The sight block on the tube's left, a short scope on it; the grips below.
    sight = f @ frame((13.9, 1.1, 0.8))
    objs.append(geo.rbox('launcher_sight', U.p(sight.translation), (s_(3.0), s_(1.2), s_(1.5)), TD, bevel=s_(0.3)))
    objs.append(cylinder('launcher_scope', f @ frame((12.7, 1.25, 1.9)), 0.42, 3.0, TD, segs=12))
    objs.append(cylinder('launcher_scope_eye', f @ frame((12.3, 1.25, 1.9)), 0.5, 0.5, TD, segs=12))
    objs.append(geo.rbox('launcher_grip_block', U.p(at(f, (13.4, 0, -0.95))), (s_(2.6), s_(0.9), s_(0.7)), TD,
                         bevel=s_(0.2)))
    for name, x, length in (('launcher_grip', 13.8, 2.2), ('launcher_fore_grip', 16.4, 1.8)):
        objs.append(rod(name, at(f, (x, 0, -0.9)), at(f, (x - 0.35, 0, -0.9 - length)), 0.48, 0.5, TD))
    objs.append(geo.rbox('launcher_shoulder_pad', U.p(at(f, (9.2, 0, -0.85))), (s_(3.0), s_(1.6), s_(0.6)), TD,
                         bevel=s_(0.25)))
    objs.append(geo.empty('muzzle', U.p(at(f, (L_LEN + 0.1, 0, 0)))))
    return objs


HOLD_ROCKETMAN = {   # the fists' middles on the grips, the elbows' poles
    'r': (at(LAUNCHER, (13.65, 0, -2.15)), (0.0, -6.2, 17.3)),      # the elbow tucked in under the pad, as painted
    'l': (at(LAUNCHER, (16.2, 0, -1.9)), (3.0, 7.5, 17.0)),
}


# ---------------------------------------------------------------------------------------------- Field Engineer

FE_K = 0.97


def field_engineer_figure(sk, M):
    """Repairs and builds, carries no weapon: dark coveralls, a dark grey work vest with two thin player-colour
    reflective stripes across the chest and back, a glossy grey-olive hard hat with a brim, a lit headlamp and ear
    defenders, the face below, brown leather gauntlets, two dark gas bottles on a frame on his back with a valve and
    gauge and a hose to the torch in his right hand, the toolbox on his left shoulder (G3-P-FE). No shoulder pads: the
    concept has none."""
    k = FE_K
    C, V, D = M['coverall'], M['workvest'], M['dark']
    cfg = dict(legs='coverall', trunk='coverall', arms='coverall', hands='gauntlet', boots='workboot', hem='cuff',
               boot_kind='pull', k_leg=1.03, k_arm=k, k_body=k, cuff_r=1.32, cuff_len=1.6, k_hand=1.06, boot_top=6.3,
               boot_k=0.98, knee=1.32)
    body(sk, M, cfg)
    # The work vest: open at the neck, wide straps over the shoulders, two thin stripes across the chest and back.
    vest = [(20.2, 0.18, 2.62, 2.55, 3.55), (22.0, 0.2, 2.68, 2.52, 3.62), (24.0, 0.25, 3.0, 2.68, 3.85),
            (26.0, 0.25, 3.05, 2.78, 3.82), (27.5, 0.22, 2.62, 2.65, 3.15), (28.15, 0.22, 2.1, 2.25, 2.0)]
    sk.attach(trunk('vest', vest, V, pw=2.5), 'chest')
    for z in (23.15, 25.0):          # two broad bands (the painting's: each about 1 su tall, 1 su apart)
        sk.attach(band(f'stripe_{z}', [interp(vest, z - 0.5, 0.07), interp(vest, z + 0.5, 0.07)], 0.3, M['team'],
                       pw=2.5), 'chest')
    sk.attach(box('vest_zip', (3.25, 0, 24.0), (0.2, 0.22, 6.6), D, rot=(0, 10, 0)), 'chest')
    sk.attach(band('tool_belt', [(18.5, 0.12, 2.38, 2.6, 3.55), (19.5, 0.12, 2.36, 2.55, 3.5)], 0.6, D), 'pelvis')
    for y, x in ((-2.1, 1.85), (2.1, 1.85)):
        sk.attach(box(f'pouch_{y}', (x, y, 18.1), (1.1, 1.3, 1.8), D, bevel=0.25), 'pelvis')
    sk.attach(box('radio', (0.35, 3.55, 18.4), (1.4, 0.9, 2.3), D, bevel=0.25), 'pelvis')
    sk.attach(rod('radio_aerial', (0.3, 3.6, 19.5), (0.2, 3.65, 21.6), 0.12, 0.1, D, segs=6), 'pelvis')
    # The hard hat: a glossy shell with a ridge over the crown, a brim all round (wider at the front), the lamp on its
    # front (a fixed warm light that lights nothing), ear defenders on arms from the hat's sides.
    hc = (0.35, 0, 33.2)
    HR = (2.4, 2.26, 2.12)
    sk.attach(dome('hardhat', hc, HR, M['hardhat'], el=(-2, 89), thick=0.4, nu=28, nv=9), 'head')
    ridge = [tuple(Vector(hc) + Vector((HR[0] * math.cos(math.radians(e)), 0, HR[2] * math.sin(math.radians(e)))))
             for e in (12, 40, 70, 100, 130, 160)]
    sk.attach(tube('hat_ridge', ridge, 0.34, 0.3, M['hardhat'], segs=8, flat=0.6, up=(0, 1, 0)), 'head')
    # the brim: a peak at the front, a narrow lip round the sides and back
    brim = [arc_pts((hc[0] + 0.3, 0, hc[2] - 0.1 + dz), X, Y, HR[0] + 0.5, HR[0] + 0.05, HR[1] + 0.42,
                    HR[1] + 0.42, 28, 2.0) for dz in (0.0, 0.26)]
    brim_in = [arc_pts((hc[0], 0, hc[2] - 0.1 + dz), X, Y, HR[0] - 0.1, HR[0] - 0.1, HR[1] - 0.1, HR[1] - 0.1, 28,
                       2.0) for dz in (0.24, 0.0)]
    sk.attach(loft('brim', brim + brim_in, M['hardhat'], None, wrap=True, sharp=50), 'head')
    sk.attach(box('lamp_housing', (2.72, 0, 33.95), (0.95, 1.2, 0.95), D, bevel=0.3, rot=(0, -20, 0)), 'head')
    sk.attach(ball('lamp', (3.18, 0, 33.97), (0.26, 0.5, 0.46), M['lamp'], segs=12, rings=8), 'head')
    for y in (-1, 1):
        sk.attach(ball(f'ear_cup_{y}', (0.4, y * 2.2, 31.55), (1.15, 0.72, 1.4), M['cup'], segs=16, rings=8),
                  'head')
        sk.attach(rod(f'ear_arm_{y}', (0.35, y * 2.3, 32.8), (0.35, y * 2.45, 33.6), 0.22, 0.22, D, segs=6), 'head')
    # The back frame and two gas bottles side by side, a valve and a gauge on top.
    sk.attach(box('back_frame', (-2.95, -1.0, 22.4), (0.8, 4.4, 7.6), D, bevel=0.3), 'chest')
    bx, by, z0, z1 = -4.65, -1.8, 15.9, 26.8          # the bottles: their middle line, their feet and shoulders
    for y in (by - 1.2, by + 1.2):
        sk.attach(rod(f'bottle_{y}', (bx, y, z0), (bx, y, z1), 1.18, 1.18, M['bottle'], segs=18), 'chest')
        sk.attach(ball(f'bottle_top_{y}', (bx, y, z1), (1.18, 1.18, 0.8), M['bottle'], segs=18, rings=8), 'chest')
        sk.attach(ball(f'bottle_foot_{y}', (bx, y, z0), (1.18, 1.18, 0.5), M['bottle'], segs=18, rings=6), 'chest')
        sk.attach(rod(f'bottle_valve_{y}', (bx, y, z1 + 0.6), (bx, y, z1 + 1.6), 0.35, 0.32, M['brass'], segs=8),
                  'chest')
    sk.attach(ball('bottle_gauge', (bx, by - 1.2, z1 + 1.95), (0.5, 0.5, 0.5), M['steel'], segs=12, rings=8), 'chest')
    sk.attach(rod('bottle_knob', (bx, by + 1.2, z1 + 1.6), (bx, by + 1.2, z1 + 2.05), 0.42, 0.42, M['brass'],
                  segs=8), 'chest')
    for z in (z0 + 1.9, z1 - 2.1):
        sk.attach(box(f'bottle_strap_{z}', (-4.42, by, z), (3.45, 5.0, 0.6), D, bevel=0.15), 'chest')
    # The hose from the valve, down the right side of the back in a loop and round to the torch's tail.
    hose = [(bx, by - 1.2, z1 + 1.6), (-5.2, -3.3, z1 + 0.8), (-5.4, -4.6, 23.0), (-5.0, -5.4, 18.5),
            (-4.3, -5.8, 15.0), (-3.1, -5.4, 14.5), TORCH_TAIL]
    sk.attach(tube('hose', hose, 0.3, 0.3, M['hose'], segs=8), 'chest')


# The torch in the right hand, low at his side by the thigh (the arm hanging, G3-P-FE), pointing forward and a little
# down; its tail, where the hose joins, behind the hand. As painted (the critical round 3): a steel tube about 0.9 su
# thick, a brass valve body by the hand, the nozzle bent down at the tip with the small flame; the tube turned a little
# in across the thigh and less steep than round 2's, so its bend and flame fall about where the painting has them,
# and 0.3 su clear of the thigh through the run. Local frame: +X along the torch to the nozzle, the origin at the
# middle of the grip.
TORCH = frame((-0.2, -4.85, 16.6), rz(5) @ ry(12))
TORCH_TAIL = at(TORCH, (-2.0, 0, 0))


def torch(M):
    St, B = M['steel'], M['brass']
    bend = [at(TORCH, q) for q in ((4.6, 0, 0), (5.1, 0, -0.07), (5.45, 0, -0.32), (5.66, 0, -0.78))]
    return [
        rod('torch_grip', at(TORCH, (-2.0, 0, 0)), at(TORCH, (1.2, 0, 0)), 0.5, 0.48, St),
        # the valve body just out of the fist, a knob on top
        rod('torch_valve', at(TORCH, (1.05, 0, 0)), at(TORCH, (2.15, 0, 0)), 0.62, 0.6, B, segs=14),
        rod('torch_knob', at(TORCH, (1.6, 0, 0.4)), at(TORCH, (1.6, 0, 1.0)), 0.24, 0.24, B, segs=8),
        rod('torch_tube', at(TORCH, (2.1, 0, 0)), at(TORCH, (4.65, 0, 0)), 0.45, 0.43, St, segs=12),
        tube('torch_bend', bend, 0.43, 0.4, St, segs=12),
        # the nozzle, bent down from the tube, the flame at its tip
        rod('torch_nozzle', at(TORCH, (5.63, 0, -0.72)), at(TORCH, (6.15, 0, -2.08)), 0.36, 0.26, B, segs=10),
        ball('torch_flame', at(TORCH, (6.27, 0, -2.4)), (0.32, 0.32, 0.32), M['flame']),
    ]


# The toolbox on his left shoulder, carried with his left hand (the user, 2026-12-16: "a little bigger", on his
# shoulder, carried with one hand). G3-P-FE at the model's scale (the critical round 2: 13 % bigger than round 1's,
# lower on the shoulder and further back, so the head stands in front of it): 10.2 su long, its long side turned to
# show (the handle runs across the screen, a little down to the right, as painted), sunk onto the shoulder beside the
# head, the left hand up at its far end. A thinner blue lid over a deep dark body: the painting shows the body's dark
# side as large as the lid. Local frame: +X its length, +Z up, the origin at its bottom's middle.
BOX_L, BOX_W, BOX_H, LID_H = 10.2, 4.5, 7.1, 2.15
TOOLBOX = frame((-0.2, 5.25, 25.3), rz(30) @ rx(-8))


def toolbox(M):
    """The toolbox: a player-colour lid (its top and deep skirt, as painted) over a dark body, a dark handle on top,
    dark latches at the seam, the lid's recessed top."""
    T = M['team']
    l, w, h, lid = BOX_L, BOX_W, BOX_H, LID_H
    body_h = h - lid
    objs = [
        geo.rbox('toolbox_body', Vector((0, 0, body_h / 2)) * U.k, (s_(l - 0.1), s_(w - 0.1), s_(body_h)), M['box'],
                 bevel=s_(0.35)),
        geo.rbox('toolbox_lid', Vector((0, 0, body_h + lid / 2)) * U.k, (s_(l), s_(w), s_(lid)), T, bevel=s_(0.45)),
        geo.rbox('toolbox_lid_top', Vector((0, 0, h + 0.05)) * U.k, (s_(l - 1.4), s_(w - 1.2), s_(0.3)), T,
                 bevel=s_(0.12)),
        geo.rbox('toolbox_handle', Vector((0, 0, h + 0.8)) * U.k, (s_(4.1), s_(0.65), s_(0.5)), M['latch'],
                 bevel=s_(0.16)),
        # a pale label on the body's front, at its far end (G3-P-FE)
        geo.rbox('toolbox_label', Vector((l / 2 - 1.7, -(w / 2 - 0.02), body_h * 0.5)) * U.k,
                 (s_(1.5), s_(0.1), s_(1.6)), M['label'], bevel=s_(0.04)),
    ]
    for x in (-1.8, 1.8):
        objs.append(geo.rbox(f'toolbox_post_{x}', Vector((x, 0, h + 0.42)) * U.k, (s_(0.6), s_(0.6), s_(0.8)),
                             M['latch']))
    for x in (-2.85, 2.85):
        for y in (-1, 1):
            objs.append(geo.rbox(f'toolbox_latch_{x}_{y}', Vector((x, y * (w / 2 + 0.05), body_h + 0.1)) * U.k,
                                 (s_(0.8), s_(0.35), s_(1.0)), M['latch'], bevel=s_(0.1)))
    put(objs, TOOLBOX)
    return objs


# His head leans to his right, away from the box, the chin up a little (the face shows under the brim).
HEAD_FIELD_ENGINEER = [((0, 1, 0), -19.0), ((1, 0, 0), 8.0), ((0, 0, 1), -6.0)]

HOLD_FIELD_ENGINEER = {
    'r': (at(TORCH, (0.0, 0, 0.1)), (-8.0, -5.0, 22.0)),
    'l': (at(TOOLBOX, (BOX_L / 2 + 0.45, 0.4, BOX_H - 1.0)), (2.0, 11.0, 24.0)),
}


# ---------------------------------------------------------------------------------------------- Drone Operator

DO_K = 0.78      # a woman (the user, 2026-12-16: "Lets make the drone operator a woman"): slim arms, a narrower waist


def drone_operator_figure(sk, M):
    """She carries one explosive drone, launches it and flies it; no weapon (drone_operator.md). Grey fatigues with
    dark knee pads, a light grey armour vest of plates outlined with thick player-colour piping, big rounded
    player-colour shoulder pads, a light grey helmet with a small clear visor over her eyes, the face below, a ponytail,
    the controller in both hands at the chest, the folded drone on a tall frame on her back (G7-N-DO2)."""
    k = DO_K
    A, D, T = M['do_vest'], M['dark'], M['team']
    cfg = dict(legs='do_suit', trunk='do_suit', arms='do_suit', hands='glove', boots='laceboot', hem='bloused',
               cargo=True, k_leg=0.92, k_arm=k, k_body=0.92, waist=0.9, hips=1.0, woman=True, boot_top=5.9,
               boot_k=0.9, k_hand=0.92)
    body(sk, M, cfg)
    for side in 'lr':
        s = 1 if side == 'l' else -1
        y = s * HIP
        sk.attach(dome(f'knee_pad_{side}', (0.42, y, 10.15), (1.5, 1.42, 1.62), M['do_pad'], az=(-80, 80),
                       el=(-66, 70), thick=0.42, nu=14, nv=8), f'knee_{side}')
        shoulder_pad(sk, M, side, (0.12, 3.9, 27.35), (1.72, 1.8, 1.82), T, low=-55.0, high=12.0, tilt=10, rim=T)
    # The armour vest: a chest plate and a belly plate over the chest and back, the player-colour piping round their
    # edges, up the front and round the collar (G7-N-DO2's blue outlines).
    sk.attach(trunk('vest_chest', [(23.2, 0.25, 2.75, 2.55, 3.55), (24.6, 0.3, 2.98, 2.65, 3.7),
                                   (26.0, 0.3, 3.0, 2.72, 3.75), (27.3, 0.25, 2.65, 2.62, 3.25),
                                   (28.1, 0.22, 2.0, 2.2, 2.0)], A, pw=2.6), 'chest')
    sk.attach(trunk('vest_belly', [(19.9, 0.15, 2.45, 2.42, 3.25), (21.3, 0.18, 2.5, 2.45, 3.3),
                                   (22.9, 0.22, 2.68, 2.5, 3.45)], A, pw=2.6), 'spine')
    for name, rows, joint in (
            ('piping_chest', [(22.95, 0.25, 2.86, 2.65, 3.62), (23.5, 0.25, 2.9, 2.67, 3.65)], 'chest'),
            ('piping_belly', [(19.65, 0.15, 2.56, 2.53, 3.35), (20.2, 0.15, 2.58, 2.53, 3.37)], 'spine'),
            ('piping_collar', [(27.85, 0.24, 2.4, 2.5, 2.72), (28.15, 0.22, 2.16, 2.32, 2.2)], 'chest')):
        sk.attach(band(name, rows, 0.3, T, pw=2.6), joint)
    # the seam down the middle of the chest plate, and each half's outline from the collar out and down its side
    sk.attach(tube('piping_middle', [(2.55, 0, 27.7), (3.22, 0, 25.8), (3.2, 0, 23.4)], 0.24, 0.24, T, segs=8),
              'chest')
    for y in (-1, 1):
        sk.attach(tube(f'piping_out_{y}', [(1.9, y * 2.15, 27.95), (2.55, y * 2.75, 26.9), (2.95, y * 2.55, 25.2),
                                           (2.75, y * 2.75, 23.4)], 0.25, 0.25, T, segs=8), 'chest')
        sk.attach(tube(f'piping_side_{y}', [(2.2, y * 3.22, 27.3), (1.42, y * 3.68, 25.3), (0.92, y * 3.62, 23.4)],
                       0.25, 0.25, T, segs=8), 'chest')
    sk.attach(band('belt', [(18.6, 0.12, 2.35, 2.55, 3.55), (19.5, 0.12, 2.33, 2.5, 3.5)], 0.6, D), 'pelvis')
    # The flap over the groin, hung from the belt, its edge in player colour (the painting's blue V).
    flap = frame((2.45, 0, 16.9), (0, -8, 0))
    outer = [(-1.4, 1.5), (1.4, 1.5), (1.2, -0.5), (0, -1.85), (-1.2, -0.5)]
    sk.attach(slab('flap_edge', outer, 0.5, T, flap), 'pelvis')
    sk.attach(slab('flap', [(yy * 0.74, zz * 0.74 + 0.2) for yy, zz in outer], 0.62, A, flap), 'pelvis')
    # The helmet: a light grey shell, a rim at the brow, side pads over the ears, a small clear visor over the eyes, a
    # dark mount on the front; the ponytail out under its back.
    hc = (0.3, 0, 32.95)
    HR = (2.42, 2.28, 2.25)

    def low(a):
        a = abs(a)
        return 12.0 - 40.0 * min(1.0, a / 90.0) + 3.0 * max(0.0, (a - 120.0) / 60.0)
    sk.attach(dome('helmet', hc, HR, M['do_helmet'], el=(0, 89), thick=0.45, nu=28, nv=9, el0=low), 'head')
    sk.attach(dome('helmet_rim', hc, (HR[0] + 0.1, HR[1] + 0.1, HR[2] + 0.08), M['do_helmet'], az=(-75, 75),
                   el=(9, 15), thick=0.4, nu=16, nv=1), 'head')
    sk.attach(box('helmet_mount', (2.6, 0, 34.0), (0.5, 1.1, 0.9), D, bevel=0.2, rot=(0, -35, 0)), 'head')
    for y in (-1, 1):
        sk.attach(ball(f'helmet_side_{y}', (0.45, y * 2.15, 32.0), (0.95, 0.42, 0.95), M['do_helmet'], segs=14,
                       rings=8), 'head')
    sk.attach(dome('visor', (0.6, 0, 32.5), (2.45, 2.12, 2.0), M['glass'], az=(-58, 58), el=(-4, 10), thick=0.12,
                   nu=14, nv=2), 'head')
    pony = [(-1.5, 0, 32.6), (-2.45, 0, 31.7), (-2.85, 0, 30.0), (-2.75, 0, 28.2)]
    sk.attach(tube('ponytail', pony, 0.62, 0.3, M['hair'], segs=8), 'head')


# The controller in both hands at the chest, tilted toward her face. Local frame: +Y across, +Z out of its face.
CONTROLLER = frame((4.3, 0.9, 21.9), rz(-25) @ ry(-45))
CTRL_W = 5.2


def controller(M):
    w = CTRL_W
    objs = [geo.rbox('controller', Vector((0, 0, 0)) * U.k, (s_(2.5), s_(w), s_(1.3)), M['gun'], bevel=s_(0.42)),
            geo.rbox('controller_screen', Vector((0.15, 0, 0.62)) * U.k, (s_(1.5), s_(2.4), s_(0.12)), M['glass'],
                     bevel=s_(0.05))]
    for y in (-1, 1):
        objs.append(geo.rbox(f'controller_grip_{y}', Vector((-0.5, y * (w / 2 - 0.5), -0.3)) * U.k,
                             (s_(1.6), s_(1.4), s_(1.1)), M['gun'], bevel=s_(0.42)))
        objs.append(geo.limb(f'controller_antenna_{y}', Vector((-0.8, y * (w / 2 - 0.9), 0.3)) * U.k,
                             Vector((-1.1, y * (w / 2 - 0.8), 2.7)) * U.k, s_(0.16), s_(0.12), M['dark'], segs=6))
    put(objs, CONTROLLER)
    return objs


def stowed_drone(sk, M):
    """The folded drone on its tall carrier frame on her back (not the flying Drone, its own asset): two light grey
    rails from the hips to above the shoulders, the drone's grey body upright in their top behind her head, a dark
    panel on its side, a player-colour strap round the frame, four arms to white-grey rotor rings: the two upper ones
    out from the drone's sides at head height, the two lower ones out from the rails' feet at the hips (G7-N-DO2: seen
    from the south-east the upper left ring stands above her head, the upper right and the lower right down her right
    side, the lower left hidden behind her)."""
    G, D, T, F, R = M['drone'], M['dark'], M['team'], M['frame'], M['rotor']
    for y in (-1.3, 1.3):
        sk.attach(rod(f'rail_{y}', (-3.0, y, 18.4), (-3.3, y, 34.3), 0.33, 0.33, F, segs=10), 'chest')
        sk.attach(ball(f'rail_cap_{y}', (-3.3, y, 34.3), (0.42, 0.42, 0.42), F), 'chest')
    for z in (19.5, 27.4):
        sk.attach(rod(f'rail_cross_{z}', (-3.05, -1.45, z), (-3.05, 1.45, z), 0.28, 0.28, F, segs=8), 'chest')
    sk.attach(box('back_plate', (-2.6, 0, 24.0), (0.9, 3.4, 7.0), D, bevel=0.3), 'chest')
    sk.attach(box('drone_body', (-4.55, -0.2, 30.4), (2.4, 3.4, 6.8), G, bevel=0.8, segs=3), 'chest')
    sk.attach(box('drone_panel', (-4.65, -1.93, 30.3), (1.5, 0.2, 4.8), D, bevel=0.1), 'chest')
    sk.attach(box('drone_nose', (-4.55, -0.2, 26.4), (1.8, 2.6, 1.6), D, bevel=0.4), 'chest')
    sk.attach(band('drone_strap', [(25.9, -3.9, 1.55, 1.6, 2.05), (26.9, -3.9, 1.55, 1.6, 2.05)], 0.3, T, n=20,
                   pw=3.0), 'chest')
    # The rotor rings: centres (base su) and the arm's root.
    rotors = [((-4.4, 4.6, 33.0), (-4.5, 1.4, 32.6)), ((-4.4, -4.6, 33.0), (-4.5, -1.8, 32.6)),
              ((-5.0, -5.6, 19.6), (-3.1, -1.3, 19.6)), ((-5.0, 5.6, 19.6), (-3.1, 1.3, 19.6))]
    for i, (c, root) in enumerate(rotors):
        sk.attach(rod(f'drone_arm_{i}', root, c, 0.4, 0.34, G, segs=10), 'chest')
        sk.attach(ring(f'rotor_guard_{i}', (2.05, 2.05), 0.3, R, frame(c), flat=1.4), 'chest')
        sk.attach(rod(f'rotor_hub_{i}', (c[0], c[1], c[2] - 0.4), (c[0], c[1], c[2] + 0.5), 0.42, 0.32, D, segs=10),
                  'chest')
        sk.attach(box(f'rotor_blade_{i}', (c[0], c[1], c[2] + 0.4), (3.6, 0.45, 0.14), D, rot=(0, 0, 35 + 50 * i)),
                  'chest')


HOLD_DRONE_OPERATOR = {
    'r': (at(CONTROLLER, (-0.15, -(CTRL_W / 2 - 0.45), -0.4)), (-3.0, -9.0, 19.0)),
    'l': (at(CONTROLLER, (-0.15, CTRL_W / 2 - 0.45, -0.4)), (-3.0, 9.0, 19.0)),
}


# ------------------------------------------------------------------------------------------------------ build

def wrist_place(side, hand, pole):
    """The wrist place (base su) that puts the fist's middle at `hand` at the idle, the elbow bending toward `pole`:
    the rig's two-bone IK (rig.Skeleton.ik) solved from the idle's shoulder, a few times over, since the fist hangs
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
    """{side: (fist's middle, elbow pole)} to the biped's {side: (wrist place, elbow pole)}."""
    return {side: (wrist_place(side, hand, pole), pole) for side, (hand, pole) in holds.items()}


def stance(sk):
    """The idle's legs and trunk: the biped's (biped.stance) with the GDO's feet (ANKLES, TOE_OUT)."""
    sk.reset()
    sk.move('pelvis', (0, 0, -biped.PELVIS_DROP))
    sk.turn('pelvis', (0, 0, 1), biped.PELVIS_YAW)
    for side in 'lr':
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', ANKLES[side], biped.KNEE_POLE[side], (0, 1, 0))
        sk.set_world_rot(f'ankle_{side}', Matrix.Rotation(math.radians(TOE_OUT[side]), 3, 'Z').to_quaternion())
    sk.turn('chest', (0, 0, 1), -biped.PELVIS_YAW)


# The head in every frame: the chin a little up and the face turned a little to the right, toward the camera's usual
# side and the sun (the paintings show the faces; seen from the game's high camera a level head shows mostly helmet).
HEAD = [((0, 1, 0), -16.0), ((0, 0, 1), -18.0)]


def turn_head(sk, head):
    for axis, deg in head:
        sk.turn('head', axis, deg)


def animate(sk, hold, chest_turn=0.0, attach=None, speed=biped.REF_SPEED, head=HEAD, run_lift=None):
    """biped.animate with the GDO's idle stance (`stance`); `head` [(axis, degrees), ...] turns the head in every
    frame; `run_lift` {'l': (dx, dy, dz)} moves the left hand's hold and the joint `shield` by that much in the run."""
    stance(sk)
    sk.turn('chest', (0, 0, 1), chest_turn)
    turn_head(sk, head)
    biped.arms(sk, U, hold)
    if attach:
        attach()
    sk.key(1)
    chest_idle = sk.obj['chest'].matrix_world.copy()
    f = speed / biped.REF_SPEED
    run_hold = dict(hold)
    lift = (run_lift or {}).get('l')
    if lift:
        (target, pole), d = hold['l'], Vector(lift)
        run_hold['l'] = (Vector(target) + d, Vector(pole) + d)
    for k in range(biped.STRIDE_FRAMES):
        biped.run_legs(sk, k, chest_turn, speed)
        if lift:
            sk.move('shield', lift)      # the chest's frame: at the idle it is the world's
        turn_head(sk, head)
        sk.world_rot('chest')
        swing = 0.45 * biped.FOOT[k][0] * f
        biped.arms(sk, U, run_hold, sk.obj['chest'].matrix_world @ chest_idle.inverted(), swing)
        sk.key(2 + k)


def build(kind):
    """The model for one kind: `Asset` with the one part `body`. Timeline frame 1 is the idle; frames 2 to 9 the move
    (asset.toml)."""
    asset = geo.empty('Asset')
    body_part = geo.empty('body', parent=asset)
    M = materials()
    sk, hold, attach, chest_turn, head = BUILDERS[kind](body_part, M)
    animate(sk, hold, chest_turn, attach=attach, speed=SPEED[kind], head=head, run_lift=RUN_LIFT.get(kind))
    return asset


def _peacekeeper(shielded):
    def builder(body_part, M):
        # shield down, the shield hangs on a joint of its own under the chest (it keeps its face forward while the
        # run lifts it, RUN_LIFT), the left hand on its grip; shield up, on the left wrist
        sk = biped.skeleton(body_part, U, extra=() if shielded else [('shield', SHIELD_DOWN[0], 'chest')])
        peacekeeper_figure(sk, M)

        def attach():
            for o in carbine(M, carbine_frame(shielded), muzzle_point=not shielded):
                sk.attach_posed(o, 'wrist_r')
            for o in riot_shield(M, shield_frame(shielded)):
                sk.attach_posed(o, 'wrist_l' if shielded else 'shield')
        return sk, hand_holds(hold_peacekeeper(shielded)), attach, 0.0, HEAD
    return builder


def _rocketman(body_part, M):
    sk = biped.skeleton(body_part, U)
    rocketman_figure(sk, M)

    def attach():
        for o in launcher(M, LAUNCHER):
            sk.attach_posed(o, 'chest')
    return sk, hand_holds(HOLD_ROCKETMAN), attach, 0.0, HEAD


def _field_engineer(body_part, M):
    sk = biped.skeleton(body_part, U)
    field_engineer_figure(sk, M)

    def attach():
        for o in torch(M):
            sk.attach_posed(o, 'wrist_r')
        for o in toolbox(M):
            sk.attach_posed(o, 'chest')
    return sk, hand_holds(HOLD_FIELD_ENGINEER), attach, 0.0, HEAD_FIELD_ENGINEER


def _drone_operator(body_part, M):
    sk = biped.skeleton(body_part, U)
    drone_operator_figure(sk, M)
    stowed_drone(sk, M)

    def attach():
        for o in controller(M):
            sk.attach_posed(o, 'wrist_r')
    return sk, hand_holds(HOLD_DRONE_OPERATOR), attach, 0.0, HEAD


# Running, the Peacekeeper carries the lowered shield higher and a little forward, so the knees rise under it.
RUN_LIFT = {'peacekeeper': {'l': (2.5, 0.3, 3.5)}}

BUILDERS = {
    'drone_operator': _drone_operator,
    'field_engineer': _field_engineer,
    'peacekeeper': _peacekeeper(False),
    'peacekeeper_shielded': _peacekeeper(True),
    'rocketman': _rocketman,
}
