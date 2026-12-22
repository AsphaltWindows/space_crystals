"""The Slinger, assembled from the approved components (step 4 of the asset workflow): the Colonist's body, helmet
and tail, worn exactly as the Legionnaire wears them (kit.components.colonist_unit: the tail with its least section,
the approved idle and run), the Colonist's rifle, and the shoulder launcher (kit.components.slinger_launcher) at SCALE
(85%) of the component's size, on a pin over his left shoulder. build(sk, M, form='missile'|'rifle', animate=False),
as colonist_unit.build.

The hinge (the user's review of the first assembly: the launcher a bit too large; stowed, higher on the back; raised,
pointing forward, a departure from the missile painting's raised-and-crossed launcher). One pin, PIVOT, on the chest
(rest pose, base su: front +X, the figure's left +Y, up +Z), across the shoulders: its axis is the figure's +Y, so the
launcher swings in the figure's own front-back plane (YAW 0). Both forms are the same rigid launcher,
SL.on_hinge(PIVOT, axes(tilt) * SCALE), turned about that pin only: tilt is forward from upright. Rifle form: TILT 6,
upright on the back and out to the left of the torso, the mouths 4.1 su above the helmet (the first assembly's 2.4).
Missile form: TILT 86, over the left shoulder aimed forward 4 degrees up, the cage behind the shoulder.

The mount (mount()): a boss in the launcher's dark gunmetal (the brief: its hinge hardware), coaxial with the pin and
taking its inner end, so the swing can't touch it, thickening past the launcher's reach, on a post as thick down to
the trapezius behind the left guard, a web in the bend and a round foot where it meets the body.

The hands. Rifle form: the Legionnaire (Rifle)'s hold and chest turn (colonist_unit.holds('rifle')). Missile form: no
chest turn; the left fist closes low on the launcher's handle by IK (GRIP_Z; FIST_OFF beside its axis, outward), the
elbow toward GRIP_POLE, down and forward, tucked in under the grip; the wrist rests on the handle's foot. The fist is
carried with the chest as the launcher is, so it stays on the handle in every frame. The right hangs free in front of
the holstered gun (HANG_R) and pumps in the run (pump(): biped's pump, its back swing cut to BACK so the arm stays
beside the gun, the elbow out to the side). The gun is holstered at the right hip, unlit, as the Legionnaire
(Sabre)'s; the Slinger wears no sabre. The head, missile form: forward along the aim (HEAD 0, 0); rifle form: the
Legionnaire (Rifle)'s.

Light: missile form, the launcher's mouths and core lit; rifle form, only its core (SL.gun lit=False) and the held
rifle as the Legionnaire's. Points: missile form, the launcher's three muzzles renamed to the contract's `muzzle`,
`muzzle.001`, `muzzle.002` (top, left, right: the salvo's order), each with its +X along its barrel (`check_muzzles`
asserts it after the build); rifle form, the held rifle's `muzzle`.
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
from kit.components.forms import merge, mesh

SPEED = CU.SPEED

SCALE = 0.85                        # the launcher on the unit, of the component's size (the user: a bit too large)
# The hinge (base su, the chest's rest frame): the pin across the shoulders (its axis the figure's +Y), so the launcher
# swings in the figure's front-back plane (YAW 0). x, z: the stowed cage clear of the back and the left guard, the
# raised handle in front of the guard (hingefit.fine); y: 1.25 su further out than the fit's least (4.28, the raised
# cage 0.86 clear of the helmet's fin), so the stowed launcher stands out to the left of the torso (the Fable review).
PIVOT = (-1.6, 5.53, 30.0)
YAW = 0.0                           # the swing's plane: the figure's own front-back plane
TILT = {'missile': 86.0, 'rifle': 6.0}    # forward from upright about the pin: aimed 4 degrees up; stowed upright
CHEST_TURN = {'missile': 0.0, 'rifle': L.CHEST_TURN['rifle']}
HEAD = {'missile': (0.0, 0.0),      # looking along the aim
        'rifle': (CU.HEAD_TURN['rifle'], L.HEAD_PITCH['rifle'])}   # the Legionnaire (Rifle)'s
GRIP_POLE = (5.0, 9.5, 21.0)        # the left elbow's pole, missile form: down, forward and a little out, so the
                                    # elbow tucks in under the grip (1.1 su past the guard's side, not 3.6)
# The missile form's free right hand (the brief: it hangs by the holstered gun and pumps in the run). biped's free
# hand (HANG, its pump) would hang it through the gun, which fills the hip's side from 3.4 to 7.6 su out and from the
# hip's middle to 3 su behind it; so it hangs in front of the gun, as painted, and its pump swings forward in full but
# back only by half, stopping beside the gun.
HANG_R = ((3.2, -5.4, 17.5), (0.5, -10.0, 20.0))    # the idle's wrist and elbow pole (base su): in front of the gun
SWING = 0.45                        # the pump: su forward per su of the right foot back (biped's)
BACK = 0.5                          # the share of the back swing kept: enough that in the run the forearm stays over
                                    # the gun's top seen from behind (at 0.1 the gun stood apart at 128 px, facing 7,
                                    # frame 7, even moved in), not so much that it swings into the gun
RUN_POLE = (0.0, -12.0, 18.0)       # the run's elbow pole: out to the side, so the bent elbow passes beside the gun
HOLSTER = (0.3, 0.6)                # the holstered gun moved from colonist_unit's place, in and up (su): seen from
                                    # behind in the run it stood apart from the hip at 128 px; further in, the right
                                    # thigh's swing meets it (0.11 su clear here)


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
    """The launcher's frame: SL.on_hinge with the component scaled by SCALE about its pin."""
    return SL.on_hinge(pivot or PIVOT, axes(tilt) * SCALE)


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


FIST_OFF = -0.75    # su: the fist's centre beside the handle's axis, toward the forearm (the launcher's +Y, outward),
                    # so the handle lies across the fist toward the fingers and the forearm passes beside its foot
GRIP_Z = -3.7       # the fist's centre on the handle (launcher z): low on its free length (-1.5 to -3.97), just above
                    # the foot, which the wrist rests on


def holds(sk, form, frame, grip_pole=None, fist_off=None, grip_z=None):
    """The fists' places (base su, the idle's) and the elbows' poles: the rifle form's the Legionnaire (Rifle)'s; the
    missile form's left on the launcher's handle (on the chest). The missile form's right is left out: it hangs free
    in front of the holstered gun (HANG_R) and pumps in the run (pump(); the brief)."""
    if form == 'rifle':
        return CU.holds('rifle')
    off = FIST_OFF if fist_off is None else fist_off
    grip = chest_point(sk, CHEST_TURN[form], frame @ Vector((SL.GRIP[0], -off, GRIP_Z if grip_z is None else grip_z)))
    return {'l': (grip, grip_pole or GRIP_POLE)}


# -- the mount ------------------------------------------------------------------------------------------------------

MOUNT_R = 0.36                      # the boss round the pin's inner end (scaled with the launcher): within the
                                    # launcher's reach it stays this thin, clear of the front ring as it turns
MOUNT_R2 = 0.62                     # the boss's radius past the launcher's reach (its rings' radius), and the post's
STEP = SL.R_RING + 0.2              # where the boss thickens (along the pin's axis from its middle, before scaling)
MOUNT_FROM = SL.PIN_LEN / 2 + 0.04  # along the pin's axis from its middle, toward the body
BOSS_TO = 2.35                      # the boss runs in along the pin's axis to here (y, base su): inside the left guard
FOOT = (-0.2, 2.2, -1.5)            # the post's aim, from the pin (x, z) and at y: down onto the trapezius behind it
FLANGE = (0.95, 0.2)                # the foot's radius and thickness, where the post meets the shoulder
GUSSET = (0.5, 0.55, 0.55)          # the web in the bend between boss and post: its length along the boss and along
                                    # the post (su, before scaling), its thickness (of the boss's radius)


def _along(prof, start, axis, segs=24):
    """SL.lathe's solid of revolution (about its X) laid along `axis` from `start` (base su)."""
    bm = SL.lathe(prof, segs=segs)
    x = Vector(axis).normalized()
    z = Vector((0.0, 0.0, 1.0)) if abs(x.z) < 0.9 else Vector((1.0, 0.0, 0.0))
    z = (z - z.dot(x) * x).normalized()
    m = Matrix((x, z.cross(x), z)).transposed().to_4x4()
    m.translation = Vector(start)
    bmesh.ops.transform(bm, matrix=m, verts=bm.verts)
    return bm


def _gusset(B, a, u, g1, g2, t):
    """A flat triangular web (a prism) in the bend at B between the boss (running back along -a) and the post (along
    u): its corners B, B - a g1, B + u g2, `t` thick."""
    bm = bmesh.new()
    n = a.cross(u).normalized() * (t / 2)
    tri = (B, B - a * g1, B + u * g2)
    lo = [bm.verts.new(p - n) for p in tri]
    hi = [bm.verts.new(p + n) for p in tri]
    bm.faces.new(lo[::-1])
    bm.faces.new(hi)
    for i in range(3):
        j = (i + 1) % 3
        bm.faces.new((lo[i], lo[j], hi[j], hi[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = False
    return bm


def mount(sk, M, torso, pivot=None):
    """The mount: a boss in the launcher's dark gunmetal (its hinge hardware), coaxial with the pin and taking its inner
    end (so the swing can't touch it), on a short post down to the top of the left shoulder behind the guard, with a
    round foot where it meets the body (the nearest point of the rest torso's back to FOOT). Past the launcher's reach
    the boss thickens (MOUNT_R2), the post as thick, with a web in the bend (GUSSET): one solid bracket."""
    s = SCALE
    P = Vector(pivot or PIVOT)
    a = -axes(0.0).col[1]                       # the pin's axis toward the body (the launcher's -Y)
    r = MOUNT_R * s
    s0 = MOUNT_FROM * s
    s1 = max(P.y - BOSS_TO, s0 + 0.5)
    fr, ft = FLANGE[0] * s, FLANGE[1] * s
    r2, st = MOUNT_R2 * s, max(STEP * s, s0 + 0.3)
    boss = [(s0, 0.0, 0), (s0, r - 0.08 - SL.SUPPORT, 0)] + SL._arc(s0 + 0.08, r - 0.08, 0.08, 180, 90, 0)
    boss += [(s0 + 0.08 + SL.SUPPORT, r, 0), (st, r, 0), (st + (r2 - r), r2, 0), (s1 - 0.08 - SL.SUPPORT, r2, 0)]
    boss += SL._arc(s1 - 0.08, r2 - 0.08, 0.08, 90, 0, 0) + [(s1, r2 - 0.08 - SL.SUPPORT, 0), (s1, 0.0, 0)]
    B = P + a * (s1 - r2)                       # the post leaves the boss's inner end
    k = sk.u.k
    vs = [v.co / k for v in torso.data.vertices]
    back = [tuple(p.vertices) for p in torso.data.polygons if p.center.x / k < -1.4 and p.center.y / k < 2.6]
    tree = BVHTree.FromPolygons(vs, back)       # the trapezius behind the guard
    T, _, _, _ = tree.find_nearest(Vector((P.x + FOOT[0], FOOT[1], P.z + FOOT[2])))
    d = (T - B).length
    u = (T - B).normalized()
    rp = r2
    f0 = d - 0.2
    post = [(0.0, 0.0, 0), (0.0, rp, 0), (f0 - 0.06, rp, 0)] + SL._arc(f0 - 0.06, rp + 0.06, 0.06, 270, 360, 0)[1:]
    post += [(f0, fr - 0.06, 0)] + SL._arc(f0 + 0.06, fr - 0.06, 0.06, 180, 90, 0)[1:]
    post += [(f0 + ft, fr, 0), (f0 + ft, rp, 0), (d + 0.5, rp, 0), (d + 0.5, 0.0, 0)]
    bm = _along(boss, P, a)
    b2 = _along(post, B, u)
    g1, g2, gt = GUSSET
    b3 = _gusset(B, a, u, g1 * s + r2, g2 * s + r2, gt * r2)
    bm = merge(bm, b2, b3)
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

def holster_frame(holster=None):
    """colonist_unit's holstered gun frame, moved by HOLSTER."""
    dy, dz = holster or HOLSTER
    return Matrix.Translation((0.0, dy, dz)) @ CU.holstered_rifle_frame()


def build(sk, M, form='missile', animate=False, pivot=None, tilt=None, with_mount=True, grip_pole=None, fist_off=None,
          hang=None, back=None, run_pole=None, head=None, grip_z=None, holster=None):
    """The Slinger in `form` ('missile' or 'rifle') on the skeleton `sk`: posed at the idle, or keyed (`animate`: the
    idle at frame 1, the run at 2-9). `pivot`, `tilt` and the rest: overrides for
    trials. Returns its meshes."""
    assert form in ('missile', 'rifle')
    U = sk.u
    out = colonist_body.build(sk, M, fist=True) + colonist_helmet.build(sk, M) + CU.tail_build(sk, M)
    pivot = pivot or PIVOT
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
        q = axes(TILT[form] if tilt is None else tilt).to_quaternion()
        for i, n in enumerate(SL.MUZZLE_NAMES):
            pts[n].name = MUZZLE_CONTRACT[i]
            pts[n].rotation_mode = 'QUATERNION'
            pts[n].rotation_quaternion = q      # +X out of the mouth, along the barrels (4 degrees up)
            named.append(pts[n])
    if with_mount:
        torso = next(o for o in out if o.name.split('.')[0] == 'torso_upper')
        out.append(mount(sk, M, torso, pivot))
    chest = CHEST_TURN[form]
    hold = L.fist_hold(sk, chest, holds(sk, form, frame, grip_pole, fist_off, grip_z))
    head = head or HEAD[form]

    def attach():
        L.pose_head(sk, *head)
        if form == 'missile':
            away = colonist_rifle.gun(sk, M, holster_frame(holster), lit=False, muzzle_point=False)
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
    salvo's order (top, left, right), each at its own barrel's mouth with its +X along the barrel. In a clean scene
    (the export) the names must be exact; in the shared live scene, where other models already hold those names,
    Blender adds its own suffixes, so there a point may carry another `muzzle.NNN` as long as the contract's name is
    taken by an object of another model."""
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
        along = frame.to_3x3().col[0].normalized()
        assert (o.matrix_basis.to_3x3().col[0] - along).length < 1e-5, '%s does not point along its barrel' % o.name
