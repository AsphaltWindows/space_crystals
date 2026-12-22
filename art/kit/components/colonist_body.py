"""The Colonist's body (component): the muscular bodysuit with its pearl panels, the player-colour shoulder pads and
chest and back panels, the neck, the gloved hands and the boots. The Legionnaire's and the Slinger's (they share the
armour). The helmet, the tail and the weapons are components of their own.

Look: the views the user approved on 2026-12-18 (step 2 of the asset workflow; assets.md > The Colonist's views
approved): a dark violet bodysuit over a muscular build (broad chest, narrow waist, a defined abdomen) with
bright pearl panels lying on it (laid out below, `# -- the panels`, as measured on the views): the chest plate over
the pectorals and a yoke over the shoulder blades; a strip down each flank beside the dark abdomen, and one down each
side of the dark back; a band round the hips, a V over the lower belly and another down the small of the back, its point a ring round the tail's root; on each
thigh a panel in front tapering to a point above the knee and a blade behind; on each shin a panel in front and one
behind; plates over the outer half of each upper arm and forearm, a cap behind each elbow; pearl boots on dark
soles. Player colour: the shoulder pads (oval shells over the shoulders, the front-most thing there), a panel at the top of
the sternum and another between the shoulder blades. The neck: the grey-blue scaled skin of the tail.

How: the suit's forms are metaballs (ellipsoids for the muscles, capsules for the limbs), one field per region (the
torso, each arm, each leg, each hand, each boot) so the regions don't web together; each field becomes a smooth mesh,
cut into the segments that hang on the joints (the torso at the hips and the waist, the arms at the elbows, the legs
at the knees),
the cuts overlapping so no gap opens when a joint bends. The pearl panels are the suit's own faces, coloured by where
they lie (`paint_*`); the player-colour pads and panels are meshes of their own, laid on the surface.

The panels stand proud (`relief`; the render stage, 2026-12-22: artifacts/art_director/insights.md, "4K is the detail
target"; the user approved the look at 1080p, 1440p and 4K). Every approved body view (front, back, left, right) draws
each pearl panel as a plate lying on the suit, its border a lit rim beside a dark outline, 0.3-0.4 su together
(measured at 32-35 px per su). Flush, the panels' borders were only a change of colour at 128 px per tile; so the
suit's surface is set RELIEF_IN in along its normals and each panel RELIEF_OUT out, a 0.2 su step at every panel's
border, its walls pearl. With the finish's edge wear on the plate's rim and its grime in the crease at the step's foot
(kit/finish.py), the border reads as a line about 0.5 su wide (1 px at 128 px per tile, the step itself 0.4 px). Done
on each field after its paint and before its cuts, so the segments' overlaps stay as they were. The silhouette moves
by 0.1 su at most: out where a panel is the outline, in where the suit is. Departures: the step follows the panels'
painted borders, which run along the field's faces (a stair at the field's resolution, 0.11 su, a quarter of a pixel
at 128); the boots (each one pearl plate), the elbow caps and the player-colour pads and panels, meshes of their own,
keep their surfaces; the team panels sit on the stepped surface as they sat on the flush one.

Places in base su at the biped's rest pose (art/kit/biped.py): front +X, the figure's left +Y.
"""
import math

from mathutils import Vector

from kit import biped
from kit.components.forms import around, cap, cut, ell, field, lerp, mesh, offset_region, paint, panel, ramp, surface

SUIT, PEARL, SKIN = 0, 1, 2       # the suit meshes' material slots

WAIST_CUT = (19.7, 20.7)          # the torso's cut at the hips (z): the pelvis keeps what is below the top, the belly above
BELLY_CUT = (22.6, 23.4)          # and at the waist's narrowest: the belly below the top, the chest above the bottom
LIMB_OVERLAP = 0.5                # su each side of the elbow and the knee (filler balls close the bend)
SHINGLE = 0.15                    # su the lower torso steps in under the upper over the waist's overlap
RELIEF_OUT = 0.1                  # su the pearl panels stand out of the approved surface
RELIEF_IN = 0.1                   # and the suit sinks into it: the panels' border a 0.2 su step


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
            ell((0.2, s * 2.4, 19.0), (1.2, 1.0, 1.3)),                         # the hip, so the waist runs into the thigh
            ell((-0.3, s * 1.3, 29.2), (0.9, 0.75, 0.7)),                       # the collar, beside the neck
        ]
    e.append(ell((-0.9, 0, 28.4), (1.0, 1.1, 0.7)))                              # the nape, between the trapezii
    e.append(ell((-1.0, 0, 29.4), (1.0, 1.5, 0.9)))                              # the collar behind the neck
    return e


def arm_elems(side):
    s = 1 if side == 'l' else -1
    r = biped.rest(side)
    sh, el, wr = Vector(r['shoulder']), Vector(r['elbow']), Vector(r['wrist'])
    return [
        ell(sh + Vector((-0.1, s * 0.1, -0.6)), (0.8, 0.8, 1.1)),                # deltoid, inside the pad
        cap(sh + Vector((0, 0, -0.6)), el, 0.88),                                # upper arm
        ell(lerp(sh, el, 0.55) + Vector((0.45, 0, 0)), (0.66, 0.66, 1.5)),      # biceps
        ell(lerp(sh, el, 0.45) + Vector((-0.45, 0, 0)), (0.66, 0.7, 1.6)),      # triceps
        cap(el, wr, 0.57),                                                       # forearm
        ell(lerp(el, wr, 0.28), (0.85, 0.95, 1.6)),                              # forearm muscle
    ]


def leg_elems(side):
    """A heavy leg (the views: the thigh 3.6 su across at the top, 3.4 deep; the calf 2.6, widest at z 8.5-9)."""
    s = 1 if side == 'l' else -1
    r = biped.rest(side)
    hp, kn, an = Vector(r['hip']), Vector(r['knee']), Vector(r['ankle'])
    return [
        ell(hp + Vector((0.15, -s * 0.05, -1.0)), (1.4, 1.75, 1.7)),            # top of the thigh, under the hip
        cap(hp + Vector((0, 0, -1.0)), kn, 1.05),                                # thigh
        ell(lerp(hp, kn, 0.42) + Vector((0.4, s * 0.15, 0)), (1.3, 1.4, 2.9)),   # quadriceps
        ell(lerp(hp, kn, 0.45) + Vector((-0.7, 0, 0)), (1.2, 1.1, 2.8)),        # hamstrings
        ell(kn, (0.85, 0.85, 0.9)),                                              # knee
        cap(kn, an + Vector((0, 0, 0.4)), 0.72),                                 # shin
        ell(lerp(kn, an, 0.2) + Vector((-0.6, 0, 0)), (1.2, 1.25, 2.1)),        # calf
        ell(lerp(kn, an, 0.7), (0.62, 0.66, 1.8)),                               # lower shin
    ]


PALM = 65.0     # degrees the open hand's palm turns from facing the thigh, so its back shows from the front (the views)


def _palm(x, y, z, s):
    """An offset across the palm turned with it about Z."""
    a = math.radians(-s * PALM)
    return Vector((x * math.cos(a) - y * math.sin(a), x * math.sin(a) + y * math.cos(a), z))


def hand_elems(side, fist=False):
    """A gloved hand, open and hanging (the views), or a fist to close on a grip."""
    s = 1 if side == 'l' else -1
    wr = Vector(biped.rest(side)['wrist'])
    if fist:
        return [ell(wr + Vector((0.05, 0, -0.9)), (0.74, 0.6, 0.98)),
                ell(wr + Vector((0.55, -s * 0.15, -0.6)), (0.3, 0.3, 0.55))]
    return [                                            # the views: 3.9 su from the wrist to the fingertips
        ell(wr + Vector((0.05, 0, -1.0)), (0.7, 0.45, 0.95), (0, 0, -s * PALM)),       # palm, its back half to the front
        ell(wr + _palm(0.32, -s * 0.06, -2.75, s), (0.3, 0.26, 1.05), (s * 8, 0, -s * PALM)),   # the first two fingers
        ell(wr + _palm(-0.22, -s * 0.06, -2.6, s), (0.28, 0.25, 0.95), (s * 8, 0, -s * PALM)),  # the other two
        ell(wr + Vector((0.7, -s * 0.15, -1.35)), (0.24, 0.25, 0.7), (0, -18, 0)),     # thumb, along the front
    ]


def boot_elems(side):
    """A sneaker-like boot, 5.4 su long (the views): the heel, the instep, a long toe box about 1.4 tall, a cuff
    standing clear of the shin round the ankle up to about z 2.6-3.0."""
    a = Vector(biped.rest(side)['ankle'])
    return [
        ell(a + Vector((-0.55, 0, -0.5)), (0.85, 0.88, 1.1)),        # heel
        ell(a + Vector((0.6, 0, -0.55)), (1.3, 0.92, 1.0)),          # instep
        ell(a + Vector((2.6, 0, -0.85)), (1.35, 0.95, 0.7)),         # toe box
        cap(a + Vector((-0.1, 0, -0.6)), a + Vector((0.1, 0, 0.9)), 0.85),   # cuff
    ]


def sole_elems(side):
    """The dark sole under the boot, a little proud of it all round."""
    a = Vector(biped.rest(side)['ankle'])
    return [ell(Vector((a.x - 0.5, a.y, 0.12)), (0.95, 0.95, 0.28)),
            ell(Vector((a.x + 1.0, a.y, 0.12)), (1.5, 0.92, 0.28)),
            ell(Vector((a.x + 2.8, a.y, 0.12)), (1.2, 0.95, 0.28))]


# -- the panels -----------------------------------------------------------------------------------------------------

# Measured on the approved views (2026-12-18, after the first critical review: `paintmap.py`, each view's colours row
# by row beside the model's, read by ray casts). The torso: seen from the front and from behind, bands across (y) at
# each height (z); round the sides by u, the way round the trunk (0 the front's middle, 1 the side, 2 the back's
# middle). Front: a pearl chest plate down to 25.2; under it the dark abdomen, 2.5-2.9 su wide at the top, narrowing
# down to a round point at 20.7 in a pearl V band over the lower belly; a thin pearl strip beside the abdomen down
# each flank to the band, the waist's edge dark beyond it. Back: a pearl yoke across the shoulders down to 26; below
# it the back dark to the band, but for a narrow pearl strip each side curving in toward the spine and out again; the
# band a V down the small of the back to a ring round the tail's root. Below the band the suit is dark (the seat, the crotch) but for the thighs'
# panels.
TRUNK_X = 0.3
FRONT_BELT_HI = [(0.0, 20.7), (0.6, 21.0), (1.4, 21.6), (2.1, 22.1)]        # the V band in front, its top by |y|
FRONT_BELT_LO = [(0.0, 18.8), (0.3, 19.0), (0.5, 19.5), (0.7, 20.0), (1.0, 20.5), (1.5, 21.0), (2.1, 21.5)]
BELT_HI = [(0.8, 22.1), (1.0, 22.2), (1.3, 21.8), (1.5, 21.6), (1.75, 21.0), (2.0, 20.8)]   # round the sides and
BELT_LO = [(0.8, 21.5), (1.0, 21.3), (1.3, 21.0), (1.5, 20.2), (1.75, 19.6), (2.0, 19.8)]   # the back, by u
CHEST_LO = 25.2                                                              # the chest plate's foot, in front
PLATE_LO = [(0.8, 25.2), (1.0, 25.2), (1.3, 25.9)]                           # and round the sides, under the arms
ABDOMEN = [(20.6, 0.2), (21.0, 0.5), (21.5, 0.65), (22.0, 0.75), (22.5, 0.85), (23.0, 0.9), (23.5, 1.05),
           (24.0, 1.15), (24.5, 1.35), (25.0, 1.45), (25.5, 1.25), (26.0, 1.25), (26.3, 0.9), (26.6, 0.0)]   # half
# its width, by z; closing above the chest panel, so the collar is pearl round the neck
FLANK = [(21.5, 0.3), (22.5, 0.55), (23.0, 0.35), (24.0, 0.45), (24.5, 0.35), (25.2, 0.35)]    # the strip beside it
YOKE = [(0.0, 26.15), (1.3, 26.15), (2.5, 25.9), (3.0, 25.9)]                # the yoke's foot, by |y|
BACK_STRIP = [(22.0, 1.25), (23.0, 1.1), (24.0, 1.3), (24.5, 1.65), (25.0, 2.15), (25.5, 2.55)]   # the back strips'
# inner edge, swinging out to the armpits at the top
TAIL_RING = (19.7, 1.15)      # the band's point at the back: a pearl disc round the tail's root (centre z, radius)
BACK_STRIP_W = 0.4

# The thighs: a front panel from under the band (z 20) tapering to a point above the knee (the front and side views
# disagree on how far out it lies: it is set where both see it); a narrow blade behind, outside, from under the band
# to above the knee. The shins: a panel down the front, wrapping a little round the outside, and a narrow one behind,
# outside. Angles round each limb (forms.around): 0 its front, 90 its outside, 180 its back.
THIGH = (19.5, 13.2)
BLADE = (20.3, 14.2)


def thigh_panel(c):
    s = 1 if c.y > 0 else -1
    hp = biped.rest('l' if s > 0 else 'r')['hip']
    a = around(c, hp[0], hp[1], s)
    t = (THIGH[0] - c.z) / (THIGH[0] - THIGH[1])
    # the front panel: its inner edge from -6 degrees at the top to 10 at its point; its outer edge at 60 for the
    # upper part, closing to the point (between the front view, which sees it narrower, and the side, wider)
    if 0 <= t < 1 and -6 + 16 * t < a < (60 if t < 0.6 else 60 - 50 * (t - 0.6) / 0.4):
        return PEARL
    t = (BLADE[0] - c.z) / (BLADE[0] - BLADE[1])
    if 0 <= t < 1 and abs(a - 142) < 22 * (1 - t) ** 0.25:
        return PEARL
    return SUIT


def paint_torso(c, n):
    u = abs(math.degrees(math.atan2(c.y, c.x - TRUNK_X))) / 90.0
    y, z = abs(c.y), c.z
    if u < 0.8:
        lo, hi = ramp(y, FRONT_BELT_LO), ramp(y, FRONT_BELT_HI)
    else:
        lo, hi = ramp(u, BELT_LO), ramp(u, BELT_HI)
    if lo < z < hi:
        return PEARL                                    # the band round the hips
    if u > 1.5 and (y / TAIL_RING[1]) ** 2 + ((z - TAIL_RING[0]) / TAIL_RING[1]) ** 2 < 1:
        return PEARL                                    # its point at the back, round the tail's root
    if z <= lo:
        return thigh_panel(c)                           # the seat, the crotch; the thighs' panels start under it
    if u < 0.8:                                         # the front
        w = ramp(z, ABDOMEN)
        if y < w:
            return SUIT
        return PEARL if z > CHEST_LO or y < w + ramp(z, FLANK) else SUIT
    if u > 1.15 and z <= ramp(y, YOKE):                 # the back strips, out to the armpits
        w = ramp(z, BACK_STRIP)
        if w < y < w + BACK_STRIP_W:
            return PEARL
    if u > 1.3:                                         # the back
        return PEARL if z > ramp(y, YOKE) else SUIT
    return PEARL if z > ramp(u, PLATE_LO) else SUIT     # the sides: dark under the arms


def _turn(a, b):
    """The angle from b to a, -180 to 180."""
    return (a - b + 180) % 360 - 180


def paint_arm(side):
    """The upper arm's plate and the forearm's bracer cover the outer half, seen from the front and from behind (the
    views' share of pearl, measured), the plate running up under the pad; a dark band round the elbow (its cap is a
    mesh of its own)."""
    s = 1 if side == 'l' else -1
    r = biped.rest(side)
    el, wr = r['elbow'], r['wrist']

    def rule(c, n):
        a = around(c, el[0], el[1], s)
        if el[2] + 1.4 < c.z < 26.4 and abs(_turn(a, 90)) < 85:
            return PEARL                                # the upper arm's plate, 5 to 175 degrees
        if wr[2] + 0.9 < c.z < el[2] - 0.6 and abs(_turn(a, 80)) < 85:
            return PEARL                                # the bracer, -5 to 165 degrees
        return SUIT
    return rule


def paint_leg(side):
    s = 1 if side == 'l' else -1
    kn = biped.rest(side)['knee']

    def rule(c, n):
        if c.z > 17.6:
            return paint_torso(c, n)                    # the top of the thigh, round the band
        if c.z > 11.5:
            return thigh_panel(c)
        a = around(c, kn[0], kn[1], s)
        if 3.3 < c.z < 9.6 and -20 < a < 60:
            return PEARL                                # the shin's front panel
        if 3.2 < c.z < 10.2 and 135 < a < 165:
            return PEARL                                # and the one behind, outside
        return SUIT
    return rule


def relief(bm, out=RELIEF_OUT, inn=RELIEF_IN):
    """The pearl panels raised off the suit, in place on a closed painted field (base su): the whole surface set
    `inn` in along its normals, then the PEARL faces extruded `out + inn` out, with pearl walls round them (a
    plate's edge)."""
    bm.normal_update()
    for v, n in [(v, v.normal.copy()) for v in bm.verts]:
        v.co -= n * inn
    bm.normal_update()
    offset_region(bm, [f for f in bm.faces if f.material_index == PEARL], out + inn)
    bm.normal_update()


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

    suit = [M['suit_violet'], M['pearl']]

    torso = field(U, 'torso', torso_elems())
    paint(torso, paint_torso)
    relief(torso)
    # three segments: the pelvis, the belly on the spine (the lean bends at the hips) and the chest (the twist turns
    # at the waist's narrowest, above the band); each lower copy shingled, stepping in under the one above, so a turn
    # shows no rim of it
    def shingled(bm, lo):
        bm.normal_update()
        for v in bm.verts:
            t = min(max((v.co.z - lo) / 0.4, 0.0), 1.0)
            v.co -= v.normal * SHINGLE * t
        return bm
    put('torso_lower', shingled(cut(torso, lambda c: c.z < WAIST_CUT[1]), WAIST_CUT[0]), suit, 'pelvis')
    put('torso_belly', shingled(cut(torso, lambda c: WAIST_CUT[0] < c.z < BELLY_CUT[1]), BELLY_CUT[0]), suit, 'spine')
    put('torso_upper', cut(torso, lambda c: c.z > BELLY_CUT[0]), suit, 'chest')

    hit = surface(torso)
    p, nrm = hit((9.0, 0.0, 26.95), (-1, 0, 0))
    nrm = (nrm + Vector((1, 0, 0))).normalized()        # nearer upright than the domed chest under it
    put('chest_panel', panel('chest_panel', p + nrm * 0.25, nrm, 2.4, 1.7, 1.95, 0.7, 0.15), [M['team']], 'chest')
    p, nrm = hit((-9.0, 0.0, 27.3), (1, 0, 0))          # the views: the back panel from 26.1 to 28.5
    put('back_panel', panel('back_panel', p + nrm * 0.25, nrm, 2.4, 2.0, 2.3, 0.7, 0.2), [M['team']], 'chest')
    torso.free()

    for side, s in biped.SIDES:
        r = biped.rest(side)
        el, kn = r['elbow'], r['knee']
        arm = field(U, 'arm_' + side, arm_elems(side))
        paint(arm, paint_arm(side))
        relief(arm)
        put(f'upper_arm_{side}', cut(arm, lambda c, z=el[2]: c.z > z - LIMB_OVERLAP), suit, f'shoulder_{side}')
        put(f'forearm_{side}', cut(arm, lambda c, z=el[2]: c.z < z + LIMB_OVERLAP), suit, f'elbow_{side}')
        arm.free()
        put(f'elbow_{side}', field(U, 'elbow_' + side, [ell(el, (0.85, 0.85, 0.85))]), [M['suit_violet']], f'elbow_{side}')
        d = Vector((math.cos(math.radians(150)), s * math.sin(math.radians(150)), 0.0))   # behind, outside
        put(f'elbow_cap_{side}', field(U, 'elbow_cap_' + side, [ell(Vector(el) + d * 0.72, (0.22, 0.5, 0.7),
                                                                    (0, 0, s * 150))]), [M['pearl']], f'elbow_{side}')

        sh = Vector(r['shoulder'])
        put(f'pad_{side}', field(U, 'pad_' + side, [ell(sh + Vector((-0.1, s * 0.15, 0.0)), (1.55, 1.3, 1.55), (s * 15, 0, 0))]),
            [M['team']], f'shoulder_{side}')

        leg = field(U, 'leg_' + side, leg_elems(side))
        paint(leg, paint_leg(side))
        relief(leg)
        put(f'thigh_{side}', cut(leg, lambda c, z=kn[2]: c.z > z - LIMB_OVERLAP), suit, f'hip_{side}')
        put(f'shin_{side}', cut(leg, lambda c, z=kn[2]: c.z < z + LIMB_OVERLAP), suit, f'knee_{side}')
        leg.free()
        put(f'knee_pad_{side}', field(U, 'knee_pad_' + side, [ell(Vector(kn) + Vector((1.0, 0, 0.15)),
                                                                   (0.38, 0.75, 1.0))]), [M['suit_violet']], f'hip_{side}')
        put(f'knee_fill_{side}', field(U, 'knee_fill_' + side, [ell(kn, (1.0, 1.0, 1.0))]), [M['suit_violet']], f'knee_{side}')

        put(f'hand_{side}', field(U, 'hand_' + side, hand_elems(side, fist)), [M['glove_violet']], f'wrist_{side}')

        boot = field(U, 'boot_' + side, boot_elems(side))
        for v in boot.verts:
            v.co.z = max(v.co.z, 0.0)                   # a flat sole on the ground
        paint(boot, lambda c, n: PEARL)
        put(f'boot_{side}', boot, [M['suit_violet'], M['pearl']], f'ankle_{side}')
        sole = field(U, 'sole_' + side, sole_elems(side))
        for v in sole.verts:
            v.co.z = max(v.co.z, 0.0)
        put(f'sole_{side}', sole, [M['suit_violet']], f'ankle_{side}')

    neck = field(U, 'neck', [cap((0.25, 0, 27.4), (0.4, 0, 30.9), 1.1),           # the views: 2.2 su across; its top
                                                                                    # up to 32, inside the helmet
                             ell((0.15, 0, 28.3), (1.05, 1.2, 0.75))])                 # flaring to its base
    put('neck', neck, [M['skin']], 'neck')
    return out
