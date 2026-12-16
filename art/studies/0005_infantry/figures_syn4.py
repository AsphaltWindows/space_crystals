"""Study 0005, Syndicate round 4: round 3's look with an upper-body exoskeleton and forearm-clamped weapons.

The user on round 3 (2026-12-16): "much closer to what I'm looking for but not quite there. The standalone image of
the agent [Pro's third try at the jointed-leg Agent] is quite good. Also for their weapons I'm thinking of something
that straps on to the arm automatically and then can be unclipped into a holster-type thing that's part of their exo
skeleton. Also some exo skeleton for the upper body would be good too to help with the physical strength/spine
integrity."

So, on round 3's figures (black jumpsuit, dark steel leg frames on the leaf-spring stilts, amber power pack): a frame
band round the hips, a segmented spine column from the hips to the base of the skull, a collar, a shoulder yoke with
shoulder actuators, struts and actuators along both arms. Weapons clamp onto the right forearm, the barrel past the
fist; unclipped, they ride in a holster built into the leg frame on the right thigh (the Agent's pistol while it
mines, and the Guard in a second, holstered pose). Player colour: the shoulder panels and the upper sleeves.
The liked image is the paintings' look reference (prompts_syn4/, run.sh REF).

Built in a 'Body' empty raised by the leg extension E, as rounds 2-3. Front = +X, left = +Y, space units.
"""
import math

from figures import P, S, seg, chain
from figures_r2 import HIPS, KNEES, SHOULDER_Y, SU, arm, human
from figures_syn2 import goggles, leg_frame, respirator
from figures_syn3 import belt, mats, power_pack, shoulder_panels
from stage import mat, tbox, box, cyl, ball, empty


def add(a, b):
    return tuple(x + y for x, y in zip(a, b))


def sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def mul(a, s):
    return tuple(x * s for x in a)


def length(a):
    return math.sqrt(sum(x * x for x in a))


def unit(a):
    return mul(a, 1 / (length(a) or 1))


def perp(d, want):
    """The part of `want` square to direction d, as a unit vector: 'outward' or 'below' a limb."""
    d = unit(d)
    return unit(sub(want, mul(d, sum(x * y for x, y in zip(want, d)))))


def laser_mats():
    return (mat('laser', '#ff3b30', rough=0.3, emit='#ff2a1f', emit_strength=6),
            mat('laser_tube', '#ff6a5a', rough=0.2, emit='#ff3b30', emit_strength=2))


def upper_exo(body, M, k):
    """A frame band round the hips carrying the leg frames, a segmented spine column from the hips to the base of
    the skull (it keeps the spine straight under load), a collar, a shoulder yoke and actuators at the shoulders."""
    box('waist_frame', S(4.3, 6.7, 0.8), P(0.1, 0, 16.6), M['frame'], body, bevel=0.15 * SU)
    for i in range(15):
        z = 15.8 + i * 1.0
        x = -2.15 if z < 26.5 else -2.15 + (z - 26.5) / 4.0 * 0.9
        box(f'vertebra{i}', S(1.0, 1.45 if i % 2 else 1.1, 0.55), P(x, 0, z), M['frame'], body, bevel=0.1 * SU)
    cyl('collar', 1.45 * SU, 0.5 * SU, P(0.15, 0, 29.55), M['brass'], body, verts=16)
    seg('yoke', (-2.4, -3.9 * k, 29.0), (-2.4, 3.9 * k, 29.0), 0.7, 0.7, M['frame'], body)
    for s in (1, -1):
        y = s * (SHOULDER_Y * k + 1.35)
        cyl(f'shoulder_act{s}', 0.85 * SU, 0.6 * SU, P(0.1, y, 27.9), M['brass'], body, axis='Y', verts=14)
        seg(f'yoke_arm{s}', (-2.4, s * 3.9 * k, 29.0), (0.0, y, 28.4), 0.55, 0.55, M['frame'], body)


def exo_arm(body, M, side, k, elbow, hand, m_fore=None):
    """The arm (player-colour upper sleeve) with its frame: struts down the outside of the upper arm and forearm,
    an actuator at the elbow, a cuff at the wrist."""
    s = 1 if side == 'l' else -1
    arm(body, side, k, elbow, hand, M['tc'], M['rubber'], m_fore=m_fore or M['cloth'])
    sh = (0.1, s * (SHOULDER_Y * k + 1.2), 27.6)
    el = add(elbow, mul(perp(sub(elbow, sh), (0, s, 0)), 1.0))
    seg(f'uarm_strut_{side}', sh, el, 0.5, 0.5, M['frame'], body)
    cyl(f'elbow_act_{side}', 0.7 * SU, 0.5 * SU, P(*el), M['brass'], body, axis='Y', verts=12)
    d = sub(hand, elbow)
    wr = add(sub(hand, mul(unit(d), 1.0)), mul(perp(d, (0, s, 0)), 0.8))
    seg(f'farm_strut_{side}', el, wr, 0.45, 0.45, M['frame'], body)
    ball(f'wrist_cuff_{side}', S(0.75, 0.75, 0.75), P(*wr), M['brass'], body, segs=10, rings=6)


def forearm_weapon(body, M, elbow, hand, kind):
    """A weapon clamped under the right forearm, its barrel reaching past the fist: 'launcher' or 'laser'."""
    d = unit(sub(hand, elbow))
    below = perp(d, (0, 0, -1))
    out = perp(d, (0, -1, 0))
    n = length(sub(hand, elbow))
    for t in (0.45, 0.85):
        ball(f'clamp{t}', S(1.05, 1.05, 1.05), P(*add(elbow, mul(d, n * t))), M['brass'], body, segs=12, rings=6)
    start = add(add(elbow, mul(d, n * 0.3)), mul(below, 1.1))
    if kind == 'launcher':
        end = add(add(hand, mul(d, 4.5)), mul(below, 1.2))
        seg('launcher', start, end, 1.9, 1.9, M['steel'], body)
        seg('muzzle', end, add(end, mul(d, 0.8)), 2.3, 2.3, M['worn'], body)
        seg('bore', add(end, mul(d, 0.7)), add(end, mul(d, 0.85)), 1.4, 1.4, M['rubber'], body)
        ball('drum', S(1.35, 1.35, 1.35), P(*add(sub(hand, mul(d, 1.2)), mul(below, 2.5))), M['worn'], body,
             segs=14, rings=7)
        return
    laser, tube = laser_mats()
    end = add(add(hand, mul(d, 6.0)), mul(below, 1.0))
    seg('laser_body', start, end, 1.2, 1.5, M['steel'], body)
    seg('laser_tube', add(start, add(mul(d, 1.5), mul(out, 0.9))), add(end, add(mul(d, -1.0), mul(out, 0.9))),
        0.5, 0.5, tube, body)
    for i in range(3):
        p = add(hand, add(mul(d, 1.8 + i * 1.1), mul(below, 1.0)))
        seg(f'fin{i}', p, add(p, mul(d, 0.25)), 2.1, 2.3, M['worn'], body)
    seg('emitter', end, add(end, mul(d, 0.6)), 1.0, 1.0, M['steel'], body)
    seg('emitter_glow', add(end, mul(d, 0.6)), add(end, mul(d, 0.75)), 0.8, 0.8, laser, body)
    chain('laser_cable', [start, (-0.6, -4.8, 21.4), (-3.2, -2.4, 21.0)], 0.4, 0.4, M['rubber'], body)


def thigh_holster(body, M, kind):
    """The holster built into the right leg frame: a bracket on the thigh strut, the weapon in it, muzzle down."""
    hx, hy, hz = HIPS['r']
    kx, ky, kz = KNEES['r']
    top, bot = (hx, hy - 2.1, hz), (kx, ky - 1.75, kz)
    d = unit(sub(bot, top))
    out = perp(d, (0, -1, 0))
    seg('holster_bracket', add(add(top, mul(d, 1.2)), mul(out, 0.5)), add(add(top, mul(d, 6.0)), mul(out, 0.5)),
        1.4, 0.5, M['brass'], body)
    a = add(add(top, mul(d, 0.8)), mul(out, 1.3))
    if kind == 'pistol':
        seg('holstered_pistol', a, add(a, mul(d, 3.4)), 1.0, 1.7, M['steel'], body)
        seg('holstered_grip', a, add(a, (1.4, 0, 0.5)), 0.8, 0.9, M['steel'], body)
        return
    laser, tube = laser_mats()
    seg('holstered_laser', add(a, mul(d, -1.0)), add(a, mul(d, 8.5)), 1.3, 1.6, M['steel'], body)
    seg('holstered_tube', add(a, add(mul(d, 0.5), mul(out, 0.9))), add(a, add(mul(d, 6.5), mul(out, 0.9))),
        0.5, 0.5, tube, body)
    for i in range(3):
        p = add(a, mul(d, 4.6 + i * 1.1))
        seg(f'holstered_fin{i}', p, add(p, mul(d, 0.25)), 2.1, 2.3, M['worn'], body)
    seg('holstered_emitter', add(a, mul(d, 8.5)), add(a, mul(d, 9.1)), 1.0, 1.0, M['steel'], body)


def base(root, E, k, heavy=1.0):
    M = mats()
    body = empty('Body', P(0, 0, E), root)
    human(body, k, M['cloth'], M['rubber'], M['cloth'], M['cloth'], M['skin'])
    leg_frame(body, M, E, 'spring', heavy=heavy)
    upper_exo(body, M, k)
    power_pack(body, M)
    shoulder_panels(body, M)
    return M, body


# --------------------------------------------------------------------------------------------- Syndicate: Agent
def agent(root):
    """Mining: the pick in the right hand, the pistol in its thigh holster; a skeletal cybernetic left arm; a hood,
    goggles and a respirator against the dust."""
    k = 0.95
    M, body = base(root, 7.0, k)
    belt(body, M)
    thigh_holster(body, M, 'pistol')
    ball('hood', S(2.25, 1.95, 2.25), P(-0.25, 0, 32.85), M['cloth'], body, segs=14, rings=7)
    goggles(body, M)
    respirator(body, M)
    exo_arm(body, M, 'r', k, (0.9, -5.2, 22.4), (4.4, -3.4, 23.6))
    seg('pick_handle', (3.6, -3.4, 17.0), (5.2, -3.3, 29.0), 0.6, 0.6, M['steel'], body)
    seg('pick_head', (2.4, -3.3, 29.4), (8.2, -3.3, 27.0), 0.9, 1.0, M['frame'], body, taper=0.35)
    box('pick_motor', S(1.4, 1.2, 1.5), P(4.9, -3.3, 26.1), M['brass'], body, bevel=0.15 * SU)
    ball('pick_light', S(0.3, 0.3, 0.3), P(5.65, -3.3, 27.0), M['glow'], body, segs=8, rings=4)
    exo_arm(body, M, 'l', k, (0.6, 4.9, 21.8), (1.8, 4.4, 16.4), m_fore=M['frame'])
    seg('forearm_piston', (0.7, 5.5, 21.0), (1.6, 5.1, 17.6), 0.45, 0.45, M['copper'], body)


# ----------------------------------------------------------------------------------------- Syndicate: Grenadier
def grenadier(root):
    """The launcher clamped to the right forearm, aimed forward; a bandolier of grenades; goggles, a bare face."""
    k = 0.92
    M, body = base(root, 7.0, k)
    belt(body, M)
    chain('bandolier', [(1.7, 3.4, 27.8), (2.4, 0.0, 23.6), (2.0, -3.2, 19.4)], 0.9, 0.5, M['leather'], body)
    for i, (x, y, z) in enumerate([(2.3, 2.3, 26.6), (2.6, 0.9, 24.8), (2.6, -0.6, 22.8), (2.4, -2.0, 21.0)]):
        ball(f'grenade{i}', S(0.75, 0.75, 0.75), P(x + 0.4, y, z), M['steel'], body, segs=10, rings=6)
        ball(f'grenade_light{i}', S(0.25, 0.25, 0.25), P(x + 1.1, y, z + 0.2), M['glow'], body, segs=8, rings=4)
    ball('hair', S(2.2, 1.85, 1.3), P(0.15, 0, 33.6), M['rubber'], body, segs=14, rings=7)
    goggles(body, M)
    elbow, hand = (0.9, -5.0, 22.6), (5.6, -3.4, 23.8)
    exo_arm(body, M, 'r', k, elbow, hand)
    forearm_weapon(body, M, elbow, hand, 'launcher')
    exo_arm(body, M, 'l', k, (0.4, 4.8, 21.8), (2.2, 4.2, 17.2))


# --------------------------------------------------------------------------------------------- Syndicate: Guard
def guard(root, holstered=False):
    """Elite tunnel guard: sturdier legs, a chest plate, a helmet with a cybernetic eye; the laser clamped to the
    right forearm and aimed, or holstered on the right thigh with both arms down."""
    k = 1.05
    M, body = base(root, 4.5, k, heavy=1.3)
    tbox('plate', S(4.8, 7.0, 6.2), P(0.2, 0, 21.8), M['steel'], body, tx=0.98, ty=1.02, bevel=0.3 * SU)
    belt(body, M)
    ball('helmet', S(2.5, 2.15, 2.0), P(0.2, 0, 33.4), M['steel'], body)
    cyl('cyber_eye', 0.55 * SU, 0.8 * SU, P(2.4, -0.75, 32.5), M['brass'], body, axis='X', verts=12)
    cyl('cyber_lens', 0.35 * SU, 0.82 * SU, P(2.45, -0.75, 32.5), M['glow'], body, axis='X', verts=10)
    respirator(body, M)
    exo_arm(body, M, 'l', k, (0.2, 5.4, 21.6), (1.6, 5.0, 16.4))
    if holstered:
        exo_arm(body, M, 'r', k, (0.2, -5.4, 21.6), (1.6, -5.0, 16.4))
        thigh_holster(body, M, 'laser')
    else:
        elbow, hand = (0.8, -5.6, 22.2), (5.4, -3.9, 23.6)
        exo_arm(body, M, 'r', k, elbow, hand)
        forearm_weapon(body, M, elbow, hand, 'laser')


# key, title, faction, build
UNITS = [
    ('agent', 'Agent', 'Syndicate', agent),
    ('grenadier', 'Grenadier', 'Syndicate', grenadier),
    ('guard', 'Guard', 'Syndicate', guard),
    ('guard_holstered', 'Guard, laser holstered', 'Syndicate', lambda r: guard(r, holstered=True)),
]
