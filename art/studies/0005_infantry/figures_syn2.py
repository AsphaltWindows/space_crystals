"""Study 0005, Syndicate round 2: rugged, bare-bones augmentation instead of round 1's polished dark armour.

The user on round 1's Guard (2026-12-16): "way out of line with what I had in mind. It looks very menacing polished
dark. We're looking for something a little more rugged. Kind of barebones-looking augmentations, economic. The leg
exoskeleton is kind of just a leg extension with a frame and power source to help get around faster ... Still dark
and high tech but more like [an eccentric inventor's] tech, not sleek corporate."

So: a slim human (the GDO's round-2 build, figures_r2.human) lifted onto powered leg extensions. A frame of struts
and brass actuators runs down each leg to a footplate under the boot, which stands on a stilt to a rubber foot. A
power pack on the back (a cell with copper coils, amber-glowing valves, a gauge) feeds the hips by cables. Worn
canvas and leather, scuffed steel, copper and brass, and a player-colour cowl across the shoulders. Syndicate
lasers stay red (syndicate/overview.md).

Units (the docs' themes): the Agent, a cyborg, exoskeleton-assisted worker that mines and smuggles crystals, with a
pistol (agent.md); the Grenadier, the fastest raider, with a one-handed grenade launcher and the longer-legged
chassis the Agent shares (grenadier.md); the Guard, an elite defensive tunnel guard, a little slower, with an
exoskeleton, some cybernetics and a hand laser (guard.md). Three leg mechanisms are tried on the Agent: a curved
leaf spring (the default), a telescopic strut, and a backward-bending joint.

Built in a 'Body' empty raised by the leg extension E, so the human's ground (z = 0) is the boots' soles and the real
ground is at z = -E. Front = +X, left = +Y, space units. Heavy infantry: 41 su across (drawn inside).
"""
from figures import P, S, seg, chain
from figures_r2 import ANKLES, HIPS, KNEES, R, SU, TOE_OUT, arm, human
from stage import mat, team_mat, tbox, box, cyl, ball, empty


def mats():
    return dict(
        cloth=mat('cloth', '#3b3631', rough=0.9),
        leather=mat('leather', '#4a3a2c', rough=0.7),
        steel=mat('steel', '#45484c', rough=0.5, metal=0.6),
        worn=mat('worn', '#62656a', rough=0.45, metal=0.6),
        frame=mat('frame', '#8a8d90', rough=0.4, metal=0.6),
        copper=mat('copper', '#9a5a32', rough=0.35, metal=0.8),
        brass=mat('brass', '#a8874a', rough=0.35, metal=0.8),
        rubber=mat('rubber', '#1c1c1c', rough=0.9),
        skin=mat('skin', '#b88d70', rough=0.7),
        glass=mat('glass', '#2b3a40', rough=0.15, metal=0.3),
        glow=mat('glow', '#ffb347', rough=0.3, emit='#ff9a2e', emit_strength=5),
        dial=mat('dial', '#d8d0b8', rough=0.5),
        tc=team_mat(rough=0.85),
    )


def leg_frame(body, M, E, style='spring', heavy=1.0):
    """The leg extension: actuators, struts and cuffs on each leg, a footplate under the boot, and below it a stilt
    to the ground at z = -E, in one of three styles."""
    # Thin, light struts close along the outside of each leg, held by leather cuffs; the extension below the boot
    # in the same light metal, so the frame reads as an open frame against the dark clothes, not as leg armour.
    g = -E
    F = M['frame']
    for side in 'lr':
        s = 1 if side == 'l' else -1
        hx, hy, hz = HIPS[side]
        kx, ky, kz = KNEES[side]
        ax, ay, az = ANKLES[side]
        w = 0.6 * heavy
        hip = (hx, hy + s * 2.1, hz)
        knee = (kx, ky + s * 1.75, kz)
        cyl(f'hip_act_{side}', 1.0 * heavy * SU, 0.8 * SU, P(*hip), M['brass'], body, axis='Y', verts=14)
        seg(f'thigh_strut_{side}', hip, knee, w, w, F, body)
        cyl(f'knee_act_{side}', 0.9 * heavy * SU, 0.8 * SU, P(*knee), M['brass'], body, axis='Y', verts=14)
        seg(f'shin_strut_{side}', knee, (ax + 0.6, ay + s * 1.45, -0.2), w, w, F, body)
        box(f'thigh_cuff_{side}', S(3.0, 4.4, 0.8), P((hx + kx) / 2, (hy + ky) / 2, (hz + kz) / 2 - 0.4), M['leather'], body)
        box(f'shin_cuff_{side}', S(2.6, 3.8, 0.8), P(kx + (ax - kx) * 0.3, ky + (ay - ky) * 0.3, kz - 2.6), M['leather'], body)
        box(f'footplate_{side}', S(5.2, 2.6, 0.45), P(ax + 1.3, ay, -0.45), F, body, rot=(0, 0, R(TOE_OUT[side])))
        if style == 'spring':
            seg(f'stilt_{side}', (ax + 1.9, ay, -0.45), (ax + 1.5, ay, g + 0.7), 0.65 * heavy, 0.65 * heavy, F, body)
            chain(f'spring_{side}', [(kx - 1.0, ky, kz - 3.0), (ax - 2.0, ay, 1.0), (ax - 2.4, ay, g * 0.5),
                                     (ax + 0.6, ay, g + 0.6)], 1.4 * heavy, 0.6 * heavy, F, body)
            box(f'foot_{side}', S(3.6, 2.2, 0.7), P(ax + 1.0, ay, g), M['rubber'], body, bevel=0.2 * SU)
        elif style == 'strut':
            n = E * 0.55
            cyl(f'sleeve_{side}', 0.8 * SU, n * SU, P(ax + 1.4, ay, -0.45 - n / 2), F, body, verts=12)
            cyl(f'rod_{side}', 0.45 * SU, n * SU, P(ax + 1.4, ay, g + 0.7 + n / 2), M['worn'], body, verts=10)
            for i in range(4):
                cyl(f'coil_{side}{i}', 1.0 * SU, 0.22 * SU, P(ax + 1.4, ay, -1.3 - i * n / 4.5), M['copper'], body, verts=14)
            box(f'foot_{side}', S(3.0, 2.2, 0.7), P(ax + 1.4, ay, g), M['rubber'], body, bevel=0.2 * SU)
        else:  # 'hock': the frame bends backwards below the boot, like an animal's hind leg
            hock = (ax - 3.0, ay, g * 0.45)
            seg(f'heel_strut_{side}', (ax - 0.4, ay, -0.45), hock, 0.8, 0.8, F, body)
            ball(f'hock_{side}', S(0.9, 0.9, 0.9), P(*hock), M['brass'], body, segs=10, rings=6)
            seg(f'cannon_{side}', hock, (ax + 0.8, ay, g + 0.7), 0.7, 0.7, F, body)
            seg(f'piston_{side}', (ax + 1.6, ay, -0.5), (hock[0] + 0.5, ay, hock[2] + 0.6), 0.45, 0.45, M['copper'], body)
            for dy in (-0.8, 0.8):
                seg(f'toe_{side}{dy}', (ax + 0.8, ay, g + 0.5), (ax + 3.4, ay + dy * 1.4, g + 0.3), 0.6, 0.45, F, body)
            seg(f'spur_{side}', (ax + 0.8, ay, g + 0.5), (ax - 1.0, ay, g + 0.3), 0.5, 0.45, F, body)


def power_pack(body, M):
    """The power source on the back: a cell wound with copper, amber-glowing bands and valves, a gauge, cables to
    the hip actuators, a leather harness over the shoulders."""
    box('pack_frame', S(1.0, 4.2, 7.4), P(-2.5, 0, 19.2), M['steel'], body)
    cyl('cell', 1.55 * SU, 6.6 * SU, P(-4.0, 0, 23.0), M['steel'], body, verts=16)
    for z in (20.6, 25.4):
        cyl(f'cell_glow{z}', 1.63 * SU, 0.5 * SU, P(-4.0, 0, z), M['glow'], body, verts=16)
    for i in range(5):
        cyl(f'coil{i}', 1.7 * SU, 0.24 * SU, P(-4.0, 0, 21.8 + i * 0.6), M['copper'], body, verts=16)
    for y in (-1.5, 1.5):
        cyl(f'valve{y}', 0.45 * SU, 1.8 * SU, P(-3.1, y, 27.7), M['glow'], body, verts=10)
        cyl(f'valve_base{y}', 0.6 * SU, 0.5 * SU, P(-3.1, y, 26.6), M['brass'], body, verts=10)
    cyl('gauge', 0.65 * SU, 0.3 * SU, P(-3.6, -1.95, 21.2), M['dial'], body, axis='Y', verts=14)
    for s in (1, -1):
        chain(f'cable{s}', [(-3.2, s * 1.6, 19.6), (-1.8, s * 3.0, 18.4), (0.3, s * 4.05, 18.0)], 0.4, 0.4, M['rubber'], body)
        chain(f'strap{s}', [(-2.0, s * 2.2, 28.0), (0.3, s * 2.3, 29.4), (2.1, s * 2.0, 25.0)], 0.9, 0.4, M['leather'], body)


def cowl(body, M):
    """Player colour: a rough cloth shawl over both shoulders, its hood down at the back of the neck."""
    ball('cowl', S(2.7, 4.75, 1.0), P(0.1, 0, 28.5), M['tc'], body, segs=16, rings=8)
    ball('hood', S(1.6, 2.5, 1.5), P(-1.9, 0, 29.4), M['tc'], body, segs=12, rings=6)


def goggles(body, M, z=32.7):
    for y in (-0.75, 0.75):
        cyl(f'goggle{y}', 0.62 * SU, 0.6 * SU, P(2.25, y, z), M['brass'], body, axis='X', verts=12)
        cyl(f'lens{y}', 0.45 * SU, 0.62 * SU, P(2.3, y, z), M['glass'], body, axis='X', verts=12)


def respirator(body, M):
    ball('mask', S(0.95, 1.05, 0.8), P(2.0, 0, 30.9), M['rubber'], body, segs=12, rings=6)
    for y in (-0.85, 0.85):
        cyl(f'filter{y}', 0.45 * SU, 0.7 * SU, P(2.45, y, 30.6), M['brass'], body, axis='X', verts=10)


# --------------------------------------------------------------------------------------------- Syndicate: Agent
def agent(root, legs='spring'):
    """A cyborg, exoskeleton-assisted worker: mines and smuggles crystals; a pistol. The Grenadier's chassis."""
    E, k = 7.0, 0.95
    M = mats()
    body = empty('Body', P(0, 0, E), root)
    human(body, k, M['cloth'], M['rubber'], M['cloth'], M['skin'], M['skin'])
    leg_frame(body, M, E, legs)
    tbox('jacket', S(4.3, 6.6, 7.2), P(0.15, 0, 18.4), M['cloth'], body, tx=1.0, ty=1.05, bevel=0.3 * SU)
    box('belt', S(4.0, 6.0, 1.0), P(0.15, 0, 18.2), M['leather'], body)
    box('holster', S(1.6, 1.0, 3.2), P(0.4, -3.3, 13.2), M['leather'], body)
    box('pistol', S(1.6, 0.6, 1.0), P(0.5, -3.4, 16.2), M['steel'], body)
    power_pack(body, M)
    cowl(body, M)
    ball('cap', S(2.25, 1.95, 1.4), P(0.3, 0, 33.6), M['leather'], body, segs=14, rings=7)
    goggles(body, M)
    respirator(body, M)
    # Right hand: a powered mining pick, head up. Left: a mechanical forearm with a piston.
    arm(body, 'r', k, (0.9, -5.2, 22.4), (4.4, -3.4, 23.6), M['cloth'], M['leather'])
    seg('pick_handle', (3.6, -3.4, 17.0), (5.2, -3.3, 29.0), 0.6, 0.6, M['leather'], body)
    seg('pick_head', (2.4, -3.3, 29.4), (8.2, -3.3, 27.0), 0.9, 1.0, M['worn'], body, taper=0.35)
    cyl('pick_coil', 0.55 * SU, 1.4 * SU, P(5.0, -3.3, 27.4), M['copper'], body, verts=10)
    arm(body, 'l', k, (0.6, 4.9, 21.8), (1.8, 4.4, 16.4), M['cloth'], M['steel'], m_fore=M['steel'])
    seg('forearm_piston', (0.7, 5.5, 21.0), (1.6, 5.1, 17.6), 0.45, 0.45, M['copper'], body)


# ----------------------------------------------------------------------------------------- Syndicate: Grenadier
def grenadier(root):
    """The fastest raider: the longer-legged chassis, a one-handed grenade launcher, EMP grenades to escape."""
    E, k = 7.0, 0.92
    M = mats()
    body = empty('Body', P(0, 0, E), root)
    human(body, k, M['cloth'], M['rubber'], M['cloth'], M['skin'], M['skin'])
    leg_frame(body, M, E, 'spring')
    tbox('vest', S(4.2, 6.4, 6.6), P(0.15, 0, 21.6), M['leather'], body, tx=0.98, ty=1.02, bevel=0.3 * SU)
    box('belt', S(3.9, 5.8, 1.0), P(0.15, 0, 18.2), M['leather'], body)
    pts = [(1.7, 3.4, 27.8), (2.4, 0.0, 23.6), (2.0, -3.2, 19.4)]
    chain('bandolier', pts, 0.9, 0.5, M['leather'], body)
    for i, (x, y, z) in enumerate([(2.3, 2.3, 26.6), (2.6, 0.9, 24.8), (2.6, -0.6, 22.8), (2.4, -2.0, 21.0)]):
        ball(f'grenade{i}', S(0.75, 0.75, 0.75), P(x + 0.4, y, z), M['steel'], body, segs=10, rings=6)
        ball(f'grenade_light{i}', S(0.25, 0.25, 0.25), P(x + 1.1, y, z + 0.2), M['glow'], body, segs=8, rings=4)
    power_pack(body, M)
    cowl(body, M)
    ball('knit_cap', S(2.2, 1.9, 1.35), P(0.3, 0, 33.8), M['cloth'], body, segs=14, rings=7)
    goggles(body, M)
    ball('bandana', S(1.1, 1.85, 1.0), P(1.2, 0, 30.6), M['cloth'], body, segs=12, rings=6)
    # The launcher forward in the right hand: a wide, short barrel and a drum.
    arm(body, 'r', k, (0.9, -5.0, 22.6), (5.0, -3.1, 24.6), M['cloth'], M['leather'])
    seg('launcher', (2.6, -3.1, 25.3), (10.4, -2.9, 25.1), 1.7, 1.9, M['steel'], body)
    cyl('muzzle', 1.15 * SU, 0.8 * SU, P(10.8, -2.9, 25.2), M['worn'], body, axis='X', verts=16)
    cyl('bore', 0.75 * SU, 0.84 * SU, P(10.85, -2.9, 25.2), M['rubber'], body, axis='X', verts=12)
    cyl('drum', 1.4 * SU, 1.3 * SU, P(5.6, -3.1, 23.6), M['steel'], body, axis='Y', verts=16)
    cyl('launcher_band', 1.0 * SU, 0.5 * SU, P(8.4, -2.95, 25.2), M['copper'], body, axis='X', verts=14)
    arm(body, 'l', k, (0.4, 4.8, 21.8), (2.2, 4.2, 17.2), M['cloth'], M['leather'])
    ball('grenade_in_hand', S(0.8, 0.8, 0.8), P(2.6, 4.2, 16.6), M['steel'], body, segs=10, rings=6)


# --------------------------------------------------------------------------------------------- Syndicate: Guard
def guard(root):
    """Elite tunnel guard, built for defence: shorter, sturdier leg extensions, bolted-on plates, a spine frame,
    a cybernetic eye, a hand laser carbine on a cable to the power pack, its emitter glowing red."""
    E, k = 4.5, 1.05
    M = mats()
    laser = mat('laser', '#ff3b30', rough=0.3, emit='#ff2a1f', emit_strength=6)
    tube = mat('laser_tube', '#ff6a5a', rough=0.2, emit='#ff3b30', emit_strength=2)
    body = empty('Body', P(0, 0, E), root)
    human(body, k, M['cloth'], M['rubber'], M['cloth'], M['skin'], M['skin'])
    leg_frame(body, M, E, 'spring', heavy=1.3)
    tbox('plate', S(5.0, 7.2, 6.4), P(0.2, 0, 21.6), M['worn'], body, tx=0.98, ty=1.02, bevel=0.3 * SU)
    box('belly', S(4.4, 6.2, 2.6), P(0.15, 0, 18.8), M['steel'], body, bevel=0.2 * SU)
    for z in (22.6, 25.4):
        for y in (-2.4, 2.4):
            ball(f'rivet{z}{y}', S(0.35, 0.35, 0.35), P(2.7, y, z), M['brass'], body, segs=8, rings=4)
    seg('spine', (-2.9, 0, 19.0), (-2.7, 0, 30.4), 0.9, 0.9, M['steel'], body)
    seg('yoke', (-2.5, -3.6, 30.0), (-2.5, 3.6, 30.0), 0.8, 0.8, M['steel'], body)
    for s in (1, -1):
        ball(f'yoke_joint{s}', S(0.7, 0.7, 0.7), P(-2.5, s * 3.6, 30.0), M['brass'], body, segs=10, rings=6)
    power_pack(body, M)
    cowl(body, M)
    ball('helmet', S(2.5, 2.15, 2.0), P(0.2, 0, 33.4), M['worn'], body)
    cyl('cyber_eye', 0.55 * SU, 0.8 * SU, P(2.4, -0.75, 32.5), M['brass'], body, axis='X', verts=12)
    cyl('cyber_lens', 0.35 * SU, 0.82 * SU, P(2.45, -0.75, 32.5), M['glow'], body, axis='X', verts=10)
    respirator(body, M)
    # The laser carbine in both hands, a cable to the pack, copper coils, a red-glowing tube and emitter.
    arm(body, 'r', k, (0.6, -5.6, 22.4), (4.0, -3.4, 23.8), M['cloth'], M['leather'])
    arm(body, 'l', k, (4.4, 2.2, 22.4), (8.0, -2.4, 24.4), M['cloth'], M['leather'])
    seg('laser_body', (0.6, -3.3, 24.8), (10.6, -2.5, 24.4), 1.3, 1.8, M['steel'], body)
    seg('laser_stock', (-1.0, -3.4, 25.6), (0.8, -3.3, 25.0), 1.0, 1.4, M['leather'], body)
    for i in range(4):
        cyl(f'laser_coil{i}', 0.95 * SU, 0.3 * SU, P(6.6 + i * 0.8, -2.6, 24.5), M['copper'], body, axis='X', verts=14)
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
