"""The Syndicate's Guard assembled from its components (step 4 of the asset workflow): the exoskeleton legs
(`syndicate_legs` at k 1.05), the body (`guard_body`), the head (`guard_head`) and the hand laser on the right forearm
(`guard_laser`), on the faction's skeleton at the Guard's build (kit/syndicate.py, GUARD_K 1.05). The components are
imported, none copied or changed; only their pose is the assembly's.

Shown with live.show('guard_unit', faction='syndicate', pose='rest', src=<this file>): the idle at frame 1, the run
at 2-9 on the stride's clock (StrideCycle 0.5 s, 40/10/40/10; guard.md: MaxSpeed 144 su/s, 72 su a cycle). 260
objects, 238 meshes, 207,615 triangles; one `muzzle` point, on wrist_r, at the lens's face (26 degrees inward, 4 up).

The laser is carried ready, as in the concept and the body sheet's fit check: the kit's GUARD_HOLD (the forearm level
in the laser's socket, the fist in its receiver), the laser on guard_body.laser_frame, its hoses on
guard_body.LASER_HOSE_TO to the pack's lower right corner. In the run the hold is carried with the chest, so the laser
and both hoses keep the idle's places on the chest in every frame, and the body's docstring's clearances hold: the
hoses touch only the laser's connectors and the pack (their tight route is the body sheet's, approved), 1.03 su or
more from anything that moves (the right hip actuator, frame 3); the laser is 0.73 su from the chest plate, 0.78 from
the belly plate, 3+ from the legs and the left arm. The free left hand pumps from HANG (PUMP; its limits there): the
upper arm from 24 degrees behind the hang to 12 in front about the shoulder-to-hub axis, so the hub stays on the
yoke's drop (drift 0.000 su), the elbow 43 degrees more bent throughout, the wrist travelling 4.5 su on the chest and
rising 1.9 su at the front. Measured in every rendered frame (tools/clear.py; tools/arm_in.py for the arm's own
joints): the forearm 0.06 su or more from the upper arm's lower rerebrace band, the elbow actuator on its idle seam,
the pauldron 0.01+ from the yoke's knuckle, the glove 0.02+ from the belt, pouches and hip belt (0.07 at frame 5, with
its one-degree nudge; the hang 0.12), the forearm 0.31+ from the belly plate.
The legs are 0.54+ apart, and nothing is below the pads' soles.

Departures and known contacts:
- `hide_in_sleeve` (guard_laser's note, from the kit's old guard()) is not called. guard_body.build(laser_arm=True)
  already leaves out the strut past the actuator and the wrist cuff, and the call would hide the approved body's
  0.8 su `fore_strut_r` stub.
- The swing steps over the hip belt between frames: at the elbow's limit (43 degrees; more sinks the forearm into the
  band) the glove would cross the belt's front with the arm 5 to 18 degrees behind the hang, which no run frame shows
  (the game draws only the 8). Frame 5 is turned one degree forward (PUMP's nudge) to clear it.
- Inherited from the faction's approved run, not this assembly's: the leaf spring sinks into the thigh's back 0.76
  su (frame 4, right) and 0.93 (frame 8, left), and the left thigh's flap enters torso_lower 0.44-0.49 su in frames
  2-3. The rerebrace bands sink up to 0.45-0.55 su into the torso at the armpit (idle 0.23-0.49), hidden.
- Against the concept, at az 305 and the painting's scale: width 0.54 of the height (the painting 0.54), the pads'
  spread 0.105 (0.104), the lens 0.52 down the figure (0.55). On screen the laser's tube (its red stripe's axis, the
  lens left out; tools/tube.py) is 6 degrees below level at az 305 against the painting's 17, and 16 at facing 2 (az
  315), 17-21 through the run there: the painting's angle. In the world it points 4 degrees up at the idle and level in the run (the 4.5-degree lean: 0.0 to -0.2).
  The hoses, routed to the pack, loop less visibly by the hip than in the painting.

At game size (tools/game_jobs.py, tools/game_an.py; the contract's reduce with the render tool's crisp; 16 facings,
idle and 8 run frames, blue and red):
- 64 px over 64 sub-pixel offsets: one piece in 9216 of 9216; team blue 25+ px and red 12+ px in every case; amber
  2+ px.
- The laser's red is in every facing and frame (facing 12, straight behind, 1-2 px, absent at 36 of its 576
  offsets).
- The green lens: facings 1-5 always, 0 and 6 at 565 and 556 of 576, 15 at 467, 8 at 405, 7 (behind the
  respirator) at 210, from behind (9-14) never.
- 128 px: one piece 144 of 144; the lens in every frame of facings 0-8 and 15, none from 9-14; the laser and amber
  everywhere.

Beside the Agent at native size he is 332-360 px to its 296-312, with 2-8 red laser px (the Agent none) and 6-13
amber px. The sheet is final.jpg (tools/final_sheet.py); the run is in run_final.gif and run_final_4k.gif.
"""
import math

from mathutils import Matrix, Vector

from kit import syndicate as S
from kit.components import agent_body, agent_unit as AU
from kit.components import guard_body, guard_head, guard_laser, syndicate_legs

K = S.GUARD_K                       # 1.05
SPEED = S.GUARD_SPEED               # guard.md: MaxSpeed 144 su/s
STRIDE_FRAMES = S.STRIDE_FRAMES     # 8
F = SPEED * S.CYCLE / S.REF_D       # 0.75: the run's reach and the hips' turn scale with the speed (the kit's rule)
HOLD = guard_body.HOLD              # the laser's hold: the kit's GUARD_HOLD, the brief's idle (the concept's)
HANG = guard_body.HANG              # the free left hand's hang (the body's: 0.4 su further out than the kit's)

# -- the run --------------------------------------------------------------------------------------------------------

# The pads' table: the Agent's (agent_unit.FOOT: the user's longer step, 1.44x the kit's reach), which the run scales
# by F like the kit's, so at 144 su/s each pad's table reaches -10.7..+8.25 su from the hips (measured at the pads:
# -10.54..+8.4; the kit's Guard: -7.1..+6.0) and
# every ground place the Agent's has, times 0.75: the planted pad keeps its place (its step back between frames 6 and
# 7 is the hips' advance, 3.6 su) and on the ground only moves forward.
FOOT = AU.FOOT
RAISE = AU.RAISE                    # the flight's top: the stride's time is the Agent's, so is the bound's height


def stride_places(speed=SPEED):
    """The hips' mean place along the path while each move frame shows (agent_unit.stride_places at the Guard's
    speed): 3.6, 18, 29.7, 33.3, 39.6, 54, 65.7, 69.3 su."""
    return AU.stride_places(speed)


def foot_table(table=None):
    """`table` (FOOT unless given) with its planted frames: AU.foot_table at the reference speed (S.REF_D a cycle),
    as run_legs scales the table by F: the planted pad steps back F x 4.8 = 3.6 su, the hips' advance."""
    return AU.foot_table(FOOT if table is None else table, speed=S.REF_D / S.CYCLE)


# The free (left) hand's pump, against the right leg. The left upper arm swings about the exoskeleton's shoulder axis,
# the line from the shoulder joint through its hub (guard_body.HUB, 2.1 su out), so the hub stays where the yoke's
# drop (built at the idle, on the chest) meets it; the forearm bends about the line from the elbow joint through the
# elbow actuator's middle (guard_body.EL_OUT out), so the actuator stays on the upper strut's end. From the idle's hang
# (HANG, carried with the chest): the swing `swing` degrees either way in step with the right pad's forward swing (the
# phase of its table's first harmonic, agent_unit.pump_phase) about `back` degrees behind the hang, the elbow bent
# `bend` degrees more than at the hang, `bend_k` more at the front of the swing (less, if negative).
# `nudge` {run frame index k: degrees}: an extra turn forward at that frame only.
# The limits (tools/arm_in.py, every frame): the forearm meets the upper arm's lower rerebrace band past 43 degrees of
# bend (55 sank it 1.5-1.6 su), so the elbow stays at 43; at that bend the glove crosses the hip belt's front wherever
# the arm is between about 5 and 18 degrees behind the hang; the pauldron closes on the yoke's knuckle as the arm swings
# forward (0.05 su at the hang, 0.01 at 12 degrees). The run shows only its 8 frames, so the swing steps over the belt
# between them: 12 degrees in front (frame 7), 6 behind at the swing's middle (frame 9; frame 5 nudged to 5, where
# the glove clears), 19 behind at frames 2 and 4, 24 at frame 3; the wrist travels 4.5 su on the chest and rises 1.9
# su at the front.
PUMP = dict(swing=18.0, back=6.0, bend=43.0, bend_k=0.0, nudge={3: 1.0})


def _turn_toward(sk, joint, axis, child, deg, toward=(1.0, 0.0, 0.0)):
    """Turns `joint` `deg` degrees about the world `axis` (su vectors), the sign that carries `child` toward
    `toward` for a positive `deg`."""
    j = S.U.base(sk.world(joint))
    c = S.U.base(sk.world(child)) - j
    probe = Matrix.Rotation(math.radians(1.0), 3, axis) @ c
    sign = 1.0 if (probe - c).dot(Vector(toward)) > 0 else -1.0
    sk.turn(joint, axis, sign * deg)


def run_legs(sk, k, table, raise_=None):
    """agent_unit.run_legs at the Guard's speed (the hips dropped and turned, the trunk leaning F x 6 degrees, each
    pad to its place, level; the whole figure raised RAISE at the flight's top)."""
    return AU.run_legs(sk, k, table, speed=SPEED, raise_=raise_)


def idle(sk):
    """The idle: the legs' stance (the kit's, the pads set apart on the ground), the laser's hold (HOLD: the forearm
    level, aimed 26 degrees inward and 4 up, the elbow out at the side), the left hand hanging (HANG)."""
    sk.reset()
    syndicate_legs.idle_stance(sk)
    S.pose_arms(sk, HOLD, hang=HANG)


def pump(sk, carry, k, table, p=None):
    """Run frame k's arms (`carry`: the chest's move from the idle): the laser's hold carried with the chest, so the
    laser and its hoses keep the idle's places on the chest; the left arm from its hang, carried with the chest,
    swung about the shoulder's axis and bent at the elbow (PUMP)."""
    p = dict(PUMP, **(p or {}))
    c = math.cos(2 * math.pi * (k - AU.pump_phase(table)) / STRIDE_FRAMES)
    S.pose_arms(sk, HOLD, carry, hang=HANG)
    fwd = carry.to_3x3().normalized() @ Vector((1.0, 0.0, 0.0))
    sh = S.U.base(sk.world('shoulder_l'))
    axis = (agent_body.at(sk, 'shoulder_l', guard_body.HUB['l']) - sh).normalized()
    _turn_toward(sk, 'shoulder_l', axis, 'elbow_l', p['swing'] * c - p['back'] + p.get('nudge', {}).get(k, 0.0), fwd)
    el = S.U.base(sk.world('elbow_l'))
    act = agent_body.at(sk, 'elbow_l', agent_body._rest(sk, 'elbow_l') + Vector((0.0, guard_body.EL_OUT, 0.0)))
    hinge = (act - el).normalized()
    _turn_toward(sk, 'elbow_l', hinge, 'wrist_l', p['bend'] + p['bend_k'] * (1.0 + c) / 2, fwd)


def animate(sk, table, start=2, pump_p=None, raise_=None):
    """Keys the run with `table` at timeline frames start..start+7: the legs (run_legs), the laser carried with the
    chest, the left hand pumping."""
    sk.reset()
    idle(sk)
    sk.world('chest')
    chest_idle = sk.obj['chest'].matrix_world.copy()
    for k in range(STRIDE_FRAMES):
        run_legs(sk, k, table, raise_)
        sk.world_rot('chest')                             # brings the chest's world matrix up to date
        pump(sk, sk.obj['chest'].matrix_world @ chest_idle.inverted(), k, table, pump_p)
        sk.key(start + k)


# -- the build --------------------------------------------------------------------------------------------------------

def materials():
    """The components' own materials (the faction's come from kit/syndicate.py)."""
    out = {}
    for m in (syndicate_legs, guard_body, guard_head, guard_laser):
        out.update(m.materials())
    return out


INFO = {}                           # the last build's laser frame and muzzle (for the tools)


def hold_laser(sk, M):
    """In the posed idle: the laser on the right forearm (guard_body.laser_frame: the wrist's frame slid
    guard_laser.ASSEMBLY_SLIDE forward), hung on wrist_r with its `muzzle` point at the lens's face (+X along the
    lens's axis); its two hoses on to the pack's lower right corner (guard_body.LASER_HOSE_TO), hung on the chest."""
    frame = guard_body.laser_frame(sk)
    objs = guard_laser.laser(sk, M, frame=frame, hoses=True, hose_to=guard_body.LASER_HOSE_TO)
    for o in objs:
        if o.type == 'EMPTY':                             # the contract's `muzzle`
            o.rotation_mode = 'QUATERNION'
            o.rotation_quaternion = frame.to_quaternion()
        sk.attach_posed(o, 'chest' if '_hose' in o.name else 'wrist_r')
    INFO.update(muzzle=list(frame @ Vector(guard_laser.MUZZLE)), axis=list(frame.col[0].xyz.normalized()))
    return objs


def check_muzzle(sk, objs):
    """The unit carries exactly one `muzzle` point (in a clean scene named `muzzle`; in the shared live scene,
    where other models hold that name, Blender's `muzzle.NNN`), at the lens's face with its +X along the lens's
    axis, on wrist_r."""
    import bpy
    root = sk.obj['chest']
    while root.parent is not None:
        root = root.parent
    mine = [o for o in root.children_recursive if o.type == 'EMPTY' and o.name.split('.')[0] == 'muzzle']
    assert len(mine) == 1, 'muzzle points: %s' % sorted(o.name for o in mine)
    m = mine[0]
    holder = bpy.data.objects.get('muzzle')
    assert m.name == 'muzzle' or (holder is not None and holder is not m), m.name
    assert m.parent is sk.obj['wrist_r'], 'the muzzle is not on wrist_r'
    return m


def build(sk, M, animate_run=True, table=None, pump_p=None, raise_=None):
    """The Guard on the faction's skeleton `sk` (live.show(..., faction='syndicate', pose='rest')): every component
    built at rest, then the idle posed, the body's posed parts (the yoke's drops) and the laser placed, the idle keyed
    at frame 1 and the run at 2-9 (`table`: the pads' table, FOOT unless given). Returns the meshes."""
    before = set(sk.part.children_recursive)
    syndicate_legs.build(sk, M, k=K, stance=None)
    out = guard_body.build(sk, M, fist=('r',), laser_arm=True, stance=False)
    out += guard_head.build(sk, M)
    idle(sk)
    out += guard_body.posed(sk, M)
    objs = hold_laser(sk, M)
    out += [o for o in objs if o.type == 'MESH']
    check_muzzle(sk, objs)
    if not animate_run:
        return out
    sk.key(1)
    animate(sk, foot_table(table), pump_p=pump_p, raise_=raise_)
    sk.reset()
    idle(sk)
    return [o for o in set(sk.part.children_recursive) - before if o.type == 'MESH'] or out
