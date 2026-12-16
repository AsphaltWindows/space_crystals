"""Study 0005, Syndicate round 3: between round 1's polished dark armour and round 2's hand-built tech, and darker.

The user on round 2 (2026-12-16): "I like the direction of the new syndicate stuff but this looks a little too
primitive. Let's go for something in between and a bit darker. The people themselves can have some sleaker looking
clothing, like some kind of black jumpsuits."

So round 2's figures and leg extensions (figures_syn2: the frame, the stilts, the power pack), re-dressed: fitted
black jumpsuits; frames of machined dark steel, exposed but engineered (no brass, copper, leather or radio valves);
a compact power pack with amber cells showing through slots; player colour as panels across the suit's shoulders
instead of a shawl. Lasers stay red (syndicate/overview.md); the amber lights are the faction's, not the team's.

Built in a 'Body' empty raised by the leg extension E, as round 2. Front = +X, left = +Y, space units.
"""
from figures import P, S, seg, chain
from figures_r2 import SU, arm, human
from figures_syn2 import goggles, leg_frame, respirator
from stage import mat, team_mat, tbox, box, cyl, ball, empty


def mats():
    """Round 2's material roles in the darker palette, under the same keys so its leg frame can be reused."""
    return dict(
        cloth=mat('suit', '#1e1f22', rough=0.55),                     # the black jumpsuit, a slight sheen
        leather=mat('straps', '#2b2c2f', rough=0.6),                  # webbing, harness, belt, frame straps
        steel=mat('steel', '#3b3e43', rough=0.45, metal=0.6),
        worn=mat('worn', '#4c5056', rough=0.4, metal=0.6),
        frame=mat('frame', '#60656b', rough=0.35, metal=0.65),        # machined struts, a step lighter than the suit
        copper=mat('springs', '#53575c', rough=0.4, metal=0.6),       # springs, pistons, fins (round 2's copper)
        brass=mat('actuator', '#2e3135', rough=0.4, metal=0.7),       # actuator housings (round 2's brass)
        rubber=mat('rubber', '#151515', rough=0.9),
        skin=mat('skin', '#b88d70', rough=0.7),
        glass=mat('glass', '#20282c', rough=0.1, metal=0.3),
        glow=mat('glow', '#ffb347', rough=0.3, emit='#ff9a2e', emit_strength=5),
        dial=mat('dial', '#ffb347', rough=0.3, emit='#ff9a2e', emit_strength=2),
        tc=team_mat(rough=0.6),
    )


def power_pack(body, M):
    """A compact dark case on the back, two amber cells glowing through slots, an indicator light, and cable
    bundles to the hip actuators; webbing straps over the shoulders."""
    box('pack', S(2.3, 4.2, 7.0), P(-3.55, 0, 19.4), M['steel'], body, bevel=0.3 * SU)
    for y in (-1.05, 1.05):
        box(f'cell_slot{y}', S(0.3, 0.9, 4.8), P(-4.72, y, 20.6), M['glow'], body)
    ball('indicator', S(0.35, 0.35, 0.35), P(-3.0, 1.5, 26.5), M['dial'], body, segs=8, rings=4)
    for s in (1, -1):
        chain(f'cable{s}', [(-3.0, s * 1.8, 19.8), (-1.6, s * 3.0, 18.6), (0.2, s * 3.9, 18.0)], 0.55, 0.55,
              M['rubber'], body)
        chain(f'strap{s}', [(-2.3, s * 2.2, 27.4), (0.3, s * 2.3, 29.2), (2.1, s * 2.0, 25.0)], 0.9, 0.4,
              M['leather'], body)


def shoulder_panels(body, M):
    """Player colour: panels across the jumpsuit's shoulders and upper back, part of the suit."""
    ball('tc_yoke', S(2.45, 4.65, 0.8), P(0.05, 0, 28.55), M['tc'], body, segs=16, rings=8)


def belt(body, M, holster=False):
    box('belt', S(3.9, 5.8, 0.9), P(0.15, 0, 18.2), M['leather'], body)
    for y in (-1.6, 1.6):
        box(f'pouch{y}', S(0.9, 1.2, 1.4), P(2.1, y, 17.7), M['leather'], body, bevel=0.15 * SU)
    if holster:
        box('holster', S(1.5, 0.9, 3.0), P(0.4, -3.2, 13.4), M['leather'], body)
        box('pistol', S(1.6, 0.6, 1.0), P(0.5, -3.3, 16.2), M['steel'], body)


# --------------------------------------------------------------------------------------------- Syndicate: Agent
def agent(root, legs='spring'):
    """A cyborg, exoskeleton-assisted worker: a hood, goggles and a respirator against the mine dust, a cybernetic
    left forearm, a compact powered mining pick, a holstered pistol. The Grenadier's chassis."""
    E, k = 7.0, 0.95
    M = mats()
    body = empty('Body', P(0, 0, E), root)
    human(body, k, M['cloth'], M['rubber'], M['cloth'], M['cloth'], M['skin'])
    leg_frame(body, M, E, legs)
    belt(body, M, holster=True)
    power_pack(body, M)
    shoulder_panels(body, M)
    ball('hood', S(2.35, 2.0, 2.3), P(0.0, 0, 32.8), M['cloth'], body, segs=14, rings=7)
    goggles(body, M)
    respirator(body, M)
    arm(body, 'r', k, (0.9, -5.2, 22.4), (4.4, -3.4, 23.6), M['cloth'], M['rubber'])
    seg('pick_handle', (3.6, -3.4, 17.0), (5.2, -3.3, 29.0), 0.6, 0.6, M['steel'], body)
    seg('pick_head', (2.4, -3.3, 29.4), (8.2, -3.3, 27.0), 0.9, 1.0, M['frame'], body, taper=0.35)
    box('pick_motor', S(1.4, 1.2, 1.5), P(4.9, -3.3, 26.1), M['brass'], body, bevel=0.15 * SU)
    ball('pick_light', S(0.3, 0.3, 0.3), P(5.65, -3.3, 27.0), M['glow'], body, segs=8, rings=4)
    arm(body, 'l', k, (0.6, 4.9, 21.8), (1.8, 4.4, 16.4), M['cloth'], M['steel'], m_fore=M['frame'])
    seg('forearm_piston', (0.7, 5.5, 21.0), (1.6, 5.1, 17.6), 0.45, 0.45, M['copper'], body)


# ----------------------------------------------------------------------------------------- Syndicate: Grenadier
def grenadier(root):
    """The fastest raider: the longer-legged chassis, a bandolier of grenades, a heavy one-handed launcher; the
    face bare but for goggles."""
    E, k = 7.0, 0.92
    M = mats()
    body = empty('Body', P(0, 0, E), root)
    human(body, k, M['cloth'], M['rubber'], M['cloth'], M['cloth'], M['skin'])
    leg_frame(body, M, E, 'spring')
    belt(body, M)
    chain('bandolier', [(1.7, 3.4, 27.8), (2.4, 0.0, 23.6), (2.0, -3.2, 19.4)], 0.9, 0.5, M['leather'], body)
    for i, (x, y, z) in enumerate([(2.3, 2.3, 26.6), (2.6, 0.9, 24.8), (2.6, -0.6, 22.8), (2.4, -2.0, 21.0)]):
        ball(f'grenade{i}', S(0.75, 0.75, 0.75), P(x + 0.4, y, z), M['steel'], body, segs=10, rings=6)
        ball(f'grenade_light{i}', S(0.25, 0.25, 0.25), P(x + 1.1, y, z + 0.2), M['glow'], body, segs=8, rings=4)
    power_pack(body, M)
    shoulder_panels(body, M)
    ball('hair', S(2.2, 1.85, 1.3), P(0.15, 0, 33.6), M['rubber'], body, segs=14, rings=7)
    goggles(body, M)
    arm(body, 'r', k, (0.9, -5.0, 22.6), (5.0, -3.1, 24.6), M['cloth'], M['rubber'])
    seg('launcher', (2.6, -3.1, 25.3), (10.4, -2.9, 25.1), 1.7, 1.9, M['steel'], body)
    cyl('muzzle', 1.15 * SU, 0.8 * SU, P(10.8, -2.9, 25.2), M['worn'], body, axis='X', verts=16)
    cyl('bore', 0.75 * SU, 0.84 * SU, P(10.85, -2.9, 25.2), M['rubber'], body, axis='X', verts=12)
    cyl('drum', 1.4 * SU, 1.3 * SU, P(5.6, -3.1, 23.6), M['worn'], body, axis='Y', verts=16)
    cyl('launcher_band', 1.0 * SU, 0.5 * SU, P(8.4, -2.95, 25.2), M['frame'], body, axis='X', verts=14)
    arm(body, 'l', k, (0.4, 4.8, 21.8), (2.2, 4.2, 17.2), M['cloth'], M['rubber'])
    ball('grenade_in_hand', S(0.8, 0.8, 0.8), P(2.6, 4.2, 16.6), M['steel'], body, segs=10, rings=6)


# --------------------------------------------------------------------------------------------- Syndicate: Guard
def guard(root):
    """Elite tunnel guard, built for defence: shorter, sturdier leg extensions, a fitted chest plate, the upper
    exoskeleton (a spine strut and shoulder yoke), a helmet, a cybernetic eye, and a laser carbine on a cable to the
    power pack, its emitter red."""
    E, k = 4.5, 1.05
    M = mats()
    laser = mat('laser', '#ff3b30', rough=0.3, emit='#ff2a1f', emit_strength=6)
    tube = mat('laser_tube', '#ff6a5a', rough=0.2, emit='#ff3b30', emit_strength=2)
    body = empty('Body', P(0, 0, E), root)
    human(body, k, M['cloth'], M['rubber'], M['cloth'], M['cloth'], M['skin'])
    leg_frame(body, M, E, 'spring', heavy=1.3)
    tbox('plate', S(4.8, 7.0, 6.2), P(0.2, 0, 21.8), M['steel'], body, tx=0.98, ty=1.02, bevel=0.3 * SU)
    belt(body, M)
    seg('spine', (-2.9, 0, 19.0), (-2.7, 0, 30.4), 0.9, 0.9, M['frame'], body)
    seg('yoke', (-2.5, -3.6, 30.0), (-2.5, 3.6, 30.0), 0.8, 0.8, M['frame'], body)
    for s in (1, -1):
        ball(f'yoke_joint{s}', S(0.7, 0.7, 0.7), P(-2.5, s * 3.6, 30.0), M['brass'], body, segs=10, rings=6)
    power_pack(body, M)
    shoulder_panels(body, M)
    ball('helmet', S(2.5, 2.15, 2.0), P(0.2, 0, 33.4), M['steel'], body)
    cyl('cyber_eye', 0.55 * SU, 0.8 * SU, P(2.4, -0.75, 32.5), M['brass'], body, axis='X', verts=12)
    cyl('cyber_lens', 0.35 * SU, 0.82 * SU, P(2.45, -0.75, 32.5), M['glow'], body, axis='X', verts=10)
    respirator(body, M)
    arm(body, 'r', k, (0.6, -5.6, 22.4), (4.0, -3.4, 23.8), M['cloth'], M['rubber'])
    arm(body, 'l', k, (4.4, 2.2, 22.4), (8.0, -2.4, 24.4), M['cloth'], M['rubber'])
    seg('laser_body', (0.6, -3.3, 24.8), (10.6, -2.5, 24.4), 1.3, 1.8, M['steel'], body)
    seg('laser_stock', (-1.0, -3.4, 25.6), (0.8, -3.3, 25.0), 1.0, 1.4, M['worn'], body)
    for i in range(4):
        cyl(f'laser_fin{i}', 0.95 * SU, 0.3 * SU, P(6.6 + i * 0.8, -2.6, 24.5), M['worn'], body, axis='X', verts=14)
    cyl('laser_tube', 0.45 * SU, 4.4 * SU, P(5.8, -2.8, 25.7), tube, body, axis='X', verts=10)
    cyl('emitter', 0.7 * SU, 0.8 * SU, P(11.0, -2.45, 24.45), M['steel'], body, axis='X', verts=12)
    cyl('emitter_glow', 0.5 * SU, 0.3 * SU, P(11.45, -2.45, 24.45), laser, body, axis='X', verts=12)
    chain('laser_cable', [(0.2, -3.4, 24.0), (-1.6, -4.2, 22.0), (-3.4, -2.2, 21.0)], 0.4, 0.4, M['rubber'], body)


# key, title, faction, build
UNITS = [
    ('agent', 'Agent', 'Syndicate', lambda r: agent(r, 'spring')),
    ('grenadier', 'Grenadier', 'Syndicate', grenadier),
    ('guard', 'Guard', 'Syndicate', guard),
    ('agent_legs_strut', 'Agent, strut legs', 'Syndicate', lambda r: agent(r, 'strut')),
    ('agent_legs_hock', 'Agent, jointed legs', 'Syndicate', lambda r: agent(r, 'hock')),
]
