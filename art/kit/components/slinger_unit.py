"""The Slinger, assembled from the approved components (step 4 of the asset workflow): the Colonist's body, helmet
and tail, worn exactly as the Legionnaire wears them (kit.components.colonist_unit: the tail with its least section,
the approved idle and run), the Colonist's rifle, and the shoulder launcher (kit.components.slinger_launcher) on a
hinge behind his own left shoulder. build(sk, M, form='missile'|'rifle', animate=False), as colonist_unit.build.

The hinge. One pivot, PIVOT, on the chest (rest pose, base su: front +X, the figure's left +Y, up +Z), just behind
the top of the left shoulder; the pin's axis is the launcher's +Y, (-0.707, 0.707, 0): square to a swing plane turned
YAW = 45 degrees to the figure's left of the chest's front (the brief: both paintings show it so). Both forms are the
same rigid launcher, SL.on_hinge(PIVOT, axes(tilt)), turned about that pin only: tilt is forward from upright,
right-handed about the pin. Missile form: TILT 64 (aimed 26 degrees up, crossing behind the head; on screen at the
concepts' facing it slopes 20 degrees, the painting about 22); rifle form: 10 (stowed, leaning a little forward as
painted). The pin's place is held by the shoulder pad in front of it and the back behind and below it (forward along
the swing plane or toward the body, the raised launcher enters the pad; lower, the stowed one sinks), so its height is
a trade between the painted missile form and the stowed launcher's height: at 26.5 the raised launcher's mouths, band
and cage end land within about 1, 1 and 2 native px of the painting (the cage end high), and the stowed mouths stand
about 2.4 su (game) above the helmet (the brief: about 4). The stowed launcher's front ring still shows over the left
shoulder at the concepts' facing: the painted launcher has more barrel between band and ring than the component.

The mount (mount()): a plain boss in the launcher's dark gunmetal (the brief: its hinge hardware), coaxial with the
pin, standing out of the upper back behind the left armpit and taking the pin's inner end, with a round foot where it
meets the back (found by a ray to the rest torso). Being coaxial it is the same to the launcher at every angle of
the swing.

The hands. Rifle form: the Legionnaire (Rifle)'s hold and chest turn (colonist_unit.holds('rifle')). Missile form:
the left fist closes low on the launcher's handle by IK (GRIP_Z, nearer the painted fist; FIST_OFF beside its axis,
the elbow toward GRIP_POLE: forward and a little down), carried with the chest as the launcher is, so it stays on
the handle in every frame; the right hangs free in front of the holstered gun (HANG_R) and pumps in the run (pump():
biped's pump, its back swing cut to BACK so the arm stays in front of the gun, the elbow out to the side). The gun
is holstered at the right hip, unlit, as the Legionnaire (Sabre)'s; the Slinger wears no sabre. The head, missile
form: the Slinger's own (HEAD), turned right and raised so the visor faces the viewer at the concepts' facing; rifle
form: the Legionnaire (Rifle)'s.

Light: missile form, the launcher's mouths and core lit; rifle form, only its core (SL.gun lit=False) and the held
rifle as the Legionnaire's. Points: missile form, the launcher's three muzzles renamed to the contract's `muzzle`,
`muzzle.001`, `muzzle.002` (top, left, right: the salvo's order; `check_muzzles` asserts it after the build); rifle
form, the held rifle's `muzzle`.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

from kit import biped
from kit import legionnaire as L
from kit.components import colonist_body, colonist_helmet, colonist_rifle
from kit.components import colonist_unit as CU
from kit.components import slinger_launcher as SL
from kit.components.forms import mesh

SPEED = CU.SPEED

PIVOT = (-3.45, 4.1, 26.5)         # the hinge pin's middle, on the chest (rest pose)
YAW = 45.0                          # the swing's plane, turned to the figure's left of its front
TILT = {'missile': 64.0, 'rifle': 10.0}   # forward from upright about the pin
CHEST_TURN = {'missile': 0.0, 'rifle': L.CHEST_TURN['rifle']}
HEAD = {'missile': (-35.0, -15.0),  # the Slinger's own: turned 35 degrees right and raised 15 toward the aim, so the
                                    # visor faces the viewer at the concepts' facing as painted (both lenses)
        'rifle': (CU.HEAD_TURN['rifle'], L.HEAD_PITCH['rifle'])}   # the Legionnaire (Rifle)'s
GRIP_POLE = (9.0, 6.0, 25.0)        # the left elbow's pole, missile form: forward and a little down
# The missile form's free right hand (the brief: it hangs by the holstered gun and pumps in the run). biped's free
# hand (HANG, its pump) would hang it through the gun, which fills the hip's side from 3.4 to 7.6 su out and from the
# hip's middle to 3 su behind it; so it hangs in front of the gun, as painted, and its pump swings forward in full but
# back only partly, stopping in front of the gun.
HANG_R = ((3.2, -5.4, 17.5), (0.5, -10.0, 20.0))    # the idle's wrist and elbow pole (base su): in front of the gun
SWING = 0.45                        # the pump: su forward per su of the right foot back (biped's)
BACK = 0.1                          # the share of the back swing kept
RUN_POLE = (0.0, -12.0, 18.0)       # the run's elbow pole: out to the side, so the bent elbow passes beside the gun


def materials():
    """The launcher's own (the unit adds none)."""
    return SL.materials()


def axes(tilt, yaw=YAW):
    """The launcher's axes (columns: its +X toward the mouths, +Y across, +Z its back, away from the handle) at
    `tilt` degrees forward from upright, in the swing's plane turned `yaw` to the figure's left."""
    t, w = math.radians(tilt), math.radians(yaw)
    r = Matrix.Rotation(w, 3, 'Z')
    d = r @ Vector((math.sin(t), 0.0, math.cos(t)))
    f = r @ Vector((math.cos(t), 0.0, -math.sin(t)))
    y = r @ Vector((0.0, 1.0, 0.0))
    return Matrix((d, y, -f)).transposed()


def launcher_frame(tilt, pivot=None):
    return SL.on_hinge(pivot or PIVOT, axes(tilt))


def chest_point(sk, chest_turn, p):
    """A point fixed on the chest (base su, rest pose) where the idle puts it."""
    U = sk.u
    biped.stance(sk)
    sk.turn('chest', (0, 0, 1), chest_turn)
    sk.world_rot('chest')
    m = sk.obj['chest'].matrix_world @ Matrix.Translation(sk.rest['chest']).inverted()
    q = U.base(m @ U.p(p))
    sk.reset()
    return q


FIST_OFF = 0.3      # su: the fist's centre beside the handle's axis, toward the forearm (the launcher's -Y), so the
                    # handle lies across the fist toward the fingers and the wrist clears it
GRIP_Z = -3.35      # the fist's centre on the handle (launcher z): low on its free length (-1.5 to -3.97), just above
                    # the lip, nearer the painted fist than its middle (SL.GRIP)


def holds(sk, form, frame, grip_pole=None, fist_off=None):
    """The fists' places (base su, the idle's) and the elbows' poles: the rifle form's the Legionnaire (Rifle)'s; the
    missile form's left on the launcher's handle (on the chest). The missile form's right is left out: it hangs free
    by the holstered gun (biped.HANG) and pumps in the run (the brief)."""
    if form == 'rifle':
        return CU.holds('rifle')
    off = FIST_OFF if fist_off is None else fist_off
    grip = chest_point(sk, CHEST_TURN[form], frame @ Vector((SL.GRIP[0], -off, GRIP_Z)))
    return {'l': (grip, grip_pole or GRIP_POLE)}


# -- the mount ------------------------------------------------------------------------------------------------------

MOUNT_R = 0.36                      # the boss round the pin's inner end
MOUNT_FROM = SL.PIN_LEN / 2 + 0.04  # along the pin's axis from its middle, toward the body
FLANGE = (0.62, 0.18)               # the foot's radius and thickness, where the boss meets the back


def back_entry(torso, P, a, k):
    """How far from `P` along `a` (base su) a ray meets the rest torso's surface (the mesh `torso`, `k` Blender units
    per base su)."""
    tree = BVHTree.FromPolygons([v.co / k for v in torso.data.vertices], [tuple(p.vertices) for p in torso.data.polygons])
    hit = tree.ray_cast(Vector(P), Vector(a).normalized())
    return hit[3]


def mount(sk, M, torso, pivot=None):
    """The mount on the back: a plain boss in the launcher's dark gunmetal (its hinge hardware), coaxial with the hinge
    pin, standing out of the upper back behind the left armpit and taking the pin's inner end; a round foot where it
    meets the back. Coaxial with the pin, it is the same to the launcher at every angle of the swing, so the swing
    can't touch it."""
    P = Vector(pivot or PIVOT)
    a = -axes(0.0).col[1]                       # the pin's axis toward the body (the launcher's -Y)
    s0, r = MOUNT_FROM, MOUNT_R
    fr, ft = FLANGE
    entry = back_entry(torso, P, a, sk.u.k)
    s_f = entry - 0.2
    prof = [(s0, 0.0, 0), (s0, r - 0.08 - SL.SUPPORT, 0)] + SL._arc(s0 + 0.08, r - 0.08, 0.08, 180, 90, 0)
    prof += [(s0 + 0.08 + SL.SUPPORT, r, 0), (s_f - 0.06, r, 0)] + SL._arc(s_f - 0.06, r + 0.06, 0.06, 270, 360, 0)[1:]
    prof += [(s_f, fr - 0.06, 0)] + SL._arc(s_f + 0.06, fr - 0.06, 0.06, 180, 90, 0)[1:]
    prof += [(s_f + ft, fr, 0), (s_f + ft, r, 0), (entry + 0.5, r, 0), (entry + 0.5, 0.0, 0)]
    bm = SL.lathe(prof, segs=24)
    x = a.normalized()
    z = Vector((0.0, 0.0, 1.0))
    z = (z - z.dot(x) * x).normalized()
    m = Matrix((x, z.cross(x), z)).transposed().to_4x4()
    m.translation = P
    bmesh.ops.transform(bm, matrix=m, verts=bm.verts)
    SL._sharpen(bm)
    o = mesh(sk.u, 'launcher_mount', bm, [M['slinger_launcher_dark']])
    bm.free()
    sk.attach(o, 'chest')
    return o


# -- the run ----------------------------------------------------------------------------------------------------------

def pump(k, table, hang=None, back=None, run_pole=None):
    """The free right hand's wrist and elbow pole in run frame k (base su, the idle's chest frame): biped.arms' pump
    from `hang`, its back swing cut to `back`."""
    (x, y, z), _ = hang or HANG_R
    d = -SWING * table[k][0]
    d = d if d > 0 else d * (BACK if back is None else back)
    return (x + 0.9 + d, y + 0.6, z + 3.2 + 0.25 * abs(d)), run_pole or RUN_POLE


def keyframes(sk, hold, chest, attach, extra, free=None):
    """colonist_unit.animate_run (the Legionnaire's approved run: the idle at frame 1, the run at 2-9 on its stride),
    and the missile form's free right hand: hanging by the gun at the idle, pumping in the run (`free`: pump's options;
    None in the rifle form, which holds with both hands)."""
    U = sk.u
    table = CU.foot_table(U, SPEED)
    biped.stance(sk)
    sk.turn('chest', (0, 0, 1), chest)
    biped.arms(sk, U, dict(hold, r=free.get('hang') or HANG_R) if free is not None else hold)
    attach()
    sk.key(1)
    sk.world_rot('chest')
    chest_idle = sk.obj['chest'].matrix_world.copy()
    for k in range(CU.STRIDE_FRAMES):
        yaw = CU.run_legs(sk, k, table, chest)
        extra(sk, k, yaw)
        sk.world_rot('chest')
        run_hold = dict(hold, r=pump(k, table, **free)) if free is not None else hold
        biped.arms(sk, U, run_hold, sk.obj['chest'].matrix_world @ chest_idle.inverted())
        sk.key(2 + k)


# -- the build --------------------------------------------------------------------------------------------------------

def build(sk, M, form='missile', animate=False, pivot=None, tilt=None, with_mount=True, grip_pole=None, fist_off=None,
          hang=None, back=None, run_pole=None, head=None):
    """The Slinger in `form` ('missile' or 'rifle') on the skeleton `sk`: posed at the idle, or keyed (`animate`: the
    idle at frame 1, the run at 2-9). `pivot`, `tilt`: overrides for trials. Returns its meshes."""
    assert form in ('missile', 'rifle')
    U = sk.u
    out = colonist_body.build(sk, M, fist=True) + colonist_helmet.build(sk, M) + CU.tail_build(sk, M)
    frame = launcher_frame(TILT[form] if tilt is None else tilt, pivot)
    lit = form == 'missile'
    objs = SL.gun(sk, M, frame, lit=lit, name='launcher')
    for o in objs:
        if o.type == 'EMPTY':
            sk.attach_posed(o, 'chest')
        else:
            sk.attach(o, 'chest')
            out.append(o)
    named = []
    if lit:                                     # the contract's points, in the salvo's order: top, left, right
        pts = {o.name.split('.')[0]: o for o in objs if o.type == 'EMPTY'}
        for i, n in enumerate(SL.MUZZLE_NAMES):
            pts[n].name = MUZZLE_CONTRACT[i]
            named.append(pts[n])
    if with_mount:
        torso = next(o for o in out if o.name.split('.')[0] == 'torso_upper')
        out.append(mount(sk, M, torso, pivot))
    chest = CHEST_TURN[form]
    hold = L.fist_hold(sk, chest, holds(sk, form, frame, grip_pole, fist_off))
    head = head or HEAD[form]

    def attach():
        L.pose_head(sk, *head)
        if form == 'missile':
            away = colonist_rifle.gun(sk, M, CU.holstered_rifle_frame(), lit=False, muzzle_point=False)
            for o in away:
                sk.attach_posed(o, 'pelvis')
            out.extend(away)
        else:
            held = colonist_rifle.gun(sk, M, CU.held_rifle_frame(), lit=True, muzzle_point=True)
            for o in held:
                sk.attach_posed(o, 'wrist_r')
            out.extend(held)

    if animate:
        free = dict(hang=hang, back=back, run_pole=run_pole) if form == 'missile' else None
        keyframes(sk, hold, chest, attach, L.head_turn(*head, then=CU.tail_swing), free)
    else:
        biped.stance(sk)
        sk.turn('chest', (0, 0, 1), chest)
        biped.arms(sk, U, dict(hold, r=hang or HANG_R) if form == 'missile' else hold)
        attach()
    if lit:
        check_muzzles(sk, named, frame)
    return out


MUZZLE_CONTRACT = ('muzzle', 'muzzle.001', 'muzzle.002')    # the contract's names, the salvo's order


def check_muzzles(sk, named, frame):
    """After the build (missile form): the unit carries exactly three muzzle points, named for the contract in the
    salvo's order (top, left, right) and each at its own barrel's mouth. In a clean scene (the export) the names must
    be exact; in the shared live scene, where other models already hold those names, Blender adds its own suffixes,
    so there a point may carry another `muzzle.NNN` as long as the contract's name is taken by an object of another
    model."""
    (y0, z0), (y1, z1), (y2, z2) = SL.BARRELS
    assert z0 > max(z1, z2) and y1 > 0 > y2, 'the launcher\'s barrels are no longer top, left (+y), right'
    root = sk.obj['chest']
    while root.parent is not None:
        root = root.parent
    mine = [o for o in root.children_recursive if o.type == 'EMPTY' and o.name.split('.')[0] == 'muzzle']
    assert len(named) == 3 and len(mine) == 3 and {o.name for o in mine} == {o.name for o in named}, \
        'muzzle points: %s' % sorted(o.name for o in mine)
    for i, o in enumerate(named):
        want = MUZZLE_CONTRACT[i]
        holder = bpy.data.objects.get(want)
        assert o.name == want or (holder is not None and holder.name not in {m.name for m in mine}), \
            'muzzle %d (%s) is named %s' % (i, SL.MUZZLE_NAMES[i], o.name)
        at = sk.u.p(frame @ Vector(SL.MUZZLES[i]))
        assert (o.matrix_basis.translation - at).length < 1e-5, '%s is not at the %s mouth' % (o.name, SL.MUZZLE_NAMES[i])
