"""The Syndicate Agent's body (component): from the crotch up, without the head. The wearer's hips, trunk and arms in
the true-black jumpsuit (the player colour on its shoulders, upper sleeves, upper chest above the vest's V and upper
back), the big gloves; the black vest over the front, the webbing harness (two straps over the shoulders from the
pack, a cross strap with a buckle) and the belt with its pouches; the exoskeleton's upper frame (the collar ring,
the shoulder yoke across the top of the shoulders, the hubs at its ends, the struts down the outside of each arm
with the elbow actuator and the wrist cuff, the segmented spine column) and the rigid hip belt joining the legs'
frames; the compact power pack on the back (an amber cell in a window in each side, an amber slot in its back, the
hose from its top to the back of the head, a cable to the right elbow); the holster with the pistol on the right
thigh frame; the point `muzzle`. The legs (`syndicate_legs`), the head (`agent_head`) and the pick
(`agent_pickaxe`) are components of their own.

Look: the views the user approved on 2026-12-18 (scratch views/agent/body_final), with the user's notes: the front,
side and back views govern; the holster on the right thigh only (the left view's second holster is wrong); no amber
on the shoulder uprights (the front view's are wrong: amber only in the pack's side windows and its back slot); the
hose from the pack's top to the back of the head (the left view's chest hose is wrong); the top view tips the figure
and is not a plan view. The style guide > Syndicate; the brief (briefs/agent.md); the kit (kit/syndicate.py: trunk,
vest, harness, arms, power_pack, holster, the Agent's k 0.95), which the measures start from.

Measures (su): the views fit the faction's skeleton with the figure 40.6 su from the pads to the hood (the kit's
Agent; at 43 every joint of the views stands 6% high: the hip frame, the knee hubs, the shoulder and elbow hubs).
Front: 12.1 across the uprights; the blue shoulder pads and sleeves to |y| 5.0-5.3; the arms hang near-straight
(0.5 degrees out, 3 forward: the side views' hubs), the forearm's middle at |y| 4.3; the struts at |y| 5.4; the
sleeves 2.3 across under the pads, 2.1 at the elbow (the views; the rest field 2.38-2.25 at z 33.5-32.5, 2.05-2.13
at 30.5-29.7); the waist 6.0 across above the belt; the vest's V from 32.5 in the middle to 33.7 at the straps
(|y| 1.6); the straps over the shoulders at |y| 2.5 (outside the collar, as the top view draws them; under the
yoke); the sleeves blue down to 29.7, the back blue down to 29.7; the cross strap at 31.4; the belt 25.3-26.5, its
pouches 25.35-27.0 (the front view's 24.4-26.5, the side views' 26-28: a fair middle); the hip belt's back bar
23.1-24.2 (the back view), |y| to 4.1; its front bar 24.6-25.3, |y| to 4.35 (the front view's 23.3-24.4: raised for
the run, below); the pack 27.6-33.6, 4.2 across, its back at x -4.9, its cells 30.2-33.0 at |y| 2.6; the holster
19.6-23.4. Side: the chest's front (vest and straps) at x 3.0, its back -2.2.

How: the jumpsuit's trunk and arms (the shoulder pads part of the sleeves' field, flat on top along the shoulder's
slope) and the gloves are metaball fields (forms.py), painted by where their faces lie (the player colour, the
suit, the vest and belt webbing; the faces first sliced along the colour lines so they come out clean), the vest,
the belt and the sleeves' hems stood proud of the suit (offset_region); the tailoring pressed in: the pads' seams
as grooves 0.5 su wide with a line of the suit's black 0.3 wide down their middle (the piping; the zip's 0.4 and
0.24), sliced along the seam first (`slice_level`, the seam's distance measured on the surface) so it is a clean
line, and two soft folds round each sleeve between the hem and the pad (0.55 wide, 0.13 deep, wavy); the trunk a single padded chest (no pectoral lobes); the faces with more than four
corners triangulated and the slivers the slices leave dissolved (`tidy`). The trunk trimmed flat at the crotch, cut
at the waist (the pelvis keeps the hips and the belt, the spine the waist, the chest the rest), the arms at the
elbow. The right glove closed round the pick's haft (`fist`): a rounded block along the haft, the knuckles' ridge on
the back of the hand, the thumb across the front, as the painting draws it. The gear is hard-surface: the
exoskeleton's steel (`frame`, `steel`, `edge`) from the legs' finished shapes (syndicate_legs `fbox`, `fbar`,
`fdisc`, `frod`, `leaf_bar`: flat faces, sharp edges, the chamfers and rims in the faction's `bright`, the worn edges
the views paint); the rest from the kit's helpers, laid on the fields by ray casts, shaded smooth with an edge sharp
where it bends over 60 degrees or where a face meets one a third its size over 12 (a box's chamfer: `crease`).
Places at the Syndicate skeleton's rest (kit/syndicate.py, scale 1.0): front +X, the figure's left +Y. The arms are
built from the skeleton's own shoulder, elbow and wrist: the unit builds syndicate.skeleton(body, AGENT_K), on which
`fit_arms` checks them; live.show builds the faction's at 1.0 (the shoulders 0.2 wider), which it moves to the
Agent's k before anything hangs on them. They pose by the kit's IK: the brief's idle (PICK_HOLD, `fist=('r',)`) and
the run were checked with the approved legs, head and pick.

Finish (HELPER_RULES.md > Syndicate finish; the stage light, reduced to native): the steel keeps its median, its
chamfers in `bright` give the views' bright tail (the body's steel up close, three game facings: median 62,
p95 103, p99 139; plain, 64, 89 and 117). The pack's cells: each amber cylinder with a hot core (#ffc85e, `agent_body_cell_core`) along its outer
back, standing 0.04 proud, and an `amber_dim` band at each end; the back slot a core plate in its middle. The team
colour is the kit's shared `team` (the player's tint, judged as the game draws it): the model shapes it, the piping
and the folds break the sleeves and the pads into cloth.

Posed parts: the cable into the right elbow and the yoke's legs down to the shoulder hubs join parts on different
joints, so they are built where the pose puts them (`posed`: after the views' stance here, after the idle in the
unit) and hang on the chest. The cable leaves the pack's lower right corner, passes behind the upper arm and enters
the elbow's actuator from behind (clear of the forearm in the idle and the run).

The run (the legs' SEAM_RUN): each thigh swings about its hip from 2 degrees back to 48.5 forward (frames 0 and 4).
The legs' thighs end in balls about the hip joints (syndicate_legs HIP_BALL, `hip_ball(k)`: (0.15, +-1.9, 25),
r 1.63 at the Agent's k), which turn in place: the hips enclose them at every angle. What a hip belt in front must
clear is the thigh's front below the joint: over frames 0-7, in the pelvis's frame, it reaches x 4.29 at z 23.3,
3.70 at 23.9, 3.12 at 24.5, 2.88 at 24.7, 2.41 at 25.1 and 2.17 at 25.3. So no rigid bar can stand at the front
view's height (23.3-24.4) without standing 2.3 su off the belly: the front bar sits at 24.6-25.3 with its back face
at x 3.0 (0.12 su clear of the thighs at their tightest), just under the pouches (the belt raised 0.5 to them), and
a thin shelf of the frame's steel (z 25.22-25.32, from x 2.32 to the bar: the thighs' front reaches x 2.27 at
z 25.22) closes the gap behind it under the belt, so it does not stand off the belly like a rail. The side rails pass over the struts to the actuators' fronts and
behind them to their backs. The thigh's front leaves the hips' front below the belt as it swings: a swinging leg.

Departures: the front bar's height (above); the yoke runs across the top of the shoulders from the collar ring to
the hubs as a flat bar (the views), not low behind the neck as a tube (the kit); the hose from the pack's top
middle (the back view), not its right corner; a magazine pouch beside the holster and a strap round the thigh (the
front and back views); of the jumpsuit's tailoring only what the views paint large: the shoulder pads' seams, the
sleeves' hems and folds and the zip down the chest (no quilting: the views' stitching, wrinkles and rivets are below
0.5 su). The back bar, the rear rails and the side plates end at |y| 4.1, inside the pistol's grip and cap (their
nearest, y -4.15, in run frame 5).

Seams: the legs (syndicate_legs): the jumpsuit's hips cover the thighs from the crotch (SEAM 22.5) up round their
balls (hip_ball) inside the belt; the hip belt's side plates meet the hip actuators (HIP_ACT: 0.15, |y| 3.95, 25);
the holster hangs from the legs' `_holster_mount` (HOLSTER_MOUNT, the same numbers), on hip_r. The head (agent_head):
the neck reaches 37.4, under the `head` joint (37.6); the collar ring round it, 1.25-1.9 su out, its middle at 36.5,
0.6 tall, its front tilted 7 degrees down along the head's underside (its top 36.57 at the front, under the
respirator, 37.03 at the back, under the hood); the hose ends at HOSE_PLUG, leaving it along HOSE_OUT (back and
down: it rises from the pack into the hood's back from below, as the views draw it), for the head's socket to
agree. The pick (agent_pickaxe, on wrist_r): the brief's idle holds it by PICK_HOLD, its haft from the fist (FIST)
toward PICK_HUB, resting on the right shoulder (`pick_frame`); the fist is shaped round the haft's line there
(FIST_HAFT).
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from kit import geo
from kit import syndicate as S
from kit.components.forms import (cap, cut, ell, field, lerp, merge, mesh, offset_region, paint, slice_line,
                                  slice_plane, surface, trim)
from kit.components.syndicate_legs import _finished, fbar, fbox, fdisc, frod, hip_ball, leaf_bar

K = S.AGENT_K                     # the Agent's build across (0.95)
SUIT, TEAM, WEB = 0, 1, 2         # the suit meshes' material slots

# the trunk's cuts (z): the pelvis keeps what is below the first's top, the spine the waist, the chest above
WAIST_CUT = (26.6, 27.0)
CHEST_CUT = (30.0, 30.4)
BLUE_BACK = 29.7                  # the jumpsuit's player colour above this round the back and the sides
VEST_V = (32.5, 33.7, 1.6)        # the vest's top: in the middle, at |y| >= the third (the straps)
VEST_LO = 26.5
VEST_SIDE = 88.0                  # degrees round from the front the vest wraps (to the side's middle)
BELT = (25.3, 26.5)
VEST_T, BELT_T = 0.22, 0.32       # how far each stands proud of the suit
SLEEVE = 0.5                      # the blue sleeve ends this far above the elbow
HEM = 0.35                        # its hem, standing a little proud
SEAM_W, PIPING = 0.5, 0.3         # the pressed seams' width and their black piping's (su: both read at 4K)
FOLDS = ((1.25, 0.0), (2.3, 1.7))  # the sleeve's two folds: height above the hem, the wave's phase
FOLD_W, FOLD_D = 0.55, 0.13
ARM_OUT, ARM_FWD = 0.5, 3.0       # the views' stance: each arm turned out and forward (degrees)
STRAP_Y = 1.6                     # the harness straps' |y| down the front
CROSS_Z = 31.4
HOSE_PLUG = (-1.95, -0.3, 37.55)  # the hose's end at the back of the hood (the head's socket to agree)
HOSE_OUT = (-0.5, 0.0, -0.866)    # the hose's direction leaving the plug: back and down, 30 degrees off the vertical
SEAM = 22.5                       # the crotch: the legs' thighs leave the hips here (syndicate_legs.SEAM)
HIP_FRAME = (23.1, 24.2)          # the rigid hip belt's back bar and rear rails (z), to the legs' hip actuators
HIP_FRONT = (24.6, 25.3, 3.0)     # its front bar (z, and x of its back face): above and in front of the thighs'
                                  # front over the run (2.88 at z 24.7, 2.41 at 25.1: see the docstring), under
                                  # the pouches
SHELF = (25.27, 0.1, 2.32)        # the shelf from the front bar back toward the belly: its middle (z), thickness,
                                  # back x (the thighs' front over the run, exact: x 2.27 at z 25.22, 2.17 at 25.32,
                                  # frames 0 and 4: 0.05 su clear; the belt above overhangs the rest of the way)
POUCH = (25.35, 27.0)             # the belt's pouches (z), over the front bar
HIP_ACT_Y = 3.95                  # the hip actuators' |y| (syndicate_legs.HIP_ACT), at the hip joints' height
HIP_REAR_Y = HIP_ACT_Y - 0.1      # the back bar's, the rear rails' and the side plates' |y|: they end at 4.1,
                                  # inside the pistol's grip and cap (y -4.15 at its nearest, frame 5)
MUZZLE = S.AGENT_MUZZLE           # a stand-in at chest height (the pick hangs from the right hand since 2026-12-22): the fire animation decides which hand fires and moves it there
HARD_SOFT = ('torso_lower', 'torso_waist', 'torso_upper', 'neck', 'upper_arm_l', 'upper_arm_r', 'forearm_l',
             'forearm_r', 'elbow_l', 'elbow_r', 'glove_l', 'glove_r')     # the fields: smooth all over (`crease`)

# The exoskeleton's yoke, at the Agent's k: the hub at each shoulder's outside, the corner where the bar across the
# top turns down to it
SH = {side: Vector(S.rest(side, K)['shoulder']) for side, s in S.SIDES}
YOKE_HUB = {side: Vector((-0.45, s * (abs(SH[side].y) + 1.55), SH[side].z + 0.6)) for side, s in S.SIDES}
YOKE_CORNER = {side: Vector((-0.75, s * (abs(YOKE_HUB[side].y) - 0.05), 36.35)) for side, s in S.SIDES}
YOKE_W, YOKE_T = 0.7, 0.35        # the yoke's flat bar: wide in its bend's plane (as the front view draws it), thin
                                  # front to back
PACK = (-2.4 * K - 1.3, 2.4, 4.2, 27.6, 33.6)    # the power pack: its middle x, width, depth across, bottom, top

# The brief's idle (S6-C-AG32), for the unit: the right fist in front of the upper chest holds the pick
# (agent_pickaxe, hung on wrist_r), its haft resting on the right shoulder, the head behind it beside the hood. The
# wrist's target and the elbow's pole (su, the idle's frame; kit pose_arms), clear of this chest (the kit's
# AGENT_HOLD sinks the fist and forearm 0.6 su into it); the fist's middle from the wrist at rest, where the haft
# passes through it (agent_pickaxe.GRIP); the haft's line from there through PICK_HUB, 7.44 from the fist
# (agent_pickaxe: HUB - GRIP); the haft's direction through the fist in the right wrist's rest frame in that idle
# (toward the pick's head: forward along the hanging hand, the index finger's end; measured on the idle).
PICK_HOLD = {'r': ((4.0, -2.5, 34.6), (-2.5, -10.0, 26.0))}
FIST = (0.15, 0.0, -1.1)
PICK_HUB = (-2.81, -2.91, 38.34)
FIST_HAFT = (0.994, -0.008, -0.105)


# -- the forms ------------------------------------------------------------------------------------------------------

def torso_elems():
    """The trunk from the crotch to the base of the neck: the seat and hips over the legs' thighs' balls (cut flat
    at the crotch, SEAM), a waist 5.8 across, a lean, deep chest (the views: about 7 su across, 4.6 deep) padded
    flat across the front (one form, no pectoral lobes), the trapezius sloping from the neck to the shoulders."""
    e = [
        ell((0.12, 0, 24.0), (1.8, 2.6, 1.5)),          # the seat
        ell((0.3, 0, 32.3), (2.4, 3.45, 2.9)),          # ribcage
        ell((0.1, 0, 34.6), (2.1, 3.3, 1.4)),           # the shoulder girdle
        ell((0.35, 0, 28.3), (2.05, 2.95, 2.3)),        # waist
        ell((0.3, 0, 25.6), (1.9, 2.7, 1.35)),          # the waist inside the belt
        ell((0.0, 0, 36.1), (1.25, 1.45, 0.75)),        # the base of the neck
        ell((1.45, 0, 33.1), (0.98, 2.9, 1.35)),        # the padded chest: highest in the middle, no cleavage
    ]
    for s in (1, -1):
        e += [
            ell((-1.15, s * 1.6, 32.8), (1.05, 1.45, 1.9)),              # the shoulder blade
            ell((-0.2, s * 2.2, 35.3), (1.3, 1.6, 0.85), (-s * 18, 0, 0)),     # trapezius
            cap((0.44, s * 2.14, 22.1), (0.25, s * 1.97, 23.6), 1.56),    # the hip, over the thigh
            ell((0.0, s * 1.95, 25.0), (1.75, 1.95, 1.2)),                # round the thigh's ball (hip_ball)
        ]
    return e


def arm_elems(sh, el, wr, s):
    """The sleeve (the views: 2.3 su across under the deltoid, 2.1 at the elbow: a straight sleeve tapering a
    little, no bulge) and the forearm (1.9)."""
    return [
        cap(sh + Vector((0, 0, -0.9)), el + Vector((0, 0, 0.5)), 1.02),  # upper arm
        ell(lerp(sh, el, 0.38), (0.85, 0.85, 1.9)),                      # fuller under the pad
        cap(el, wr + Vector((0, 0, 0.3)), 0.82),                         # forearm
        ell(lerp(el, wr, 0.3), (1.0, 1.0, 1.75)),                        # its bulk
    ]


PAD = ((-0.05, 0.0, 0.35), (1.5, 1.45, 1.0), 18.0)       # the shoulder pad: its middle from the shoulder (y out),
                                                          # radii, its slope (degrees, down toward the outside)


def pad_elems(sh, s):
    """The jumpsuit's padded shoulder, part of the sleeve's field so they blend: a pad flat on top, sloping with the
    trapezius, over a fuller cap (the views: 3 su across and as tall, its top at 36.5, its outside 5.3 from the
    middle at the Agent's k)."""
    (x, y, z), r, slope = PAD
    return [ell(sh + Vector((x, s * y, z)), r, (-s * slope, 0, 0)),
            ell(sh + Vector((-0.05, s * 0.2, -0.45)), (1.25, 1.2, 1.2))]


def pad_seam(bm, sh, s, level=1.12):
    """The pad's seam round its foot (the front view's line from the armpit round the outside): where the sleeve
    leaves the pad's form (its ellipsoid scaled `level` times). Returns a signed distance (su; negative toward the
    pad) from that line on the mesh `bm`: the nearest of the points where the mesh's edges cross it (about 0.1 su
    apart), so it is true along the surface on the pad's top as well as on the sleeve."""
    from mathutils.kdtree import KDTree
    (x, y, z), (rx, ry, rz), slope = PAD
    c = sh + Vector((x, s * y, z))
    R = Matrix.Rotation(math.radians(-s * slope), 3, 'X').inverted()

    def g(co):
        q = R @ (co - c)
        return Vector((q.x / rx, q.y / ry, q.z / rz)).length - level
    pts = []
    for e in bm.edges:
        a, b = e.verts
        ga, gb = g(a.co), g(b.co)
        if ga * gb < 0:
            pts.append(a.co.lerp(b.co, ga / (ga - gb)))
    kd = KDTree(len(pts))
    for i, q in enumerate(pts):
        kd.insert(q, i)
    kd.balance()

    def dist(co):
        d = kd.find(co)[2]
        return d if g(co) > 0 else -d
    return dist


def glove_elems(wr, s):
    """The big glove, hanging open (the views: 1.5 su across seen from the front, 2.0 deep, 3 long), the palm to the
    thigh, the thumb forward."""
    return [
        cap(wr + Vector((0, 0, 0.3)), wr + Vector((0, 0, -0.4)), 0.95),         # the cuff
        ell(wr + Vector((0.1, 0, -1.15)), (1.02, 0.68, 1.05)),                   # palm
        ell(wr + Vector((0.35, -s * 0.05, -2.45)), (0.85, 0.6, 0.95), (0, -14, 0)),   # the fingers, curled a little
        ell(wr + Vector((1.0, -s * 0.25, -1.35)), (0.34, 0.36, 0.8), (0, -22, 0)),    # thumb
    ]


def _rbox(centre, R, size, bevel, segs=3):
    """A rounded box as a BMesh (base su): `size` along the columns of the rotation R, centred at `centre`."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=Vector(size), verts=bm.verts)
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, offset_type='OFFSET', segments=segs, profile=0.5,
                    affect='EDGES', clamp_overlap=True)
    bmesh.ops.transform(bm, matrix=Matrix.Translation(Vector(centre)) @ R.to_4x4(), verts=bm.verts)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def fist_glove(U, wr, s):
    """The glove closed round the pick's haft (the painting: a big dark glove gripping it): the cuff; a rounded block
    along the haft (FIST_HAFT, through FIST), the haft 0.15 su inside its palm side; the knuckles' ridge along the
    back of the hand's lower edge; the thumb across the front of the fingers at the index finger's end, toward the
    pick's head (as the kit's pick() fist). A BMesh in base su."""
    h = FIST_HAFT
    a = Vector((h[0], -s * h[1], h[2])).normalized()          # along the haft, toward the pick's head
    dn = Vector((0.0, 0.0, -1.0))
    dn = (dn - a * dn.dot(a)).normalized()                     # from the wrist down through the fist
    out = (a.cross(dn) * s).normalized()                     # the back of the hand: outward
    R = Matrix((a, out, dn)).transposed()                      # local x along the haft, y the back of the hand, z down
    c = wr + Vector(FIST)

    def at(x, y, z):
        return c + R @ Vector((x, y, z))
    th = Matrix.Rotation(math.radians(-30.0), 3, 'Y')          # the thumb laid across the fingers, toward the front
    parts = [
        field(U, 'agent_glove_cuff', [cap(wr + Vector((0, 0, 0.3)), wr + Vector((0, 0, -0.5)), 0.95)]),
        _rbox(at(0.0, 0.2, 0.1), R, (2.05, 1.75, 2.0), 0.55),                  # the fist round the haft
        _rbox(at(0.0, 0.92, 0.72), R, (2.1, 0.5, 0.8), 0.2, segs=2),           # the knuckles' ridge
        _rbox(at(0.55, -0.72, 0.1), R @ th, (1.15, 0.5, 0.62), 0.22, segs=2),  # the thumb, over the fingers
    ]
    return merge(*parts)


# -- the paint ------------------------------------------------------------------------------------------------------

def vest_top(y):
    lo, hi, ys = VEST_V
    return lo + (hi - lo) * min(abs(y), ys) / ys


def round_angle(c):
    """Degrees round the trunk from its front (0) to its back (180)."""
    return abs(math.degrees(math.atan2(c.y, c.x - 0.1)))


def in_vest(c):
    return VEST_LO < c.z < vest_top(c.y) and round_angle(c) < VEST_SIDE


def in_belt(c):
    return BELT[0] < c.z < BELT[1]


def paint_torso(c, n):
    if in_belt(c) or in_vest(c):
        return WEB
    return TEAM if c.z > BLUE_BACK else SUIT


def slice_level(bm, fn, where=lambda c: True):
    """Cut the faces `where` accepts (by their centre) along the line fn(co) = 0 (a signed function of the place,
    su), so a colour boundary along a curved seam comes out as a clean line: each edge crossing it split where fn
    is zero, each face it crosses split between the two new points."""
    faces = [f for f in bm.faces if where(f.calc_center_median())]
    val = {}

    def F(v):
        if v not in val:
            val[v] = fn(v.co)
        return val[v]
    on = set()
    for e in list({e for f in faces for e in f.edges}):
        a, b = e.verts
        fa, fb = F(a), F(b)
        if abs(fa) < 1e-6:
            on.add(a)
        if abs(fb) < 1e-6:
            on.add(b)
        if fa * fb < 0 and abs(fa) > 1e-6 and abs(fb) > 1e-6:
            t = fa / (fa - fb)
            if 1e-3 < t < 1 - 1e-3:
                _, nv = bmesh.utils.edge_split(e, a, t)
                val[nv] = 0.0
                on.add(nv)
    for f in faces:
        if not f.is_valid:
            continue
        vs = [v for v in f.verts if v in on]
        if len(vs) == 2:
            a, b = vs
            if b in {e.other_vert(a) for e in a.link_edges if e in f.edges}:
                continue                          # the line runs along an edge: nothing to cut
            try:
                bmesh.utils.face_split(f, a, b)
            except ValueError:
                pass


def press(bm, pick, dist, width, depth, piping=0.0):
    """Presses a seam into the faces `pick(centre)` chooses: the vertices within width/2 of the line `dist(co)` = 0
    (su, signed) sink along their normals, `depth` at the line, a cosine profile (the mesh about 0.1 su fine). With
    `piping`, the player-colour faces within piping/2 of the line become the suit's black: the seam's piping, sliced
    first along its edges so it is a clean line."""
    band = []
    if piping:
        for off in (piping / 2, -piping / 2):
            slice_level(bm, lambda co, off=off: dist(co) - off, pick)
        band = [f for f in bm.faces if f.material_index == TEAM and pick(f.calc_center_median())
                and abs(dist(f.calc_center_median())) < piping / 2]
    bm.normal_update()
    moves = []
    for v in bm.verts:
        d = abs(dist(v.co))
        if d < width / 2 and any(pick(f.calc_center_median()) for f in v.link_faces):
            moves.append((v, v.normal * depth * 0.5 * (1.0 + math.cos(math.pi * d / (width / 2)))))
    for v, m in moves:
        v.co -= m
    for f in band:
        f.material_index = SUIT


def tidy(bm):
    """After the slices: faces with more than four corners triangulated, and the slivers (no area) dissolved into
    their neighbours."""
    bmesh.ops.dissolve_degenerate(bm, dist=1e-4, edges=bm.edges)
    bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4], quad_method='BEAUTY',
                          ngon_method='BEAUTY')
    for _ in range(4):
        bad = [f for f in bm.faces if f.calc_area() < 1e-6]
        if not bad:
            break
        edges = {max(f.edges, key=lambda e: e.calc_length()) for f in bad}
        bmesh.ops.dissolve_edges(bm, edges=list(edges), use_verts=False)
    bm.normal_update()


def crease(objs, bright, angle=60.0, flat=12.0, ratio=3.0):
    """The hard parts shaded smooth, an edge sharp where it bends over `angle` degrees, or over `flat` between a face
    and one a third its size or smaller (a box's chamfer: so the large flat faces don't bend into their chamfers,
    whatever its angle). The fields stay smooth all over; the finished steel (the legs' helpers, `bright` in a slot)
    keeps its own."""
    lim, lo = math.radians(angle), math.radians(flat)
    for o in objs:
        if o.type != 'MESH' or o.name.split('.')[0] in HARD_SOFT or bright in list(o.data.materials):
            continue
        bm = bmesh.new()
        bm.from_mesh(o.data)
        area = {f: f.calc_area() for f in bm.faces}
        for f in bm.faces:
            f.smooth = True
        for e in bm.edges:
            fs = e.link_faces
            if len(fs) != 2:
                e.smooth = False
                continue
            a = e.calc_face_angle(0.0)
            big, small = max(area[fs[0]], area[fs[1]]), max(min(area[fs[0]], area[fs[1]]), 1e-12)
            e.smooth = not (a > lim or (a > lo and big / small >= ratio))
        bm.to_mesh(o.data)
        bm.free()


# -- the build ------------------------------------------------------------------------------------------------------

def materials():
    """The body's own: the hot core of the pack's amber cells (the Syndicate finish: a core plate in #ffc85e)."""
    return {'agent_body_cell_core': geo.light_material('agent_body_cell_core', '#ffc85e')}


def _rest(sk, j):
    return sk.u.base(sk.rest[j])


def weld(o):
    """One closed skin from a shape built of separate strips (the legs' leaf_bar: a strip per side, for crisp
    edges): the coincident vertices merged, the edges between its faces of different slots or flat faces kept sharp,
    so it shades as before."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    for e in bm.edges:
        fs = e.link_faces
        if len(fs) == 2 and (fs[0].material_index != fs[1].material_index or not (fs[0].smooth and fs[1].smooth)):
            e.smooth = False
    bm.to_mesh(o.data)
    bm.free()
    return o


def ring(name, centre, r_in, r_out, h, mat, bright, segs=28, tilt=0.0, rim=0.06):
    """A flat ring round an axis `tilt` degrees off the vertical about y (+: its front down; su): the collar. Its
    four rims chamfered `rim` in `bright`, its faces flat."""
    bm = bmesh.new()
    c = Vector(centre)
    R = Matrix.Rotation(math.radians(tilt), 3, 'Y')
    rows = []
    for r, z in ((r_out, -h / 2), (r_out, h / 2), (r_in, h / 2), (r_in, -h / 2)):
        rows.append([bm.verts.new(S.p(c + R @ Vector((r * math.cos(2 * math.pi * i / segs),
                                                         r * math.sin(2 * math.pi * i / segs), z))))
                     for i in range(segs)])
    for a, b in zip(rows, rows[1:] + rows[:1]):
        for i in range(segs):
            j = (i + 1) % segs
            bm.faces.new((a[i], a[j], b[j], b[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    rims = [e for e in bm.edges if len(e.link_faces) == 2 and e.calc_face_angle(0.0) > math.radians(60)]
    res = bmesh.ops.bevel(bm, geom=rims, offset=S.s_(rim), offset_type='OFFSET', segments=1, profile=0.5,
                          affect='EDGES', clamp_overlap=True)
    ch = set(res['faces'])
    ax = R @ Vector((0.0, 0.0, 1.0))
    bm.normal_update()
    walls = [f for f in bm.faces if f not in ch and abs(f.normal.dot(ax)) < 0.5]     # round: smooth
    return _finished(name, bm, mat, bright, ch, walls)


def build(sk, M, fist=(), stance=True, report=False):
    """The body on the Syndicate skeleton `sk` (rest pose): every mesh hung on its joint; returns them. `fist`: the
    sides whose glove closes on a grip (the pick's hold: 'r'); `stance`: pose the views' stance afterwards (the
    legs' idle stance, the arms hanging a little out and forward) and build the posed parts (`posed`); without it
    the caller poses and calls `posed` itself (the unit: after the idle)."""
    U = sk.u
    B = M['bright']                       # the steel's worn chamfers
    out = []
    fit_arms(sk, K)

    def put(o, joint):
        sk.attach(o, joint)
        out.append(o)
        return o

    suit = [M['suit'], M['team'], M['web']]

    # -- the jumpsuit's trunk, the vest and the belt
    torso = field(U, 'agent_torso', torso_elems())
    trim(torso, (0, 0, SEAM), (0, 0, -1))
    # clean colour boundaries: cut the faces along the vest's V and sides, the belt's edges and the blue's foot
    for s in (1, -1):
        slice_line(torso, [(0.0, VEST_V[0]), (VEST_V[2], VEST_V[1]), (5.0, VEST_V[1])], s, lambda c: c.x > -0.5)
        a = math.radians(VEST_SIDE)
        slice_plane(torso, (0.1, 0, 0), (s * math.sin(a), -math.cos(a), 0.0),
                    lambda c, s=s: s * c.y > 0.5 and VEST_LO - 0.3 < c.z < VEST_V[1] + 0.3)
    for z in (BELT[0], BELT[1], BLUE_BACK):
        slice_plane(torso, (0, 0, z), (0, 0, 1))
    paint(torso, paint_torso)
    offset_region(torso, [f for f in torso.faces if in_belt(f.calc_center_median())], BELT_T)
    offset_region(torso, [f for f in torso.faces if f.material_index == WEB and in_vest(f.calc_center_median())
                          and f.calc_center_median().z > BELT[1] + 0.05], VEST_T)
    # the zip down the middle of the chest, from the collar through the blue and the vest to the belt (the front
    # view), its piping black through the blue
    press(torso, lambda c: c.x > 0.8 and BELT[1] + 0.1 < c.z < 36.0, lambda co: co.y, SEAM_W * 0.8, 0.09,
          PIPING * 0.8)
    tidy(torso)
    if report:
        _profile(torso)
    put(mesh(U, 'torso_lower', cut(torso, lambda c: c.z < WAIST_CUT[1]), suit), 'pelvis')
    put(mesh(U, 'torso_waist', cut(torso, lambda c: WAIST_CUT[0] < c.z < CHEST_CUT[1]), suit), 'spine')
    put(mesh(U, 'torso_upper', cut(torso, lambda c: c.z > CHEST_CUT[0]), suit), 'chest')
    hit = surface(torso)

    def front(y, z, lift=0.0):
        p, n = hit((9.0, y, z), (-1, 0, 0))
        return (p + n * lift) if p is not None else None

    def back(y, z, lift=0.0):
        p, n = hit((-9.0, y, z), (1, 0, 0))
        return (p + n * lift) if p is not None else None

    def top(x, y, lift=0.0):
        p, n = hit((x, y, 45.0), (0, 0, -1))
        return (p + n * lift) if p is not None else None

    put(S.rod('neck', (0.3, 0, 35.6), (0.36, 0, 37.4), 1.0, M['suit'], segs=16), 'neck')

    # -- the harness: two straps from the pack's top over the shoulders and down the front to the belt, a cross
    # strap with a buckle between them
    for side, s in S.SIDES:
        y = s * STRAP_Y
        pts = [Vector((-2.55, y * 1.05, 33.3))]
        pts += [back(y * 1.2, 35.0, 0.2)]
        pts += [top(x, y * 1.55, 0.2) for x in (-1.0, 0.0, 0.9)]     # over the top outside the collar (the top view)
        pts += [front(y, z, 0.18) for z in (34.6, 33.2, 31.4, 29.0, 27.2)]
        pts += [front(y, 26.0, 0.14)]
        put(S.band(f'strap_{side}', [q for q in pts if q is not None], 1.0, 0.3, M['web'], up=(0, 1, 0)), 'chest')
    cl, cr = front(-STRAP_Y, CROSS_Z, 0.36), front(STRAP_Y, CROSS_Z, 0.36)
    cm = front(0.0, CROSS_Z, 0.3)
    put(S.bar('cross_strap_r', cl, cm, 0.85, 0.28, M['web'], across=(0, 0, 1)), 'chest')
    put(S.bar('cross_strap_l', cm, cr, 0.85, 0.28, M['web'], across=(0, 0, 1)), 'chest')
    put(fbox('buckle', cm + Vector((0.12, 0, 0)), (0.3, 1.1, 1.0), M['frame'], B, 0.08, segs=1), 'chest')

    # -- the belt's pouches: two each side of the middle, the outer pair turned with the belt; a buckle
    for y, w in ((1.5, 1.35), (2.8, 1.05)):
        for s in (1, -1):
            zc, h = sum(POUCH) / 2, POUCH[1] - POUCH[0]
            p = front(s * y, zc, 0.0)
            if p is None:
                continue
            n = Vector((p.x - 0.15, p.y * 0.55, 0.0)).normalized() if y > 2 else Vector((1, 0, 0))
            c = p + n * (BELT_T + 0.45)
            rot = Matrix.Rotation(math.atan2(n.y, n.x), 3, 'Z')
            nm = f"{'l' if s > 0 else 'r'}_{'in' if y < 2 else 'out'}"
            put(geo.rbox(f'pouch_{nm}', S.p(c), (S.s_(0.95), S.s_(w), S.s_(h)), M['web'], bevel=S.s_(0.22),
                         rot=rot), 'pelvis')
            put(geo.rbox(f'pouch_flap_{nm}', S.p(c + n * 0.42 + Vector((0, 0, h / 2 - 0.4))),
                         (S.s_(0.2), S.s_(w * 0.95), S.s_(0.75)), M['web'], bevel=S.s_(0.08), rot=rot), 'pelvis')
    bp = front(0.0, sum(BELT) / 2, BELT_T + 0.1)
    put(fbox('belt_buckle', bp, (0.3, 1.2, 0.9), M['frame'], B, 0.08, segs=1), 'pelvis')

    # -- the rigid hip belt (the exoskeleton's), joining the legs' frames at their hip actuators and kept out of
    # the legs' swing (nothing of it below the hip joints in front of them): a bar across the back and rails along
    # the sides to plates on the actuators' backs; a bar across the front under the pouches, clear of the thighs at
    # their full swing, a shelf from it back to the belly, and rails from its ends rising to the actuators' fronts
    # over the thigh struts
    zb = sum(HIP_FRAME) / 2
    hb = HIP_FRAME[1] - HIP_FRAME[0]
    xb = back(0.0, zb).x - 0.32
    zf0, zf1, xf0 = HIP_FRONT
    zf, hf, xf = (zf0 + zf1) / 2, zf1 - zf0, xf0 + 0.275
    yb, yr = HIP_ACT_Y + 0.15, HIP_REAR_Y
    put(fbox('hip_belt_front', (xf, 0, zf), (0.55, 2 * yb + 0.5, hf), M['frame'], B, 0.15, segs=1), 'pelvis')
    zs, ts, xs = SHELF
    put(fbox('hip_belt_shelf', ((xs + xf0) / 2 + 0.02, 0, zs), (xf0 - xs + 0.04, 2 * yb + 0.5, ts), M['frame'], B,
             0.03, segs=1), 'pelvis')
    put(fbox('hip_belt_back', (xb, 0, zb), (0.55, 2 * yr + 0.5, hb), M['frame'], B, 0.15, segs=1), 'pelvis')
    for side, s in S.SIDES:
        put(fbar(f'hip_rail_front_{side}', (xf + 0.1, s * yb, zf), (0.9, s * yb, zf1 - 0.1), 0.5, hf * 0.9,
                 M['frame'], B, across=(0, 1, 0), bevel=0.12), 'pelvis')
        put(fbox(f'hip_rail_{side}', ((xb - 0.9) / 2, s * yr, zb), (-0.9 - xb, 0.5, hb * 0.8), M['frame'], B, 0.12,
                 segs=1), 'pelvis')
        put(fbox(f'hip_plate_{side}', (-0.95, s * yr, 24.15), (0.9, 0.5, 2.3), M['frame'], B, 0.15, segs=1),
            'pelvis')

    # -- the exoskeleton on the trunk: the spine column, the collar ring, the yoke
    for i in range(13):
        z = 23.2 + i * 1.0
        b = back(0.0, z, 0.0)
        x = (b.x if b is not None else -1.75) - 0.3
        if z < HIP_FRAME[1] + 0.4:
            x = min(x, xb - 0.55)                 # behind the hip belt's back bar
        joint = 'pelvis' if z < 26.5 else 'spine' if z < 30.0 else 'chest'
        put(fbox(f'vertebra{i}', (x, 0, z), (1.1, 1.55 if i % 2 else 1.2, 0.6), M['frame'], B, 0.1, segs=1), joint)
    put(ring('collar', (0.15, 0, 36.5), 1.25, 1.9, 0.6, M['frame'], B, tilt=7.0), 'chest')
    for side, s in S.SIDES:     # the yoke's flat bar across the top (over the straps and the pads) from the collar
        # ring, turning down at the corner into the knuckle; its leg down to the hub is posed
        corner = YOKE_CORNER[side]
        pts = [Vector((-0.75, s * 1.5, 36.6)), Vector((-0.75, corner.y, 36.6)), Vector((-0.72, corner.y, 35.95))]
        put(weld(leaf_bar(f'yoke_{side}', pts, (0.3,), YOKE_W, YOKE_T, M['frame'], B, side=(1, 0, 0), bevel=0.08,
                          lines=0)), 'chest')
        put(fdisc(f'yoke_knuckle_{side}', corner + Vector((0, -s * 0.15, -0.1)), (0, 1, 0), 0.5, 0.75, M['frame'],
                  B, segs=16), 'chest')

    # -- the arms: the jumpsuit's sleeves, the gloves, the struts
    for side, s in S.SIDES:
        sh, el, wr = (_rest(sk, f'{j}_{side}') for j in ('shoulder', 'elbow', 'wrist'))
        Sj, Ej, Wj = f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}'
        o = Vector((0, s, 0))
        arm = field(U, 'agent_arm_' + side, arm_elems(sh, el, wr, s) + pad_elems(sh, s))
        hem = el.z + SLEEVE
        for z in (hem, hem + HEM):
            slice_plane(arm, (0, 0, z), (0, 0, 1))
        paint(arm, lambda c, n, z=hem: TEAM if c.z > z else SUIT)
        offset_region(arm, [f for f in arm.faces if hem < f.calc_center_median().z < hem + HEM], 0.08)    # the hem
        # the pad's seam, its piping black; two soft folds round the sleeve under it (wavy, 0.55 su wide)
        press(arm, lambda c, z=hem: c.z > z + HEM + 0.3, pad_seam(arm, sh, s), SEAM_W, 0.12, PIPING)
        for dz, ph in FOLDS:
            zf_ = hem + dz
            press(arm, lambda c, z=hem: z + 0.5 < c.z < z + 3.2,
                  lambda co, zf_=zf_, ph=ph: co.z - zf_ - 0.22 * math.sin(2.4 * co.x + ph), FOLD_W, FOLD_D)
        tidy(arm)
        put(mesh(U, f'upper_arm_{side}', cut(arm, lambda c, z=el.z: c.z > z - 0.5), suit[:2]), Sj)
        put(mesh(U, f'forearm_{side}', cut(arm, lambda c, z=el.z: c.z < z + 0.5), suit[:2]), Ej)
        arm.free()
        put(mesh(U, f'elbow_{side}', field(U, 'agent_elbow_' + side, [ell(el, (0.9, 0.9, 0.9))]), [M['suit']]), Ej)
        glove = fist_glove(U, wr, s) if side in fist else field(U, 'agent_glove_' + side, glove_elems(wr, s))
        put(mesh(U, f'glove_{side}', glove, [M['glove']]), Wj)
        # the exoskeleton on the arm
        hub = YOKE_HUB[side]
        el_a = el + o * 1.3
        wr_a = wr + o * 1.05 + Vector((0, 0, 0.6))
        put(fdisc(f'shoulder_hub_{side}', hub, (0, 1, 0), 0.85, 0.6, M['frame'], B, segs=20), Sj)
        put(fdisc(f'shoulder_cap_{side}', hub + o * 0.33, (0, 1, 0), 0.46, 0.18, M['edge'], B, segs=16, rim=0.05),
            Sj)
        put(fbar(f'upper_strut_{side}', hub, el_a, 0.85, 0.6, M['frame'], B, across=(1, 0, 0), bevel=0.12), Sj)
        put(frod(f'upper_piston_{side}', hub + Vector((-0.5, -s * 0.05, -0.9)), el_a + Vector((-0.45, 0, 1.0)), 0.24,
                 M['edge'], B, segs=12, rim=0.06), Sj)
        put(fdisc(f'elbow_act_{side}', el_a, (0, 1, 0), 0.8, 0.6, M['frame'], B, segs=20), Ej)
        put(fdisc(f'elbow_cap_{side}', el_a + o * 0.32, (0, 1, 0), 0.42, 0.14, M['edge'], B, segs=16, rim=0.04),
            Ej)
        put(fbar(f'fore_strut_{side}', el_a, wr_a, 0.75, 0.5, M['frame'], B, across=(1, 0, 0), bevel=0.12), Ej)
        put(fdisc(f'wrist_cuff_{side}', wr + Vector((0, 0, 0.55)), (0, 0, 1), 0.98, 0.6, M['frame'], B, segs=24), Ej)
        put(fdisc(f'wrist_lug_{side}', wr_a + Vector((0, 0, -0.1)), (0, 1, 0), 0.42, 0.5, M['frame'], B, segs=16,
                  rim=0.06), Ej)

    # -- the power pack on the back
    power_pack(sk, M, put)

    # -- the holster on the right thigh frame
    holster(sk, M, put)

    mz = geo.empty('muzzle', S.p(MUZZLE))
    sk.attach_posed(mz, 'chest')
    out.append(mz)
    torso.free()
    crease(out, B)
    if stance:
        views_stance(sk)
        out += posed(sk, M)
    return out


def posed(sk, M):
    """The parts joining parts on different joints, built where the current pose puts those (the views' stance, or
    the unit's idle) and hung on the chest: the cable from the pack's lower right corner, behind the upper arm, into
    the back of the right elbow's actuator (the right view), and each yoke's leg, a flat bar from its knuckle to the
    shoulder hub's middle. Returns them."""
    x, w, d, z0, z1 = PACK
    el = _rest(sk, 'elbow_r')
    pts = [at(sk, 'chest', (x + w / 2 - 0.3, -d / 2 + 0.2, z0 + 2.8)), at(sk, 'chest', (-2.4, -3.4, 30.2)),
           at(sk, 'shoulder_r', el + Vector((-1.5, -1.5, 0.9))),          # behind the upper arm, outside
           at(sk, 'shoulder_r', el + Vector((-1.05, -1.4, 0.0))),         # into the actuator's lower back, under
           at(sk, 'shoulder_r', el + Vector((-0.6, -1.36, -0.25)))]       # its cap, clear of the struts (round
    # about the elbow's hinge: it stays where the upper arm has it however the forearm bends)
    objs = [S.cable('arm_cable', pts, 0.26, M['rubber'])]
    for side, s in S.SIDES:
        a = at(sk, 'chest', YOKE_CORNER[side] + Vector((0, -s * 0.15, -0.1)))     # the knuckle's middle
        b = at(sk, f'shoulder_{side}', YOKE_HUB[side])                             # the hub's
        objs.append(fbar(f'yoke_leg_{side}', a, b, YOKE_W, YOKE_T, M['frame'], M['bright'], across=(0, 1, 0),
                         bevel=0.08))
    crease(objs, M['bright'])
    for o in objs:
        sk.attach_posed(o, 'chest')
    return objs


def at(sk, joint, q):
    """Where the current pose carries the point `q` (su) of a part built at rest on `joint`: su, in the frame the
    posed parts are built in (the kit's: the model at the origin)."""
    sk.world(joint)                       # brings the joints' matrices up to date
    return sk.u.base(sk.obj[joint].matrix_world @ (sk.u.p(q) - sk.rest[joint]))


def pick_frame(sk, grip=3.8, hub=PICK_HUB):
    """For the unit, in the posed idle: the pick's frame (agent_pickaxe.pickaxe's `frame`, su: its butt at the
    origin, +X up the haft, +Z toward its upper point): the haft through the right fist's middle (FIST, the pick's
    `grip` from its butt) toward `hub`, the upper point as near the world's up as the haft allows."""
    g = at(sk, 'wrist_r', _rest(sk, 'wrist_r') + Vector(FIST))
    x = (Vector(hub) - g).normalized()
    z = (Vector((0.0, 0.0, 1.0)) - x * x.z).normalized()
    m = Matrix((x, z.cross(x), z)).transposed().to_4x4()
    m.translation = g - x * grip
    return m


def power_pack(sk, M, put):
    """The compact pack (the kit's, as the views draw it): a dark steel case on the upper back, its lower third
    narrowing to the spine; an amber cell in a glass cylinder in a window on each side, caged, its hot core along
    its outer back and a dim band at each end; an amber slot in its back with a hot core plate; a lid and a base of
    the frame's steel; terminals on top; the hose from its top middle up to the back of the hood."""
    B = M['bright']
    x, w, d, z0, z1 = PACK
    cr = 0.62
    zc, h = (z0 + z1) / 2, z1 - z0
    zm = z0 + 0.36 * h                                    # where the case starts to narrow
    put(fbox('pack', (x, 0, (zm + z1) / 2), (w, d, z1 - zm), M['steel'], B, 0.3, segs=1), 'chest')
    put(fbox('pack_foot', (x + 0.1, 0, (z0 + zm) / 2 + 0.05), (w - 0.2, d * 0.62, zm - z0 + 0.1), M['steel'], B,
             0.25, taper=(1.0, 1.6), segs=1), 'chest')
    put(fbox('pack_lid', (x, 0, z1 - 0.2), (w + 0.22, d + 0.22, 0.5), M['frame'], B, 0.18, segs=1), 'chest')
    put(fbox('pack_band', (x, 0, zm + 0.15), (w + 0.18, d + 0.18, 0.45), M['frame'], B, 0.15, segs=1), 'chest')
    put(fbox('pack_base', (x + 0.1, 0, z0 + 0.2), (w - 0.05, d * 0.6, 0.4), M['frame'], B, 0.15, segs=1), 'chest')
    cx = x - w * 0.22
    c0, c1 = zm + 0.4, z1 - 0.55
    for side, s in S.SIDES:      # the cell in its window on each side
        y = s * (d / 2 + cr * 0.85)
        put(S.rod(f'cell_{side}', (cx, y, c0), (cx, y, c1), cr, M['amber'], segs=14), 'chest')
        o = Vector((-0.17, s * 0.27, 0.0))                 # its hot core: toward the outside and the back
        put(S.rod(f'cell_core_{side}', Vector((cx, y, c0 + 0.5)) + o, Vector((cx, y, c1 - 0.5)) + o, 0.34,
                  M['agent_body_cell_core'], segs=12), 'chest')
        for zz, nm in ((c0 + 0.3, 'lo'), (c1 - 0.3, 'hi')):
            put(S.disc(f'cell_band_{side}_{nm}', (cx, y, zz), (0, 0, 1), cr + 0.03, 0.3, M['amber_dim']), 'chest')
        for zz, nm in ((c0, 'lo'), (c1, 'hi')):
            put(fdisc(f'cell_cap_{side}_{nm}', (cx, y, zz), (0, 0, 1), cr + 0.2, 0.32, M['frame'], B, segs=20),
                'chest')
        for dx in (-1, 1):
            put(S.rod(f'cell_cage_{side}{dx:+d}', (cx + dx * cr * 0.95, y + s * cr * 0.5, c0),
                      (cx + dx * cr * 0.95, y + s * cr * 0.5, c1), 0.12, M['frame'], segs=6), 'chest')
    put(geo.rbox('cell_slot', S.p(x - w / 2 - 0.03, 0, 31.25), (S.s_(0.14), S.s_(0.52), S.s_(1.9)), M['amber'],
                 bevel=S.s_(0.04)), 'chest')
    put(geo.rbox('cell_slot_core', S.p(x - w / 2 - 0.105, 0, 31.25), (S.s_(0.02), S.s_(0.24), S.s_(1.45)),
                 M['agent_body_cell_core']), 'chest')
    put(fbox('cell_slot_rim', (x - w / 2 + 0.02, 0, 31.25), (0.1, 0.8, 2.2), M['frame'], B, 0.03, segs=1), 'chest')
    for y, nm in ((d * 0.3, 'l'), (-d * 0.3, 'r')):   # terminals on top
        put(fdisc(f'terminal_{nm}', (x - 0.4, y, z1 + 0.2), (0, 0, 1), 0.38, 0.45, M['edge'], B, segs=16, rim=0.06),
            'chest')
    # the hose from the front of the pack's top up the back of the neck, turning forward into the hood's back from
    # below (the side views), leaving the plug along HOSE_OUT
    plug, out = Vector(HOSE_PLUG), Vector(HOSE_OUT)
    x0 = x + 0.8
    pts = [Vector((x0, plug.y, z1 + 0.05)), Vector((x0 - 0.02, plug.y, z1 + 1.3)), plug + out * 1.45, plug + out * 0.5,
           plug]
    put(S.cable('helmet_hose', pts, 0.32, M['rubber']), 'chest')
    put(fdisc('hose_collar', (x0, plug.y, z1 + 0.12), (0, 0, 1), 0.45, 0.3, M['edge'], B, segs=16, rim=0.06),
        'chest')


# The holster's place on the right thigh frame: the legs' `_holster_mount` (syndicate_legs: 3.9 su down the thigh
# strut from the hip actuator, on the strut's outer face, 0.275 out from its axis), the kit's place.
HIP_A, KNEE_A = Vector((S.PELVIS[0], -3.95, S.PELVIS[2])), Vector((S.KNEE[0], -4.1, S.KNEE[2]))
HOLSTER_MOUNT = HIP_A + (KNEE_A - HIP_A).normalized() * 3.9 + Vector((0, -0.275, 0))


def holster(sk, M, put):
    """The pistol in the holster on the right thigh frame (the kit's; the views): a bracket on the thigh strut, the
    black webbing holster along the thigh's outside, muzzle down, two retention straps round it; the grip out of its
    top, up and back, a worn cap at its end, the slide's rear under it; a magazine pouch beside it, in front, and a
    strap round the thigh holding both. The steel parts finished (`bright` chamfers)."""
    B = M['bright']
    d = (KNEE_A - HIP_A).normalized()
    L = S.Local(HOLSTER_MOUNT + Vector((0.15, -0.575, 0.0)), d, up=(-1.0, 0.0, 0.0))  # x down the thigh, z back
    tilt = Matrix.Rotation(math.radians(58), 3, 'Y')

    def steel(name, at_, size, mat, bevel, turn=None):
        r = L.m @ (turn if turn is not None else Matrix.Identity(3))
        return fbox(name, L(*at_), size, mat, B, min(bevel, min(size) / 2.5), rot=r, segs=1)
    objs = [
        L.box('holster', (0.0, 0, 0.0), (3.6, 1.05, 1.75), M['web'], bevel=0.3),
        steel('holster_bracket', (-0.6, -0.55, 0.0), (2.4, 0.3, 1.0), M['frame'], 0.08),
        steel('holster_strap0', (-0.9, 0, 0.0), (0.32, 1.2, 1.9), M['steel'], 0.08),
        steel('holster_strap1', (0.9, 0, 0.0), (0.32, 1.2, 1.9), M['steel'], 0.08),
        steel('pistol_slide', (-2.1, 0, -0.3), (0.9, 0.72, 1.3), M['steel'], 0.14),
        L.box('pistol_grip', (-2.75, 0, 0.85), (2.0, 0.8, 1.0), M['pistol'], bevel=0.22, turn=tilt),
        steel('pistol_cap', (-3.27, 0, 1.68), (0.3, 0.86, 1.06), M['edge'], 0.1, turn=tilt),
        L.box('mag_pouch', (0.2, -0.75, -1.55), (2.4, 0.8, 1.2), M['web'], bevel=0.2),
        L.box('mag_flap', (-0.85, -0.75, -1.55), (0.5, 0.9, 1.3), M['web'], bevel=0.12),
    ]
    for o in objs:
        put(o, 'hip_r')
    # the strap round the thigh, under the holster's middle
    hip, knee = Vector((S.PELVIS[0], -S.HIP_Y, S.PELVIS[2])), Vector((S.KNEE[0], -S.KNEE[1], S.KNEE[2]))
    t = 0.47
    c = lerp(hip, knee, t)
    r = (1.72 + (1.36 - 1.72) * t) * K + 0.14
    td = (knee - hip).normalized()
    put(S.limb('thigh_strap', c - td * 0.35, c + td * 0.35, r, r, M['web'], segs=20), 'hip_r')


def fit_arms(sk, k):
    """Checks the arms' joints are where the Agent's skeleton has them (kit syndicate.skeleton(body, AGENT_K): the
    shoulders 3.8 from the middle), as the unit builds it; on another k's skeleton (live.show builds the faction's
    at 1.0: 4.0) it moves them there, but refuses (an error) if anything already hangs on a joint it would move."""
    for side, s in S.SIDES:
        r = S.rest(side, k)
        for j, parent in (('shoulder', 'chest'), ('elbow', f'shoulder_{side}'), ('wrist', f'elbow_{side}')):
            name = f'{j}_{side}'
            at_ = sk.u.p(r[j])
            if (at_ - sk.rest[name]).length < 1e-9:
                continue
            hung = [c.name for c in sk.obj[name].children_recursive if not c.name.startswith('_')]
            if hung:
                raise RuntimeError(f'agent_body.fit_arms: {name} is not at k {k} and {hung[0]} hangs on it: build '
                                   f'the skeleton with syndicate.skeleton(body, AGENT_K)')
            sk.obj[name].location = at_ - sk.rest[parent]
            sk.rest[name] = at_
            sk.rest_loc[name] = sk.obj[name].location.copy()


def views_stance(sk):
    """The approved views' stance: the legs' idle stance (kit), each arm hanging a little out and forward."""
    S.idle_stance(sk)
    for side, s in S.SIDES:
        sk.turn(f'shoulder_{side}', (1, 0, 0), s * ARM_OUT)
        sk.turn(f'shoulder_{side}', (0, 1, 0), -ARM_FWD)


def _profile(bm):
    """Prints the trunk's extents at each height (su): half its width, its front and back on the middle line; and
    how deep inside the hips each of the legs' thigh balls (hip_ball) lies (its least depth: positive, enclosed)."""
    hit = surface(bm)
    for z in (22.6, 23.0, 23.65, 24.3, 25.0, 25.6, 26.5, 27.5, 28.5, 29.5, 30.5, 31.5, 32.5, 33.5, 34.5, 35.5, 36.2):
        f = hit((9.0, 0.0, z), (-1, 0, 0))[0]
        b = hit((-9.0, 0.0, z), (1, 0, 0))[0]
        l = hit((0.3, 9.0, z), (0, -1, 0))[0]
        print(f'z {z:5.1f}  front {f.x if f else 0:5.2f}  back {b.x if b else 0:5.2f}  half-width {l.y if l else 0:5.2f}')
    from mathutils.bvhtree import BVHTree
    tree = BVHTree.FromBMesh(bm)
    for side, (c, r) in hip_ball(K).items():
        c = Vector(c)
        least = min((tree.find_nearest(c + Vector((math.cos(a) * math.cos(e), math.sin(a) * math.cos(e),
                                                   math.sin(e))) * r)[3]
                     for a in (i * math.pi / 8 for i in range(16)) for e in (0.0, 0.4, 0.8, 1.2)
                     if (c.z + math.sin(e) * r) > SEAM), default=0.0)
        print(f'hip ball {side}: least distance from the hips\' skin {least:.2f}')
