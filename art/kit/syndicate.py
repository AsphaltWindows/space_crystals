"""The Syndicate's infantry, one kit: the Guard, the Agent and the Grenadier (art/assets/guard, agent, grenadier).

Look: artifacts/art_director/style_guide.md > Syndicate, the concepts the user chose: the Guard S6-C-GU13, the Agent
S6-C-AG32, the Grenadier S6-C-GR187 (its launcher from the side: S6-C-GR159), artifacts/art_director/previews/; the
canon legs and stance, previews/syndicate/legs.jpg. Briefs: artifacts/art_director/briefs/{guard,agent,grenadier}.md.
Proportions: the block-outs the concepts were painted over (art/studies/0005_infantry/figures_syn5.py, and
figures_syn6.py's canon_legs for the legs): about 42 su to the top of the helmet, the wearer lifted about 5 su by
the leg extension (the critical round, 2026-12-17: the boots lowered 2.2 su over shorter posts, as painted; the
hips, the knees and the pads where they were); above the waist built to the paintings, which are bulkier than the block-outs (the fidelity pass,
2026-12-17: broader chest and shoulders, thicker arms and struts, the paintings' helmet and pack); the Guard a little
broader (k 1.05), the Agent (0.95) and the Grenadier (0.92) slimmer.

The skeleton is the faction's own, with the joint names of art/kit/biped.py, so rig.Skeleton poses it the same way;
biped's places don't fit the canon legs (hips at 25 su, knees at 17.2, the ground pad straight under the knee). From
each knee down, the shin, the boot, the footplate, the post, the leaf spring and the pad are one rigid piece (the
style guide), so the leg is two segments: the thigh, and the lower leg from the knee to the pad. The joint named
`ankle` is the pad's sole, the end the run's IK places on the ground. The idle is the canon stance: hips extended
and locked, thighs straight under an upright torso, knees slightly bent (the shin sloping back to the boot), the
boots pitched toe-down on their footplates, the pads set apart as painted (STANCE: the front pad forward and out,
the back one a little higher on screen). The move: a bounding run of 8 frames
on the stride's clock (biped.py's scheme: each pad planted through a slow part of the stride), drawn for this leg.

Colour masses, as painted: a dark figure (true-black jumpsuit, a dark vest or the Guard's armour plate over the front
of the chest, a dark glossy helmet), the player colour (TeamColor) on the jumpsuit's shoulders, upper sleeves, the
sides of the chest and the collar above the vest (the user, 2026-12-16: the gear keeps its own dark steel). Fixed
lights for every player (geo.light_material): the one green eye light on the right goggle lens (the user: "green eye
for everyone"), the amber cells of the power packs, the Agent's pick and the Grenadier's ready light, the Guard's red
laser. Front +X, the figure's left +Y, places in su.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Quaternion, Vector

from kit import geo
from kit.rig import Skeleton

U = geo.Units(1.0)
p, s_ = U.p, U.s

# The rest pose (= the idle stance). Su, the ground at z = 0.
E = 7.0                              # the leg extension: the block-out's human stands this much higher
PELVIS = (0.15, 0.0, 25.0)           # the hips' level
HIP_Y = 1.9
KNEE = (1.0, 2.6, 17.2)              # y: each knee's distance from the middle
PAD = (1.1, 2.9, 0.0)                # the `ankle` joint: the pad's sole, under the ball of the foot
ANKLE = (-2.1, 2.9, 7.5)             # the wearer's own ankle (no joint: rigid with the shin)
HEEL, TOE = (-2.5, 2.9, 7.2), (1.9, 3.0, 5.7)   # the boot low over a short post, as painted (the critical round)
SPINE, CHEST, NECK, HEAD = (0.1, 0.0, 26.8), (0.2, 0.0, 30.0), (0.3, 0.0, 35.2), (0.4, 0.0, 37.6)
SHOULDER_X, SHOULDER_Y, SHOULDER_Z = 0.1, 4.0, 34.9    # y scaled by the build k (the paintings' broad shoulders)
ELBOW_DZ, WRIST_DZ = 5.7, 5.1        # upper arm, forearm (biped's)
SIDES = (('l', 1), ('r', -1))


def materials():
    """Matched at 64 px to the concepts (art/tools/concept_match.py): a dark figure, the lit parts no brighter than
    the paintings' dark steel; the helmet and the Guard's plate a cool, glossy dark steel as painted."""
    return {
        'suit': geo.material('suit', '#2d2c2a', rough=0.78),                 # the true-black jumpsuit, matte as the
        # views paint it (0.55 put a satin stripe down the thighs at game size: the legs' Opus review, 2026-12-18)
        'helmet': geo.material('helmet', '#3b3f46', rough=0.3, metal=0.3, coat=0.35),   # the glossy helmet
        'mask': geo.material('mask', '#242423', rough=0.6),                  # the respirator, the goggle band
        'web': geo.material('webbing', '#2a2927', rough=0.7),                 # vest, harness, belt, pouches
        'frame': geo.material('frame', '#5c5a56', rough=0.5, metal=0.4),     # the machined exoskeleton: lighter than
        # the cloth, as the views paint it (was #4d4b48 / 0.45: at native the struts came out darker than the suit;
        # the legs' Fable review, 2026-12-18: frame 63, the legs' p95 84 against the concepts' tiles' 79)
        'steel': geo.material('steel', '#413f3c', rough=0.45, metal=0.45),    # packs, weapons
        'dark': geo.material('dark_steel', '#2b2a28', rough=0.4, metal=0.5),  # the laser's core and lug
        'plate': geo.material('plate', '#464a51', rough=0.34, metal=0.3),     # the Guard's chest armour
        'edge': geo.material('edge', '#585550', rough=0.45, metal=0.5),      # rings, rims, hubs: worn steel
        'bright': geo.material('bright', '#7d7970', rough=0.4, metal=0.5),   # small lit rims: the filter's
        'haft': geo.material('haft', '#5b5853', rough=0.16, metal=0.85),     # the pick's haft: dark steel, a bright edge
        'haft_cap': geo.material('haft_cap', '#8f8a7f', rough=0.3, metal=0.6),    # the butt cap, worn lighter
        'glove': geo.material('glove', '#373634', rough=0.42, metal=0.05, coat=0.2),   # the big gloves, a sheen
        'pick': geo.material('pick', '#4c4a47', rough=0.28, metal=0.7),      # the pick's points: dark steel, a sheen
        'rubber': geo.material('rubber', '#1c1b1a', rough=0.85),             # soles, pads, cables
        'boot': geo.material('boot', '#272624', rough=0.5, coat=0.12),       # the boots: black leather, a low sheen
        # (0.28 / coat 0.45 lit 1-px toe-cap glints far brighter than anything else at game size: the same review)
        'leaf': geo.material('leaf_steel', '#3f3d3a', rough=0.28, metal=0.65),  # leaf springs, leg struts: bright edges
        'glass': geo.material('glass', '#0e1113', rough=0.12, metal=0.3),     # the dark goggle lens
        'gun': geo.material('gun', '#605d59', rough=0.4, metal=0.5),          # the Grenadier's launcher, lighter
        'pistol': geo.material('pistol', '#2c2b29', rough=0.55, metal=0.25),  # the Agent's holstered pistol
        'shell': geo.material('shell', '#857b66', rough=0.3, metal=0.75),    # the grenades: dull bronze-brass (GR187)
        'team': geo.team_material(rough=0.45),
        'eye': geo.light_material('eye_light', '#5dff4a'),
        'eye_dim': geo.light_material('eye_halo', '#2a8a26'),           # the lens's glow round it
        'amber': geo.light_material('amber_light', '#ffa424'),
        'amber_dim': geo.light_material('amber_glow', '#c06a12'),        # the glow round the pick's core
        'laser': geo.light_material('laser_light', '#ff4a48'),           # as painted: a red a touch pink
        'laser_dim': geo.light_material('laser_glow', '#a3180f'),        # the glow round the laser's lens
        'laser_hot': geo.light_material('laser_hot', '#ffa8a0'),         # the hot centre of the lens
    }


# -- shapes -------------------------------------------------------------------------------------------------------

def frame_rot(direction, across=(0.0, 1.0, 0.0)):
    """A rotation turning +Z to `direction` and +X toward `across`."""
    z = Vector(direction).normalized()
    x = Vector(across)
    x = x - x.dot(z) * z
    if x.length < 1e-6:
        x = z.orthogonal()
    x.normalize()
    return Matrix((x, z.cross(x), z)).transposed()


def bar(name, a, b, w, d, mat, across=(0.0, 1.0, 0.0), bevel=0.15, taper=(1.0, 1.0)):
    """A box from a to b (su): w wide toward `across`, d deep across both; its far end scaled by `taper`."""
    a, b = Vector(a), Vector(b)
    bv = min(bevel, w / 2.5, d / 2.5)
    return geo.rbox(name, p((a + b) / 2), (s_(w), s_(d), s_((b - a).length)), mat, bevel=s_(bv),
                    rot=frame_rot(b - a, across), taper=taper)


def rod(name, a, b, r, mat, r2=None, segs=12):
    """A round bar from a to b (su), radius r (to r2 at b)."""
    return geo.limb(name, p(a), p(b), s_(r), s_(r if r2 is None else r2), mat, segs=segs)


def limb(name, a, b, r0, r1, mat, segs=12):
    """A tapered limb from a (radius r0) to b (r1), su."""
    return geo.limb(name, p(a), p(b), s_(r0), s_(r1), mat, segs=segs)


def disc(name, centre, axis, r, depth, mat, segs=14):
    c, ax = Vector(centre), Vector(axis).normalized()
    return rod(name, c - ax * depth / 2, c + ax * depth / 2, r, mat, segs=segs)


def ball(name, at, radii, mat, rot=None, segs=12, rings=8):
    return geo.ellipsoid(name, p(at), tuple(s_(v) for v in radii), mat, rot=rot, segs=segs, rings=rings)


def band(name, pts, w, t, mat, up=(0.0, 1.0, 0.0), steps=4):
    """A flat band along a smooth curve through `pts` (su): w wide toward `up`, t thick (straps, leaf springs)."""
    return geo.tube(name, [p(q) for q in pts], s_(w / 2), s_(w / 2), mat, segs=8, flat=t / w, up=up, steps=steps)


def cable(name, pts, r, mat, segs=8):
    return geo.tube(name, [p(q) for q in pts], s_(r), s_(r), mat, segs=segs)


def filleted(pts, radii, step=12.0):
    """A polyline through `pts` (su) with each inner corner rounded by its radius in `radii` (one per inner point,
    clamped to the segments' room), sampled about every `step` degrees along the arcs."""
    pts = [Vector(q) for q in pts]
    out = [pts[0]]
    for i in range(1, len(pts) - 1):
        a, b, c = pts[i - 1], pts[i], pts[i + 1]
        d1, d2 = (b - a).normalized(), (c - b).normalized()
        th = math.acos(max(-1.0, min(1.0, d1.dot(d2))))
        if th < 1e-3:
            out.append(b)
            continue
        r = radii[i - 1]
        room = 0.45 * min((b - a).length, (c - b).length)
        r = min(r, room / math.tan(th / 2))
        t = r * math.tan(th / 2)
        n1 = (d2 - d1 * d1.dot(d2)).normalized()
        t1 = b - d1 * t
        centre = t1 + n1 * r
        n = max(2, int(math.degrees(th) / step) + 1)
        for j in range(n + 1):
            ph = th * j / n
            out.append(centre - n1 * (r * math.cos(ph)) + d1 * (r * math.sin(ph)))
    out.append(pts[-1])
    return out


def flat_bar(name, pts, radii, w, t, mat, side=(0.0, 1.0, 0.0), bevel=0.12):
    """A flat bar (a leaf spring, a strap of steel) bent through `pts` (su) with tight rounded corners (`radii`, one
    per inner point): w wide in the bend's plane, t thick along `side`; its faces flat across, crisp-edged (a small
    chamfer), smooth along the bends."""
    path = filleted(pts, radii)
    sv = Vector(side).normalized()
    hw, ht, b = w / 2, t / 2, min(bevel, t / 3, w / 3)
    # the section, round the bar: (across the width, along the side) for 8 corners of the chamfered rectangle
    sec = [(hw, ht - b), (hw - b, ht), (-hw + b, ht), (-hw, ht - b), (-hw, -ht + b), (-hw + b, -ht), (hw - b, -ht),
           (hw, -ht + b)]
    frames = []
    for i, q in enumerate(path):
        tg = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        sd = (sv - tg * sv.dot(tg)).normalized()
        nw = sd.cross(tg).normalized()
        frames.append([q + nw * u + sd * v for u, v in sec])
    bm = bmesh.new()
    for k in range(8):                                    # each side of the section its own strip: crisp edges
        k2 = (k + 1) % 8
        col = [(bm.verts.new(p(f[k])), bm.verts.new(p(f[k2]))) for f in frames]
        for (a0, a1), (b0, b1) in zip(col, col[1:]):
            bm.faces.new((a0, a1, b1, b0)).smooth = True
    for f, rev in ((frames[0], True), (frames[-1], False)):
        cap = [bm.verts.new(p(c)) for c in f]
        bm.faces.new(list(reversed(cap)) if rev else cap).smooth = False
    return _obj(name, bm, mat)                            # wound outward: the section runs counter-clockwise


def lerp(a, b, t):
    return Vector(a).lerp(Vector(b), t)


def _obj(name, bm, mat):
    """An object from a bmesh, keeping each face's own smooth flag."""
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def panel(name, y0, y1, z_bot, z_top, x_front, thick, mat, ny=12, nz=6):
    """A curved plate on the front of the body (a vest, an armour plate): across y from y0 to y1 (su), up from
    z_bot(y) to z_top(y); its front surface at x_front(y, z), its back `thick` behind it. The faces smooth, the rim
    flat."""
    bm = bmesh.new()

    def sheet(off):
        rows = []
        for i in range(ny + 1):
            y = y0 + (y1 - y0) * i / ny
            zb, zt = z_bot(y), z_top(y)
            rows.append([bm.verts.new(p(x_front(y, z) - off, y, z))
                         for z in (zb + (zt - zb) * j / nz for j in range(nz + 1))])
        return rows

    F, B = sheet(0.0), sheet(thick)
    faces = []
    for i in range(ny):
        for j in range(nz):
            faces.append(bm.faces.new((F[i][j], F[i + 1][j], F[i + 1][j + 1], F[i][j + 1])))
            faces.append(bm.faces.new((B[i][j], B[i][j + 1], B[i + 1][j + 1], B[i + 1][j])))
    rim = []
    for i in range(ny):
        rim.append(bm.faces.new((F[i][0], B[i][0], B[i + 1][0], F[i + 1][0])))
        rim.append(bm.faces.new((F[i][nz], F[i + 1][nz], B[i + 1][nz], B[i][nz])))
    for j in range(nz):
        rim.append(bm.faces.new((F[0][j], F[0][j + 1], B[0][j + 1], B[0][j])))
        rim.append(bm.faces.new((F[ny][j], B[ny][j], B[ny][j + 1], F[ny][j + 1])))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in faces:
        f.smooth = True
    for f in rim:
        f.smooth = False
    rims = set(rim)
    seam = [e for e in bm.edges if any(f in rims for f in e.link_faces) and any(f not in rims for f in e.link_faces)]
    bmesh.ops.split_edges(bm, edges=seam)
    return _obj(name, bm, mat)


class Local:
    """Places in a frame: origin `o`, x along `fwd`, z toward `up`, y = z × x (su). For weapons and tools built
    where the idle pose puts them."""

    def __init__(self, o, fwd, up=(0.0, 0.0, 1.0)):
        x = Vector(fwd).normalized()
        z = Vector(up)
        z = (z - z.dot(x) * x).normalized()
        self.m = Matrix((x, z.cross(x), z)).transposed()
        self.o = Vector(o)

    def __call__(self, x, y, z):
        return self.o + self.m @ Vector((x, y, z))

    def box(self, name, at, size, mat, bevel=0.12, taper=(1.0, 1.0), turn=None):
        """A box centred at local `at`, `size` along local x, y, z; its +z face scaled by `taper`; `turn` a local
        rotation matrix first."""
        r = self.m @ (turn if turn is not None else Matrix.Identity(3))
        bv = min(bevel, min(size) / 2.5)
        return geo.rbox(name, p(self(*at)), tuple(s_(v) for v in size), mat, bevel=s_(bv), rot=r, taper=taper)

    def bar(self, name, a, b, w, d, mat, across=(0.0, 0.0, 1.0), bevel=0.12):
        return bar(name, self(*a), self(*b), w, d, mat, across=self.m @ Vector(across), bevel=bevel)

    def rod(self, name, a, b, r, mat, r2=None, segs=12):
        return rod(name, self(*a), self(*b), r, mat, r2, segs)

    def dir(self, v):
        return self.m @ Vector(v)


# -- the skeleton -------------------------------------------------------------------------------------------------

def rest(side, k=1.0):
    """A side's rest joints, su: hip, knee, ankle (the pad's sole), shoulder, elbow, wrist."""
    s = 1 if side == 'l' else -1
    sy = SHOULDER_Y * k
    return {'hip': (PELVIS[0], s * HIP_Y, PELVIS[2]), 'knee': (KNEE[0], s * KNEE[1], KNEE[2]),
            'ankle': (PAD[0], s * PAD[1], PAD[2]), 'shoulder': (SHOULDER_X, s * sy, SHOULDER_Z),
            'elbow': (SHOULDER_X, s * (sy + 0.3), SHOULDER_Z - ELBOW_DZ),
            'wrist': (SHOULDER_X, s * (sy + 0.4), SHOULDER_Z - ELBOW_DZ - WRIST_DZ)}


def skeleton(body, k=1.0):
    sk = Skeleton(body, U)
    sk.joint('pelvis', PELVIS)
    sk.joint('spine', SPINE, 'pelvis')
    sk.joint('chest', CHEST, 'spine')
    sk.joint('neck', NECK, 'chest')
    sk.joint('head', HEAD, 'neck')
    for side, s in SIDES:
        r = rest(side, k)
        sk.joint(f'hip_{side}', r['hip'], 'pelvis')
        sk.joint(f'knee_{side}', r['knee'], f'hip_{side}')
        sk.joint(f'ankle_{side}', r['ankle'], f'knee_{side}')
        sk.joint(f'shoulder_{side}', r['shoulder'], 'chest')
        sk.joint(f'elbow_{side}', r['elbow'], f'shoulder_{side}')
        sk.joint(f'wrist_{side}', r['wrist'], f'elbow_{side}')
    return sk


def arm_hold(side, k, elbow, yaw, pitch=0.0):
    """The wrist's place and the elbow's pole (su, at the idle) that put the elbow at `elbow` (brought onto the
    upper arm's reach from the shoulder) and the forearm `yaw` degrees inward from straight ahead, `pitch` up: for a
    weapon held along the forearm."""
    s = 1 if side == 'l' else -1
    r = rest(side, k)
    S = Vector(r['shoulder'])
    l1 = (Vector(r['elbow']) - S).length
    l2 = (Vector(r['wrist']) - Vector(r['elbow'])).length
    el = S + (Vector(elbow) - S).normalized() * l1
    a, b = math.radians(yaw), math.radians(pitch)
    d = Vector((math.cos(b) * math.cos(a), -s * math.cos(b) * math.sin(a), math.sin(b)))
    wr = el + d * l2
    pole = el + (el - (S + wr) / 2).normalized() * 6.0
    return tuple(wr), tuple(pole)


# -- the body, at rest ----------------------------------------------------------------------------------------------

def legs(sk, M, k):
    """The canon legs (style guide; figures_syn6.canon_legs, the painted N-GU7 legs; previews/syndicate/legs.jpg):
    full black cargo trousers (a pocket with a flap on the front of each thigh, a strap round its top) tucked into
    tall, chunky laced boots of glossy black leather, pitched toe-down on footplates and strapped to them over the
    instep and the toes; a short post from under the ball of the foot to a rubber pad on the ground; the
    exoskeleton's frame down the outside of each leg (a flat strut from the hip actuator to the knee's hub, a flat
    strut from the knee to a pin at the footplate's heel); and the leaf spring: a flat steel bar, wide and thin,
    bent into an angular "[" behind the leg: from the back of the shin strut under the knee's hub straight back, a
    tight corner, a long straight segment down and a little back behind the calf to a bend at the footplate's heel
    (clamped there to it), then a long diagonal down and forward, a rounded corner low behind the pad and into the
    pad's back."""
    for side, s in SIDES:
        hip, knee = Vector((PELVIS[0], s * HIP_Y, PELVIS[2])), Vector((KNEE[0], s * KNEE[1], KNEE[2]))
        ankle, heel, toe = (Vector((v[0], s * v[1], v[2])) for v in (ANKLE, HEEL, TOE))
        pad = Vector((PAD[0], s * PAD[1], PAD[2]))
        H, K = f'hip_{side}', f'knee_{side}'
        # the wearer's leg in full black cargo trousers
        sk.attach(limb(f'thigh_{side}', hip, knee, 1.72 * k, 1.36 * k, M['suit'], segs=16), H)
        sk.attach(ball(f'knee_{side}', knee + Vector((0.25, 0, 0)), (1.38 * k, 1.32 * k, 1.36 * k), M['suit']), K)
        sk.attach(limb(f'shin_{side}', knee, ankle, 1.36 * k, 1.05 * k, M['suit'], segs=14), K)
        td = (knee - hip).normalized()
        out = Vector((0.0, s, 0.0))
        for t, nm, w_, r_ in ((0.2, 'band', 0.5, 0.1),):
            c = lerp(hip, knee, t)
            r = (1.72 + (1.36 - 1.72) * t) * k
            sk.attach(limb(f'thigh_{nm}_{side}', c - td * w_ / 2, c + td * w_ / 2, r + r_, r + r_ * 0.9, M['web'],
                           segs=16), H)
        c = lerp(hip, knee, 0.5)
        r = (1.72 + (1.36 - 1.72) * 0.5) * k
        rad = Vector((0.72, s * 0.69, 0.0)).normalized()          # the thigh's front-outer quarter
        tan = Vector((-rad.y, rad.x, 0.0))
        pc = c + rad * (r + 0.12)
        sk.attach(bar(f'thigh_pocket_{side}', pc - td * 1.25, pc + td * 1.15, 1.75, 0.6, M['web'], across=tan,
                      bevel=0.22), H)
        fc = pc - td * 1.0 + rad * 0.1
        sk.attach(bar(f'thigh_flap_{side}', fc - td * 0.4, fc + td * 0.35, 1.9, 0.42, M['web'], across=tan,
                      bevel=0.14), H)
        # the boot: a tall laced shaft up the shin, the trouser bloused over its top; the foot pitched toe-down
        b0, b1 = ankle + Vector((0.1, 0, -0.3)), lerp(ankle, knee, 0.72)
        sk.attach(limb(f'boot_shaft_{side}', b1, b0, 1.42, 1.32, M['boot'], segs=16), K)
        bd = (b1 - b0).normalized()
        fwd = Vector((bd.z, 0.0, -bd.x)) if bd.z > 0 else Vector((-bd.z, 0.0, bd.x))
        if fwd.x < 0:
            fwd = -fwd
        sk.attach(limb(f'boot_collar_{side}', b1 - bd * 0.3, b1, 1.52, 1.52, M['boot'], segs=16), K)
        for i in range(6):                                         # the laces up the shaft's front
            t = 0.13 + 0.145 * i
            c = lerp(b0, b1, t) + fwd * (1.32 + 0.1 * t)
            sk.attach(bar(f'boot_lace_{side}{i}', c - Vector((0, 0.55, 0)) - bd * 0.14,
                          c + Vector((0, 0.55, 0)) + bd * 0.14, 0.26, 0.22, M['edge'], across=bd, bevel=0.07), K)
        u = (toe - heel).normalized()
        nd = Vector((u.z, 0.0, -u.x))                 # square to the sole, downward
        sk.attach(bar(f'boot_{side}', heel + nd * 0.1 - u * 0.15, toe + u * 0.45 + nd * 0.12, 2.35, 2.2, M['boot'],
                      across=(0, 1, 0), bevel=0.8, taper=(1.0, 0.9)), K)
        # the footplate under the sole, strapped over the instep and the toes
        pl0_ = pl0 = heel + nd * 1.05 - u * 0.5
        pl1 = toe + nd * 0.75 + u * 0.6
        sk.attach(bar(f'footplate_{side}', pl0, pl1, 2.6, 0.5, M['frame'], across=(0, 1, 0), bevel=0.15), K)
        for nm, t in (('boot_strap', 0.4), ('foot_strap', 0.7)):
            c = lerp(heel, toe, t)
            sk.attach(bar(f'{nm}_{side}', c - nd * 1.3, c + nd * 1.1, 2.5, 0.45, M['frame'], across=(0, 1, 0),
                          bevel=0.14), K)
            sk.attach(geo.rbox(f'boot_buckle_{nm}_{side}', p(c - nd * 0.55 + out * 1.3), (s_(0.55), s_(0.2), s_(0.5)),
                               M['edge'], bevel=s_(0.06)), K)
        # the post from under the ball of the foot to the pad, and the pad
        top = lerp(pl0_, pl1, (pad.x - pl0_.x) / (pl1.x - pl0_.x))
        sk.attach(rod(f'post_{side}', top, Vector((pad.x, pad.y, 0.6)), 0.42, M['frame']), K)
        sk.attach(rod(f'post_collar_{side}', Vector((pad.x, pad.y, 1.5)), Vector((pad.x, pad.y, 0.6)), 0.62,
                      M['frame'], r2=0.7), K)
        sk.attach(geo.rbox(f'pad_{side}', p(pad.x - 0.1, pad.y, 0.35), (s_(3.8), s_(2.3), s_(0.7)), M['rubber'],
                           bevel=s_(0.25), segs=2), f'ankle_{side}')
        # the frame: hip actuator, thigh strut, knee actuator and hub, the flat shin strut to a pin at the heel
        hip_a = Vector((PELVIS[0], s * 3.95, PELVIS[2]))
        knee_a = Vector((KNEE[0], s * 4.1, KNEE[2]))
        sk.attach(disc(f'hip_act_{side}', hip_a, (0, 1, 0), 1.05, 0.8, M['frame']), H)
        sk.attach(bar(f'thigh_strut_{side}', hip_a, knee_a, 1.1, 0.55, M['leaf'], across=(1, 0, 0), bevel=0.18), H)
        sk.attach(disc(f'knee_act_{side}', knee_a, (0, 1, 0), 0.95, 0.85, M['frame']), K)
        sk.attach(disc(f'knee_hub_{side}', knee_a + Vector((0, s * 0.45, 0)), (0, 1, 0), 0.5, 0.2, M['edge']), K)
        foot_a = Vector((pl0_.x + 1.2, s * 4.05, pl0_.z + 0.35))
        sk.attach(bar(f'shin_strut_{side}', knee_a, foot_a, 1.25, 0.5, M['leaf'], across=(1, 0, 0), bevel=0.18), K)
        sk.attach(disc(f'shin_pin_{side}', foot_a + Vector((0, s * 0.3, 0)), (0, 1, 0), 0.36, 0.16, M['edge']), K)
        # the leaf spring, a flat bar in an angular "[", and its clamp to the footplate's heel
        spring = [Vector((-0.1, s * 4.0, 16.2)), Vector((-3.1, s * 3.45, 16.2)), Vector((-4.2, s * 3.1, 6.7)),
                  Vector((-2.4, s * 2.95, 1.5)), Vector((-0.55, s * 2.9, 0.62))]
        sk.attach(flat_bar(f'spring_{side}', spring, (0.55, 1.2, 1.6), 1.45, 0.42, M['leaf'], bevel=0.16), K)
        cl = Vector((-4.1, s * 2.95, pl0.z + 0.1))                # a crossbar at the heel, round the spring's bend
        sk.attach(geo.rbox(f'spring_clamp_{side}', p(cl), (s_(1.62), s_(2.55), s_(1.25)), M['frame'],
                           bevel=s_(0.15)), K)
        sk.attach(disc(f'spring_pin_{side}', cl + Vector((0, s * 1.3, 0)), (0, 1, 0), 0.32, 0.14, M['edge']), K)


def body_front(z, k):
    """The jumpsuit's front surface on the middle line at height z (su): the waist below, the chest above."""
    waist = 0.15 + 1.85 * k * (1.0 + 0.15 * min(max((z - 25.5) / 5.0, 0.0), 1.0))
    chest = 0.05 + 2.4 * k * (1.0 - 0.08 * min(max((z - 29.0) / 7.1, 0.0), 1.0))
    t = min(max((z - 27.0) / 2.5, 0.0), 1.0)
    return waist + (chest - waist) * t


def trunk(sk, M, k):
    """The black jumpsuit's hips and waist; its upper body in player colour (the chest, the slope of the shoulders
    to the neck: the vest or the plate covers its front); the exoskeleton's hip belt joining the leg frames, the
    segmented spine column, the collar, the shoulder yoke; the webbing belt with its pouches."""
    sk.attach(geo.rbox('hips', p(0.15, 0, 24.3), (s_(4.1 * k), s_(6.1 * k), s_(3.6)), M['suit'], bevel=s_(0.9),
                       segs=3), 'pelvis')
    sk.attach(geo.rbox('waist', p(0.15, 0, 28.0), (s_(3.7 * k), s_(5.7 * k), s_(5.0)), M['suit'], bevel=s_(1.0),
                       taper=(1.15, 1.22), segs=3), 'spine')
    sk.attach(geo.rbox('chest', p(0.05, 0, 32.55), (s_(4.8 * k), s_(7.6 * k), s_(7.1)), M['team'], bevel=s_(1.5),
                       taper=(0.92, 1.0), segs=3), 'chest')
    sk.attach(geo.rbox('trapezius', p(-0.45, 0, 36.0), (s_(3.3 * k), s_(5.8 * k), s_(1.8)), M['team'],
                       bevel=s_(0.75), taper=(0.55, 0.5), segs=3), 'chest')
    sk.attach(rod('neck', (0.3, 0, 35.6), (0.3, 0, 37.9), 1.1 * k, M['suit']), 'neck')
    # the hip belt (rigid, joining the two leg frames) and its side plates down to the hip actuators
    sk.attach(geo.rbox('hip_belt', p(0.1, 0, 23.75), (s_(4.6 * k), s_(7.8), s_(1.3)), M['frame'], bevel=s_(0.3)),
              'pelvis')
    for side, s in SIDES:
        sk.attach(geo.rbox(f'hip_plate_{side}', p(0.15, s * 3.9, 24.3), (s_(2.4), s_(0.55), s_(2.6)), M['frame'],
                           bevel=s_(0.15)), 'pelvis')
    # the webbing belt at the waist, two pouches in front, one on each side
    sk.attach(geo.rbox('belt', p(0.15, 0, 25.6), (s_(4.35 * k), s_(6.35 * k), s_(1.2)), M['web'], bevel=s_(0.3)),
              'pelvis')
    for y in (-1.7, 1.7):
        sk.attach(geo.rbox(f'pouch{y:+.0f}', p(2.3 * k, y * k, 25.15), (s_(1.0), s_(1.4), s_(1.7)), M['web'],
                           bevel=s_(0.25)), 'pelvis')
    for side, s in SIDES:
        sk.attach(geo.rbox(f'pouch_side_{side}', p(0.7, s * 3.2 * k, 25.1), (s_(1.6), s_(0.9), s_(1.6)), M['web'],
                           bevel=s_(0.25)), 'pelvis')
    # the spine column: segments from the hips to the base of the skull, along the back
    for i in range(14):
        z = 23.2 + i * 1.0
        if z < 29.0:
            x = 0.15 - 1.85 * k * (1.0 + 0.15 * max(z - 25.5, 0.0) / 5.0) - 0.3
        elif z < 35.0:
            x = 0.05 - 2.4 * k - 0.15
        else:
            x = 0.05 - 2.4 * k - 0.15 + (z - 35.0) * 0.55
        joint = 'pelvis' if z < 26.5 else 'spine' if z < 30.0 else 'chest'
        sk.attach(geo.rbox(f'vertebra{i}', p(x, 0, z), (s_(1.1), s_(1.55 if i % 2 else 1.2), s_(0.6)), M['frame'],
                           bevel=s_(0.1)), joint)
    # the collar round the neck, the shoulder yoke behind, from the column to the shoulder hubs
    sk.attach(disc('collar', (0.1, 0, 36.6), (0, 0, 1), 1.55 * k, 0.6, M['frame'], segs=18), 'chest')
    yx, yz = -2.5 * k, 36.2
    sk.attach(rod('yoke', (yx, -3.6 * k, yz), (yx, 3.6 * k, yz), 0.45, M['frame']), 'chest')
    for side, s in SIDES:
        hub = shoulder_hub(side, k)
        sk.attach(rod(f'yoke_arm_{side}', (yx, s * 3.6 * k, yz), hub + Vector((-0.2, -s * 0.2, 0.1)), 0.38,
                      M['frame']), 'chest')


def vest(sk, M, k):
    """The black chest rig of the Agent and the Grenadier: over the front of the chest and the belly, its V-neck
    showing the player colour above it; the sides of the chest stay the jumpsuit's (player colour)."""
    w = 3.15 * k

    def front(y, z):
        return body_front(z, k) + 0.4 - 0.05 * (y / k) ** 2

    sk.attach(panel('vest', -w, w, lambda y: 25.9, lambda y: 32.6 + 0.55 * abs(y) / k, front, 1.4, M['web']),
              'chest')


def harness(sk, M, k, w=1.0):
    """The black webbing harness of the Agent and the Grenadier: two straps from the pack over the shoulders and
    down the vest to the belt, a cross strap between them; `w` scales their spread from the middle (the Agent's
    run closer to the neck, clear of the pick's haft on the right shoulder)."""
    for side, s in SIDES:
        y0 = 2.0 * k * w
        pts = [(-2.95 * k, s * 2.1 * k * w, 33.6), (-1.6, s * 2.45 * k * w, 36.6), (0.9, s * 2.4 * k * w, 36.5)]
        for z in (34.2, 31.0, 27.8, 26.3):
            pts.append((body_front(z, k) + 0.62 - 0.05 * (y0 / k) ** 2, s * y0, z))
        sk.attach(band(f'strap_{side}', pts, 1.05, 0.35, M['web'], up=(0, 1, 0)), 'chest')
    zc = 31.4
    xc = body_front(zc, k) + 0.66
    sk.attach(bar('cross_strap', (xc - 0.2, -2.3 * k * w, zc), (xc, 0.0, zc), 0.9, 0.35, M['web'],
                  across=(0, 0, 1)), 'chest')
    sk.attach(bar('cross_strap_l', (xc, 0.0, zc), (xc - 0.2, 2.3 * k * w, zc), 0.9, 0.35, M['web'],
                  across=(0, 0, 1)), 'chest')
    sk.attach(geo.rbox('buckle', p(xc + 0.15, 0, zc), (s_(0.35), s_(1.1), s_(1.1)), M['frame'], bevel=s_(0.1)),
              'chest')


def shoulder_hub(side, k):
    """The shoulder actuator's place (su): on the outside of the shoulder, a little back and up."""
    s = 1 if side == 'l' else -1
    return Vector((-0.45, s * (SHOULDER_Y * k + 1.7 * k + 0.2), SHOULDER_Z + 0.9))


def arms(sk, M, k):
    """The arms at rest, hanging: the player-colour shoulders and upper sleeves, the black forearms and gloves; the
    exoskeleton's struts down the outside of the upper arm (with its actuator) and the forearm, hubs at the shoulder
    and the elbow, a cuff at the wrist."""
    for side, s in SIDES:
        r = rest(side, k)
        sh, el, wr = (Vector(r[j]) for j in ('shoulder', 'elbow', 'wrist'))
        S, E_, W = f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}'
        out = Vector((0, s, 0))
        sk.attach(ball(f'delt_{side}', sh + Vector((0.0, s * 0.3, 0.2)), (1.8 * k, 1.65 * k, 1.95 * k), M['team'],
                       segs=16, rings=10), S)
        sk.attach(limb(f'upper_arm_{side}', sh, el, 1.42 * k, 1.1 * k, M['team'], segs=14), S)
        sk.attach(ball(f'elbow_{side}', el, (1.0 * k,) * 3, M['suit']), E_)
        sk.attach(limb(f'forearm_{side}', el, wr, 1.0 * k, 0.78 * k, M['suit'], segs=14), E_)
        # the big glove: a fist, dark grey with a sheen, the knuckles a ridge across its front
        sk.attach(geo.rbox(f'hand_{side}', p(wr + Vector((0.12, 0, -1.2))), (s_(1.85), s_(1.55), s_(2.2)), M['glove'],
                           bevel=s_(0.58), segs=3), W)
        sk.attach(geo.rbox(f'knuckles_{side}', p(wr + Vector((0.88, 0, -1.5))), (s_(0.55), s_(1.45), s_(1.15)),
                           M['glove'], bevel=s_(0.22), segs=2), W)
        sk.attach(rod(f'glove_cuff_{side}', wr + Vector((0, 0, 0.15)), wr + Vector((0, 0, -0.5)), 0.9 * k + 0.18,
                      M['glove'], segs=14), W)
        # the exoskeleton on the arm
        hub = shoulder_hub(side, k)
        el_a = el + out * (1.1 * k + 0.4)
        wr_a = wr + out * (0.8 * k + 0.32) + Vector((0, 0, 0.6))
        sk.attach(disc(f'shoulder_hub_{side}', hub, (0, 1, 0), 0.9, 0.6, M['frame'], segs=16), S)
        sk.attach(disc(f'shoulder_cap_{side}', hub + out * 0.33, (0, 1, 0), 0.48, 0.18, M['edge'], segs=12), S)
        sk.attach(bar(f'upper_strut_{side}', hub, el_a, 0.95, 0.5, M['frame'], across=(1, 0, 0)), S)
        sk.attach(rod(f'upper_piston_{side}', hub + Vector((-0.55, s * 0.1, -0.9)), el_a + Vector((-0.5, 0, 1.0)),
                      0.28, M['edge'], segs=8), S)
        sk.attach(disc(f'elbow_act_{side}', el_a, (0, 1, 0), 0.85, 0.6, M['frame'], segs=14), E_)
        sk.attach(bar(f'fore_strut_{side}', el_a, wr_a, 0.8, 0.45, M['frame'], across=(1, 0, 0)), E_)
        sk.attach(disc(f'wrist_cuff_{side}', wr + Vector((0, 0, 0.55)), (0, 0, 1), 0.82 * k + 0.2, 0.7, M['frame']),
                  E_)


# Each painting's head, measured at the close-up (the critical round, 2026-12-17): its scale, its centre (x, z, su)
# and its pitch (nose up, degrees). The Agent and the Grenadier wear a smaller helmet than the Guard, low on a short
# neck; the Agent's face is lifted a little, as painted.
HEAD_FIT = {'guard': (0.88, (-0.3, 39.2), 0.0), 'agent': (0.76, (-0.2, 38.5), 10.0),
            'grenadier': (0.78, (-0.3, 38.2), 0.0)}


def head(sk, M, k, fit=(1.0, (0.15, 39.25), 0.0)):
    """The helmet (the close-fitting hood reads as a dark, glossy helmet in the paintings): a dome a little longer
    than wide, a seam ridge over the top, a guard over the nape; the face a darker mask under the dome's brow: the
    goggles high in a band across it, the right lens lit green with a glow round it; under them the respirator's
    rounded snout, worn steel, its one round filter canister forward and down at its front, a bright rim round its
    dark face. `fit`: the head's scale, centre (x, z) and pitch, from HEAD_FIT. Returns the helmet's back (su), where
    the pack's hose plugs in."""
    f, (cx, cz), pitch = fit
    C = Vector((cx, 0.0, cz))
    R = Matrix.Rotation(math.radians(-pitch), 3, 'Y')    # nose up
    H = 'head'

    def at(v):
        return C + R @ (Vector(v) * f)

    def sc(v):
        return tuple(a * f for a in v)

    def ax(v):
        return R @ Vector(v)

    sk.attach(ball('helmet', at((0, 0, 0)), sc((2.8, 2.4, 2.65)), M['helmet'], rot=R, segs=24, rings=14), H)
    sk.attach(ball('helmet_nape', at((-1.15, 0, -1.3)), sc((2.05, 2.3, 1.55)), M['helmet'], rot=R, segs=20,
                   rings=10), H)
    sk.attach(ball('helmet_ridge', at((-0.1, 0, 0.05)), sc((2.85, 0.32, 2.67)), M['helmet'], rot=R, segs=20,
                   rings=12), H)
    sk.attach(ball('helmet_brim', at((0.12, 0, 1.45)), sc((2.72, 2.4, 0.26)), M['helmet'], rot=R, segs=24, rings=6),
              H)
    sk.attach(ball('face', at((1.05, 0, -0.85)), sc((1.95, 1.95, 1.75)), M['mask'], rot=R, segs=18, rings=10), H)
    sk.attach(ball('goggle_band', at((0.3, 0, 0.75)), sc((2.68, 2.44, 0.62)), M['mask'], rot=R, segs=24, rings=8), H)
    for y, mat in ((-0.9, M['eye']), (0.9, M['glass'])):
        c = (2.62, y, 0.75)
        sk.attach(disc(f'goggle{y:+.0f}', at(c), ax((1, 0, 0)), 0.76 * f, 0.7 * f, M['frame'], segs=16), H)
        sk.attach(disc(f'goggle_rim{y:+.0f}', at((c[0] + 0.3, y, 0.75)), ax((1, 0, 0)), 0.8 * f, 0.14 * f,
                       M['edge'], segs=16), H)
        if mat is M['eye']:
            sk.attach(disc('goggle_halo', at((c[0] + 0.38, y, 0.75)), ax((1, 0, 0)), 0.64 * f, 0.06 * f,
                           M['eye_dim'], segs=16), H)
        sk.attach(ball(f'goggle_lens{y:+.0f}', at((c[0] + 0.4, y, 0.75)), sc((0.36, 0.44, 0.38)), mat, rot=R,
                       segs=14, rings=8), H)
    # the respirator: a rounded snout of worn steel under the goggles, its canister forward and down, its face
    # turned toward the front (a bright rim round a dark grille, so it reads as round)
    sk.attach(ball('respirator', at((1.95, 0, -1.45)), sc((1.3, 1.25, 1.1)), M['edge'], rot=R, segs=18, rings=10), H)
    fd = Vector((1.0, -0.25, -0.08)).normalized()
    f0 = Vector((2.95, -0.1, -1.9))
    sk.attach(rod('filter', at(f0), at(f0 + fd * 0.75), 0.74 * f, M['steel'], segs=18), H)
    sk.attach(rod('filter_rim', at(f0 + fd * 0.68), at(f0 + fd * 0.88), 0.8 * f, M['bright'], segs=18), H)
    sk.attach(rod('filter_face', at(f0 + fd * 0.86), at(f0 + fd * 0.92), 0.56 * f, M['rubber'], segs=18), H)
    return at((-2.0, -0.9, -0.9))


def power_pack(sk, M, k, big=False, plug=None):
    """The compact power pack on the upper back: a dark steel case on a frame, an amber cell glowing in a glass
    cylinder caged on each side and a slot in its back, terminals on top; the Guard's bigger, rising above its
    shoulders, with a carrying bar (it feeds the laser). The compact pack's cells are tall and open at the front, a
    glowing cylinder down most of its side (C-GR187, C-AG32). A hose from its top to the helmet's back (`plug`, su)."""
    if big:
        x, w, d, z0, z1, cr = -2.4 * k - 1.55, 3.0, 4.8, 28.0, 35.6, 0.58
    else:
        x, w, d, z0, z1, cr = -2.4 * k - 1.3, 2.4, 4.2, 27.6, 33.6, 0.62  # below the shoulders' line (C-AG32, C-GR187)
    zc, h = (z0 + z1) / 2, z1 - z0
    sk.attach(geo.rbox('pack', p(x, 0, zc), (s_(w), s_(d), s_(h)), M['steel'], bevel=s_(0.35), segs=2), 'chest')
    sk.attach(geo.rbox('pack_lid', p(x, 0, z1 - 0.25), (s_(w + 0.25), s_(d + 0.25), s_(0.6)), M['frame'],
                       bevel=s_(0.2)), 'chest')
    sk.attach(geo.rbox('pack_base', p(x, 0, z0 + 0.3), (s_(w + 0.2), s_(d + 0.2), s_(0.6)), M['frame'],
                       bevel=s_(0.2)), 'chest')
    for side, s in SIDES:   # the cell in a glass cylinder on each side, caged
        if big:
            y = s * (d / 2 + cr * 0.75)
            c0, c1 = z0 + 0.42 * h, z1 - 0.14 * h
            cx = x - w * 0.18                             # toward the back, where it shows past the shoulder
        else:
            y = s * (d / 2 + cr * 0.9)
            c0, c1 = z0 + 0.35 * h, z1 - 0.08 * h
            cx = x - w * 0.3
        sk.attach(rod(f'cell_{side}', (cx, y, c0), (cx, y, c1), cr, M['amber'], segs=14), 'chest')
        for zz in (c0, c1):
            sk.attach(disc(f'cell_cap_{side}{zz:.0f}', (cx, y, zz), (0, 0, 1), cr + 0.18, 0.35, M['frame']),
                      'chest')
        for dx in ((-0.55, 0.55) if big else (-0.55,)):
            sk.attach(rod(f'cell_cage_{side}{dx:+.0f}', (cx + dx * cr * 1.4, y + s * cr * 0.55, c0),
                          (cx + dx * cr * 1.4, y + s * cr * 0.55, c1), 0.13, M['frame'], segs=6), 'chest')
    sk.attach(geo.rbox('cell_back', p(x - w / 2 - 0.03, 0, z1 - 1.0 - h * 0.2), (s_(0.12), s_(0.5), s_(h * 0.3)),
                       M['amber'], bevel=s_(0.04)), 'chest')
    for y in (-d * 0.28, d * 0.28):   # terminals on top
        sk.attach(disc(f'terminal{y:+.0f}', (x + 0.55, y, z1 + 0.25), (0, 0, 1), 0.42, 0.5, M['edge']), 'chest')
    if big:   # the carrying bar
        sk.attach(bar('pack_handle', (x - 0.7, -1.8, z1 + 0.6), (x - 0.7, 1.8, z1 + 0.6), 0.45, 0.45, M['frame']),
                  'chest')
        for y in (-1.8, 1.8):
            sk.attach(rod(f'pack_handle_leg{y:+.0f}', (x - 0.7, y, z1), (x - 0.7, y, z1 + 0.6), 0.22, M['frame']),
                      'chest')
    # the hose from the pack's top to the back of the helmet
    plug = Vector(plug if plug is not None else (-1.7, -0.9, 38.3))
    pts = [(x + 0.6, -d * 0.28, z1 + 0.45), (x + 0.5, -d * 0.2, z1 + 1.3), plug + Vector((-0.5, -0.2, -0.3)), plug]
    sk.attach(cable('helmet_hose', pts, 0.3, M['rubber']), 'chest')
    return x, w, d, z0, z1


# -- posing: the idle and the run ---------------------------------------------------------------------------------

# A free hand at the idle hangs loosely by the thigh, forward of the hip (as painted); in the run it pumps against
# its leg.
HANG = {'l': ((2.0, 5.1, 24.6), (-8.0, 8.0, 29.0)), 'r': ((2.0, -5.1, 24.6), (-8.0, -8.0, 29.0))}
# The Agent's and the Grenadier's free arm hangs straight down at the side, the glove by the top of the thigh, as
# painted (C-AG32, C-GR187; the critical round, 2026-12-17): the place is out of reach, so the arm hangs straight.
HANG_STRAIGHT = {'l': ((0.8, 6.0, 23.6), (-8.0, 8.0, 29.0)), 'r': ((0.8, -6.0, 23.6), (-8.0, -8.0, 29.0))}
# The idle's stance, as painted (all three paintings and previews/syndicate/legs.jpg, measured at the close-up): the
# pads further apart, the right one back and out (to the left on screen), the left one a little back and out
# (higher on screen); each pad's shift (su: back-forward x, outward along its side).
STANCE = {'r': (-1.6, 1.6), 'l': (-0.3, 0.4)}


def idle_stance(sk):
    """The legs at the idle: each pad to its stance on the ground, level; the knee bending toward the front."""
    for side, s in SIDES:
        dx, out = STANCE[side]
        target = (PAD[0] + dx, s * (PAD[1] + out), PAD[2])
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', target, (KNEE[0] + 14.0, s * (KNEE[1] + out), 20.0),
              (0, 1, 0))
        sk.set_world_rot(f'ankle_{side}', Quaternion())


def pose_arms(sk, hold, carry=None, swing=None, hang=None):
    """The hands: each side's wrist to its hold (place, elbow pole; su, the idle's frame), or hanging free (at
    `hang`'s place, HANG by default). `carry` (a 4x4 matrix, Blender units) moves the idle's holds along with the
    chest; `swing` (su) pumps a free hand in the run: the left hand that far forward, the right as far back."""
    for side, s in (('r', -1), ('l', 1)):
        if side in hold:
            target, pole = hold[side]
        else:
            (x, y, z), pole = (hang or HANG)[side]
            target = (x, y, z)
            if swing is not None:
                d = swing if side == 'l' else -swing
                target = (x + 0.6 + d, y - s * 0.5, z + 2.4 + 0.3 * abs(d))
                pole = (-8.0, s * 6.0, 26.0)
        if carry is not None:
            target, pole = U.base(carry @ U.p(target)), U.base(carry @ U.p(pole))
        sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', target, pole, (0, -1, 0))


# The move, on the stride's clock (systems/units.md > StrideMovement; contract > A walk on the stride's clock): 8
# frames over one StrideCycle (0.5 s, the default 40% / 10% / 40% / 10%), two per part. Each pad is planted through
# a slow part (the left in frames 2-3, the right in 6-7, counting from 0), stepping back under the hips by the body's
# creep, 5% of the cycle's distance a frame, so it stays put on the ground; then it pushes off and swings through
# both fast parts, the knee folding to lift the long rigid lower leg clear. At 192 su/s a cycle covers 96 su: a
# bounding run on the stilts. A slower unit's pads reach less far (`speed`).
STRIDE_FRAMES = 8
CYCLE = 0.5
REF_D = 96.0
# The right pad, per frame: x ahead of the hips, lift above the ground (su). The left pad is four frames on.
FOOT = [(-4.8, 0.3), (-9.5, 2.5), (-6.0, 2.8), (0.0, 1.8), (5.5, 2.0), (8.0, 1.0), (4.8, 0.0), (0.0, 0.0)]
DROP = [0.6, 0.0, 0.9, 1.1, 0.6, 0.0, 0.9, 1.1]   # the hips below their rest height: low on a planted pad
TRACK = 2.65                                       # each pad's distance from the middle line
LEAN = 6.0                                         # the trunk leaning into the run, degrees


def run_legs(sk, k, speed):
    """The run's legs and trunk at frame k (0-7). Returns the hips' yaw (degrees)."""
    sk.reset()
    f = speed * CYCLE / REF_D
    yaw = -6.0 * f * math.cos(2 * math.pi * (k - 1.5) / STRIDE_FRAMES)
    sk.move('pelvis', (0, 0, -DROP[k]))
    sk.turn('pelvis', (0, 0, 1), yaw)
    sk.turn('spine', (0, 1, 0), LEAN * min(1.0, f))
    sk.turn('chest', (0, 0, 1), -0.6 * yaw)
    for side, s, kk in (('r', -1, k), ('l', 1, (k + 4) % STRIDE_FRAMES)):
        x, lift = FOOT[kk]
        x, lift = x * f, lift * min(1.0, f) ** 0.5
        target = (PELVIS[0] + x, s * TRACK, PAD[2] + lift)
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', target, (x + 14.0, s * TRACK, 20.0), (0, 1, 0))
        # the pad on its pivot stays level (flat on the ground when planted), turned only with the hips
        sk.set_world_rot(f'ankle_{side}', Quaternion((0.0, 0.0, 1.0), math.radians(yaw)))
    return yaw


def animate(sk, hold, speed, attach=None, run_hold=None, hang=None):
    """Keys the idle (the canon stance, the pads set apart as painted) at frame 1 and the run at frames 2-9.
    `hold`: the hands' places (per side: wrist place and elbow pole, su; a side left out hangs free, at `hang`'s
    place, and pumps in the run). `attach()` builds the held and carried gear on the idle pose, before it is keyed.
    `speed`: the unit's MaxSpeed, su/s. `run_hold`: the holds in the run, if they differ (a weapon carried clear of
    the knees)."""
    sk.reset()
    idle_stance(sk)
    pose_arms(sk, hold, hang=hang)
    if attach:
        attach()
    sk.key(1)
    chest_idle = sk.obj['chest'].matrix_world.copy()
    f = speed * CYCLE / REF_D
    for k in range(STRIDE_FRAMES):
        run_legs(sk, k, speed)
        sk.world_rot('chest')                             # brings the chest's world matrix up to date
        swing = 0.4 * FOOT[k][0] * f                      # the right pad forward, the left hand forward
        pose_arms(sk, run_hold or hold, sk.obj['chest'].matrix_world @ chest_idle.inverted(), swing, hang)
        sk.key(2 + k)


def forearm(sk):
    """The right forearm at the idle: elbow and wrist places (su) and its direction."""
    el, wr = U.base(sk.world('elbow_r')), U.base(sk.world('wrist_r'))
    return el, wr, (wr - el).normalized()


def hide_in_sleeve(sk):
    """The weapon sleeves enclose the right hand, the forearm's strut and cuff: hide what would poke through."""
    for joint in ('elbow_r', 'wrist_r'):
        for c in sk.obj[joint].children:
            if c.name in ('hand_r', 'knuckles_r', 'glove_cuff_r', 'fore_strut_r', 'wrist_cuff_r'):
                c.hide_render = True


# -- the units ------------------------------------------------------------------------------------------------------

def base(k, unit, big_pack=False, rig='vest', straps=1.0):
    asset = geo.empty('Asset')
    body = geo.empty('body', parent=asset)
    M = materials()
    sk = skeleton(body, k)
    legs(sk, M, k)
    trunk(sk, M, k)
    arms(sk, M, k)
    plug = head(sk, M, k, HEAD_FIT[unit])
    if rig == 'vest':
        vest(sk, M, k)
        harness(sk, M, k, straps)
    pack = power_pack(sk, M, k, big=big_pack, plug=plug)
    return asset, M, sk, pack


# The Guard ---------------------------------------------------------------------------------------------------------

GUARD_K, GUARD_SPEED = 1.05, 144          # guard.md: MaxSpeed 144 su/s
# S6-C-GU13: the laser at the lower chest, aimed forward and about 26° inward (its muzzle near the middle line), a
# little up; the elbow out at the side.
GUARD_HOLD = {'r': arm_hold('r', GUARD_K, (2.0, -6.3, 29.9), 26.0, 4.0)}


def chest_plate(sk, M, k):
    """The Guard's armour, two plates as painted (S6-C-GU13): the upper chest plate, its top a shallow V under the
    player-colour collar, two flat facets meeting at a ridge down its middle (each facet catching the light its own
    way, the ridge a worn steel edge); below it, a gap, then a separate belly plate, faceted the same way; the
    straps that hold it over the shoulders."""
    w = 3.4 * k

    def faceted(name, y0, y1, zb, zt, raise_, joint, thick, wb=w, nz=6):
        """One facet (y from y0 to y1, one side of the ridge): flat across, its middle edge raised by `raise_`."""
        def front(y, z):
            return body_front(z, k) + 0.5 + raise_ * (1.0 - abs(y) / wb) - 0.28 * (abs(y) / wb) ** 3
        sk.attach(panel(name, y0, y1, zb, zt, front, thick, M['plate'], ny=6, nz=nz), joint)

    top = lambda y: 34.3 + 0.32 * abs(y) / k
    for side, s in SIDES:
        y0, y1 = (0.0, w) if s > 0 else (-w, 0.0)
        faceted(f'plate_{side}', y0, y1, lambda y: 30.55 + 0.3 * abs(y) / k, top, 0.62, 'chest', 1.5)
        wb = 3.0 * k
        y0, y1 = (0.0, wb) if s > 0 else (-wb, 0.0)
        faceted(f'plate_belly_{side}', y0, y1, lambda y: 27.2, lambda y: 30.0 + 0.3 * abs(y) / k, 0.4, 'spine',
                1.25, wb=wb, nz=4)
    # the ridge: a worn steel edge down the upper plate's middle
    z0, z1 = 30.55, 34.25
    sk.attach(bar('plate_ridge', (body_front(z0, k) + 1.15, 0, z0), (body_front(z1, k) + 1.13, 0, z1), 0.22, 0.26,
                  M['edge'], across=(0, 1, 0), bevel=0.08), 'chest')
    for side, s in SIDES:
        pts = [(-2.95 * k, s * 2.3 * k, 33.6), (-1.6, s * 2.55 * k, 36.6), (0.9, s * 2.55 * k, 36.4),
               (body_front(35.0, k) + 0.5, s * 2.45 * k, 34.9)]
        sk.attach(band(f'plate_strap_{side}', pts, 1.05, 0.35, M['web'], up=(0, 1, 0)), 'chest')


def laser(sk, M):
    """The laser, the forearm in its boxy rear receiver (the hand inside), as painted (S6-C-GU13), back to front:
    the receiver with amber capacitor cells in a cradle on top; a finned section of seven flat, soft-edged
    rectangular plates round a dark squared core, the last three a step lower; a plain soft-edged block; a short
    ribbed round collar; the large round lens glowing red at the face. Along the visible (outer) side, under the
    fins, the red light: a round glowing tube with metal end caps; under it, the full length, a dark rail from under
    the receiver to under the block, ending in a small lug angled down. The cables from the pack loop by the hip into
    the receiver's rear. Built on the idle pose, hung on the right wrist. Local frame: x along the forearm from the
    wrist, y to the figure's left (the outer side is -y), z up."""
    el, wr, d = forearm(sk)
    L = Local(wr, d)
    F, S_, D = M['frame'], M['steel'], M['dark']
    objs = [
        L.box('laser_housing', (-1.5, 0, 0.0), (6.4, 2.75, 2.8), S_, bevel=0.25, taper=(1.0, 0.96)),
        L.box('laser_housing_top', (-1.6, 0, 1.48), (4.8, 2.0, 0.3), F, bevel=0.1),
        L.box('laser_cradle', (-1.5, 0, 1.72), (3.6, 1.5, 0.3), F, bevel=0.08),
        L.box('laser_housing_side', (-1.5, -1.42, -0.2), (5.2, 0.16, 1.6), F, bevel=0.05),
        # the squared core through the fins, dark between them
        L.box('laser_core', (4.0, 0, -0.05), (4.7, 1.6, 1.7), D, bevel=0.3),
        # the plain block before the collar: flat, soft-edged, no fins
        L.box('laser_block', (6.98, 0, -0.05), (1.75, 2.0, 1.9), S_, bevel=0.26),
        # the short ribbed round collar, the lens housing and its rim
        L.rod('laser_collar', (7.8, 0, -0.1), (8.85, 0, -0.1), 0.98, S_, segs=18),
        L.rod('laser_lens_housing', (8.8, 0, -0.1), (9.45, 0, -0.1), 1.17, S_, segs=20),
        L.rod('laser_muzzle_rim', (9.3, 0, -0.1), (9.6, 0, -0.1), 1.25, M['edge'], segs=20),
    ]
    for i, x in enumerate((-2.8, -2.15, -1.5)):           # the capacitor cells, amber, lying in the cradle on top
        objs.append(L.rod(f'laser_cell{i}', (x, -0.4, 2.13), (x, 0.4, 2.13), 0.26, M['amber'], segs=10))
    objs.append(L.rod('laser_cell3', (-0.45, -0.45, 2.2), (-0.45, 0.45, 2.2), 0.34, M['amber'], segs=12))
    for i in range(7):                                    # the fins: flat rectangular plates, soft-edged
        x = 2.0 + i * 0.642
        top, w = (1.15, 1.9) if i < 4 else (1.0, 1.8)
        objs.append(L.box(f'laser_fin{i}', (x, 0, top / 2), (0.36, w, top), F, bevel=0.12))
    for i in range(4):                                    # the collar's ribs
        x = 7.98 + i * 0.22
        objs.append(L.rod(f'laser_rib{i}', (x - 0.06, 0, -0.1), (x + 0.06, 0, -0.1), 1.1, M['edge'], segs=18))
    # the lens: a large round red glow filling the muzzle's face, a little domed
    objs.append(L.rod('laser_muzzle_glow', (9.58, 0, -0.1), (9.63, 0, -0.1), 1.2, M['laser_dim'], segs=20))
    objs.append(L.rod('laser_muzzle', (9.6, 0, -0.1), (9.66, 0, -0.1), 0.98, M['laser'], segs=20))
    objs.append(ball('laser_lens', L(9.6, 0, -0.1), (0.22, 0.9, 0.9), M['laser'], rot=L.m, segs=16, rings=8))
    objs.append(ball('laser_lens_hot', L(9.7, 0, -0.1), (0.16, 0.42, 0.42), M['laser_hot'], rot=L.m, segs=14,
                     rings=6))
    # the red light: a thin round glowing tube along the outer side under the fins, metal caps at its ends
    ty, tz = -1.15, -0.2
    objs.append(L.rod('laser_tube', (1.0, ty, tz), (6.45, ty, tz), 0.22, M['laser'], segs=12))
    for x0, x1 in ((0.75, 1.1), (6.35, 6.7)):
        objs.append(L.rod(f'laser_tube_cap{x0:.0f}', (x0, ty, tz), (x1, ty, tz), 0.3, M['bright'], segs=12))
    # the dark rail under it all, from under the receiver to under the block, its front a lug angled down
    objs.append(L.box('laser_rail', (1.7, -0.27, -1.05), (10.6, 2.15, 1.1), S_, bevel=0.2))
    objs.append(L.box('laser_lug', (6.85, -0.3, -1.75), (0.6, 1.6, 0.9), D, bevel=0.15,
                      turn=Matrix.Rotation(math.radians(28), 3, 'Y')))
    for o in objs:
        sk.attach_posed(o, 'wrist_r')
    muzzle = geo.empty('muzzle', p(L(9.85, 0, -0.1)))     # at the lens's face
    sk.attach_posed(muzzle, 'wrist_r')
    # two corrugated hoses from the pack's lower right corner, looping by the hip, up into the receiver's rear:
    # each a dark hose ribbed with rings along its length
    for i, dz in enumerate((0.0, 1.05)):
        c0 = Vector((-3.2 - 0.3 * i, -2.3, 28.9 + dz))
        c3 = L(-4.6, -0.75 + 0.85 * i, -0.75 + 0.5 * i)
        pts = [c0, Vector((-2.7, -5.0 - 0.75 * i, 26.4 + dz)), Vector((-0.6, -6.3 - 0.7 * i, 25.6 + dz)),
               c3 + L.dir((-1.4, -0.4, -1.0)), c3]
        sk.attach_posed(cable(f'laser_cable{i}', pts, 0.36, M['rubber']), 'chest')
        path = [U.base(q) for q in geo._spline([p(q) for q in pts], 6)]
        acc, nxt, j = 0.0, 0.3, 0
        for a, b in zip(path, path[1:]):
            seg = (b - a).length
            while acc + seg >= nxt:
                q = a + (b - a) * ((nxt - acc) / seg)
                tg = (b - a).normalized()
                sk.attach_posed(rod(f'laser_hose_rib{i}_{j}', q - tg * 0.09, q + tg * 0.09, 0.46, M['rubber'],
                                    segs=10), 'chest')
                j, nxt = j + 1, nxt + 0.48
            acc += seg


def guard():
    """The Guard (ObjectKind Guard): the laser on the right forearm, aimed forward; the chest plate; the big pack."""
    asset, M, sk, pack = base(GUARD_K, 'guard', big_pack=True, rig='plate')
    chest_plate(sk, M, GUARD_K)
    hide_in_sleeve(sk)

    def attach():
        laser(sk, M)

    animate(sk, GUARD_HOLD, GUARD_SPEED, attach=attach)
    return asset


# -- the Agent ----------------------------------------------------------------------------------------------------

AGENT_K, AGENT_SPEED = 0.95, 192          # agent.md: MaxSpeed 192 su/s
# S6-C-AG32: the right fist in front of the upper chest, right of the middle, holds the pick's haft, the pick
# resting on the right shoulder; the elbow down at the side, the forearm rising to the fist.
AGENT_HOLD = {'r': ((2.75, -2.45, 34.1), (-2.5, -10.0, 26.0))}
# Where the pistol's shot starts: the pistol rides holstered in the idle and the run, so this is where its muzzle
# would be clipped onto the right forearm and aimed forward (as the Guard's laser), until the client draws a fire.
AGENT_MUZZLE = (8.8, -2.0, 29.6)
PICK_HUB = (-2.75, -2.9, 37.9)            # the pick's head (its motor) behind the right shoulder, as painted


def holster(sk, M, k):
    """The pistol in the holster built into the right thigh frame (style guide; S6-C-AG32): a bracket on the thigh
    strut, the holster along the thigh's outside, muzzle down, two retention straps round it; the pistol's grip
    sticking back and up out of its top, dark, a worn cap at its end, the slide's rear showing under it."""
    hip_a = Vector((PELVIS[0], -3.95, PELVIS[2]))
    knee_a = Vector((KNEE[0], -4.1, KNEE[2]))
    d = (knee_a - hip_a).normalized()                     # down the thigh
    L = Local(hip_a + d * 3.9 + Vector((0.15, -0.85, 0.0)), d, up=(-1.0, 0.0, 0.0))   # x down the thigh, z back
    tilt = Matrix.Rotation(math.radians(58), 3, 'Y')      # the grip out of the holster's top, back and a little up
    objs = [
        L.box('holster', (0.0, 0, 0.0), (3.6, 1.05, 1.75), M['web'], bevel=0.3),
        L.box('holster_bracket', (-0.6, 0.55, 0.0), (2.4, 0.3, 1.0), M['frame'], bevel=0.08),
        L.box('holster_strap0', (-0.9, 0, 0.0), (0.32, 1.2, 1.9), M['steel'], bevel=0.08),
        L.box('holster_strap1', (0.9, 0, 0.0), (0.32, 1.2, 1.9), M['steel'], bevel=0.08),
        L.box('pistol_slide', (-2.1, 0, -0.3), (0.9, 0.72, 1.3), M['steel'], bevel=0.14),
        L.box('pistol_grip', (-2.75, 0, 0.85), (2.0, 0.8, 1.0), M['pistol'], bevel=0.22, turn=tilt),
        L.box('pistol_cap', (-3.27, 0, 1.68), (0.3, 0.86, 1.06), M['edge'], bevel=0.1, turn=tilt),
    ]
    for o in objs:
        sk.attach(o, 'hip_r')


def pick(sk, M):
    """The miner's pick, at a miner's size (S6-C-AG32): a dark steel haft with a bright edge, resting on top of the
    right shoulder, across the chest through the fist and on past it to a worn butt by the left hip; behind the
    shoulder the head of dark steel, swept back a little from square to the haft (the critical round, 2026-12-17:
    so the upper point rises clear beside the helmet, as painted): at the haft's end a short amber cylinder glowing
    in a window of the head's dark metal, and two long dark steel points in a crescent bending toward the grip, the
    upper rising beside the helmet, the lower reaching down behind the shoulder blade; and the big fist gripping the
    haft (the wrist's own glove hidden). Built on the idle pose, hung on the right wrist."""
    el, wr, d = forearm(sk)
    hand = wr + d * 1.1                                   # through the middle of the fist
    hub = Vector(PICK_HUB)                                # behind and above the right shoulder, beside the helmet
    u = (hand - hub).normalized()                         # down the haft, over the shoulder, toward the butt
    butt = hand + u * 4.4
    up = Vector((0.0, 0.0, 1.0))
    h = (up - u * up.dot(u)).normalized()                 # square to the haft, as upright as it goes
    turn = math.radians(-5.0)                             # turned a little in
    h = (h * math.cos(turn) + u.cross(h) * math.sin(turn)).normalized()
    side = h.cross(u).normalized()                        # across the head's plane, inward
    sweep = math.radians(10.0)                            # the head swept back: the upper point away from the grip
    h = (h * math.cos(sweep) - u * math.sin(sweep)).normalized()
    a = u - h * u.dot(h)                                  # in the head's plane, square to the points, toward the grip
    a.normalize()
    side = h.cross(a).normalized()                        # (a, side, h) a right-handed frame
    o = hub - side * 0.15                                 # the head's plane
    objs = [rod('pick_haft', hub + u * 0.6, butt, 0.56, M['haft'], segs=14),
            rod('pick_butt', butt - u * 0.1, butt + u * 0.45, 0.66, M['haft_cap'], segs=12),
            rod('pick_collar', hub + u * 1.0, hub + u * 1.55, 0.68, M['edge'], segs=12)]
    # the head's dark metal: a block along the points, the haft's socket in it; in a window on its outer face the
    # amber cell, a short glowing cylinder along the points, capped in the dark metal at both ends
    hb = Matrix((a, side, h)).transposed()                # local x toward the grip, y inward, z up the points
    objs.append(geo.rbox('pick_head', p(o - side * 0.05), (s_(1.35), s_(1.0), s_(2.9)), M['pick'], bevel=s_(0.28),
                         rot=hb, segs=2))
    objs.append(geo.rbox('pick_socket', p(o + a * 0.7), (s_(0.9), s_(1.15), s_(1.3)), M['pick'], bevel=s_(0.2),
                         rot=hb, segs=2))
    cc = o - side * 0.45
    objs.append(rod('pick_cell', cc - h * 0.72, cc + h * 0.72, 0.58, M['amber'], segs=16))
    for sg in (-1, 1):
        objs.append(rod(f'pick_cell_cap{sg:+d}', cc + h * (sg * 0.72), cc + h * (sg * 0.98), 0.66, M['pick'],
                        segs=16))
    # the points: a crescent bending toward the grip, deep in the head's plane, thinner across it
    for name, sgn, length, bend in (('pick_point_up', 1.0, 5.0, 0.35), ('pick_point_down', -1.0, 6.4, 0.6)):
        pts = [o + h * (sgn * s) + u * (bend * (s / length) ** 2) for s in (1.1, length * 0.4, length * 0.75, length)]
        objs.append(geo.tube(name, [p(q) for q in pts], s_(0.85), s_(0.1), M['pick'], segs=10, flat=0.55,
                             up=tuple(u), steps=4))
    # the fist round the haft (the critical round, 2026-12-17: a big dark-grey glove gripping it, as painted): the
    # fingers side by side along the haft, wrapped round it, the back of the hand and the knuckles turned out; the
    # wrist's own glove is hidden
    fz = (d - u * d.dot(u)).normalized()                  # from the wrist up the fist, square to the haft
    fy = fz.cross(u).normalized()                         # (u, fy, fz) right-handed; -fy is the back of the hand
    fb = Matrix((u, fy, fz)).transposed()
    fc = hand - fy * 0.3 + fz * 0.1
    objs.append(geo.rbox('pick_fist', p(fc), (s_(2.0), s_(2.0), s_(1.9)), M['glove'], bevel=s_(0.62), rot=fb,
                         segs=3))
    objs.append(geo.rbox('pick_knuckles', p(fc - fy * 0.95 + fz * 0.45), (s_(2.05), s_(0.5), s_(0.8)), M['glove'],
                         bevel=s_(0.22), rot=fb, segs=2))
    objs.append(geo.rbox('pick_thumb', p(fc + fz * 0.95 - u * 0.55 - fy * 0.15), (s_(1.0), s_(0.75), s_(0.6)),
                         M['glove'], bevel=s_(0.25), rot=fb, segs=2))
    for c in sk.obj['wrist_r'].children:
        if c.name in ('hand_r', 'knuckles_r'):
            c.hide_render = True
    for o_ in objs:
        sk.attach_posed(o_, 'wrist_r')


def agent():
    """The Agent (ObjectKind Agent): at work, the pick on its right shoulder, the pistol in its thigh holster, the
    vest, the harness and the compact pack; the left arm hangs free."""
    asset, M, sk, pack = base(AGENT_K, 'agent', big_pack=False, straps=0.75)
    holster(sk, M, AGENT_K)
    x, w, d, z0, z1 = pack

    def attach():
        pick(sk, M)
        # the cable from the pack's lower right corner round the side to the right elbow's actuator
        el = U.base(sk.world('elbow_r'))
        out = Vector((0.0, -1.0, 0.0))
        e_a = el + out * (1.1 * AGENT_K + 0.4) + Vector((-0.3, 0, 0))
        pts = [Vector((x + 0.3, -d / 2 + 0.3, z0 + 0.4)), Vector((-2.6, -4.6, 28.6)), e_a + Vector((-1.4, -0.4, 0.4)),
               e_a + Vector((-0.4, -0.1, 0.1))]
        sk.attach_posed(cable('arm_cable', pts, 0.3, M['rubber']), 'shoulder_r')
        sk.attach_posed(geo.empty('muzzle', p(AGENT_MUZZLE)), 'chest')

    animate(sk, AGENT_HOLD, AGENT_SPEED, attach=attach, hang=HANG_STRAIGHT)
    return asset


# -- the Grenadier ------------------------------------------------------------------------------------------------

GREN_K, GREN_SPEED = 0.92, 192            # grenadier.md: MaxSpeed 192 su/s
# The right forearm level in the sleeve, pointing where the unit faces and a little inward (the block-out's 12°)
GREN_YAW = 20.0                           # as painted (S6-C-GR187); the block-out had 12
GREN_HOLD = {'r': arm_hold('r', GREN_K, (0.7, -5.2, 29.4), GREN_YAW, 0.0)}
# In the run the elbow swings out a little (about 0.9 su) and up, carrying the launcher clear of the right thigh and
# its frame as the knee comes up (the launcher hangs at the hip, where the thigh swings forward up to 48 degrees).
GREN_RUN_HOLD = {'r': arm_hold('r', GREN_K, (0.7, -6.3, 29.4), GREN_YAW, 0.0)}
GREN_TILT = 20.0                          # the barrel's tilt at rest, degrees (S6-C-GR159, the insights: 20 to 25)


def prism(name, a, b, r0, r1, mat, sides=8, up=(0.0, 0.0, 1.0)):
    """A faceted bar from a to b (su), one flat face toward `up`, tapering from r0 to r1, its edges bevelled."""
    a, b = Vector(a), Vector(b)
    d = (b - a).normalized()
    ref = Vector(up) - Vector(up).dot(d) * d
    ref.normalize()
    side = d.cross(ref)
    bm = bmesh.new()
    rings = []
    for c, r in ((a, r0), (b, r1)):
        rings.append([bm.verts.new(p(c + (math.cos(t) * ref + math.sin(t) * side) * r))
                      for t in (2 * math.pi * (i + 0.5) / sides for i in range(sides))])
    for i in range(sides):
        j = (i + 1) % sides
        bm.faces.new((rings[0][i], rings[0][j], rings[1][j], rings[1][i]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[1])
    bm.normal_update()
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=s_(0.07), offset_type='OFFSET', segments=1, profile=0.5,
                    affect='EDGES', clamp_overlap=True)
    return geo._object(name, bm, mat, smooth=False)


def launcher(sk, M):
    """The grenade launcher on its mount (insights, "The Grenadier's launcher": S6-C-GR159 from the side, S6-C-GR187
    at the concepts' facing, its size and its sections): the forearm and the hand in a level, faceted sleeve running
    nearly the gun's full length, closed at the front, a cuff at the elbow, a spine on top with a small ridged vent
    block and the ladder sight, the graduated arc (the quadrant) on its outer side by the elbow; under the sleeve's
    rear, on a vertical strut, the squared receiver; from it the squared lower body, tilted 20°, one small amber
    ready light in a slot on its outer side at mid-gun, its front held in a collar under the sleeve's front; out of
    it a short, narrower round muzzle with a collar and a dark bore, just past the sleeve. Nothing long or round at
    its back. Local frame: x along the forearm from the wrist, y to the figure's left, z up."""
    el, wr, d = forearm(sk)
    L = Local(wr, d)
    t = math.radians(GREN_TILT)
    u = (math.cos(t), 0.0, math.sin(t))                   # along the tube, in the local frame
    n = (-math.sin(t), 0.0, math.cos(t))                  # square to it, up
    tilt = Matrix.Rotation(-t, 3, 'Y')                    # turns a local box to the tube's slope

    def along(o, s, k=0.0):                               # a place on the tube's axis
        return tuple(o[i] + u[i] * s + n[i] * k for i in range(3))

    objs = []
    G, Fr, up = M['gun'], M['frame'], L.dir((0, 0, 1))
    # the sleeve: two faceted segments with a rubber joint, a cuff at the elbow, the closed front, a spine
    objs.append(prism('sleeve_rear', L(-4.9, 0, 0.05), L(-1.65, 0, 0.05), 1.45, 1.4, G, up=up))
    objs.append(prism('sleeve_joint', L(-1.75, 0, 0.05), L(-1.35, 0, 0.05), 1.28, 1.28, M['rubber'], up=up))
    objs.append(prism('sleeve_front', L(-1.45, 0, 0.05), L(3.7, 0, 0.05), 1.4, 1.32, G, up=up))
    objs.append(prism('sleeve_nose', L(3.7, 0, 0.05), L(4.25, 0, 0.05), 1.32, 1.0, Fr, up=up))
    objs.append(prism('sleeve_cuff', L(-5.4, 0, 0.05), L(-4.75, 0, 0.05), 1.87, 1.87, Fr, up=up))
    objs.append(L.box('sleeve_spine', (-0.6, 0, 1.46), (8.4, 0.6, 0.32), Fr, bevel=0.08))
    for x in (-1.0, 2.3):                                 # the latches on the outer side
        objs.append(L.box(f'sleeve_latch{x:+.0f}', (x, -1.34, -0.3), (0.6, 0.3, 0.4), M['edge'], bevel=0.06))
    # on top: the ladder sight, folded up, and the small ridged vent block before it
    objs.append(L.box('sight_leaf', (-0.15, 0, 2.08), (0.18, 0.8, 1.2), Fr, bevel=0.04,
                      turn=Matrix.Rotation(math.radians(15), 3, 'Y')))
    objs.append(L.box('sight_base', (-0.15, 0, 1.58), (0.7, 0.85, 0.25), Fr, bevel=0.05))
    objs.append(L.box('vent_block', (0.95, 0, 1.6), (1.8, 1.0, 0.42), Fr, bevel=0.08))
    for i in range(4):
        objs.append(L.box(f'vent_rib{i}', (0.33 + i * 0.41, 0, 1.86), (0.16, 1.04, 0.2), M['edge'], bevel=0.04))
    # the quadrant on the sleeve's outer side, by the elbow, over the strut
    q = L(-3.1, -1.38, -0.3)
    objs.append(disc('quadrant', q, L.dir((0, 1, 0)), 0.85, 0.1, M['edge'], segs=16))
    objs.append(bar('quadrant_pointer', q - L.dir((0, 0.08, 0)), q + L.dir((0.55, -0.08, 0.55)), 0.13, 0.08,
                    M['rubber']))
    # the launcher, tilted: its axis through the muzzle's face, `A`
    A = (5.85, -0.15, -2.2)
    mz0 = along(A, -2.3)                                  # where the muzzle leaves the lower body
    # the lower body: the squared housing, its front in the collar under the sleeve's front
    hc = along(A, -5.15)
    objs.append(L.box('tube', hc, (5.7, 2.3, 2.3), G, bevel=0.24, turn=tilt))
    objs.append(L.box('tube_rail', along(hc, 0.0, 1.2), (5.0, 1.0, 0.18), M['edge'], bevel=0.05, turn=tilt))
    lx, ly, lz = along(A, -5.85, 0.55)                    # the ready light, in a slot on the outer side, mid-gun
    objs.append(L.box('ready_slot', (lx, ly - 1.12, lz), (2.2, 0.12, 0.72), M['rubber'], bevel=0.04, turn=tilt))
    objs.append(L.box('ready_light', (lx, ly - 1.19, lz), (1.8, 0.1, 0.42), M['amber'], bevel=0.04, turn=tilt))
    # the receiver at the strut's foot, a little taller, its joint with the housing a band
    rc = along(A, -8.95)
    objs.append(L.box('receiver', rc, (2.1, 2.6, 2.75), G, bevel=0.25, turn=tilt))
    objs.append(L.box('receiver_band', along(A, -8.0), (0.4, 2.5, 2.5), Fr, bevel=0.08, turn=tilt))
    objs.append(L.box('receiver_latch', along(rc, 0.2, -0.75), (0.6, 2.7, 0.42), M['edge'], bevel=0.06, turn=tilt))
    # the strut, vertical, from under the sleeve's rear down to the receiver: telescopic
    sx = -3.1
    top_r = along(rc, (sx - rc[0]) / u[0])[2] + 1.2
    objs.append(L.rod('strut', (sx, 0, -1.15), (sx, 0, (top_r - 1.15) / 2), 0.45, Fr, segs=10))
    objs.append(L.rod('strut_inner', (sx, 0, (top_r - 1.15) / 2 + 0.2), (sx, 0, top_r), 0.32, M['edge'], segs=10))
    # the collar round the housing's front, hung from the sleeve's front by a bracket
    col = along(A, -2.75)
    objs.append(L.box('collar', col, (0.8, 2.75, 2.75), Fr, bevel=0.12, turn=tilt))
    c_top, s_bot = col[2] + 1.375 / math.cos(t), -1.15   # the collar's top, the sleeve's underside there
    objs.append(L.box('collar_bracket', (col[0], -0.1, (c_top + s_bot) / 2), (0.7, 1.3, s_bot - c_top + 0.3), Fr,
                      bevel=0.1))
    # the muzzle: short, round, narrower than the housing, a collar at its root, a dark bore
    objs.append(L.rod('muzzle_barrel', mz0, along(A, -0.2), 0.8, G, segs=16))
    objs.append(L.rod('muzzle_collar', along(mz0, -0.1), along(mz0, 0.45), 0.98, Fr, segs=16))
    objs.append(L.rod('muzzle_ring', along(A, -0.32), A, 0.9, M['edge'], segs=16))
    objs.append(L.rod('muzzle_bore', along(A, -0.9), along(A, 0.02), 0.58, M['rubber'], segs=14))
    for o in objs:
        sk.attach_posed(o, 'wrist_r')
    muzzle = geo.empty('muzzle', p(L(*along(A, 0.05))))
    sk.attach_posed(muzzle, 'wrist_r')
    # the trigger line, from the sleeve's underside down the strut to the receiver
    pts = [L(-2.3, -0.9, -1.1), L(-2.7, -1.2, -2.6), L(-2.8, -1.25, top_r + 0.2)]
    sk.attach_posed(geo.tube('trigger_line', [p(v) for v in pts], s_(0.22), s_(0.22), M['rubber'], segs=6),
                    'wrist_r')
    # the cable from the pack's lower right corner, looping by the hip, into the receiver's rear; it rides with the
    # launcher, its end inside the pack paying out as the elbow swings out in the run
    c3 = L(*along(rc, -1.15, 0.2))
    pts = [Vector((-3.1, -0.6, 28.9)), Vector((-3.1, -2.2, 28.9)), Vector((-2.6, -4.8, 26.6)),
           Vector((-0.8, -5.9, 25.4)), c3 + L.dir((-0.9, -0.5, -0.6)), c3]
    sk.attach_posed(cable('launcher_cable', pts, 0.36, M['rubber']), 'wrist_r')


def bandolier(sk, M, k):
    """The bandolier (S6-C-GR187): a strap from the left shoulder down across the chest to the right hip, five
    grenade shells in its loops down the left chest, each a round-nosed shell lying across the strap, pointing to
    the figure's left; dull bronze-brass as painted (the Art Director, 2026-12-17: ammunition, not the augmentation
    tech the style guide's "no brass" is about), a brass rim at the base, no lights."""
    pts = [(-2.0, 2.9 * k, 35.6), (0.2, 3.0 * k, 36.6), (body_front(34.6, k) + 0.55, 2.4, 34.6)]
    for y, z in ((0.3, 31.6), (-1.9, 28.6), (-3.0, 26.2)):
        pts.append((body_front(z, k) + 0.62 - 0.05 * (y / k) ** 2, y * k, z))
    sk.attach(band('bandolier', pts, 1.2, 0.35, M['web'], up=(0.0, 0.0, 1.0)), 'chest')
    a = Vector((body_front(33.9, k) + 0.62, 2.0, 33.9))
    b = Vector((body_front(29.3, k) + 0.62, -1.5, 29.3))
    ax = Vector((0.35, 0.88, -0.3)).normalized()          # each shell's axis: to the figure's left, a little forward
    for i in range(5):
        c = a.lerp(b, i / 4.0)
        c = c + Vector((0.42 - 0.05 * ((c.y / k) ** 2), 0, 0))
        base_, nose = c - ax * 0.85, c + ax * 0.55
        sk.attach(rod(f'grenade{i}', base_, nose, 0.56, M['shell'], segs=14), 'chest')
        sk.attach(ball(f'grenade_nose{i}', nose, (0.56, 0.56, 0.56), M['shell'], segs=14, rings=8), 'chest')
        sk.attach(rod(f'grenade_rim{i}', base_ - ax * 0.12, base_ + ax * 0.12, 0.62, M['shell'], segs=14), 'chest')
        sk.attach(rod(f'grenade_loop{i}', c - ax * 0.35, c - ax * 0.02, 0.6, M['web'], segs=12), 'chest')


def grenadier():
    """The Grenadier (ObjectKind Grenadier): the launcher on its mount on the right forearm, aimed forward and up;
    the bandolier, the vest, the harness and the compact pack; the left arm hangs free."""
    asset, M, sk, pack = base(GREN_K, 'grenadier', big_pack=False)
    bandolier(sk, M, GREN_K)
    hide_in_sleeve(sk)

    def attach():
        launcher(sk, M)

    animate(sk, GREN_HOLD, GREN_SPEED, attach=attach, run_hold=GREN_RUN_HOLD, hang=HANG_STRAIGHT)
    return asset
