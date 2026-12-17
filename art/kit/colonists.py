"""The Colonists' infantry after the Legionnaire, on its kit (kit.legionnaire: one unit family wears one kit, the user
2026-12-16): the Slinger in its two forms, art/assets/slinger_missile (the missile form) and art/assets/slinger_rifle
(the rifle form), and the Psion, art/assets/psion. Front +X, the figure's left +Y, places in base su (the humans'
35 su), drawn x1.1 (`legionnaire.U`). The skeleton, the stance and the run are the shared biped's.

The Slinger (briefs/slinger.md; concepts L10-P-SM37, missile form, and L5-N-LG56, rifle form, previews/slinger/):
the Legionnaire's figure exactly (armour, helmet, eyes, legs, tail, gun) without the sabre, and the antimatter
launcher on a hinge behind its left shoulder: a cage round a glowing core, a collar, three slim barrels of light,
silvery metal, the player-colour band near the mouths and a dark grip a fixed distance behind them (round 13's
block-out, art/studies/0005_infantry/figures_col13.py). The hinge swings the launcher in a plane turned 45 degrees to
the figure's left: both paintings show it so (the raised one lies across the shoulders, aimed front-left and up; the
stowed one's handle stands out to the front-left). Missile form: raised, the left hand on the handle, the mouths
glowing, the gun holstered at the right hip as the Legionnaire (Sabre)'s, the right hand resting on it (as painted:
it hangs in front of the holster). Rifle form: the Legionnaire (Rifle)'s pose and gun, the launcher stowed upright
behind the left shoulder, the cage behind the back, the mouths dark.

The Psion (briefs/psion.md; concept L3-N-PS22, previews/psion/): below.
"""
import math

import bpy
from mathutils import Matrix, Quaternion, Vector

from kit import biped, geo, legionnaire as leg

U = leg.U
SPEED = {'slinger': 176, 'psion': 192}     # MaxSpeed, su/s (slinger_missile.md, psion.md)


def chrome_material():
    """The launcher's light, silvery metal (L10-P-SM37's barrels): pale, with a metal's sheen."""
    m = geo.material('chrome', '#bfbecc', rough=0.36, metal=0.55, coat=0.3)    # a soft grey (one step down)
    return m


def materials():
    M = leg.materials()
    # The launcher's antimatter core, both forms: a glow seen between the cage's ribs, near-white at its middle,
    # violet toward its rim (L10-P-SM37); the mouths' glow as the missiles leave, the same.
    M['core'] = leg.glow_material('core', '#f6c4ff', '#5210a8', edges=((0.0, 0.0), (0.04, 0.4), (0.16, 0.7),
                                                                    (0.45, 1.0)))
    M['mouth_glow'] = leg.glow_material('mouth_glow', '#fff0ff', '#b04ee0', edges=((0.0, 0.0), (0.2, 0.3),
                                                                            (0.6, 1.0)))
    # the barrels' ends lit by the mouths' glow, pink toward the camera, violet to their outline: the halo
    M['mouth_halo'] = leg.glow_material('mouth_halo', '#f2c4fa', '#8a3ad0', edges=((0.0, 0.0), (0.3, 0.45),
                                                                            (0.75, 1.0)))
    M['chrome'] = chrome_material()
    return M


def _rest_attach(sk, objs, joint):
    """Hangs meshes and points built at the rest pose on a joint (points keep their place by attach_posed: at rest
    the joints are unturned, so the pose is the rest)."""
    for o in objs:
        if o.type == 'EMPTY':
            sk.attach_posed(o, joint)
        else:
            sk.attach(o, joint)


def animate(sk, hold, chest_turn=0.0, attach=None, extra=None, speed=biped.REF_SPEED, pelvis_hold=None):
    """biped.animate, and `pelvis_hold`: hands kept on something hung at the hips (the holstered gun), their holds
    carried with the pelvis in the run rather than with the chest (copied here: kit/biped.py is shared)."""
    pelvis_hold = pelvis_hold or {}
    biped.stance(sk)
    sk.turn('chest', (0, 0, 1), chest_turn)
    biped.arms(sk, U, dict(hold, **pelvis_hold))
    if attach:
        attach()
    sk.key(1)
    sk.world_rot('chest')                                 # brings the world matrices up to date
    chest_idle = sk.obj['chest'].matrix_world.copy()
    pelvis_idle = sk.obj['pelvis'].matrix_world.copy()
    f = speed / biped.REF_SPEED
    for k in range(biped.STRIDE_FRAMES):
        yaw = biped.run_legs(sk, k, chest_turn, speed)
        if extra:
            extra(sk, k, yaw)
        sk.world_rot('chest')                             # brings the world matrices up to date
        swing = 0.45 * biped.FOOT[k][0] * f
        biped.arms(sk, U, hold, sk.obj['chest'].matrix_world @ chest_idle.inverted(), swing)
        if pelvis_hold:
            carry = sk.obj['pelvis'].matrix_world @ pelvis_idle.inverted()
            for side, (target, pole) in pelvis_hold.items():
                sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', U.base(carry @ U.p(target)),
                      U.base(carry @ U.p(pole)), (0, -1, 0))
        sk.key(2 + k)


# -- the Slinger's launcher -------------------------------------------------------------------------------------

HINGE = (-3.1, 4.4, 29.5)     # behind the top of the left shoulder (figures_col13: z 28.9; raised 0.6 to clear the
                              # kit's larger shoulder dome)
YAW = 45.0                    # the hinge's swing plane, turned to the figure's left (both paintings)
TILT = {'missile': 63.0, 'rifle': 0.0}   # forward from upright: raised, aimed about 27 degrees up
TO_COLLAR, BARRELS_LEN, CAGE_LEN = 2.4, 11.3, 6.0
BARREL_R, BARREL_OFF, CAGE_R = 0.55, 0.64, 1.75
GRIP_BACK, BAND_BACK = 4.45, 2.8   # behind the mouths: the handle, the band's middle (fixed on the launcher)
MOUTH_LIT = 0.7                    # the barrels' ends lit by the glow as the missiles leave (missile form)
HANDLE_IN, HANDLE_OUT = 1.45, 3.5  # the handle stands out from the rail, square to the barrels


class Launcher:
    """The launcher's frame at a tilt: `at(s, k, y)` is the point s along it from the hinge (towards the mouths), k
    out towards its front side (where the handle is) and y across (the figure's left at YAW 0), base su, rest pose."""

    def __init__(self, tilt):
        t, w = math.radians(tilt), math.radians(YAW)
        yaw = Matrix.Rotation(w, 3, 'Z')
        self.d = yaw @ Vector((math.sin(t), 0.0, math.cos(t)))
        self.f = yaw @ Vector((math.cos(t), 0.0, -math.sin(t)))
        self.y = yaw @ Vector((0.0, 1.0, 0.0))
        self.h = Vector(HINGE)
        self.collar = -TO_COLLAR
        self.front = self.collar + BARRELS_LEN
        self.rear = self.collar - CAGE_LEN

    def at(self, s, k=0.0, y=0.0):
        return self.h + s * self.d + k * self.f + y * self.y

    def rot(self):
        """Local axes to the rest frame: x along the launcher (to the mouths), y across, z to its back."""
        return Matrix((self.d, self.y, -self.f)).transposed()

    def grip(self):
        return self.at(self.front - GRIP_BACK + 0.15, 0.5 * (HANDLE_IN + HANDLE_OUT) + 0.3)


def launcher(M, tilt, lit):
    """The launcher at `tilt`, built at the rest pose (to hang on the chest). `lit`: the mouths glow and carry the
    missiles' points (`muzzle`, `muzzle.001`, `muzzle.002`: one per barrel, a salvo is three missiles)."""
    L = Launcher(tilt)
    p, s_ = U.p, U.s
    out = []
    metal = M['chrome']

    def cyl(name, s0, s1, r, mat, k=0.0, y=0.0, r1=None, segs=16):
        o = geo.limb(name, p(L.at(s0, k, y)), p(L.at(s1, k, y)), s_(r), s_(r if r1 is None else r1), mat, segs=segs)
        out.append(o)
        return o

    # The cage: a ring at each end, five ribs, the antimatter core glowing between them.
    cyl('cage_rear', L.rear, L.rear + 0.55, CAGE_R * 0.82, metal, r1=CAGE_R)
    cyl('cage_rear_cap', L.rear - 0.12, L.rear + 0.05, CAGE_R * 0.55, M['gun_dark'], segs=14)
    cyl('cage_front', L.collar - 0.55, L.collar, CAGE_R, metal)
    out.append(geo.ellipsoid('cage_core', p(L.at(0.5 * (L.rear + L.collar))), (s_(2.3), s_(1.18), s_(1.18)),
                             M['core'], rot=L.rot(), segs=20, rings=12))
    for i in range(5):
        a = math.radians(90 + 72 * i)
        k, y = (CAGE_R - 0.22) * math.cos(a), (CAGE_R - 0.22) * math.sin(a)
        cyl(f'cage_rib{i}', L.rear + 0.4, L.collar - 0.4, 0.3, metal, k, y, segs=8)
    # The collar, the three barrels, the band behind the mouths, the mouths.
    cyl('collar', L.collar, L.collar + 1.1, 1.62, metal, r1=1.45)
    for i, a in enumerate((90, 210, 330)):
        k, y = BARREL_OFF * math.cos(math.radians(a)), BARREL_OFF * math.sin(math.radians(a))
        if lit:     # the mouths glow as the missiles leave, a halo round each (L10-P-SM37)
            cyl(f'barrel{i}', L.collar + 0.5, L.front - MOUTH_LIT, BARREL_R, metal, k, y, segs=12)
            cyl(f'barrel_tip{i}', L.front - MOUTH_LIT, L.front, BARREL_R, M['mouth_halo'], k, y, r1=BARREL_R * 1.08,
                segs=12)
            out.append(geo.ellipsoid(f'mouth{i}', p(L.at(L.front + 0.05, k, y)), (s_(0.3), s_(0.7), s_(0.7)),
                                     M['mouth_glow'], rot=L.rot(), segs=14, rings=8))
        else:       # dark mouths in the barrels (L5-N-LG56)
            cyl(f'barrel{i}', L.collar + 0.5, L.front, BARREL_R, metal, k, y, segs=12)
            cyl(f'mouth{i}', L.front - 0.05, L.front + 0.03, BARREL_R * 0.7, M['visor'], k, y, segs=10)
        if lit:
            out.append(geo.empty('muzzle' if i == 0 else f'muzzle.{i:03d}', p(L.at(L.front + 0.1, k, y))))
    cyl('band', L.front - BAND_BACK - 0.5, L.front - BAND_BACK + 0.5, 1.32, M['team'])
    # The grip, dark and fixed on the launcher: a short rail along the barrels, the handle standing out from it.
    g = L.front - GRIP_BACK
    out.append(geo.rbox('grip_rail', p(L.at(g - 0.9, 1.25)), (s_(3.0), s_(0.55), s_(0.6)), M['gun_dark'],
                        bevel=s_(0.15), rot=L.rot()))
    out.append(geo.rbox('grip_handle', p(L.at(g + 0.15, 0.5 * (HANDLE_IN + HANDLE_OUT))),
                        (s_(0.8), s_(0.62), s_(HANDLE_OUT - HANDLE_IN + 0.2)), M['gun_dark'], bevel=s_(0.2),
                        rot=L.rot()))
    # The hinge on its mount behind the left shoulder.
    out.append(geo.limb('hinge', p(L.h - 1.25 * L.y), p(L.h + 1.25 * L.y), s_(0.72), s_(0.72), M['gun'], segs=12))
    out.append(geo.rbox('hinge_mount', p(-2.45, 4.0, 27.7), (s_(1.6), s_(1.8), s_(2.4)), M['gun_dark'],
                        bevel=s_(0.4)))
    return out, L


def _hold_on(sk, chest_turn, fist, pole, side='l'):
    """The `hold` for a hand closing on `fist` (base su, rest pose, on the chest) at the idle: the wrist set back
    along the forearm so the fist lands on it."""
    biped.stance(sk)
    sk.turn('chest', (0, 0, 1), chest_turn)
    sk.world_rot('chest')
    m = sk.obj['chest'].matrix_world @ Matrix.Translation(sk.rest['chest']).inverted()
    target = U.base(m @ U.p(fist))
    pole = U.base(m @ U.p(pole))
    wrist = target
    for _ in range(4):
        sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', wrist, pole, (0, -1, 0))
        elbow = U.base(sk.world(f'elbow_{side}'))
        wrist = target - leg.FIST * (target - elbow).normalized()
    sk.reset()
    return tuple(wrist), tuple(pole)


# The missile form's gun hangs a little lower than the Legionnaire's, the muzzle just below the knee; the right hand
# rests on its grip (L10-P-SM37).
HOLSTER_DROP = 1.0


def holster_rest():
    """The right fist on the holstered gun's grip and the elbow's pole, idle, base su."""
    grip = leg.holstered_rifle_frame(HOLSTER_DROP) @ Vector(leg.GRIP)
    return tuple(grip), (1.5, -10.5, 21.5)


def slinger(form):
    """The Slinger in one form ('missile' or 'rifle'): `Asset` with the one part `body`. Frame 1 the idle; frames 2
    to 9 the move."""
    asset = geo.empty('Asset')
    body = geo.empty('body', parent=asset)
    M = materials()
    sk = leg.skeleton(body)
    leg.figure(sk, M)
    objs, L = launcher(M, TILT[form], lit=(form == 'missile'))
    _rest_attach(sk, objs, 'chest')
    pelvis_hold = None
    if form == 'missile':
        chest_turn = 0.0
        hold = {'l': _hold_on(sk, chest_turn, L.grip(), (1.5, 9.5, 20.0))}
        pelvis_hold = leg.fist_hold(sk, chest_turn, {'r': holster_rest()})
        head = (-10.0, 0.0)     # as the Legionnaire (Sabre): a little toward its right, level

        def attach():   # the holstered gun's muzzle dark (style_guide.md > Colonists)
            leg.pose_head(sk, *head)
            for o in leg.rifle(M, leg.holstered_rifle_frame(HOLSTER_DROP), muzzle_point=False, lit=False):
                sk.attach_posed(o, 'pelvis')
    else:
        chest_turn = leg.CHEST_TURN['rifle']
        hold = leg.rifle_hold(sk, chest_turn)
        head = (leg.HEAD_TURN['rifle'], leg.HEAD_PITCH['rifle'])

        def attach():
            leg.pose_head(sk, *head)
            for o in leg.rifle(M, leg.held_rifle_frame(), muzzle_point=True):
                sk.attach_posed(o, 'wrist_r')

    animate(sk, hold, chest_turn, attach=attach, extra=leg.head_turn(*head, then=leg.tail_swing),
            speed=SPEED['slinger'], pelvis_hold=pelvis_hold)
    return asset


# -- the Psion ------------------------------------------------------------------------------------------------------
# The Legionnaire's species, faction and colours in an elite fighter's own armour (style_guide.md > Colonists, the
# concept L3-N-PS22, edited from the Legionnaire (Sabre) L3-N-LC28: its stance and proportions). Bare-headed, the
# dusky face showing, the eyes glowing: thick dark dreadlocks from the crown, down the back and beside the face to the
# chest, a headband's curved pearl plate across the forehead, temple to temple. Layered guards of three curved
# plates close round each upper arm, hanging from the shoulder, the top plate player colour, laced with player-colour
# cords; no round shoulder pads. A fitted pearl breastplate and belly plate with a player-colour panel down their
# middle, a dark belt, a skirt of three tiers of overlapping pearl plates over the hips and the tops of the thighs,
# slim pearl plates on the forearms and shins over the dark suit, dark gloves. The glaive in both hands across the
# body: the right fist at the right hip, the left before the chest, the pearl butt cap out by the right knee, the
# long, slim, single-edged blade glowing pale violet up to the front-left; the handle about 1.2 times the blade.
# Player colour (TeamColor): the guards' top plates and cords, the chest and belly panel. The eyes glow pale blue for
# every player (the user, 2026-12-17), the blade violet: fixed lights.

GLAIVE_FISTS = {'r': ((4.8, -2.4, 21.2), (-3.0, -8.5, 21.0)), 'l': ((8.0, 2.5, 26.5), (3.0, 9.5, 21.5))}
BUTT_BELOW, BLADE_ABOVE = 9.4, 3.3      # the staff past each fist: down to the butt cap, up to the blade's socket
BLADE_LEN, BLADE_RISE = 13.3, 4.0      # the blade's reach along its base line and its back's rise above that line
BLADE_KINK = (0.08, 0.0, -0.05)        # the blade's base line leaves the staff's a little lower and forward
SKIRT = [(18.5, 16.55, 0.05, 0.67), (17.35, 15.4, 0.17, 0.79), (16.2, 14.25, 0.29, 0.91)]
SKIRT_OFF = 0.4         # the skirt's stand-off from the hips, clear of the thighs' tops
# The tassets: three curved tiers, (top, bottom z, flare at top, at bottom), each tucked under the one above and
# stepping out past it, their lower edges curving up toward the front and the back.
GUARD_DOME = [(-0.18, 0.05, 0.05), (-0.14, 0.92, 0.8), (-0.085, 1.3, 1.14), (0.0, 1.54, 1.36), (0.1, 1.66, 1.5),
              (0.21, 1.72, 1.58), (0.3, 1.75, 1.62)]
# The guard's top tier, along the shoulder-elbow line (t, toward the front, toward the outside): a shell doming over
# the shoulder; below it three lames, (t top, t bottom, radii at top, at bottom), each tucked under the one above and
# flaring out past it.
GUARD_FOLLOW = 0.7      # how far the guards turn with the upper arms (hung from the shoulder, laced to the plate)
GUARD_LAMES = [(0.22, 0.4, (1.7, 1.46), (1.94, 1.76)), (0.34, 0.52, (1.78, 1.58), (2.02, 1.88)),
               (0.46, 0.67, (1.86, 1.7), (2.12, 2.03))]


def psion_materials():
    M = leg.materials()
    M['hair'] = geo.material('hair', '#232837', rough=0.46)     # the braids catch a little light
    M['staff'] = geo.material('staff', '#25222d', rough=0.45, metal=0.3)
    # The bare face, dusky grey-green-blue and clearly darker than the pearl (L3-N-PS22: about 50-60 lit, 85-120 where
    # the sun falls): the Legionnaire's skin in the shade of the hair, matte.
    M['face'] = geo.material('face', '#435373', rough=0.55)
    # The plates satin rather than glossy: the faction's one pearl (its colour kept), its sheen softened (round 3,
    # asked for while the Psion stood 20 over its painting at p75 and 31 at p90). At game size it changes neither: the
    # top tenth there is the glaive's blade, the rest the pearl's colour in the sun.
    satin = geo.material('pearl_satin', leg.PEARL, rough=0.5, coat=0.15)
    satin.node_tree.nodes['Principled BSDF'].inputs['Coat Roughness'].default_value = 0.4
    M['pearl'] = satin
    # The headband's plate: a glossy cream, the brightest thing on the head (L3-N-PS22).
    band = leg.pearl_material('band', '#e9e2d0')
    band.node_tree.nodes['Principled BSDF'].inputs['Roughness'].default_value = 0.16
    M['band'] = band
    return M


def psion_skeleton(body):
    """The biped's joints, the tail, and a joint at each hip for the skirt's half on that side (it follows its
    thigh half way)."""
    hips = [(f'skirt_{side}', (biped.PELVIS[0], s * biped.HIP, biped.PELVIS[2]), 'pelvis') for side, s in biped.SIDES]
    return biped.skeleton(body, U, extra=[('tail', leg.TAIL_ROOT, 'pelvis')] + hips)


def skirt_follow(sk):
    """Each skirt half turned half as far as its thigh."""
    for side in 'lr':
        sk.obj[f'skirt_{side}'].rotation_quaternion = Quaternion().slerp(sk.obj[f'hip_{side}'].rotation_quaternion,
                                                                          0.5)


def guard(M, side):
    """A guard at rest (to be hung by `hang_guards`): a pearl shell doming over the shoulder, a broad player-colour
    band across its outer face; below it three curved lames round the outside of the upper arm, each tucked under
    the one above and flaring out past it, their lower edges curving up toward the front and the back (shadowed
    steps between them), dark lacing on each; cut plates with lit edges (L3-N-PS22). No round ball of a pad (the
    user: "I definitely like the removal of spherical shoulders")."""
    from kit.biped import ELBOW_DZ, SHOULDER
    s = 1 if side == 'l' else -1
    x, sy, z = SHOULDER
    sh, el = (x, s * sy, z + 0.75), (x, s * (sy + 0.3), z - ELBOW_DZ)
    out = []
    k = leg.PLATE - 0.03
    dome = GUARD_DOME
    out.append(leg.shell(f'guard_{side}0', M['pearl'], sh, el, dome, -4, 200, leg.PLATE, left=(0, s, 0),
                         t0=dome[0][0], t1=dome[-1][0], na=30, nl=8, crisp=leg.BEVEL))
    band = [(t, f + k, o + k) for t, f, o in dome]
    out.append(leg.shell(f'guard_band_{side}', M['team'], sh, el, band, 6, 174, 0.12, left=(0, s, 0), t0=0.02,
                         t1=0.245, na=24, nl=7, crisp=0.04, crescent=(0.08, 0.2)))
    above = dome[-1][0]         # the bottom of the piece above
    for i, (t0, t1, (f0, o0), (f1, o1)) in enumerate(GUARD_LAMES):
        prof = [(t0, f0, o0), (t1, f1, o1)]
        a0, a1 = 20 + 2 * i, 160 - 2 * i
        out.append(leg.shell(f'guard_{side}{i + 1}', M['pearl'], sh, el, prof, a0, a1, leg.PLATE, left=(0, s, 0),
                             t0=t0, t1=t1, na=18, nl=4, crisp=leg.BEVEL, dip=0.05))
        # the step: the lame's top in the shade under the edge of the piece above, a dark line
        shade = [(t, f + leg.PLATE + 0.02, o + leg.PLATE + 0.02) for t, f, o in prof]
        out.append(leg.shell(f'guard_step_{side}{i + 1}', M['suit'], sh, el, shade, a0 + 1, a1 - 1, 0.03,
                             left=(0, s, 0), t0=t0, t1=min(t1, above + 0.035), na=18, nl=2, crisp=0.01, dip=0.05))
        above = t1
        lace = [(t0, f0 + k, o0 + k), (t1, f1 + k, o1 + k)]
        for a in (70, 110):     # the lacing: two short dark ties down each lame's foot (raised with its edge)
            up = 0.05 * (2.0 * (a - a0) / (a1 - a0) - 1.0) ** 2
            out.append(leg.shell(f'lace_{side}{i + 1}_{a}', M['suit'], sh, el, lace, a - 3, a + 3, 0.07,
                                 left=(0, s, 0), t0=t1 - 0.12 - up, t1=t1 - 0.015 - up, na=2, nl=2, crisp=0.02))
    return out


def hang_guards(sk, guards):
    """Hangs the guards (built at rest) on the chest at the pose of the moment, each turned about its shoulder most of
    the way with the upper arm (GUARD_FOLLOW): the plates hang from the shoulder, laced to the breastplate, rather
    than swinging all the way up with the arm. Called at the idle; in the run both hands stay on the glaive, so the
    arms keep that pose on the chest."""
    sk.world_rot('chest')                             # brings the joints' world matrices up to date
    chest = sk.obj['chest'].matrix_world.copy()
    to_rest = Matrix.Translation(-sk.rest['chest'])
    for side, objs in guards.items():
        q = Quaternion().slerp(sk.obj[f'shoulder_{side}'].rotation_quaternion, GUARD_FOLLOW)
        at = sk.rest[f'shoulder_{side}']
        m = chest @ to_rest @ Matrix.Translation(at) @ q.to_matrix().to_4x4() @ Matrix.Translation(-at)
        for o in objs:
            o.data.transform(m)
            sk.attach_posed(o, 'chest')


def psion_figure(sk, M):
    """The Psion's body at rest, every mesh on its joint."""
    p, s_ = U.p, U.s
    from kit.biped import ANKLE_Z, ELBOW_DZ, HIP, KNEE_Z, PELVIS, SHOULDER, WRIST_DZ
    pl = M['pearl']
    PL, BV = leg.PLATE, leg.BEVEL
    for side, s in (('l', 1), ('r', -1)):
        y = s * HIP
        hip, knee, ankle = (PELVIS[0], y, PELVIS[2]), (PELVIS[0], y, KNEE_Z), (PELVIS[0], y, ANKLE_Z)
        # The legs: the kit's slim dark suit, a flat pearl plate over the thigh above the knee, a plate over the knee,
        # long flat greaves over the front and outside of the shins, the kit's boots (L3-N-PS22: cut plates with lit
        # edges, no round knee caps or ankle cuffs).
        sk.attach(geo.limb(f'thigh_{side}', p(hip), p(knee), s_(leg.THIGH_R), s_(leg.KNEE_R), M['suit']),
                  f'hip_{side}')
        sk.attach(leg.limb_plate(f'thigh_plate_{side}', pl, hip, knee, leg.THIGH_R + 0.04, leg.KNEE_R + 0.04, -30, 66,
                                 PL, 0.58, 0.9, s, nl=4, na=10, crisp=BV), f'hip_{side}')
        sk.attach(leg.knee_plate(f'knee_plate_{side}', pl, y, -50, 50, top=0.95, bottom=0.7), f'knee_{side}')
        sk.attach(geo.limb(f'shin_{side}', p(knee), p(ankle), s_(leg.KNEE_R), s_(leg.ANKLE_R), M['suit']),
                  f'knee_{side}')
        kr, ar = leg.KNEE_R, leg.ANKLE_R
        sk.attach(leg.shell(f'greave_{side}', pl, knee, ankle, [(0.0, kr + 0.1, kr + 0.3), (1.0, ar + 0.1, ar + 0.26)],
                            -44, 62, PL, left=(0, s, 0), t0=0.12, t1=0.84, nl=6, na=12, crisp=BV), f'knee_{side}')
        leg.feet(sk, M, side, y)
        # The arms: the dark suit (the guards over the upper arms), a slim pearl plate on each forearm, dark gloves.
        x, sy, z = SHOULDER
        sh, el, wr = (x, s * sy, z), (x, s * (sy + 0.3), z - ELBOW_DZ), (x, s * (sy + 0.4), z - ELBOW_DZ - WRIST_DZ)
        sk.attach(geo.limb(f'upper_arm_{side}', p(sh), p(el), s_(leg.ARM_R), s_(leg.ELBOW_R), M['suit']),
                  f'shoulder_{side}')
        sk.attach(geo.ellipsoid(f'elbow_{side}', p(el), (s_(leg.ELBOW_R + 0.02),) * 3, M['suit']), f'elbow_{side}')
        sk.attach(geo.limb(f'forearm_{side}', p(el), p(wr), s_(leg.ELBOW_R), s_(leg.WRIST_R), M['suit']),
                  f'elbow_{side}')
        sk.attach(leg.limb_plate(f'forearm_plate_{side}', pl, el, wr, leg.ELBOW_R + 0.04, leg.WRIST_R + 0.04, 35, 160,
                                 PL, 0.16, 0.84, s, nl=6, na=10, crisp=BV), f'elbow_{side}')
        leg.hand(sk, M, side, wr)
    # The trunk: the dark suit body; the fitted pearl breastplate with the big V of player colour down the middle of
    # the chest, from collarbone to collarbone to a point at the breastbone; the belly plate with the player-colour
    # panel, its ridged segments over a dark ground; a back plate, a dark belt, a high dark collar (L3-N-PS22).
    sk.attach(leg.loft('hips', M['suit'], leg.trunk_rings(14.9, 19.8)), 'pelvis')
    sk.attach(leg.loft('waist', M['suit'], [(18.2, 0.13, 1.68, 2.2)] + leg.trunk_rings(18.6, 24.0)), 'spine')
    sk.attach(leg.loft('chest', M['suit'], [(22.0, 0.25, 1.8, 2.6)] + leg.trunk_rings(22.6, 28.4)), 'chest')
    sk.attach(leg.trunk_plate('breastplate', pl, 22.5, 27.25, -112, 112, 0.42, na=24, crisp=BV), 'chest')
    sk.attach(leg.trunk_plate('chest_panel', M['team'], 23.5, 27.05, -4, 4, 0.6, a0_1=-52, a1_1=52, na=24,
                              crisp=0.05), 'chest')
    sk.attach(leg.trunk_plate('back_plate', pl, 22.6, 27.0, 116, 244, 0.4, crisp=BV), 'chest')
    sk.attach(leg.trunk_plate('back_panel', M['team'], 23.6, 26.95, 176, 184, 0.58, a0_1=128, a1_1=232, na=24,
                              crisp=0.05), 'chest')
    sk.attach(leg.trunk_plate('belly_plate', pl, 19.45, 22.7, -80, 80, 0.38, na=16, crisp=BV), 'spine')
    sk.attach(leg.trunk_plate('belly_ground', M['suit'], 19.6, 22.55, -26, 26, 0.48, a0_1=-38, a1_1=38, na=12,
                              crisp=0.03), 'spine')
    rows = [(19.68, 20.62), (20.7, 21.56), (21.64, 22.47)]
    for i, (z0, z1) in enumerate(rows):
        def half(z):
            return 24.0 + 12.0 * (z - 19.6) / (22.55 - 19.6) - 1.6
        for sd, sg in (('l', 1), ('r', -1)):
            a_in, a0, a1 = 1.3, half(z0), half(z1)
            if sg > 0:
                kw = dict(a0=a_in, a1=a0, a0_1=a_in, a1_1=a1)
            else:
                kw = dict(a0=-a0, a1=-a_in, a0_1=-a1, a1_1=-a_in)
            sk.attach(leg.trunk_plate(f'belly_panel_{i}{sd}', M['team'], z0, z1, kw.pop('a0'), kw.pop('a1'), 0.6,
                                      na=6, nl=4, crisp=0.05, **kw), 'spine')
    sk.attach(leg.trunk_plate('belt', M['gun_dark'], 18.1, 19.4, -180, 180, 0.34, na=24, edge=0.7, round_=0.15),
              'pelvis')
    sk.attach(leg.shell('collar', M['suit'], (0.24, 0, 27.2), (0.24, 0, 29.0), [(0.0, 1.45, 1.65), (1.0, 1.1, 1.2)],
                        -180, 180, 0.3, na=20, edge=0.6), 'chest')
    # The skirt: four tiers of flat, overlapping pearl plates round the hips and the tops of the thighs, open at the
    # front (the dark suit showing between the halves) and behind for the tail, each side's half following its thigh
    # half way (`skirt_follow`).
    _, xc, rf, rl = min(leg.trunk_rings(-1e9, 1e9), key=lambda r: abs(r[0] - 17.2))
    for side, s in (('l', 1), ('r', -1)):
        for i, (zt, zb, ft, fb) in enumerate(SKIRT):
            prof = [(t, rf + SKIRT_OFF + ft + t * (fb - ft), rl + SKIRT_OFF + ft + t * (fb - ft), xc)
                    for t in (0.0, 1.0)]
            a0, a1 = (20, 144) if s > 0 else (-144, -20)
            sk.attach(leg.shell(f'skirt_{side}{i}', pl, (0, 0, zt), (0, 0, zb), prof, a0, a1, 0.2, na=20, nl=4,
                                crisp=BV, dip=0.12), f'skirt_{side}')
            if i:       # the step: the tier's top in the shade under the edge of the tier above, a dark line
                shade = [(t, r1 + 0.22, r2 + 0.22, x0) for t, r1, r2, x0 in prof]
                t_s = min(1.0, (zt - SKIRT[i - 1][1] + 0.22) / (zt - zb))
                sk.attach(leg.shell(f'skirt_step_{side}{i}', M['suit'], (0, 0, zt), (0, 0, zb), shade, a0, a1, 0.03,
                                    na=20, nl=2, t1=t_s, crisp=0.01, dip=0.12), f'skirt_{side}')
    sk.attach(geo.limb('neck', p(0.25, 0, 27.6), p(0.5, 0, 30.4), s_(0.95), s_(0.85), M['face']), 'neck')
    head(sk, M)
    leg.tail(sk, M)


# The bare head (base su, the head's rest frame): the skull an ellipsoid, (centre, radii); the hairline round it as
# the height on the skull (-1 its foot, 1 its top) by the angle round it (0 forward, 90 to the left): high over the
# forehead behind the headband's plate, above the temples at the sides, down to the nape behind (L3-N-PS22).
SKULL = ((0.25, 0.0, 32.25), (2.55, 2.25, 2.2))
HEAD_TURN, HEAD_TILT = -38.0, -14.0
# The head turned toward its right and raised a little, the face to the viewer (as painted): built into the head
# rather than posed, so the locks still hang where they are placed.


def _head_rot(n):
    return Matrix.Rotation(math.radians(HEAD_TURN), n, 'Z') @ Matrix.Rotation(math.radians(HEAD_TILT), n, 'Y')


def turn_head(q):
    """A point of the head (base su) as the head is turned and raised about the neck's top."""
    j = Vector(biped.HEAD)
    return j + _head_rot(3) @ (Vector(q) - j)


def _turned(o):
    """A head mesh, built straight, turned and raised with the head."""
    j = U.p(biped.HEAD)
    o.data.transform(Matrix.Translation(j) @ _head_rot(4) @ Matrix.Translation(-j))
    return o


PLATE_Z = (33.08, 33.66)     # the headband's plate at its middle: lower edge, top edge
PLATE_TH, PLATE_ENDS = 52.0, (0.64, 0.86)   # its points' angle round the head, and the span (of PLATE_Z) they cover:
# drawn down a little, so its top reads level from the painting's view (about 25 x 14 px at the close-up)


def plate_top(th):
    """The plate's top edge (z) at angle th round the head."""
    z0, z1 = PLATE_Z
    e = min(1.0, (th / PLATE_TH) ** 2)
    return z0 + (z1 - z0) * (1.0 + (PLATE_ENDS[1] - 1.0) * e)


def hairline(th):
    """The cap's edge: just under the plate's top edge across the front, above the temples at the sides, the nape
    behind."""
    base = -0.45 + 1.25 * (1.0 + math.cos(math.radians(th))) / 2.0
    (_, _, cz), (_, _, c) = SKULL
    front = (plate_top(min(abs(th), PLATE_TH)) - cz) / c - 0.03
    k = min(1.0, max(0.0, (abs(th) - 70.0) / 30.0))
    return (1.0 - k) * front + k * base


def skull_at(th, w, out=0.0):
    """The point of the skull at angle `th` round it and height `w` (-1..1 of its half-height), `out` su off its
    surface, and the surface's normal there."""
    (cx, cy, cz), (a, b, c) = SKULL
    w = max(-1.0, min(1.0, w))
    rho = math.sqrt(max(0.0, 1.0 - w * w))
    t = math.radians(th)
    u, v = rho * math.cos(t), rho * math.sin(t)
    n = Vector((u / a, v / b, w / c)).normalized()
    return Vector((cx + a * u, cy + b * v, cz + c * w)) + out * n, n


def _cap(name, mat, out, nth=48, nw=10):
    """The hair's ground: the skull above the hairline, `out` su off it."""
    import bmesh
    bm = bmesh.new()
    rows = []
    for i in range(nth):
        th = 360.0 * i / nth
        w0 = hairline(th)
        rows.append([bm.verts.new(U.p(skull_at(th, w0 + (0.985 - w0) * j / nw, out)[0])) for j in range(nw + 1)])
    for i in range(nth):
        ra, rb = rows[i], rows[(i + 1) % nth]
        for j in range(nw):
            bm.faces.new((ra[j], rb[j], rb[j + 1], ra[j + 1]))
    top = bm.verts.new(U.p(skull_at(0.0, 1.0, out)[0]))
    for i in range(nth):
        bm.faces.new((rows[i][nw], rows[(i + 1) % nth][nw], top))
    return leg._mesh(name, bm, mat)


def cornrows(name, mat, rows=(-1.9, -1.5, -1.1, -0.72, -0.36, 0.0, 0.36, 0.72, 1.1, 1.5, 1.9), r=0.17, lift=0.09):
    """The braided cap: thin cornrows lying flat on the skull in rows straight back, each from the hairline over
    the front (behind the headband's plate) over the crown to the nape, beaded (the braid's twists), one mesh."""
    import bmesh
    (cx, cy, cz), (a, b, c) = SKULL
    bm = bmesh.new()
    segs = 8
    for y0 in rows:
        rho = math.sqrt(max(0.0, 1.0 - (y0 / b) ** 2))
        pts = []
        for k in range(0, 721):
            psi = math.radians(-10.0 + 250.0 * k / 720.0)     # from the front, over the top, down the back
            u, w = rho * math.cos(psi), rho * math.sin(psi)
            th = math.degrees(math.atan2(y0 / b, u))
            if w < hairline(th) + 0.04:
                if pts:
                    break
                continue
            q = Vector((cx + a * u, y0, cz + c * w))
            n = Vector((u / a, (y0 / b) / b, w / c)).normalized()
            pts.append((q, n))
        if len(pts) < 8:
            continue
        # resample by length, beads every 0.44 su
        L = [0.0]
        for (p0, _), (p1, _) in zip(pts, pts[1:]):
            L.append(L[-1] + (p1 - p0).length)
        total = L[-1]
        if total < 1.0:
            continue
        n_s = max(8, int(total / 0.11))
        rings = []
        j = 0
        for k in range(n_s + 1):
            d = total * k / n_s
            while j < len(L) - 2 and L[j + 1] < d:
                j += 1
            f = (d - L[j]) / max(L[j + 1] - L[j], 1e-9)
            q = pts[j][0].lerp(pts[j + 1][0], f)
            n = pts[j][1].lerp(pts[j + 1][1], f).normalized()
            tan = (pts[j + 1][0] - pts[j][0]).normalized()
            side = n.cross(tan).normalized()
            ease = min(1.0, d / 0.3, (total - d) / 0.3)
            bead = 0.8 + 0.2 * abs(math.cos(math.pi * d / 0.44))
            rr = r * bead * (0.55 + 0.45 * ease)
            centre = q + (lift * bead) * n
            ring = []
            for m in range(segs):
                t = 2 * math.pi * m / segs
                ring.append(bm.verts.new(U.p(centre + rr * math.cos(t) * side + 0.7 * rr * math.sin(t) * n)))
            rings.append(ring)
        for ra, rb in zip(rings, rings[1:]):
            for m in range(segs):
                bm.faces.new((ra[m], ra[(m + 1) % segs], rb[(m + 1) % segs], rb[m]))
        bm.faces.new(list(reversed(rings[0])))
        bm.faces.new(rings[-1])
    return leg._mesh(name, bm, mat)


# The dreadlocks, thin, from under the braided cap. In front, from the temples: (angle round the skull, the end):
# beside the face (never over it), over the collarbones to the upper chest beside the panel, ending about the guards'
# middle. Behind, from the nape and the back of the head: (angle, the end's height, its place across the back),
# down the back to the shoulder blades, the back plate showing below (L3-N-PS22).
LOCKS_FRONT = [(78, (2.3, 1.95, 27.9)), (90, (2.05, 2.25, 27.65)), (102, (1.75, 2.5, 27.95)),
               (-78, (2.4, -1.9, 27.75)), (-90, (2.2, -2.15, 27.5)), (-102, (1.95, -2.35, 27.8))]
LOCKS_BACK = [(180, 25.4, 0.0), (162, 25.8, 0.6), (-162, 25.6, -0.6), (144, 25.3, 1.2), (-144, 25.9, -1.2),
              (126, 25.7, 1.75), (-126, 25.4, -1.75), (114, 26.2, 2.15), (-114, 26.0, -2.15)]
LOCK_R = (0.16, 0.11)


def head(sk, M):
    """The bare head, turned toward its right, the face to the viewer: the dusky skull and the big face below the plate,
    brow ridges, the large eyes glowing; the plate a glossy cream crescent on the brow; a close braided cap of thin
    cornrows over the crown; thin dreadlocks from under it at the temples and behind, beside the face and down the
    back."""
    p, s_ = U.p, U.s
    F = M['face']
    (cx, cy, cz), (a, b, c) = SKULL
    parts = [geo.ellipsoid('skull', p(cx, cy, cz), (s_(a), s_(b), s_(c)), F, segs=28, rings=16),
             geo.ellipsoid('jaw', p(1.32, 0, 30.74), (s_(1.38), s_(1.18), s_(1.12)), F, rot=(0, 16, 0), segs=18,
                           rings=10)]
    for side, sg in (('l', 1), ('r', -1)):
        parts.append(geo.ellipsoid(f'brow_{side}', p(2.48, sg * 0.85, 33.02), (s_(0.42), s_(0.8), s_(0.3)), F,
                                   segs=10, rings=6))
        parts.append(geo.ellipsoid(f'cheekbone_{side}', p(2.22, sg * 1.25, 31.95), (s_(0.55), s_(0.55), s_(0.35)), F,
                                   segs=10, rings=6))
        # the eyes: large, glowing, apart, in the face under the brow ridges, a faint halo round each
        q, n = skull_at(sg * 20.0, (32.5 - cz) / c, -0.02)
        parts.append(geo.ellipsoid(f'eye_halo_{side}', p(q), (s_(0.16), s_(0.5), s_(0.36)), M['eye_halo'],
                                   rot=(0, 0, sg * 20.0), segs=12, rings=8))
        q, n = skull_at(sg * 20.0, (32.5 - cz) / c, 0.02)
        parts.append(geo.ellipsoid(f'eye_{side}', p(q), (s_(0.16), s_(0.37), s_(0.27)), M['eyes'],
                                   rot=(0, 0, sg * 20.0), segs=12, rings=8))
    # The headband's plate: a glossy cream crescent on the brow, tall in the middle and drawn to points toward the
    # temples, its lower edge curving down to the brow ridges, its top level under the braids, standing a little off
    # the skull, cut with lit edges.
    z0, z1 = PLATE_Z
    prof = []
    for t in (0.0, 0.2, 0.4, 0.6, 0.8, 1.0, 1.2, 1.4):
        k = math.sqrt(max(0.0, 1.0 - ((z0 + (z1 - z0) * t - cz) / c) ** 2))
        prof.append((t, a * k + 0.05, b * k + 0.05, cx))
    parts.append(leg.shell('forehead_plate', M['band'], (0, 0, z0), (0, 0, z1), prof, -PLATE_TH, PLATE_TH, 0.2,
                           na=36, nl=7, crisp=0.05, crescent=PLATE_ENDS))
    # The braided cap: the hair's dark ground over the skull, the cornrows on it.
    parts.append(_cap('hair', M['hair'], 0.04))
    parts.append(cornrows('cornrows', M['hair']))
    for o in parts:
        sk.attach(_turned(o), 'head')
    # The locks, from under the cap's edge (their roots turned with the head, the rest hanging where placed).
    for i, (th, end) in enumerate(LOCKS_FRONT):
        sg = math.copysign(1.0, th)
        root = turn_head(skull_at(th, hairline(th) + 0.02, 0.05)[0])
        q1 = turn_head(skull_at(th, hairline(th) - 0.35, 0.22)[0])
        q2 = Vector((root.x + 0.2, sg * 2.2, 30.55))
        q3 = Vector((0.5 * (root.x + end[0]) + 0.35, sg * (0.5 * (2.2 + abs(end[1])) + 0.1), 29.2))
        pts = [root, q1, q2, q3, Vector(end)]
        sk.attach(geo.tube(f'dread{i}', [p(q) for q in pts], s_(LOCK_R[0]), s_(LOCK_R[1]), M['hair'], segs=6,
                           steps=4), 'head')
    for i, (th, z_end, y_end) in enumerate(LOCKS_BACK):
        root = turn_head(skull_at(th, hairline(th) + 0.02, 0.05)[0])
        q1 = turn_head(skull_at(th, hairline(th) - 0.3, 0.2)[0])
        q2 = Vector((-2.25, 0.85 * y_end, 29.3))
        q3 = Vector((-2.5 + 0.05 * abs(y_end), 0.95 * y_end, 27.4))
        x_end = 0.3 - 2.85 * math.sqrt(max(0.0, 1.0 - (y_end / 3.75) ** 2))
        pts = [root, q1, q2, q3, Vector((x_end, y_end, z_end))]
        sk.attach(geo.tube(f'dread_b{i}', [p(q) for q in pts], s_(LOCK_R[0] * 0.9), s_(LOCK_R[1] * 0.85),
                           M['hair'], segs=6, steps=4), 'head')


def glaive(M):
    """The glaive at the idle, its staff through both fists (GLAIVE_FISTS): a dark staff, a pearl butt cap and ring,
    a pearl socket and guard, the long, slim, single-edged blade curving up, glowing pale violet with a bright core."""
    p, s_ = U.p, U.s
    fr, fl = Vector(GLAIVE_FISTS['r'][0]), Vector(GLAIVE_FISTS['l'][0])
    d = (fl - fr).normalized()
    butt = fr - BUTT_BELOW * d
    socket = fl + BLADE_ABOVE * d
    n = (Vector((0.0, 0.0, 1.0)) - d.z * d).normalized()     # the blade curves up, in the plane of d and the vertical
    across = d.cross(n)
    rot = Matrix((d, n, across)).transposed()
    out = [
        geo.limb('glaive_staff', p(butt), p(socket), s_(0.46), s_(0.46), M['staff']),
        geo.ellipsoid('glaive_butt', p(butt - 0.2 * d), (s_(0.95), s_(0.72), s_(0.72)), M['pearl'], rot=rot),
        geo.limb('glaive_ring', p(butt + 1.3 * d), p(butt + 2.0 * d), s_(0.62), s_(0.62), M['pearl']),
        geo.limb('glaive_socket', p(socket - 1.8 * d), p(socket + 0.25 * d), s_(0.6), s_(0.7), M['pearl']),
        geo.ellipsoid('glaive_guard', p(socket + 0.25 * d), (s_(0.32), s_(1.25), s_(0.75)), M['pearl'], rot=rot),
    ]
    # The blade: its back (the spine) one smooth curve, straight off the socket and bending up toward the vertical
    # near the point (L3-N-PS22: at its facing the base and tip land on the painting's); the edge below it swells to
    # about three quarters of its length and sweeps up to the point. Along its curve about 16.5 su, the handle
    # (cap to socket) 20.6: the handle about 1.25 times the blade (briefs/psion.md).
    b, up = BLADE_LEN, Vector((0.0, 0.0, 1.0))
    db = (d + Vector(BLADE_KINK)).normalized()
    across = db.cross((up - up.dot(db) * db).normalized())

    def spine(t):
        return socket + 0.25 * d + max(t * b, 0.0) * db + BLADE_RISE * t ** 3 * up

    ts = [0.0, 0.12, 0.28, 0.45, 0.62, 0.76, 0.87, 0.95, 1.0]
    widths = [1.15, 1.3, 1.5, 1.75, 2.0, 2.15, 1.9, 1.2, 0.15]     # su, spine to edge

    def edge_dir(t):
        tan = (spine(min(t + 0.01, 1.0)) - spine(max(t - 0.01, 0.0))).normalized()
        e = (-up) - (-up).dot(tan) * tan                      # the edge below the spine
        return e.normalized()
    centre = [spine(t) + 0.5 * w * edge_dir(t) for t, w in zip(ts, widths)]
    radii = [0.5 * w for w in widths]
    out.append(_tube_var('glaive_blade', centre, radii, M['blade'], flat=0.32, up=across))
    out.append(_tube_var('glaive_core', [spine(t) + 0.45 * w * edge_dir(t) for t, w in zip(ts[1:-1], widths[1:-1])],
                         [0.26 * w for w in widths[1:-2]] + [0.12], M['blade_core'], flat=1.6, up=across))
    return out


def _tube_var(name, pts, radii, mat, flat=1.0, up=(0.0, 0.0, 1.0), segs=12, steps=4):
    """A tube through `pts` (base su) whose radius follows `radii` point by point (linear between them); its section
    `flat` times as thick along `up` as across it (a blade: `up` its flat faces' normal, `flat` < 1)."""
    import bmesh
    P = [U.p(q) for q in pts]
    R = [U.s(r) for r in radii]
    # sample the Catmull-Rom spline and the radii linearly per span
    ext = [2 * P[0] - P[1]] + P + [2 * P[-1] - P[-2]]
    samples = []
    for i in range(1, len(ext) - 2):
        p0, p1, p2, p3 = ext[i - 1], ext[i], ext[i + 1], ext[i + 2]
        for j in range(steps):
            t = j / steps
            q = 0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                       + (-p0 + 3 * p1 - 3 * p2 + p3) * t * t * t)
            samples.append((q, R[i - 1] + (R[i] - R[i - 1]) * t))
    samples.append((P[-1], R[-1]))
    thin = Vector(up).normalized()
    bm = bmesh.new()
    rings = []
    for k, (q, r) in enumerate(samples):
        tan = (samples[min(k + 1, len(samples) - 1)][0] - samples[max(k - 1, 0)][0]).normalized()
        a = thin - thin.dot(tan) * tan
        if a.length < 1e-6:
            a = tan.orthogonal()
        a.normalize()
        bdir = tan.cross(a)
        rings.append([bm.verts.new(q + r * flat * math.cos(t) * a + r * math.sin(t) * bdir)
                      for t in (2 * math.pi * m / segs for m in range(segs))])
    for ra, rb in zip(rings, rings[1:]):
        for m in range(segs):
            bm.faces.new((ra[m], ra[(m + 1) % segs], rb[(m + 1) % segs], rb[m]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    return leg._mesh(name, bm, mat)


def psion():
    """The Psion: `Asset` with the one part `body`. Frame 1 the idle; frames 2 to 9 the move."""
    asset = geo.empty('Asset')
    body = geo.empty('body', parent=asset)
    M = psion_materials()
    sk = psion_skeleton(body)
    psion_figure(sk, M)
    guards = {side: guard(M, side) for side in 'lr'}
    chest_turn = 0.0
    hold = leg.fist_hold(sk, chest_turn, GLAIVE_FISTS)

    def attach():
        leg.pose_head(sk, 0.0, 0.0)     # the head's turn is built in (`head`)
        skirt_follow(sk)
        hang_guards(sk, guards)
        for o in glaive(M):
            sk.attach_posed(o, 'wrist_r')

    def extra(sk_, k, yaw):
        leg.tail_swing(sk_, k, yaw)
        skirt_follow(sk_)
        leg.pose_head(sk_, 0.0, 0.0)

    biped.animate(sk, U, hold, chest_turn, attach=attach, extra=extra, speed=SPEED['psion'])
    return asset
