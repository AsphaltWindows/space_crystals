"""The Syndicate's Agent assembled from its components (step 4 of the asset workflow): the exoskeleton legs
(`syndicate_legs`), the body (`agent_body`), the head (`agent_head`) and the pick held in the relaxed right hand
(`agent_pickaxe`), on the faction's skeleton at the Agent's build (kit/syndicate.py, AGENT_K 0.95).

Shown with live.show('agent_unit', faction='syndicate', pose='rest', src=<this file>, head_src=<the draft head,
components/agent_head/agent_head.py: lenses 0.56 round>): the idle at frame 1, the run at 2-9 on the stride's clock
(StrideCycle 0.5 s, 40/10/40/10; MaxSpeed 192: 96 su a cycle, the body's place per frame `stride_places`). The
components are imported, none copied or changed: 231 meshes, 174k triangles.

The grip (GRIPS[GRIP], hold='grip', the default; the user, 2026-12-22, on the hang below: "the pickaxe looks like
it's coming out of his fist. He should still be holding it normally by the handle so it shouldn't be entirely
vertical. Just a relaxed grip with some ulnar deviation of the wrist"; the 40-degree grip approved by the user
2026-12-23: "40 is good"): the haft through the closed fist along its
channel, 32 degrees across the palm, the butt's cap 0.7 su out of the little finger's side, the haft out between the
thumb and the index finger, 40 degrees off vertical; the wrist bent 18 degrees toward the little finger. With the arm
hanging thumb-forward the deviation lowers the thumb's side of the fist, so the head hangs below and AHEAD of the
hand (behind would take a radial deviation). 20 and 30 degrees were tried beside it (grip.jpg, the hang in a column
at the left); 40 reads most as held by the handle and keeps the wrist in its easy range in the run (10-34 degrees
with the swing's trailing; 16-41 at 20). Clearances (the run): the pick 1.96 su from the right leg, 1.25 from the
holster; the hand 0.65 from the holster; the head's lowest 12.0 su. The swing, the trailing and the elbow as the
hang's, below.

The hold before it (HANG, hold='hang'; the user, 2026-12-22, after three holds at his side, SIDE_HOLDS A-C: "He
should hold it more towards the end of the handle and have it in a relaxed grip just pointing almost down. And during running there should be a
natural swing to it."): the right fist (the body's, unchanged) loosely round the haft's end, the butt's cap inside
it, the wrist straight, the elbow bent 8 degrees (relaxed rather than locked); the haft out of the fist's lower side,
11 degrees from straight down (8 forward, 8 out; 7.5 off the fist's own down line), the head by the shin, its points
fore and aft, its lowest 11-15 su above the ground. The user rejected the concept's shoulder carry the same day
(hold='shoulder' still builds it, for comparison).

The swing: the right arm turns about the shoulder 30 degrees either way (HANG_SWING), forward as the right pad goes
back (the left hand's pump opposite), its elbow bending with it from 8 degrees at the back of the swing to 25 at the
front (HANG_ELBOW, eased). The pick swings after the arm like a pendulum: it hangs on a joint of its own, `_pick_r`
(on wrist_r at the fist's middle, keyed with the others), turned each frame to where the arm (at the idle's bend)
held it a frame before (HANG_LAG), so it trails at each turn of the swing: up to 28 degrees, the relaxed wrist taking
0.6 of it (up to 17) and the loose fist the rest (up to 11). The arm cable (agent_body's, hung on the chest) is
hooked to the upper arm (`hook_cable`) so it follows the swing.

The clearances (tools/hold_try.py, every frame): the pick at least 2.0 su from the right leg (its stilts, springs
and pad; 3.3-5.9 in the forward frames 2-4), 1.15 from the holster, 2.8 from the pouches, 6.0 from the pack and
6.7 from the left leg; the right hand at least 0.35 su from the holster (run frames 5 and 9, the back of the swing),
1.1 from the right leg and 1.3 from the pouches; the upper arm rides 0.06 su off the chest strap (its seam, as the
left's).

The run's step (the user, 2026-12-22: "I think they should take somewhat longer steps with the exoskeleton"): the
rhythm, the speed and so the ground step (48 su a step) are the design's; what lengthens is the reach. FOOT (this
module's, the kit's FOOT_TODAY untouched) spreads the pads -14.25..+11.0 su from the hips (the kit's -9.5..+8.0:
1.44x), reaching further back after push-off (-7.2, -14.25, -9.5 lifted 1.2, 7.0, 5.2: the heel kicked up behind)
and further forward before landing (+8.0, +11.0 lifted 2.0, 3.1); planted in frames 6-7 at +4.8 and 0.0 (the body's
creep between them, 4.8 su), so the pad keeps its ground place, and on the ground it only moves forward. Its limits,
measured (tools/clear.py): the thigh's swing in the pelvis's frame stays inside the kit's, -0.9..47.2 degrees (the
kit's -1.8..48.5, to which agent_body's hip belt was fitted): the belt's shelf clears the thigh by 0.14 su (the
kit's 0.148), the front rail the thigh strut by 0.095 (0.108); the hip plate comes within 0.06 su of the trailing
thigh at frames 3 and 7 (the kit's run: over 0.1). The forward reach is bounded by the lower leg's tilt: at -17.3
degrees (frame 3's leading leg, the kit's own most) the spring's bend stays 0.04 su above the pad's sole. The legs
never touch each other. The knee's pole and the trunk's drop, turn and lean are the kit's.

The free hand's pump (PUMP, the review of 2026-12-22): a symmetric swing in step with the right pad, the wrist
0.5..5.0 su ahead of the hips (2.7 +- 2.25) and 26.4..29.0 high (higher at either end), the elbow bent behind and
out (its pole 16 su out): the upper arm clears the strap (0.026 su least) and the pack's cell, and dips at most
0.26 su into the yoke's leg (its seam at idle: 0.12). The kit's pump (PUMP_KIT, kept for the comparison) drives it
0.6 su into the strap and 0.48 into the yoke, and the hand hitched (0.8..2.0 for four frames, then 4.9..5.9).
The trailing thigh stops at -0.9 degrees (the kit's -1.8): to kick it further back the body's hip plate would have
to change (it comes within 0.06 su of the thigh there); not done for now (the Art Director, 2026-12-22).

Known, left as the components build them: the left thigh's flap enters torso_lower up to 0.53 su with the thigh
high (frames 2 and 9; the kit's run: 0.55).

The flight's top (the Fable review, 2026-12-22): in run frames 3 and 7 (k 1 and 5, both pads off the ground) the
whole figure is 0.625 su higher (RAISE: the hips and both pads together, so the legs' pose and clearances are the
same), the bound's top; it moves the lens onto a pixel of its own at facing 6.

At the game's size (tools/hold_an.py: 16 facings x 9 frames, the 64-px set at 16 sub-pixel offsets, and the
128-px set): one piece in 2536 of 2560 at 64 px and all 160 at 128. The splits: single pixels of a point's tip
(facing 13 in run frames 4-6 at 9 offsets, accepted; 7 more elsewhere, one offset each) and the lower haft with the
head at facing 3, run frame 3, at 4 offsets (the 1.0-su haft straddling two pixels). The team colour in every facing
(blue and red); the green lens at 64 px (the true offset) in every frame of facings 0-6 (1-3 px). The pick (with
minus hidden, the idle): it adds 185 px to the 16 facings' 64-px outlines (215 in run frame 3; 2 at facing 2, where
the body hides it), 736 at 128; its amber 7 px at 64 in 7 facings, 25 at 128 in 12.

The `muzzle` (agent_body's empty on the chest, the kit's AGENT_MUZZLE (8.8, -2.0, 29.6)) is kept where it is: a
chest-height stand-in until the fire animation decides which hand fires (agent_body's comment on it, "clipped to the
forearm", is to be fixed in that component).
"""
import math

import bpy
from mathutils import Matrix, Quaternion, Vector
from mathutils.bvhtree import BVHTree

from kit import syndicate as S
from kit.components import agent_body, agent_head, agent_pickaxe, syndicate_legs

K = S.AGENT_K                       # 0.95
SPEED = S.AGENT_SPEED               # agent.md: MaxSpeed 192 su/s
STRIDE_CYCLE, STRIDE_PATTERN, TICKS_PER_SECOND = 0.5, (0.4, 0.1, 0.4, 0.1), 32   # systems/units.md > StrideMovement
STRIDE_FRAMES = S.STRIDE_FRAMES     # 8

# -- the run --------------------------------------------------------------------------------------------------------

def stride_places(speed=SPEED, frames=STRIDE_FRAMES, cycle=STRIDE_CYCLE, pattern=STRIDE_PATTERN,
                  tps=TICKS_PER_SECOND):
    """The body's mean place along its path (su from the cycle's start) while each move frame shows: the sim steps
    the unit at each of its 32 ticks a second along the stride's distance curve and the client shows frame
    floor(stride x 8) after the step, so each frame is drawn at two ticks (colonist_unit.stride_places, the
    Syndicate's clock and speed). At 192 su/s: 4.8, 24, 39.6, 44.4, 52.8, 72, 87.6, 92.4."""
    n = len(pattern)

    def reached(p):
        return speed * cycle * sum(s * min(1.0, max(0.0, p * n - i)) for i, s in enumerate(pattern))

    ticks = round(cycle * tps)
    places = [[] for _ in range(frames)]
    for t in range(1, ticks + 1):
        p = t / ticks
        places[int((p % 1.0) * frames)].append(reached(p) if p < 1.0 else 0.0)
    return [sum(v) / len(v) for v in places]


# The right pad per frame: x ahead of the hips, lift above the ground (su); the left pad four frames on. Planted in
# frames 6-7 (the left in 2-3), where it steps back under the hips by the body's creep between them (`foot_table`).
FOOT_TODAY = S.FOOT                 # the kit's: the pads within -9.5..+8 su of the hips
FOOT = [(-7.2, 1.2), (-14.25, 7.0), (-9.5, 5.2), (-1.0, 2.3), (8.0, 2.0), (11.0, 3.1), None, None]
PLANT_MID = 2.4                     # the planted pad's middle place, ahead of the hips (the kit's 4.8 -> 0.0)
POLE = (14.0, 20.0)                 # the knee's pole: this far ahead of the pad, this high (the kit's)
POLE_Y = S.TRACK                    # and this far from the middle line (the kit's: the pad's track)
# The whole figure raised at the flight's top (run frames 1 and 5, both pads off the ground): the hips and both pads
# together, so the legs' pose and clearances are unchanged (su; the Fable review, 2026-12-22: the lens's pixel).
RAISE = {1: 0.625, 5: 0.625}


def foot_table(table=None, speed=SPEED):
    """`table` (FOOT unless given) with its planted frames from the stride: their step back the body's advance
    between them (4.8 su at 192 su/s), so the pad keeps its ground place."""
    table = list(FOOT if table is None else table)
    places = stride_places(speed)
    step = places[7] - places[6]
    if table[6] is None or table[7] is None:
        table[6] = (PLANT_MID + step / 2, 0.0)
        table[7] = (PLANT_MID - step / 2, 0.0)
    return table


def run_legs(sk, k, table, speed=SPEED, pole_y=None, raise_=None):
    """The kit's run_legs (kit/syndicate.py) with the pads' table passed in: the hips dropped and turned, the trunk
    leaning, each pad to its place by IK, kept level, turned with the hips; the hips and both pads raised by
    `raise_` (RAISE unless given: frame k's). Returns the hips' yaw (degrees)."""
    sk.reset()
    f = speed * S.CYCLE / S.REF_D
    up = (RAISE if raise_ is None else raise_).get(k, 0.0)
    yaw = -6.0 * f * math.cos(2 * math.pi * (k - 1.5) / STRIDE_FRAMES)
    sk.move('pelvis', (0, 0, up - S.DROP[k]))
    sk.turn('pelvis', (0, 0, 1), yaw)
    sk.turn('spine', (0, 1, 0), S.LEAN * min(1.0, f))
    sk.turn('chest', (0, 0, 1), -0.6 * yaw)
    for side, s, kk in (('r', -1, k), ('l', 1, (k + 4) % STRIDE_FRAMES)):
        x, lift = table[kk]
        x, lift = x * f, lift * min(1.0, f) ** 0.5
        target = (S.PELVIS[0] + x, s * S.TRACK, S.PAD[2] + lift + up)
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', target, (x + POLE[0], s * (POLE_Y if pole_y is None else pole_y), POLE[1]),
              (0, 1, 0))
        sk.set_world_rot(f'ankle_{side}', Quaternion((0.0, 0.0, 1.0), math.radians(yaw)))
    return yaw


# -- the build --------------------------------------------------------------------------------------------------------

def materials():
    """The components' own materials (the faction's come from kit/syndicate.py): the legs', the body's, the head's
    and the pick's (agent_pickaxe: M must hold them)."""
    out = {}
    for m in (syndicate_legs, agent_body, agent_head, agent_pickaxe):
        out.update(m.materials())
    return out


def idle(sk, bend=None):
    """The idle: the legs' stance (the kit's, the pads set down on the ground), the right fist holding the pick on
    the shoulder (agent_body.PICK_HOLD; `bend`: the right wrist's turn, `wrist_bend`), the left arm hanging straight
    (the kit's HANG_STRAIGHT)."""
    sk.reset()
    syndicate_legs.idle_stance(sk)
    S.pose_arms(sk, agent_body.PICK_HOLD, hang=S.HANG_STRAIGHT)
    if bend is not None:
        sk.obj['wrist_r'].rotation_quaternion = bend


# The pick's hold: agent_body.pick_frame's (the haft through the right fist toward PICK_HUB, the head's plane
# upright), then the haft raised PICK_RISE degrees about the fist and the head rolled PICK_ROLL degrees about the
# haft, its upper point leaning outward (away from the hood) and the inner side's window turning up to the camera.
PICK_ROLL = 0.0
PICK_RISE = 0.0
# Where the haft is aimed from the fist: agent_body.PICK_HUB moved PICK_OUT su (x, y, z; -y: outward, to his right).
# The right wrist turns so the fist's haft line (agent_body.FIST_HAFT) lies along it (`wrist_bend`). Tried for the
# Fable review (2026-12-22; tools/pick_try.py, pick_an.py, split_scan.py), left at none: at facing 2 the pick's head
# lies inside the shoulder's and the pack's outline at any aim the haft can reach from the fist (16 aims, 8-38
# degrees out from straight back, 14-38 up: the pick adds 1-5 px to the 64-px outline, 3 as held), and aimed out
# (the hub 1.5 su outward, 41 degrees on screen, the painting's: (0.892, -1.524, 0.924)) its points' tips stand
# apart at facing 11 (12-20 of its 144 frame and offset cases, at 7 aims round it), for 3-7 px more outline in
# facings 9-12 (behind him) and none at facing 2 (12 px in all 16, idle; its amber the same).
PICK_OUT = (0.0, 0.0, 0.0)
INFO = {}                           # the last build's hold (for the tools): the fist, the aim, the wrist's turn


def pick_tilt(frame, grip, roll=0.0, rise=0.0):
    """`frame` (agent_pickaxe's: +X up the haft, +Z toward the upper point) raised `rise` degrees about the grip's
    point, the haft still through it, the upper point again as near the world's up as the haft allows, then rolled
    `roll` degrees about the haft toward the head's +Y (on the right shoulder: outward)."""
    x = frame.col[0].xyz.normalized()
    g = frame.translation + x * grip
    up = Vector((0.0, 0.0, 1.0))
    if rise:
        x = (Matrix.Rotation(math.radians(rise), 3, x.cross(up).normalized()) @ x).normalized()
    z = (up - x * x.z).normalized()
    if roll:
        r = math.radians(roll)
        z = (z * math.cos(r) + z.cross(x) * math.sin(r)).normalized()
    m = Matrix((x, z.cross(x), z)).transposed().to_4x4()
    m.translation = g - x * grip
    return m


def pick_aim(out=None):
    """The point the haft is aimed at from the fist (su): agent_body.PICK_HUB moved `out` (PICK_OUT unless given)."""
    return Vector(agent_body.PICK_HUB) + Vector(PICK_OUT if out is None else out)


def fist_point(sk):
    """The right fist's middle, where the haft passes through it (agent_body.FIST), as posed (su)."""
    return agent_body.at(sk, 'wrist_r', agent_body._rest(sk, 'wrist_r') + Vector(agent_body.FIST))


def wrist_bend(sk, aim, iters=5):
    """In the posed idle (the wrist unturned): the right wrist's turn (a quaternion, its own frame) that lays the
    fist's haft line (agent_body.FIST_HAFT, the line the fist is shaped round) along the line from the fist to
    `aim`, the least turn that does (the fist's middle moves with it: a few rounds)."""
    wr = sk.obj['wrist_r']
    q = Quaternion()
    for _ in range(iters):
        wr.rotation_quaternion = q
        rw = sk.world_rot('wrist_r')
        h = rw @ Vector(agent_body.FIST_HAFT)
        d = (Vector(aim) - fist_point(sk)).normalized()
        q = wr.parent.matrix_world.to_quaternion().inverted() @ h.rotation_difference(d) @ rw
    wr.rotation_quaternion = q
    return q


def hold_pick(sk, M, roll=None, rise=None, aim=None):
    """In the posed idle: the body's posed parts (the arm cable, the yoke's legs) and the pick (pick_tilt of
    agent_body.pick_frame, the haft aimed at `aim`: pick_aim() unless given), hung on the right wrist."""
    out = agent_body.posed(sk, M)
    grip = agent_pickaxe.GRIP[0]
    aim = pick_aim() if aim is None else Vector(aim)
    frame = pick_tilt(agent_body.pick_frame(sk, grip=grip, hub=aim), grip,
                      PICK_ROLL if roll is None else roll, PICK_RISE if rise is None else rise)
    x = frame.col[0].xyz.normalized()
    INFO.update(fist=list(fist_point(sk)), aim=list(aim), haft=list(x),
                hub=list(frame.translation + x * agent_pickaxe.HUB[0]),
                fist_err=math.degrees((sk.world_rot('wrist_r') @ Vector(agent_body.FIST_HAFT)).angle(x)))
    pick = agent_pickaxe.pickaxe(sk, M, frame)
    for o in pick:
        sk.attach_posed(o, 'wrist_r')
    return out + pick


# -- the pick at his side (the user, 2026-12-22: "The agent should swing the pickaxe he's holding naturally as he runs.
# The whole pickaxe on shoulder thing has probably been an unnecessary diversion"; it overrides the concept's carry) --
# The pick in the right hand, at his side; the right arm swings it in the run opposite the right leg (the left hand's
# opposite), the whole arm turning about the shoulder, the wrist keeping its turn, so the pick swings with the
# forearm. Each hold: `grip` (the fist's place on the haft from the butt, su: the haft is free 0.74..9.62), the idle's
# right wrist and elbow pole (su, the idle's frame; kit pose_arms), `pitch` (the haft's angle above level, butt to
# head, degrees; heading forward), `out` (turned outward, degrees), `lead` (the head's plane: 'fwd', a point leading
# forward, or 'up', the points up and down), `roll` (the head turned about the haft from there, degrees).
SIDE_HOLDS = {
    'A': dict(grip=8.8, wrist=(4.5, -6.8, 26.5), pole=(-8.0, -10.0, 29.0), pitch=50.0, out=4.0, lead='fwd', roll=0.0),
    'B': dict(grip=5.2, wrist=(1.5, -6.8, 24.2), pole=(-8.0, -8.0, 29.0), pitch=-5.0, out=0.0, lead='up', roll=0.0),
    'C': dict(grip=1.5, wrist=(-0.5, -6.8, 23.8), pole=(-8.0, -8.0, 29.0), pitch=-50.0, out=0.0, lead='fwd', roll=0.0),
}
SIDE_SWING = 22.0                   # the right arm's swing about the shoulder in the run, degrees either way
# Measured (pick_holds.jpg, data/hold_*; 64 px at 16 sub-pixel offsets, the pick's gains at the true offset, idle):
#   A: wrist 35 deg; outline +147 px over the 16 facings (+608 at 128); amber 24 px, in 12 facings idle, 16 in run
#      frame 3; one piece 2551 of 2560 (facings 3, 6, 12), 160 of 160 at 128
#   B: wrist 15 deg; outline +167 (+656); amber 14, 11 facings; one piece 2538 (10 of the splits at facing 4)
#   C: wrist 37 deg; outline +152 (+624); amber 8, 8 facings; one piece 2521 (facings 4, 13)
#   all: the pick and the right arm clear of the legs, stilts, springs, pouches, holster and pack in the idle and the
#   run (the least gap 0.05 su, the upper arm to the chest strap); team colour and the lens as the shoulder carry's.


def side_dir(H):
    """The hold's haft direction (butt to head) and the head's up (the pick's +Z), the idle's frame."""
    pt, o = math.radians(H['pitch']), math.radians(H['out'])
    x = Vector((math.cos(pt) * math.cos(o), -math.cos(pt) * math.sin(o), math.sin(pt)))
    lead = Vector((1.0, 0.0, 0.0)) if H['lead'] == 'fwd' else Vector((0.0, 0.0, 1.0))
    z = (lead - x * x.dot(lead)).normalized()
    if H['roll']:
        r = math.radians(H['roll'])
        z = (z * math.cos(r) + z.cross(x) * math.sin(r)).normalized()
    return x, z


def side_idle(sk, H, bend=None):
    """The idle with the pick at his side: the legs' stance, the right wrist to the hold's place (its turn `bend`),
    the left arm hanging straight (the kit's HANG_STRAIGHT)."""
    sk.reset()
    syndicate_legs.idle_stance(sk)
    S.pose_arms(sk, {'r': (H['wrist'], H['pole'])}, hang=S.HANG_STRAIGHT)
    if bend is not None:
        sk.obj['wrist_r'].rotation_quaternion = bend


def hook_cable(sk, objs):
    """The arm cable (agent_body.posed, hung on the chest) its elbow end hooked to the upper arm, so it follows the
    swinging arm: weighted from 0 at its turn behind the armpit to 1 at the elbow (a Hook modifier on shoulder_r)."""
    cab = next((o for o in objs if o.name.split('.')[0] == 'arm_cable'), None)
    if cab is None:
        return None
    el = agent_body._rest(sk, 'elbow_r')
    a = S.p(agent_body.at(sk, 'chest', Vector((-2.4, -3.4, 30.2))))
    b = S.p(agent_body.at(sk, 'shoulder_r', el + Vector((-0.6, -1.36, -0.25))))
    ab = b - a
    vg = cab.vertex_groups.new(name='arm_hook')
    for v in cab.data.vertices:
        t = max(0.0, min(1.0, (v.co - a).dot(ab) / ab.length_squared))
        vg.add([v.index], t * t * (3 - 2 * t), 'REPLACE')
    sk.world('shoulder_r')
    tgt = sk.obj['shoulder_r']
    mod = cab.modifiers.new('arm_hook', 'HOOK')
    mod.object = tgt
    mod.vertex_group = 'arm_hook'
    mod.matrix_inverse = tgt.matrix_world.inverted() @ cab.matrix_world
    return cab


def hold_side(sk, M, H):
    """In the side idle (posed, the wrist turned): the body's posed parts (the arm cable hooked to the upper arm, the
    yoke's legs) and the pick, its haft through the fist along the hold's direction, hung on the right wrist."""
    out = agent_body.posed(sk, M)
    hook_cable(sk, out)
    x, z = side_dir(H)
    g = fist_point(sk)
    m = Matrix((x, z.cross(x), z)).transposed().to_4x4()
    m.translation = g - x * H['grip']
    pick = agent_pickaxe.pickaxe(sk, M, m)
    for o in pick:
        sk.attach_posed(o, 'wrist_r')
    INFO.update(fist=list(g), haft=list(x), hub=list(g + x * (agent_pickaxe.HUB[0] - H['grip'])),
                fist_err=math.degrees((sk.world_rot('wrist_r') @ Vector(agent_body.FIST_HAFT)).angle(x)))
    return out + pick


def animate_side(sk, table, H, bend, start=2, pump_p=None, raise_=None, swing=None):
    """Keys the run with the pick at his side at timeline frames start..start+7: the left hand pumping (`pump`'s), the
    right arm (the idle's, its wrist's turn kept) turned about the shoulder by `swing` (SIDE_SWING) degrees either
    way, forward as the right pad goes back, carried with the chest."""
    sk.reset()
    side_idle(sk, H, bend)
    sk.world('chest')
    chest_idle = sk.obj['chest'].matrix_world.copy()
    sh = agent_body.at(sk, 'shoulder_r', agent_body._rest(sk, 'shoulder_r'))
    ph = pump_phase(table) + STRIDE_FRAMES / 2
    amp = SIDE_SWING if swing is None else swing
    p = dict(PUMP, **(pump_p or {}))
    for k in range(STRIDE_FRAMES):
        run_legs(sk, k, table, raise_=raise_)
        sk.world_rot('chest')
        carry = sk.obj['chest'].matrix_world @ chest_idle.inverted()
        c = math.cos(2 * math.pi * (k - ph) / STRIDE_FRAMES)
        rot = Matrix.Rotation(math.radians(-amp * c), 3, 'Y')
        tr, pr = (tuple(sh + rot @ (Vector(v) - sh)) for v in (H['wrist'], H['pole']))
        S.pose_arms(sk, {'r': (tr, pr)}, carry)
        sk.obj['wrist_r'].rotation_quaternion = bend
        cl = math.cos(2 * math.pi * (k - pump_phase(table)) / STRIDE_FRAMES)
        target = (p['xc'] + p['amp'] * cl, p['y'], p['z'] + p['zr'] * p['amp'] * cl * cl)
        t, q = (S.U.base(carry @ S.U.p(v)) for v in (target, p['pole']))
        sk.ik('shoulder_l', 'elbow_l', 'wrist_l', t, q, (0, -1, 0))
        sk.key(start + k)


# -- the hang: the user's hold (2026-12-22, from the three holds A-C: "He should hold it more towards the end of the
# handle and have it in a relaxed grip just pointing almost down. And during running there should be a natural swing
# to it.") --
# The right arm hangs relaxed (the wrist straight: its turn none, the hand on the forearm's line), the fist (the
# body's, unchanged) loosely round the haft's end: the butt's cap inside the fist, the haft out of its lower side,
# hanging almost straight down by the leg, the head's points fore and aft. In the run the arm swings about the
# shoulder opposite the right leg and the pick swings after it like a pendulum in the loose fist: it pivots on a
# joint of its own (`pick_r`, on the right wrist at the fist's middle), turned each frame to where the arm held it
# HANG_LAG frames before, so it trails the arm at each turn of the swing.
# `wrist`, `pole`: the idle's right wrist and elbow pole (su, the idle's frame; kit pose_arms); `fwd`, `out`: the
# haft's lean from straight down, forward and outward (degrees, the idle; world); `butt`: the butt's end above the
# fist's middle along the haft (su; the cap is 0.74 long, the fist 2.0 deep along it); `back`: the haft's line
# toward the back of the hand from the fist's middle (su: the fist's palm side is 0.68 from it, the cap 0.6 round);
# `roll`: the head turned about the haft from fore and aft (degrees); `elbow`: the idle's elbow bend (degrees from
# straight: the wrist drawn toward the shoulder along their line until the arm bends so).
HANG = dict(wrist=(1.8, -7.0, 23.6), pole=(-8.0, -9.0, 29.0), fwd=8.0, out=8.0, butt=0.5, back=0.15, roll=0.0,
            elbow=8.0)
# The grip (the user, 2026-12-22, on the hang: "the pickaxe looks like it's coming out of his fist. He should still be
# holding it normally by the handle so it shouldn't be entirely vertical. Just a relaxed grip with some ulnar deviation
# of the wrist"): the haft held as a hammer's is, along the fist's channel (agent_body's FIST_HAFT: across the palm,
# the little finger's side behind, the thumb's in front) turned in the hand by the palm's diagonal, the butt's cap out
# of the little finger's side (`cap` su of it), the haft out between the thumb and the index finger, down and forward;
# the wrist bent `ulnar` degrees toward the little finger (with the arm hanging thumb-forward: the fingers back, the
# thumb's side of the channel down). `fwd`: the haft's angle off vertical (the head below and ahead of the hand);
# `low`: the haft's line below the fist's middle, in the curled fingers (su); `wrist`: the hand under the shoulder.
GRIPS = {
    20: dict(fwd=20.0, out=6.0, ulnar=25.0, cap=0.7, back=0.0, low=0.4, wrist=(0.6, -7.0, 23.6)),
    30: dict(fwd=30.0, out=6.0, ulnar=22.0, cap=0.7, back=0.0, low=0.4, wrist=(0.6, -7.0, 23.6)),
    40: dict(fwd=40.0, out=6.0, ulnar=18.0, cap=0.7, back=0.0, low=0.4, wrist=(0.6, -7.0, 23.6)),
}
GRIP = 40                           # the grip shown (grip.jpg: 20, 30 and 40 against the straight hang)
HANG_SWING = 30.0                   # the right arm's swing about the shoulder in the run, degrees either way
HANG_ELBOW = (8.0, 25.0)            # the right elbow's bend in the run at the back and the front of the swing (eased)
HANG_LAG = 1                        # the pick's swing trails the arm's by this many frames
HANG_WRIST = 0.6                    # the share of the trailing the relaxed wrist takes (the rest: the pick in the fist)
# Measured: the module's docstring (final.jpg).


def arm_reach(sk, bend):
    """The right shoulder-to-wrist distance (su) with the elbow bent `bend` degrees from straight."""
    sh, el, wr = (agent_body._rest(sk, f'{j}_r') for j in ('shoulder', 'elbow', 'wrist'))
    a, b = (el - sh).length, (wr - el).length
    return math.sqrt(a * a + b * b + 2 * a * b * math.cos(math.radians(bend)))


def hang_targets(sk, H, sh, bend, swing=0.0):
    """The right wrist's target and the elbow's pole (su, the idle's frame): the hang's wrist drawn toward the
    shoulder `sh` along their line to the reach of an elbow bent `bend` degrees, both turned `swing` degrees about
    the shoulder (forward positive)."""
    rot = Matrix.Rotation(math.radians(-swing), 3, 'Y')
    v = Vector(H['wrist']) - sh
    t = sh + rot @ (v.normalized() * min(arm_reach(sk, bend), v.length))
    return tuple(t), tuple(sh + rot @ (Vector(H['pole']) - sh))


def elbow_bend(sk):
    """The right elbow's bend now (degrees from straight)."""
    s, e, w = (sk.world(f'{j}_r') for j in ('shoulder', 'elbow', 'wrist'))
    return math.degrees((e - s).angle(w - e))


def hang_idle(sk, H):
    """The idle with the pick hanging: the legs' stance, the right wrist to the hang's place, the elbow bent
    H['elbow'] (the wrist straight), the left arm hanging straight (the kit's HANG_STRAIGHT). Returns the right
    shoulder's place (su)."""
    sk.reset()
    syndicate_legs.idle_stance(sk)
    sh = agent_body.at(sk, 'shoulder_r', agent_body._rest(sk, 'shoulder_r'))
    S.pose_arms(sk, {'r': hang_targets(sk, H, sh, H.get('elbow', 0.0))}, hang=S.HANG_STRAIGHT)
    sk.obj['wrist_r'].rotation_quaternion = ulnar(H)
    return sh


def ulnar(H):
    """The right wrist's turn: H['ulnar'] degrees toward the little finger (the fingers back, about the forearm's
    side axis)."""
    return Quaternion((0.0, 1.0, 0.0), math.radians(H.get('ulnar', 0.0)))


def fist_extent(sk, g, x, reach=4.0):
    """How far the right glove reaches from the point `g` back along -x (su): where a ray along the haft's line
    from `reach` behind first enters it."""
    glove = next(o for o in sk.part.children_recursive if o.name.split('.')[0] == 'glove_r')
    dg = bpy.context.evaluated_depsgraph_get()
    e = glove.evaluated_get(dg)
    m = e.to_mesh()
    vs = [Vector(S.U.base(glove.matrix_world @ v.co)) for v in m.vertices]
    m.calc_loop_triangles()
    tree = BVHTree.FromPolygons(vs, [tuple(t.vertices) for t in m.loop_triangles])
    e.to_mesh_clear()
    hit = tree.ray_cast(g - x * reach, x)
    return reach - hit[3] if hit[0] is not None else None


def fist_axes():
    """The right fist's axes in the wrist's rest frame (as agent_body.fist_glove builds it): along its channel
    (FIST_HAFT), the back of the hand (outward), down through the fist from the wrist."""
    a = Vector(agent_body.FIST_HAFT).normalized()
    dn = Vector((0.0, 0.0, -1.0))
    dn = (dn - a * dn.dot(a)).normalized()
    out = -a.cross(dn).normalized()
    return a, out, dn


def hang_dir(H):
    """The haft's direction (butt to head) in the idle, world: down, leaning `fwd` forward and `out` outward."""
    return Vector((math.tan(math.radians(H['fwd'])), -math.tan(math.radians(H['out'])), -1.0)).normalized()


def hold_hang(sk, M, H):
    """In the hang's idle (posed): the body's posed parts (the arm cable hooked to the upper arm, the yoke's legs),
    the pick's joint at the fist's middle and the pick on it, the haft through the fist along hang_dir, its points
    fore and aft (the upper point forward)."""
    out = agent_body.posed(sk, M)
    hook_cable(sk, out)
    a, back, dn = fist_axes()
    c = agent_body._rest(sk, 'wrist_r') + Vector(agent_body.FIST) + back * H['back'] + dn * H.get('low', 0.0)
    sk.joint('pick_r', c, 'wrist_r')
    g = agent_body.at(sk, 'wrist_r', c)
    x = hang_dir(H)
    f = Vector((1.0, 0.0, 0.0))
    z = (f - x * x.dot(f)).normalized()
    if H.get('roll'):
        r = math.radians(H['roll'])
        z = (z * math.cos(r) + x.cross(z) * math.sin(r)).normalized()
    m = Matrix((x, z.cross(x), z)).transposed().to_4x4()
    butt = H['butt']
    if H.get('cap') is not None:                          # the grip: the cap `cap` su out of the fist's back
        ext = fist_extent(sk, g, x)
        butt = (ext if ext is not None and ext < 2.6 else 1.4) + H['cap']
    m.translation = g - x * butt
    pick = agent_pickaxe.pickaxe(sk, M, m)
    for o in pick:
        sk.attach_posed(o, 'pick_r')
    W = sk.world_rot('wrist_r')
    xl = W.inverted() @ x
    lo = min(agent_body.at(sk, 'wrist_r', c)[2] - (agent_pickaxe.LENGTH - butt) * -x.z, 99.0)
    INFO.update(fist=list(g), haft=list(x), from_vertical=math.degrees(x.angle(Vector((0, 0, -1)))),
                in_fist=math.degrees(xl.angle(dn)), fist_fwd=math.degrees(math.atan2(xl.dot(a), xl.dot(dn))),
                fist_out=math.degrees(math.atan2(xl.dot(back), xl.dot(dn))), head_low=lo, butt=butt,
                ulnar=H.get('ulnar', 0.0), diagonal=math.degrees(math.atan2(xl.dot(dn), xl.dot(a))),
                off_palm=math.degrees(math.asin(max(-1.0, min(1.0, xl.dot(back))))))
    return out + pick


def animate_hang(sk, table, H, start=2, pump_p=None, raise_=None, swing=None, lag=None):
    """Keys the run with the pick hanging at timeline frames start..start+7: the left hand pumping (`pump`'s), the
    right arm turned about the shoulder by `swing` (HANG_SWING) degrees either way, forward as the right pad goes
    back, carried with the chest, its elbow bending with the swing (HANG_ELBOW: least at the back, most at the
    front, eased); the pick turned to where the arm, held at the idle's bend, held it `lag` (HANG_LAG) frames before,
    the relaxed wrist taking HANG_WRIST of that trailing and the loose fist the rest (two passes: the arm's swing,
    then the keys)."""
    ph = pump_phase(table) + STRIDE_FRAMES / 2
    amp = HANG_SWING if swing is None else swing
    lag = HANG_LAG if lag is None else lag
    p = dict(PUMP, **(pump_p or {}))
    lo, hi = HANG_ELBOW

    def pose(k, chest_idle, sh, bent):
        run_legs(sk, k, table, raise_=raise_)
        sk.world_rot('chest')
        carry = sk.obj['chest'].matrix_world @ chest_idle.inverted()
        c = math.cos(2 * math.pi * (k - ph) / STRIDE_FRAMES)        # +1 at the front of the swing, -1 at the back
        bend = (lo + hi) / 2 + (hi - lo) / 2 * c if bent else H.get('elbow', 0.0)
        S.pose_arms(sk, {'r': hang_targets(sk, H, sh, bend, amp * c)}, carry)
        sk.obj['wrist_r'].rotation_quaternion = ulnar(H)
        sk.obj['pick_r'].rotation_quaternion = Quaternion()
        cl = math.cos(2 * math.pi * (k - pump_phase(table)) / STRIDE_FRAMES)
        target = (p['xc'] + p['amp'] * cl, p['y'], p['z'] + p['zr'] * p['amp'] * cl * cl)
        t, q = (S.U.base(carry @ S.U.p(v)) for v in (target, p['pole']))
        sk.ik('shoulder_l', 'elbow_l', 'wrist_l', t, q, (0, -1, 0))

    sk.reset()
    sh = hang_idle(sk, H)
    sk.world('chest')
    chest_idle = sk.obj['chest'].matrix_world.copy()
    held = []
    for k in range(STRIDE_FRAMES):
        pose(k, chest_idle, sh, False)
        held.append(sk.world_rot('pick_r'))
    trail, wrist, in_fist, elbow = [], [], [], []
    for k in range(STRIDE_FRAMES):
        pose(k, chest_idle, sh, True)
        elbow.append(elbow_bend(sk))
        q = held[(k - lag) % STRIDE_FRAMES]
        w = sk.world_rot('wrist_r')
        t = q @ sk.world_rot('pick_r').inverted()          # the trailing, world
        trail.append(math.degrees(t.angle))
        sk.set_world_rot('wrist_r', Quaternion().slerp(t, HANG_WRIST) @ w)
        wrist.append(math.degrees(sk.obj['wrist_r'].rotation_quaternion.angle))
        sk.set_world_rot('pick_r', q)
        in_fist.append(math.degrees(sk.obj['pick_r'].rotation_quaternion.angle))
        sk.key(start + k)
    INFO.update(trail=trail, trail_wrist=wrist, trail_in_fist=in_fist, elbow=elbow)


# The free (left) hand's pump in the run, against the right leg: a symmetric swing, the wrist `amp` su either side
# of `xc` ahead of the hips, in step with the right pad's swing (the phase of its table's first harmonic), at
# `z` su lifted `zr` x (its swing's share)^2 at either end, `y` out from the middle line, the elbow bent behind it
# toward `pole` (out and back) so the upper arm clears the strap and the pack's cell. (The idle's frame, carried
# with the chest.) PUMP_KIT is the kit's pose_arms swing (the hand d = 0.4 x the right pad's place ahead of its
# hang, lifted 2.4 + 0.3 |d|), kept for the comparison with today's step: it drives the upper arm 0.6 su into the
# body's left strap and 0.48 into the yoke at full back swing.
PUMP_KIT = dict(kit=True, fwd=0.4, back=0.4, lift=2.4, lift_k=0.3, pole=(-8.0, 6.0, 26.0))
PUMP = dict(xc=2.5, amp=2.5, z=27.8, zr=0.5, y=6.4, pole=(-8.0, 16.0, 28.0))


def pump_phase(table):
    """The frame (fractional) where the right pad's swing peaks forward: its table's first harmonic."""
    a = sum(x * math.cos(2 * math.pi * k / STRIDE_FRAMES) for k, (x, _) in enumerate(table))
    b = sum(x * math.sin(2 * math.pi * k / STRIDE_FRAMES) for k, (x, _) in enumerate(table))
    return (math.atan2(b, a) / (2 * math.pi) * STRIDE_FRAMES) % STRIDE_FRAMES


def pump(sk, carry, k, table, p=None, bend=None):
    """The left hand's place in run frame k by IK (`carry`: the chest's move from the idle); the right fist keeps
    its hold (`bend`: the right wrist's turn)."""
    p = dict(PUMP_KIT if (p or {}).get('kit') else PUMP, **(p or {}))
    if p.get('kit'):
        x_r = FOOT_TODAY[k][0]
        d = x_r * (p['fwd'] if x_r > 0 else p['back'])
        (x, y, z), _ = S.HANG_STRAIGHT['l']
        target = (x + 0.6 + d, y - 0.5, z + p['lift'] + p['lift_k'] * abs(d))
    else:
        c = math.cos(2 * math.pi * (k - pump_phase(table)) / STRIDE_FRAMES)
        target = (p['xc'] + p['amp'] * c, p['y'], p['z'] + p['zr'] * p['amp'] * c * c)
    S.pose_arms(sk, agent_body.PICK_HOLD, carry)          # the right fist's hold, carried with the chest
    if bend is not None:
        sk.obj['wrist_r'].rotation_quaternion = bend
    t, q = (S.U.base(carry @ S.U.p(v)) for v in (target, p['pole']))
    sk.ik('shoulder_l', 'elbow_l', 'wrist_l', t, q, (0, -1, 0))


def animate(sk, table, start=2, pump_p=None, pole_y=None, bend=None, raise_=None):
    """Keys the run with `table` at timeline frames start..start+7 (the idle keyed first): the right fist's hold
    carried with the chest (`bend`: the right wrist's turn), the left hand pumping against the right leg (`pump`)."""
    sk.reset()
    idle(sk, bend)
    sk.world('chest')
    chest_idle = sk.obj['chest'].matrix_world.copy()
    for k in range(STRIDE_FRAMES):
        run_legs(sk, k, table, pole_y=pole_y, raise_=raise_)
        sk.world_rot('chest')                             # brings the chest's world matrix up to date
        pump(sk, sk.obj['chest'].matrix_world @ chest_idle.inverted(), k, table, pump_p, bend)
        sk.key(start + k)


def build(sk, M, animate_run=True, table=None, today=None, variants=(), pick_roll=None, pick_rise=None,
          pump_p=None, head_src=None, pick_out=None, raise_=None, pick_src=None, hold='grip', hold_over=None,
          swing=None, lag=None, pick_opts=None):
    """The Agent on the faction's skeleton `sk` (live.show(..., faction='syndicate', pose='rest')): every component
    built at rest, then the idle posed, the pick placed, the idle keyed at frame 1 and the run at 2-9 (`table`: the
    pads' table, FOOT unless given). `today`: a timeline frame to key the kit's run (FOOT_TODAY) from as well, for
    comparisons (8 frames, the kit's arm pump too); `variants`: more runs to key, (start frame, pads' table, pump
    overrides, knee pole's y); `head_src`, `pick_src`: a draft head's or pick's module file, built in place of
    agent_head or agent_pickaxe (`pick_opts`: settings of the draft's to set, its GLOW_K, STRIP ...); `pick_out`,
    `raise_`: PICK_OUT's and RAISE's overrides; `hold`: 'grip' (GRIPS[GRIP]: the haft held in the relaxed right hand,
    the wrist in ulnar deviation), 'hang' (HANG: hanging straight down out of the fist, the hold before), one of
    SIDE_HOLDS' ('A', 'B', 'C': the three tried before it) or
    'shoulder' (the concept's carry); `hold_over` overriding its values; `swing`, `lag`: HANG_SWING's and HANG_LAG's
    overrides. Returns the meshes."""
    head = agent_head
    if head_src:                                          # a draft of the head (a file), in place of the repo's
        import importlib.util
        spec = importlib.util.spec_from_file_location('agent_head_draft', head_src)
        head = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(head)
    global agent_pickaxe
    if pick_src:                                          # a draft of the pick (a file), in place of the repo's
        import importlib.util
        spec = importlib.util.spec_from_file_location('agent_pickaxe_draft', pick_src)
        agent_pickaxe = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(agent_pickaxe)
        for k, v in (pick_opts or {}).items():           # the draft's settings (its GLOW_K, STRIP, ...)
            setattr(agent_pickaxe, k, v)
    agent_body.fit_arms(sk, K)
    before = set(sk.part.children_recursive)
    syndicate_legs.build(sk, M, k=K, stance=None)
    out = agent_body.build(sk, M, fist=('r',), stance=False)
    out += head.build(sk, M)
    if hold in ('grip', 'hang'):
        H = dict(HANG, **(GRIPS[GRIP] if hold == 'grip' else {}), **(hold_over or {}))
        hang_idle(sk, H)
        INFO.clear()
        INFO.update(hold=hold, bend_deg=0.0, elbow_idle=elbow_bend(sk))
        out += hold_hang(sk, M, H)
        if not animate_run:
            return out
        sk.key(1)
        animate_hang(sk, foot_table(table), H, pump_p=pump_p, raise_=raise_, swing=swing, lag=lag)
        sk.reset()
        hang_idle(sk, H)
        return [o for o in set(sk.part.children_recursive) - before if o.type == 'MESH'] or out
    if hold in SIDE_HOLDS:
        H = dict(SIDE_HOLDS[hold], **(hold_over or {}))
        side_idle(sk, H)
        x, _ = side_dir(H)
        bend = wrist_bend(sk, fist_point(sk) + x * 10.0)
        INFO.clear()
        INFO.update(hold=hold, bend_deg=math.degrees(bend.angle))
        out += hold_side(sk, M, H)
        if not animate_run:
            return out
        sk.key(1)
        animate_side(sk, foot_table(table), H, bend, pump_p=pump_p, raise_=raise_)
        sk.reset()
        side_idle(sk, H, bend)
        return [o for o in set(sk.part.children_recursive) - before if o.type == 'MESH'] or out
    idle(sk)
    aim = pick_aim(pick_out)
    bend = wrist_bend(sk, aim) if any(pick_out if pick_out is not None else PICK_OUT) else None
    INFO.clear()
    INFO.update(bend_deg=math.degrees(bend.angle) if bend is not None else 0.0)
    out += hold_pick(sk, M, pick_roll, pick_rise, aim)
    if not animate_run:
        return out
    sk.key(1)
    tab = foot_table(table)
    animate(sk, tab, pump_p=pump_p, bend=bend, raise_=raise_)
    if today:
        animate(sk, foot_table(FOOT_TODAY), start=today, pump_p=PUMP_KIT, bend=bend)
    for start, tb, pp, py in variants:
        animate(sk, foot_table(tb), start=start, pump_p=pp, pole_y=py, bend=bend)
    sk.reset()
    idle(sk, bend)
    return [o for o in set(sk.part.children_recursive) - before if o.type == 'MESH'] or out
