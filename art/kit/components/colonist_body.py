"""The Colonist's body (component): the muscular bodysuit with its pearl panels, the player-colour shoulder pads and
chest and back panels, the neck, the gloved hands and the boots. The Legionnaire's and the Slinger's (they share the
armour). The helmet, the tail and the weapons are components of their own.

Look: the views the user approved on 2026-12-18 (step 2 of the asset workflow; assets.md > The Colonist's views
approved): a near-black violet bodysuit over a muscular build (broad chest, narrow waist, a defined abdomen) with
bright pearl panels lying on it: the chest plate over the pectorals, round the flanks and over the upper back; the
flanks down to the hips, where a band runs round the hips and meets in a point at the crotch; a strip down the front
and outside of each thigh and of each shin, on the outside of each upper arm and forearm; pearl boots on dark soles.
The abdomen and a V down the spine stay dark, and so do the seat, the inner thighs, the knees and the elbows. Player
colour: the round shoulder pads, a panel at the top of the sternum and another between the shoulder blades. The neck:
the grey-blue scaled skin of the tail.

How: the suit's forms are metaballs (ellipsoids for the muscles, capsules for the limbs), one field per region (the
torso, each arm, each leg, each hand, each boot) so the regions don't web together; each field becomes a smooth mesh,
cut into the segments that hang on the joints (the torso at the waist, the arms at the elbows, the legs at the knees),
the cuts overlapping so no gap opens when a joint bends. The pearl panels are the suit's own faces, coloured by where
they lie (`paint_*`); the player-colour pads and panels are meshes of their own, laid on the surface.

Places in base su at the biped's rest pose (art/kit/biped.py): front +X, the figure's left +Y.
"""
import math

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree

from kit import biped
from kit.biped import ANKLE_Z, CHEST, KNEE_Z, NECK, PELVIS

F = 0.575      # a lone metaball's visible radius per unit radius (stiffness 2, threshold 0.6)
RES = 0.11     # base su: the metaball surface's resolution
UP = 20.0      # metaballs are built this much larger, then shrunk: their resolution has a floor of 0.005 units

SUIT, PEARL, SKIN = 0, 1, 2       # the suit meshes' material slots

WAIST_CUT = (19.7, 20.7)          # the torso's cut (z): the pelvis keeps what is below the top, the chest above the bottom
LIMB_OVERLAP = 0.5                # su each side of the elbow and the knee


# -- metaballs ------------------------------------------------------------------------------------------------------

def ell(c, r, rot=None):
    """An ellipsoid element: centre, visible radii (su), turned by Euler degrees."""
    return ('ELLIPSOID', Vector(c), Vector(r), rot)


def cap(a, b, r):
    """A capsule element from a to b, visible radius r (su)."""
    return ('CAPSULE', (Vector(a), Vector(b)), r, None)


def lerp(a, b, t):
    return Vector(a).lerp(Vector(b), t)


def field(U, name, elems):
    """The smooth surface through metaball elements, as a BMesh in base su."""
    k = U.k
    mb = bpy.data.metaballs.new('mb_' + name)
    mb.resolution = mb.render_resolution = UP * RES * k
    mb.threshold = 0.6
    for kind, co, r, rot in elems:
        e = mb.elements.new()
        e.stiffness = 2.0
        if kind == 'ELLIPSOID':
            e.type = 'ELLIPSOID'
            e.co = UP * k * co
            e.radius = UP * k
            e.size_x, e.size_y, e.size_z = (v / F for v in r)
            if rot:
                e.rotation = Euler([math.radians(a) for a in rot]).to_quaternion()
        else:
            a, b = co
            d = b - a
            e.type = 'CAPSULE'
            e.co = UP * k * (a + b) / 2
            e.radius = UP * k * r / F
            e.size_x = UP * k * d.length / 2
            e.rotation = Vector((1, 0, 0)).rotation_difference(d.normalized())
    ob = bpy.data.objects.new('mb_' + name, mb)
    bpy.context.scene.collection.objects.link(ob)
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(ob)
    bpy.data.metaballs.remove(mb)
    bm = bmesh.new()
    bm.from_mesh(me)
    bpy.data.meshes.remove(me)
    bmesh.ops.scale(bm, vec=Vector((1, 1, 1)) / (UP * k), verts=bm.verts)
    return bm


def paint(bm, rule):
    """Sets each face's material slot by `rule(centre, normal)` (base su)."""
    for f in bm.faces:
        f.material_index = rule(f.calc_center_median(), f.normal)


def cut(bm, keep):
    """A copy of `bm` with only the faces whose centre `keep` accepts."""
    c = bm.copy()
    bmesh.ops.delete(c, geom=[f for f in c.faces if not keep(f.calc_center_median())], context='FACES')
    return c


def mesh(U, name, bm, mats, smooth=True):
    """An object from a BMesh in base su: its vertices where they stand (Blender units), the object at the origin."""
    bm = bm.copy()
    bmesh.ops.scale(bm, vec=Vector((U.k, U.k, U.k)), verts=bm.verts)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for p in me.polygons:
        p.use_smooth = smooth
    for m in mats:
        me.materials.append(m)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def around(c, axis_x, axis_y, s):
    """The angle (degrees) of a point round a vertical limb at (axis_x, axis_y): 0 the front, 90 its outside (side
    s: +1 left, -1 right), 180 the back, -90 the inside."""
    return math.degrees(math.atan2(s * (c.y - axis_y), c.x - axis_x))


def ramp(z, table):
    """Linear interpolation in [(z, value), ...] (z rising), held at the ends."""
    if z <= table[0][0]:
        return table[0][1]
    for (z0, v0), (z1, v1) in zip(table, table[1:]):
        if z <= z1:
            return v0 + (v1 - v0) * (z - z0) / (z1 - z0)
    return table[-1][1]


# -- the forms ------------------------------------------------------------------------------------------------------

def torso_elems():
    """The trunk from the hips to the base of the neck: a barrel chest narrowing fast under the pectorals to a narrow
    waist, the hips flaring again to the thighs (the views: 10 su across the shoulders, 4.1 at the waist, 7 at the
    hips); deep at the chest (5.5 su), the upper back round."""
    e = [
        ell((0.15, 0, 25.9), (2.35, 2.2, 2.4)),         # ribcage
        ell((0.3, 0, 22.6), (1.65, 1.85, 1.6)),         # waist
        ell((0.75, 0, 21.6), (1.1, 1.25, 1.9)),         # abdomen
        ell((0.1, 0, 19.6), (1.6, 2.3, 1.6)),           # pelvis
    ]
    for s in (1, -1):
        e += [
            ell((1.45, s * 1.4, 26.3), (1.05, 1.5, 1.25), (s * 8, 0, 0)),       # pectoral
            ell((-1.4, s * 1.3, 27.0), (1.45, 1.35, 1.7)),                      # upper back
            ell((1.0, s * 1.05, 27.8), (1.2, 1.35, 0.9)),                       # top of the chest, under the collarbone
            ell((-1.2, s * 0.8, 22.5), (1.1, 0.8, 2.2)),                        # the small of the back
            ell((-0.7, s * 1.75, 25.3), (0.95, 1.0, 1.6)),                      # lat
            ell((-0.2, s * 1.75, 28.5), (1.0, 1.55, 0.7), (-s * 22, 0, 0)),     # trapezius
            ell((0.5, s * 1.75, 20.9), (1.05, 0.85, 1.5)),                      # oblique
            ell((-0.75, s * 0.95, 18.6), (1.0, 0.95, 1.2)),                     # the seat
        ]
    return e


def arm_elems(side):
    s = 1 if side == 'l' else -1
    r = biped.rest(side)
    sh, el, wr = Vector(r['shoulder']), Vector(r['elbow']), Vector(r['wrist'])
    return [
        ell(sh + Vector((0.1, s * 0.1, -0.5)), (1.0, 0.85, 1.25)),               # deltoid, under the pad
        cap(sh + Vector((0, 0, -0.6)), el, 0.82),                                # upper arm
        ell(lerp(sh, el, 0.55) + Vector((0.45, 0, 0)), (0.66, 0.66, 1.5)),      # biceps
        ell(lerp(sh, el, 0.45) + Vector((-0.45, 0, 0)), (0.66, 0.7, 1.6)),      # triceps
        cap(el, wr, 0.52),                                                       # forearm
        ell(lerp(el, wr, 0.28), (0.85, 0.95, 1.6)),                              # forearm muscle
    ]


def leg_elems(side):
    """A heavy leg (the views: the thigh 3.4 su across at the top, the calf 2.6)."""
    s = 1 if side == 'l' else -1
    r = biped.rest(side)
    hp, kn, an = Vector(r['hip']), Vector(r['knee']), Vector(r['ankle'])
    return [
        ell(hp + Vector((0.15, s * 0.05, -1.3)), (1.45, 1.6, 1.8)),             # top of the thigh
        cap(hp + Vector((0, 0, -1.0)), kn, 1.05),                                # thigh
        ell(lerp(hp, kn, 0.42) + Vector((0.4, s * 0.15, 0)), (1.3, 1.25, 2.9)),  # quadriceps
        ell(lerp(hp, kn, 0.45) + Vector((-0.7, 0, 0)), (1.2, 1.1, 2.8)),        # hamstrings
        ell(kn, (0.85, 0.85, 0.9)),                                              # knee
        cap(kn, an + Vector((0, 0, 0.4)), 0.65),                                 # shin
        ell(lerp(kn, an, 0.28) + Vector((-0.6, 0, 0)), (1.2, 1.25, 2.1)),       # calf
        ell(lerp(kn, an, 0.7), (0.7, 0.75, 1.8)),                                # lower shin
    ]


def hand_elems(side, fist=False):
    """A gloved hand, open and hanging (the views), or a fist to close on a grip."""
    s = 1 if side == 'l' else -1
    wr = Vector(biped.rest(side)['wrist'])
    if fist:
        return [ell(wr + Vector((0.05, 0, -0.9)), (0.74, 0.6, 0.98)),
                ell(wr + Vector((0.55, -s * 0.15, -0.6)), (0.3, 0.3, 0.55))]
    return [
        ell(wr + Vector((0.05, 0, -0.85)), (0.62, 0.5, 0.8), (0, 0, -s * 30)),        # palm, turned to the thigh
        ell(wr + Vector((0.1, -s * 0.06, -2.1)), (0.55, 0.27, 0.8), (s * 8, 0, 0)),  # fingers, a little curled in
        ell(wr + Vector((0.62, -s * 0.15, -1.1)), (0.22, 0.24, 0.6), (0, -18, 0)),   # thumb, along the front
    ]


def boot_elems(side):
    """A rounded boot: the heel, the instep, the toe, the cuff round the ankle."""
    a = Vector(biped.rest(side)['ankle'])
    return [
        ell(a + Vector((-0.6, 0, -0.75)), (0.85, 0.9, 0.85)),        # heel
        ell(a + Vector((0.45, 0, -0.85)), (1.15, 0.95, 0.75)),       # instep
        ell(a + Vector((1.4, 0, -0.98)), (0.85, 0.92, 0.58)),        # toe
        cap(a + Vector((0, 0, -0.5)), a + Vector((0, 0, 1.3)), 0.72),  # cuff
    ]


# -- the panels -----------------------------------------------------------------------------------------------------

# The torso's panels, read off the approved views. Seen from the front and from behind they are bands across (y)
# at each height (z); round the sides they follow the way round the trunk, u: 0 the front's middle, 1 the side, 2 the
# back's middle (the angle round the trunk's axis over 90 degrees).
TRUNK_X = 0.3
PLATE_LO = [(0.0, 25.0), (0.6, 25.0), (1.0, 25.8), (1.4, 25.6), (2.0, 25.6)]   # the chest and upper back plate's lower edge
BELT_HI = [(0.0, 18.6), (0.75, 20.8), (1.0, 21.0), (1.4, 20.6), (2.0, 19.9)]   # the band round the hips: its top
BELT_LO = [(0.0, 17.5), (0.75, 19.3), (1.0, 19.6), (1.4, 19.2), (2.0, 18.4)]   # and its bottom (a point at the crotch)
ABDOMEN = [(19.0, 1.0), (20.5, 1.35), (21.5, 1.45), (23.0, 1.3), (25.0, 1.0)]  # half the dark abdomen's width
SPINE = [(20.0, 1.0), (21.5, 1.4), (23.0, 1.45), (24.5, 1.1), (25.6, 0.45)]   # half the dark V down the back's width
STRIP = [(19.0, 0.8), (23.0, 0.8), (24.6, 1.6)]                               # the pearl strips beside them


def paint_torso(c, n):
    u = abs(math.degrees(math.atan2(c.y, c.x - TRUNK_X))) / 90.0
    y, z = abs(c.y), c.z
    if ramp(u, BELT_LO) < z < ramp(u, BELT_HI):
        return PEARL                                    # the band round the hips
    if z < ramp(u, BELT_HI):
        return SUIT                                     # the seat, the crotch
    if u < 0.8:                                         # the front
        if z > 25.0:
            return SUIT if y < 0.22 and z < 26.1 else PEARL   # the chest plate, dark in the cleft of the pectorals
        w = ramp(z, ABDOMEN)
        return PEARL if w < y < w + ramp(z, STRIP) else SUIT
    if u > 1.3:                                         # the back
        w = ramp(z, SPINE)
        if z > 25.6:
            return PEARL
        return PEARL if w < y < w + ramp(z, STRIP) else SUIT
    return PEARL if z > ramp(u, PLATE_LO) else SUIT     # the sides: dark under the arms


def paint_arm(side):
    s = 1 if side == 'l' else -1
    r = biped.rest(side)
    el, wr = r['elbow'], r['wrist']

    def rule(c, n):
        a = around(c, el[0], el[1], s)
        if el[2] + 0.6 < c.z < 26.4 and 25 < a < 165:
            return PEARL                                # the upper arm's plate, round the outside
        if abs(c.z - el[2]) < 0.55 and abs(a) > 150:
            return PEARL                                # the elbow's cap, behind
        if wr[2] + 0.8 < c.z < el[2] - 0.8 and 20 < a < 150:
            return PEARL                                # the bracer
        return SUIT
    return rule


def paint_leg(side):
    s = 1 if side == 'l' else -1
    r = biped.rest(side)
    hp = r['hip']

    def rule(c, n):
        if c.z > 17.6:
            return paint_torso(c, n)                    # the top of the thigh continues the band round the hips
        a = around(c, hp[0], hp[1], s)
        t = (17.0 - c.z) / 5.4                          # down the thigh's panels, which narrow toward the knee
        if 0 < t < 1 and 25 + 15 * t < a < 85:
            return PEARL                                # the thigh's panel, front and outside
        if 0.1 < t < 0.95 and 118 < a < 172 - 10 * t:
            return PEARL                                # and behind it, outside
        if 3.2 < c.z < 9.0 and (5 < a < 75 or 115 < a < 165):
            return PEARL                                # the shin's panels, front and outside, and behind
        return SUIT
    return rule


def surface(bm):
    """A ray caster on a BMesh (base su): (point, normal) where a ray from `origin` along `d` first meets it."""
    tree = BVHTree.FromBMesh(bm)

    def hit(origin, d):
        p, nrm, _, _ = tree.ray_cast(Vector(origin), Vector(d).normalized())
        return p, nrm
    return hit


def panel(name, at, normal, w_top, w_bottom, h, t, bevel):
    """A plate lying on a surface: `t` thick along `normal`, `h` tall, `w_top` wide at its top and `w_bottom` at its
    bottom, its edges rounded. A BMesh in base su."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:                                 # x: thickness, y: width, z: height
        v.co.x *= t
        v.co.z *= h
        v.co.y *= w_top if v.co.z > 0 else w_bottom
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, offset_type='OFFSET', segments=3, profile=0.5,
                    affect='EDGES', clamp_overlap=True)
    n = Vector(normal).normalized()
    up = Vector((0, 0, 1))
    up = (up - up.dot(n) * n).normalized()
    rot = Matrix((n, up.cross(n), up)).transposed()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(Vector(at)) @ rot.to_4x4(), verts=bm.verts)
    return bm


# -- the body -------------------------------------------------------------------------------------------------------

def build(sk, M, fist=False):
    """The body on the skeleton `sk` (rest pose): every mesh hung on its joint; returns them."""
    U = sk.u
    out = []

    def put(name, bm, mats, joint, smooth=True):
        o = mesh(U, name, bm, mats, smooth)
        sk.attach(o, joint)
        out.append(o)
        return o

    suit = [M['suit'], M['pearl'], M['skin']]

    torso = field(U, 'torso', torso_elems())
    paint(torso, paint_torso)
    put('torso_lower', cut(torso, lambda c: c.z < WAIST_CUT[1]), suit, 'pelvis')
    put('torso_upper', cut(torso, lambda c: c.z > WAIST_CUT[0]), suit, 'chest')

    hit = surface(torso)
    p, nrm = hit((9.0, 0.0, 26.95), (-1, 0, 0))
    put('chest_panel', panel('chest_panel', p + nrm * 0.1, nrm, 2.4, 1.7, 1.95, 0.34, 0.12), [M['team']], 'chest')
    p, nrm = hit((-9.0, 0.0, 26.6), (1, 0, 0))
    put('back_panel', panel('back_panel', p + nrm * 0.1, nrm, 2.5, 1.9, 2.1, 0.34, 0.12), [M['team']], 'chest')
    torso.free()

    for side, s in biped.SIDES:
        r = biped.rest(side)
        el, kn = r['elbow'], r['knee']
        arm = field(U, 'arm_' + side, arm_elems(side))
        paint(arm, paint_arm(side))
        put(f'upper_arm_{side}', cut(arm, lambda c, z=el[2]: c.z > z - LIMB_OVERLAP), suit, f'shoulder_{side}')
        put(f'forearm_{side}', cut(arm, lambda c, z=el[2]: c.z < z + LIMB_OVERLAP), suit, f'elbow_{side}')
        arm.free()
        put(f'elbow_{side}', field(U, 'elbow_' + side, [ell(el, (0.6, 0.6, 0.6))]), [M['suit']], f'elbow_{side}')

        sh = Vector(r['shoulder'])
        put(f'pad_{side}', field(U, 'pad_' + side, [ell(sh + Vector((0.05, s * 0.15, -0.05)), (1.75, 1.55, 1.65), (s * 15, 0, 0))]),
            [M['team']], f'shoulder_{side}')

        leg = field(U, 'leg_' + side, leg_elems(side))
        paint(leg, paint_leg(side))
        put(f'thigh_{side}', cut(leg, lambda c, z=kn[2]: c.z > z - LIMB_OVERLAP), suit, f'hip_{side}')
        put(f'shin_{side}', cut(leg, lambda c, z=kn[2]: c.z < z + LIMB_OVERLAP), suit, f'knee_{side}')
        leg.free()
        put(f'knee_pad_{side}', field(U, 'knee_pad_' + side, [ell(Vector(kn) + Vector((0.72, 0, 0.1)),
                                                                   (0.34, 0.6, 0.72))]), [M['suit']], f'knee_{side}')

        put(f'hand_{side}', field(U, 'hand_' + side, hand_elems(side, fist)), [M['glove']], f'wrist_{side}')

        boot = field(U, 'boot_' + side, boot_elems(side))
        for v in boot.verts:
            v.co.z = max(v.co.z, 0.0)                   # a flat sole on the ground
        paint(boot, lambda c, n: SUIT if c.z < 0.42 else PEARL)
        put(f'boot_{side}', boot, [M['suit'], M['pearl']], f'ankle_{side}')

    neck = field(U, 'neck', [cap((0.25, 0, 27.4), (0.42, 0, 30.4), 0.7)])
    put('neck', neck, [M['skin']], 'neck')
    return out
