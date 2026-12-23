"""The Syndicate Guard's body (component): from the crotch up, without the head. The Agent's body (`agent_body`) is
the starting point: what the two share is imported from it, what the Guard's views draw differently is built here.

Shared with the Agent (agent_body, imported, not copied): the sleeves' and forearms' fields (`arm_elems`), the open
left glove (`glove_elems`), the paint and shading helpers (`in_belt`, `round_angle`, `tidy`, `crease`, `fit_arms`,
`at`), the belt's and the pouches' heights (BELT, BELT_T, POUCH), the sleeve's hem (SLEEVE, HEM), the hip belt's
places (HIP_ACT_Y, HIP_REAR_Y, HIP_FRAME) and the waist's cuts. The Agent builds its pouches, hip belt, spine column
and arm exoskeleton inline in its build(), so those are its code repeated here with the Guard's places: the four
pouches; the rigid hip belt joining the legs' frames (its front bar 0.2 further forward over the Guard's deeper
thighs); the 13-segment spine column; the hubs, struts, pistons and elbow actuators (further out: the hubs at
|y| 6.4). The legs (`syndicate_legs` at k 1.05), the head (`guard_head`) and the laser (`guard_laser`) are components
of their own.

Built new for the Guard (the views, the brief: briefs/guard.md):
- The chest plate in two faceted parts (the kit's `chest_plate`, as the views draw it): the upper plate, its top a
  shallow V (z 35.0 at its corners, 34.15 in the middle) under the player-colour upper chest, two flat facets meeting
  at a ridge down its middle (falling back 0.55 to the edges), its foot a V (31.55 at the corners, 30.55 in the
  middle); a gap; the belly plate, its top the same V 0.45 lower, its foot flat at 27.2. Plate steel, every edge a
  worn `bright` chamfer (the ridge too).
- The armour of the upper arms in the player colour: a domed pauldron over each shoulder (the front view: |y| 3.9 to
  6.0, its top 37.1, its foot 33.9 outside to 34.5 inside, so tilted 16 degrees outward; the side views 3.8 su long;
  the top view's domes) and a rerebrace round the upper arm under it (the front view |y| 4.3 to 6.0; the side views
  x -1.7 to 1.0; its foot at z 29.9). Smooth shells; round the pauldron's foot a rim strip and round the rerebrace a
  band at 0.48 of its length and one at its foot, each 0.5 wide and 0.07 proud, `edge` steel with `bright` chamfers
  (RIM_STRIP, REREBRACE_BANDS, `dome_rim`, `oval_band`: without them the two read as one smooth player-colour tube,
  the Fable review). The sleeve under them the player colour down to the hem, the forearms black (the brief).
- The straps over the shoulders from the pack's top to the upper plate's top corners, a buckle on each (front view
  |y| 2.2 to 3.1, the buckle z 36.0 to 36.8; the top view's buckles over the shoulders); no cross strap, no vest.
- The big pack, as wide as the back view (the user's note: the top view draws it too wide), twice as thick as at
  first (GU-P3, below): its case 4.7 su across (|y| 2.35), x -7.855 to -2.555 (5.3 deep), z 28.3 to 35.6, a lid
  and a base of the frame's steel; on each side a framed panel, a ledge and a step (below), and at the back a housing
  (|y| 2.35 to 3.45, z 30.0 to 35.55) round an amber cell (|y| 2.9, z 31.3 to 34.6) that shows from behind and,
  through a window in the housing's side, from the side (the side views' tall amber windows); the back slot (z 32.3
  to 34.4); two hangers from its lid to the yoke; on its top's back half a raised plate with the top view's three
  lamps (LAMP: a round one each side at |y| 1.37, a slot between; small, amber, each with a core plate and a dim
  ring); the hose (guard_laser.hose, ribbed as the laser's, r 0.32) from its top right up in front of the yoke's
  bar and arcing back over it (HOSE_ARC: its back -3.65 at z 37.0, -3.74 at 37.2; the side views -3.7 to -3.9)
  into the hood's drape (HOSE_PLUG, leaving it back and down: HOSE_OUT).
- The yoke: a round steel bar across the back over the pack (z 36.4, the back view), turning forward at each corner
  along the shoulder's outside to a knuckle over the shoulder hub (the side views' bar to the hub, the top view's
  U), and down into the hub (posed: `posed`).
- The right forearm made for the laser, which straps on there (guard_laser: the forearm enters its socket from
  behind, the hand inside the receiver): the fore strut a 0.8 su stub from the elbow actuator, ending before the
  socket's rear edge; no wrist cuff or lug (they would come through the socket's walls); the forearm slimmer (0.78,
  its bulk 0.9: it fits the socket's 1.08 x 1.3 opening); the glove a plain closed fist (`fist_elems`: the Agent's
  `fist_glove` is shaped round the pick's haft), inside the receiver.
- The trunk a tenth broader across the chest and shoulders than the Agent's (the views; the waist the same), the
  chest's sides filled under the plate's edges; the hips over the Guard's thigh balls (hip_ball(1.05)).

Look: the views the user approved on 2026-12-18 (scratch views/guard/body_final), drawn to match the Agent's: they
share its frame pixel for pixel (their legs overlay the Agent's at IoU 0.93-0.96), so the Agent's mapping holds
(31.8 px per su; the Guard's figure is 41.7 su to the hood). The user's notes: the body follows the front, side and
back views as the Agent's; the right view's hood (the head's); the green lens on his right goggle (the head's); the
side views' springs (the legs'); no amber on the shoulder uprights (the front view's are wrong: amber only in the
pack's side cells and its back slot); the pack as wide as the back view (the top view draws it too wide, with three
lamps on top). The top view tips the figure and is no plan view: it gives the pauldrons' domes, the straps'
buckles, the yoke's U and the plates' V in plan.

Measures (su; the Syndicate skeleton at the Guard's k 1.05: the shoulders 4.2 from the middle, the elbows 29.2, the
wrists 24.1), model against view: across the struts' hubs 6.83 each side at z 35.5 (6.76), the upper struts 6.5
at 32 (6.35), the elbow actuators 6.4 at 30 (6.38), the gloves 5.7 at 24 (5.66); in profile the plate's front 4.0 to
4.08 at z 31-34 (3.94 to 4.07), the pack's back -7.82 to -7.85 (GU-P3: right view -7.79 to -7.85, left -7.79 to -7.85),
its top 35.6; the head
round the hood within 0.1 (guard_head). Views' stance: the legs' idle stance, each arm 1 degree out and 3 forward.

The thicker pack (GU-P3; the views the user approved on 2026-12-23: art/approved/guard/views/GU-P3-pack, right,
left2, top2, back, in the body views' frame: below z 27 they overlay the old views at IoU 0.99). Only the case's depth
changed: its front face stays at -2.555 and its back face moved 2.35 back, the side views' move (their back edge
2.29 and 2.40 further back, z 28.5-35.5; their case front unchanged at -2.52), so the case is 5.3 deep, 1.8 times
the 2.95 before, where the brief says twice (5.9: its back would stand 0.6 behind both side views). The cells,
their housings and windows and the back slot moved back with the back face (both side views draw the amber window
at the back of the side, the back view the cells beside the slot); the top lamps stay in the middle of the top's
back half (-6.46; the top view: 0.67 of the way from the yoke's bar back to the edge, -6.47 on the model); the
straps' start, the hood's hose and the laser's hoses stay at the front (the hoses enter the case's right side at
its foot, 0.65-0.95 behind its front face, as before). Kept as built where the new views differ: the top view puts
the cell housings' tops at the front corners (the side and back views at the back); it draws the case 1.5 su deeper
behind the yoke's bar than the side views, as the old top view did (its own change, 2.47, agrees with the side
views'); the side views draw the case 0.6 higher at its top and 0.2 lower at its foot (kept: the brief and the
views' prompts, no taller).
The deeper case's sides (the Opus review, F1 and F3), as both side views draw them, at one place on both sides (the
views' mean), `frame` steel with `bright` chamfers: a framed inset panel (SIDE_PANEL: its outer edge x -5.3..-3.3,
z 32.3..34.6, the frame 0.3 wide and 0.08 proud round the case's face; the 2.0 x 2.3 the views' whole panel, so it
stays 0.2 clear of the ledge as they draw), the ledge under it (SIDE_LEDGE: x -5.6..-3.4, z 31.6..32.1, 0.25
proud) and the step along the side (SIDE_STEP: z 30.9..31.4, 0.1 proud, from the housing's front, x -5.97, to
-2.75 in the case's front chamfer; 0.69 su over the right side's upper laser hose). The views' riveted lower plate
and its rivets (about 0.35 su) are left out. At the top back of each side the housing's cap rises to CAP_TOP (35.55;
its foot stays on the cell's top, 34.6, so no gap opens over the window) and holds the views' amber lamp in its
outer face: a lens 1.3 x 0.45 su (SIDE_LAMP, x -7.5..-6.2, z 35.0..35.45, kept on the cap's flat face) on an
`amber_dim` bezel, with a core plate. The top lamps stay where top2 draws them, so from the front (facings 2-6) the
case's top and its lamps show above the helmet (2 px at the 64 set, 3-4 at the 128): no approved image showed it.

Departures from the views: the right forearm (above: the laser's socket takes its strut and cuff; the views draw the
arm bare). The pack's top lamps are the top view's three (the left view draws two glowing terminals, the right one
lamp at its top back corner, none of them alike). The upper sleeve's inner side is the player colour (the back view,
the side views and the brief), where the front view paints a dark strip between the plate and the rerebrace. The
rivets on the plates and the pack (about 0.35 su) are finer than the 0.5 su the 4K target keeps. The yoke: its bar
at 36.4 (the back view 36.3, the front view 37.4) and 0.8 su thick (the views about 0.55): thinner, its back corners
stood out of the outline as lone pixels at 64 px in 9 of the 16 facings; its bar at x -3.7 behind the hose. The hose
rises in front of the bar (x -2.9 at its height, its ribs 0.01 clear of it; the right view draws it at -3.4, where
the bar is; the back view draws the bar over it), then arcs back over it as the side views draw it. The Agent's arm
cable (pack to right elbow) is not built: the laser's two hoses run to the pack's lower right corner on the
assembly's route (guard_laser.HOSE_TO_PACK) with its middle point 0.6 forward and 0.3 in (LASER_HOSE_TO), so they
rise close behind the upper arm: on the kit's route the outer one stood apart as a lone pixel at 64 px in facing 1
(10 of the 10240 frame-and-offset checks; 9 with the point only 0.3 in), on this in none; they touch nothing but the
laser and the pack in any frame. The pouches: the Agent's four, 0.7 deep and 0.1 off the belt (POUCH_D, POUCH_OUT),
their fronts at x 3.12-3.21 (the side views 3.04-3.21; the kit's depth put them at 3.66-3.71: the Fable review). The
left hand hangs 0.4 further out than the kit's (HANG: the assembly passes it to the pose as `hang`): at the kit's
the glove was 0.2 into the hip rail at the idle and 0.4 into the outer pouch in the run; now no part of the left
hand touches the belt, the pouches or the hip belt in any frame.

Finish (HELPER_RULES.md > Syndicate finish): the steel parts are the legs' finished shapes (flat faces, the chamfers
in `bright`); the plates' facets flat, their chamfers and the ridge `bright`; the pack's cells each an amber cylinder
with a hot core plate (#ffc85e, `guard_body_cell_core`) and `amber_dim` bands, the back slot a core plate; the team
colour the kit's shared `team`. Close-up (the steel alone, stage light) grey p50 46-56, p95 88-90, p99 125-141; at
64 px the figure's grey median 54 over the 16 facings (51-59), the concept's tile 59. At 64 px (16 facings, the
idle and the run, every one of the 64 sub-pixel offsets) one piece in all 10240; the team colour at least 27 px
(the red 19), the amber at least 1 px in every facing (3 to 8 from the sides and behind).

Posed parts (`posed`, as the Agent's): the yoke's drop from each knuckle into its shoulder hub joins the chest to the
upper arm, so it is built where the pose puts them (the views' stance here; the idle in the unit) and hung on the chest.

Seams: the legs (syndicate_legs at k 1.05): the hips cover the thighs from the crotch (SEAM 22.5) round their balls
(hip_ball(1.05): r 1.81 front to back); the hip belt's side plates on the hip actuators (|y| 3.95). The head
(guard_head): the neck to 37.4 under the `head` joint (0.4, 0, 37.6); the hood's drape comes down over the upper
chest and the shoulders to z 36.3; the hose ends at HOSE_PLUG leaving along HOSE_OUT, the head's socket at it. The
laser (guard_laser, on wrist_r): `laser_frame(sk)` is its frame in the current pose (the wrist's, slid ASSEMBLY_SLIDE
forward); HOLD the brief's idle (the kit's GUARD_HOLD: the forearm level, 26 degrees inward, 4 up, the elbow out at
the side). Checked in the idle and the run: no part of the arm shows through the laser's walls (the forearm shows
only in the socket's mouth, as designed); the fist inside the receiver.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from kit import geo
from kit import syndicate as S
from kit.components import agent_body as A
from kit.components.forms import (cap, cut, ell, field, lerp, mesh, offset_region, paint, slice_plane, surface,
                                  trim)
from kit.components import guard_laser as GL
from kit.components.syndicate_legs import _finished, fbar, fbox, fdisc, frod

K = S.GUARD_K                     # the Guard's build across (1.05)
SUIT, TEAM, WEB = A.SUIT, A.TEAM, A.WEB
SEAM = 22.5                       # the crotch (syndicate_legs.SEAM)
WAIST_CUT, CHEST_CUT = A.WAIST_CUT, A.CHEST_CUT
BELT = A.BELT                     # (25.3, 26.5): the views' belt is the Agent's
BELT_T = A.BELT_T
POUCH = A.POUCH
POUCH_OUT, POUCH_D = 0.1, 0.7      # the pouches' middles off the belt and their depth (the Agent's 0.45, 0.95: the
                                   # Guard's stood 0.5 proud of the side views' 3.04-3.21 and took the left glove)
TEAM_FRONT = 33.3                 # the upper chest is the player colour above this (under the plate's top edge)
TEAM_SIDE = (30.0, 55.0, 122.0)   # and the sides under the arms above z 30.0, from 55 to 122 degrees round
SLEEVE, HEM = A.SLEEVE, A.HEM
ARM_OUT, ARM_FWD = 1.0, 3.0       # the views' stance: each arm turned out and forward (degrees)
HOLD = S.GUARD_HOLD               # the brief's idle: the right forearm level, aimed 26 degrees inward, 4 up
# the free left arm's hang (the kit's HANG, its place 0.4 further out: the Guard's wider hips and belt took the
# glove 0.2 into the hip rail at the idle); the assembly passes it to S.pose_arms as `hang`
HANG = {'l': ((S.HANG['l'][0][0], S.HANG['l'][0][1] + 0.4, S.HANG['l'][0][2]), S.HANG['l'][1]), 'r': S.HANG['r']}
HIP_ACT_Y = A.HIP_ACT_Y
HIP_REAR_Y = A.HIP_REAR_Y
HIP_FRAME = A.HIP_FRAME
HIP_FRONT = (24.6, 25.3, 3.2)     # the front bar (z, x of its back face): the Agent's 3.0 + the deeper thighs' 0.2
SHELF = (25.27, 0.1, 2.5)         # the shelf behind it (z, thickness, back x): over the Guard's thighs (checked)

# the chest plate (y, z outlines, half; the views)
PLATE_TOP = (35.0, 34.15, 3.35)   # the upper plate's top: z at its corners, z in the middle, its half-width
PLATE_FOOT = (31.55, 30.55, 3.3)  # its foot: z at the corners, in the middle, half-width
BELLY_TOP = (31.0, 30.0, 3.05)
BELLY_FOOT = (27.2, 2.75)         # the belly plate's flat foot and its half-width there
PLATE_X = (4.02, 0.55, 0.0)        # the upper plate's ridge (x at z 33; 0.04 back per su up), how far its facets
                                  # fall back at their outer edge (the top view's V)
PLATE_T = (1.2, 1.1)              # the plates' depth, front to back (the side views draw their sides that deep)

# the exoskeleton's upper frame
SH = {side: Vector(S.rest(side, K)['shoulder']) for side, s in S.SIDES}
HUB = {side: Vector((-0.1, s * 6.4, 35.6)) for side, s in S.SIDES}       # the shoulder hubs (views 6.2-6.7)
KNUCKLE = {side: Vector((-0.35, s * 6.3, 36.6)) for side, s in S.SIDES}  # the yoke's corner over each hub
YOKE_X, YOKE_Z, YOKE_R = -3.7, 36.4, 0.4     # the bar across the back
EL_OUT, WR_OUT = 1.45, 0.85       # the elbow actuator's and the fore strut's foot's distance out from the joints

# the pack (x middle, depth, half-width, bottom, top) and its side cells. GU-P3 (the user, 2026-12-23): its front
# face stays at x -2.555 on his back and its back face moves 2.35 back (the side views: their back edge 2.29 and
# 2.40 further back than before), so the case is 5.3 deep (2.95 before); the cells, their housings and the back slot
# move back with the back face; the lamps stay in the middle of the top's back half (the top view); the straps,
# the hose to the hood and the laser's hoses stay at the front.
PACK_FRONT = -2.555                       # the case's front face, on his back (as built)
PACK_D = 5.3                              # the case's depth, front to back
PACK = (PACK_FRONT - PACK_D / 2, PACK_D, 2.35, 28.3, 35.6)
PACK_BACK_MOVE = PACK_D - 2.95            # how far the back face moved back (2.35)
CELL = (-4.45 - PACK_BACK_MOVE, 2.9, 0.5, 31.3, 34.6)     # x, |y|, radius, bottom, top
SLOT = (33.35, 2.1, 0.55)                 # the back slot: middle z, height, width
# the case's sides between the housing and the front (both side views; one place on both sides, the views' mean;
# `frame` steel, `bright` chamfers, each sunk 0.12 into the case, the step 0.15 to sit in the front chamfer):
SIDE_PANEL = (-5.3, -3.3, 32.3, 34.6, 0.3, 0.08)   # the inset panel: x, z of its outer edge, the frame's width, proud
SIDE_LEDGE = (-5.6, -3.4, 31.6, 32.1, 0.25)        # the ledge under it: x, z, proud
SIDE_STEP = (-5.97, -2.75, 30.9, 31.4, 0.1)        # the step along the side (from the housing's front): x, z, proud
# the amber lamp at the top back of each side (both side views): the housing's cap raised to CAP_TOP, a lens in its
# outer face (length along x, height, middle z) on an `amber_dim` bezel, with a core plate
CAP_TOP = 35.55
SIDE_LAMP = (1.3, 0.45, 35.225)

HOSE_PLUG = (-2.72, -0.9, 37.85)   # the hose's end in the hood's drape's back (guard_head's socket at it)
HOSE_OUT = (-0.8, 0.0, -0.6)       # its direction leaving the plug: back and down (the side views' arc)
HOSE_ARC = (-3.45, -0.95, 37.3)    # the arc's back over the yoke's bar (the side views: its back -3.7..-3.9 at 37)
LAMP = (PACK_FRONT - PACK_D * 0.75 + 0.07, 1.37, 1.2)   # the top lamps (the top view): their x (the middle of the
                                   # top's back half, as before: -6.46), the round ones' |y|, the plate's depth
# the laser's hoses on to the pack (guard_laser.HOSE_TO_PACK, the assembly's), their middle point 0.6 forward and
# 0.3 in, toward the hip, so they rise close behind the upper arm: on the kit's route the outer one stood apart as a
# lone pixel at 64 px in facing 1 (10 of the 576 frame-offsets; 9 with the point only 0.3 in, none with this)
LASER_HOSE_TO = [[a, (b[0] + 0.6, b[1] + 0.3, b[2]), c] for a, b, c in GL.HOSE_TO_PACK]

# the arms' armour: the pauldron (its centre from the shoulder joint, y outward; radii; tilt outward, degrees; its
# foot's cut in its own frame) and the rerebrace (front-back and across radii, its middle out and back of the arm)
PAULDRON = ((0.05, 0.5, 0.1), (1.95, 1.4, 2.1), 16.0, -1.0)
REREBRACE = (1.3, 0.9, 0.6, 0.55)
# their steel rim strips (the five views draw the pauldron's edge and the rerebrace's bands): height, how far proud,
# the bright chamfer; the rerebrace's bands (their middles along it from the top, 0..1, besides the one at its foot)
RIM_STRIP = (0.5, 0.07, 0.05)
REREBRACE_BANDS = (0.48,)


# -- the forms ------------------------------------------------------------------------------------------------------

def torso_elems():
    """The Agent's trunk (agent_body.torso_elems) made the Guard's: the chest and the shoulders a tenth broader (the
    views: the shoulders 4.2 from the middle), the hips deeper front to back over the Guard's thigh balls; the waist
    the Agent's (the views draw it the same)."""
    e = [
        ell((0.12, 0, 24.0), (1.85, 2.6, 1.5)),         # the seat
        ell((0.3, 0, 32.3), (2.45, 3.75, 2.9)),         # ribcage
        ell((0.0, 0, 34.7), (2.2, 3.75, 1.45)),         # the shoulder girdle
        ell((0.35, 0, 28.3), (2.05, 3.1, 2.7)),         # waist
        ell((0.3, 0, 25.6), (1.9, 2.8, 1.35)),          # the waist inside the belt
        ell((0.0, 0, 36.1), (1.3, 1.6, 0.8)),           # the base of the neck
        ell((1.45, 0, 33.1), (0.98, 3.0, 1.35)),        # the chest under the plate
    ]
    for s in (1, -1):
        e += [
            ell((-1.2, s * 1.75, 32.8), (1.05, 1.5, 1.9)),                # the shoulder blade
            ell((-0.2, s * 2.45, 35.35), (1.35, 1.75, 0.9), (-s * 18, 0, 0)),   # trapezius
            cap((0.44, s * 2.14, 22.1), (0.25, s * 1.97, 23.6), 1.64),    # the hip, over the thigh
            ell((0.0, s * 1.95, 25.0), (1.85, 1.95, 1.25)),               # round the thigh's ball (hip_ball(K))
            ell((1.25, s * 2.3, 32.9), (1.0, 1.15, 1.5)),                 # the chest's sides, under the plate
        ]
    return e


def paint_torso(c, n):
    if A.in_belt(c):
        return WEB
    ang = A.round_angle(c)
    if c.z > TEAM_FRONT and ang < TEAM_SIDE[2]:
        return TEAM
    if c.z > TEAM_SIDE[0] and TEAM_SIDE[1] < ang < TEAM_SIDE[2]:
        return TEAM
    return SUIT


def fist_elems(wr, s):
    """The right glove closed (the laser's grip, inside its receiver): the cuff, the palm and the fingers curled
    under it, the thumb along the front; narrower than the open glove, so it stays inside the receiver and the
    fins' core."""
    return [
        cap(wr + Vector((0, 0, 0.3)), wr + Vector((0, 0, -0.4)), 0.9),
        ell(wr + Vector((0.1, 0, -1.15)), (0.95, 0.62, 1.0)),
        ell(wr + Vector((0.3, 0, -2.05)), (0.8, 0.6, 0.6)),
        ell(wr + Vector((0.85, -s * 0.05, -1.3)), (0.32, 0.34, 0.7), (0, -12, 0)),
    ]


# -- hard shapes ----------------------------------------------------------------------------------------------------

def faceted(name, outline, front, thick, mat, bright, bevel=0.07):
    """An armour plate: the outline [(y, z), ...] (round the plate, through y = 0 at its top and foot), its front
    face two flat facets meeting at the ridge on y = 0 (`front(y, z)`, linear in |y| and z on each side: x), its
    back `thick` su behind; every edge chamfered `bevel` in `bright`. Wound so the front faces +x."""
    bm = bmesh.new()
    fr = [bm.verts.new(S.p(Vector((front(y, z), y, z)))) for y, z in outline]
    bk = [bm.verts.new(S.p(Vector((front(y, z) - thick, y, z)))) for y, z in outline]
    n = len(outline)
    zero = [i for i, (y, z) in enumerate(outline) if abs(y) < 1e-6]
    a, b = zero[0], zero[1]
    half1 = list(range(a, b + 1))
    half2 = list(range(b, n)) + list(range(0, a + 1))
    for half in (half1, half2):
        bm.faces.new([fr[i] for i in half])
        bm.faces.new([bk[i] for i in reversed(half)])
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((fr[j], fr[i], bk[i], bk[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    res = bmesh.ops.bevel(bm, geom=list(bm.edges), offset=S.s_(bevel), offset_type='OFFSET', segments=1,
                          profile=0.5, affect='EDGES', clamp_overlap=True)
    return _finished(name, bm, mat, bright, res['faces'])


def dome(centre, radii, tilt, cut_z, segs=32, rings=18):
    """The pauldron: the top of an ellipsoid (`radii` su about `centre`, turned `tilt` degrees about x, its top
    leaning toward +y for a positive tilt) above the plane z' = cut_z (its own frame, su), closed by a flat foot. A
    BMesh in base su."""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=1.0)
    bmesh.ops.scale(bm, vec=Vector(radii), verts=bm.verts)
    geom = list(bm.verts) + list(bm.edges) + list(bm.faces)
    bmesh.ops.bisect_plane(bm, geom=geom, dist=1e-6, plane_co=(0, 0, cut_z), plane_no=(0, 0, 1), clear_inner=True)
    edges = [e for e in bm.edges if e.is_boundary]
    bmesh.ops.holes_fill(bm, edges=edges, sides=0)
    R = Matrix.Rotation(math.radians(-tilt), 4, 'X')          # +tilt: the top leans toward +y
    bmesh.ops.transform(bm, matrix=Matrix.Translation(Vector(centre)) @ R, verts=bm.verts)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    _sharp_caps(bm)
    return bm


def oval_tube(a, b, rx, ry, out, back, rim=0.12, rim_h=0.3, segs=28, rings=8, taper=0.92):
    """The rerebrace: an oval shell round the line a (top) - b (foot) (su), rx front to back and ry across, its
    middle `out` su outward and `back` su behind the line, narrowing to `taper` at the foot; a rim at the foot
    standing `rim` su proud over `rim_h`; closed at both ends (the top tucks under the pauldron). A BMesh in base
    su."""
    a, b = Vector(a), Vector(b)
    d = (a - b).normalized()
    side = Vector((0.0, math.copysign(1.0, a.y), 0.0))
    yv = (side - d * side.dot(d)).normalized()             # outward, across the arm
    xv = yv.cross(d).normalized()                          # forward
    if xv.x < 0:
        xv = -xv
    t_rim = 1.0 - rim_h / (a - b).length
    prof = [(t_rim * i / rings, 0.0) for i in range(rings + 1)] + [(t_rim + 1e-3, rim), (1.0, rim)]
    bm = bmesh.new()
    rows = []
    for t, lift in prof:
        k = 1.0 + (taper - 1.0) * t
        c = a.lerp(b, t) + yv * out - xv * back
        rows.append([bm.verts.new(c + xv * math.cos(th) * (rx * k + lift) + yv * math.sin(th) * (ry * k + lift))
                     for th in (2 * math.pi * i / segs for i in range(segs))])
    for r0, r1 in zip(rows, rows[1:]):
        for i in range(segs):
            j = (i + 1) % segs
            bm.faces.new((r0[i], r0[j], r1[j], r1[i]))
    bm.faces.new(rows[0])
    bm.faces.new(list(reversed(rows[-1])))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for e in bm.edges:                     # the rim's step sharp
        if len(e.link_faces) == 2 and abs(e.link_faces[0].normal.dot(e.link_faces[1].normal)) < 0.7:
            e.smooth = False
    _sharp_caps(bm)
    return bm


def _strip(rings, sec, segs):
    """A closed strip round a loop: `rings(a, v, th)` the point at radial offset a, level v and angle th (su);
    `sec` the strip's section [(a, v, slot), ...] (a closed loop; each segment's faces in the slot of its first
    point). Its corners sharp. A BMesh in base su."""
    bm = bmesh.new()
    cols = [[bm.verts.new(rings(a, v, 2 * math.pi * k / segs)) for a, v, _ in sec] for k in range(segs)]
    m = len(sec)
    for k in range(segs):
        k2 = (k + 1) % segs
        for j in range(m):
            j2 = (j + 1) % m
            f = bm.faces.new((cols[k][j], cols[k2][j], cols[k2][j2], cols[k][j2]))
            f.material_index = sec[j][2]
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for e in bm.edges:
        if len(e.link_faces) == 2 and e.link_faces[0].normal.dot(e.link_faces[1].normal) < 0.8:
            e.smooth = False
    return bm


def _strip_section(v0, v1, proud, ch):
    """A rim strip's section from level v0 to v1: sunk 0.06 under the shell, `proud` over it, its two outer edges
    chamfered `ch` (slot 1, the bright wear), its face slot 0."""
    return [(-0.06, v0, 0), (proud - ch, v0, 1), (proud, v0 + ch, 0), (proud, v1 - ch, 1), (proud - ch, v1, 0),
            (-0.06, v1, 0)]


def dome_rim(centre, radii, tilt, cut_z, segs=48):
    """The pauldron's foot rim: a steel strip RIM_STRIP tall round the dome over its cut, following its surface
    (`dome`'s frame and placing). A BMesh in base su."""
    h, proud, ch = RIM_STRIP
    rx, ry, rz = radii
    M = Matrix.Translation(Vector(centre)) @ Matrix.Rotation(math.radians(-tilt), 4, 'X')

    def rings(a, z, th):
        f = math.sqrt(max(0.0, 1.0 - (z / rz) ** 2))
        p = Vector((rx * f * math.cos(th), ry * f * math.sin(th), z))
        n = Vector((p.x / rx ** 2, p.y / ry ** 2, p.z / rz ** 2)).normalized()
        return M @ (p + n * a)
    return _strip(rings, _strip_section(cut_z - 0.02, cut_z + h, proud, ch), segs)


def oval_band(a, b, rx, ry, out, back, t0, t1, taper=0.92, proud=None, segs=28, hits=()):
    """A steel band round the rerebrace (`oval_tube`'s shell, the same frame) from t0 to t1 along it (0 its top,
    1 its foot), RIM_STRIP proud and chamfered: round the outermost of the surfaces `hits` (ray casters: the
    rerebrace and the sleeve, which bulges past it at the front), else round the shell. A BMesh in base su."""
    _, pr, ch = RIM_STRIP
    pr = pr if proud is None else proud
    a, b = Vector(a), Vector(b)
    d = (a - b).normalized()
    side = Vector((0.0, math.copysign(1.0, a.y), 0.0))
    yv = (side - d * side.dot(d)).normalized()
    xv = yv.cross(d).normalized()
    if xv.x < 0:
        xv = -xv
    L = (a - b).length

    def rings(off, t, th):
        k = 1.0 + (taper - 1.0) * t
        c = a.lerp(b, t) + yv * out - xv * back
        q = c + xv * math.cos(th) * rx * k + yv * math.sin(th) * ry * k
        dv = (q - c).normalized()
        best = None
        for hit in hits:
            p, _ = hit(c + dv * 8.0, -dv)
            if p is not None and (best is None or (p - c).length > (best - c).length):
                best = p
        return (best if best is not None and (best - c).length > (q - c).length else q) + dv * off
    c = ch / L                          # the chamfer along it, in t
    return _strip(rings, [(-0.06, t0, 0), (pr - ch, t0, 1), (pr, t0 + c, 0), (pr, t1 - c, 1), (pr - ch, t1, 0),
                          (-0.06, t1, 0)], segs)


def _sharp_caps(bm):
    """The edges round the flat end faces (more than 4 sides) sharp, so the smooth shell keeps a crisp rim."""
    for f in bm.faces:
        if len(f.verts) > 4:
            for e in f.edges:
                e.smooth = False


# -- the build ------------------------------------------------------------------------------------------------------

def materials():
    """The body's own: the hot core of the pack's amber cells (the Syndicate finish: a core plate in #ffc85e)."""
    return {'guard_body_cell_core': geo.light_material('guard_body_cell_core', '#ffc85e')}


def _rest(sk, j):
    return sk.u.base(sk.rest[j])


def build(sk, M, fist=('r',), laser_arm=True, stance=True):
    """The body on the Syndicate skeleton `sk` (rest pose): every mesh hung on its joint; returns them. `fist`: the
    sides whose glove is closed (the laser's grip: 'r'); `laser_arm`: the right forearm made for the laser (no fore
    strut past the actuator, no wrist cuff); `stance`: pose the views' stance afterwards and build the posed parts
    (`posed`); without it the caller poses and calls `posed` itself (the unit: after the idle)."""
    U = sk.u
    B = M['bright']
    out = []
    A.fit_arms(sk, K)

    def put(o, joint):
        sk.attach(o, joint)
        out.append(o)
        return o

    suit = [M['suit'], M['team'], M['web']]

    # -- the jumpsuit's trunk and the belt
    torso = field(U, 'guard_torso', torso_elems())
    trim(torso, (0, 0, SEAM), (0, 0, -1))
    for z in (BELT[0], BELT[1], TEAM_FRONT, TEAM_SIDE[0]):
        slice_plane(torso, (0, 0, z), (0, 0, 1))
    for s in (1, -1):
        for ang in TEAM_SIDE[1:]:
            a = math.radians(ang)
            slice_plane(torso, (0.1, 0, 0), (s * math.sin(a), -math.cos(a), 0.0),
                        lambda c, s=s: s * c.y > 0.3 and c.z > TEAM_SIDE[0] - 0.3)
    paint(torso, paint_torso)
    offset_region(torso, [f for f in torso.faces if A.in_belt(f.calc_center_median())], BELT_T)
    A.tidy(torso)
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

    put(S.rod('neck', (0.3, 0, 35.6), (0.36, 0, 37.4), 1.05, M['suit'], segs=16), 'neck')

    # -- the chest plate: the upper plate and the belly plate, each two facets meeting at a ridge
    put(chest_plate('chest_plate', M, upper=True), 'chest')
    put(chest_plate('belly_plate', M, upper=False), 'spine')

    # -- the straps: from the pack's top over the shoulders to the upper plate's top corners, a buckle on each
    for side, s in S.SIDES:
        y = s * 2.65
        pts = [Vector((PACK_FRONT - 0.875, s * 2.05, PACK[4] - 0.1)), back(y * 0.95, 35.6, 0.2)]
        pts += [top(x, y, 0.2) for x in (-1.2, -0.2, 0.8)]
        pts += [front(y, 35.9, 0.25), Vector((PLATE_X[0] - PLATE_X[1] * 0.8 - 0.2, s * 2.7, PLATE_TOP[0] - 0.2))]
        pts = [q for q in pts if q is not None]
        put(S.band(f'strap_{side}', pts, 0.95, 0.3, M['web'], up=(0, 1, 0)), 'chest')
        tq = top(0.35, y, 0.0)
        if tq is not None:      # the buckle on top of the shoulder (the top view; the front view's at 36.0-36.8)
            nrm = Vector((0.45, 0.0, 1.0)).normalized()
            rot = Matrix((Vector((0, 1, 0)).cross(nrm).normalized(), Vector((0, 1, 0)), nrm)).transposed()
            put(fbox(f'strap_buckle_{side}', tq + nrm * 0.32, (0.75, 1.15, 0.18), M['frame'], B, 0.05, rot=rot,
                     segs=1), 'chest')

    # -- the belt's pouches (the Agent's: two each side of the middle, the outer pair turned with the belt)
    for y, w in ((1.55, 1.2), (2.85, 0.95)):
        for s in (1, -1):
            zc, h = sum(POUCH) / 2, POUCH[1] - POUCH[0]
            p = front(s * y, zc, 0.0)
            if p is None:
                continue
            n = Vector((p.x - 0.15, p.y * 0.55, 0.0)).normalized() if y > 2 else Vector((1, 0, 0))
            c = p + n * (BELT_T + POUCH_OUT)
            rot = Matrix.Rotation(math.atan2(n.y, n.x), 3, 'Z')
            nm = f"{'l' if s > 0 else 'r'}_{'in' if y < 2 else 'out'}"
            put(geo.rbox(f'pouch_{nm}', S.p(c), (S.s_(POUCH_D), S.s_(w), S.s_(h)), M['web'], bevel=S.s_(0.2),
                         rot=rot), 'pelvis')
            put(geo.rbox(f'pouch_flap_{nm}', S.p(c + n * (POUCH_D / 2 - 0.05) + Vector((0, 0, h / 2 - 0.4))),
                         (S.s_(0.2), S.s_(w * 0.95), S.s_(0.75)), M['web'], bevel=S.s_(0.08), rot=rot), 'pelvis')

    # -- the rigid hip belt (the Agent's; its front bar and shelf moved forward for the Guard's thighs)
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

    # -- the spine column (the Agent's), up behind the pack
    for i in range(13):
        z = 23.2 + i * 1.0
        b = back(0.0, z, 0.0)
        x = (b.x if b is not None else -1.75) - 0.3
        if z < HIP_FRAME[1] + 0.4:
            x = min(x, xb - 0.55)
        joint = 'pelvis' if z < 26.5 else 'spine' if z < 30.0 else 'chest'
        put(fbox(f'vertebra{i}', (x, 0, z), (1.1, 1.55 if i % 2 else 1.2, 0.6), M['frame'], B, 0.1, segs=1), joint)

    # -- the yoke: a round bar across the back over the pack, turning forward along each shoulder's outside to a
    # knuckle over the hub (its drop into the hub is posed)
    yz = YOKE_Z
    pts = [KNUCKLE['r'], Vector((-1.4, -6.3, yz)), Vector((-2.6, -6.1, yz)), Vector((YOKE_X, -5.2, yz)),
           Vector((YOKE_X, -3.6, yz)), Vector((YOKE_X, 0.0, yz)), Vector((YOKE_X, 3.6, yz)),
           Vector((YOKE_X, 5.2, yz)), Vector((-2.6, 6.1, yz)), Vector((-1.4, 6.3, yz)), KNUCKLE['l']]
    put(S.cable('yoke', pts, YOKE_R, M['frame'], segs=14), 'chest')
    for side, s in S.SIDES:
        put(fdisc(f'yoke_knuckle_{side}', KNUCKLE[side], (0, 1, 0), 0.52, 0.62, M['frame'], B, segs=16), 'chest')

    # -- the arms: the sleeves, the gloves, the armour, the struts
    for side, s in S.SIDES:
        sh, el, wr = (_rest(sk, f'{j}_{side}') for j in ('shoulder', 'elbow', 'wrist'))
        Sj, Ej, Wj = f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}'
        o = Vector((0, s, 0))
        laser = laser_arm and side == 'r'
        elems = A.arm_elems(sh, el, wr, s)
        if laser:                     # the forearm slimmer, to fit the laser's socket (1.08 x 1.3)
            elems[2] = cap(el, wr + Vector((0, 0, 0.3)), 0.78)
            elems[3] = ell(lerp(el, wr, 0.3), (0.9, 0.9, 1.7))
        elems += [ell(sh + Vector((-0.05, s * 0.25, -0.2)), (1.3, 1.3, 1.25))]     # the shoulder under the pauldron
        arm = field(U, 'guard_arm_' + side, elems)
        hem = el.z + SLEEVE
        for z in (hem, hem + HEM):
            slice_plane(arm, (0, 0, z), (0, 0, 1))
        paint(arm, lambda c, n, z=hem: TEAM if c.z > z else SUIT)
        offset_region(arm, [f for f in arm.faces if hem < f.calc_center_median().z < hem + HEM], 0.08)
        A.tidy(arm)
        arm_hit = surface(arm)
        put(mesh(U, f'upper_arm_{side}', cut(arm, lambda c, z=el.z: c.z > z - 0.5), suit[:2]), Sj)
        put(mesh(U, f'forearm_{side}', cut(arm, lambda c, z=el.z: c.z < z + 0.5), suit[:2]), Ej)
        arm.free()
        put(mesh(U, f'elbow_{side}', field(U, 'guard_elbow_' + side, [ell(el, (0.9, 0.9, 0.9))]), [M['suit']]), Ej)
        gl = fist_elems(wr, s) if side in fist else A.glove_elems(wr, s)
        put(mesh(U, f'glove_{side}', field(U, 'guard_glove_' + side, gl), [M['glove']]), Wj)
        # the armour: the pauldron and the rerebrace, the player colour, hard
        pc = sh + Vector(PAULDRON[0]) * Vector((1, s, 1))
        bm = dome(pc, PAULDRON[1], s * PAULDRON[2], PAULDRON[3])
        put(mesh(U, f'pauldron_{side}', bm, [M['team']]), Sj)
        bm.free()
        bm = dome_rim(pc, PAULDRON[1], s * PAULDRON[2], PAULDRON[3])
        put(mesh(U, f'pauldron_rim_{side}', bm, [M['edge'], B]), Sj)
        bm.free()
        ra, rb = sh + Vector((0, s * 0.15, -0.6)), el + Vector((0, 0, 0.75))
        bm = oval_tube(ra, rb, *REREBRACE, rim=0.0)
        rb_hit = surface(bm)
        put(mesh(U, f'rerebrace_{side}', bm, [M['team']]), Sj)
        bm.free()
        L = (ra - rb).length
        for i, t in enumerate(REREBRACE_BANDS + (1.0 - RIM_STRIP[0] / 2 / L,)):
            h = RIM_STRIP[0] / 2 / L
            bm = oval_band(ra, rb, *REREBRACE, max(0.0, t - h), min(1.0, t + h), hits=(arm_hit, rb_hit))
            put(mesh(U, f'rerebrace_band{i}_{side}', bm, [M['edge'], B]), Sj)
            bm.free()
        # the exoskeleton on the arm (the Agent's parts, further out)
        hub = HUB[side]
        el_a = el + o * EL_OUT
        wr_a = wr + o * WR_OUT + Vector((0, 0, 0.6))
        put(fdisc(f'shoulder_hub_{side}', hub, (0, 1, 0), 0.82, 0.6, M['frame'], B, segs=20), Sj)
        put(fdisc(f'shoulder_cap_{side}', hub + o * 0.33, (0, 1, 0), 0.46, 0.18, M['edge'], B, segs=16, rim=0.05),
            Sj)
        put(fbar(f'upper_strut_{side}', hub, el_a, 0.9, 0.6, M['frame'], B, across=(1, 0, 0), bevel=0.12), Sj)
        put(frod(f'upper_piston_{side}', hub + Vector((-0.55, -s * 0.05, -0.9)), el_a + Vector((-0.5, 0, 1.0)),
                 0.24, M['edge'], B, segs=12, rim=0.06), Sj)
        put(fdisc(f'elbow_act_{side}', el_a, (0, 1, 0), 0.8, 0.6, M['frame'], B, segs=20), Ej)
        put(fdisc(f'elbow_cap_{side}', el_a + o * 0.32, (0, 1, 0), 0.42, 0.14, M['edge'], B, segs=16, rim=0.04),
            Ej)
        if laser:                     # the laser's socket is the forearm's frame: the strut ends at the actuator
            put(fbar(f'fore_strut_{side}', el_a, el_a + (wr_a - el_a).normalized() * 0.8, 0.75, 0.5, M['frame'], B,
                     across=(1, 0, 0), bevel=0.12), Ej)
        else:
            put(fbar(f'fore_strut_{side}', el_a, wr_a, 0.75, 0.5, M['frame'], B, across=(1, 0, 0), bevel=0.12), Ej)
            put(fdisc(f'wrist_cuff_{side}', wr + Vector((0, 0, 0.55)), (0, 0, 1), 1.02, 0.6, M['frame'], B,
                      segs=24), Ej)
            put(fdisc(f'wrist_lug_{side}', wr_a + Vector((0, 0, -0.1)), (0, 1, 0), 0.42, 0.5, M['frame'], B,
                      segs=16, rim=0.06), Ej)

    # -- the pack on the back
    power_pack(sk, M, put)

    torso.free()
    A.crease(out, B)
    if stance:
        views_stance(sk)
        out += posed(sk, M)
    return out


def chest_plate(name, M, upper=True):
    """The upper plate (its top a shallow V, its foot a V) or the belly plate (its top the same V, its foot flat):
    two flat facets meeting at a ridge down the middle, leaning back toward the top."""
    rx, fall, _ = PLATE_X
    if upper:
        zt0, zt1, hw = PLATE_TOP
        zf0, zf1, hwf = PLATE_FOOT
        c = 0.3                                     # the corners cut
        half = [(0.0, zt1), (hw - c, zt0), (hw, zt0 - c), (hwf, zf0 + c * 0.6), (hwf - c * 0.6, zf0), (0.0, zf1)]

        def ridge(z):
            return rx - 0.04 * (z - 33.0)
    else:
        zt0, zt1, hw = BELLY_TOP
        zf, hwf = BELLY_FOOT
        c = 0.35
        half = [(0.0, zt1), (hw - c * 0.5, zt0), (hw, zt0 - c * 0.5), (hwf, zf + c), (hwf - c, zf), (0.0, zf)]

        def ridge(z):
            return 3.78 - (30.0 - z) * 0.17
    # the outline runs (0, top) -> the +y side -> (0, foot) -> the -y side
    outline = [half[0]] + half[1:-1] + [half[-1]] + [(-y, z) for y, z in reversed(half[1:-1])]
    hwm = max(abs(y) for y, _ in outline)
    return faceted(name, outline, lambda y, z: ridge(z) - fall * abs(y) / hwm, PLATE_T[0 if upper else 1],
                   M['plate'], M['bright'])


def power_pack(sk, M, put):
    """The big pack (the back view): a dark steel case on the upper back, a lid and a base of the frame's steel; on
    each side a housing round an amber cell (its hot core along its outer back, a dim band at each end), open behind
    and through a window in its side; the amber slot in its back with a hot core plate; two hangers from the lid to
    the yoke; two terminals on top; the hose from its top right up to the hood's back."""
    B = M['bright']
    x, dep, hw, z0, z1 = PACK
    xb, xf = x - dep / 2, x + dep / 2
    put(fbox('pack', (x, 0, (z0 + z1) / 2), (dep, 2 * hw, z1 - z0 - 0.6), M['steel'], B, 0.3, segs=1), 'chest')
    put(fbox('pack_lid', (x, 0, z1 - 0.2), (dep + 0.2, 2 * hw + 0.2, 0.45), M['frame'], B, 0.15, segs=1), 'chest')
    put(fbox('pack_base', (x, 0, z0 + 0.2), (dep + 0.15, 2 * hw + 0.15, 0.45), M['frame'], B, 0.15, segs=1), 'chest')
    cx, cy, cr, c0, c1 = CELL
    for side, s in S.SIDES:
        y = s * cy
        # the housing: a cap over the cell and a block under it, joined by a bar at the front and one behind
        # its cap from the cell's top up to CAP_TOP, the side lamp in its outer face (both side views)
        put(fbox(f'cell_housing_top_{side}', (cx, s * (hw + 0.55), (c1 + CAP_TOP) / 2), (1.7, 1.1, CAP_TOP - c1),
                 M['frame'], B, 0.06, segs=1), 'chest')
        side_lamp(side, s, cx - 0.05, s * (hw + 1.1), M, put)
        put(fbox(f'cell_housing_foot_{side}', (cx, s * (hw + 0.55), 30.65), (1.7, 1.1, 1.3), M['steel'], B, 0.15,
                 segs=1), 'chest')
        put(fbox(f'cell_housing_front_{side}', (cx + 0.7, s * (hw + 0.55), (c0 + c1) / 2), (0.3, 1.1, c1 - c0 + 0.1),
                 M['frame'], B, 0.08, segs=1), 'chest')
        put(S.rod(f'cell_{side}', (cx - 0.15, y, c0), (cx - 0.15, y, c1), cr, M['amber'], segs=16), 'chest')
        o = Vector((-0.2, s * 0.22, 0.0))                  # its hot core: toward the back and the outside
        put(S.rod(f'cell_core_{side}', Vector((cx - 0.15, y, c0 + 0.45)) + o, Vector((cx - 0.15, y, c1 - 0.45)) + o,
                  0.3, M['guard_body_cell_core'], segs=12), 'chest')
        for zz, nm in ((c0 + 0.25, 'lo'), (c1 - 0.25, 'hi')):
            put(S.disc(f'cell_band_{side}_{nm}', (cx - 0.15, y, zz), (0, 0, 1), cr + 0.03, 0.25, M['amber_dim']),
                'chest')
        # the window's frame on the housing's side (the side views: x -5.7..-4.3, z 31.0..35.0)
        for dz, nm in ((c0 - 0.15, 'lo'), (c1 + 0.05, 'hi')):
            put(fbox(f'cell_window_{nm}_{side}', (cx - 0.15, s * (hw + 1.12), dz), (1.5, 0.12, 0.2), M['frame'], B,
                     0.04, segs=1), 'chest')
        for dx, nm in ((-0.85, 'b'), (0.55, 'f')):
            put(fbox(f'cell_window_{nm}_{side}', (cx + dx, s * (hw + 1.12), (c0 + c1) / 2), (0.2, 0.12, c1 - c0),
                     M['frame'], B, 0.04, segs=1), 'chest')
        side_panels(side, s, hw, M, put)
    zs, hs, ws = SLOT
    put(geo.rbox('cell_slot', S.p(xb - 0.03, 0, zs), (S.s_(0.14), S.s_(ws), S.s_(hs)), M['amber'],
                 bevel=S.s_(0.04)), 'chest')
    put(geo.rbox('cell_slot_core', S.p(xb - 0.105, 0, zs), (S.s_(0.02), S.s_(ws * 0.46), S.s_(hs - 0.45)),
                 M['guard_body_cell_core']), 'chest')
    put(fbox('cell_slot_rim', (xb + 0.02, 0, zs), (0.1, ws + 0.3, hs + 0.3), M['frame'], B, 0.03, segs=1), 'chest')
    for side, s in S.SIDES:        # the hangers from the lid up to the yoke's bar
        put(fbar(f'pack_hanger_{side}', (YOKE_X, s * 2.0, z1), (YOKE_X, s * 2.0, YOKE_Z + 0.1), 0.6, 0.35,
                 M['frame'], B, across=(1, 0, 0), bevel=0.08), 'chest')
    # on the top's back half a raised plate with three lamps (the top view): a round one each side, a slot between
    lx, ly, ld = LAMP
    zt = z1 + 0.025                                       # the lid's top
    put(fbox('pack_top_plate', (lx, 0, zt + 0.15), (ld, 2 * ly + 1.0, 0.3), M['frame'], B, 0.08, segs=1), 'chest')
    zp = zt + 0.3
    for side, s in S.SIDES:
        y = s * ly
        put(fdisc(f'lamp_bezel_{side}', (lx, y, zp + 0.1), (0, 0, 1), 0.3, 0.2, M['edge'], B, segs=16, rim=0.05),
            'chest')
        put(S.disc(f'lamp_glow_{side}', (lx, y, zp + 0.205), (0, 0, 1), 0.23, 0.04, M['amber_dim']), 'chest')
        put(S.disc(f'lamp_{side}', (lx, y, zp + 0.235), (0, 0, 1), 0.17, 0.07, M['amber']), 'chest')
        put(S.disc(f'lamp_core_{side}', (lx, y, zp + 0.275), (0, 0, 1), 0.09, 0.02, M['guard_body_cell_core']),
            'chest')
    put(fbox('lamp_slot_rim', (lx, 0, zp + 0.08), (0.75, 0.55, 0.16), M['edge'], B, 0.04, segs=1), 'chest')
    put(geo.rbox('lamp_slot_glow', S.p(lx, 0, zp + 0.17), (S.s_(0.6), S.s_(0.4), S.s_(0.04)), M['amber_dim']),
        'chest')
    put(geo.rbox('lamp_slot', S.p(lx, 0, zp + 0.19), (S.s_(0.5), S.s_(0.3), S.s_(0.06)), M['amber'],
                 bevel=S.s_(0.02)), 'chest')
    put(geo.rbox('lamp_slot_core', S.p(lx, 0, zp + 0.205), (S.s_(0.36), S.s_(0.1), S.s_(0.01)),
                 M['guard_body_cell_core']), 'chest')
    # the hose from the pack's top right up in front of the yoke's bar, arcing back over it and on into the hood's
    # back from behind and below; ribbed, as the laser's (guard_laser.hose)
    plug, outd = Vector(HOSE_PLUG), Vector(HOSE_OUT).normalized()
    x0 = xf - 0.35                      # in front of the yoke's bar (the back view draws the bar over it)
    pts = [Vector((x0, -1.1, z1 + 0.05)), Vector((x0, -1.07, YOKE_Z)), Vector((x0 - 0.2, -1.0, 36.95)),
           Vector(HOSE_ARC), plug + outd * 0.45, plug]
    put(GL.hose(sk.u, 'helmet_hose', pts, M, r=0.32), 'chest')
    put(fdisc('hose_collar', (x0, -1.1, z1 + 0.12), (0, 0, 1), 0.45, 0.3, M['edge'], B, segs=16, rim=0.06),
        'chest')


def side_frame(name, x0, x1, z0, z1, w, y_face, s, proud, sink, mat, bright, bevel=0.04):
    """A rectangular frame on the case's side (the face at |y| = y_face, the side s): its outer edge x0..x1, z0..z1
    (su), its bars `w` wide, standing `proud` out of the face and sunk `sink` into it; every edge chamfered `bevel`
    in `bright`. The field inside is the case's face."""
    bm = bmesh.new()
    outer = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
    inner = [(x0 + w, z0 + w), (x1 - w, z0 + w), (x1 - w, z1 - w), (x0 + w, z1 - w)]

    def ring(pts, n):
        return [bm.verts.new(S.p(Vector((x, s * (y_face + n), z)))) for x, z in pts]
    of, ob, nf, nb = ring(outer, proud), ring(outer, -sink), ring(inner, proud), ring(inner, -sink)
    for i in range(4):
        j = (i + 1) % 4
        bm.faces.new((of[i], of[j], nf[j], nf[i]))
        bm.faces.new((ob[i], nb[i], nb[j], ob[j]))
        bm.faces.new((ob[i], ob[j], of[j], of[i]))
        bm.faces.new((nb[i], nf[i], nf[j], nb[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    res = bmesh.ops.bevel(bm, geom=list(bm.edges), offset=S.s_(bevel), offset_type='OFFSET', segments=1,
                          profile=0.5, affect='EDGES', clamp_overlap=True)
    return _finished(name, bm, mat, bright, res['faces'])


def side_panels(side, s, hw, M, put):
    """The case's side between the housing and the front, as both side views draw it: the framed inset panel, the
    ledge under it and the step along the side (SIDE_PANEL, SIDE_LEDGE, SIDE_STEP), `frame` steel, `bright`
    chamfers."""
    B = M['bright']
    x0, x1, z0, z1, w, pr = SIDE_PANEL
    put(side_frame(f'pack_panel_{side}', x0, x1, z0, z1, w, hw, s, pr, 0.12, M['frame'], B), 'chest')
    for nm, (a, b, c, d, pr), sink, bev in (('ledge', SIDE_LEDGE, 0.12, 0.06), ('step', SIDE_STEP, 0.15, 0.04)):
        put(fbox(f'pack_{nm}_{side}', ((a + b) / 2, s * (hw + (pr - sink) / 2), (c + d) / 2), (b - a, pr + sink, d - c),
                 M['frame'], B, bev, segs=1), 'chest')


def side_lamp(side, s, x, y, M, put):
    """The amber lamp in the housing cap's outer face (|y| `y` = the face, s the side, x its middle): an `amber_dim`
    bezel, the lens (SIDE_LAMP) and its hot core plate, each a little prouder."""
    ln, ht, zc = SIDE_LAMP
    n = Vector((0.0, s, 0.0))
    c = Vector((x, y, zc))
    put(geo.rbox(f'side_lamp_bezel_{side}', S.p(c + n * 0.02), (S.s_(ln + 0.14), S.s_(0.06), S.s_(ht + 0.12)),
                 M['amber_dim'], bevel=S.s_(0.03)), 'chest')
    put(geo.rbox(f'side_lamp_{side}', S.p(c + n * 0.05), (S.s_(ln), S.s_(0.08), S.s_(ht)), M['amber'],
                 bevel=S.s_(0.04)), 'chest')
    put(geo.rbox(f'side_lamp_core_{side}', S.p(c + n * 0.095), (S.s_(ln * 0.75), S.s_(0.02), S.s_(ht * 0.45)),
                 M['guard_body_cell_core']), 'chest')


def posed(sk, M):
    """The parts joining the chest to the upper arms, built where the current pose puts them and hung on the chest:
    each yoke's drop, a round bar from its knuckle down into the shoulder hub's middle. Returns them."""
    objs = []
    for side, s in S.SIDES:
        a = Vector(KNUCKLE[side])
        b = A.at(sk, f'shoulder_{side}', HUB[side])
        objs.append(frod(f'yoke_drop_{side}', a, b, YOKE_R, M['frame'], M['bright'], segs=14, rim=0.06))
    for o in objs:
        sk.attach_posed(o, 'chest')
    return objs


def views_stance(sk):
    """The approved views' stance: the legs' idle stance (kit), each arm hanging a little out and forward."""
    S.idle_stance(sk)
    for side, s in S.SIDES:
        sk.turn(f'shoulder_{side}', (1, 0, 0), s * ARM_OUT)
        sk.turn(f'shoulder_{side}', (0, 1, 0), -ARM_FWD)


def laser_frame(sk, slide=None):
    """For the laser (guard_laser.laser's `frame`, a 4x4 in su) in the current pose: its origin the right wrist,
    +X along the forearm, +Z as near the world's up as that allows, +Y toward the body; slid `slide` su forward along
    the forearm (guard_laser.ASSEMBLY_SLIDE unless given)."""
    if slide is None:
        from kit.components import guard_laser
        slide = guard_laser.ASSEMBLY_SLIDE
    el, wr = sk.u.base(sk.world('elbow_r')), sk.u.base(sk.world('wrist_r'))
    L = S.Local(wr, wr - el)
    m = L.m.to_4x4()
    m.translation = wr
    return m @ Matrix.Translation((slide, 0.0, 0.0))
