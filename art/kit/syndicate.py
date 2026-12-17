"""The Syndicate's infantry, one kit: the Guard, the Agent and the Grenadier (art/assets/guard, agent, grenadier).

Look: artifacts/art_director/style_guide.md > Syndicate, the concepts the user chose: the Guard S6-C-GU13, the Agent
S6-C-AG32, the Grenadier S6-C-GR187 (its launcher from the side: S6-C-GR159), artifacts/art_director/previews/; the
canon legs and stance, previews/syndicate/legs.jpg. Briefs: artifacts/art_director/briefs/{guard,agent,grenadier}.md.
Proportions: the block-outs the concepts were painted over (art/studies/0005_infantry/figures_syn5.py, and
figures_syn6.py's canon_legs for the legs): a slim human of 35 su lifted 7 su by the leg extension, about 43 su to
the top of the hood with the head a tenth bigger (the paintings' heads are); the Guard a little broader (k 1.05), the
Agent (0.95) and the Grenadier (0.92) slimmer.

The skeleton is the faction's own, with the joint names of art/kit/biped.py, so rig.Skeleton poses it the same way;
biped's places don't fit the canon legs (hips at 25 su, knees at 17.2, the ground pad straight under the knee). From
each knee down, the shin, the boot, the footplate, the post, the leaf spring and the pad are one rigid piece (the
style guide), so the leg is two segments: the thigh, and the lower leg from the knee to the pad. The joint named
`ankle` is the pad's sole, the end the run's IK places on the ground. The idle is the canon stance, which is the rest
pose: hips extended and locked, thighs straight under an upright torso, knees slightly bent (the shin sloping back
to the boot), feet side by side, the boots pitched toe-down on their footplates. The move: a bounding run of 8 frames
on the stride's clock (biped.py's scheme: each pad planted through a slow part of the stride), drawn for this leg.

Player colour (TeamColor): the jumpsuit's shoulders, upper sleeves and upper chest (the user, 2026-12-16: the gear
keeps its own dark steel). Fixed lights for every player (geo.light_material): the one green eye light on the right
goggle lens (the user: "green eye for everyone"), the amber cells of the power packs and the Agent's pick, the
Grenadier's grenades and ready light, the Guard's red laser. Front +X, the figure's left +Y, places in su.
"""
import math

from mathutils import Matrix, Quaternion, Vector

from kit import geo
from kit.rig import Skeleton

U = geo.Units(1.0)
p, s_ = U.p, U.s

# The rest pose (= the idle stance). Su, the ground at z = 0.
E = 7.0                              # the leg extension: the block-out's human stands this much higher
PELVIS = (0.15, 0.0, 25.0)           # the hips' level
HIP_Y = 1.9
KNEE = (1.0, 2.6, 17.2)              # y: each knee's distance from the middle
PAD = (1.1, 2.9, 0.0)                # the `ankle` joint: the pad's sole, under the ball of the foot
ANKLE = (-2.1, 2.9, 9.7)             # the wearer's own ankle (no joint: rigid with the shin)
HEEL, TOE = (-2.5, 2.9, 9.4), (1.9, 3.0, 7.9)
SPINE, CHEST, NECK, HEAD = (0.1, 0.0, 26.8), (0.2, 0.0, 30.0), (0.3, 0.0, 35.2), (0.4, 0.0, 37.6)
SHOULDER_X, SHOULDER_Y, SHOULDER_Z = 0.1, 3.75, 34.9   # y scaled by the build k
ELBOW_DZ, WRIST_DZ = 5.7, 5.1        # upper arm, forearm (biped's)
SIDES = (('l', 1), ('r', -1))


def materials():
    """Matched at 64 px to the concepts (art/tools/concept_match.py): a dark figure, the lit parts no brighter than
    the paintings' dark steel."""
    return {
        'suit': geo.material('suit', '#2d2c2a', rough=0.55),                 # the true-black jumpsuit
        'hood': geo.material('hood', '#3c3a38', rough=0.4, metal=0.2),      # the close-fitting hood, a sheen
        'web': geo.material('webbing', '#2a2927', rough=0.7),                 # harness, belt, pouches
        'frame': geo.material('frame', '#4d4b48', rough=0.5, metal=0.45),    # the machined exoskeleton
        'steel': geo.material('steel', '#413f3c', rough=0.45, metal=0.45),    # packs, weapons, the Guard's plate
        'edge': geo.material('edge', '#585550', rough=0.45, metal=0.5),      # rings, rims, hubs: worn steel
        'rubber': geo.material('rubber', '#1c1b1a', rough=0.85),             # boots, gloves, pads, cables
        'glass': geo.material('glass', '#0e1113', rough=0.12, metal=0.3),     # the dark goggle lens
        'gun': geo.material('gun', '#605d59', rough=0.4, metal=0.5),          # the Grenadier's launcher, lighter
        'team': geo.team_material(rough=0.45),
        'eye': geo.light_material('eye_light', '#5dff4a'),
        'amber': geo.light_material('amber_light', '#ffa424'),
        'laser': geo.light_material('laser_light', '#ff2e1f'),
    }


# -- shapes -------------------------------------------------------------------------------------------------------

def frame_rot(direction, across=(0.0, 1.0, 0.0)):
    """A rotation turning +Z to `direction` and +X toward `across`."""
    z = Vector(direction).normalized()
    x = Vector(across)
    x = x - x.dot(z) * z
    if x.length < 1e-6:
        x = z.orthogonal()
    x.normalize()
    return Matrix((x, z.cross(x), z)).transposed()


def bar(name, a, b, w, d, mat, across=(0.0, 1.0, 0.0), bevel=0.15, taper=(1.0, 1.0)):
    """A box from a to b (su): w wide toward `across`, d deep across both; its far end scaled by `taper`."""
    a, b = Vector(a), Vector(b)
    bv = min(bevel, w / 2.5, d / 2.5)
    return geo.rbox(name, p((a + b) / 2), (s_(w), s_(d), s_((b - a).length)), mat, bevel=s_(bv),
                    rot=frame_rot(b - a, across), taper=taper)


def rod(name, a, b, r, mat, r2=None, segs=12):
    """A round bar from a to b (su), radius r (to r2 at b)."""
    return geo.limb(name, p(a), p(b), s_(r), s_(r if r2 is None else r2), mat, segs=segs)


def limb(name, a, b, r0, r1, mat, segs=12):
    """A tapered limb from a (radius r0) to b (r1), su."""
    return geo.limb(name, p(a), p(b), s_(r0), s_(r1), mat, segs=segs)


def disc(name, centre, axis, r, depth, mat, segs=14):
    c, ax = Vector(centre), Vector(axis).normalized()
    return rod(name, c - ax * depth / 2, c + ax * depth / 2, r, mat, segs=segs)


def ball(name, at, radii, mat, rot=None, segs=12, rings=8):
    return geo.ellipsoid(name, p(at), tuple(s_(v) for v in radii), mat, rot=rot, segs=segs, rings=rings)


def band(name, pts, w, t, mat, up=(0.0, 1.0, 0.0), steps=4):
    """A flat band along a smooth curve through `pts` (su): w wide toward `up`, t thick (straps, leaf springs)."""
    return geo.tube(name, [p(q) for q in pts], s_(w / 2), s_(w / 2), mat, segs=8, flat=t / w, up=up, steps=steps)


def lerp(a, b, t):
    return Vector(a).lerp(Vector(b), t)


class Local:
    """Places in a frame: origin `o`, x along `fwd`, z toward `up`, y = z × x (su). For weapons and tools built
    where the idle pose puts them."""

    def __init__(self, o, fwd, up=(0.0, 0.0, 1.0)):
        x = Vector(fwd).normalized()
        z = Vector(up)
        z = (z - z.dot(x) * x).normalized()
        self.m = Matrix((x, z.cross(x), z)).transposed()
        self.o = Vector(o)

    def __call__(self, x, y, z):
        return self.o + self.m @ Vector((x, y, z))

    def box(self, name, at, size, mat, bevel=0.12, taper=(1.0, 1.0), turn=None):
        """A box centred at local `at`, `size` along local x, y, z; its +z face scaled by `taper`; `turn` a local
        rotation matrix first."""
        r = self.m @ (turn if turn is not None else Matrix.Identity(3))
        bv = min(bevel, min(size) / 2.5)
        return geo.rbox(name, p(self(*at)), tuple(s_(v) for v in size), mat, bevel=s_(bv), rot=r, taper=taper)

    def bar(self, name, a, b, w, d, mat, across=(0.0, 0.0, 1.0), bevel=0.12):
        return bar(name, self(*a), self(*b), w, d, mat, across=self.m @ Vector(across), bevel=bevel)

    def rod(self, name, a, b, r, mat, r2=None, segs=12):
        return rod(name, self(*a), self(*b), r, mat, r2, segs)

    def dir(self, v):
        return self.m @ Vector(v)


# -- the skeleton -------------------------------------------------------------------------------------------------

def rest(side, k=1.0):
    """A side's rest joints, su: hip, knee, ankle (the pad's sole), shoulder, elbow, wrist."""
    s = 1 if side == 'l' else -1
    sy = SHOULDER_Y * k
    return {'hip': (PELVIS[0], s * HIP_Y, PELVIS[2]), 'knee': (KNEE[0], s * KNEE[1], KNEE[2]),
            'ankle': (PAD[0], s * PAD[1], PAD[2]), 'shoulder': (SHOULDER_X, s * sy, SHOULDER_Z),
            'elbow': (SHOULDER_X, s * (sy + 0.3), SHOULDER_Z - ELBOW_DZ),
            'wrist': (SHOULDER_X, s * (sy + 0.4), SHOULDER_Z - ELBOW_DZ - WRIST_DZ)}


def skeleton(body, k=1.0):
    sk = Skeleton(body, U)
    sk.joint('pelvis', PELVIS)
    sk.joint('spine', SPINE, 'pelvis')
    sk.joint('chest', CHEST, 'spine')
    sk.joint('neck', NECK, 'chest')
    sk.joint('head', HEAD, 'neck')
    for side, s in SIDES:
        r = rest(side, k)
        sk.joint(f'hip_{side}', r['hip'], 'pelvis')
        sk.joint(f'knee_{side}', r['knee'], f'hip_{side}')
        sk.joint(f'ankle_{side}', r['ankle'], f'knee_{side}')
        sk.joint(f'shoulder_{side}', r['shoulder'], 'chest')
        sk.joint(f'elbow_{side}', r['elbow'], f'shoulder_{side}')
        sk.joint(f'wrist_{side}', r['wrist'], f'elbow_{side}')
    return sk


# -- the body, at rest ----------------------------------------------------------------------------------------------

def legs(sk, M, k):
    """The canon legs (style guide; figures_syn6.canon_legs, the painted N-GU7 legs): the black suit over the
    thighs and shins, laced boots pitched toe-down on footplates, a short post from under the ball of the foot to a
    rubber pad on the ground; the exoskeleton's frame down the outside of each leg (a strut from the hip actuator to
    the knee actuator, another from the knee to the footplate) and a curved leaf spring from behind the knee down
    behind the calf and the heel, bending forward into the pad's back."""
    for side, s in SIDES:
        hip, knee = Vector((PELVIS[0], s * HIP_Y, PELVIS[2])), Vector((KNEE[0], s * KNEE[1], KNEE[2]))
        ankle, heel, toe = (Vector((v[0], s * v[1], v[2])) for v in (ANKLE, HEEL, TOE))
        pad = Vector((PAD[0], s * PAD[1], PAD[2]))
        H, K = f'hip_{side}', f'knee_{side}'
        # the wearer's leg in the black suit
        sk.attach(limb(f'thigh_{side}', hip, knee, 1.62 * k, 1.18 * k, M['suit']), H)
        sk.attach(ball(f'knee_{side}', knee + Vector((0.15, 0, 0)), (1.2 * k, 1.15 * k, 1.25 * k), M['suit']), K)
        sk.attach(limb(f'shin_{side}', knee, ankle, 1.18 * k, 0.8 * k, M['suit']), K)
        # the boot: a shaft up the shin, the foot pitched toe-down
        sk.attach(limb(f'boot_shaft_{side}', lerp(ankle, knee, 0.38), ankle + Vector((-0.2, 0, -0.4)), 1.12, 1.02,
                      M['rubber']), K)
        u = (toe - heel).normalized()
        nd = Vector((u.z, 0.0, -u.x))                 # square to the sole, downward
        sk.attach(bar(f'boot_{side}', heel + nd * 0.1, toe + u * 0.4 + nd * 0.15, 2.0, 1.9, M['rubber'],
                      across=(0, 1, 0), bevel=0.55, taper=(1.0, 0.75)), K)
        # the footplate under the sole, a strap over the toes
        pl0, pl1 = heel + nd * 1.05 - u * 0.5, toe + nd * 0.75 + u * 0.6
        sk.attach(bar(f'footplate_{side}', pl0, pl1, 2.6, 0.5, M['frame'], across=(0, 1, 0), bevel=0.15), K)
        st = lerp(heel, toe, 0.62) - nd * 0.55
        sk.attach(bar(f'foot_strap_{side}', st - nd * 0.4, st + nd * 1.05, 2.25, 0.5, M['frame'],
                      across=(0, 1, 0), bevel=0.15), K)
        # the post from under the ball of the foot to the pad, and the pad
        top = lerp(pl0, pl1, (pad.x - pl0.x) / (pl1.x - pl0.x))
        sk.attach(rod(f'post_{side}', top, Vector((pad.x, pad.y, 0.6)), 0.42, M['frame']), K)
        sk.attach(rod(f'post_collar_{side}', Vector((pad.x, pad.y, 1.5)), Vector((pad.x, pad.y, 0.6)), 0.62,
                      M['frame'], r2=0.7), K)
        sk.attach(geo.rbox(f'pad_{side}', p(pad.x - 0.1, pad.y, 0.35), (s_(3.8), s_(2.3), s_(0.7)), M['rubber'],
                           bevel=s_(0.25), segs=2), f'ankle_{side}')
        # the frame: hip actuator, thigh strut, knee actuator, shin strut to the footplate
        hip_a = Vector((PELVIS[0], s * 3.95, PELVIS[2]))
        knee_a = Vector((KNEE[0], s * 4.1, KNEE[2]))
        sk.attach(disc(f'hip_act_{side}', hip_a, (0, 1, 0), 1.05, 0.8, M['frame']), H)
        sk.attach(bar(f'thigh_strut_{side}', hip_a, knee_a, 1.0, 0.55, M['frame'], across=(1, 0, 0)), H)
        sk.attach(disc(f'knee_act_{side}', knee_a, (0, 1, 0), 0.95, 0.85, M['frame']), K)
        sk.attach(disc(f'knee_hub_{side}', knee_a + Vector((0, s * 0.45, 0)), (0, 1, 0), 0.5, 0.2, M['edge']), K)
        foot_a = Vector((pl0.x + 1.2, s * 4.05, pl0.z + 0.35))
        sk.attach(bar(f'shin_strut_{side}', knee_a, foot_a, 0.95, 0.5, M['frame'], across=(1, 0, 0)), K)
        # the leaf spring: from a bracket behind the knee, down behind the calf and the heel, into the pad's back
        spring = [knee_a + Vector((-0.6, 0, 0.1)), Vector((-1.9, s * 3.65, 13.4)), Vector((-3.5, s * 3.25, 9.6)),
                  Vector((-4.0, s * 3.0, 5.6)), Vector((-3.3, s * 2.9, 2.5)), Vector((-1.6, s * 2.9, 0.85)),
                  Vector((-0.2, s * 2.9, 0.75))]
        sk.attach(band(f'spring_{side}', spring, 1.6, 1.0, M['frame'], up=(0, 1, 0), steps=5), K)


def trunk(sk, M, k, blue_low=31.3):
    """The black jumpsuit's trunk, the player-colour upper chest and shoulders, the neck; the exoskeleton's hip belt
    joining the leg frames, the segmented spine column, the collar, the shoulder yoke and actuators; the webbing
    belt."""
    # the suit (the block-out's human, lifted by E); the chest in player colour, as the jumpsuit's upper part
    sk.attach(geo.rbox('hips', p(0.15, 0, 24.4), (s_(3.9 * k), s_(5.9 * k), s_(3.6)), M['suit'], bevel=s_(0.9),
                       segs=3), 'pelvis')
    sk.attach(geo.rbox('waist', p(0.15, 0, 28.6), (s_(3.4 * k), s_(5.3 * k), s_(6.0)), M['suit'], bevel=s_(0.9),
                       taper=(1.15, 1.25), segs=3), 'spine')
    sk.attach(geo.rbox('chest', p(0.2, 0, (blue_low + 35.3) / 2), (s_(4.1 * k), s_(7.2 * k), s_(35.3 - blue_low)),
                       M['team'], bevel=s_(1.0),
                       taper=(0.92, 0.86), segs=3), 'chest')
    sk.attach(rod('neck', (0.3, 0, 34.8), (0.35, 0, 37.6), 0.95 * k, M['suit']), 'neck')
    # the hip belt (rigid, joining the two leg frames) and its side plates down to the hip actuators
    sk.attach(geo.rbox('hip_belt', p(0.1, 0, 23.75), (s_(4.6 * k), s_(7.8), s_(1.3)), M['frame'], bevel=s_(0.3)),
              'pelvis')
    for side, s in SIDES:
        sk.attach(geo.rbox(f'hip_plate_{side}', p(0.15, s * 3.9, 24.3), (s_(2.4), s_(0.55), s_(2.6)), M['frame'],
                           bevel=s_(0.15)), 'pelvis')
    # the webbing belt at the waist, two pouches in front
    sk.attach(geo.rbox('belt', p(0.15, 0, 25.75), (s_(4.1 * k), s_(6.0 * k), s_(1.0)), M['web'], bevel=s_(0.25)),
              'pelvis')
    for y in (-1.6, 1.6):
        sk.attach(geo.rbox(f'pouch{y:+.0f}', p(2.15 * k, y, 25.3), (s_(0.9), s_(1.3), s_(1.5)), M['web'],
                           bevel=s_(0.2)), 'pelvis')
    # the spine column: segments from the hips to the base of the skull, leaning back at the top
    for i in range(14):
        z = 23.2 + i * 1.0
        x = -2.15 * k if z < 33.5 else -2.15 * k + (z - 33.5) / 4.0 * 0.9
        joint = 'pelvis' if z < 26.5 else 'spine' if z < 30.0 else 'chest'
        sk.attach(geo.rbox(f'vertebra{i}', p(x, 0, z), (s_(1.0), s_(1.45 if i % 2 else 1.1), s_(0.55)), M['frame'],
                           bevel=s_(0.1)), joint)
    # the collar round the neck, the shoulder yoke behind, the shoulder actuators
    sk.attach(disc('collar', (0.15, 0, 36.6), (0, 0, 1), 1.5 * k, 0.55, M['frame'], segs=16), 'chest')
    sk.attach(rod('yoke', (-2.3, -3.8 * k, 36.0), (-2.3, 3.8 * k, 36.0), 0.4, M['frame']), 'chest')
    for side, s in SIDES:
        y = s * (SHOULDER_Y * k + 1.35)
        sk.attach(disc(f'shoulder_act_{side}', (0.1, y, SHOULDER_Z), (0, 1, 0), 0.85, 0.6, M['frame']), 'chest')
        sk.attach(rod(f'yoke_arm_{side}', (-2.3, s * 3.8 * k, 36.0), (0.0, y, 35.4), 0.3, M['frame']), 'chest')


def arms(sk, M, k):
    """The arms at rest, hanging: the player-colour upper sleeves and shoulders, the black forearms and gloves; the
    exoskeleton's struts down the outside of the upper arm and the forearm, an actuator at the elbow, a cuff at the
    wrist."""
    for side, s in SIDES:
        r = rest(side, k)
        sh, el, wr = (Vector(r[j]) for j in ('shoulder', 'elbow', 'wrist'))
        S, E_, W = f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}'
        sk.attach(ball(f'delt_{side}', sh + Vector((0, s * 0.35, 0.3)), (1.8 * k, 1.75 * k, 1.85 * k), M['team']), S)
        sk.attach(limb(f'upper_arm_{side}', sh, el, 1.22 * k, 0.95 * k, M['team']), S)
        sk.attach(ball(f'elbow_{side}', el, (0.8 * k,) * 3, M['suit']), E_)
        sk.attach(limb(f'forearm_{side}', el, wr, 0.8 * k, 0.6 * k, M['suit']), E_)
        sk.attach(ball(f'hand_{side}', wr + Vector((0.05, 0, -0.85)), (0.72, 0.55, 0.95), M['rubber']), W)
        out = Vector((0, s, 0))
        sh_a, el_a, wr_a = sh + out * 1.35, el + out * 1.0, wr + out * 0.75 + Vector((0, 0, 0.6))
        sk.attach(bar(f'upper_strut_{side}', sh_a, el_a, 0.75, 0.4, M['frame'], across=(1, 0, 0)), S)
        sk.attach(disc(f'elbow_act_{side}', el_a, (0, 1, 0), 0.7, 0.5, M['frame']), E_)
        sk.attach(bar(f'fore_strut_{side}', el_a, wr_a, 0.65, 0.4, M['frame'], across=(1, 0, 0)), E_)
        sk.attach(disc(f'wrist_cuff_{side}', wr + Vector((0, 0, 0.55)), (0, 0, 1), 0.78, 0.6, M['frame']), E_)


HEAD_SCALE = 1.1                     # the concepts' heads are a little bigger than the block-out's
HEAD_O = Vector((0.3, 0.0, 37.3))    # scaled about the neck's top


def head(sk, M, k):
    """The close-fitting hood (it reads as a dark helmet), a strap at the goggles, the goggles with the one green
    eye light on the right lens, the rounded respirator with one front filter."""
    def h(x, y, z):
        return HEAD_O + (Vector((x, y, z)) - HEAD_O) * HEAD_SCALE

    def r(*v):
        return tuple(x * HEAD_SCALE for x in v)

    sk.attach(ball('hood', h(0.05, 0, 39.65), r(2.45, 2.05, 2.5), M['hood'], segs=20, rings=12), 'head')
    sk.attach(ball('hood_band', h(0.1, 0, 39.75), r(2.52, 2.12, 0.55), M['web'], segs=20, rings=6), 'head')
    for y, mat in ((-0.78, M['eye']), (0.78, M['glass'])):
        sk.attach(disc(f'goggle_rim{y:+.0f}', h(2.25, y, 39.75), (1, 0, 0), *r(0.72, 0.7), M['frame']), 'head')
        sk.attach(disc(f'goggle_lens{y:+.0f}', h(2.62, y, 39.75), (1, 0, 0), *r(0.6, 0.12), mat), 'head')
    sk.attach(ball('respirator', h(2.0, 0, 37.95), r(1.15, 1.25, 1.0), M['rubber']), 'head')
    sk.attach(disc('filter', h(3.05, 0, 37.6), (1, 0, 0.25), *r(0.62, 0.55), M['frame']), 'head')
    sk.attach(disc('filter_face', h(3.35, 0, 37.68), (1, 0, 0.25), *r(0.45, 0.08), M['edge']), 'head')


def harness(sk, M, k):
    """The black webbing harness of the Agent and the Grenadier: two straps from the pack over the shoulders and
    down the chest to the belt, a cross strap between them."""
    for side, s in SIDES:
        pts = [(-2.6, s * 2.0, 33.6), (-1.4, s * 2.3, 36.3), (0.8, s * 2.3, 36.4), (2.25 * k, s * 1.95, 34.0),
               (2.2 * k, s * 1.8, 30.0), (2.0 * k, s * 1.8, 26.3)]
        sk.attach(band(f'strap_{side}', pts, 1.0, 0.35, M['web'], up=(0, 1, 0)), 'chest')
    sk.attach(bar('cross_strap', (2.35 * k, -2.2, 32.4), (2.35 * k, 2.2, 32.4), 0.9, 0.35, M['web'],
                  across=(0, 0, 1)), 'chest')
    sk.attach(geo.rbox('buckle', p(2.45 * k, 0, 32.4), (s_(0.3), s_(1.0), s_(1.0)), M['frame'], bevel=s_(0.1)),
              'chest')


def power_pack(sk, M, k, big=False):
    """The compact power pack on the back: a dark steel case, small amber cells glowing through windows in its sides
    (one a side) and a thin slot in its back; the Guard's bigger, rising above its shoulders, with a carrying frame and
    terminals on top (it feeds the laser)."""
    if big:
        x, w, d, z0, z1 = -4.45, 3.6, 6.0, 26.2, 38.2
    else:
        x, w, d, z0, z1 = -3.65, 2.4, 4.3, 26.8, 34.8
    zc, h = (z0 + z1) / 2, z1 - z0
    sk.attach(geo.rbox('pack', p(x, 0, zc), (s_(w), s_(d), s_(h)), M['steel'], bevel=s_(0.35), segs=2), 'chest')
    sk.attach(geo.rbox('pack_lid', p(x, 0, z1 - 0.3), (s_(w + 0.2), s_(d + 0.2), s_(0.6)), M['frame'],
                       bevel=s_(0.2)), 'chest')
    for side, s in SIDES:   # a window in each side, near the top, the cell glowing in it
        y = s * (d / 2 + 0.03)
        zz = z1 - 1.0 - h * 0.15
        sk.attach(geo.rbox(f'cell_{side}', p(x + 0.2, y, zz), (s_(0.55), s_(0.12), s_(h * 0.2)), M['amber'],
                           bevel=s_(0.04)), 'chest')
        sk.attach(geo.rbox(f'cell_rim_{side}', p(x + 0.2, y - s * 0.04, zz), (s_(1.0), s_(0.1), s_(h * 0.26)),
                           M['edge'], bevel=s_(0.05)), 'chest')
    sk.attach(geo.rbox('cell_back', p(x - w / 2 - 0.03, 0, z1 - 1.0 - h * 0.2), (s_(0.12), s_(0.45), s_(h * 0.3)),
                       M['amber'], bevel=s_(0.04)), 'chest')
    if big:   # the carrying frame on top, the terminals
        sk.attach(bar('pack_handle', (x - 0.9, -2.0, z1 + 0.55), (x - 0.9, 2.0, z1 + 0.55), 0.5, 0.5, M['frame']),
                  'chest')
        for y in (-2.0, 2.0):
            sk.attach(rod(f'pack_handle_leg{y:+.0f}', (x - 0.9, y, z1), (x - 0.9, y, z1 + 0.6), 0.25, M['frame']),
                      'chest')
        for y in (-1.4, 1.4):
            sk.attach(disc(f'terminal{y:+.0f}', (x + 0.7, y, z1 + 0.25), (0, 0, 1), 0.45, 0.45, M['edge']), 'chest')
    return x, w, d, z0, z1


# -- posing: the idle and the run ---------------------------------------------------------------------------------

# A free hand at the idle hangs by the thigh, a little forward; in the run it pumps against its leg.
HANG = {'l': ((1.0, 5.2, 24.4), (-8.0, 8.0, 29.0)), 'r': ((1.0, -5.2, 24.4), (-8.0, -8.0, 29.0))}


def pose_arms(sk, hold, carry=None, swing=None):
    """The hands: each side's wrist to its hold (place, elbow pole; su, the idle's frame), or hanging free. `carry`
    (a 4x4 matrix, Blender units) moves the idle's holds along with the chest; `swing` (su) pumps a free hand in the
    run: the left hand that far forward, the right as far back."""
    for side, s in (('r', -1), ('l', 1)):
        if side in hold:
            target, pole = hold[side]
        else:
            (x, y, z), pole = HANG[side]
            target = (x, y, z)
            if swing is not None:
                d = swing if side == 'l' else -swing
                target = (x + 0.6 + d, y - s * 0.5, z + 2.4 + 0.3 * abs(d))
                pole = (-8.0, s * 6.0, 26.0)
        if carry is not None:
            target, pole = U.base(carry @ U.p(target)), U.base(carry @ U.p(pole))
        sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', target, pole, (0, -1, 0))


# The move, on the stride's clock (systems/units.md > StrideMovement; contract > A walk on the stride's clock): 8
# frames over one StrideCycle (0.5 s, the default 40% / 10% / 40% / 10%), two per part. Each pad is planted through
# a slow part (the left in frames 2-3, the right in 6-7, counting from 0), stepping back under the hips by the body's
# creep, 5% of the cycle's distance a frame, so it stays put on the ground; then it pushes off and swings through
# both fast parts, the knee folding to lift the long rigid lower leg clear. At 192 su/s a cycle covers 96 su: a
# bounding run on the stilts. A slower unit's pads reach less far (`speed`).
STRIDE_FRAMES = 8
CYCLE = 0.5
REF_D = 96.0
# The right pad, per frame: x ahead of the hips, lift above the ground (su). The left pad is four frames on.
FOOT = [(-4.8, 0.3), (-9.5, 2.5), (-6.0, 2.8), (0.0, 1.8), (5.5, 2.0), (8.0, 1.0), (4.8, 0.0), (0.0, 0.0)]
DROP = [0.6, 0.0, 0.9, 1.1, 0.6, 0.0, 0.9, 1.1]   # the hips below their rest height: low on a planted pad
TRACK = 2.65                                       # each pad's distance from the middle line
LEAN = 6.0                                         # the trunk leaning into the run, degrees


def run_legs(sk, k, speed):
    """The run's legs and trunk at frame k (0-7). Returns the hips' yaw (degrees)."""
    sk.reset()
    f = speed * CYCLE / REF_D
    yaw = -6.0 * f * math.cos(2 * math.pi * (k - 1.5) / STRIDE_FRAMES)
    sk.move('pelvis', (0, 0, -DROP[k]))
    sk.turn('pelvis', (0, 0, 1), yaw)
    sk.turn('spine', (0, 1, 0), LEAN * min(1.0, f))
    sk.turn('chest', (0, 0, 1), -0.6 * yaw)
    for side, s, kk in (('r', -1, k), ('l', 1, (k + 4) % STRIDE_FRAMES)):
        x, lift = FOOT[kk]
        x, lift = x * f, lift * min(1.0, f) ** 0.5
        target = (PELVIS[0] + x, s * TRACK, PAD[2] + lift)
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', target, (x + 14.0, s * TRACK, 20.0), (0, 1, 0))
        # the pad on its pivot stays level (flat on the ground when planted), turned only with the hips
        sk.set_world_rot(f'ankle_{side}', Quaternion((0.0, 0.0, 1.0), math.radians(yaw)))
    return yaw


def animate(sk, hold, speed, attach=None):
    """Keys the idle (the canon stance, the rest pose) at frame 1 and the run at frames 2-9. `hold`: the hands'
    places (per side: wrist place and elbow pole, su; a side left out hangs free and pumps in the run). `attach()`
    builds the held and carried gear on the idle pose, before it is keyed. `speed`: the unit's MaxSpeed, su/s."""
    sk.reset()
    pose_arms(sk, hold)
    if attach:
        attach()
    sk.key(1)
    chest_idle = sk.obj['chest'].matrix_world.copy()
    f = speed * CYCLE / REF_D
    for k in range(STRIDE_FRAMES):
        run_legs(sk, k, speed)
        sk.world_rot('chest')                             # brings the chest's world matrix up to date
        swing = 0.4 * FOOT[k][0] * f                      # the right pad forward, the left hand forward
        pose_arms(sk, hold, sk.obj['chest'].matrix_world @ chest_idle.inverted(), swing)
        sk.key(2 + k)


def forearm(sk):
    """The right forearm at the idle: elbow and wrist places (su) and its direction."""
    el, wr = U.base(sk.world('elbow_r')), U.base(sk.world('wrist_r'))
    return el, wr, (wr - el).normalized()


def hide_right_hand(sk):
    """The weapon sleeves enclose the right hand and the forearm strut's end: hide what would poke through."""
    for name in ('hand_r',):
        o = sk.obj['wrist_r'].children
        for c in o:
            if c.name == name:
                c.hide_render = True


# -- the units ------------------------------------------------------------------------------------------------------

def base(k, big_pack=False, with_harness=True, blue_low=31.3):
    asset = geo.empty('Asset')
    body = geo.empty('body', parent=asset)
    M = materials()
    sk = skeleton(body, k)
    legs(sk, M, k)
    trunk(sk, M, k, blue_low)
    arms(sk, M, k)
    head(sk, M, k)
    if with_harness:
        harness(sk, M, k)
    pack = power_pack(sk, M, k, big=big_pack)
    return asset, M, sk, pack


# The Guard ---------------------------------------------------------------------------------------------------------

GUARD_K, GUARD_SPEED = 1.05, 144          # guard.md: MaxSpeed 144 su/s
GUARD_HOLD = {'r': ((5.5, -3.29, 29.3), (-5.5, -7.5, 27.0))}


def chest_plate(sk, M, k):
    """The Guard's chest armour plate, over the chest and the belly, the player-colour collar showing above it; the
    straps that hold it over the shoulders."""
    sk.attach(geo.rbox('plate', p(0.45, 0, 31.2), (s_(4.7 * k), s_(6.9 * k), s_(5.6)), M['steel'], bevel=s_(0.45),
                       taper=(0.96, 1.02), segs=2), 'chest')
    sk.attach(geo.rbox('plate_lower', p(0.5, 0, 28.0), (s_(4.3 * k), s_(6.0 * k), s_(1.8)), M['steel'],
                       bevel=s_(0.35), taper=(1.06, 1.1), segs=2), 'spine')
    sk.attach(geo.rbox('plate_ridge', p(0.45 + 2.36 * k, 0, 30.9), (s_(0.15), s_(5.6 * k), s_(0.25)), M['edge'],
                       bevel=s_(0.05)), 'chest')
    for side, s in SIDES:
        pts = [(-2.8, s * 2.1, 33.8), (-1.4, s * 2.35, 36.3), (0.9, s * 2.35, 36.2), (2.45 * k, s * 2.25, 33.9)]
        sk.attach(band(f'plate_strap_{side}', pts, 1.05, 0.35, M['web'], up=(0, 1, 0)), 'chest')


def laser(sk, M):
    """The laser, the forearm in its rear housing (the hand inside): amber capacitor cells on top, a finned body,
    the red tube along its lower outer side, a squared front and a ringed barrel, the muzzle glowing red (S5-N-GU2's
    look: "a little larger/more complex"); the cable from the pack. Built on the idle pose, hung on the right wrist.
    Local frame: x along the forearm from the wrist, y to the figure's left, z up."""
    el, wr, d = forearm(sk)
    L = Local(wr, d)
    objs = [
        L.box('laser_housing', (-1.4, 0, -0.3), (6.4, 3.1, 3.3), M['steel'], bevel=0.45),
        L.box('laser_housing_top', (-1.9, 0, 1.45), (4.2, 2.1, 0.45), M['frame'], bevel=0.12),
        L.box('laser_core', (4.3, 0, -0.45), (5.0, 2.3, 2.3), M['steel'], bevel=0.25),
        L.box('laser_front', (7.6, 0, -0.45), (1.6, 2.6, 2.7), M['steel'], bevel=0.3),
        L.rod('laser_barrel', (8.4, 0, -0.45), (11.0, 0, -0.45), 0.85, M['frame'], segs=14),
    ]
    for i, x in enumerate((-3.0, -2.1)):                 # the capacitor cells, amber, in a steel cradle
        objs.append(L.box(f'laser_cell{i}', (x, 0, 1.85), (0.55, 1.0, 0.5), M['amber'], bevel=0.08))
    for i in range(5):                                    # the fins
        objs.append(L.box(f'laser_fin{i}', (2.4 + i * 1.0, 0, -0.3), (0.55, 3.1, 3.0), M['frame'], bevel=0.1))
    for i, x in enumerate((9.0, 9.75, 10.5)):             # the barrel's rings
        objs.append(L.rod(f'laser_ring{i}', (x - 0.16, 0, -0.45), (x + 0.16, 0, -0.45), 1.05, M['edge'], segs=14))
    objs.append(L.rod('laser_tube', (1.4, -1.15, -1.95), (7.2, -1.15, -1.95), 0.25, M['laser'], segs=10))
    for x in (1.4, 7.2):
        objs.append(L.box(f'laser_tube_clip{x:.0f}', (x, -0.95, -1.85), (0.45, 0.9, 0.8), M['frame'], bevel=0.08))
    objs.append(L.rod('laser_muzzle', (11.0, 0, -0.45), (11.15, 0, -0.45), 0.55, M['laser'], segs=14))
    for o in objs:
        sk.attach_posed(o, 'wrist_r')
    muzzle = geo.empty('muzzle', p(L(11.2, 0, -0.45)))
    sk.attach_posed(muzzle, 'wrist_r')
    # the cable from the pack's lower right corner, looping by the hip, up into the housing's rear
    c0 = Vector((-3.4, -2.75, 27.2))
    c3 = L(-4.6, -0.8, -1.3)
    pts = [c0, Vector((-2.2, -4.6, 25.2)), Vector((-0.4, -5.7, 25.5)), c3 + Vector((-0.6, -0.5, -1.4)), c3]
    sk.attach_posed(geo.tube('laser_cable', [p(q) for q in pts], s_(0.45), s_(0.45), M['rubber'], segs=8), 'chest')


def guard():
    """The Guard (ObjectKind Guard): the laser on the right forearm, aimed forward; the chest plate; the big pack."""
    asset, M, sk, pack = base(GUARD_K, big_pack=True, with_harness=False)
    chest_plate(sk, M, GUARD_K)
    hide_right_hand(sk)

    def attach():
        laser(sk, M)

    animate(sk, GUARD_HOLD, GUARD_SPEED, attach=attach)
    return asset


# -- the Agent ----------------------------------------------------------------------------------------------------

AGENT_K, AGENT_SPEED = 0.95, 192          # agent.md: MaxSpeed 192 su/s
# S6-C-AG32: the right fist in front of the right chest holds the pick's handle, the pick resting on the right
# shoulder; the elbow down at the side.
AGENT_HOLD = {'r': ((3.9, -1.8, 34.0), (-3.0, -9.5, 24.0))}
# Where the pistol's shot starts: the pistol rides holstered in the idle and the run, so this is where its muzzle
# would be clipped onto the right forearm and aimed forward (as the Guard's laser), until the client draws a fire.
AGENT_MUZZLE = (8.8, -2.0, 29.6)


def holster(sk, M, k):
    """The pistol in the holster built into the right thigh frame (style guide; S6-C-AG32): a bracket on the thigh
    strut, the holster along the thigh's outside, muzzle down, the grip rising out of it, back."""
    hip_a = Vector((PELVIS[0], -3.95, PELVIS[2]))
    knee_a = Vector((KNEE[0], -4.1, KNEE[2]))
    d = (knee_a - hip_a).normalized()                     # down the thigh
    L = Local(hip_a + d * 3.6 + Vector((0.0, -0.85, 0.0)), d, up=(-1.0, 0.0, 0.0))   # x down the thigh, z back
    objs = [
        L.box('holster', (0.0, 0, 0.0), (4.0, 1.0, 1.9), M['web'], bevel=0.3),
        L.box('holster_bracket', (-0.6, 0.55, 0.0), (2.4, 0.3, 1.0), M['frame'], bevel=0.08),
        L.box('pistol_slide', (-2.45, 0, -0.35), (1.0, 0.75, 1.2), M['steel'], bevel=0.15),
        L.box('pistol_grip', (-3.0, 0, 0.55), (2.0, 0.7, 0.85), M['rubber'], bevel=0.2,
              turn=Matrix.Rotation(math.radians(-25), 3, 'Y')),
    ]
    for o in objs:
        sk.attach(o, 'hip_r')


def pick(sk, M):
    """The miner's pick, at a miner's size (S6-C-AG32): a dark steel handle resting on top of the right shoulder,
    across the chest through the fist (in front of the upper chest, right of the middle), its butt below and ahead;
    the head behind the shoulder's edge and out past it, square to the handle: two long points bending toward the
    grip, the upper rising beside the hood, the lower hanging behind the shoulder; an amber-lit hub where they meet
    (the tool's motor), seen past the hood from the concepts' facing. Built on the idle pose, hung on the right
    wrist."""
    el, wr, d = forearm(sk)
    hand = wr + d * 0.85
    c = Vector((-0.4, -4.6, 37.6))                        # the handle on top of the right shoulder, toward its edge
    u = (hand - c).normalized()                           # down the handle, toward the butt
    top, butt = c - u * 2.7, hand + u * 2.4
    up = Vector((0.0, 0.0, 1.0))
    h = (up - u * up.dot(u)).normalized()                 # square to the handle, as upright as it goes
    turn = math.radians(-25.0)                            # turned a little in: the upper point rises beside the hood
    h = (h * math.cos(turn) + u.cross(h) * math.sin(turn)).normalized()
    side = h.cross(u).normalized()
    rot = Matrix((h, side, -u)).transposed()
    objs = [rod('pick_handle', top - u * 0.5, butt, 0.45, M['frame'], segs=10),
            rod('pick_grip_end', butt - u * 0.6, butt + u * 0.25, 0.58, M['rubber'], segs=10)]
    hub = top
    g = 1.2                                               # the hub and its lights a fifth up, to read
    objs.append(geo.rbox('pick_hub', p(hub), (s_(2.0 * g), s_(1.6 * g), s_(2.0 * g)), M['frame'], bevel=s_(0.3),
                         rot=rot))
    for sgn in (1, -1):                                   # the motor's amber cells, one on each side of the hub
        objs.append(geo.rbox(f'pick_light{sgn:+d}', p(hub + side * sgn * 0.82 * g),
                             (s_(1.4 * g), s_(0.12), s_(1.5 * g)), M['amber'], bevel=s_(0.05), rot=rot))
    # the head: two long points, a crescent bending toward the grip (C-AG32's double-ended pick), the upper one
    # rising beside the hood, the lower one hanging behind the shoulder
    for name, sgn, length in (('pick_point_up', 1.0, 4.5), ('pick_point_down', -1.0, 4.0)):
        pts = [hub + h * (sgn * s) + u * (0.9 * (s / length) ** 2) for s in (0.7, length * 0.45, length * 0.8, length)]
        objs.append(geo.tube(name, [p(q) for q in pts], s_(0.8), s_(0.1), M['edge'], segs=8, flat=0.7,
                             up=tuple(side), steps=4))
    for o in objs:
        sk.attach_posed(o, 'wrist_r')


def agent():
    """The Agent (ObjectKind Agent): at work, the pick on its right shoulder, the pistol in its thigh holster, the
    harness and the compact pack; the left arm hangs free."""
    asset, M, sk, pack = base(AGENT_K, big_pack=False, with_harness=True)
    holster(sk, M, AGENT_K)

    def attach():
        pick(sk, M)
        sk.attach_posed(geo.empty('muzzle', p(AGENT_MUZZLE)), 'chest')

    animate(sk, AGENT_HOLD, AGENT_SPEED, attach=attach)
    return asset


# -- the Grenadier ------------------------------------------------------------------------------------------------

GREN_K, GREN_SPEED = 0.92, 192            # grenadier.md: MaxSpeed 192 su/s
# The right forearm level in the sleeve, pointing where the unit faces and a little inward (the block-out's 12°)
GREN_HOLD = {'r': ((5.69, -4.0, 29.5), (-5.5, -7.0, 27.5))}
GREN_TILT = 20.0                          # the barrel's tilt at rest, degrees (S6-C-GR159, the insights: 20 to 25)


def prism(name, a, b, r0, r1, mat, sides=8, up=(0.0, 0.0, 1.0)):
    """A faceted bar from a to b (su), one flat face toward `up`, tapering from r0 to r1, its edges bevelled."""
    import bmesh
    a, b = Vector(a), Vector(b)
    d = (b - a).normalized()
    ref = Vector(up) - Vector(up).dot(d) * d
    ref.normalize()
    side = d.cross(ref)
    bm = bmesh.new()
    rings = []
    for c, r in ((a, r0), (b, r1)):
        rings.append([bm.verts.new(p(c + (math.cos(t) * ref + math.sin(t) * side) * r))
                      for t in (2 * math.pi * (i + 0.5) / sides for i in range(sides))])
    for i in range(sides):
        j = (i + 1) % sides
        bm.faces.new((rings[0][i], rings[0][j], rings[1][j], rings[1][i]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[1])
    bm.normal_update()
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=s_(0.07), offset_type='OFFSET', segments=1, profile=0.5,
                    affect='EDGES', clamp_overlap=True)
    return geo._object(name, bm, mat, smooth=False)


def launcher(sk, M):
    """The grenade launcher on its mount (insights, "The Grenadier's launcher": S6-C-GR159 from the side, S6-C-GR187
    at the concepts' facing, its size): the forearm and the hand in a level, faceted sleeve, closed at the front, a
    cuff at the elbow, a spine on top; under the sleeve's rear, on a short vertical strut, a squared receiver with one
    small amber ready light on its outer side; from it a squared, wide-bored tube rising 20° through a collar under the
    sleeve's front, its round muzzle ring well past the sleeve; a ladder sight on top of the sleeve, a graduated arc
    on its outer side. Nothing long or round at its back. Local frame: x along the forearm from the wrist, y to the
    figure's left, z up."""
    el, wr, d = forearm(sk)
    L = Local(wr, d)
    t = math.radians(GREN_TILT)
    u = (math.cos(t), 0.0, math.sin(t))                   # along the tube, in the local frame
    n = (-math.sin(t), 0.0, math.cos(t))                  # square to it, up
    tilt = Matrix.Rotation(-t, 3, 'Y')                    # turns a local box to the tube's slope

    def along(o, s, k=0.0):                               # a place on the tube's axis
        return tuple(o[i] + u[i] * s + n[i] * k for i in range(3))

    objs = []
    G, up = M['gun'], L.dir((0, 0, 1))
    # the sleeve: two faceted segments with a rubber joint, a cuff at the elbow, the closed front, a spine
    objs.append(prism('sleeve_rear', L(-4.9, 0, 0.05), L(-1.65, 0, 0.05), 1.7, 1.65, G, up=up))
    objs.append(prism('sleeve_joint', L(-1.75, 0, 0.05), L(-1.35, 0, 0.05), 1.5, 1.5, M['rubber'], up=up))
    objs.append(prism('sleeve_front', L(-1.45, 0, 0.05), L(1.75, 0, 0.05), 1.65, 1.52, G, up=up))
    objs.append(prism('sleeve_nose', L(1.75, 0, 0.05), L(2.2, 0, 0.05), 1.52, 1.15, M['frame'], up=up))
    objs.append(prism('sleeve_cuff', L(-5.4, 0, 0.05), L(-4.75, 0, 0.05), 1.87, 1.87, M['frame'], up=up))
    objs.append(L.box('sleeve_spine', (-1.6, 0, 1.68), (6.4, 0.6, 0.32), M['frame'], bevel=0.08))
    for x in (-3.4, 0.2):                                 # the latches on the outer side
        objs.append(L.box(f'sleeve_latch{x:+.0f}', (x, -1.58, -0.35), (0.6, 0.3, 0.4), M['edge'], bevel=0.06))
    # the ladder sight, folded up on top of the sleeve's front, and the quadrant on its outer side
    objs.append(L.box('sight_leaf', (0.9, 0, 2.2), (0.18, 0.8, 1.05), M['frame'], bevel=0.04,
                      turn=Matrix.Rotation(math.radians(15), 3, 'Y')))
    objs.append(L.box('sight_base', (0.9, 0, 1.8), (0.7, 0.85, 0.25), M['frame'], bevel=0.05))
    q = L(0.2, -1.6, -0.25)
    objs.append(disc('quadrant', q, L.dir((0, 1, 0)), 0.8, 0.1, M['edge'], segs=16))
    objs.append(bar('quadrant_pointer', q - L.dir((0, 0.08, 0)), q + L.dir((0.5, -0.08, 0.55)), 0.13, 0.08,
                    M['rubber']))
    # the receiver: squared, on the tube's slope, hung under the sleeve's rear half; the strut, vertical, between
    r0 = (-3.03, -0.1, -4.52)                             # its centre (the tube clears the sleeve's front)
    objs.append(L.rod('strut', (-3.4, 0, -1.4), (-3.4, 0, -3.4), 0.45, M['frame'], segs=10))
    objs.append(L.box('receiver', r0, (4.2, 2.6, 2.75), G, bevel=0.25, turn=tilt))
    objs.append(L.box('receiver_rail', along(r0, 0.0, 1.42), (3.6, 1.1, 0.2), M['edge'], bevel=0.06, turn=tilt))
    lx, ly, lz = along(r0, -0.6, 0.4)
    objs.append(L.box('ready_light', (lx, ly - 1.32, lz), (1.4, 0.1, 0.34), M['amber'], bevel=0.04, turn=tilt))
    objs.append(L.box('receiver_latch', along(r0, 1.45, -0.75), (0.6, 2.7, 0.42), M['edge'], bevel=0.06, turn=tilt))
    # the tube: squared, wide-bored, from the receiver's front up through the collar to the muzzle ring
    b0 = along(r0, 1.7, 0.15)
    tube_len = 8.0
    mid = along(b0, tube_len / 2)
    objs.append(L.box('tube', mid, (tube_len, 2.3, 2.3), G, bevel=0.24, turn=tilt))
    for s in (1.5, 3.9):                                  # bands round the housing
        objs.append(L.box(f'tube_band{s:.0f}', along(b0, s), (0.38, 2.5, 2.5), M['frame'], bevel=0.08, turn=tilt))
    mz = along(b0, tube_len)
    objs.append(L.rod('muzzle_ring', along(mz, -0.55), along(mz, 0.3), 1.22, M['edge'], segs=16))
    objs.append(L.rod('muzzle_bore', along(mz, 0.2), along(mz, 0.33), 0.82, M['rubber'], segs=14))
    # the collar round the tube, hung under the sleeve's front
    col = along(b0, 2.85)
    objs.append(L.box('collar', col, (0.85, 2.95, 2.95), M['frame'], bevel=0.12, turn=tilt))
    for o in objs:
        sk.attach_posed(o, 'wrist_r')
    muzzle = geo.empty('muzzle', p(L(*along(mz, 0.35))))
    sk.attach_posed(muzzle, 'wrist_r')
    # the trigger line, from the sleeve's underside down to the receiver
    pts = [L(-2.3, -1.0, -1.3), L(-2.6, -1.45, -2.4), L(-2.5, -1.35, -3.3)]
    sk.attach_posed(geo.tube('trigger_line', [p(v) for v in pts], s_(0.22), s_(0.22), M['rubber'], segs=6),
                    'wrist_r')


def bandolier(sk, M, k):
    """A strap of grenades from the left shoulder across the chest to the right hip (S6-C-GR187): five dark steel
    grenades down the left chest, each with an amber-lit cap."""
    pts = [(-1.6, 2.9, 35.4), (0.4, 3.0, 36.2), (2.2 * k + 0.25, 2.5, 34.0), (2.4 * k + 0.25, 0.9, 30.8),
           (2.3 * k + 0.2, -1.4, 27.6), (1.9 * k, -3.0, 26.0)]
    sk.attach(band('bandolier', pts, 1.1, 0.35, M['web'], up=(0.0, 0.0, 1.0)), 'chest')
    for i, (y, z) in enumerate(((2.45, 33.7), (2.05, 32.5), (1.6, 31.3), (1.1, 30.1), (0.55, 28.95))):
        c = Vector((2.4 * k + 0.85, y, z))
        sk.attach(ball(f'grenade{i}', c, (0.68, 0.68, 0.62), M['steel']), 'chest')
        sk.attach(disc(f'grenade_cap{i}', c + Vector((0.45, 0.0, 0.32)), (0.8, 0.0, 0.6), 0.32, 0.2, M['amber'],
                       segs=10), 'chest')


def grenadier():
    """The Grenadier (ObjectKind Grenadier): the launcher on its mount on the right forearm, aimed forward and up;
    the bandolier, the harness and the compact pack; the left arm hangs free."""
    asset, M, sk, pack = base(GREN_K, big_pack=False, with_harness=True, blue_low=29.8)
    bandolier(sk, M, GREN_K)
    hide_right_hand(sk)

    def attach():
        launcher(sk, M)

    animate(sk, GREN_HOLD, GREN_SPEED, attach=attach)
    return asset
