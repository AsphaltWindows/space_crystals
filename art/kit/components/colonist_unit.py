"""The Colonist soldiers assembled from the components (step 4 of the asset workflow): the body, the helmet and the
tail, with the weapons in the hands or put away. The Legionnaire: the sabre form, the sabre held two-handed at the
ready and the rifle holstered at the right hip; the rifle form, the rifle braced at the right shoulder and the sabre
sheathed at the right hip. (The Slinger adds the shoulder launcher, a component still to come.)

The holds come from the old kit (`kit.legionnaire`): the fists close on the weapons' own points (the rifle's GRIP and
FORE, the sabre's FISTS) by IK, the elbows toward their poles; the rifle form turns the chest 30 degrees (bladed),
which the body's three trunk segments take at the waist; the head turns as the concepts paint it.

Places in base su at the biped's rest pose: front +X, the figure's left +Y.
"""
import math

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


def sheathed_sabre(sk, M, glow=SHEATH_GLOW):
    """The rifle form's sabre: the component's hilt (grip, guard, pommel) out of the scabbard's mouth at the right
    hip, the curved scabbard angled back and out behind the hip and curving down (the old kit's); with `glow` the
    scabbard glows with the blade's light (the blade's material), else it is the concept's pale scabbard."""
    U = sk.u
    objs = colonist_sabre.sabre(sk, M, sheathed_frame(), name='sheath')
    keep = [o for o in objs if not o.name.startswith('sheath_blade')]
    for o in objs:
        if o not in keep:
            data = o.data
            bpy.data.objects.remove(o, do_unlink=True)
            bpy.data.meshes.remove(data)
    keep.append(geo.tube('scabbard', [U.p(q) for q in [SHEATH_MOUTH] + SCABBARD], U.s(0.95), U.s(0.3),
                         M['sabre_blade'] if glow else M['scabbard'], segs=10, flat=0.5, up=(0.3, 0.0, 1.0)))
    return keep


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


def build(sk, M, unit='legionnaire', form='sabre', animate=False, lift=None, thin=None):
    """The unit (`unit`, `form`) on the skeleton `sk`: posed at the idle, or keyed (`animate`: the idle at frame 1,
    the run at 2-9). `lift`, `thin`: the held sabre's lift (degrees, SABRE_LIFT) and blade thickness
    (colonist_sabre.THIN), to show variants. Returns its meshes."""
    assert unit == 'legionnaire', 'the Slinger waits for its launcher'
    U = sk.u
    out = colonist_body.build(sk, M, fist=True) + colonist_helmet.build(sk, M) + colonist_tail.build(sk, M)
    chest = L.CHEST_TURN[form]
    hold = L.fist_hold(sk, chest, holds(form, lift))

    def attach():
        L.pose_head(sk, HEAD_TURN[form], L.HEAD_PITCH[form])
        if form == 'sabre':
            held, held_on = colonist_sabre.sabre(sk, M, sabre_frame(lift), thin=thin or colonist_sabre.THIN), 'wrist_r'
            away = colonist_rifle.gun(sk, M, holstered_rifle_frame(), lit=False, muzzle_point=False)
        else:
            held, held_on = colonist_rifle.gun(sk, M, held_rifle_frame(), lit=True, muzzle_point=True), 'wrist_r'
            away = sheathed_sabre(sk, M)
        for o in held:
            sk.attach_posed(o, held_on)
        for o in away:
            sk.attach_posed(o, 'pelvis')
        out.extend(held + away)

    if animate:
        biped.animate(sk, U, hold, chest, attach=attach,
                      extra=L.head_turn(HEAD_TURN[form], L.HEAD_PITCH[form], tail_swing), speed=SPEED)
    else:
        biped.stance(sk)
        sk.turn('chest', (0, 0, 1), chest)
        biped.arms(sk, U, hold)
        attach()
    return out
