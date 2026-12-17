"""A biped's skeleton, idle stance and run: the machinery every infantry model shares (art/kit/README.md).

The rest pose and proportions are the infantry block-out's (art/studies/0005_infantry/figures*.py), the humans at
35 su to the top of the head; a family drawn at another size scales every place by one factor (`geo.Units`, the
Colonists 1.1). Front +X, the figure's left +Y, places in base su. The idle stance: left foot forward, right back,
the shoulders square. The move: a run of 8 frames on the stride's clock.

A unit's model builds its meshes at the rest pose, attaches each to a joint (`Skeleton.attach`), and calls `animate`
with its hands' holds: frame 1 the idle, frames 2 to 9 the move (asset.toml: `idle` frames [1, 1], `move` frames
[2, 9], clock "stride"). Weapons are attached at the idle pose, inside `animate`, by the unit's `attach` callback.
"""
import math

from mathutils import Matrix

from kit.rig import Skeleton

# The rest pose: standing straight, arms hanging. Base su.
PELVIS = (0.1, 0.0, 18.6)
HIP = 1.8                        # each hip's distance from the middle
KNEE_Z, ANKLE_Z = 10.3, 1.5      # thigh 8.3, shin 8.8
SPINE, CHEST, NECK, HEAD = (0.1, 0.0, 19.8), (0.2, 0.0, 23.0), (0.25, 0.0, 28.0), (0.45, 0.0, 30.6)
SHOULDER = (0.2, 3.7, 27.8)
ELBOW_DZ, WRIST_DZ = 5.7, 5.1    # upper arm, forearm

# The idle stance (the block-out's): left foot forward, right back.
ANKLES = {'l': (3.0, 2.9, ANKLE_Z), 'r': (-2.8, -3.1, ANKLE_Z)}
TOE_OUT = {'l': 10.0, 'r': -18.0}
KNEE_POLE = {'l': (12.0, 3.5, 11.0), 'r': (8.0, -4.5, 11.0)}
PELVIS_DROP, PELVIS_YAW = 0.4, -6.0   # degrees about +Z: the left hip a little forward

SIDES = (('l', 1), ('r', -1))


def rest(side):
    """A side's rest joints, base su: hip, knee, ankle, shoulder, elbow, wrist."""
    s = 1 if side == 'l' else -1
    x, sy, z = SHOULDER
    return {'hip': (PELVIS[0], s * HIP, PELVIS[2]), 'knee': (PELVIS[0], s * HIP, KNEE_Z),
            'ankle': (PELVIS[0], s * HIP, ANKLE_Z), 'shoulder': (x, s * sy, z),
            'elbow': (x, s * (sy + 0.3), z - ELBOW_DZ), 'wrist': (x, s * (sy + 0.4), z - ELBOW_DZ - WRIST_DZ)}


def skeleton(body, units, extra=()):
    """The joints under the part `body`; `extra` adds (name, at, parent) joints (the Colonists' tail)."""
    sk = Skeleton(body, units)
    sk.joint('pelvis', PELVIS)
    sk.joint('spine', SPINE, 'pelvis')
    sk.joint('chest', CHEST, 'spine')
    sk.joint('neck', NECK, 'chest')
    sk.joint('head', HEAD, 'neck')
    for side, s in SIDES:
        r = rest(side)
        sk.joint(f'hip_{side}', r['hip'], 'pelvis')
        sk.joint(f'knee_{side}', r['knee'], f'hip_{side}')
        sk.joint(f'ankle_{side}', r['ankle'], f'knee_{side}')
        sk.joint(f'shoulder_{side}', r['shoulder'], 'chest')
        sk.joint(f'elbow_{side}', r['elbow'], f'shoulder_{side}')
        sk.joint(f'wrist_{side}', r['wrist'], f'elbow_{side}')
    for name, at, parent in extra:
        sk.joint(name, at, parent)
    return sk


def stance(sk):
    """The idle's legs and trunk."""
    sk.reset()
    sk.move('pelvis', (0, 0, -PELVIS_DROP))
    sk.turn('pelvis', (0, 0, 1), PELVIS_YAW)
    for side in 'lr':
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', ANKLES[side], KNEE_POLE[side], (0, 1, 0))
        sk.set_world_rot(f'ankle_{side}', Matrix.Rotation(math.radians(TOE_OUT[side]), 3, 'Z').to_quaternion())
    sk.turn('chest', (0, 0, 1), -PELVIS_YAW)       # the shoulders square to the front


# A free hand (no hold): at the idle it hangs by the thigh, a little forward; in the run it pumps against its leg.
HANG = {'l': ((1.0, 4.4, 17.2), (-8.0, 6.0, 22.0)), 'r': ((1.0, -4.4, 17.2), (-8.0, -6.0, 22.0))}


def arms(sk, units, hold, carry=None, swing=None):
    """The hands: each side's wrist to its hold (place, elbow pole; base su, the idle's frame), or hanging free.
    `carry` (a 4x4 matrix, Blender units) moves the idle's holds along with the chest; `swing` (base su) pumps a
    free hand in the run: the left hand that far forward, the right as far back."""
    for side, s in (('r', -1), ('l', 1)):
        if side in hold:
            target, pole = hold[side]
            if carry is not None:
                target, pole = units.base(carry @ units.p(target)), units.base(carry @ units.p(pole))
        else:
            (x, y, z), pole = HANG[side]
            target = (x, y, z)
            if swing is not None:
                d = swing if side == 'l' else -swing
                target = (x + 0.9 + d, y - s * 0.6, z + 3.2 + 0.25 * abs(d))
                pole = (-8.0, s * 6.0, 20.0)
            if carry is not None:
                target, pole = units.base(carry @ units.p(target)), units.base(carry @ units.p(pole))
        sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', target, pole, (0, -1, 0))


# The move, on the stride's clock (systems/units.md > StrideMovement; contract > A walk on the stride's clock): its
# frames span one StrideCycle evenly, 8 for the default stride's 4 parts (StrideCycle 0.5 s, StridePattern 40% /
# 10% / 40% / 10%). At 176 su/s a cycle covers 88 su, two footfalls of 44 su: a run. Each foot is planted through a
# slow part (the left in frames 2-3, the right in 6-7), so it barely slides while the body creeps 10%, and pushes off
# into the fast part after it, both feet in the air while the body covers its 40%. A planted foot steps back from
# +5.3 to +0.9 su ahead of the hips as the body passes over it. A slower unit's feet reach less far (`speed`).
STRIDE_FRAMES = 8
REF_SPEED = 176.0
# The right foot, per frame: x ahead of the hips, lift above its planted height (base su), toes-down pitch (degrees).
# The left foot is four frames on.
FOOT = [(-6.5, 0.6, 35), (-12.0, 4.5, 50), (-8.5, 7.5, 20), (-1.5, 7.0, 0),
        (5.5, 4.0, -10), (9.0, 2.0, -5), (5.3, 0.0, 0), (0.9, 0.0, 0)]
DROP = [0.5, 0.0, 1.0, 1.3, 0.5, 0.0, 1.0, 1.3]     # the pelvis below its rest height: low on a planted foot
TRACK = 1.9                                          # each foot's distance from the middle line
LEAN = 9.0                                           # the trunk leaning into the run, degrees


def run_legs(sk, k, chest_turn=0.0, speed=REF_SPEED):
    """The run's legs and trunk at frame k (0-7). Returns the hips' yaw (degrees), for parts that swing with it."""
    sk.reset()
    f = speed / REF_SPEED
    yaw = -7.0 * f * math.cos(2 * math.pi * (k - 1.5) / STRIDE_FRAMES)   # the hips turn with the legs
    sk.move('pelvis', (0, 0, -DROP[k] * min(1.0, f)))
    sk.turn('pelvis', (0, 0, 1), yaw)
    sk.turn('spine', (0, 1, 0), LEAN * min(1.0, f))
    sk.turn('chest', (0, 0, 1), chest_turn - 0.6 * yaw)
    for side, s, kk in (('r', -1, k), ('l', 1, (k + 4) % STRIDE_FRAMES)):
        x, lift, pitch = FOOT[kk]
        x, lift = x * f, lift * min(1.0, f) ** 0.5
        target = (PELVIS[0] + x, s * TRACK, ANKLE_Z + lift)
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', target, (x + 12.0, s * TRACK, 12.0), (0, 1, 0))
        sk.set_world_rot(f'ankle_{side}', Matrix.Rotation(math.radians(pitch), 3, 'Y').to_quaternion())
    return yaw


def animate(sk, units, hold, chest_turn=0.0, attach=None, extra=None, speed=REF_SPEED):
    """Keys the idle at frame 1 and the run at frames 2-9. `hold`: the hands' places on the weapon (per side 'l', 'r':
    wrist place and elbow pole, base su; a side left out hangs free and pumps in the run). `chest_turn`: the idle's
    chest turn about +Z (a rifle held bladed). `attach()` hangs the weapons on the idle pose, before it is keyed.
    `extra(sk, k, yaw)` poses more joints in run frame k (a tail). `speed`: the unit's MaxSpeed, su/s."""
    stance(sk)
    sk.turn('chest', (0, 0, 1), chest_turn)
    arms(sk, units, hold)
    if attach:
        attach()
    sk.key(1)
    chest_idle = sk.obj['chest'].matrix_world.copy()
    f = speed / REF_SPEED
    for k in range(STRIDE_FRAMES):
        yaw = run_legs(sk, k, chest_turn, speed)
        if extra:
            extra(sk, k, yaw)
        sk.world_rot('chest')                             # brings the chest's world matrix up to date
        swing = 0.45 * FOOT[k][0] * f                     # the right foot forward, the left hand forward
        arms(sk, units, hold, sk.obj['chest'].matrix_world @ chest_idle.inverted(), swing)
        sk.key(2 + k)
