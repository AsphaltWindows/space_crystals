"""The Colonist soldiers assembled from the components (step 4 of the asset workflow): the body, the helmet and the
tail, with the weapons in the hands or put away. The Legionnaire: the sabre form, the sabre held two-handed at the
ready and the rifle holstered at the right hip; the rifle form, the rifle braced at the right shoulder and the sabre
sheathed at the right hip. (The Slinger adds the shoulder launcher: slinger_launcher, its assembly in progress.)

The holds come from the old kit (`kit.legionnaire`): the fists close on the weapons' own points (the rifle's GRIP and
FORE, the sabre's FISTS) by IK, the elbows toward their poles; the rifle form turns the chest 30 degrees (bladed),
which the body's three trunk segments take at the waist; the head turns as the concepts paint it.

The animations (step 6; the idle and the run approved by the user 2026-12-18, "Legionnaire looks good", with the
least sections below): `idle` timeline frame 1, the stance holding the weapon; `move` frames 2-9 on the stride's
clock (asset.toml: frames [2, 9], clock "stride"), biped's 8-frame run with the feet set from the Legionnaire's
stride (`-- the run`: planted soles keep their ground place, the toe-off clears the ground, the high knee clears the
sabre's pommel and the scabbard), both hands on the weapon carried with the chest, the tail's swing as the
assembly's (`tail_swing`).

Places in base su at the biped's rest pose: front +X, the figure's left +Y.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from kit import biped, geo
from kit import legionnaire as L
from kit.components import colonist_body, colonist_helmet, colonist_rifle, colonist_sabre, colonist_tail

SPEED = L.SPEED

# -- the rifle ----------------------------------------------------------------------------------------------------

# The old kit's frames placed its gun by the top of its grip; the component gun's frame is its own (the bore at z
# 1.76, the grip's top at about (-1.0, 0, 0.96)). Held: the bore where the old gun's was, the stock in the shoulder's
# pocket. Holstered: the grip's top where the old gun's was.
HELD_AT = (4.55, -2.5, 27.85 + 1.38 - colonist_rifle.BORE[2])
GRIP_TOP = Vector((-1.0, 0.0, 0.96))


def held_rifle_frame():
    m = Matrix.Identity(4)
    m.translation = HELD_AT
    return m


def holstered_rifle_frame():
    return L.holstered_rifle_frame() @ Matrix.Translation(-GRIP_TOP)


# -- the sabre ----------------------------------------------------------------------------------------------------

SABRE_LIFT, SABRE_SWING = 12.0, 10.0     # degrees: the sabre turned up and toward the figure's left on its fists


def sabre_frame(lift=None):
    """The sabre at the ready (L3-N-LC28): the hilt along the old hilt's line, its guard where the old kit's was, then
    the whole turned on the fists' midpoint, up SABRE_LIFT and toward the figure's left SABRE_SWING: the component's
    blade runs straight for its first third, so on the old line its tip fell 2.9 su below the old tip and the blade
    lay along the front-left facings' line of sight (3.6 native px there). Turned, it stands at about the painting's
    55-60 degrees on screen at the concept's facing (assembly review, Opus)."""
    x = L.HILT_DIR.normalized()
    z = L.TIP_DIR - L.TIP_DIR.dot(x) * x
    z.normalize()
    y = z.cross(x)
    m = Matrix((x, y, z)).transposed().to_4x4()
    m.translation = L.GUARD
    mid = m @ ((Vector(colonist_sabre.FISTS[0]) + Vector(colonist_sabre.FISTS[1])) / 2)
    hx = m.to_3x3() @ Vector((1.0, 0.0, 0.0))
    side = Vector((-hx.y, hx.x, 0.0)).normalized()
    r = Matrix.Rotation(math.radians(SABRE_SWING), 4, 'Z') @ Matrix.Rotation(math.radians(-(SABRE_LIFT if lift is None else lift)), 4, side)
    return Matrix.Translation(mid) @ r @ Matrix.Translation(-mid) @ m


SHEATH_MOUTH = Vector((0.9, -3.8, 19.4))         # the scabbard's mouth at the right hip (the old kit's at y -3.4,
                                                 # out 0.4 to clear the thigh in the run: Fable assembly review)
SHEATH_HILT = Vector((1.7, 0.35, 1.5))           # the hilt's line out of it, up and forward
SCABBARD = [(-1.75, -4.85, 17.0), (-4.0, -5.85, 14.2), (-5.6, -6.65, 11.6), (-6.5, -7.0, 9.6)]


def sheathed_frame():
    """The sheathed sabre's frame: its guard at the scabbard's mouth, its +X (toward the tip) into the scabbard, so
    the hilt points up and forward out of it."""
    x = -SHEATH_HILT.normalized()
    z = Vector((0.0, 0.0, 1.0)) - x.z * x
    z.normalize()
    y = z.cross(x)
    m = Matrix((x, y, z)).transposed().to_4x4()
    m.translation = SHEATH_MOUTH
    return m


SHEATH_GLOW = True     # the sheathed blade's light through the scabbard (the user, 2026-12-18: "can we have the sabre
                       # still glow while it's sheathed? I think that will make distinctions a little easier")


def sheathed_sabre(sk, M, glow=SHEATH_GLOW, scabbard_min=None):
    """The rifle form's sabre: the component's hilt (grip, guard, pommel) out of the scabbard's mouth at the right
    hip, the curved scabbard angled back and out behind the hip and curving down (the old kit's); with `glow` the
    scabbard glows with the blade's light (the blade's material), else it is the concept's pale scabbard."""
    U = sk.u
    scabbard_min = SCABBARD_MIN if scabbard_min is None else scabbard_min
    objs = colonist_sabre.sabre(sk, M, sheathed_frame(), name='sheath')
    keep = [o for o in objs if not o.name.startswith('sheath_blade')]
    for o in objs:
        if o not in keep:
            data = o.data
            bpy.data.objects.remove(o, do_unlink=True)
            bpy.data.meshes.remove(data)
    keep.append(tube_min('scabbard', [U.p(q) for q in [SHEATH_MOUTH] + SCABBARD], U.s(0.95), U.s(0.3),
                         M['sabre_blade'] if glow else M['scabbard'], segs=10, flat=0.5, up=(0.3, 0.0, 1.0),
                         rmin=U.s(scabbard_min / 2)))
    return keep


def tube_min(name, points, r0, r1, mat, segs=10, flat=1.0, up=(0.0, 0.0, 1.0), steps=4, power=1.0, rmin=0.0,
             ease=0.0, rtip=0.0):
    """geo.tube with a least section: each of the ellipse's two radii at least `rmin` (Blender units); with `ease`
    (Blender units) the least eases from `rmin` to `rtip` over the tube's last `ease` of length."""
    pts = geo._spline(points, steps)
    lengths = [0.0]
    for a, b in zip(pts, pts[1:]):
        lengths.append(lengths[-1] + (b - a).length)
    total = lengths[-1]
    upv = Vector(up)
    bm = bmesh.new()
    rings = []
    for i, p in enumerate(pts):
        t = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        n = upv - upv.dot(t) * t
        if n.length < 1e-6:
            n = t.orthogonal()
        n.normalize()
        bn = t.cross(n)
        r = r0 + (r1 - r0) * (lengths[i] / total) ** power
        k = min(1.0, (total - lengths[i]) / ease) if ease > 0 else 1.0
        least = rtip + (rmin - rtip) * k
        ra, rb = max(r, least), max(r * flat, least)
        rings.append([bm.verts.new(p + ra * math.cos(a) * n + rb * math.sin(a) * bn)
                      for a in (2 * math.pi * k / segs for k in range(segs))])
    for ra_, rb_ in zip(rings, rings[1:]):
        for k in range(segs):
            bm.faces.new((ra_[k], ra_[(k + 1) % segs], rb_[(k + 1) % segs], rb_[k]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    bm.normal_update()
    return geo._object(name, bm, mat)


# -- the tail at native size --------------------------------------------------------------------------------------

# The tail, the Colonists' clearest tell, is a line 1-2 px wide at game size (insights: keep it no thinner), but its
# lower half, 0.9 su across and under, broke into dashes under the contract's hard alpha (at az 270 and 315 in the
# previews; drawn alone, one piece at every sub-pixel offset in only 14 of the 144 facing-and-frame views). Checked
# as the blade (tail_stats.py: 16 facings x the idle and the 8 run frames x 16 offsets): a least section of 1.0 base
# su (1.1 drawn) both ways holds everywhere when it eases over the last `TAIL_EASE` su into a tip of `TAIL_TIP_MIN`
# (the measured tip's own size, so the point is the approved one, no blob); its neighbours (1.0-1.02 base, eased over
# 0.9-1.4 su into 0.5-0.65) hold too. Easing to nothing (the blade's way) cuts the hooked tip off; 0.95 base su is
# at the edge (fails a view eased over 1.4 su). Where the tail is thicker (its root and upper middle) it is unchanged.
TAIL_MIN = 1.0            # base su: the tail's least section (0: the approved tail)
TAIL_EASE = 1.4           # base su from the tip over which the least eases into the tip's
TAIL_TIP_MIN = 0.55       # base su: the least at the tip (the approved tip is 0.44 x 0.6 su and its ball 0.5 x 0.68)


def tail_build(sk, M, tail_min=None):
    """colonist_tail.build with a least section `tail_min` (base su; TAIL_MIN unless given, 0 the approved tail)."""
    tail_min = TAIL_MIN if tail_min is None else tail_min
    if not tail_min:
        return colonist_tail.build(sk, M)
    T, U = colonist_tail, sk.u
    tip_min = min(TAIL_TIP_MIN, tail_min)
    tube = tube_min('tail', [U.p(q) for q in T.PATH], U.s(T.RADIUS[0]), U.s(T.RADIUS[1]), M['skin'], segs=16,
                    steps=6, power=0.8, flat=T.FLAT, up=(1.0, 0.0, 0.0), rmin=U.s(tail_min / 2), ease=U.s(TAIL_EASE),
                    rtip=U.s(tip_min / 2))
    sk.attach(tube, 'tail')
    r = max(T.RADIUS[1] * 1.15, tip_min / 2)
    tip = T.mesh(U, 'tail_tip', T.field(U, 'tail_tip', [T.ell(T.PATH[-1], (r, r * T.FLAT, r))], res=0.05), [M['skin']])
    sk.attach(tip, 'tail')
    collar = T.mesh(U, 'tail_collar', T.ring_mesh(), [M['pearl']])
    sk.attach(collar, 'pelvis')
    return [tube, tip, collar]


# -- the blade at native size ---------------------------------------------------------------------------------------

# The held blade broke into dashes at native size (1 px a su): seen on its edge it is 0.4 su thick (colonist_sabre
# THIN 0.45 times its width), and even its width, 0.8-0.9 su, is under a native pixel, so under the contract's hard
# alpha (a pixel opaque where half of it is covered) a line that thin splits wherever it straddles two pixels. Checked
# offline (blade_check.py, stats.py: the blade drawn alone at 16 facings x the idle and 8 run frames x 16 sub-pixel
# offsets of the native grid): one factor for the whole blade fails even round (THIN 1.0: 68 of 144 views break at
# some offset; its tip, narrower than a pixel, comes off); a least thickness alone, the width kept, fails at 5 of 2304
# (1.0 su) and 2 (1.1); a least section both ways (round, `BLADE_MIN` across) up to `BLADE_TAPER` su from the tip,
# then easing into the measured point, holds everywhere at 1.0 base su (1.1 su drawn), and 0.95 fails one view.
BLADE_MIN = 1.0           # base su: the blade's least section, both across and along its width (0: the approved blade)
BLADE_TAPER = 2.0         # su from the tip over which the least section eases into the measured point
BLADE_EDGE = 95.0         # degrees round the convex edge its white runs on (the component's 75: 6 of the 16 faces;
                          # 95: 8): on the round section the white then shows as on the flat one, 13.6% of the
                          # blade's lit pixels from its right side at 40 degrees (13.0% before), 25% from 315 (19%)
SCABBARD_MIN = 1.0        # base su: the glowing scabbard's least section (its thin end was 0.66 x 0.33 su drawn)


def blade_mesh_min(U, M, frame, name='sabre', segs=16, thin=colonist_sabre.THIN, t_min=BLADE_MIN, taper=BLADE_TAPER,
                   edge=None):
    """colonist_sabre.blade_mesh with a least section: each of the lens's half-extents at least t_min / 2, the
    minimum easing to 0 over the last `taper` su so the point stays the measured one. Its curve, its width where wider,
    the white along the convex edge and the white tip as the component's."""
    line = colonist_sabre._blade_line()
    tip = line[-1].x
    bm = bmesh.new()
    rings = []
    for i, q in enumerate(line):
        a, b = line[max(i - 1, 0)], line[min(i + 1, len(line) - 1)]
        t = Vector((b.x - a.x, 0, b.y - a.y)).normalized()
        up = Vector((0, 0, 1)) - t.z * t
        up.normalize()
        across = t.cross(up)
        c, w = Vector((q.x, 0, q.y)), q.z
        least = min(1.0, max(0.0, (tip - q.x) / taper)) * t_min / 2
        wa, ha = max(w, least), max(w * thin, least)
        rings.append([bm.verts.new(c + wa * math.cos(a_) * up + ha * math.sin(a_) * across)
                      for a_ in (2 * math.pi * k / segs for k in range(segs))])
    for i, (ra, rb) in enumerate(zip(rings, rings[1:])):
        for k in range(segs):
            f = bm.faces.new((ra[k], ra[(k + 1) % segs], rb[(k + 1) % segs], rb[k]))
            mid = math.degrees(2 * math.pi * (k + 0.5) / segs)       # 0 the concave edge, 180 the convex one
            f.material_index = 1 if abs(mid - 180.0) < (edge or BLADE_EDGE) or line[i].x > colonist_sabre.WHITE_TIP else 0
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    bm.normal_update()
    bmesh.ops.transform(bm, matrix=frame, verts=bm.verts)
    return [colonist_sabre.mesh(U, name + '_blade', bm, [M['sabre_blade'], M['blade_core']])]


def held_sabre(sk, M, frame, thin=None, t_min=BLADE_MIN, edge=None):
    """The component's sabre placed by `frame`, its blade remade with the least section `t_min` (base su)."""
    objs = colonist_sabre.sabre(sk, M, frame, thin=thin or colonist_sabre.THIN)
    if not t_min:
        return objs
    out = []
    for o in objs:
        if o.name.startswith('sabre_blade'):
            data = o.data
            bpy.data.objects.remove(o, do_unlink=True)
            bpy.data.meshes.remove(data)
        else:
            out.append(o)
    return out + blade_mesh_min(sk.u, M, frame, thin=thin or colonist_sabre.THIN, t_min=t_min, edge=edge)


# -- the run ------------------------------------------------------------------------------------------------------

# The move on the stride's clock (systems/units.md > StrideMovement; contract > A walk on the stride's clock): the
# Legionnaire's stride is the default placeholder (legionnaire_sabre.md, legionnaire_rifle.md > UnitBaseAttributes):
# StrideCycle 0.5 s, StridePattern 40/10/40/10, MaxSpeed 176 su/s, so a cycle covers 88 su, two footfalls of 44.
# The sim steps the unit at each of its 32 ticks a second along the stride's distance curve (crates/sim/src/movement/
# stride.rs) and the client shows move frame floor(stride x 8) after the step (crates/game/src/sprites/format.rs >
# stride_frame), so each of the 8 frames is drawn at two ticks: frame k at phases k/8 and k/8 + 1/16. A planted
# sole stays put on the ground at the mean of the two ticks' places (`stride_places`); between the two ticks it
# drifts by the tick's step (2.2 su in a slow part), which 8 frames can't avoid (16 frames would: one per tick).
STRIDE_CYCLE, STRIDE_PATTERN, TICKS_PER_SECOND = 0.5, (0.4, 0.1, 0.4, 0.1), 32
STRIDE_FRAMES = 8


def stride_places(speed=SPEED, frames=STRIDE_FRAMES, cycle=STRIDE_CYCLE, pattern=STRIDE_PATTERN, tps=TICKS_PER_SECOND):
    """The body's mean place along its path (world su from the cycle's start) while each move frame shows."""
    n = len(pattern)

    def reached(p):
        return speed * cycle * sum(s * min(1.0, max(0.0, p * n - i)) for i, s in enumerate(pattern))

    ticks = round(cycle * tps)
    places = [[] for _ in range(frames)]
    for t in range(1, ticks + 1):
        p = t / ticks
        places[int((p % 1.0) * frames)].append(reached(p) if p < 1.0 else 0.0)
    return [sum(v) / len(v) for v in places]


# The right foot per frame: x ahead of the hips, lift above its planted height (base su), toes-down pitch (degrees);
# the left foot four frames on (biped.FOOT, changed where marked). Planted in frames 6-7 (the left in 2-3), the slow
# part, its two places about PLANT_MID set from the stride (`foot_table`) so the sole keeps its ground place: biped's
# 5.3 -> 0.9 stepped 4.4 base su = 4.84 su at the Colonists' 1.1 against the body's 4.4 (a 0.44 su slide); now 4.0.
# Frame 0, the toe-off: (-6.2, 2.1) (was (-6.5, 0.6)): at 35 degrees the toe went 1.35 su into the ground; now 0.15
# above it. Frame 4, the high knee: lift 2.6 (was 4.0): the raised right thigh went 0.2 su into the held sabre's
# pommel and through the scabbard's mouth; now clear by 0.34 and 0.03 su.
PLANT_MID = 3.1
FOOT = [(-6.2, 2.1, 35), (-12.0, 4.5, 50), (-8.5, 7.5, 20), (-1.5, 7.0, 0),
        (5.5, 2.6, -10), (9.0, 2.0, -5), None, None]
DROP = biped.DROP
TRACK, LEAN = biped.TRACK, biped.LEAN


def foot_table(units, speed=SPEED):
    """FOOT with the planted frames from the stride: their step back the body's advance between them, in base su."""
    places = stride_places(speed)
    step = (places[7] - places[6]) / (units.k / geo.SU)
    table = list(FOOT)
    table[6] = (PLANT_MID + step / 2, 0.0, 0)
    table[7] = (PLANT_MID - step / 2, 0.0, 0)
    return table


def run_legs(sk, k, table, chest_turn=0.0):
    """biped.run_legs at the Legionnaire's own speed (176 su/s, biped's REF_SPEED) with `table` for the feet. Returns
    the hips' yaw (degrees)."""
    sk.reset()
    yaw = -7.0 * math.cos(2 * math.pi * (k - 1.5) / STRIDE_FRAMES)   # the hips turn with the legs
    sk.move('pelvis', (0, 0, -DROP[k]))
    sk.turn('pelvis', (0, 0, 1), yaw)
    sk.turn('spine', (0, 1, 0), LEAN)
    sk.turn('chest', (0, 0, 1), chest_turn - 0.6 * yaw)
    for side, s, kk in (('r', -1, k), ('l', 1, (k + 4) % STRIDE_FRAMES)):
        x, lift, pitch = table[kk]
        target = (biped.PELVIS[0] + x, s * TRACK, biped.ANKLE_Z + lift)
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', target, (x + 12.0, s * TRACK, 12.0), (0, 1, 0))
        sk.set_world_rot(f'ankle_{side}', Matrix.Rotation(math.radians(pitch), 3, 'Y').to_quaternion())
    return yaw


def animate_run(sk, units, hold, chest_turn=0.0, attach=None, extra=None, speed=SPEED):
    """biped.animate with this run: the idle at timeline frame 1, the run at 2-9 (asset.toml: idle [1, 1]; move
    [2, 9], clock "stride"). Both hands hold the weapon, carried with the chest."""
    table = foot_table(units, speed)
    biped.stance(sk)
    sk.turn('chest', (0, 0, 1), chest_turn)
    biped.arms(sk, units, hold)
    if attach:
        attach()
    sk.key(1)
    chest_idle = sk.obj['chest'].matrix_world.copy()
    for k in range(STRIDE_FRAMES):
        yaw = run_legs(sk, k, table, chest_turn)
        if extra:
            extra(sk, k, yaw)
        sk.world_rot('chest')                             # brings the chest's world matrix up to date
        biped.arms(sk, units, hold, sk.obj['chest'].matrix_world @ chest_idle.inverted())
        sk.key(2 + k)


# -- the build ----------------------------------------------------------------------------------------------------

TAIL_AXIS = Vector((-0.83, 0.55, 0.0)).normalized()   # square to the tail's reach in plan (colonist_tail)
TAIL_LIFT = 3.0                                       # degrees per su of the hips' drop: a small lift (colonist_tail)
TAIL_BACK = (14.0, 12.0)   # degrees: the run's tail pitched back 14 +- 12, most as the right foot trails (k1)
HEAD_TURN = {'sabre': -10.0, 'rifle': 24.0}    # the rifle's visor on the sights (L.HEAD_TURN is the old kit's)


def tail_swing(sk, k, yaw):
    """The run's tail: lifted a little as the hips drop, pitched back in a smooth swing that peaks (26 degrees) as
    the right foot trails at k1 (it went through the trailing thigh and calf there) and eases to 2 at k5, so it
    never flicks; swinging against the hips."""
    sk.turn('tail', tuple(TAIL_AXIS), TAIL_LIFT * biped.DROP[k])
    sk.turn('tail', (0, 1, 0), TAIL_BACK[0] + TAIL_BACK[1] * math.cos(2 * math.pi * (k - 1) / len(biped.FOOT)))
    sk.turn('tail', (0, 0, 1), -1.2 * yaw)


def holds(form, lift=None):
    """The fists' places on the weapon at the idle (base su) and the elbows' poles, per side."""
    if form == 'sabre':
        f = sabre_frame(lift)
        lead, back = (f @ Vector(q) for q in colonist_sabre.FISTS)
        return {'r': (back, (1.5, -8.5, 21.0)), 'l': (lead, (1.0, 8.5, 21.5))}
    f = held_rifle_frame()
    return {'r': (f @ Vector(colonist_rifle.GRIP), (0.5, -9.0, 20.5)),
            'l': (f @ Vector(colonist_rifle.FORE) + Vector((0.0, -0.1, 0.0)), (6.0, 6.5, 19.5))}


def build(sk, M, unit='legionnaire', form='sabre', animate=False, lift=None, thin=None, blade_min=None,
          scabbard_min=None, edge=None, tail_min=None):
    """The unit (`unit`, `form`) on the skeleton `sk`: posed at the idle, or keyed (`animate`: the idle at frame 1,
    the run at 2-9). `lift`, `thin`: the held sabre's lift (degrees, SABRE_LIFT) and blade thickness
    (colonist_sabre.THIN), to show variants; `blade_min`, `scabbard_min`: the held blade's and the glowing scabbard's
    least section (base su; BLADE_MIN, SCABBARD_MIN unless given, 0 for the approved ones); `edge`: the degrees of the
    blade's white edge (BLADE_EDGE); `tail_min`: the tail's least section (TAIL_MIN unless given, 0 the approved tail).
    Returns its meshes."""
    assert unit == 'legionnaire', 'the Slinger waits for its launcher'
    U = sk.u
    out = colonist_body.build(sk, M, fist=True) + colonist_helmet.build(sk, M) + tail_build(sk, M, tail_min)
    chest = L.CHEST_TURN[form]
    hold = L.fist_hold(sk, chest, holds(form, lift))

    def attach():
        L.pose_head(sk, HEAD_TURN[form], L.HEAD_PITCH[form])
        if form == 'sabre':
            held = held_sabre(sk, M, sabre_frame(lift), thin=thin, t_min=BLADE_MIN if blade_min is None else blade_min,
                              edge=edge)
            held_on = 'wrist_r'
            away = colonist_rifle.gun(sk, M, holstered_rifle_frame(), lit=False, muzzle_point=False)
        else:
            held, held_on = colonist_rifle.gun(sk, M, held_rifle_frame(), lit=True, muzzle_point=True), 'wrist_r'
            away = sheathed_sabre(sk, M, scabbard_min=scabbard_min)
        for o in held:
            sk.attach_posed(o, held_on)
        for o in away:
            sk.attach_posed(o, 'pelvis')
        out.extend(held + away)

    if animate:
        animate_run(sk, U, hold, chest, attach=attach,
                    extra=L.head_turn(HEAD_TURN[form], L.HEAD_PITCH[form], tail_swing), speed=SPEED)
    else:
        biped.stance(sk)
        sk.turn('chest', (0, 0, 1), chest)
        biped.arms(sk, U, hold)
        attach()
    return out
