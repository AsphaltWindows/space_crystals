"""Study 0005, Colonists round 12: the Slinger's launcher in two parts, a generator and a launch section.

The user, 2026-12-16, on round 11's slim round tube: "I think we can make it a bit more interesting geometrically than
just a cylinder. Maybe there's the launch portion and the anti-matter generation portion". (The missiles are
antimatter, and their damage upgrade is the Exophysics Engine's Antimatter Generators:
factions/colonists/units/slinger_missile.md.)

Here the launch section is three slim barrels bundled side by side, one for each missile of a salvo. A pearl collar
holds them at the base, the player-colour band sits near the mouths, and the handle sticks out in front. Below it, at
the hinge, the generator glows violet. It comes in three shapes to compare:
- orb: a pearl sphere on the hinge with a glowing band round its middle; the barrels rise out of it;
- ring: a pearl ring round the launcher's base, its inner edge glowing;
- cage: an open cage of four pearl ribs round a glowing core, below the barrels.
The generator glows in both forms. The mouths glow only in the missile form, as the launcher fires.
The hinge, the handle and the two positions are round 11's (figures_col11.py): upright while the gun is held; swung
forward over the shoulder by the handle and aimed at the sky to fire, the left hand on the handle.
Built at 35 su (BASE_H) and scaled to 38.5 su, as the Legionnaire. Front = +X, left = +Y, space units.
"""
import math

import bpy
from mathutils import Matrix, Vector

import figures_col2 as c2
import figures_col4 as c4
import figures_col6 as c6
import figures_col10 as c10
import figures_col11 as c11
from figures import P, S, SU, seg
from stage import _finish, ball, box, mat

BASE_H = 35
FRONT = c11.FRONT
TILT_MISSILE = c11.TILT_MISSILE
BARRELS = ((0.52, 0.3), (-0.52, 0.3), (0.0, -0.6))  # each barrel's offset from the axis: (to the left, to the front)
BARREL_R = 0.5
at, grip, frame = c11.at, c11.grip, c11.frame


def tube(name, p0, p1, r, m, parent, r1=None, n=20):
    """c11.tube, smoothed after _finish (which flattens all shading: round 11's tube rendered faceted)."""
    o = c11.tube(name, p0, p1, r, m, parent, r1=r1, n=n)
    for poly in o.data.polygons[2:]:
        poly.use_smooth = True
    return o


def ring(name, centre, axis, major, minor, m, parent):
    """A torus round `axis` at `centre`."""
    bpy.ops.mesh.primitive_torus_add(major_segments=40, minor_segments=12, major_radius=major * SU,
                                     minor_radius=minor * SU, location=(0, 0, 0))
    o = bpy.context.object
    o.name = name
    o.matrix_world = Matrix.Translation(P(*centre)) @ Vector(axis).to_track_quat('Z', 'Y').to_matrix().to_4x4()
    _finish(o, m, parent, 0.0)
    for p in o.data.polygons:
        p.use_smooth = True
    return o


def gen_orb(root, M, tilt):
    ball('gen_orb', S(1.65, 1.65, 1.65), P(*at(tilt, 0.25)), M['suit'], root, segs=28, rings=14)
    ring('gen_glow', at(tilt, 0.25), frame(tilt)[0], 1.62, 0.17, M['core'], root)
    return 1.3


def gen_ring(root, M, tilt):
    tube('gen_rear', at(tilt, -1.4), at(tilt, -0.9), 0.55, M['suit'], root, r1=0.95)
    tube('gen_housing', at(tilt, -0.9), at(tilt, 2.2), 0.95, M['suit'], root)
    ring('gen_ring', at(tilt, 1.2), frame(tilt)[0], 1.6, 0.4, M['suit'], root)
    ring('gen_glow', at(tilt, 1.2), frame(tilt)[0], 1.35, 0.26, M['core'], root)
    for i in range(3):
        a = math.radians(90 + 120 * i)
        c, s = math.cos(a), math.sin(a)
        seg(f'gen_spoke{i}', at(tilt, 1.2, 0.8 * c, 0.8 * s), at(tilt, 1.2, 1.3 * c, 1.3 * s), 0.3, 0.3, M['gun'], root)
    return 2.2


def gen_cage(root, M, tilt):
    tube('gen_rear', at(tilt, -1.3), at(tilt, -0.8), 0.6, M['suit'], root, r1=1.15)
    tube('gen_base', at(tilt, -0.8), at(tilt, 0.3), 1.15, M['suit'], root)
    tube('gen_core', at(tilt, 0.2), at(tilt, 3.0), 0.62, M['core'], root)
    for i in range(4):
        a = math.radians(45 + 90 * i)
        k, y = 0.98 * math.cos(a), 0.98 * math.sin(a)
        tube(f'gen_rib{i}', at(tilt, 0.3, k, y), at(tilt, 3.0, k, y), 0.2, M['suit'], root)
    return 3.0


GENERATORS = {'orb': gen_orb, 'ring': gen_ring, 'cage': gen_cage}


def launch_section(root, M, tilt, lit, s0):
    """Three slim barrels bundled from s0 to the mouths, a pearl collar at their base, the player-colour band near
    the mouths, the mouths (glowing when lit) and the handle."""
    for i, (y, k) in enumerate(BARRELS):
        tube(f'barrel{i}', at(tilt, s0, k, y), at(tilt, FRONT, k, y), BARREL_R, M['suit'], root)
        ball(f'mouth{i}', S(0.36, 0.36, 0.36), P(*at(tilt, FRONT + 0.03, k, y)), M['blade'] if lit else M['gun'],
             root, segs=10, rings=5)
    tube('collar', at(tilt, s0 - 0.1), at(tilt, s0 + 0.7), 1.3, M['suit'], root)
    tube('band', at(tilt, FRONT - 1.6), at(tilt, FRONT - 0.8), 1.22, M['tc'], root)
    seg('handle_arm', at(tilt, c11.HANDLE_AT, 0.9), at(tilt, c11.HANDLE_AT, c11.HANDLE_OUT), 0.45, 0.45, M['gun'], root)
    seg('handle', at(tilt, c11.HANDLE_AT - 0.7, c11.HANDLE_OUT), at(tilt, c11.HANDLE_AT + 0.7, c11.HANDLE_OUT),
        0.6, 0.6, M['gun'], root)


def launcher(root, M, tilt, lit, kind):
    s0 = GENERATORS[kind](root, M, tilt)
    launch_section(root, M, tilt, lit, s0)
    box('launcher_mount', S(1.4, 1.2, 1.9), P(-1.6, 4.4, 27.6), M['gun'], root)
    if kind != 'orb':
        ball('launcher_hinge', S(0.75, 0.9, 0.75), P(*c11.PIVOT), M['gun'], root)


def base(root, tilt, lit, kind):
    M = c2.mats()
    M['visor'] = mat('visor', '#221c30', rough=0.25, metal=0.3)
    M['core'] = mat('core', '#e2d2ff', emit='#b48cff', emit_strength=3)
    c2.body(root, M, tail_w=c4.TAIL_W, sabre=False)
    c4.skull(root, M)
    c4.closed_helmet(root, M)
    launcher(root, M, tilt, lit, kind)
    return M


def missile(kind):
    def build(root):
        M = base(root, TILT_MISSILE, True, kind)
        c2.arm(root, M, 'l', (2.2, 7.0, 24.4), grip(TILT_MISSILE))  # elbow out and down, the hand on the handle
        c2.arm(root, M, 'r', (0.0, -5.4, 22.2), (1.2, -4.0, 18.4))   # relaxed, the hand by the holstered gun
        c10.holstered_rifle(root, M)
    return build


def rifle(kind):
    def build(root):
        M = base(root, 0, False, kind)
        c2.arm(root, M, 'r', (0.7, -5.8, 22.5), (4.3, -2.4, 26.0))  # as the Legionnaire (Rifle), figures_col6
        c2.arm(root, M, 'l', (3.9, 1.9, 23.9), (7.6, -2.0, 26.7))
        c6.rifle(root, M)
    return build


# key, title, faction, build, height (su)
UNITS = [(f'slinger_{form}12{kind[0]}', f'Slinger ({form.title()}), {kind}', 'Colonists',
          (missile if form == 'missile' else rifle)(kind), 38.5)
         for kind in GENERATORS for form in ('missile', 'rifle')]
