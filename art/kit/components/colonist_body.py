"""The Colonist's body (component): the muscular bodysuit with its pearl panels, the player-colour shoulder pads and
chest and back panels, the neck, the gloved hands and the boots. The Legionnaire's and the Slinger's (they share the
armour). The helmet, the tail and the weapons are components of their own.

Look: the views the user approved on 2026-12-18 (step 2 of the asset workflow; assets.md > The Colonist's views
approved): a near-black violet bodysuit over a muscular build (broad chest, narrow waist, a defined abdomen) with
bright pearl panels lying on it (laid out below, `# -- the panels`, as measured on the views): the chest plate over
the pectorals and a yoke over the shoulder blades; a strip down each flank beside the dark abdomen, and one down each
side of the dark back; a band round the hips, a V over the lower belly and wide across the small of the back; on each
thigh a panel in front tapering to a point above the knee and a blade behind; on each shin a panel in front and one
behind; plates round all but the inside of each upper arm and forearm, a cap behind each elbow; pearl boots on dark
soles. Player colour: the shoulder pads (oval shells, set back over the top of the shoulders), a panel at the top of
the sternum and another between the shoulder blades. The neck: the grey-blue scaled skin of the tail.

How: the suit's forms are metaballs (ellipsoids for the muscles, capsules for the limbs), one field per region (the
torso, each arm, each leg, each hand, each boot) so the regions don't web together; each field becomes a smooth mesh,
cut into the segments that hang on the joints (the torso at the waist, the arms at the elbows, the legs at the knees),
the cuts overlapping so no gap opens when a joint bends. The pearl panels are the suit's own faces, coloured by where
they lie (`paint_*`); the player-colour pads and panels are meshes of their own, laid on the surface.

Places in base su at the biped's rest pose (art/kit/biped.py): front +X, the figure's left +Y.
"""
import math

from mathutils import Vector

from kit import biped
from kit.components.forms import around, cap, cut, ell, field, lerp, mesh, paint, panel, ramp, surface

SUIT, PEARL, SKIN = 0, 1, 2       # the suit meshes' material slots

WAIST_CUT = (19.7, 20.7)          # the torso's cut (z): the pelvis keeps what is below the top, the chest above the bottom
LIMB_OVERLAP = 0.5                # su each side of the elbow and the knee (filler balls close the bend)
SHINGLE = 0.15                    # su the lower torso steps in under the upper over the waist's overlap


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
            ell((0.2, s * 2.2, 19.0), (1.2, 1.0, 1.3)),                         # the hip, so the waist runs into the thigh
        ]
    e.append(ell((-0.9, 0, 28.4), (1.0, 1.1, 0.7)))                              # the nape, between the trapezii
    return e


def arm_elems(side):
    s = 1 if side == 'l' else -1
    r = biped.rest(side)
    sh, el, wr = Vector(r['shoulder']), Vector(r['elbow']), Vector(r['wrist'])
    return [
        ell(sh + Vector((0.1, s * 0.1, -0.5)), (1.0, 0.85, 1.25)),               # deltoid, under the pad
        cap(sh + Vector((0, 0, -0.6)), el, 0.88),                                # upper arm
        ell(lerp(sh, el, 0.55) + Vector((0.45, 0, 0)), (0.66, 0.66, 1.5)),      # biceps
        ell(lerp(sh, el, 0.45) + Vector((-0.45, 0, 0)), (0.66, 0.7, 1.6)),      # triceps
        cap(el, wr, 0.57),                                                       # forearm
        ell(lerp(el, wr, 0.28), (0.85, 0.95, 1.6)),                              # forearm muscle
    ]


def leg_elems(side):
    """A heavy leg (the views: the thigh 3.4 su across at the top, the calf 2.6)."""
    s = 1 if side == 'l' else -1
    r = biped.rest(side)
    hp, kn, an = Vector(r['hip']), Vector(r['knee']), Vector(r['ankle'])
    return [
        ell(hp + Vector((0.15, s * 0.1, -1.0)), (1.4, 1.45, 1.7)),              # top of the thigh, under the hip
        cap(hp + Vector((0, 0, -1.0)), kn, 1.05),                                # thigh
        ell(lerp(hp, kn, 0.42) + Vector((0.4, s * 0.15, 0)), (1.3, 1.25, 2.9)),  # quadriceps
        ell(lerp(hp, kn, 0.45) + Vector((-0.7, 0, 0)), (1.2, 1.1, 2.8)),        # hamstrings
        ell(kn, (0.85, 0.85, 0.9)),                                              # knee
        cap(kn, an + Vector((0, 0, 0.4)), 0.72),                                 # shin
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
    return [                                            # the views: 3.9 su from the wrist to the fingertips
        ell(wr + Vector((0.05, 0, -1.0)), (0.7, 0.45, 0.95), (0, 0, -s * 30)),         # palm, turned to the thigh
        ell(wr + Vector((0.32, -s * 0.06, -2.75)), (0.3, 0.26, 1.05), (s * 8, 0, 0)),  # the first two fingers
        ell(wr + Vector((-0.22, -s * 0.06, -2.6)), (0.28, 0.25, 0.95), (s * 8, 0, 0)), # the other two
        ell(wr + Vector((0.7, -s * 0.15, -1.35)), (0.24, 0.25, 0.7), (0, -18, 0)),     # thumb, along the front
    ]


def boot_elems(side):
    """A sneaker-like boot, 5 su long (the views): the heel, the instep, a long low toe, a short cuff standing
    clear of the shin round the ankle (short, so it stays inside the calf when the run bends the foot)."""
    a = Vector(biped.rest(side)['ankle'])
    return [
        ell(a + Vector((-0.55, 0, -0.75)), (0.85, 0.88, 0.8)),       # heel
        ell(a + Vector((0.6, 0, -0.8)), (1.3, 0.92, 0.75)),          # instep
        ell(a + Vector((2.45, 0, -1.08)), (1.15, 0.9, 0.5)),         # toe
        cap(a + Vector((-0.1, 0, -0.6)), a + Vector((0.1, 0, -0.1)), 0.85),  # cuff, low behind (the side view)
    ]


def sole_elems(side):
    """The dark sole under the boot, a little proud of it all round."""
    a = Vector(biped.rest(side)['ankle'])
    return [ell(Vector((a.x - 0.5, a.y, 0.12)), (0.95, 0.95, 0.28)),
            ell(Vector((a.x + 1.0, a.y, 0.12)), (1.5, 0.92, 0.28)),
            ell(Vector((a.x + 2.5, a.y, 0.12)), (1.2, 0.95, 0.28))]


# -- the panels -----------------------------------------------------------------------------------------------------

# Measured on the approved views (2026-12-18, after the first critical review: `paintmap.py`, each view's colours row
# by row beside the model's, read by ray casts). The torso: seen from the front and from behind, bands across (y) at
# each height (z); round the sides by u, the way round the trunk (0 the front's middle, 1 the side, 2 the back's
# middle). Front: a pearl chest plate down to 25.2; under it the dark abdomen, 2.5-2.9 su wide at the top, narrowing
# down to a round point at 20.7 in a pearl V band over the lower belly; a thin pearl strip beside the abdomen down
# each flank to the band, the waist's edge dark beyond it. Back: a pearl yoke across the shoulders down to 26; below
# it the back dark to the band, but for a narrow pearl strip each side curving in toward the spine and out again; the
# band wide across the small of the back. Below the band the suit is dark (the seat, the crotch) but for the thighs'
# panels.
TRUNK_X = 0.3
FRONT_BELT_HI = [(0.0, 20.7), (0.6, 21.0), (1.4, 21.6), (2.1, 22.1)]        # the V band in front, its top by |y|
FRONT_BELT_LO = [(0.0, 18.8), (0.3, 19.0), (0.5, 19.5), (0.7, 20.0), (1.0, 20.5), (1.5, 21.0), (2.1, 21.5)]
BELT_HI = [(0.8, 22.1), (1.0, 22.2), (1.3, 21.8), (1.5, 21.6), (1.75, 21.0), (2.0, 20.8)]   # round the sides and
BELT_LO = [(0.8, 21.5), (1.0, 21.3), (1.3, 21.0), (1.5, 20.2), (1.75, 19.6), (2.0, 19.8)]   # the back, by u
CHEST_LO = 25.2                                                              # the chest plate's foot, in front
PLATE_LO = [(0.8, 25.2), (1.0, 25.2), (1.3, 25.9)]                           # and round the sides, under the arms
ABDOMEN = [(20.6, 0.2), (21.0, 0.5), (21.5, 0.65), (22.0, 0.75), (22.5, 0.85), (23.0, 0.9), (23.5, 1.05),
           (24.0, 1.15), (24.5, 1.35), (25.0, 1.45), (25.5, 1.25), (26.0, 1.25), (26.3, 0.9)]   # half its width, by z
FLANK = [(21.5, 0.3), (22.5, 0.55), (23.0, 0.35), (24.0, 0.45), (24.5, 0.35), (25.2, 0.35)]    # the strip beside it
YOKE = [(0.0, 26.15), (1.3, 26.15), (2.5, 25.9), (3.0, 25.9)]                # the yoke's foot, by |y|
BACK_STRIP = [(22.0, 1.3), (23.0, 1.05), (24.0, 1.25), (25.0, 1.5), (25.9, 1.65)]   # the back strips' inner edge
BACK_STRIP_W = 0.4

# The thighs: a front panel from under the band (z 20) tapering to a point above the knee (the front and side views
# disagree on how far out it lies: it is set where both see it); a narrow blade behind, outside, from under the band
# to above the knee. The shins: a panel down the front, wrapping a little round the outside, and a narrow one behind,
# outside. Angles round each limb (forms.around): 0 its front, 90 its outside, 180 its back.
THIGH = (20.0, 13.2)
BLADE = (20.3, 13.6)


def thigh_panel(c):
    s = 1 if c.y > 0 else -1
    hp = biped.rest('l' if s > 0 else 'r')['hip']
    a = around(c, hp[0], hp[1], s)
    t = (THIGH[0] - c.z) / (THIGH[0] - THIGH[1])
    if 0 <= t < 1 and abs(a - 20) < 26 * (1 - t) ** 0.35:
        return PEARL
    t = (BLADE[0] - c.z) / (BLADE[0] - BLADE[1])
    if 0 <= t < 1 and abs(a - 135) < 15 * (1 - t) ** 0.5:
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
    if z <= lo:
        return thigh_panel(c)                           # the seat, the crotch; the thighs' panels start under it
    if u < 0.8:                                         # the front
        w = ramp(z, ABDOMEN)
        if y < w:
            return SUIT
        return PEARL if z > CHEST_LO or y < w + ramp(z, FLANK) else SUIT
    if u > 1.3:                                         # the back
        if z > ramp(y, YOKE):
            return PEARL
        w = ramp(z, BACK_STRIP)
        return PEARL if w < y < w + BACK_STRIP_W else SUIT
    return PEARL if z > ramp(u, PLATE_LO) else SUIT     # the sides: dark under the arms


def _turn(a, b):
    """The angle from b to a, -180 to 180."""
    return (a - b + 180) % 360 - 180


def paint_arm(side):
    """The upper arm's plate and the forearm's bracer wrap all but the inner side; a dark band under the pad; an oval
    cap behind the elbow, outside. (The views disagree on how far the plates wrap; their extent is set from the
    share of pearl measured on the front and back views.)"""
    s = 1 if side == 'l' else -1
    r = biped.rest(side)
    el, wr = r['elbow'], r['wrist']

    def rule(c, n):
        a = around(c, el[0], el[1], s)
        if el[2] + 1.4 < c.z < 25.7 and abs(_turn(a, 85)) < 110:
            return PEARL                                # the upper arm's plate, -25 to 195 degrees
        dz, da = (c.z - el[2] - 0.3) / 0.7, _turn(a, 150) / 35
        if dz * dz + da * da < 1:
            return PEARL                                # the elbow's cap
        if wr[2] + 0.9 < c.z < el[2] - 0.3 and abs(_turn(a, 77.5)) < 112.5:
            return PEARL                                # the bracer, -35 to 190 degrees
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

    suit = [M['suit'], M['pearl']]

    torso = field(U, 'torso', torso_elems())
    paint(torso, paint_torso)
    lower = cut(torso, lambda c: c.z < WAIST_CUT[1])
    lower.normal_update()
    for v in lower.verts:                               # shingled: the lower copy steps in under the upper one, so
        t = min(max((v.co.z - WAIST_CUT[0]) / 0.4, 0.0), 1.0)   # the chest's turning shows no rim of it
        v.co -= v.normal * SHINGLE * t
    put('torso_lower', lower, suit, 'pelvis')
    put('torso_upper', cut(torso, lambda c: c.z > WAIST_CUT[0]), suit, 'chest')

    hit = surface(torso)
    p, nrm = hit((9.0, 0.0, 26.95), (-1, 0, 0))
    nrm = (nrm + Vector((1, 0, 0))).normalized()        # nearer upright than the domed chest under it
    put('chest_panel', panel('chest_panel', p + nrm * 0.12, nrm, 2.4, 1.7, 1.95, 0.45, 0.15), [M['team']], 'chest')
    p, nrm = hit((-9.0, 0.0, 27.3), (1, 0, 0))          # the views: the back panel from 26.1 to 28.5
    put('back_panel', panel('back_panel', p + nrm * 0.12, nrm, 2.4, 2.0, 2.3, 0.45, 0.2), [M['team']], 'chest')
    torso.free()

    for side, s in biped.SIDES:
        r = biped.rest(side)
        el, kn = r['elbow'], r['knee']
        arm = field(U, 'arm_' + side, arm_elems(side))
        paint(arm, paint_arm(side))
        put(f'upper_arm_{side}', cut(arm, lambda c, z=el[2]: c.z > z - LIMB_OVERLAP), suit, f'shoulder_{side}')
        put(f'forearm_{side}', cut(arm, lambda c, z=el[2]: c.z < z + LIMB_OVERLAP), suit, f'elbow_{side}')
        arm.free()
        put(f'elbow_{side}', field(U, 'elbow_' + side, [ell(el, (0.85, 0.85, 0.85))]), [M['suit']], f'elbow_{side}')

        sh = Vector(r['shoulder'])
        put(f'pad_{side}', field(U, 'pad_' + side, [ell(sh + Vector((-0.55, s * 0.15, -0.45)), (1.5, 1.3, 1.6), (s * 15, 0, 0))]),
            [M['team']], f'shoulder_{side}')

        leg = field(U, 'leg_' + side, leg_elems(side))
        paint(leg, paint_leg(side))
        put(f'thigh_{side}', cut(leg, lambda c, z=kn[2]: c.z > z - LIMB_OVERLAP), suit, f'hip_{side}')
        put(f'shin_{side}', cut(leg, lambda c, z=kn[2]: c.z < z + LIMB_OVERLAP), suit, f'knee_{side}')
        leg.free()
        put(f'knee_pad_{side}', field(U, 'knee_pad_' + side, [ell(Vector(kn) + Vector((1.0, 0, 0.15)),
                                                                   (0.38, 0.75, 1.0))]), [M['suit']], f'knee_{side}')
        put(f'knee_fill_{side}', field(U, 'knee_fill_' + side, [ell(kn, (1.1, 1.1, 1.1))]), [M['suit']], f'knee_{side}')

        put(f'hand_{side}', field(U, 'hand_' + side, hand_elems(side, fist)), [M['glove']], f'wrist_{side}')

        boot = field(U, 'boot_' + side, boot_elems(side))
        for v in boot.verts:
            v.co.z = max(v.co.z, 0.0)                   # a flat sole on the ground
        paint(boot, lambda c, n: PEARL)
        put(f'boot_{side}', boot, [M['suit'], M['pearl']], f'ankle_{side}')
        sole = field(U, 'sole_' + side, sole_elems(side))
        for v in sole.verts:
            v.co.z = max(v.co.z, 0.0)
        put(f'sole_{side}', sole, [M['suit']], f'ankle_{side}')

    neck = field(U, 'neck', [cap((0.25, 0, 27.4), (0.42, 0, 30.4), 0.88),         # the views: 1.7 su across
                             ell((0.15, 0, 28.3), (1.05, 1.2, 0.75))])                 # flaring to its base
    put('neck', neck, [M['skin']], 'neck')
    return out
