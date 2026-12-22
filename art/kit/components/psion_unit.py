"""The Psion, assembled from the components (step 4 of the asset workflow): psion_body (with fists), psion_head,
psion_glaive, and the Legionnaire's tail (colonist_unit.tail_build: its least section) in the Psion's skin #4a5878
(psion_body_skin, the head's and the neck's) without the tail's pearl ring (it cut the belt; the views draw none).
build(sk, M, animate=False): the idle, or keyed (`animate`: the idle at timeline frame 1, the run at 2-9 on the
stride's clock, asset.toml: idle [1, 1], move [2, 9] clock "stride"). One part, `body`; no points (melee).

The head. psion_body.set_back runs first (the body's build calls it too; it is done once): the neck, the shoulders
and so the head joint stand 0.8 su behind the biped's. psion_head builds at the biped's places and attaches with
rig.attach, which reads the shifted rest and would leave it 0.8 su forward of the neck; so each head mesh is hung on
the set-back `head` joint at minus the joint's rest place as it was before set_back (psion_head's note). In the stance:
the head joint at (-0.35, 0, 30.2), the brow at x 2.17 (the head's 2.97 less 0.8), the body's neck top at (-0.1, 0,
30.8) r 1.15 inside the head.

The stance: the Psion's own (psion_body.stance: the views' feet, the left forward), the shoulders square; the head
turned HEAD_TURN (20 degrees) to its right, toward the camera at the concept's facing, as the painting has it (the
Art Director), and its chin raised HEAD_PITCH (11 degrees), so the forehead plate and the face meet the game camera
(the Opus review: at 64 px the plate peaked at luma 140 over 5 px against the concept's 206 over 6). At the concept's
facing, the idle, the contract's reduce with the G3 step, the medians over 16 offsets, straight-chinned / raised: at
64 px the plate 8 / 10 px, its peak luma 193 / 205, 4 / 5 px over 120; the face 6 / 9 px; at 128 the plate 23 / 29
px, 15 / 18 over 120, the face 23 / 34. The locks, hung for the head straight, went 0.13 su into the left guard and
0.3-0.4 into the trunk when turned rigidly with it; so they hang on the neck and only their part on the scalp turns
with the head (LOCKS_BAND, a hook to the head joint weighted by height): their contacts with the body are the straight
head's (none in the trunk, 0.004 from the right guard, 0.14 from the left), turned and raised alike; the throat stays
in the body's collar (the seam hidden from every side).

The hold (FISTS, the old kit's GLAIVE_FISTS, fitted to the painting): the right fist at the right hip (4.8, -2.4,
21.2), the left before the chest (8.0, 2.5, 26.5); the glaive's frame through both (its HANDS on them, the shaft 7.9 su
between them), its +Z the vertical's part across the shaft, so the blade curves up in the plane of the shaft and the
vertical (psion_glaive's assembly note): the butt out by the right knee at (0.5, -8.9, 14.1), the blade up to the
front-left. At the concept's facing (camera azimuth 315, facing 2) the butt, fists, guard and tip land within 0.9,
0.9, 0.7, 0.3 and 1.6 native px of the painting's. The fists close by IK (the wrist set back 0.9 su along the forearm,
legionnaire.FIST), the elbows toward the old kit's poles; each wrist is then rolled about its forearm so the fist's
grip (the hand's +X, the thumb's side) lies along the haft (ROLL). The shaft's axis runs inside each fist for 0.6 su
either side of its HANDS point, the fist's middle 0.05-0.08 su off the axis, in every frame. The glaive hangs on the
chest (attach_posed at the idle), and the holds are carried with the chest in the run, so both fists stay on it.
The guards' and the skirt's follow (psion_body.follow) run after the arms and legs are posed, every frame.

The run (colonist_unit's, the Legionnaire's approved): biped's 8 frames, colonist_unit's feet with the toe-off and
high-knee fixes, at the Psion's MaxSpeed 192 su/s and the default stride (StrideCycle 0.5 s, 40/10/40/10): a cycle of
96 su, two footfalls of 48. The feet in the air reach 192/176 further (biped.run_legs' rule); the planted frames
come from the stride (colonist_unit.foot_table): each planted sole keeps its ground place over its two frames (the
left at 46.76 su in frames 4-5, the right at 94.76 in 8-9); the toe-off clears the ground by 0.13 su. The tail swings
as the Legionnaire's (colonist_unit.tail_swing), turned as below. The head, turned as at the idle, follows the chest.

The tail and the skirt. psion_body's short plate (skirt_back) rides on the tail's joint over its root, 0.1 su off it,
and the rear stacks stand apart round it: the tail clears them at the idle with no turn (TAIL_LEFT 0). In the run it
turns toward its own left TAIL_GIVE 0.3 degree per degree the right half of the skirt swings back with the trailing
thigh (frame 3: 27 degrees, the turn -8), which keeps it 0.31 su off the right stack and 0.45 off the leading leg.

Clearances, the idle and the 8 run frames (base su; the least over the frames): the glaive from the skirt 0.71 (frame
6), the legs 1.61, the trunk 1.95, the arms 1.37 (but the fists, and the forearms' rounded ends, inside the fists),
the guards 5.36, the head 7.56, the locks 3.87, the tail 5.47; the locks from the right guard 0.004 (the views' stance:
0.10), the left 0.14, the trunk 0.002; the arms from the skirt 1.45, the hands 1.54; the tail from the short plate
0.10 (it rides on the tail's joint), the rear stacks 0.18 (frame 5), the legs 0.45 (frame 3); the plate from the glaive
5.79, the legs 0.59 (frame 7); the plate's top edge tucks under the belt (0.03 su in frame 3) and the left stack's top
tier (0.12, frame 7) and the lower back (0.10, frame 4), hidden. Overlaps of the components' own (found by the Opus
review; none reads as a poke-through at the game camera): the left half's front top tier into the belly plate 0.30 su
(frames 2, 9); the right upper arm into the back plate 0.53; the left guard into the back plate 0.46; the left
forearm's end into the shaft 0.21; the right thigh into the inside of the left half's front tiers 0.135 (frames 5-6);
the left thigh into the inside of the left half's rear tiers 0.137 at the idle (its front tiers 0.05).

Game size (the contract's reduce: hard alpha at half coverage, linear mean, the stage's G3 shrink; 16 facings x the
idle and 8 run frames x 16 sub-pixel offsets), with psion_glaive's blade 1.0 su thick and its shaft 1.0 across (the
Colonists' least section; at 0.85 and 0.86 the glaive broke in 24 of 144 views at 64 px, where the camera lies in the
blade's plane): one piece in 143 of 144 views at 64 px per tile and in all 144 at 128 (the blade's very tip leaves a 1
px bit at one offset: facing 0 in frame 6 at 64); the team colour in every view (64 px: 11 px or more; 128: 49); the
blade's light in every view (64: 4 px or more, least where the blade points at the camera, facing 6; 128: 15).

Places in base su at the biped's rest pose: front +X, the figure's left +Y.
"""
import math

import bpy
from mathutils import Matrix, Quaternion, Vector

from kit import biped, geo
from kit import legionnaire as L
from kit.components import colonist_unit as CU
from kit.components import psion_body as PB
from kit.components import psion_glaive as PG
from kit.components import psion_head as PH

SPEED = 192.0           # MaxSpeed, su/s (psion.md: tier 1)

# -- the hold -------------------------------------------------------------------------------------------------------

# Where each fist closes on the haft at the idle (base su, the stance's world) and its elbow's pole.
FISTS = {'r': ((4.8, -2.4, 21.2), (-3.0, -8.5, 21.0)), 'l': ((8.0, 2.5, 26.5), (3.0, 9.5, 21.5))}
HEAD_TURN = -20.0       # degrees about the vertical: the head turned toward its right, to the camera at the concept's
                        # facing, as the painting has it (the Art Director, 2026-12-22)
HEAD_PITCH = -11.0      # degrees about the head's own left-right axis, after the turn: the chin raised (pose_head bows
                        # by a positive pitch), so the forehead plate and the face face the game camera (the review)
ROLL = True             # each wrist rolled about its forearm so the fist's grip (its thumb toward the blade) lies
                        # along the haft


def materials():
    """The components' own (the unit adds none)."""
    M = {}
    M.update(PB.materials())
    M.update(PH.materials())
    M.update(PG.materials())
    return M


def glaive_frame(fists=None):
    """The glaive's frame in the model's (base su): its shaft through both fists (its HANDS on them), +Z the vertical's
    part across the shaft (the blade curving up), +Y = +Z x +X."""
    f = fists or FISTS
    fr, fl = Vector(f['r'][0]), Vector(f['l'][0])
    x = (fl - fr).normalized()
    z = Vector((0.0, 0.0, 1.0))
    z = (z - z.dot(x) * x).normalized()
    y = z.cross(x)
    m = Matrix((x, y, z)).transposed().to_4x4()
    m.translation = fr - PG.HANDS[0][0] * x
    return m


def fist_hold(sk, fists):
    """The `hold` (per side: wrist place, elbow pole) that closes each fist on its point, in the Psion's stance."""
    U = sk.u
    PB.stance(sk)
    hold = {}
    for side, (fist, pole) in fists.items():
        target, wrist = Vector(fist), Vector(fist)
        for _ in range(6):
            sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', wrist, pole, (0, -1, 0))
            elbow = U.base(sk.world(f'elbow_{side}'))
            wrist = target - L.FIST * (target - elbow).normalized()
        hold[side] = (tuple(wrist), tuple(pole))
    sk.reset()
    return hold


def roll_fists(sk, shaft):
    """Rolls each wrist about its forearm so the fist's grip axis (the hand's own +X, the thumb's side) lies along
    the haft's direction `shaft` (world) as near as the forearm allows."""
    for side in 'lr':
        w = sk.obj[f'wrist_{side}']
        q = sk.world_rot(f'wrist_{side}')
        fore = (sk.world(f'wrist_{side}') - sk.world(f'elbow_{side}')).normalized()
        gx = q @ Vector((1.0, 0.0, 0.0))
        gx = (gx - gx.dot(fore) * fore).normalized()
        want = Vector(shaft) - Vector(shaft).dot(fore) * fore
        if want.length < 1e-6:
            continue
        want.normalize()
        ang = math.atan2(gx.cross(want).dot(fore), gx.dot(want))
        sk.set_world_rot(f'wrist_{side}', Quaternion(fore, ang) @ q)


# The locks were hung for the head straight ahead, lying on the shoulders, the guards, the chest and the back; turned
# rigidly with the head (HEAD_TURN) they went 0.13 su into the left guard and 0.3-0.4 into the trunk. So they hang on
# the neck, and the head turns only their part on the scalp: each vertex follows the head joint by a weight easing from
# 0 below LOCKS_BAND[0] to 1 above LOCKS_BAND[1] (base su, the views' heights): a hook to the head joint.
LOCKS_BAND = (29.9, 31.4)


def locks_follow(sk, objs, band=None):
    """Rehangs the head's locks (and their wraps) on the neck, keeping their place, and hooks their part on the
    scalp to the head joint by a weight easing over `band` (call at rest, before any pose)."""
    import bpy as _bpy
    from kit import rig
    lo, hi = band or LOCKS_BAND
    U = sk.u
    off = Vector((PB.SET_BACK * U.k, 0.0, 0.0))
    lift = biped.PELVIS_DROP                    # the meshes stand at rest heights, the band is the views' (stance)
    sk.reset()
    for o in objs:
        o.parent = sk.obj['neck']
        o.location = -(sk.rest['neck'] + off)
        vg = o.vertex_groups.new(name='turn')
        for v in o.data.vertices:
            t = min(1.0, max(0.0, (v.co.z / U.k - lift - lo) / (hi - lo)))
            vg.add([v.index], t * t * (3 - 2 * t), 'REPLACE')
        m = o.modifiers.new('turn', 'HOOK')
        m.object = sk.obj['head']
        m.vertex_group = 'turn'
        m.falloff_type = 'NONE'
        m.strength = 1.0
    rig.update()
    for o in objs:
        o.modifiers['turn'].matrix_inverse = sk.obj['head'].matrix_world.inverted() @ o.matrix_world


# -- the run --------------------------------------------------------------------------------------------------------

def foot_table(units, speed=SPEED):
    """colonist_unit's feet (the Legionnaire's approved run) at the Psion's speed: the feet in the air reach further
    by speed / 176 (biped.run_legs' rule), the planted frames from the stride (colonist_unit.foot_table)."""
    f = speed / CU.SPEED
    table = [None if e is None else (e[0] * f, e[1], e[2]) for e in CU.FOOT]
    places = CU.stride_places(speed)
    step = (places[7] - places[6]) / (units.k / geo.SU)
    table[6] = (CU.PLANT_MID + step / 2, 0.0, 0)
    table[7] = (CU.PLANT_MID - step / 2, 0.0, 0)
    return table


# The tail: colonist_unit's (the Legionnaire's: its line, and in the run its lift, its swing back and its turn against
# the hips). The body's short plate over its root rides on its joint, and the rear stacks stand apart, so it needs no
# turn of its own at the idle (TAIL_LEFT 0; it was -8 before the plate); in the run it turns toward its own left
# TAIL_GIVE degrees per degree the right half of the skirt swings back with the trailing thigh (frame 3: 27 degrees,
# the turn -8): 0.3 clears the right stack by 0.31 su and the leading leg by 0.45 there (0.1: 0.23 and 0.21).
TAIL_LEFT = 0.0
TAIL_GIVE = 0.3


def tail_turn(sk, give=None):
    """The tail turned toward its left (about the world's vertical through its root): TAIL_LEFT, and TAIL_GIVE per
    degree of the skirt's right half swung back (call after the skirt's follow)."""
    axis, angle = sk.obj['skirt_r'].rotation_quaternion.to_axis_angle()
    back = math.degrees(angle) if axis.y > 0 else 0.0
    sk.turn('tail', (0, 0, 1), TAIL_LEFT - (TAIL_GIVE if give is None else give) * back)


def pose_arms(sk, hold, shaft, carry=None):
    biped.arms(sk, sk.u, hold, carry)
    if ROLL:
        roll_fists(sk, shaft if carry is None else carry.to_3x3() @ shaft)
    PB.follow(sk)


# -- the build ------------------------------------------------------------------------------------------------------

def build(sk, M, animate=False, fists=None, views_arms=False, head_turn=HEAD_TURN, head_pitch=HEAD_PITCH,
          tail_give=None):
    """The Psion on the skeleton `sk` (rest pose): posed at the idle, or keyed (`animate`: the idle at frame 1, the
    run at 2-9 on the stride's clock). Returns its meshes."""
    U = sk.u
    fists = fists or FISTS
    PB.set_back(sk)                                     # before anything is attached (the body calls it too)
    out = PB.build(sk, M, fist=True)
    # the head: attached at the set-back joint keeping the biped's rest place (psion_head's docstring): attach() read
    # the shifted rest and would cancel the move
    rest0 = sk.rest['head'] + Vector((PB.SET_BACK * U.k, 0.0, 0.0))
    head = PH.build(sk, M)
    for o in head:
        o.location = -rest0
    out += head
    if LOCKS_BAND:
        locks_follow(sk, [o for o in head if o.name.split('.')[0] in ('psion_locks', 'psion_lock_wraps')])
    tail = CU.tail_build(sk, dict(M, skin=M['psion_body_skin']))
    for o in tail:
        if o.name.split('.')[0] == 'tail_collar':        # the pearl ring: the views have none (it cuts the belt)
            data = o.data
            bpy.data.objects.remove(o, do_unlink=True)
            bpy.data.meshes.remove(data)
        else:
            out.append(o)
    hold = fist_hold(sk, fists)
    gf = glaive_frame(fists)
    shaft = gf.to_3x3() @ Vector((1.0, 0.0, 0.0))

    PB.stance(sk)
    L.pose_head(sk, head_turn, head_pitch)
    tail_turn(sk, tail_give)
    if not views_arms:          # (views_arms: the views' hanging arms, a check of the components as approved)
        pose_arms(sk, hold, shaft)
    glaive = PG.glaive(sk, dict(M, pearl=M['psion_body_pearl']), gf)
    for o in glaive:
        sk.attach_posed(o, 'chest')
    out += glaive
    if not animate:
        return out
    sk.key(1)
    sk.world_rot('chest')
    chest_idle = sk.obj['chest'].matrix_world.copy()
    table = foot_table(U)
    for k in range(CU.STRIDE_FRAMES):
        yaw = CU.run_legs(sk, k, table)
        CU.tail_swing(sk, k, yaw)
        PB.follow(sk)
        tail_turn(sk, tail_give)
        L.pose_head(sk, head_turn, head_pitch)
        sk.world_rot('chest')
        carry = sk.obj['chest'].matrix_world @ chest_idle.inverted()
        pose_arms(sk, hold, shaft, carry)
        sk.key(2 + k)
    return out
