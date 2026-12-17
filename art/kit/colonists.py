"""The Colonists' infantry after the Legionnaire, on its kit (kit.legionnaire: one unit family wears one kit, the user
2026-12-16): the Slinger in its two forms, art/assets/slinger_missile (the missile form) and art/assets/slinger_rifle
(the rifle form), and the Psion, art/assets/psion. Front +X, the figure's left +Y, places in base su (the humans'
35 su), drawn x1.1 (`legionnaire.U`). The skeleton, the stance and the run are the shared biped's.

The Slinger (briefs/slinger.md; concepts L10-P-SM37, missile form, and L5-N-LG56, rifle form, previews/slinger/):
the Legionnaire's figure exactly (armour, helmet, eyes, legs, tail) without the sabre, and the antimatter launcher on a
hinge behind its left shoulder: a cage round a glowing core, a collar, three slim barrels, the player-colour band near
the mouths and a dark grip a fixed distance behind them (round 13's block-out, art/studies/0005_infantry/
figures_col13.py). The hinge swings the launcher in a plane turned 45 degrees to the figure's left: both paintings
show it so (the raised one lies across the shoulders, aimed front-left and up; the stowed one's handle stands out to
the front-left). Missile form: raised, the left hand on the handle, the mouths glowing, the gun holstered at the
right hip as the Legionnaire (Sabre)'s. Rifle form: the Legionnaire (Rifle)'s pose and gun, the launcher stowed
upright behind the left shoulder, the cage behind the back, the mouths dark.

The Psion (briefs/psion.md; concept L3-N-PS22, previews/psion/): below.
"""
import math

from mathutils import Matrix, Quaternion, Vector

from kit import biped, geo, legionnaire as leg

U = leg.U
SPEED = {'slinger': 176, 'psion': 192}     # MaxSpeed, su/s (slinger_missile.md, psion.md)


def materials():
    M = leg.materials()
    M['core'] = geo.light_material('core', '#a865ee')      # the launcher's antimatter core, both forms
    return M


def _rest_attach(sk, objs, joint):
    """Hangs meshes and points built at the rest pose on a joint (points keep their place by attach_posed: at rest
    the joints are unturned, so the pose is the rest)."""
    for o in objs:
        if o.type == 'EMPTY':
            sk.attach_posed(o, joint)
        else:
            sk.attach(o, joint)


# -- the Slinger's launcher -------------------------------------------------------------------------------------

HINGE = (-3.1, 4.4, 29.5)     # behind the top of the left shoulder (figures_col13: z 28.9; raised 0.6 to clear the
                              # kit's larger shoulder dome)
YAW = 45.0                    # the hinge's swing plane, turned to the figure's left (both paintings)
TILT = {'missile': 63.0, 'rifle': 0.0}   # forward from upright: raised, aimed about 27 degrees up
TO_COLLAR, BARRELS_LEN, CAGE_LEN = 2.4, 11.3, 6.0
BARREL_R, BARREL_OFF, CAGE_R = 0.55, 0.64, 1.75
GRIP_BACK, BAND_BACK = 4.45, 2.8   # behind the mouths: the handle, the band's middle (fixed on the launcher)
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

    def cyl(name, s0, s1, r, mat, k=0.0, y=0.0, r1=None, segs=16):
        o = geo.limb(name, p(L.at(s0, k, y)), p(L.at(s1, k, y)), s_(r), s_(r if r1 is None else r1), mat, segs=segs)
        out.append(o)
        return o

    # The cage: a pearl ring at each end, five pearl ribs, the antimatter core glowing between them.
    cyl('cage_rear', L.rear, L.rear + 0.55, CAGE_R * 0.82, M['pearl'], r1=CAGE_R)
    cyl('cage_front', L.collar - 0.55, L.collar, CAGE_R, M['pearl'])
    out.append(geo.ellipsoid('cage_core', p(L.at(0.5 * (L.rear + L.collar))), (s_(2.75), s_(1.12), s_(1.12)),
                             M['core'], rot=L.rot(), segs=16, rings=10))
    for i in range(5):
        a = math.radians(90 + 72 * i)
        k, y = (CAGE_R - 0.22) * math.cos(a), (CAGE_R - 0.22) * math.sin(a)
        cyl(f'cage_rib{i}', L.rear + 0.4, L.collar - 0.4, 0.3, M['pearl'], k, y, segs=8)
    # The collar, the three barrels, the band behind the mouths, the mouths.
    cyl('collar', L.collar, L.collar + 1.1, 1.62, M['pearl'], r1=1.45)
    for i, a in enumerate((90, 210, 330)):
        k, y = BARREL_OFF * math.cos(math.radians(a)), BARREL_OFF * math.sin(math.radians(a))
        if lit:     # the tips glow violet as the missiles leave (L10-P-SM37)
            cyl(f'barrel{i}', L.collar + 0.5, L.front - 0.75, BARREL_R, M['pearl'], k, y, segs=12)
            cyl(f'mouth{i}', L.front - 0.75, L.front + 0.08, BARREL_R + 0.04, M['muzzle'], k, y, segs=12)
        else:       # dark mouths in the pearl barrels (L5-N-LG56)
            cyl(f'barrel{i}', L.collar + 0.5, L.front, BARREL_R, M['pearl'], k, y, segs=12)
            cyl(f'mouth{i}', L.front - 0.05, L.front + 0.03, BARREL_R * 0.7, M['visor'], k, y, segs=10)
        if lit:
            out.append(geo.empty('muzzle' if i == 0 else f'muzzle.{i:03d}', p(L.at(L.front + 0.1, k, y))))
    cyl('band', L.front - BAND_BACK - 0.5, L.front - BAND_BACK + 0.5, 1.32, M['team'])
    # The grip, dark and fixed on the launcher: a short rail along the barrels, the handle standing out from it.
    g = L.front - GRIP_BACK
    out.append(geo.rbox('grip_rail', p(L.at(g - 0.9, 1.25)), (s_(3.0), s_(0.55), s_(0.6)), M['gun'], bevel=s_(0.15),
                        rot=L.rot()))
    out.append(geo.rbox('grip_handle', p(L.at(g + 0.15, 0.5 * (HANDLE_IN + HANDLE_OUT))),
                        (s_(0.8), s_(0.62), s_(HANDLE_OUT - HANDLE_IN + 0.2)), M['gun'], bevel=s_(0.2), rot=L.rot()))
    # The hinge on its mount behind the left shoulder.
    out.append(geo.limb('hinge', p(L.h - 1.25 * L.y), p(L.h + 1.25 * L.y), s_(0.72), s_(0.72), M['gun'], segs=12))
    out.append(geo.rbox('hinge_mount', p(-2.45, 4.0, 27.7), (s_(1.6), s_(1.8), s_(2.4)), M['gun'], bevel=s_(0.4)))
    return out, L


def _hold_on(sk, chest_turn, fist, pole, side='l'):
    """The `hold` for a hand closing on `fist` (base su, rest pose, on the chest) at the idle: the wrist set back
    along the forearm so the fist (built 0.85 su past the wrist) lands on it."""
    biped.stance(sk)
    sk.turn('chest', (0, 0, 1), chest_turn)
    sk.world_rot('chest')
    m = sk.obj['chest'].matrix_world @ Matrix.Translation(sk.rest['chest']).inverted()
    target = U.base(m @ U.p(fist))
    pole = U.base(m @ U.p(pole))
    wrist = target
    for _ in range(3):
        sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', wrist, pole, (0, -1, 0))
        elbow = U.base(sk.world(f'elbow_{side}'))
        wrist = target - 0.85 * (target - elbow).normalized()
    sk.reset()
    return tuple(wrist), tuple(pole)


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
    if form == 'missile':
        chest_turn = 0.0
        hold = {'l': _hold_on(sk, chest_turn, L.grip(), (1.5, 9.5, 20.0))}

        def attach():   # the holstered gun's muzzle dark (style_guide.md > Colonists)
            for o in leg.rifle(dict(M, muzzle=M['visor']), leg.holstered_rifle_frame(), muzzle_point=False):
                sk.attach_posed(o, 'pelvis')
    else:
        chest_turn = leg.CHEST_TURN['rifle']
        hold = leg.HOLD['rifle']

        def attach():
            for o in leg.rifle(M, leg.held_rifle_frame(), muzzle_point=True):
                sk.attach_posed(o, 'wrist_r')

    biped.animate(sk, U, hold, chest_turn, attach=attach, extra=leg.tail_swing, speed=SPEED['slinger'])
    return asset


# -- the Psion ------------------------------------------------------------------------------------------------------
# The Legionnaire's species, faction and colours in an elite fighter's own armour (style_guide.md > Colonists, the
# concept L3-N-PS22, edited from the Legionnaire (Sabre) L3-N-LC28: its stance and proportions). Bare-headed, the
# face showing: long dark dreadlocks behind and beside the head to the shoulders, a headband's curved pearl plate over
# the forehead. Layered guards of three plates curved close to each upper arm, the top plate player colour, laced
# with player-colour cords; no round shoulder pads. A fitted breastplate with the player-colour panel, a short skirt
# of overlapping pearl plates over the hips, slim pearl plates on the forearms and shins over the dark suit, dark
# gloves. The glaive in both hands, across the body: the right fist at the right hip, the left before the chest, the
# pearl-capped butt out by the right hip, the long curved blade glowing pale violet up to the front-left (the
# painting's diagonal at its facing); the handle about 1.2 times the blade.
# Player colour (TeamColor): the guards' top plates and cords, the chest panel. The eyes glow pale blue for every
# player (the user, 2026-12-17), the blade violet: fixed lights.

GLAIVE_FISTS = {'r': ((4.8, -2.4, 21.2), (-3.0, -8.5, 21.0)), 'l': ((8.0, 2.5, 26.5), (3.0, 9.5, 21.5))}
BUTT_BELOW, BLADE_ABOVE = 9.4, 2.6      # the staff past each fist: down to the butt cap, up to the blade's socket
BLADE_LEN, BLADE_RISE = 13.0, 4.0      # the blade's reach along the staff and its rise above that line
SKIRT = [(17.0, 3.0), (15.55, 3.25), (14.1, 3.5)]    # the skirt's tiers: height, radius from the hips' middle


def psion_materials():
    M = leg.materials()
    M['hair'] = geo.material('hair', '#1b1a21', rough=0.7)
    M['staff'] = geo.material('staff', '#2a2833', rough=0.45, metal=0.3)
    return M


def _arc(name, centre, radius, z, a0, a1, side, half, thick, mat, n=9):
    """A band round a vertical axis at `centre` (x, y): from angle a0 to a1 (degrees, 0 to the front, growing
    towards `side`), `half` su high either side of z, `thick` su thick: a plate of the skirt or a guard."""
    s = 1 if side == 'l' else -1
    pts = []
    for i in range(n):
        a = math.radians(a0 + (a1 - a0) * i / (n - 1))
        pts.append(U.p(centre[0] + radius * math.cos(a), centre[1] + s * radius * math.sin(a), z))
    return geo.tube(name, pts, U.s(half), U.s(half), mat, segs=8, flat=thick / (2 * half), up=(0.0, 0.0, 1.0),
                    steps=3)


def guard(M, side):
    """A guard at rest (to be hung by `hang_guards`): three plates round the outside of the upper arm (front, outside,
    back), each a little wider than the one above, the top one player colour; a flat player-colour plate over the
    shoulder; two player-colour cords laced down the plates."""
    from kit.biped import ELBOW_DZ, SHOULDER
    p, s_ = U.p, U.s
    s = 1 if side == 'l' else -1
    x, sy, z = SHOULDER
    out = []
    for i in range(3):
        zc = 28.15 - 2.05 * i
        cy = s * (sy + 0.3 * (z - zc) / ELBOW_DZ)      # the arm's axis at that height
        out.append(_arc(f'guard_{side}{i}', (x, cy), 1.56 + 0.13 * i, zc, -15, 195, side, 1.22, 0.38,
                        M['team'] if i == 0 else M['pearl']))
    out.append(geo.rbox(f'guard_top_{side}', p(x, s * 4.05, 29.35), (s_(2.7), s_(1.9), s_(0.36)), M['team'],
                        bevel=s_(0.14), rot=(s * -16, 0, 0)))
    for a in (-28, 28):
        r = 1.95
        out.append(geo.rbox(f'cord_{side}{a}', p(x + r * math.sin(math.radians(a)),
                                                 s * (sy + 0.2 + r * math.cos(math.radians(a))), 26.0),
                            (s_(0.2), s_(0.2), s_(5.6)), M['team'], bevel=s_(0.07)))
    return out


def hang_guards(sk, guards):
    """Hangs the guards (built at rest) on the chest at the pose of the moment, each turned about its shoulder half as
    far as the upper arm: the plates hang from the shoulder, laced to the breastplate, rather than swinging up with
    the arm. Called at the idle; in the run both hands stay on the glaive, so the arms keep that pose on the chest."""
    sk.world_rot('chest')                             # brings the joints' world matrices up to date
    chest = sk.obj['chest'].matrix_world.copy()
    to_rest = Matrix.Translation(-sk.rest['chest'])
    for side, objs in guards.items():
        q = Quaternion().slerp(sk.obj[f'shoulder_{side}'].rotation_quaternion, 0.5)
        at = sk.rest[f'shoulder_{side}']
        m = chest @ to_rest @ Matrix.Translation(at) @ q.to_matrix().to_4x4() @ Matrix.Translation(-at)
        for o in objs:
            o.data.transform(m)
            sk.attach_posed(o, 'chest')


def psion_figure(sk, M):
    """The Psion's body at rest, every mesh on its joint."""
    p, s_ = U.p, U.s
    from kit.biped import ANKLE_Z, ELBOW_DZ, HIP, KNEE_Z, PELVIS, SHOULDER, WRIST_DZ
    for side, s in (('l', 1), ('r', -1)):
        y = s * HIP
        hip, knee, ankle = (PELVIS[0], y, PELVIS[2]), (PELVIS[0], y, KNEE_Z), (PELVIS[0], y, ANKLE_Z)
        # The legs: the dark suit, pearl knee caps, pearl greaves down the shins, pearl boots.
        sk.attach(geo.limb(f'thigh_{side}', p(hip), p(knee), s_(1.4), s_(1.0), M['suit']), f'hip_{side}')
        sk.attach(geo.ellipsoid(f'knee_cap_{side}', p(0.85, y, 10.5), (s_(0.8), s_(0.95), s_(1.05)), M['pearl']),
                  f'knee_{side}')
        sk.attach(geo.limb(f'shin_{side}', p(knee), p(ankle), s_(1.0), s_(0.62), M['suit']), f'knee_{side}')
        sk.attach(geo.rbox(f'greave_{side}', p(0.8, y, 6.1), (s_(0.75), s_(1.6), s_(6.4)), M['pearl'], bevel=s_(0.3),
                           taper=(1.0, 1.15)), f'knee_{side}')
        sk.attach(geo.ellipsoid(f'ankle_cuff_{side}', p(0.2, y, 2.1), (s_(1.0), s_(1.0), s_(0.9)), M['pearl']),
                  f'ankle_{side}')
        sk.attach(geo.rbox(f'boot_{side}', p(1.1, y, 0.85), (s_(4.6), s_(1.9), s_(1.7)), M['pearl'], bevel=s_(0.6),
                           segs=3), f'ankle_{side}')
        # The arms: the dark suit, a slim pearl plate on each forearm, dark gloves.
        x, sy, z = SHOULDER
        sh, el, wr = (x, s * sy, z), (x, s * (sy + 0.3), z - ELBOW_DZ), (x, s * (sy + 0.4), z - ELBOW_DZ - WRIST_DZ)
        sk.attach(geo.limb(f'upper_arm_{side}', p(sh), p(el), s_(0.95), s_(0.75), M['suit']), f'shoulder_{side}')
        sk.attach(geo.ellipsoid(f'elbow_{side}', p(el), (s_(0.75),) * 3, M['suit']), f'elbow_{side}')
        sk.attach(geo.limb(f'forearm_{side}', p(el), p(wr), s_(0.8), s_(0.64), M['suit']), f'elbow_{side}')
        fa = [e + t * (w - e) for e, w, t in zip(el, wr, (0.3, 0.3, 0.3))], [e + t * (w - e) for e, w, t in
                                                                              zip(el, wr, (0.88, 0.88, 0.88))]
        sk.attach(geo.limb(f'forearm_plate_{side}', p(fa[0]), p(fa[1]), s_(0.9), s_(0.74), M['pearl']), f'elbow_{side}')
        sk.attach(geo.ellipsoid(f'hand_{side}', p(wr[0] + 0.05, wr[1], wr[2] - 0.85), (s_(0.72), s_(0.58), s_(0.95)),
                                M['suit']), f'wrist_{side}')
    # The trunk: the dark suit at the hips and waist, a dark belt, the skirt's pearl plates, a pearl breastplate and
    # belly plate with the player-colour panel, a high dark collar.
    sk.attach(geo.rbox('hips', p(0.1, 0, 16.4), (s_(3.6), s_(5.0), s_(3.6)), M['suit'], bevel=s_(0.8), segs=3),
              'pelvis')
    sk.attach(geo.rbox('waist', p(0.1, 0, 19.7), (s_(2.9), s_(4.3), s_(4.4)), M['suit'], bevel=s_(0.8),
                       taper=(1.15, 1.3), segs=3), 'spine')
    sk.attach(geo.rbox('belt', p(0.15, 0, 18.1), (s_(3.9), s_(5.3), s_(1.0)), M['gun'], bevel=s_(0.35)), 'pelvis')
    for side in 'lr':
        for i, (zt, r) in enumerate(SKIRT):
            sk.attach(_arc(f'skirt_{side}{i}', (0.1, 0.0), r, zt, 33, 157, side, 0.85, 0.36, M['pearl']), 'pelvis')
    sk.attach(geo.rbox('breastplate', p(0.25, 0, 24.5), (s_(3.8), s_(5.7), s_(5.4)), M['pearl'], bevel=s_(1.0),
                       taper=(1.0, 1.12), segs=3), 'chest')
    sk.attach(geo.rbox('chest_panel', p(2.0, 0, 24.9), (s_(0.6), s_(3.8), s_(3.3)), M['team'], bevel=s_(0.3),
                       rot=(0, -8, 0)), 'chest')
    sk.attach(geo.rbox('belly_plate', p(0.45, 0, 20.9), (s_(2.9), s_(4.4), s_(2.6)), M['pearl'], bevel=s_(0.6),
                       segs=3), 'spine')
    sk.attach(geo.rbox('belly_panel', p(1.85, 0, 21.0), (s_(0.5), s_(2.4), s_(2.1)), M['team'], bevel=s_(0.2)),
              'spine')
    sk.attach(geo.limb('collar', p(0.25, 0, 26.9), p(0.3, 0, 28.1), s_(1.3), s_(1.12), M['suit']), 'chest')
    sk.attach(geo.limb('neck', p(0.25, 0, 27.6), p(0.5, 0, 30.4), s_(0.95), s_(0.85), M['skin']), 'neck')
    # The head: the dusky skull and face, the eyes glowing, the forehead plate, the dreadlocks.
    sk.attach(geo.ellipsoid('skull', p(0.45, 0, 32.3), (s_(2.1), s_(1.6), s_(2.4)), M['skin'], segs=24, rings=14),
              'head')
    for side, s in (('l', 1), ('r', -1)):
        sk.attach(geo.ellipsoid(f'eye_{side}', p(2.38, s * 0.62, 32.3), (s_(0.2), s_(0.33), s_(0.16)), M['eyes'],
                                segs=8, rings=4), 'head')
    sk.attach(geo.ellipsoid('forehead_plate', p(1.45, 0, 33.9), (s_(1.55), s_(2.05), s_(0.95)), M['pearl'],
                            segs=20, rings=10), 'head')     # its lit top reads as the painting's pale band at 64 px
    sk.attach(geo.ellipsoid('hair', p(-0.05, 0, 32.75), (s_(2.0), s_(1.72), s_(2.2)), M['hair'], segs=20, rings=12),
              'head')
    for i, a in enumerate((0, 22, -22, 44, -44, 66, -66, 88, -88, 108, -108, 124, -124)):
        u = (-math.cos(math.radians(a)), math.sin(math.radians(a)))
        side = abs(a) >= 88
        root = (-0.05 + 1.7 * u[0] - (0.5 if side else 0.0), 1.45 * u[1], 34.0)
        over = (0.15 + 2.25 * u[0], 1.95 * u[1], 32.6)
        drop = 4.6 if side else (5.0 if abs(a) > 50 else 6.0)    # above the breastplate, or behind the back
        end = (0.15 + (2.45 + 0.004 * abs(a)) * u[0] + (0.6 if side else 0.0), 2.25 * u[1], 32.6 - drop)
        mid = tuple(0.5 * (o + e) for o, e in zip(over, end))
        mid = (mid[0] + 0.25 * u[0], mid[1] + 0.25 * u[1], mid[2])
        sk.attach(geo.tube(f'dread{i}', [p(root), p(over), p(mid), p(end)], s_(0.42), s_(0.3), M['hair'], segs=6,
                           steps=3), 'head')
    # The tail: the Legionnaire's (legionnaire.figure).
    tail = [leg.TAIL_ROOT, (-4.4, -0.5, 14.6), (-7.2, -1.8, 12.0), (-9.4, -3.6, 8.4), (-10.6, -5.4, 4.6),
            (-11.0, -6.6, 1.4), (-10.8, -7.2, 0.35)]
    sk.attach(geo.tube('tail', [p(q) for q in tail], s_(0.95), s_(0.38), M['skin'], segs=10, power=0.9), 'tail')


def _hold(sk, chest_turn, fists):
    """The `hold` for hands closing on points of the idle's world (base su): per side (fist, elbow pole). The wrist is
    set back along the forearm so the fist (built 0.85 su past the wrist) closes on its point."""
    biped.stance(sk)
    sk.turn('chest', (0, 0, 1), chest_turn)
    hold = {}
    for side, (fist, pole) in fists.items():
        target, wrist = Vector(fist), Vector(fist)
        for _ in range(3):
            sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', wrist, pole, (0, -1, 0))
            elbow = U.base(sk.world(f'elbow_{side}'))
            wrist = target - 0.85 * (target - elbow).normalized()
        hold[side] = (tuple(wrist), tuple(pole))
    sk.reset()
    return hold


def glaive(M):
    """The glaive at the idle, its staff through both fists (GLAIVE_FISTS): a dark staff, a pearl butt cap and ring,
    a pearl socket and guard, the long single-edged blade curving up, glowing pale violet."""
    p, s_ = U.p, U.s
    fr, fl = Vector(GLAIVE_FISTS['r'][0]), Vector(GLAIVE_FISTS['l'][0])
    d = (fl - fr).normalized()
    butt = fr - BUTT_BELOW * d
    socket = fl + BLADE_ABOVE * d
    n = (Vector((0.0, 0.0, 1.0)) - d.z * d).normalized()     # the blade curves up, in the plane of d and the vertical
    across = d.cross(n)
    rot = Matrix((d, n, across)).transposed()
    out = [
        geo.limb('glaive_staff', p(butt), p(socket), s_(0.48), s_(0.48), M['staff']),
        geo.ellipsoid('glaive_butt', p(butt), (s_(0.85), s_(0.66), s_(0.66)), M['pearl'], rot=rot),
        geo.limb('glaive_ring', p(butt + 1.3 * d), p(butt + 2.2 * d), s_(0.6), s_(0.6), M['pearl']),
        geo.limb('glaive_socket', p(socket - 1.7 * d), p(socket + 0.2 * d), s_(0.62), s_(0.68), M['pearl']),
        geo.ellipsoid('glaive_guard', p(socket + 0.2 * d), (s_(0.32), s_(1.15), s_(0.7)), M['pearl'], rot=rot),
    ]
    # The blade bends up towards the vertical: at the concept's facing its tip lands on the painting's, and it stays
    # long on screen where the glaive points at the camera. Two pieces on one curve: it widens to about four fifths of
    # its length, then narrows to a short point (the painting's broad blade: about 3 native px across to near the tip).
    b, up = BLADE_LEN, Vector((0.0, 0.0, 1.0))

    def curve(t):
        return socket + max(t * b, 0.3) * d + BLADE_RISE * t * t * up
    for name, ts, r0, r1, power in (('glaive_blade', (0.0, 0.2, 0.4, 0.6, 0.8), 1.0, 1.4, 1.0),
                                    ('glaive_blade_point', (0.8, 0.87, 0.93, 0.975, 1.0), 1.4, 0.12, 2.5)):
        out.append(geo.tube(name, [p(curve(t)) for t in ts], s_(r0), s_(r1), M['blade'], segs=10, flat=0.5,
                            up=(0.0, 0.0, 1.0), power=power))
    return out


def psion():
    """The Psion: `Asset` with the one part `body`. Frame 1 the idle; frames 2 to 9 the move."""
    asset = geo.empty('Asset')
    body = geo.empty('body', parent=asset)
    M = psion_materials()
    sk = leg.skeleton(body)
    psion_figure(sk, M)
    guards = {side: guard(M, side) for side in 'lr'}
    chest_turn = 0.0
    hold = _hold(sk, chest_turn, GLAIVE_FISTS)

    def attach():
        hang_guards(sk, guards)
        for o in glaive(M):
            sk.attach_posed(o, 'wrist_r')

    biped.animate(sk, U, hold, chest_turn, attach=attach, extra=leg.tail_swing, speed=SPEED['psion'])
    return asset
