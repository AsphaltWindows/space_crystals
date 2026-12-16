"""Study 0005, Syndicate round 5: one head for all, a rigid hip belt joining the leg frames, the Guard's big battery.

The user on round 4 (2026-12-16): "Let's give them all the same hood as agent but the same facemask as [Nano Banana
2's holstered Guard]. In general that one is best but jumpsuit color more like the agent. The leg exoskeleton looks
best on [Nano Banana 2's Grenadier and Guard]. The laser weapon also lets give the guard a bigger battery pack (for
the laser) and maybe a chest armor plate. The leg exoskeleton should also connect across the hips with some kind of
belt thing."

So, on round 4's figures (figures_syn4): every unit wears the Agent's close-fitting hood with goggles and a rounded
respirator with one front filter (the Guard keeps its amber cybernetic eye); a rigid steel hip belt links the two
leg frames, with side plates up to the hip actuators; the Guard carries a bigger battery pack, rising above its
shoulders, and keeps its chest plate. The suits are black (the paintings: true black like the Agent's, not the
holstered Guard's charcoal). The liked holstered Guard and the liked legs are the paintings' references
(prompts_syn5/, run.sh REF).

Built in a 'Body' empty raised by the leg extension E, as rounds 2-4. Front = +X, left = +Y, space units.
"""
from figures import P, S, seg, chain
from figures_r2 import HIPS, SHOULDER_Y, SU, human
from figures_syn2 import goggles, leg_frame
from figures_syn3 import belt, mats, power_pack, shoulder_panels
from figures_syn4 import exo_arm, forearm_weapon, thigh_holster
from stage import tbox, box, cyl, ball, empty


def hip_belt(body, M):
    """A rigid steel belt round the hips that joins the two leg frames: side plates rise to the hip actuators."""
    box('hip_belt', S(4.5, 7.6, 1.3), P(0.1, 0, 16.0), M['frame'], body, bevel=0.2 * SU)
    for side in 'lr':
        s = 1 if side == 'l' else -1
        hx, hy, hz = HIPS[side]
        box(f'hip_plate_{side}', S(2.4, 0.6, 2.8), P(hx, hy + s * 2.05, 15.8), M['frame'], body, bevel=0.15 * SU)


def upper_exo(body, M, k):
    """As round 4 (spine column, collar, shoulder yoke, shoulder actuators), with the hip belt."""
    hip_belt(body, M)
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


def head(body, M, cyber_eye=False):
    """The Agent's close-fitting hood, goggles, and a rounded respirator with one front filter."""
    ball('hood', S(2.25, 1.95, 2.25), P(-0.25, 0, 32.85), M['cloth'], body, segs=14, rings=7)
    goggles(body, M)
    ball('mask', S(1.1, 1.2, 0.95), P(2.0, 0, 30.9), M['rubber'], body, segs=12, rings=6)
    cyl('filter', 0.6 * SU, 0.5 * SU, P(3.0, 0, 30.55), M['worn'], body, axis='X', verts=14)
    if cyber_eye:
        cyl('cyber_lens', 0.4 * SU, 0.66 * SU, P(2.35, -0.75, 32.7), M['glow'], body, axis='X', verts=10)


def big_pack(body, M):
    """The Guard's battery for the laser: a bigger case rising above the shoulders, four amber cells, heavy cables."""
    box('pack', S(3.2, 5.4, 9.6), P(-4.0, 0, 18.6), M['steel'], body, bevel=0.35 * SU)
    for y in (-1.8, -0.6, 0.6, 1.8):
        box(f'cell_slot{y}', S(0.3, 0.75, 7.0), P(-5.65, y, 19.8), M['glow'], body)
    for y in (-1.6, 1.6):
        box(f'terminal{y}', S(1.2, 1.0, 0.6), P(-4.0, y, 28.2), M['brass'], body, bevel=0.1 * SU)
    ball('indicator', S(0.4, 0.4, 0.4), P(-3.0, 2.0, 27.6), M['dial'], body, segs=8, rings=4)
    for s in (1, -1):
        chain(f'cable{s}', [(-3.0, s * 2.2, 19.4), (-1.6, s * 3.2, 18.2), (0.2, s * 3.9, 17.6)], 0.7, 0.7,
              M['rubber'], body)
        chain(f'strap{s}', [(-2.3, s * 2.2, 27.4), (0.3, s * 2.3, 29.2), (2.1, s * 2.0, 25.0)], 0.9, 0.4,
              M['leather'], body)


def base(root, E, k, heavy=1.0, pack=power_pack):
    M = mats()
    body = empty('Body', P(0, 0, E), root)
    human(body, k, M['cloth'], M['rubber'], M['cloth'], M['cloth'], M['skin'])
    leg_frame(body, M, E, 'spring', heavy=heavy)
    upper_exo(body, M, k)
    pack(body, M)
    shoulder_panels(body, M)
    return M, body


# --------------------------------------------------------------------------------------------- Syndicate: Agent
def agent(root):
    """At work: the pick in the right hand, the pistol in its thigh holster; a skeletal cybernetic left arm."""
    k = 0.95
    M, body = base(root, 7.0, k)
    belt(body, M)
    thigh_holster(body, M, 'pistol')
    head(body, M)
    exo_arm(body, M, 'r', k, (0.9, -5.2, 22.4), (4.4, -3.4, 23.6))
    seg('pick_handle', (3.6, -3.4, 17.0), (5.2, -3.3, 29.0), 0.6, 0.6, M['steel'], body)
    seg('pick_head', (2.4, -3.3, 29.4), (8.2, -3.3, 27.0), 0.9, 1.0, M['frame'], body, taper=0.35)
    box('pick_motor', S(1.4, 1.2, 1.5), P(4.9, -3.3, 26.1), M['brass'], body, bevel=0.15 * SU)
    ball('pick_light', S(0.3, 0.3, 0.3), P(5.65, -3.3, 27.0), M['glow'], body, segs=8, rings=4)
    exo_arm(body, M, 'l', k, (0.6, 4.9, 21.8), (1.8, 4.4, 16.4), m_fore=M['frame'])
    seg('forearm_piston', (0.7, 5.5, 21.0), (1.6, 5.1, 17.6), 0.45, 0.45, M['copper'], body)


# ----------------------------------------------------------------------------------------- Syndicate: Grenadier
def grenadier(root):
    """The launcher clamped to the right forearm, aimed forward; a bandolier of grenades."""
    k = 0.92
    M, body = base(root, 7.0, k)
    belt(body, M)
    chain('bandolier', [(1.7, 3.4, 27.8), (2.4, 0.0, 23.6), (2.0, -3.2, 19.4)], 0.9, 0.5, M['leather'], body)
    for i, (x, y, z) in enumerate([(2.3, 2.3, 26.6), (2.6, 0.9, 24.8), (2.6, -0.6, 22.8), (2.4, -2.0, 21.0)]):
        ball(f'grenade{i}', S(0.75, 0.75, 0.75), P(x + 0.4, y, z), M['steel'], body, segs=10, rings=6)
        ball(f'grenade_light{i}', S(0.25, 0.25, 0.25), P(x + 1.1, y, z + 0.2), M['glow'], body, segs=8, rings=4)
    head(body, M)
    elbow, hand = (0.9, -5.0, 22.6), (5.6, -3.4, 23.8)
    exo_arm(body, M, 'r', k, elbow, hand)
    forearm_weapon(body, M, elbow, hand, 'launcher')
    exo_arm(body, M, 'l', k, (0.4, 4.8, 21.8), (2.2, 4.2, 17.2))


# --------------------------------------------------------------------------------------------- Syndicate: Guard
def guard(root, holstered=False):
    """Elite tunnel guard: sturdier legs, a chest plate, the big battery for its laser, an amber cybernetic eye;
    the laser clamped to the right forearm and aimed, or holstered on the right thigh with both arms down."""
    k = 1.05
    M, body = base(root, 4.5, k, heavy=1.3, pack=big_pack)
    tbox('plate', S(4.8, 7.0, 6.2), P(0.2, 0, 21.8), M['steel'], body, tx=0.98, ty=1.02, bevel=0.3 * SU)
    belt(body, M)
    head(body, M, cyber_eye=True)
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
