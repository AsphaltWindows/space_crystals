"""Study 0005: infantry concept block-outs (round 1): each faction's basic infantry, plus the GDO Rocketman.

Clay figures that anchor the camera, scale, pose and proportions of the concept paint-overs: a painting keeps
its block-out's proportions (insights, 2026-12-15), so the proportions are decided here. Slightly stylized to
read at small sizes: a large head and hands, a sturdy build, an oversized weapon.

Front = +X, left = +Y, 1 Blender unit = 1 grid unit = 64 su; every position below is in space units.
Placeholder sizes (design change 0687: no number is settled yet): light infantry 27 su across, heavy 41 su
(systems/units.md > Infantry by faction), drawn inside the Silhouette, thin parts overhanging by up to 8 su
(core/art_direction.md > Drawn Size). Heights are the art's: GDO and Cults are ordinary humans (about 28 su),
the Syndicate Guard taller through its exoskeleton, the Colonists a little taller by nature.

Looks: the unit docs' Theme and Look notes (design changes 0691, 0702, 0703, 0713, 0718, 0719, 0724).
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '0001_faction_identity'))
from mathutils import Matrix, Vector  # noqa: E402
from stage import mat, team_mat, tbox, box, cyl, ball, _mesh_obj, _finish  # noqa: E402

SU = 1 / 64
R = math.radians
BLUE = '#2f6fe0'


def P(x, y, z):
    """A point in space units, as Blender units."""
    return Vector((x * SU, y * SU, z * SU))


def S(*v):
    """Sizes or radii in space units, as Blender units."""
    return tuple(a * SU for a in v)


def lerp(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def seg(name, p0, p1, w, d, m, parent, taper=1.0):
    """A box from p0 to p1, w across and d deep, its far end scaled by taper: limbs, struts, guns."""
    a, b = P(*p0), P(*p1)
    ax = b - a
    hw, hd = w * SU / 2, d * SU / 2
    tw, td = hw * taper, hd * taper
    n = ax.length
    v = [(-hw, -hd, 0), (hw, -hd, 0), (hw, hd, 0), (-hw, hd, 0),
         (-tw, -td, n), (tw, -td, n), (tw, td, n), (-tw, td, n)]
    f = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    o = _mesh_obj(name, v, f)
    o.matrix_world = Matrix.Translation(a) @ ax.normalized().to_track_quat('Z', 'Y').to_matrix().to_4x4()
    return _finish(o, m, parent, min(w, d) * SU * 0.18)


def chain(name, pts, w, d, m, parent, taper=1.0):
    """Segments through points, tapering to `taper` at the end, with round joints: a tail, a curved blade."""
    n = len(pts) - 1
    for i in range(n):
        k0 = 1 - (1 - taper) * i / n
        k1 = 1 - (1 - taper) * (i + 1) / n
        seg(f'{name}{i}', pts[i], pts[i + 1], w * k0, d * k0, m, parent, taper=k1 / k0)
        if i < n - 1:
            ball(f'{name}_j{i}', S(w * k1 / 2, d * k1 / 2, w * k1 / 2), P(*pts[i + 1]), m, parent, segs=8, rings=4)


def leg(root, side, hip, knee, foot, w, m_leg, m_boot, boot_len=None):
    seg(f'thigh_{side}', hip, knee, w * 1.2, w * 1.25, m_leg, root, taper=0.85)
    ankle = (foot[0], foot[1], foot[2] + w * 0.9)
    seg(f'shin_{side}', knee, ankle, w * 1.02, w * 1.08, m_leg, root, taper=0.9)
    bl = boot_len or w * 2.1
    box(f'boot_{side}', S(bl, w * 1.25, w), P(foot[0] + bl * 0.22, foot[1], 0), m_boot, root, bevel=w * SU * 0.25)


def arm(root, side, shoulder, elbow, hand, w, m_arm, m_hand, m_fore=None):
    seg(f'upper_{side}', shoulder, elbow, w * 1.1, w * 1.1, m_arm, root, taper=0.9)
    seg(f'fore_{side}', elbow, hand, w, w, m_fore or m_arm, root, taper=0.9)
    ball(f'hand_{side}', S(w * 0.75, w * 0.7, w * 0.75), P(*hand), m_hand, root, segs=10, rings=6)


# --------------------------------------------------------------------------------------------- GDO: Peacekeeper
def peacekeeper(root):
    """Hired operator, corporate private security: polished armour, helmet, ergonomic weapon, riot shield."""
    armor = mat('armor', '#5d6266', rough=0.4, metal=0.25)
    dark = mat('dark', '#2a2d31', rough=0.6)
    suit = mat('suit', '#3b4045', rough=0.8)
    glass = mat('visor', '#16202a', rough=0.12, metal=0.3)
    tc = team_mat(rough=0.4)
    leg(root, 'l', (0.3, 2.3, 13.2), (2.6, 3.0, 7.0), (2.6, 3.4, 0), 3.1, suit, dark)
    leg(root, 'r', (0.0, -2.3, 13.2), (-0.3, -3.2, 7.0), (-1.6, -3.6, 0), 3.1, suit, dark)
    for side, k in (('l', (3.6, 3.0, 7.4)), ('r', (0.7, -3.2, 7.4))):
        ball(f'kneepad_{side}', S(1.6, 1.8, 1.8), P(*k), armor, root, segs=10, rings=6)
    tbox('torso', S(5.2, 7.4, 9.6), P(0, 0, 13.0), suit, root, tx=1.15, ty=1.38)
    tbox('plate', S(6.4, 8.6, 6.4), P(0.2, 0, 16.2), armor, root, tx=1.04, ty=1.2, bevel=0.6 * SU)
    box('belt', S(5.8, 8.0, 1.4), P(0, 0, 12.6), dark, root, bevel=0.3 * SU)
    box('pack', S(2.4, 5.6, 5.2), P(-3.8, 0, 15.6), dark, root, bevel=0.4 * SU)
    for s in (1, -1):
        ball(f'pad{s}', S(2.9, 2.5, 2.1), P(0.1, s * 6.0, 21.4), tc, root, segs=12, rings=6)
    cyl('neck', 1.4 * SU, 2.0 * SU, P(0.2, 0, 22.8), suit, root, verts=10)
    ball('helmet', S(3.4, 3.1, 3.0), P(0.0, 0, 25.4), armor, root)
    tbox('visor', S(1.4, 5.0, 2.0), P(2.6, 0, 23.9), glass, root, tx=0.6, bevel=0.3 * SU)
    # Shield arm (left) and the riot shield: gunmetal, a player-colour band, a dark viewport.
    arm(root, 'l', (0.4, 5.6, 21.0), (3.2, 7.2, 16.6), (6.6, 5.4, 18.0), 2.7, suit, dark)
    rot = (0, 0, R(15))
    tbox('shield', S(1.2, 10.5, 15.5), P(8.6, 3.4, 7.6), armor, root, bevel=0.4 * SU, rot=rot)
    box('shield_band', S(1.5, 10.8, 1.8), P(8.6, 3.4, 16.4), tc, root, rot=rot)
    box('shield_window', S(1.5, 6.0, 2.4), P(8.6, 3.4, 19.8), glass, root, rot=rot)
    # Weapon arm (right): a compact one-handed weapon beside the shield.
    arm(root, 'r', (0.4, -5.6, 21.0), (1.0, -7.6, 16.4), (7.2, -3.8, 18.2), 2.7, suit, dark)
    seg('gun', (3.8, -3.6, 19.3), (13.0, -3.2, 19.1), 2.6, 2.2, dark, root)
    seg('gun_barrel', (13.0, -3.2, 19.3), (15.6, -3.1, 19.25), 0.9, 0.9, dark, root)
    box('gun_mag', S(1.4, 1.2, 2.2), P(9.4, -3.4, 15.9), dark, root)


# ---------------------------------------------------------------------------------------------- GDO: Rocketman
def rocketman(root):
    """Demolitions specialist (design reading): light protection, a heavy launcher, cumbersome gear."""
    vest = mat('vest', '#5d6266', rough=0.55, metal=0.15)
    cloth = mat('cloth', '#474c51', rough=0.85)
    dark = mat('dark', '#2a2d31', rough=0.6)
    tube = mat('tube', '#3a3f44', rough=0.5, metal=0.3)
    skin = mat('skin', '#c49a7c', rough=0.7)
    glass = mat('goggles', '#2a3a44', rough=0.15, metal=0.3)
    tc = team_mat(rough=0.45)
    leg(root, 'l', (0.4, 2.4, 13.0), (3.0, 3.5, 7.0), (3.4, 4.2, 0), 3.0, cloth, dark)
    leg(root, 'r', (0.0, -2.4, 13.0), (-0.8, -3.6, 6.8), (-2.4, -4.4, 0), 3.0, cloth, dark)
    tbox('torso', S(5.0, 7.2, 9.6), P(0, 0, 12.8), cloth, root, tx=1.1, ty=1.36)
    tbox('vest', S(5.8, 8.0, 6.6), P(0.1, 0, 15.6), vest, root, tx=1.0, ty=1.16, bevel=0.4 * SU)
    for i, y in enumerate((-2.2, 0.0, 2.2)):
        box(f'pouch{i}', S(1.4, 1.9, 2.2), P(3.0, y, 14.0), dark, root, bevel=0.3 * SU)
    box('belt', S(5.6, 7.8, 1.3), P(0, 0, 12.5), dark, root)
    for s in (1, -1):
        ball(f'pad{s}', S(2.5, 2.2, 1.7), P(0.1, s * 5.7, 21.3), tc, root, segs=12, rings=6)
    cyl('neck', 1.4 * SU, 2.0 * SU, P(0.2, 0, 22.7), skin, root, verts=10)
    ball('head', S(2.7, 2.5, 2.8), P(0.4, 0, 25.0), skin, root)
    ball('cap', S(3.0, 2.8, 1.9), P(0.0, 0, 26.4), vest, root, segs=14, rings=7)
    for s in (1, -1):
        cyl(f'goggle{s}', 0.85 * SU, 0.8 * SU, P(2.9, s * 1.05, 25.8), glass, root, axis='X', verts=10)
    # The launcher on the right shoulder, a player-colour band near its mouth; sight and grip.
    cyl('launcher', 2.4 * SU, 21 * SU, P(1.5, -4.9, 24.8), tube, root, axis='X', verts=16)
    cyl('launcher_band', 2.55 * SU, 2.2 * SU, P(8.4, -4.9, 24.8), tc, root, axis='X', verts=16)
    cyl('launcher_mouth', 2.75 * SU, 1.4 * SU, P(11.6, -4.9, 24.8), dark, root, axis='X', verts=16)
    box('sight', S(3.2, 1.4, 2.2), P(6.6, -2.2, 25.4), dark, root, bevel=0.3 * SU)
    box('grip', S(1.2, 1.2, 3.0), P(3.0, -4.9, 19.6), dark, root)
    arm(root, 'r', (0.3, -5.5, 21.0), (-0.6, -7.6, 17.4), (3.0, -4.8, 21.0), 2.6, cloth, dark)
    arm(root, 'l', (0.3, 5.5, 21.0), (4.4, 3.6, 18.2), (6.4, -2.8, 22.4), 2.6, cloth, dark)
    # Backpack with two spare missiles standing up behind the shoulders.
    box('backpack', S(3.0, 6.4, 7.0), P(-4.2, 0, 13.6), dark, root, bevel=0.5 * SU)
    for s in (1, -1):
        cyl(f'spare{s}', 1.5 * SU, 11 * SU, P(-4.6, s * 1.8, 21.5), tube, root, verts=12)
        cyl(f'spare_tip{s}', 1.5 * SU, 2.2 * SU, P(-4.6, s * 1.8, 28.1), dark, root, verts=12, r2=0.3 * SU)


# ------------------------------------------------------------------------------------------------ Cults: Militant
def militant(root):
    """Generic grunt with the cheapest kit that works (design reading): mismatched, improvised, a light automatic."""
    cloth = mat('cloth', '#8a7454', rough=0.9)
    trousers = mat('trousers', '#5f4a36', rough=0.9)
    wrap = mat('wrap', '#a3906c', rough=0.95)
    rust = mat('rust', '#7b5537', rough=0.8, metal=0.3)
    wood = mat('wood', '#6a482c', rough=0.7)
    metal = mat('gunmetal', '#3b3936', rough=0.5, metal=0.5)
    skin = mat('skin', '#b48466', rough=0.7)
    boots = mat('boots', '#3e3226', rough=0.85)
    tc = team_mat(rough=0.85)
    leg(root, 'l', (0.3, 2.0, 12.8), (2.8, 2.7, 6.8), (2.8, 3.1, 0), 2.6, trousers, boots)
    leg(root, 'r', (0.0, -2.0, 12.8), (-0.4, -2.9, 6.8), (-1.8, -3.3, 0), 2.6, trousers, boots)
    tbox('torso', S(4.4, 6.6, 9.2), P(0, 0, 12.4), cloth, root, tx=1.08, ty=1.3)
    tbox('scrap_plate', S(1.0, 5.2, 4.4), P(2.5, 0.4, 15.4), rust, root, bevel=0.2 * SU, rot=(0, R(-8), R(6)))
    ball('scrap_pad', S(2.4, 2.0, 1.5), P(0.0, 4.7, 20.8), rust, root, segs=10, rings=5)
    box('belt', S(4.8, 7.0, 1.1), P(0, 0, 12.2), boots, root)
    box('bag', S(2.0, 1.6, 2.8), P(0.2, 4.6, 10.6), trousers, root, bevel=0.4 * SU)
    seg('sling', (2.3, 3.8, 13.4), (2.1, -3.2, 21.0), 0.8, 0.5, trousers, root)
    cyl('neck', 1.2 * SU, 1.8 * SU, P(0.2, 0, 22.0), skin, root, verts=10)
    ball('head', S(2.6, 2.4, 2.7), P(0.4, 0, 24.2), skin, root)
    ball('wrap', S(2.85, 2.65, 2.1), P(0.0, 0, 25.4), wrap, root, segs=14, rings=7)
    # Player colour on cloth: a scarf with a tail down the back, and a band on the right arm.
    cyl('scarf', 2.4 * SU, 1.8 * SU, P(0.2, 0, 21.6), tc, root, verts=14)
    seg('scarf_tail', (-2.0, 0.6, 21.6), (-3.2, 1.6, 16.5), 2.2, 0.6, tc, root, taper=0.7)
    sh_r, el_r = (0.3, -4.9, 20.4), (-0.6, -6.6, 15.8)
    arm(root, 'r', sh_r, el_r, (3.4, -3.6, 16.6), 2.3, cloth, skin)
    seg('armband', lerp(sh_r, el_r, 0.35), lerp(sh_r, el_r, 0.6), 2.9, 2.9, tc, root)
    arm(root, 'l', (0.3, 4.9, 20.4), (3.6, 5.4, 16.0), (8.6, -2.4, 16.8), 2.3, cloth, skin)
    # A cheap light automatic rifle at the ready: wooden stock and fore-end, curved magazine.
    seg('rifle', (-1.5, -3.2, 17.9), (10.8, -2.4, 17.3), 2.2, 1.7, wood, root)
    seg('receiver', (2.0, -3.0, 17.7), (8.0, -2.6, 17.4), 2.4, 1.9, metal, root)
    seg('barrel', (10.8, -2.4, 17.6), (14.6, -2.2, 17.4), 0.8, 0.8, metal, root)
    seg('mag', (6.4, -2.7, 16.6), (7.8, -2.6, 13.8), 1.5, 1.0, metal, root, taper=0.9)


# --------------------------------------------------------------------------------------------- Syndicate: Guard
def guard(root):
    """Tunnel guard: elite defensive infantry, exoskeleton, some cybernetics, a hand laser weapon, darkly themed.
    Its laser is red (syndicate/units/README.md: every Syndicate laser is red); player colour glows elsewhere."""
    armor = mat('armor', '#26282c', rough=0.45, metal=0.3)
    steel = mat('steel', '#4b4f56', rough=0.4, metal=0.7)
    under = mat('under', '#1a1b1e', rough=0.7)
    glow = mat('glow', BLUE, rough=0.3, emit='#3d7dff', emit_strength=5)  # player colour, glowing
    leg(root, 'l', (0.2, 3.0, 16.0), (3.4, 4.0, 8.4), (3.4, 4.6, 0), 3.6, under, armor, boot_len=8.4)
    leg(root, 'r', (0.0, -3.0, 16.0), (-0.6, -4.2, 8.4), (-2.2, -4.8, 0), 3.6, under, armor, boot_len=8.4)
    # Exoskeleton: struts down the outside of each leg, actuators at hip and knee.
    for side, s, knee, foot in (('l', 1, (3.4, 4.0, 8.4), (3.4, 4.6, 0)), ('r', -1, (-0.6, -4.2, 8.4), (-2.2, -4.8, 0))):
        hipj, kneej, anklej = (0.0, s * 5.8, 15.8), (knee[0], knee[1] + s * 2.4, knee[2]), (foot[0] - 0.4, foot[1] + s * 2.2, 2.4)
        cyl(f'hip_act_{side}', 2.0 * SU, 1.6 * SU, P(*hipj), steel, root, axis='Y', verts=12)
        seg(f'exo_thigh_{side}', hipj, kneej, 1.2, 1.6, steel, root)
        cyl(f'knee_act_{side}', 1.6 * SU, 1.4 * SU, P(*kneej), steel, root, axis='Y', verts=12)
        seg(f'exo_shin_{side}', kneej, anklej, 1.1, 1.5, steel, root)
        ball(f'kneeplate_{side}', S(2.0, 2.2, 2.4), P(knee[0] + 1.6, knee[1], knee[2] + 0.6), armor, root, segs=10, rings=6)
    tbox('torso', S(6.2, 9.0, 10.8), P(0, 0, 15.6), under, root, tx=1.12, ty=1.4)
    tbox('chest', S(7.4, 10.6, 7.6), P(0.3, 0, 19.0), armor, root, tx=1.0, ty=1.2, bevel=0.6 * SU)
    box('chest_strip', S(0.6, 5.0, 0.8), P(4.05, 0, 23.0), glow, root)
    box('belt', S(6.6, 9.4, 1.6), P(0, 0, 15.0), armor, root)
    for s in (1, -1):
        tbox(f'pad{s}', S(5.4, 3.8, 2.6), P(0.2, s * 7.2, 24.4), armor, root, tx=0.8, ty=0.8, bevel=0.5 * SU,
             rot=(s * R(-14), 0, 0))
        box(f'pad_strip{s}', S(4.4, 0.5, 0.7), P(0.4, s * 9.1, 24.2), glow, root, rot=(s * R(-14), 0, 0))
    # Back frame: a power pack, two struts rising above the shoulders.
    box('pack', S(3.4, 7.6, 8.4), P(-4.9, 0, 17.6), steel, root, bevel=0.5 * SU)
    for s in (1, -1):
        seg(f'spine{s}', (-5.4, s * 2.6, 18.0), (-4.8, s * 2.6, 30.6), 1.0, 1.0, steel, root)
    # Closed angular helmet with a glowing visor strip.
    cyl('neck', 1.8 * SU, 2.2 * SU, P(0.1, 0, 27.4), under, root, verts=10)
    tbox('helmet', S(6.4, 5.8, 5.4), P(0.0, 0, 27.6), armor, root, tx=0.78, ty=0.82, bevel=0.6 * SU)
    tbox('visor', S(1.0, 4.6, 1.2), P(3.05, 0, 30.0), glow, root)
    # Arms with armoured forearms; a compact laser rifle at the ready, a glowing emitter.
    arm(root, 'r', (0.3, -7.0, 25.0), (0.6, -9.0, 19.6), (7.4, -4.6, 21.4), 3.3, under, armor, m_fore=armor)
    arm(root, 'l', (0.3, 7.0, 25.0), (5.0, 7.2, 19.8), (11.0, -2.6, 21.8), 3.3, under, armor, m_fore=armor)
    seg('rifle', (-0.5, -4.4, 22.8), (13.6, -3.4, 22.4), 3.4, 2.8, armor, root)
    seg('rifle_strip', (3.0, -4.1, 24.3), (11.0, -3.6, 24.0), 0.7, 0.7, glow, root)
    cyl('emitter', 1.5 * SU, 3.2 * SU, P(15.2, -3.3, 22.6), steel, root, axis='X', verts=12)
    laser = mat('laser', '#ff3b30', rough=0.3, emit='#ff2a1f', emit_strength=6)  # Syndicate lasers are red
    cyl('emitter_glow', 1.1 * SU, 0.6 * SU, P(16.9, -3.3, 22.6), laser, root, axis='X', verts=12)


# --------------------------------------------------------------------------------------- Colonists: Legionnaire
def legionnaire(root):
    """Alien with a tail, pale bluish skin, sleek combat suit; two-handed curved energy sabre, bulky gun holstered."""
    skin = mat('skin', '#c3d2e2', rough=0.45)
    suit = mat('suit', '#e3e1ea', rough=0.3, metal=0.2)
    under = mat('under', '#3c3356', rough=0.6)
    gun = mat('gun', '#4a4560', rough=0.45, metal=0.4)
    blade = mat('blade', '#efe7ff', rough=0.2, emit='#d9c8ff', emit_strength=4)
    eyes = mat('eyes', '#d6ecff', emit='#bfe3ff', emit_strength=6)
    tc = team_mat(rough=0.35)
    leg(root, 'l', (0.2, 2.4, 17.4), (3.4, 3.2, 9.0), (3.0, 3.8, 0), 2.7, under, suit, boot_len=6.0)
    leg(root, 'r', (0.0, -2.4, 17.4), (-0.8, -3.4, 9.0), (-2.6, -4.2, 0), 2.7, under, suit, boot_len=6.0)
    for side, k, f in (('l', (3.4, 3.2, 9.0), (3.0, 3.8, 0)), ('r', (-0.8, -3.4, 9.0), (-2.6, -4.2, 0))):
        seg(f'shin_plate_{side}', (k[0] + 1.3, k[1], k[2] + 0.4), (f[0] + 1.2, f[1], 3.2), 2.4, 1.0, suit, root, taper=0.8)
    tbox('torso', S(4.8, 6.4, 10.4), P(0, 0, 17.0), under, root, tx=1.15, ty=1.55)
    tbox('chest', S(5.8, 9.2, 5.6), P(0.3, 0, 21.4), suit, root, tx=0.95, ty=1.1, bevel=0.5 * SU)
    box('chest_panel', S(0.6, 3.6, 3.0), P(3.1, 0, 22.4), tc, root)
    for s in (1, -1):
        ball(f'pad{s}', S(2.8, 2.4, 1.6), P(0.0, s * 6.4, 26.9), tc, root, segs=12, rings=6)
    cyl('neck', 1.3 * SU, 2.6 * SU, P(0.3, 0, 28.4), skin, root, verts=10)
    ball('head', S(2.6, 2.2, 3.4), P(0.2, 0, 31.4), skin, root, rot=(0, R(-24), 0))
    for s in (1, -1):
        ball(f'eye{s}', S(0.45, 0.6, 0.35), P(2.55, s * 0.9, 31.2), eyes, root, segs=8, rings=4)
    # The tail: from the lower back, back and out to the right, almost to the ground (about an arm's reach).
    chain('tail', [(-2.4, 0, 16.6), (-6.2, -0.8, 13.6), (-9.6, -3.0, 10.0), (-12.0, -6.4, 6.2), (-12.6, -10.4, 3.2)],
          2.4, 2.4, skin, root, taper=0.35)
    # The sabre in both hands, its curved blade up and forward; the bulky gun holstered across the back.
    arm(root, 'r', (0.3, -6.0, 26.4), (1.4, -7.0, 21.0), (5.5, -2.5, 20.4), 2.4, under, suit, m_fore=suit)
    arm(root, 'l', (0.3, 6.0, 26.4), (4.4, 4.6, 21.4), (6.2, -0.9, 22.2), 2.4, under, suit, m_fore=suit)
    seg('hilt', (5.1, -3.0, 19.4), (6.7, -0.4, 23.1), 1.0, 1.0, gun, root)
    chain('blade', [(6.7, -0.4, 23.1), (9.0, 0.6, 27.4), (10.8, 1.6, 31.4), (11.6, 2.4, 35.2)], 1.8, 0.5, blade, root,
          taper=0.4)
    seg('holstered_gun', (-3.8, 3.4, 26.0), (-4.0, -3.0, 17.0), 3.8, 3.2, gun, root)


# key, title, faction, build
UNITS = [
    ('peacekeeper', 'Peacekeeper', 'GDO', peacekeeper),
    ('rocketman', 'Rocketman', 'GDO', rocketman),
    ('militant', 'Militant', 'Cults', militant),
    ('guard', 'Guard', 'Syndicate', guard),
    ('legionnaire', 'Legionnaire (Sabre)', 'Colonists', legionnaire),
]
