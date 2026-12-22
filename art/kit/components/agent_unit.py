"""The Syndicate's Agent assembled from its components (step 4 of the asset workflow): the exoskeleton legs
(`syndicate_legs`), the body (`agent_body`), the head (`agent_head`) and the pick on the right shoulder
(`agent_pickaxe`), on the faction's skeleton at the Agent's build (kit/syndicate.py, AGENT_K 0.95).

Shown with live.show('agent_unit', faction='syndicate', pose='rest', src=<this file>): the idle at frame 1, the run
at 2-9 on the stride's clock (StrideCycle 0.5 s, 40/10/40/10; MaxSpeed 192: 96 su a cycle, the body's place per
frame `stride_places`). The components are imported, none copied or changed: 231 meshes, 174k triangles.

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

The pick's amber from the front (the review: none in facing 4): the hub sits beside the hood, its side windows
edge-on to the front facings and its end window facing back. PICK_ROLL (the head rolled about the haft, the upper
point outward) turns the inner window up: at 64 px the pick's amber in facings 3 / 4 / 5 (mean over the 9 frames
and 16 sub-pixel offsets; tools/pick_amber.py) is 0.43 / 0.01 / 0.07 px upright, 0.28 / 0.75 / 1.17 at 30
degrees, 0.69 / 1.06 / 1.31 at 40, 1.08 / 1.27 / 1.10 at 50; 6 degrees more haft rise adds under 0.1 (12: under
0.2) and steepens the haft on screen at facing 2 from 48 to 51 (54) degrees (the painting's about 41). Two pixels
are out of reach by placing it (the window is 0.82 x 0.56 su: under half a native pixel however turned), while
the roll parts a point's last pixels in facings 9-11: 2 of 2304 (facing, frame, offset) cases split upright,
39 at 30 degrees, 33 at 40, 34 at 50. Left upright (agent_pickaxe's rule) until the Art Director chooses.

Known, left as the components build them: the left thigh's flap enters torso_lower up to 0.53 su with the thigh
high (frames 2 and 9; the kit's run: 0.55); the pick's haft rests on the right strap and yoke (0.02 su contact)
and passes through the fist's glove (the grip).

The flight's top (the Fable review, 2026-12-22): in run frames 3 and 7 (k 1 and 5, both pads off the ground) the
whole figure is 0.625 su higher (RAISE: the hips and both pads together, so the legs' pose and clearances are the
same), the bound's top; it moves the lens onto a pixel of its own at facing 6.

At the game's size (tools/game_check.py, 16 facings x 9 frames, the 64-px set at 16 sub-pixel offsets and the
128-px set; the draft head, components/agent_head/agent_head.py, build(head_src=...): lenses 0.56): one piece in all
but 3 of 2560 (a single pixel of a pick point at facing 10, run frame 4, and of the right arm's cable at facing 12,
idle, each at one offset); the team colour in every facing (blue and red); amber in every facing at 128 px, at
64 px in all but the front (4: none) and a few offsets of 3 and 5. The green lens at 64 px (the true offset) in
every frame of facings 0-6 (1-3 px), at 128 px in facings 0-8 and 15 in every frame; at the edges it twinkles,
showing only in some frames (64 px: facing 15 in 1-4, facing 7 in 7-8; 128 px: facing 14 in 1 and 3).
The pick at 64 px (with minus hidden, the idle; tools/pick_an.py): it adds 2-14 px to the outline (3 at facing 2,
the most behind him, 11-14 at facings 7-9) and 0-3 px of amber. Its windows tried at 1.4 x 1.0 su on the figure (a
test copy, r9/pick_bigwin.py: the views' 1.12 x 0.80, the cells, the block and the end boss enlarged with them; 0.82
x 0.56 in the views now): 14 px more amber over the 16 facings (true offset; 0.8 a facing over the offsets), 1-3 px
in some side and back facings (0-1, 6-8, 10-12, 14-15), none at facing 2 or 3-5; one piece the same.
"""
import math

from mathutils import Matrix, Quaternion, Vector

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
          pump_p=None, head_src=None, pick_out=None, raise_=None, pick_src=None):
    """The Agent on the faction's skeleton `sk` (live.show(..., faction='syndicate', pose='rest')): every component
    built at rest, then the idle posed, the pick placed, the idle keyed at frame 1 and the run at 2-9 (`table`: the
    pads' table, FOOT unless given). `today`: a timeline frame to key the kit's run (FOOT_TODAY) from as well, for
    comparisons (8 frames, the kit's arm pump too); `variants`: more runs to key, (start frame, pads' table, pump
    overrides, knee pole's y); `head_src`, `pick_src`: a draft head's or pick's module file, built in place of
    agent_head or agent_pickaxe; `pick_out`, `raise_`: PICK_OUT's and RAISE's overrides. Returns the meshes."""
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
    agent_body.fit_arms(sk, K)
    before = set(sk.part.children_recursive)
    syndicate_legs.build(sk, M, k=K, stance=None)
    out = agent_body.build(sk, M, fist=('r',), stance=False)
    out += head.build(sk, M)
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
