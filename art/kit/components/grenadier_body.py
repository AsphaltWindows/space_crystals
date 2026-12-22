"""The Syndicate Grenadier's body (component): from the crotch up, without the head. The Agent's body (`agent_body`)
is the starting point (the Grenadier wears the Agent's exoskeleton chassis, the design's "shares its exoskeleton
chassis"): what the two share is imported from it, what the Grenadier's views draw differently is built here.

Shared with the Agent (agent_body, imported, not copied): the jumpsuit's fields and their tailoring (`torso_elems`,
scaled across, `arm_elems`, `pad_elems`, `pad_seam`, `glove_elems`, `press`, `tidy`, `slice_level`), the belt, the
rigid hip belt joining the legs' frames (the Agent's front bar raised over the thighs' swing, its shelf, back bar,
rails and plates), the segmented spine column, the collar ring (`ring`; opened in front here), the yoke (`weld` of
the legs' `leaf_bar`) and
its legs (`posed`), the arms' exoskeleton (the hubs, the struts and pistons, the elbow actuators, the wrist cuffs and
lugs), the power pack with its amber cells and back slot (`power_pack`), the creasing (`crease`) and `at`,
`fit_arms`. The legs (`syndicate_legs` at k 0.92), the head (`grenadier_head`) and the launcher
(`grenadier_launcher`) are components of their own.

Built new for the Grenadier (the views, the brief: briefs/grenadier.md; the tracker's notes):
- The build 0.92 across (kit GREN_K): the views stand 3% narrower than the Agent's (|y| 5.85-5.9 over the shoulder
  uprights against 6.04-6.1; the waist 5.8 across against 5.95): the arms hang from the kit's Grenadier shoulders
  (|y| 3.68), the trunk's fields are the Agent's scaled across by 0.92 / 0.95 (KY).
- The arms' exoskeleton set further out than the Agent's (ARM_FRAME: the shoulder hub 1.85 out from the shoulder, the
  elbow actuator 1.6, the wrist lug 1.35; the Agent's 1.55, 1.3 and 1.05 left the uprights 0.3 inside the views): the
  uprights' outer faces at |y| 5.88-5.92 over z 31-34 (the back view 5.81-5.90; the front view 5.75-6.0); the yoke's
  corners go out with the hubs. The right wrist lug, inside the launcher's sleeve, keeps 1.05 (below).
- The vest (the plate carrier): the player colour's foot is the front view's: level at z 33.9 between the straps
  (|y| <= 1.3), stepping down under them to 33.2 outside (|y| >= 2.3); the Agent's V (32.5 in the middle, 33.7 at
  the straps) is not followed. Five webbing rows across its front panel (z 31.85 to 27.65, 0.42 wide, |y| <= 1.35:
  the front view's MOLLE).
- The vest's shoulder straps, wider set than the Agent's harness: down the front at |y| 1.85 to the belt, rising
  outward to 2.45 at z 35.6 and over the shoulders at 2.6 (front view: the right strap's middle -1.85 at z 34.5,
  -2.5 at 35.75), from the pack's top. No cross strap and no buckle (the bandolier crosses there).
- The bandolier with five shells, as the front view: the strap (1.2 wide) from under the pack's top over the left
  shoulder, lying on the vest's left strap down to z 34.7, then down across the chest under the shells to the right
  hip and round the side (the right view: to x 1.0 at z 27.4), ending over the belt. The shells' middles where the
  front view draws them, (|y|, z) (1.73, 33.9), (0.86, 32.9), (-0.02, 31.8), (-0.88, 30.7) and the last at
  (-1.36, 29.6) (below), each 1.96 long and 1.08 across (the views 1.95 and 1.05-1.1), pointing to the figure's
  left, a little forward and 12 degrees down (the front view; SHELL_AX), each held in a webbing loop on the strap,
  the upper three set back into their loops (SHELL_IN: 0.05, 0.2, 0.05; the chest is fullest there) so the fronts
  stand at x 3.96-4.21 (the side views 3.97-4.22); in a warm bronze (`grenadier_body_shell`, #9e7d4c, metal 0.7:
  the views' colour; the kit's grey `shell` read olive-grey in the stage light), a brighter rim at the base
  (`grenadier_body_shell_rim`): ammunition, the brief's one exception to "no brass". No lights on them (the brief).
- The belt's two square pouches (the front view: |y| 0.83-2.26, 1.4 wide; 0.4 deep, each turned to the belt's curve
  and seated on it: the belt's front at x 2.83-2.92 at z 25.5-26.5, the right view's 2.74-2.90) in place of the
  Agent's four, at the Agent's height (25.35-27.0, over the hip belt's raised front bar; the front view hangs them to
  24.5, where the bar stands in the views); the Agent's belt buckle between them, seated 0.03 into the belt. Lower,
  at z 25, the hip belt's front bar stands to x 3.55 (the Agent's, raised clear of the thighs' swing; the right view's
  2.9).
- A pouch on the front of each thigh (the front view: |y| 2.75-3.9, z 20.0-22.4; the right view x 2.1-2.55), half
  way down the thigh, 40 degrees round from its front toward the outside, a flap over its top; hung on hip_l and
  hip_r (in the run's highest swing it clears the hip belt's front bar).
- The collar ring open in front (COLLAR_OPEN, 50 degrees each side): the front view draws the jumpsuit's blue collar
  under the mask, the right view no ring in front of the neck; the ring's sides and back, under the hood, the Agent's.
- The hose from the pack's top into the hood's back at |y| 0.85 (the back view; the Agent's at 0.3), ribbed
  (`guard_laser.hose`, 0.27 round to 0.32 over its ribs: the back and right views), its foot in a socket on the
  pack's top behind the spine column (HOSE_FOOT: |y| 1.25, where the Agent's right terminal stands; the back view
  draws the hose's socket there and the other terminal only), curling up and forward into the cowl's underside.
- No holster and no pistol (the Agent's: the Grenadier's views draw none), no `muzzle` point (the launcher has its own).
- No arm cable from the pack to the right elbow (the Agent's: the Grenadier's right view draws none; the launcher's
  own cable to its receiver is the assembly's).
- The head sits 0.3 su lower than the Agent's (HEAD_DROP; the views: the hood's top, the goggles and the band all
  0.25-0.3 lower than the Agent's views', as kit HEAD_FIT has the Grenadier's head): the collar ring (its middle at
  36.2), the neck (to 37.1) and the hose's end (HOSE_PLUG) come down with it.
- The right forearm made for the launcher's sleeve (grenadier_launcher: the forearm enters its cuff from behind, the
  hand inside the closed front): the glove closed (`sleeve_fist`: the kit's fist that grenadier_launcher.fit() checks,
  its knuckles toward where the hold turns up); the fore strut, the wrist cuff and lug kept, all inside the sleeve in
  the hold (`fit`).

Look: the views the user approved on 2026-12-18 (scratch views/grenadier/body_final), drawn to match the Agent's:
they share its frame (their legs overlay the Agent's views' at IoU 0.945-0.975 with no shift), so the Agent's
mapping holds (31.8 px per su; the Grenadier's figure is 40.3 su to the hood). The tracker's notes: the body follows
the front, side and back views as the Agent's and the Guard's; five shells on the strap as the front view; the side
views' leaf springs, no calf coils (the legs'); black forearms (the left view's blue forearm is wrong); amber only in
the pack's windows (the front view's lamp on the right shoulder upright is wrong: the side cells and the back slot).
The design (factions/syndicate/units/grenadier.md): MaxSpeed 192 su/s, the run's speed (S.GREN_SPEED).
The top view tips the figure and is no plan view (it draws the shells pointing forward; the front and side views
point them to the figure's left).

Departures from the views: the right glove closed (above; the views draw both open, the brief puts the hand in the
sleeve). The lowest shell 0.37 su in toward the middle and 0.1 up (the front view's (-1.73, 29.5)) and the
bandolier's run below it held 0.1 off the vest: in the idle (kit GREN_HOLD) the launcher's sleeve passes in front of
the right side of the chest and took 0.26 su of that shell's base (now 0.05 clear; the strap 0.17). The belt pouches
0.85 su higher (above). The vest's shoulder straps and the bandolier lie on the trunk's field (as the Agent's
straps), so on the shoulders they pass through the yoke's bar. The hose's path is the Agent's, moved (the back view curls it
a little more). The front view's straps under the vest's foot (to the belt, with
D-rings) are under the pouches here. The views' stitching, rivets and the MOLLE's slots are under the 0.5 su the 4K
target keeps; so are the hood's side tubes (the head's).

Measures (su; the Syndicate skeleton at k 0.92: the shoulders 3.68 from the middle, the elbows at 29.2, the wrists at
24.1): see each constant. Views' stance: the legs' idle stance, each arm 0.5 degrees out and 3 forward (the Agent's).

Finish (HELPER_RULES.md > Syndicate finish): the steel is the legs' finished shapes (flat faces, the chamfers in
`bright`), as the Agent's; the pack's cells each an amber cylinder with a hot core (#ffc85e,
`grenadier_body_cell_core`), `amber_dim` bands, the back slot a core plate; the shells bronze with brighter rims; the
team colour the kit's shared `team`. The Grenadier's own blacks: the vest panel (`grenadier_body_vest`, about 0.04
linear, the trunk's fourth slot) and its webbing (`grenadier_body_strap`, 0.05: the vest's straps, the MOLLE rows,
the bandolier and the shells' loops, the belt and thigh pouches), the views' 38 or so against the jumpsuit's; the
shared `suit` and `web` (the jumpsuit, the forearms, the belt, the Agent's hip belt) as they are. The back view's two
hangers from the yoke down to the pack's top (|y| 2.3-2.7) are the vest's straps' back runs (built: from the pack's
top over the shoulders).

Posed parts (`posed`, as the Agent's): each yoke's leg from its knuckle into the shoulder hub, built where the pose
puts them (the views' stance here; the idle in the unit), hung on the chest.

Fit in the launcher (grenadier_launcher.fit()'s test on this body, in the idle and the run alike: the launcher hangs
on wrist_r): the forearm clears the cuff's opening by 0.006 su (its jumpsuit sleeve 1.09 round there; the kit's arm
0.217), the fist the sleeve by 0.20 (FIST_UP measured on the hold: the knuckles up), the fore strut 0.08 (from the
elbow actuator, 1.6 out, to the wrist lug, 1.05 out: inside the sleeve; 1.35 would put the lug about 0.24 through its
wall), the wrist lug 0.06, the wrist cuff 0.36; the elbow actuator, the upper strut and the piston stay behind the
cuff; the rest of the body stays outside the launcher (the lowest shell 0.05, the bandolier 0.17 in the idle; over
0.89 in the run).

Seams: the legs (syndicate_legs at k 0.92): the hips cover the thighs from the crotch (SEAM 22.5) round their balls
(hip_ball(0.92): r 1.58; the hips' skin 0.22 su outside them); the hip belt's side plates on the hip actuators
(|y| 3.95). The head (grenadier_head): the neck to 37.1 under the `head` joint (0.4, 0, 37.6); the collar ring's top
36.73 at the back; the hose ends at
HOSE_PLUG leaving along HOSE_OUT, the head's socket to agree (HEAD_DROP and HOSE_PLUG are read from here). The
launcher (grenadier_launcher, on wrist_r): `launcher_frame(sk)` is its frame in the current pose (on_forearm: its
ELBOW at the elbow joint, X along the forearm, Z up); HOLD and RUN_HOLD the brief's idle and run (kit GREN_HOLD,
GREN_RUN_HOLD: the forearm level, 20 degrees inward, the elbow at the side).
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from kit import geo
from kit import syndicate as S
from kit.components import agent_body as A
from kit.components import guard_laser
from kit.components.forms import cut, field, lerp, mesh, offset_region, paint, slice_line, slice_plane, surface, trim
from kit.components.syndicate_legs import fbar, fbox, fdisc, frod, hip_ball, leaf_bar

K = S.GREN_K                      # the Grenadier's build across (0.92)
KY = K / A.K                      # the Agent's trunk scaled across by this
SUIT, TEAM, WEB = A.SUIT, A.TEAM, A.WEB
VEST = 3                          # the trunk's fourth slot: the vest panel in its own black (the belt stays `web`)
SEAM = A.SEAM                     # the crotch (syndicate_legs.SEAM)
WAIST_CUT, CHEST_CUT = A.WAIST_CUT, A.CHEST_CUT
BLUE_BACK = A.BLUE_BACK           # the player colour above this round the back and the sides (the back view 29.4-29.7)
VEST_TOP = ((0.0, 33.9), (1.3, 33.9), (2.3, 33.2), (5.0, 33.2))   # the vest's top (|y|, z): the front view
VEST_LO, VEST_SIDE = A.VEST_LO, A.VEST_SIDE
BELT, BELT_T, VEST_T = A.BELT, A.BELT_T, A.VEST_T
POUCH = A.POUCH                   # the belt pouches (z)
POUCHES = ((1.55, 1.4),)          # their middles' |y| and widths (the front view: |y| 0.83-2.26)
POUCH_D = 0.4                     # their depth (the right view: the belt's front at x 2.79-2.92 with them)
POUCH_SEAT = 0.03                 # each pouch's back this far into the belt at the belt's middle, turned to its curve
BUCKLE_SEAT = 0.03                # the buckle's back this far into the belt
MOLLE = ((31.85, 30.8, 29.75, 28.7, 27.65), 0.42, 0.1, 1.35)   # the vest's rows: z, width, thickness, half-length
STRAP = (1.85, 2.45, 2.6)         # the vest's straps' |y|: down the front, at z 35.6, over the top
SLEEVE, HEM, SEAM_W, PIPING = A.SLEEVE, A.HEM, A.SEAM_W, A.PIPING
FOLDS, FOLD_W, FOLD_D = A.FOLDS, A.FOLD_W, A.FOLD_D
ARM_OUT, ARM_FWD = A.ARM_OUT, A.ARM_FWD
HEAD_DROP = 0.3                   # the head, and the neck seam under it, this much lower than the Agent's
COLLAR = (0.15, 0.0, 36.5 - HEAD_DROP)
COLLAR_OPEN = 50.0                # the collar ring open in front, this many degrees each side of the middle (the
                                  # front view draws the jumpsuit's blue collar under the mask, the right view no ring
                                  # in front of the neck: both agree; the ring's back and sides are the Agent's)
NECK_TOP = 37.4 - HEAD_DROP
HOSE_PLUG = (-1.8, -0.85, A.HOSE_PLUG[2] - HEAD_DROP)   # the back view: the hose rises at |y| 0.85 into the hood's
                                  # back (the Agent's at |y| 0.3); 0.17 inside the nape roll there
HOSE_OUT = A.HOSE_OUT
HOSE_FOOT = (-3.3, -1.25)         # the hose's foot on the pack's top (x, y): its socket where the Agent's right terminal
# stands (the back view: the hose rises from a socket at |y| 0.9-1.0, the other terminal kept; the side views: from
# the pack's top at x -3.0 to -3.3, curling up and forward into the cowl), behind the spine column's top
HOSE_RIBS = (0.27, 0.05, 0.2)     # the hose: its radius (to 0.32 over the ribs), the ribs' height and pitch (the back
# and right views draw it ribbed)
HIP_FRAME, HIP_FRONT, SHELF = A.HIP_FRAME, A.HIP_FRONT, A.SHELF
HIP_ACT_Y, HIP_REAR_Y = A.HIP_ACT_Y, A.HIP_REAR_Y
PACK = A.PACK
HOLD = S.GREN_HOLD                # the brief's idle: the right forearm level, 20 degrees inward
RUN_HOLD = S.GREN_RUN_HOLD        # the run: the elbow a little out
HARD_SOFT = A.HARD_SOFT

# the bandolier and its shells: their middles (|y|, z) as the front view draws them, their axis (to the figure's
# left, a little forward, 12 degrees down), length and radius; the strap's width and thickness, and how far it stands
# off the vest where it lies on it and where it lies on the vest's straps
SHELLS = ((1.73, 33.9), (0.86, 32.9), (-0.02, 31.8), (-0.88, 30.7), (-1.36, 29.6))   # the last 0.37 su in from the
# front view's (-1.73, 29.5): in the idle (kit GREN_HOLD) the launcher's sleeve passes there, 0.26 su into its base
SHELL_AX = (0.12, 0.97, -0.21)
SHELL = (1.96, 0.54)
SHELL_IN = (0.05, 0.2, 0.05, 0.0, 0.0)   # how far each shell is set back into its loop on the strap (the side views:
# the shells' fronts at x 4.05-4.3, the upper two the chest's fullest)
BANDOLIER = (1.2, 0.25, 0.15, 0.47)
# the thigh pouches: along the thigh (0 hip, 1 knee), degrees round from its front toward the outside, size (across,
# along, deep)
THIGH_POUCH = (0.5, 40.0, (1.15, 2.3, 0.6))

# The exoskeleton's yoke at the Grenadier's k (the Agent's places from the shoulders)
SH = {side: Vector(S.rest(side, K)['shoulder']) for side, s in S.SIDES}
ARM_FRAME = (1.85, 1.6, 1.35, 1.05)   # the arm exoskeleton's outsets from the joints: the shoulder hub, the elbow
# actuator, the wrist lug; the wrist lug of the arm in the launcher's sleeve (inside it). The back and front views:
# the uprights' outer faces at |y| 5.75-5.92 over z 31-35 (the Agent's outsets 1.55, 1.3 and 1.05 put them 0.3 inside)
YOKE_HUB = {side: Vector((-0.45, s * (abs(SH[side].y) + ARM_FRAME[0]), SH[side].z + 0.6)) for side, s in S.SIDES}
YOKE_CORNER = {side: Vector((-0.75, s * (abs(YOKE_HUB[side].y) - 0.05), 36.35)) for side, s in S.SIDES}
YOKE_W, YOKE_T = A.YOKE_W, A.YOKE_T

# The right hand in the sleeve: the kit's fist as grenadier_launcher.fit() checks it, in the launcher's frame (x along
# the forearm from the wrist, z up): the block (middle, half sizes, bevel) and the knuckles' ridge. FIST_UP is the
# hanging forearm's direction (the wrist's rest frame) that the hold turns up (measured on the idle: the arm's front).
FIST_BLOCK = ((1.2, 0.0, 0.12), (1.1, 0.775, 0.925), 0.58)
FIST_KNUCKLES = ((1.5, 0.0, 0.88), (0.575, 0.725, 0.275), 0.22)
FIST_UP = (0.96, -0.285, 0.0)


# -- the forms ------------------------------------------------------------------------------------------------------

def torso_elems():
    """The Agent's trunk (agent_body.torso_elems), its elements' places and radii across scaled by KY."""
    out = []
    for kind, co, r, rot in A.torso_elems():
        if kind == 'ELLIPSOID':
            out.append((kind, Vector((co.x, co.y * KY, co.z)), Vector((r.x, r.y * KY, r.z)), rot))
        else:
            a, b = co
            out.append((kind, (Vector((a.x, a.y * KY, a.z)), Vector((b.x, b.y * KY, b.z))), r, rot))
    return out


def vest_top(y):
    y = abs(y)
    for (y0, z0), (y1, z1) in zip(VEST_TOP, VEST_TOP[1:]):
        if y <= y1:
            return z0 + (z1 - z0) * (y - y0) / (y1 - y0)
    return VEST_TOP[-1][1]


def in_vest(c):
    return VEST_LO < c.z < vest_top(c.y) and A.round_angle(c) < VEST_SIDE


def paint_torso(c, n):
    if A.in_belt(c):
        return WEB
    if in_vest(c):
        return VEST
    return TEAM if c.z > BLUE_BACK else SUIT


def _rbox(centre, R, size, bevel, segs=3):
    return A._rbox(centre, R, size, bevel, segs)


def sleeve_fist(U, wr, s):
    """The glove closed for the launcher's sleeve: the cuff, and the kit's fist (FIST_BLOCK, FIST_KNUCKLES: the
    blocks grenadier_launcher.fit() checks inside the sleeve), built on the hanging forearm (down its axis, the
    knuckles toward FIST_UP). A BMesh in base su."""
    a = Vector((0.0, 0.0, -1.0))                       # along the forearm, from the wrist
    up = Vector(FIST_UP).normalized()
    up = (up - a * up.dot(a)).normalized()
    across = up.cross(a)
    R = Matrix((a, across, up)).transposed()            # local x along the forearm, y across, z the hold's up

    def at(x, y, z):
        return wr + R @ Vector((x, y, z))
    (c, half, bev), (ck, hk, bk) = FIST_BLOCK, FIST_KNUCKLES
    parts = [field(U, 'grenadier_glove_cuff', [A.cap(wr + Vector((0, 0, 0.3)), wr + Vector((0, 0, -0.5)), 0.95)]),
             _rbox(at(*c), R, tuple(2 * v for v in half), bev),
             _rbox(at(*ck), R, tuple(2 * v for v in hk), bk, segs=2)]
    from kit.components.forms import merge
    return merge(*parts)


def shell_profile():
    """A shell's section from its base (t 0) to its nose (t SHELL[0]) about its axis, for a lathe: [(r, t, slot)]
    (slots: 0 the bronze, 1 the brighter rim, 2 the strap's webbing loop)."""
    L, r = SHELL
    return [(0.0, 0.0, 0), (r - 0.06, 0.0, 1), (r + 0.06, 0.04, 1), (r + 0.06, 0.14, 1), (r, 0.18, 0),
            (r, 0.5, 2), (r + 0.1, 0.5, 2), (r + 0.1, 0.86, 2), (r + 0.02, 0.86, 0), (r + 0.02, L - 0.42, 0),
            (r - 0.03, L - 0.26, 0), (r - 0.14, L - 0.12, 0), (r - 0.3, L - 0.03, 0), (0.0, L, 0)]


# -- the build ------------------------------------------------------------------------------------------------------

def materials():
    """The body's own: the pack cells' hot core (the Agent's #ffc85e), the shells and their brighter rims, the vest
    panel's black and its webbing's (the straps, the MOLLE rows, the bandolier, the pouches): the views paint them
    about 15 levels above the jumpsuit's and the shared `web` (vest about 0.04 linear, webbing 0.05, so the rows read
    on the panel)."""
    return {'grenadier_body_cell_core': geo.light_material('grenadier_body_cell_core', '#ffc85e'),
            'grenadier_body_vest': geo.material('grenadier_body_vest', '#393836', rough=0.72),
            'grenadier_body_strap': geo.material('grenadier_body_strap', '#403f3c', rough=0.68),
            'grenadier_body_shell': geo.material('grenadier_body_shell', '#9e7d4c', rough=0.38, metal=0.7),
            'grenadier_body_shell_rim': geo.material('grenadier_body_shell_rim', '#c4a068', rough=0.3, metal=0.8)}


def _rest(sk, j):
    return sk.u.base(sk.rest[j])


def _own(U, name, bm, mats):
    """An object from a BMesh in base su, keeping its faces' own smooth flags (a lathe's crisp edges)."""
    bmesh.ops.scale(bm, vec=Vector((U.k, U.k, U.k)), verts=bm.verts)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for m in mats:
        me.materials.append(m)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def build(sk, M, fist=('r',), stance=True, report=False):
    """The body on the Syndicate skeleton `sk` (rest pose): every mesh hung on its joint; returns them. `fist`: the
    sides whose glove closes (the launcher's sleeve: 'r'); `stance`: pose the views' stance afterwards and build the
    posed parts (`posed`); without it the caller poses and calls `posed` itself (the unit: after the idle)."""
    U = sk.u
    B = M['bright']
    out = []
    A.fit_arms(sk, K)
    MA = dict(M)                          # the Agent's helpers' material keys, on the Grenadier's materials
    MA['agent_body_cell_core'] = M['grenadier_body_cell_core']

    def put(o, joint):
        sk.attach(o, joint)
        out.append(o)
        return o

    suit = [M['suit'], M['team'], M['web'], M['grenadier_body_vest']]
    W = M['grenadier_body_strap']

    # -- the jumpsuit's trunk, the vest and the belt
    torso = field(U, 'grenadier_torso', torso_elems())
    trim(torso, (0, 0, SEAM), (0, 0, -1))
    for s in (1, -1):
        slice_line(torso, list(VEST_TOP), s, lambda c: c.x > -0.5)
        a = math.radians(VEST_SIDE)
        slice_plane(torso, (0.1, 0, 0), (s * math.sin(a), -math.cos(a), 0.0),
                    lambda c, s=s: s * c.y > 0.5 and VEST_LO - 0.3 < c.z < VEST_TOP[0][1] + 0.3)
    for z in (BELT[0], BELT[1], BLUE_BACK):
        slice_plane(torso, (0, 0, z), (0, 0, 1))
    paint(torso, paint_torso)
    offset_region(torso, [f for f in torso.faces if A.in_belt(f.calc_center_median())], BELT_T)
    offset_region(torso, [f for f in torso.faces if f.material_index == VEST and in_vest(f.calc_center_median())
                          and f.calc_center_median().z > BELT[1] + 0.05], VEST_T)
    A.press(torso, lambda c: c.x > 0.8 and BELT[1] + 0.1 < c.z < 36.0, lambda co: co.y, SEAM_W * 0.8, 0.09,
            PIPING * 0.8)                 # the zip down the middle of the chest, its piping black through the blue
    A.tidy(torso)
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

    def side(x, z, s, lift=0.0):
        p, n = hit((x, s * 9.0, z), (0, -s, 0))
        return (p + n * lift) if p is not None else None

    put(S.rod('neck', (0.3, 0, 35.6), (0.36, 0, NECK_TOP), 1.0, M['suit'], segs=16), 'neck')

    # -- the vest's shoulder straps: from the pack's top over the shoulders and down the front to the belt
    for side_, s in S.SIDES:
        pts = [Vector((-2.55, s * 1.9, 33.3)), back(s * 2.25, 35.0, 0.2)]
        pts += [top(x, s * STRAP[2], 0.2) for x in (-1.0, 0.0, 0.9)]
        pts += [front(s * STRAP[1], 35.6, 0.18), front(s * STRAP[0], 34.5, 0.18)]
        pts += [front(s * STRAP[0], z, 0.18) for z in (33.0, 31.4, 29.0, 27.2)] + [front(s * STRAP[0], 26.0, 0.14)]
        put(S.band(f'strap_{side_}', [q for q in pts if q is not None], 1.0, 0.3, W, up=(0, 1, 0)), 'chest')

    # -- the webbing rows across the vest's front panel
    zs, w, t, hl = MOLLE
    for i, z in enumerate(zs):
        pts = [front(-hl + 2 * hl * j / 8, z, 0.03 + t / 2) for j in range(9)]
        put(S.band(f'molle{i}', [q for q in pts if q is not None], w, t, W, up=(0, 0, 1)), 'chest')

    # -- the bandolier: over the left shoulder on the vest's strap, down across the chest under the shells, round
    # the right hip under the belt; the five shells in its loops
    bw, bt, lift, on_strap = BANDOLIER
    ax = Vector(SHELL_AX).normalized()
    loops = [Vector((0.0, y, z)) - ax * 0.3 for y, z in SHELLS]        # where each shell's loop holds it

    def strap_lift(y):                    # off the vest, and higher where it crosses a vest strap
        d = min(abs(y - STRAP[0]), abs(y + STRAP[0]))
        return lift + (on_strap - lift) * max(0.0, 1.0 - d / 0.75) ** 0.5
    pts = [Vector((-2.6, 2.0, 33.4)), back(2.2, 35.0, on_strap)]
    pts += [top(x, STRAP[2] - 0.1, on_strap) for x in (-1.0, 0.0, 0.9)]
    pts += [front(STRAP[1] - 0.05, 35.6, on_strap), front(STRAP[0], 34.7, on_strap)]
    pts += [front(q.y, q.z, strap_lift(q.y)) for q in loops]
    pts += [front(-2.4, 28.25, 0.1), front(-2.9, 27.55, 0.1), side(1.6, 27.35, -1, lift),
            side(0.9, 27.2, -1, lift)]           # its end round the right side over the belt, clear of the thigh's swing
    put(S.band('bandolier', [q for q in pts if q is not None], bw, bt, W, up=(0, 1, 0)), 'chest')
    prof = shell_profile()
    for i, ((y, z), q) in enumerate(zip(SHELLS, loops)):
        p = front(y, z)                   # each shell's middle where the front view draws it, on the strap's loop
        c = Vector((p.x + strap_lift(q.y) + bt / 2 + SHELL[1] + 0.02 - SHELL_IN[i], y, z))
        bm = A_lathe(prof, c - ax * SHELL[0] / 2, ax)
        put(_own(U, f'shell{i}', bm, [M['grenadier_body_shell'], M['grenadier_body_shell_rim'], W]), 'chest')

    # -- the belt's two pouches, each with its flap; the buckle between them
    for y, w_ in POUCHES:
        for s in (1, -1):
            zc, h = sum(POUCH) / 2, POUCH[1] - POUCH[0]
            p, n = hit((9.0, s * y, sum(BELT) / 2), (-1, 0, 0))
            if p is None:
                continue
            nh = Vector((n.x, n.y, 0.0)).normalized()       # turned to the belt's curve, upright
            R = Matrix.Rotation(math.atan2(nh.y, nh.x), 3, 'Z')
            c = Vector((p.x, p.y, zc)) + nh * (POUCH_D / 2 - POUCH_SEAT)
            nm = 'l' if s > 0 else 'r'
            put(geo.rbox(f'pouch_{nm}', U.p(c), (U.s(POUCH_D), U.s(w_), U.s(h)), W, bevel=U.s(0.15), rot=R),
                'pelvis')
            put(geo.rbox(f'pouch_flap_{nm}', U.p(c + R @ Vector((POUCH_D / 2 - 0.05, 0, h / 2 - 0.42))),
                         (U.s(0.2), U.s(w_ * 0.95), U.s(0.8)), W, bevel=U.s(0.08), rot=R), 'pelvis')
    bp = front(0.0, sum(BELT) / 2, 0.15 - BUCKLE_SEAT)
    put(fbox('belt_buckle', bp, (0.3, 1.2, 0.9), M['frame'], B, 0.08, segs=1), 'pelvis')

    # -- the rigid hip belt (the Agent's): the front bar raised clear of the thighs' swing with its shelf, the back
    # bar, the rails and the side plates on the hip actuators
    zb = sum(HIP_FRAME) / 2
    hb = HIP_FRAME[1] - HIP_FRAME[0]
    xb = back(0.0, zb).x - 0.32
    zf0, zf1, xf0 = HIP_FRONT
    zf, hf, xf = (zf0 + zf1) / 2, zf1 - zf0, xf0 + 0.275
    yb, yr = HIP_ACT_Y + 0.15, HIP_REAR_Y
    put(fbox('hip_belt_front', (xf, 0, zf), (0.55, 2 * yb + 0.5, hf), M['frame'], B, 0.15, segs=1), 'pelvis')
    zs_, ts, xs = SHELF
    put(fbox('hip_belt_shelf', ((xs + xf0) / 2 + 0.02, 0, zs_), (xf0 - xs + 0.04, 2 * yb + 0.5, ts), M['frame'], B,
             0.03, segs=1), 'pelvis')
    put(fbox('hip_belt_back', (xb, 0, zb), (0.55, 2 * yr + 0.5, hb), M['frame'], B, 0.15, segs=1), 'pelvis')
    for side_, s in S.SIDES:
        put(fbar(f'hip_rail_front_{side_}', (xf + 0.1, s * yb, zf), (0.9, s * yb, zf1 - 0.1), 0.5, hf * 0.9,
                 M['frame'], B, across=(0, 1, 0), bevel=0.12), 'pelvis')
        put(fbox(f'hip_rail_{side_}', ((xb - 0.9) / 2, s * yr, zb), (-0.9 - xb, 0.5, hb * 0.8), M['frame'], B, 0.12,
                 segs=1), 'pelvis')
        put(fbox(f'hip_plate_{side_}', (-0.95, s * yr, 24.15), (0.9, 0.5, 2.3), M['frame'], B, 0.15, segs=1),
            'pelvis')

    # -- the exoskeleton on the trunk: the spine column, the collar ring (lowered with the head), the yoke
    for i in range(13):
        z = 23.2 + i * 1.0
        b = back(0.0, z, 0.0)
        x = (b.x if b is not None else -1.75) - 0.3
        if z < HIP_FRAME[1] + 0.4:
            x = min(x, xb - 0.55)
        joint = 'pelvis' if z < 26.5 else 'spine' if z < 30.0 else 'chest'
        put(fbox(f'vertebra{i}', (x, 0, z), (1.1, 1.55 if i % 2 else 1.2, 0.6), M['frame'], B, 0.1, segs=1), joint)
    put(collar(M, B), 'chest')
    for side_, s in S.SIDES:
        corner = YOKE_CORNER[side_]
        pts = [Vector((-0.75, s * 1.5, 36.6)), Vector((-0.75, corner.y, 36.6)), Vector((-0.72, corner.y, 35.95))]
        put(A.weld(leaf_bar(f'yoke_{side_}', pts, (0.3,), YOKE_W, YOKE_T, M['frame'], B, side=(1, 0, 0), bevel=0.08,
                            lines=0)), 'chest')
        put(fdisc(f'yoke_knuckle_{side_}', corner + Vector((0, -s * 0.15, -0.1)), (0, 1, 0), 0.5, 0.75, M['frame'],
                  B, segs=16), 'chest')

    # -- the arms: the jumpsuit's sleeves, the gloves (the right closed for the sleeve), the exoskeleton
    for side_, s in S.SIDES:
        sh, el, wr = (_rest(sk, f'{j}_{side_}') for j in ('shoulder', 'elbow', 'wrist'))
        Sj, Ej, Wj = f'shoulder_{side_}', f'elbow_{side_}', f'wrist_{side_}'
        o = Vector((0, s, 0))
        arm = field(U, 'grenadier_arm_' + side_, A.arm_elems(sh, el, wr, s) + A.pad_elems(sh, s))
        hem = el.z + SLEEVE
        for z in (hem, hem + HEM):
            slice_plane(arm, (0, 0, z), (0, 0, 1))
        paint(arm, lambda c, n, z=hem: TEAM if c.z > z else SUIT)
        offset_region(arm, [f for f in arm.faces if hem < f.calc_center_median().z < hem + HEM], 0.08)
        A.press(arm, lambda c, z=hem: c.z > z + HEM + 0.3, A.pad_seam(arm, sh, s), SEAM_W, 0.12, PIPING)
        for dz, ph in FOLDS:
            zf_ = hem + dz
            A.press(arm, lambda c, z=hem: z + 0.5 < c.z < z + 3.2,
                    lambda co, zf_=zf_, ph=ph: co.z - zf_ - 0.22 * math.sin(2.4 * co.x + ph), FOLD_W, FOLD_D)
        A.tidy(arm)
        put(mesh(U, f'upper_arm_{side_}', cut(arm, lambda c, z=el.z: c.z > z - 0.5), suit[:2]), Sj)
        put(mesh(U, f'forearm_{side_}', cut(arm, lambda c, z=el.z: c.z < z + 0.5), suit[:2]), Ej)
        arm.free()
        put(mesh(U, f'elbow_{side_}', field(U, 'grenadier_elbow_' + side_, [A.ell(el, (0.9, 0.9, 0.9))]),
                 [M['suit']]), Ej)
        glove = sleeve_fist(U, wr, s) if side_ in fist else field(U, 'grenadier_glove_' + side_, A.glove_elems(wr, s))
        put(mesh(U, f'glove_{side_}', glove, [M['glove']]), Wj)
        hub = YOKE_HUB[side_]
        el_a = el + o * ARM_FRAME[1]
        wr_a = wr + o * ARM_FRAME[3 if side_ in fist else 2] + Vector((0, 0, 0.6))
        put(fdisc(f'shoulder_hub_{side_}', hub, (0, 1, 0), 0.85, 0.6, M['frame'], B, segs=20), Sj)
        put(fdisc(f'shoulder_cap_{side_}', hub + o * 0.33, (0, 1, 0), 0.46, 0.18, M['edge'], B, segs=16, rim=0.05),
            Sj)
        put(fbar(f'upper_strut_{side_}', hub, el_a, 0.85, 0.6, M['frame'], B, across=(1, 0, 0), bevel=0.12), Sj)
        put(frod(f'upper_piston_{side_}', hub + Vector((-0.5, -s * 0.05, -0.9)), el_a + Vector((-0.45, 0, 1.0)),
                 0.24, M['edge'], B, segs=12, rim=0.06), Sj)
        put(fdisc(f'elbow_act_{side_}', el_a, (0, 1, 0), 0.8, 0.6, M['frame'], B, segs=20), Ej)
        put(fdisc(f'elbow_cap_{side_}', el_a + o * 0.32, (0, 1, 0), 0.42, 0.14, M['edge'], B, segs=16, rim=0.04),
            Ej)
        put(fbar(f'fore_strut_{side_}', el_a, wr_a, 0.75, 0.5, M['frame'], B, across=(1, 0, 0), bevel=0.12), Ej)
        put(fdisc(f'wrist_cuff_{side_}', wr + Vector((0, 0, 0.55)), (0, 0, 1), 0.98, 0.6, M['frame'], B, segs=24),
            Ej)
        put(fdisc(f'wrist_lug_{side_}', wr_a + Vector((0, 0, -0.1)), (0, 1, 0), 0.42, 0.5, M['frame'], B, segs=16,
                  rim=0.06), Ej)

    # -- the power pack (the Agent's), its hose to the lowered head's socket
    A.power_pack(sk, MA, put)
    for o in [o for o in out if o.name.startswith(('helmet_hose', 'hose_collar', 'terminal_r'))]:
        out.remove(o)
        data = o.data
        bpy.data.objects.remove(o, do_unlink=True)
        bpy.data.meshes.remove(data)
    x, w_, d, z0, z1 = PACK
    plug, hout = Vector(HOSE_PLUG), Vector(HOSE_OUT)
    (x0, y0), (rr, rib, pitch) = HOSE_FOOT, HOSE_RIBS
    pts = [Vector((x0, y0, z1 + 0.3)), Vector((x0 - 0.05, y0, z1 + 1.2)), plug + hout * 1.45, plug + hout * 0.5, plug]
    put(guard_laser.hose(U, 'helmet_hose', pts, M, r=rr, rib=rib, pitch=pitch), 'chest')
    put(fdisc('hose_collar', (x0, y0, z1 + 0.2), (0, 0, 1), 0.45, 0.4, M['edge'], B, segs=16, rim=0.06), 'chest')

    # -- a pouch on the front of each thigh, a flap over its top
    thigh_pouches(sk, M, put)

    A.crease(out, B)
    torso.free()
    if stance:
        views_stance(sk)
        out += posed(sk, M)
    return out


def collar(M, B):
    """The Agent's collar ring (agent_body.ring) open in front: COLLAR_OPEN degrees each side of the middle taken
    out, each end closed flat."""
    o = A.ring('collar', COLLAR, 1.25, 1.9, 0.6, M['frame'], B, tilt=7.0)
    k = 1.0 / S.s_(1.0)
    c = Vector(COLLAR)
    bm = bmesh.new()
    bm.from_mesh(o.data)
    kill = [v for v in bm.verts if abs(math.degrees(math.atan2(v.co.y * k - c.y, v.co.x * k - c.x))) < COLLAR_OPEN]
    bmesh.ops.delete(bm, geom=kill, context='VERTS')
    caps = bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0)['faces']
    for f in caps:
        f.smooth = False
        f.material_index = 0
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(o.data)
    bm.free()
    return o


def A_lathe(profile, base_, ax):
    """agent_head.lathe (a solid of revolution with crisp creases), its profile's t along `ax` from `base_`."""
    from kit.components import agent_head
    return agent_head.lathe(profile, base_, ax, segs=20)


def thigh_pouches(sk, M, put):
    """On each thigh's front, THIGH_POUCH[1] degrees round toward the outside (the front view's pouches at |y|
    2.75-3.9, z 20.0-22.4; the right view's in front of the thigh), on hip_*: a webbing box with a flap over its
    top."""
    t, ang, (wa, la, da) = THIGH_POUCH
    from kit.components import syndicate_legs as L
    U = sk.u
    for side_, s in S.SIDES:
        hip, knee = _rest(sk, f'hip_{side_}'), _rest(sk, f'knee_{side_}')
        td = (knee - hip).normalized()
        c = lerp(hip, knee, t)
        r = (L.THIGH_R[0] + (L.THIGH_R[1] - L.THIGH_R[0]) * t) * K
        a = math.radians(ang)
        rad = Vector((math.cos(a), s * math.sin(a), 0.0))
        rad = (rad - td * rad.dot(td)).normalized()
        tan = (-td).cross(rad).normalized()
        R = Matrix((rad, tan, -td)).transposed()          # x out from the thigh, y across, z up the thigh
        pc = c + rad * (r + da / 2 - 0.05)
        put(geo.rbox(f'thigh_pouch_{side_}', U.p(pc), (U.s(da), U.s(wa), U.s(la)), M['grenadier_body_strap'], bevel=U.s(0.18),
                     rot=R), f'hip_{side_}')
        fc = pc + rad * (da / 2 + 0.06) - td * (la / 2 - 0.4)
        put(geo.rbox(f'thigh_pouch_flap_{side_}', U.p(fc), (U.s(0.14), U.s(wa * 0.96), U.s(0.78)), M['grenadier_body_strap'],
                     bevel=U.s(0.06), rot=R), f'hip_{side_}')


def posed(sk, M):
    """Each yoke's leg, a flat bar from its knuckle to the shoulder hub's middle, built where the current pose puts
    them and hung on the chest (the Agent's, without its arm cable). Returns them."""
    objs = []
    for side_, s in S.SIDES:
        a = A.at(sk, 'chest', YOKE_CORNER[side_] + Vector((0, -s * 0.15, -0.1)))
        b = A.at(sk, f'shoulder_{side_}', YOKE_HUB[side_])
        objs.append(fbar(f'yoke_leg_{side_}', a, b, YOKE_W, YOKE_T, M['frame'], M['bright'], across=(0, 1, 0),
                         bevel=0.08))
    A.crease(objs, M['bright'])
    for o in objs:
        sk.attach_posed(o, 'chest')
    return objs


def views_stance(sk):
    """The approved views' stance: the legs' idle stance (kit), each arm hanging a little out and forward."""
    S.idle_stance(sk)
    for side_, s in S.SIDES:
        sk.turn(f'shoulder_{side_}', (1, 0, 0), s * ARM_OUT)
        sk.turn(f'shoulder_{side_}', (0, 1, 0), -ARM_FWD)


def launcher_frame(sk):
    """grenadier_launcher.launcher()'s frame in the current pose (base su, the model's frame: the root at the
    origin): its ELBOW at the right elbow joint, X along the forearm to the wrist, Z up (on_forearm)."""
    from kit.components import grenadier_launcher as GL
    inv = sk.part.matrix_world.inverted()
    el = sk.u.base(inv @ sk.world('elbow_r'))
    wr = sk.u.base(inv @ sk.world('wrist_r'))
    return GL.on_forearm(el, wr)


def _profile(bm):
    """Prints the trunk's extents at each height (su) and how deep inside the hips the legs' thigh balls lie."""
    hit = surface(bm)
    for z in (22.6, 23.0, 24.3, 25.6, 26.5, 27.5, 28.5, 29.5, 30.5, 31.5, 32.5, 33.5, 34.5, 35.5, 36.2):
        f = hit((9.0, 0.0, z), (-1, 0, 0))[0]
        b = hit((-9.0, 0.0, z), (1, 0, 0))[0]
        l = hit((0.3, 9.0, z), (0, -1, 0))[0]
        print(f'z {z:5.1f}  front {f.x if f else 0:5.2f}  back {b.x if b else 0:5.2f}  half-width {l.y if l else 0:5.2f}')
    from mathutils.bvhtree import BVHTree
    tree = BVHTree.FromBMesh(bm)
    for side_, (c, r) in hip_ball(K).items():
        c = Vector(c)
        least = min((tree.find_nearest(c + Vector((math.cos(a) * math.cos(e), math.sin(a) * math.cos(e),
                                                   math.sin(e))) * r)[3]
                     for a in (i * math.pi / 8 for i in range(16)) for e in (0.0, 0.4, 0.8, 1.2)
                     if (c.z + math.sin(e) * r) > SEAM), default=0.0)
        print(f'hip ball {side_}: least distance from the hips\' skin {least:.2f}')
