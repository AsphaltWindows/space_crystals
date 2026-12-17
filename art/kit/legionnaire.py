"""The Legionnaire, the Colonists' heavy infantry, in its two forms: art/assets/sabre_legionnaire (SabreLegionnaire) and
art/assets/rifle_legionnaire (RifleLegionnaire), one model.

Look: artifacts/art_director/style_guide.md > Colonists, the concepts the user chose on 2026-12-16, L3-N-LC28 (sabre
form) and L5-N-LG7 (rifle form): artifacts/art_director/previews/legionnaire/. Brief:
artifacts/art_director/briefs/legionnaire.md. Proportions: the block-out those concepts were painted over
(art/studies/0005_infantry/figures_col2.py, col4 to col6), modelled at the humans' 35 su and drawn a tenth taller
(38.5 su to the helmet's top). Front +X, its left +Y, places in base su. The skeleton, the idle stance and the run
are the shared biped's (art/kit/biped.py).

Player colour (TeamColor): the shoulder domes and the chest panel. The eyes glow one pale blue for every player (the
user, 2026-12-17: "They shouldn't follow the player color"); the sabre and the rifle's muzzle glow violet.
"""
import math

from mathutils import Matrix, Vector

from kit import biped, geo
from kit.biped import ANKLE_Z, ELBOW_DZ, HIP, KNEE_Z, PELVIS, SHOULDER, WRIST_DZ

SCALE = 38.5 / 35
U = geo.Units(SCALE)
SPEED = 176                      # MaxSpeed, su/s (legionnaire_sabre.md, legionnaire_rifle.md)
TAIL_ROOT = (-1.6, 0.0, 15.6)    # behind the seat, not at the belt (the user, 2026-12-16)


def materials():
    return {
        'pearl': geo.material('pearl', '#8c87a8', rough=0.42, metal=0.05),   # matched at 64 px to the concepts
        'suit': geo.material('suit', '#24242f', rough=0.6),
        'skin': geo.material('skin', '#5f6f88', rough=0.55),
        'visor': geo.material('visor', '#1a1826', rough=0.2, metal=0.4),
        'gun': geo.material('gun', '#55555f', rough=0.5, metal=0.3),
        'team': geo.team_material(rough=0.35),
        'eyes': geo.light_material('eyes', '#cfe4ff'),
        'blade': geo.light_material('blade', '#d4b8ff'),
        'muzzle': geo.light_material('muzzle_light', '#b48cff'),
    }


def skeleton(body):
    return biped.skeleton(body, U, extra=[('tail', TAIL_ROOT, 'pelvis')])


def figure(sk, M):
    """The body at rest, every mesh on its joint."""
    p, s_ = U.p, U.s
    for side, s in (('l', 1), ('r', -1)):
        y = s * HIP
        hip, knee, ankle = (PELVIS[0], y, PELVIS[2]), (PELVIS[0], y, KNEE_Z), (PELVIS[0], y, ANKLE_Z)
        # The legs: the dark suit, a long pearl plate down each thigh's front, a pearl strip down each shin, pearl
        # knee caps and boots.
        sk.attach(geo.limb(f'thigh_{side}', p(hip), p(knee), s_(1.4), s_(1.0), M['suit']), f'hip_{side}')
        sk.attach(geo.rbox(f'thigh_plate_{side}', p(1.15, y, 14.6), (s_(0.7), s_(1.5), s_(5.4)), M['pearl'],
                           bevel=s_(0.3)), f'hip_{side}')
        sk.attach(geo.ellipsoid(f'knee_cap_{side}', p(0.85, y, 10.5), (s_(0.75), s_(0.9), s_(1.0)), M['pearl']),
                  f'knee_{side}')
        sk.attach(geo.limb(f'shin_{side}', p(knee), p(ankle), s_(1.0), s_(0.62), M['suit']), f'knee_{side}')
        sk.attach(geo.rbox(f'shin_strip_{side}', p(0.85, y, 6.0), (s_(0.5), s_(0.75), s_(6.0)), M['pearl'],
                           bevel=s_(0.2)), f'knee_{side}')
        sk.attach(geo.ellipsoid(f'ankle_cuff_{side}', p(0.2, y, 2.1), (s_(1.0), s_(1.0), s_(0.9)), M['pearl']),
                  f'ankle_{side}')
        sk.attach(geo.rbox(f'boot_{side}', p(1.1, y, 0.85), (s_(4.6), s_(1.9), s_(1.7)), M['pearl'],
                           bevel=s_(0.6), segs=3), f'ankle_{side}')
        # The arms: pearl upper arms and forearm bracers, dark elbows and gloves.
        x, sy, z = SHOULDER
        sh, el, wr = (x, s * sy, z), (x, s * (sy + 0.3), z - ELBOW_DZ), (x, s * (sy + 0.4), z - ELBOW_DZ - WRIST_DZ)
        sk.attach(geo.limb(f'upper_arm_{side}', p(sh), p(el), s_(0.95), s_(0.75), M['pearl']), f'shoulder_{side}')
        sk.attach(geo.ellipsoid(f'elbow_{side}', p(el), (s_(0.75),) * 3, M['suit']), f'elbow_{side}')
        sk.attach(geo.limb(f'bracer_{side}', p(el), p(wr), s_(0.82), s_(0.66), M['pearl']), f'elbow_{side}')
        sk.attach(geo.ellipsoid(f'hand_{side}', p(wr[0] + 0.05, wr[1], wr[2] - 0.85), (s_(0.72), s_(0.58), s_(0.95)),
                                M['suit']), f'wrist_{side}')
        # The shoulder domes, player colour.
        sk.attach(geo.ellipsoid(f'dome_{side}', p(0.05, s * 4.45, 28.5), (s_(2.15), s_(2.0), s_(1.8)), M['team']),
                  'chest')
    # The trunk: the dark suit at the hips and waist, a pearl chest plate with the player-colour panel.
    sk.attach(geo.rbox('hips', p(0.1, 0, 16.4), (s_(3.6), s_(5.0), s_(3.6)), M['suit'], bevel=s_(0.8), segs=3),
              'pelvis')
    sk.attach(geo.rbox('waist', p(0.1, 0, 19.7), (s_(2.9), s_(4.3), s_(4.4)), M['suit'], bevel=s_(0.8),
                       taper=(1.15, 1.3), segs=3), 'spine')
    sk.attach(geo.rbox('chest', p(0.25, 0, 24.6), (s_(3.9), s_(6.0), s_(5.2)), M['pearl'], bevel=s_(1.0),
                       taper=(1.0, 1.12), segs=3), 'chest')
    sk.attach(geo.rbox('chest_panel', p(2.2, 1.3, 25.2), (s_(0.6), s_(2.4), s_(2.8)), M['team'], bevel=s_(0.25),
                       rot=(0, -10, 0)), 'chest')
    sk.attach(geo.limb('neck', p(0.25, 0, 27.4), p(0.5, 0, 30.4), s_(0.95), s_(0.85), M['suit']), 'neck')
    # The closed helmet: a pearl shell, a dark visor across the front at eye level, the eyes glowing through it.
    sk.attach(geo.ellipsoid('helmet', p(0.45, 0, 32.3), (s_(2.35), s_(1.8), s_(2.65)), M['pearl'], segs=24,
                            rings=14), 'head')
    sk.attach(geo.ellipsoid('visor', p(2.2, 0, 32.15), (s_(1.05), s_(1.65), s_(0.62)), M['visor'], segs=20, rings=8),
              'head')
    for side, s in (('l', 1), ('r', -1)):
        sk.attach(geo.ellipsoid(f'eye_{side}', p(3.15, s * 0.55, 32.15), (s_(0.25), s_(0.36), s_(0.18)), M['eyes'],
                                segs=8, rings=4), 'head')
    # The tail: from behind the seat it arcs out, back and to its right, and curves down to a thin tip on the ground.
    tail = [TAIL_ROOT, (-4.4, -0.5, 14.6), (-7.2, -1.8, 12.0), (-9.4, -3.6, 8.4), (-10.6, -5.4, 4.6),
            (-11.0, -6.6, 1.4), (-10.8, -7.2, 0.35)]
    sk.attach(geo.tube('tail', [p(q) for q in tail], s_(0.95), s_(0.38), M['skin'], segs=10, power=0.9), 'tail')


def rifle(M, frame, muzzle_point, lit=True):
    """The gun (the same in both forms): short, thick and boxy, a blunt muzzle glowing violet (`lit`), or dark when
    holstered (style_guide.md > Colonists: "muzzle dark", as in L3-N-LC5). Built along +X (muzzle forward), its grip
    down, the origin at the top of the grip, then placed by `frame` (a 4x4 matrix in base su). With `muzzle_point`,
    an empty `muzzle` at the muzzle's face (the contract's point: where shots start)."""
    s_ = U.s
    parts = [
        ('stock', (-2.7, 0, 0.55), (3.2, 1.1, 1.7), 0.25),
        ('receiver', (1.6, 0, 0.9), (6.6, 1.6, 2.2), 0.3),
        ('shroud', (6.3, 0, 1.05), (3.0, 1.45, 1.6), 0.3),
        ('grip', (0.1, 0, -0.85), (1.0, 0.8, 1.9), 0.2),
        ('fore_grip', (4.3, 0, -0.25), (1.5, 1.0, 0.8), 0.2),
        ('sight', (1.2, 0, 2.15), (2.8, 0.6, 0.5), 0.15),
    ]
    objs = []
    place = frame.copy()
    place.translation = U.p(frame.translation)
    for name, at, size, bevel in parts:
        o = geo.rbox(f'rifle_{name}', Vector(at) * U.k, tuple(s_(v) for v in size), M['gun'], bevel=s_(bevel))
        objs.append(o)
    objs.append(geo.ellipsoid('rifle_muzzle', Vector((7.9, 0, 1.05)) * U.k, (s_(0.4), s_(0.85), s_(0.85)),
                              M['muzzle'] if lit else M['visor'], segs=12, rings=8))
    for o in objs:
        o.data.transform(place)
    if muzzle_point:
        objs.append(geo.empty('muzzle', place @ (Vector((8.3, 0, 1.05)) * U.k)))
    return objs


def held_rifle_frame():
    """The rifle form's gun at the right shoulder, the butt in the shoulder's pocket, aimed forward and a touch
    down (from the block-out figures_col6.py)."""
    m = Matrix.Rotation(math.radians(2), 4, 'Y')     # muzzle a touch down
    m.translation = (3.8, -1.9, 28.4)
    return m


def holstered_rifle_frame():
    """The sabre form's gun holstered snug at the right hip: grip up by the hip, running down the outside of the thigh,
    muzzle down (L3-N-LC28, as L3-N-LC5)."""
    # +X (muzzle) down, a little forward; +Z (top) back; +Y outward.
    m = Matrix(((0.0, 0.0, -1.0), (0.0, -1.0, 0.0), (-1.0, 0.0, 0.0))).transposed().to_4x4()
    m = Matrix.Rotation(math.radians(-12), 4, 'Y') @ m
    m.translation = (1.2, -4.0, 17.8)
    return m


def sabre(sk, M):
    """The two-handed curved sabre at the ready, both hands on the hilt, the blade up and forward (the block-out's
    pose; L3-N-LC5's blade: one smooth, clean curve)."""
    p, s_ = U.p, U.s
    hilt = geo.limb('sabre_hilt', p(4.5, -2.0, 18.4), p(6.1, 0.0, 22.2), s_(0.42), s_(0.42), M['gun'])
    guard = geo.ellipsoid('sabre_guard', p(6.1, 0.0, 22.2), (s_(0.7), s_(0.7), s_(0.3)), M['gun'],
                          rot=Vector((0, 0, 1)).rotation_difference(Vector((1.6, 2.0, 3.8)).normalized()).to_matrix())
    blade = geo.tube('sabre_blade', [p(6.1, 0.0, 22.2), p(8.2, 1.0, 26.8), p(9.9, 1.9, 31.4), p(10.8, 2.6, 35.8)],
                     s_(1.05), s_(0.22), M['blade'], segs=10, flat=0.55, up=(1.0, 0.0, 0.0), power=1.4)
    for o in (hilt, guard, blade):
        sk.attach_posed(o, 'wrist_r')


def sheathed_sabre(sk, M):
    """The rifle form's sabre, sheathed high at the right hip, hung from the belt and angled back behind it."""
    p, s_ = U.p, U.s
    objs = [
        geo.limb('sheath_hilt', p(1.6, -3.7, 17.8), p(3.3, -3.5, 19.1), s_(0.38), s_(0.38), M['gun']),
        geo.ellipsoid('sheath_guard', p(1.65, -3.7, 17.85), (s_(0.35), s_(0.6), s_(0.6)), M['gun']),
        geo.tube('scabbard', [p(1.6, -3.7, 17.8), p(-1.5, -4.2, 16.4), p(-4.6, -4.6, 14.4), p(-7.4, -4.9, 12.0)],
                 s_(0.78), s_(0.35), M['pearl'], segs=10, flat=0.45, up=(0.0, 0.0, 1.0)),
    ]
    for o in objs:
        sk.attach_posed(o, 'pelvis')


HOLD = {   # the idle's hands, base su: per side, the wrist's place and the elbow's pole (biped.arms)
    'sabre': {'r': ((4.35, -2.14, 19.85), (1.0, -8.0, 23.0)), 'l': ((5.15, 0.18, 21.44), (2.5, 8.0, 23.5))},
    'rifle': {'r': ((3.5, -2.3, 26.9), (1.0, -8.0, 20.0)), 'l': ((7.4, -1.6, 27.0), (4.0, 6.0, 21.0))},
}
CHEST_TURN = {'sabre': 0.0, 'rifle': -15.0}     # the rifle form bladed: the left shoulder forward, the right back


def tail_swing(sk, k, yaw):
    """The run's tail: the tip kept off the ground as the hips drop, swinging against the hips."""
    sk.turn('tail', (0, 1, 0), 4.5 * biped.DROP[k])
    sk.turn('tail', (0, 0, 1), -1.2 * yaw)


def build(form):
    """The model for one form ('sabre' or 'rifle'): `Asset` with the one part `body`. Timeline frame 1 is the idle;
    frames 2 to 9 the move (asset.toml)."""
    asset = geo.empty('Asset')
    body = geo.empty('body', parent=asset)
    M = materials()
    sk = skeleton(body)
    figure(sk, M)

    def attach():
        if form == 'sabre':
            sabre(sk, M)
            for o in rifle(M, holstered_rifle_frame(), muzzle_point=False, lit=False):
                sk.attach_posed(o, 'pelvis')
        else:
            for o in rifle(M, held_rifle_frame(), muzzle_point=True):
                sk.attach_posed(o, 'wrist_r')
            sheathed_sabre(sk, M)

    biped.animate(sk, U, HOLD[form], CHEST_TURN[form], attach=attach, extra=tail_swing, speed=SPEED)
    return asset
