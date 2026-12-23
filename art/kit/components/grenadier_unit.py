"""The Syndicate's Grenadier assembled from its components (step 4 of the asset workflow): the exoskeleton legs
(`syndicate_legs` at k 0.92), the body (`grenadier_body`), the head (`grenadier_head`) and the grenade launcher worn as
a sleeve on the right forearm (`grenadier_launcher`), on the faction's skeleton at the Grenadier's build
(kit/syndicate.py, GREN_K 0.92).

Shown with live.show('grenadier_unit', faction='syndicate', pose='rest', src=<this file>): the idle at frame 1, the run
at 2-9 on the stride's clock (StrideCycle 0.5 s, 40/10/40/10; MaxSpeed 192, grenadier.md: tied with the Agent, so 96 su
a cycle and the Agent's `stride_places`, FOOT, foot_table, run_legs and flight-top RAISE, the user's longer step). The
components are imported, none copied, none reshaped or re-coloured: 226 meshes, 184k triangles. The legs'
`_holster_mount` is dropped (no holster). The body and head await approval: a re-run builds whatever their files hold
(every component is executed afresh from its file, see `fresh`; `body_src`, `head_src` build drafts).

The hold (the kit's GREN_HOLD, the body's fit check, the concept): the right forearm level in the sleeve, 20 degrees
inward, the elbow at the side, the fist closed in the sleeve; the left arm hanging straight (HANG_STRAIGHT). The
sleeve's fit is the body's: the forearm 0.006 su clear of the cuff, the fist 0.20, the fore strut 0.08, the wrist lug
0.06 (the launcher's own section planes). The `muzzle` (one, 0.1 su past the face) at (12.4, -0.9, 29.0) su, the shot
20 degrees inward and 20 up. In the run the idle's hold is carried with the chest, as the Guard's laser (the kit's
GREN_RUN_HOLD, the elbow 1.1 su further out, is not used: the launcher keeps the idle's place on the chest, and the
sleeve's fit is the idle's in every frame, the arm within 0.0001 su of it). The left hand pumps in step with the
right leg, by his own PUMP (below): the elbow 1.0-1.3 su out from the shoulder, the upper arm 12-14 degrees out from
the side (the Agent's PUMP, which he first had, flared it 3.9-4.5 su and 43-65 degrees: a flapping elbow from the
front, the review of 2026-12-22).

The clearances (tools/clear.py, the idle and every run frame, least, su): the launcher 0.054 from the lowest shell,
0.081 from the hip belt's front (frames 7-8, the pelvis turning under the carried chest), 0.33 from the waist, 0.76
from the right leg's pouch flap, 3.7 from the pack, 5.7 from the head; the left arm 0.114 from the bandolier (frame 3),
0.32 from the hip belt, 0.24 from the left leg (the idle's hip hub), 0.34 from the pack's left cell (frame 3); the
shells 0.49 from the thigh; the pads apart by 0.65. Nothing crosses, but at the left shoulder the pump's upper arm
dips up to 0.077 into the yoke (the Agent's 0.085), its cap and strut up to 0.16 into the yoke's knuckle and leg
(tools/clear.py depth; the idle's own seams there go to 0.28; with the Agent's pump the strut and piston went 0.21);
and the legs' own contacts (spring and thigh pocket 0.23, the thigh flap and torso 0.53: the Agent's 0.27, 0.53). The
bandolier's end touches the torso's lower part in the run (the chest turning on the pelvis; 0.04 clear in the idle).

At game size (tools/game_an.py: the contract's reduce and the render tool's crisp, 16 facings, 9 frames): one piece in
all 2304 cases at 64 px (16 sub-pixel offsets) and 144 at 128; the team colour in every facing, frame and offset (blue
at least 18 px at 64, red 5); the green lens (the right eye: the design's one green eye) from his right side round
the front (facings 15, 0-7, in every frame; 0, 5, 6 lose it at 3-4% of offsets, 7 at 26%, 15 at 31%), at his left side (8) only at some
offsets (the head hides it), none from behind (9-13; 14 at a few offsets); the bronze shells 2-9 px at 64 in facings
1-11, hidden by the launcher arm and the pack from his right and right-back (12-15, 0);
the amber in 13 of 16 facings (none from the front, 3-5); the launcher adds 5-33 px to the outline at 64 (329 over the
16 idle facings), lighter than the figure (median luma 60-84 against 53-63). Beside the Agent the outlines overlap
IoU 0.85 at 64 (0.76-0.91): from the front (facings 3-6) the carry cannot part them (the forearm is held
down by the lowest shell); the bronze bandolier and the lighter launcher do (the sheet's section 6).

Against the concept (facing 2, 8 px per su): IoU 0.80; the elbow on the painting's, the forearm 25 degrees on screen
(about 28), the barrel 9 (8.5); the muzzle 1.6 su further out (the approved launcher's length); the figure 4% taller
(the pads), the lens 0.6 su lower. The concept's cables from the pack to the launcher are not built (the approved
body and launcher have none).
"""
import importlib.util
import math
import os
import sys

import bpy
from mathutils import Vector

import kit.components as _pkg
from kit import syndicate as S

# -- the components, fresh from their files -----------------------------------------------------------------------
# The live Blender's sys.modules may hold a helper's older draft under a component's name (live.show reloads only the
# repository's modules, never a draft loaded from scratch): built from it, the Grenadier's shells stood 1.1 su off
# the body's. So every component this unit builds on is executed afresh from its file (the repository's, or a draft's
# given to `fresh`), each importing the others' fresh instances, and installed under its name only while this module
# loads or builds (`_installed`), then put back.
REPO = os.path.dirname(os.path.abspath(_pkg.__file__))
NAMES = ('syndicate_legs', 'agent_body', 'agent_head', 'agent_pickaxe', 'guard_laser', 'grenadier_launcher',
         'grenadier_body', 'grenadier_head', 'agent_unit')      # each after those it imports
_MISSING = object()


class _installed:
    """Installs `mods` ({name: module}) as kit.components.<name> (sys.modules and the package's attribute) for a
    `with` block, then restores what was there."""

    def __init__(self, mods):
        self.mods, self.saved = mods, {}

    def put(self, n, m):
        full = 'kit.components.' + n
        if n not in self.saved:
            self.saved[n] = (sys.modules.get(full, _MISSING), _pkg.__dict__.get(n, _MISSING))
        sys.modules[full] = m
        setattr(_pkg, n, m)

    def __enter__(self):
        for n, m in self.mods.items():
            self.put(n, m)
        return self

    def __exit__(self, *exc):
        for n, (m, a) in self.saved.items():
            full = 'kit.components.' + n
            if m is _MISSING:
                sys.modules.pop(full, None)
            else:
                sys.modules[full] = m
            if a is _MISSING:
                _pkg.__dict__.pop(n, None)
            else:
                setattr(_pkg, n, a)
        return False


def fresh(src=None):
    """The components (NAMES) executed afresh: from the repository, or `src` {name: file} for drafts."""
    mods = {}
    with _installed({}) as inst:
        for n in NAMES:
            path = (src or {}).get(n) or os.path.join(REPO, n + '.py')
            spec = importlib.util.spec_from_file_location('kit.components.' + n, path)
            m = importlib.util.module_from_spec(spec)
            inst.put(n, m)
            spec.loader.exec_module(m)
            mods[n] = m
    return mods


MODS = fresh()
AU = MODS['agent_unit']
grenadier_body, grenadier_head = MODS['grenadier_body'], MODS['grenadier_head']
grenadier_launcher, syndicate_legs = MODS['grenadier_launcher'], MODS['syndicate_legs']

K = S.GREN_K                        # 0.92
SPEED = S.GREN_SPEED                # grenadier.md: MaxSpeed 192 su/s (tied with the Agent, the fastest infantry)
STRIDE_FRAMES = S.STRIDE_FRAMES     # 8
HOLD = grenadier_body.HOLD          # the launcher's hold (kit GREN_HOLD): the brief's and the concept's idle
RUN_HOLD = grenadier_body.RUN_HOLD  # the kit's run hold (the elbow 1.1 su further out), kept for the comparison
HANG = S.HANG_STRAIGHT              # the free left arm hangs straight at the side (the concept; the kit's)

# -- the run --------------------------------------------------------------------------------------------------------
# The stride is the default (StrideCycle 0.5 s, 40/10/40/10) at 192 su/s, as the Agent's: 96 su a cycle, the body's
# places per frame agent_unit.stride_places: 4.8, 24, 39.6, 44.4, 52.8, 72, 87.6, 92.4. So the pads' table, its
# planted frames and the flight's top are the Agent's (the user's longer step).
FOOT = AU.FOOT
RAISE = AU.RAISE


def stride_places(speed=SPEED):
    """The hips' mean place along the path while each move frame shows (agent_unit.stride_places at his speed)."""
    return AU.stride_places(speed)


def foot_table(table=None):
    """`table` (FOOT unless given) with its planted frames from the stride (agent_unit.foot_table at his speed)."""
    return AU.foot_table(FOOT if table is None else table, speed=SPEED)


def run_legs(sk, k, table, raise_=None):
    """agent_unit.run_legs at his speed: the hips dropped and turned, the trunk leaning, each pad to its place, level;
    the whole figure raised RAISE at the flight's top."""
    return AU.run_legs(sk, k, table, speed=SPEED, raise_=raise_)


# The free (left) hand's pump in the run, against the right leg: agent_unit's scheme (a symmetric swing in step with
# the right pad's, the wrist `amp` su either side of `xc` ahead of the hips, at `z` lifted `zr` x its swing's share^2
# at either end, `y` out from the middle, the elbow bent toward `pole`; the idle's frame, carried with the chest), with
# his own values. The Agent's (y 6.4, the pole out at y 16) flare the elbow 3.9-4.5 su out from the shoulder, the upper
# arm 43-65 degrees out to the side: from the front (facings 3-5) a flapping elbow (the review, 2026-12-22; the Agent's
# approved run keeps them). Here the wrist runs 5.2 out, a little further forward (xc 3.0) and lower (z 26.8), and
# the elbow bends back toward a pole behind the arm (-10, 6, 26): the elbow 1.0-1.3 su out, the upper arm 12-14
# degrees out from the chest's down line (the frontal plane) and swinging 43 back to 5 forward (the Agent's: 56 to 4).
PUMP = dict(AU.PUMP, y=5.2, z=26.8, xc=3.0, pole=(-10.0, 6.0, 26.0))


# -- the build --------------------------------------------------------------------------------------------------------

def materials():
    """The components' own materials (the faction's come from kit/syndicate.py)."""
    out = {}
    for m in (syndicate_legs, grenadier_body, grenadier_head, grenadier_launcher):
        out.update(m.materials())
    return out


INFO = {}                           # the last build's launcher frame and muzzle (for the tools)


def _draft_materials(mod, M):
    """A draft's own materials, made afresh and put in M under their keys (live.show's naming and remapping), so a
    draft's new or changed material is the one built."""
    for k, m in mod.materials().items():
        name = 'cmp:syndicate:' + k
        old = bpy.data.materials.get(name)
        if old is not None and old != m:
            old.user_remap(m)
            bpy.data.materials.remove(old)
        m.name = name
        M[k] = m


def idle(sk, hold=None):
    """The idle: the legs' stance (the kit's, the pads set apart on the ground), the launcher's hold (HOLD: the right
    forearm level in the sleeve, 20 degrees inward, the elbow at the side), the left arm hanging straight (HANG)."""
    sk.reset()
    syndicate_legs.idle_stance(sk)
    S.pose_arms(sk, hold or HOLD, hang=HANG)


def wear_launcher(sk, M, body):
    """In the posed idle: the launcher on the right forearm (grenadier_body.launcher_frame: its ELBOW at the elbow
    joint, its X along the forearm, Z up), hung on wrist_r with its `muzzle` point (0.1 su past the muzzle's face on
    the tube's axis, +X along the shot)."""
    frame = body.launcher_frame(sk)
    objs = grenadier_launcher.launcher(sk, M, frame=frame)
    for o in objs:
        sk.attach_posed(o, 'wrist_r')
    GL = grenadier_launcher
    INFO.update(frame=[list(r) for r in frame], muzzle=list(frame @ Vector(GL.MUZZLE)),
                shot=list(frame.to_3x3() @ Vector(GL.MUZZLE_DIR)))
    return objs


def pump(sk, carry, k, table, hold, p=None):
    """Run frame k's arms (`carry`: the chest's move from the idle): the launcher's hold carried with the chest, so
    the launcher keeps the idle's place on the chest (as the Guard's laser); the left hand pumping (PUMP) by IK."""
    p = dict(PUMP, **(p or {}))
    S.pose_arms(sk, {'r': hold['r']}, carry, hang=HANG)
    c = math.cos(2 * math.pi * (k - AU.pump_phase(table)) / STRIDE_FRAMES)
    target = (p['xc'] + p['amp'] * c, p['y'], p['z'] + p['zr'] * p['amp'] * c * c)
    t, q = (S.U.base(carry @ S.U.p(v)) for v in (target, p['pole']))
    sk.ik('shoulder_l', 'elbow_l', 'wrist_l', t, q, (0, -1, 0))


def animate(sk, table, start=2, pump_p=None, raise_=None, hold=None, run_hold=None):
    """Keys the run with `table` at timeline frames start..start+7: the legs (run_legs), the launcher's arm carried
    with the chest (`run_hold`: the idle's hold unless given), the left hand pumping."""
    sk.reset()
    idle(sk, hold)
    sk.world('chest')
    chest_idle = sk.obj['chest'].matrix_world.copy()
    for k in range(STRIDE_FRAMES):
        run_legs(sk, k, table, raise_)
        sk.world_rot('chest')                             # brings the chest's world matrix up to date
        pump(sk, sk.obj['chest'].matrix_world @ chest_idle.inverted(), k, table, run_hold or hold or HOLD, pump_p)
        sk.key(start + k)


def build(sk, M, animate_run=True, table=None, pump_p=None, raise_=None, hold=None, run_hold=None, body_src=None,
          head_src=None, variants=()):
    """The Grenadier on the faction's skeleton `sk` (live.show(..., faction='syndicate', pose='rest')): every
    component built at rest (the legs' `_holster_mount` dropped: the Grenadier has no holster), then the idle posed,
    the body's posed parts (the yoke's legs) and the launcher placed, the idle keyed at frame 1 and the run at 2-9.
    `table`: the pads' table (FOOT unless given); `hold`, `run_hold`: the right arm's holds (HOLD; the run carries
    the idle's unless given: 'kit' for the kit's RUN_HOLD); `pump_p`, `raise_`: PUMP's and RAISE's overrides;
    `body_src`, `head_src`: a draft body's or head's module file, built in place of the repo's (a draft head beside a
    draft body reads the draft's HEAD_DROP and hose); `variants`: more runs to key, (start frame, run_hold, pump
    overrides). Returns the meshes."""
    mods = MODS
    if body_src or head_src:
        mods = fresh({n: p for n, p in (('grenadier_body', body_src), ('grenadier_head', head_src)) if p})
        for n in ('grenadier_body', 'grenadier_head'):
            _draft_materials(mods[n], M)
    with _installed(mods):
        return _build(sk, M, mods['grenadier_body'], mods['grenadier_head'], animate_run, table, pump_p, raise_,
                      hold, run_hold, variants)


def _build(sk, M, body, head, animate_run, table, pump_p, raise_, hold, run_hold, variants):
    rh = RUN_HOLD if run_hold == 'kit' else run_hold
    before = set(sk.part.children_recursive)
    syndicate_legs.build(sk, M, k=K, stance=None)
    for o in [c for c in sk.obj['hip_r'].children if c.name.split('.')[0] == '_holster_mount']:
        bpy.data.objects.remove(o, do_unlink=True)        # the legs' point for the Agent's holster: none here
    body.build(sk, M, fist=('r',), stance=False)
    head.build(sk, M)
    idle(sk, hold)
    body.posed(sk, M)
    INFO.clear()
    wear_launcher(sk, M, body)
    if animate_run:
        sk.key(1)
        tab = foot_table(table)
        animate(sk, tab, pump_p=pump_p, raise_=raise_, hold=hold, run_hold=rh)
        for start, vh, pp in variants:
            animate(sk, tab, start=start, pump_p=pp, raise_=raise_, hold=hold,
                    run_hold=RUN_HOLD if vh == 'kit' else vh)
        sk.reset()
        idle(sk, hold)
    return [o for o in set(sk.part.children_recursive) - before if o.type == 'MESH']
