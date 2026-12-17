"""The Cults' infantry: the Recruit (art/assets/recruit), the Militant (militant), the Gunner (gunner) and the Disciple
(disciple), each in four looks, one per augmentation combination (factions/cults/augmentation.md > Augmented looks):
unaugmented ('base', in art/assets/<kind>/) and Enhanced Constitution, Improved Metabolism and both ('constitution',
'metabolism', 'both', in art/variants/<kind>/<look>/ until the asset contract has looks). One builder per unit, the
look a parameter: `build(unit, look)`.

Look: artifacts/art_director/style_guide.md > Cults and the concepts the user chose on 2026-12-16,
artifacts/art_director/previews/<unit>/concept{,_constitution,_metabolism,_both}.jpg (codes in assets.md). Briefs:
artifacts/art_director/briefs/<unit>.md. Proportions and gear: the block-outs the concepts were painted over
(art/studies/0005_infantry/figures_cul2.py to figures_cul7.py). The Militant and the Gunner are the Recruit's body
armed (the user: training is "primarily a question of arming"); the Disciple wears the hood and shawl in place of the
head wrap and scarf. Humans: 35 su to the top of the head, the shared biped at scale 1.0 (art/kit/biped.py), the same
skeleton in every look; the augmented looks change the meshes, the posture and the stance. Front +X, the figure's left
+Y, places in base su.

Player colour (TeamColor): the head wrap and the scarf (the Disciple: the hood and the shawl), the sash, the patch on
one shin (as each concept paints it: `legs`). Fixed for every player and lighting nothing: the crystals (the token,
Constitution's plates, the Disciple's staff) and the glowing eyes and veins, in the pale aqua the concepts paint the
crystals' placeholder cyan with (CRYSTAL_PAINTED; the crystals' look isn't chosen).

This module keeps its own posing (`trunk`, `run_pose`, `reach`, `pose_arms`, `skirts`, `animate`): the biped's, with a
posture per look (the stoop, Metabolism's crouch, Constitution's wide stance), hands placed by their centres, and the
tunic's skirt swinging with the thighs. The rest pose, the joints and the run's foot path are the biped's. The cloth's
brightness follows each concept (TONE, TONE_LOOK). Read at game size: the scarf keeps its size on the broad looks and
sits slimmer, below the chin, in Metabolism and Both (the gaunt face shows); the Disciple's eyes are modelled larger
than an eye, as the glow is painted, so they show as a bright spot in the hood; the Metabolism wrap's streaming end is
thick enough to hold together edge-on.
"""
import math
import random

import bmesh
import bpy
from mathutils import Matrix, Quaternion, Vector

from kit import biped, geo
from kit.biped import ANKLE_Z, DROP, FOOT, LEAN, PELVIS, REF_SPEED, STRIDE_FRAMES, TRACK

U = geo.Units(1.0)
UNITS = ('recruit', 'militant', 'gunner', 'disciple')
LOOKS = ('base', 'constitution', 'metabolism', 'both')
SPEED = {'recruit': 144, 'militant': 144, 'gunner': 128, 'disciple': 144}   # MaxSpeed, su/s (the unit docs)
CRYSTAL = '#5ce6fa'   # the client's placeholder crystal cyan (CRYSTAL_HATCH)
# Every Cults crystal (the token, Constitution's plates, the Disciple's staff) as the concepts paint the placeholder:
# a paler, greener aqua than CRYSTAL (measured on the paintings: about #8bd5cc, highlights near white). Paler and
# greener also keeps it apart from a blue player's colour. The crystals' colour isn't chosen: change it here.
CRYSTAL_PAINTED = '#84d8cc'
# The tunic's and the shirt's brightness per unit and per look, as the concepts paint them (their lit cloth against
# the base Recruit's, measured on the 512 px paintings and the 64 px tiles with concept_match.py): the armed units'
# and the Disciple's cloth dustier, the Metabolism paintings' brighter.
TONE = {'recruit': 1.0, 'militant': 0.9, 'gunner': 0.95, 'disciple': 1.0}
TONE_LOOK = {'base': 1.0, 'constitution': 1.02, 'metabolism': 1.12, 'both': 1.08}

# The body per look: width (k), arm and neck thickness (arm), the trousers' bagginess (legs), the sleeves torn off
# (bare), bare from the waist up (chest), crystal plates (shards), glowing veins (veins), glowing eyes (eyes), the
# head wrap's loose end streaming (tail), the skin.
BUILD = {
    'base': dict(k=0.9, arm=1.0, legs=1.0, bare=False, chest=False, shards=False, veins=False, eyes=False,
                 tail=False, skin='#b27f61'),
    'constitution': dict(k=1.25, arm=1.5, legs=1.12, bare=True, chest=False, shards=True, veins=False, eyes=False,
                         tail=False, skin='#b0735e'),
    'metabolism': dict(k=0.85, arm=0.9, legs=0.96, bare=False, chest=False, shards=False, veins=True, eyes=True,
                       tail=True, skin='#a07d68'),
    'both': dict(k=1.2, arm=1.4, legs=1.1, bare=True, chest=True, shards=True, veins=True, eyes=True, tail=True,
                 skin='#a68b7a'),
}

# The idle's posture per look (base su, degrees): the pelvis lowered (drop) and moved back (shift), its yaw (the left
# hip forward when negative), the spine's lean and the chest's stoop forward, the chest's net yaw, the neck's pitch
# (negative: the head back up); the feet (ankle places, toes turned out, the knees' poles); the free hands' places
# and the elbows' poles. `run`: the run's lowering, lean, neck and the feet's track (times the biped's).
POSTURE = {
    'base': dict(drop=0.4, shift=0.0, yaw=-6.0, lean=2.0, stoop=6.0, chest_yaw=0.0, neck=-6.0,
                 ankles={'l': (3.0, 2.9), 'r': (-2.8, -3.1)}, toe={'l': 10.0, 'r': -18.0},
                 knee={'l': (12.0, 3.5, 11.0), 'r': (8.0, -4.5, 11.0)},
                 hang={'l': ((1.0, 4.4, 17.2), (-8.0, 6.0, 22.0)), 'r': ((1.0, -4.4, 17.2), (-8.0, -6.0, 22.0))},
                 run=dict(drop=0.0, lean=0.0, neck=-8.0, track=1.0)),
    'constitution': dict(drop=0.7, shift=0.0, yaw=-4.0, lean=-1.0, stoop=0.0, chest_yaw=0.0, neck=0.0,
                         ankles={'l': (2.3, 3.8), 'r': (-1.9, -4.0)}, toe={'l': 14.0, 'r': -20.0},
                         knee={'l': (12.0, 6.0, 11.0), 'r': (9.0, -7.0, 11.0)},
                         hang={'l': ((0.8, 6.5, 17.6), (-6.0, 10.0, 22.0)),
                               'r': ((0.8, -6.5, 17.6), (-6.0, -10.0, 22.0))},
                         run=dict(drop=0.3, lean=0.0, neck=-6.0, track=1.3)),
    'metabolism': dict(drop=3.8, shift=-0.6, yaw=-16.0, lean=15.0, stoop=8.0, chest_yaw=-12.0, neck=-18.0,
                       ankles={'l': (3.8, 2.7), 'r': (-3.4, -5.4)}, toe={'l': 12.0, 'r': -38.0},
                       knee={'l': (14.0, 4.5, 11.0), 'r': (6.0, -11.0, 11.0)},
                       hang={'l': ((6.8, 4.0, 13.6), (-2.0, 10.0, 20.0)), 'r': ((4.8, -3.2, 13.2), (-2.0, -9.0, 19.0))},
                       run=dict(drop=2.2, lean=10.0, neck=-20.0, track=1.2)),
    'both': dict(drop=3.5, shift=-0.6, yaw=-16.0, lean=13.0, stoop=7.0, chest_yaw=-12.0, neck=-16.0,
                 ankles={'l': (3.8, 3.3), 'r': (-3.4, -5.8)}, toe={'l': 12.0, 'r': -38.0},
                 knee={'l': (14.0, 6.0, 11.0), 'r': (6.0, -12.0, 11.0)},
                 hang={'l': ((6.6, 5.2, 14.2), (-2.0, 11.0, 20.0)), 'r': ((4.8, -4.6, 13.8), (-2.0, -10.0, 19.0))},
                 run=dict(drop=2.0, lean=9.0, neck=-18.0, track=1.35)),
}


def p(x, y=None, z=None):
    return U.p(x, y, z)


def s_(v):
    return U.s(v)


# -- materials --

def crystal_material(name='crystal', colour=CRYSTAL_PAINTED, glow=0.3):
    """A crystal that shines by itself but lights nothing (geo.light_material's rule): to camera rays a glossy,
    sunlit cyan surface plus a glow of `glow` times its colour, so its facets still read; to every other ray black
    (it lights nothing and casts a shadow like any surface)."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    out = nt.nodes.new('ShaderNodeOutputMaterial')
    path = nt.nodes.new('ShaderNodeLightPath')
    dark = nt.nodes.new('ShaderNodeBsdfDiffuse')
    dark.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    bsdf = nt.nodes.new('ShaderNodeBsdfPrincipled')
    bsdf.inputs['Base Color'].default_value = geo.lin(colour)
    bsdf.inputs['Roughness'].default_value = 0.25
    emit = nt.nodes.new('ShaderNodeEmission')
    pale = '#' + ''.join(f'{round(int(colour[i:i + 2], 16) * 0.55 + 255 * 0.45):02x}' for i in (1, 3, 5))
    emit.inputs['Color'].default_value = geo.lin(pale)      # the glow paler than the body, as the concepts paint it
    emit.inputs['Strength'].default_value = glow
    add = nt.nodes.new('ShaderNodeAddShader')
    nt.links.new(bsdf.outputs['BSDF'], add.inputs[0])
    nt.links.new(emit.outputs['Emission'], add.inputs[1])
    mix = nt.nodes.new('ShaderNodeMixShader')
    nt.links.new(path.outputs['Is Camera Ray'], mix.inputs['Fac'])
    nt.links.new(dark.outputs['BSDF'], mix.inputs[1])
    nt.links.new(add.outputs['Shader'], mix.inputs[2])
    nt.links.new(mix.outputs['Shader'], out.inputs['Surface'])
    m.cycles.emission_sampling = 'NONE'
    return m


def toned(colour, t):
    """A hex colour scaled by t."""
    return '#' + ''.join(f'{min(255, round(int(colour[i:i + 2], 16) * t)):02x}' for i in (1, 3, 5))


def materials(unit, look):
    """Every material of one model, made once (the render tool knows the player colour by the name `TeamColor`)."""
    B = BUILD[look]
    t = TONE[unit] * TONE_LOOK[look]
    return {
        'linen': geo.material('linen', toned('#c4ab82', t), rough=0.95),  # the tunic, sun-bleached
        'shirt': geo.material('shirt', toned('#857a66', t), rough=0.95),  # the loose shirt under it
        'torn': geo.material('torn', toned('#cac1ab', t), rough=0.95),    # Constitution's torn shirt, paler
        'trousers': geo.material('trousers', '#52473a', rough=0.95),    # dusty dark brown
        'wrap': geo.material('wrap', '#7d715e', rough=0.95),            # the ankle and hand wraps
        'leather': geo.material('leather', '#4a3527', rough=0.8),       # sandals, straps
        'skin': geo.material('skin', B['skin'], rough=0.7),
        'rip': geo.material('rip', '#2a2420', rough=0.95),              # the dark edge of a tear
        'rope': geo.material('rope', '#7d6646', rough=0.9),
        'sack': geo.material('sack', '#9a8558', rough=0.95),
        'wood': geo.material('wood', '#6a4a2e', rough=0.75),            # the Disciple's staff
        'steel': geo.material('steel', '#3a3734', rough=0.5, metal=0.4),          # the Militant's blackened steel
        'redwood': geo.material('redwood', '#b0552a', rough=0.45),               # the Militant's varnished wood
        'gunsteel': geo.material('gunsteel', '#363a40', rough=0.35, metal=0.6),  # the Gunner's dark oiled steel
        'oiled': geo.material('oiled', '#4e3420', rough=0.45),                   # the Gunner's dark wood
        'brass': geo.material('brass', '#b08a3a', rough=0.35, metal=0.8),
        'team': geo.team_material(rough=0.9),
        'crystal': crystal_material(),
        'vein': geo.light_material('vein', '#9ef2e4'),
        'eyes': geo.light_material('eyes', '#dcfff7'),
    }


# -- shapes --

def _obj(name, bm, mat, smooth=True):
    me = bpy.data.meshes.new(name)
    bm.normal_update()
    bm.to_mesh(me)
    bm.free()
    for poly in me.polygons:
        poly.use_smooth = smooth
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def shell(name, rings, mat, arc=(0.0, 360.0), segs=24, ragged=0.0, droop=0.0, seed=1):
    """A cloth shell through elliptical rings [(z, x, y, rx, ry), ...] (base su: height, centre, half-depth,
    half-width), top to bottom, over the angles `arc` (degrees about +Z from the front, +Y at 90): a skirt, a sleeve,
    a shawl. The last ring is the hem: raised by `droop` at the sides (|sin|), and frayed: every other point hangs
    up to `ragged` lower, at random (fixed by `seed`)."""
    rnd = random.Random(seed)
    a0, a1 = arc
    full = abs(a1 - a0) >= 360.0
    n = segs if full else segs + 1
    angles = [math.radians(a0 + (a1 - a0) * i / segs) for i in range(n)]
    bm = bmesh.new()
    rows = []
    for j, (z, x, y, rx, ry) in enumerate(rings):
        row = []
        for i, a in enumerate(angles):
            zz = z
            if j == len(rings) - 1:
                zz += droop * abs(math.sin(a))
                if ragged:
                    zz -= ragged * (0.35 + 0.65 * rnd.random() if i % 2 == 0 else 0.25 * rnd.random())
            row.append(bm.verts.new(p(x + rx * math.cos(a), y + ry * math.sin(a), zz)))
        rows.append(row)
    for ra, rb in zip(rows, rows[1:]):
        for i in range(n if full else n - 1):
            i2 = (i + 1) % n
            bm.faces.new((ra[i], rb[i], rb[i2], ra[i2]))
    return _obj(name, bm, mat)


def shard(name, base, d, length, thick, mat, sides=6, spin=0.0):
    """A crystal grown out of the body: a faceted column from `base` along `d`, `thick` across, narrowing a little,
    then to a point `length` away (base su)."""
    base, d = Vector(base), Vector(d).normalized()
    rot = d.to_track_quat('Z', 'Y').to_matrix()
    r = thick / 2
    bm = bmesh.new()

    def v(x, y, z):
        return bm.verts.new(p(base + rot @ Vector((x, y, z))))

    a = [2 * math.pi * i / sides + math.radians(spin) for i in range(sides)]
    r0 = [v(r * math.cos(t), r * math.sin(t), 0.0) for t in a]
    r1 = [v(0.85 * r * math.cos(t), 0.85 * r * math.sin(t), 0.62 * length) for t in a]
    tip = v(0.0, 0.0, length)
    for i in range(sides):
        j = (i + 1) % sides
        bm.faces.new((r0[i], r0[j], r1[j], r1[i]))
        bm.faces.new((r1[i], r1[j], tip))
    bm.faces.new(list(reversed(r0)))
    return _obj(name, bm, mat, smooth=False)


def ribbon(name, pts, w0, w1, mat, across=(0.0, 1.0, 0.0), thin=0.28, power=1.0):
    """A strip of cloth along `pts` (base su), `w0` to `w1` wide, its width along `across`, `thin` times as thick."""
    return geo.tube(name, [p(q) for q in pts], s_(w0 / 2), s_(w1 / 2), mat, segs=8, flat=thin, up=across,
                    power=power)


def ell(name, at, radii, mat, rot=None, segs=16, rings=10):
    return geo.ellipsoid(name, p(at), tuple(s_(r) for r in radii), mat, rot=rot, segs=segs, rings=rings)


def limb(name, a, b, ra, rb, mat, segs=12):
    return geo.limb(name, p(a), p(b), s_(ra), s_(rb), mat, segs=segs)


def box(name, at, size, mat, bevel=0.0, rot=None, taper=(1.0, 1.0), segs=2):
    return geo.rbox(name, p(at), tuple(s_(v) for v in size), mat, bevel=s_(bevel), rot=rot, taper=taper, segs=segs)


def lerp(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


# -- the skeleton --

HAND = 0.85     # the hand's centre below the wrist, along the forearm (base su, times the arm's thickness)
SKIRT_FOLLOW = 0.6


def skeleton(body, unit, look):
    """The biped's joints, the tunic's two halves at the hips (they swing with the thighs), and the Disciple's staff
    at its right hand (turned on its own in the run)."""
    extra = [('skirt_l', (PELVIS[0], 1.8, PELVIS[2]), 'pelvis'), ('skirt_r', (PELVIS[0], -1.8, PELVIS[2]), 'pelvis')]
    if unit == 'disciple':
        x, y, z = biped.rest('r')['wrist']
        extra.append(('staff', (x + 0.05, y, z - HAND * BUILD[look]['arm']), 'wrist_r'))
    return biped.skeleton(body, U, extra=extra)


# -- the body --

def legs(sk, M, B, unit, look):
    """Baggy trousers bunched at the knees and above cloth wraps at the ankles; bare feet in sandals; a rip at the
    left knee, the player-colour patch on the right shin."""
    L = B['legs']
    for side, s in (('l', 1), ('r', -1)):
        r = biped.rest(side)
        hip, knee, ankle = Vector(r['hip']), Vector(r['knee']), Vector(r['ankle'])
        y = hip.y
        sk.attach(limb(f'thigh_{side}', (hip.x, y, hip.z + 0.6), (knee.x, y * 1.03, knee.z + 0.3), 2.05 * L,
                       1.8 * L, M['trousers']), f'hip_{side}')
        sk.attach(ell(f'knee_{side}', (knee.x + 0.2, y * 1.03, knee.z - 0.1), (1.85 * L, 1.8 * L, 1.65 * L),
                      M['trousers']), f'knee_{side}')
        sk.attach(limb(f'shin_{side}', (knee.x, y * 1.03, knee.z), (ankle.x, y, 4.3), 1.75 * L, 1.55 * L,
                       M['trousers']), f'knee_{side}')
        sk.attach(ell(f'bunch_{side}', (ankle.x + 0.05, y, 4.5), (1.8 * L, 1.75 * L, 1.0), M['trousers']),
                  f'knee_{side}')
        sk.attach(limb(f'ankle_wrap_{side}', (ankle.x, y, 4.6), (ankle.x, y, 1.1), 0.98, 0.82, M['wrap']),
                  f'knee_{side}')
        # The foot, in a sandal: a leather sole, the bare foot, a strap over the toes and one at the ankle.
        sk.attach(box(f'sole_{side}', (ankle.x + 1.15, y, 0.22), (4.6, 1.95, 0.44), M['leather'], bevel=0.15),
                  f'ankle_{side}')
        sk.attach(ell(f'foot_{side}', (ankle.x + 1.25, y, 0.85), (2.0, 0.82, 0.62), M['skin'], segs=12, rings=8),
                  f'ankle_{side}')
        sk.attach(box(f'strap_{side}', (ankle.x + 1.9, y, 1.0), (0.55, 1.85, 0.7), M['leather'], bevel=0.2),
                  f'ankle_{side}')
    # The rip at one knee, bare skin in a dark tear; the patch on the other shin, front and outside: as each concept
    # paints them. The base Recruit's (C2-N-RE5) the rip left, the patch right, and so the armed units' and every
    # Metabolism and Both look's; mirrored in every Constitution concept (painted from C3-P-RC) and the base
    # Disciple's (C6-N-DS4).
    mirror = look == 'constitution' or (unit == 'disciple' and look == 'base')
    rip, pat = ('r', 'l') if mirror else ('l', 'r')
    kn = biped.rest(rip)['knee']
    sk.attach(ell('rip_edge', (kn[0] + 1.75 * L, kn[1] * 1.05, kn[2] - 0.1), (0.42, 1.0, 0.9), M['rip']),
              f'knee_{rip}')
    sk.attach(ell('rip', (kn[0] + 1.86 * L, kn[1] * 1.05, kn[2] - 0.1), (0.3, 0.7, 0.62), M['skin']), f'knee_{rip}')
    kr = biped.rest(pat)['knee']
    sp = 1 if pat == 'l' else -1
    sk.attach(ell('patch', (kr[0] + 1.05 * L, kr[1] + sp * 1.05 * L, 7.2), (0.55, 1.25, 1.45), M['team'],
                  rot=(0, 0, 45 * sp)), f'knee_{pat}')


def skirt(sk, M, B):
    """The tunic below the sash: hip length, frayed, in two halves that swing with the thighs."""
    L = max(B['legs'], B['k'] * 0.95)
    rings = [(19.4, 0.1, 0.0, 2.55 * L, 3.35 * L), (16.4, 0.1, 0.0, 2.85 * L, 3.7 * L),
             (13.3, 0.15, 0.0, 3.2 * L, 4.0 * L)]
    sk.attach(shell('skirt_l', rings, M['linen'], arc=(0.0, 180.0), segs=12, ragged=1.7, seed=3), 'skirt_l')
    sk.attach(shell('skirt_r', rings, M['linen'], arc=(180.0, 360.0), segs=12, ragged=1.7, seed=7), 'skirt_r')
    return L


def sash(sk, M, L, end=9.8):
    """The sash in player colour, knotted at the front, a long end hanging to the knee (to `end`, base su; the
    Disciple's to mid-thigh, as painted) and a short one."""
    sk.attach(box('sash', (0.12, 0.0, 18.65), (5.4 * L, 7.0 * L, 2.1), M['team'], bevel=0.6, taper=(0.86, 0.84),
                  segs=3), 'pelvis')
    fx = 0.12 + 2.75 * L
    sk.attach(ell('sash_knot', (fx + 0.1, 0.5, 18.9), (0.75, 1.0, 0.85), M['team'], segs=12, rings=8), 'pelvis')
    e = 18.5 - end
    sk.attach(ribbon('sash_end', [(fx + 0.15, 0.7, 18.5), (fx + 0.35, 0.8, 18.5 - 0.345 * e),
                                  (fx + 0.45, 0.9, 18.5 - 0.69 * e), (fx + 0.35, 1.0, end)], 1.75, 1.35, M['team']),
              'skirt_l')
    sk.attach(ribbon('sash_end2', [(fx + 0.15, 0.2, 18.5), (fx + 0.3, -0.2, 16.5), (fx + 0.35, -0.5, 14.6)],
                     1.45, 1.1, M['team']), 'skirt_r')


def torso(sk, M, B, token=True):
    """The hips, the waist and the chest: the tunic over the shirt (unaugmented, Metabolism), the shirt (Constitution:
    its tunic shows below the sash), or bare (both)."""
    k = B['k']
    upper = M['skin'] if B['chest'] else (M['torn'] if B['bare'] else M['linen'])
    sk.attach(box('seat', (-0.1, 0.0, 17.5), (4.6 * B['legs'], 6.6 * B['legs'], 4.4), M['trousers'], bevel=1.2,
                  segs=3), 'pelvis')
    sk.attach(box('belly', (0.15, 0.0, 21.0), (4.2 * k, 6.4 * k, 4.0), upper, bevel=1.0, taper=(1.0, 0.98), segs=3),
              'spine')
    sk.attach(box('torso', (0.25, 0.0, 24.8), (4.3 * k, 6.9 * k, 6.6), upper, bevel=1.3, taper=(0.92, 0.9), segs=3),
              'chest')
    if B['chest']:      # bare: the chest's muscles
        for s in (1, -1):
            sk.attach(ell(f'pec_{s}', (0.25 + 1.75 * k, s * 1.55 * k, 25.3), (0.95, 1.65 * k, 1.3), M['skin']),
                      'chest')
    elif not B['bare']:  # the tunic's ragged armholes over the shirt
        for s in (1, -1):
            sk.attach(ell(f'armhole_{s}', (0.25, s * 2.95 * k, 26.2), (2.0 * k, 0.75, 1.9), M['linen']), 'chest')
    # The token: a crystal shard on a cord at the chest (the Disciple's hangs over its shawl: head()).
    if token:
        front = 0.25 + 4.3 * k / 2
        sk.attach(shard('token', (front + 0.15, 0.4, 25.9), (0.12, 0.0, -1.0), 1.3, 0.75, M['crystal'], sides=5),
                  'chest')


def arms(sk, M, B):
    """The arms: the shirt's loose sleeves rolled to the elbow and thin bare forearms (unaugmented, Metabolism), or
    torn-off sleeves and thick bare arms (Constitution, both: no sleeve at all); the hands wrapped in cloth strips."""
    a = B['arm']
    for side, s in (('l', 1), ('r', -1)):
        r = biped.rest(side)
        sh, el, wr = Vector(r['shoulder']), Vector(r['elbow']), Vector(r['wrist'])
        if B['bare']:
            sk.attach(ell(f'delt_{side}', (sh.x - 0.05, sh.y + s * 0.15 * a, sh.z - 0.4), (1.3 * a, 1.25 * a, 1.35 * a),
                          M['skin']), f'shoulder_{side}')
            sk.attach(limb(f'upper_{side}', sh, el, 1.3 * a, 1.0 * a, M['skin']), f'shoulder_{side}')
            if not B['chest']:   # Constitution: the torn stub of the sleeve
                sk.attach(shell(f'stub_{side}', [(sh.z + 1.2, sh.x, sh.y, 1.45 * a, 1.45 * a),
                                                 (sh.z - 0.6, sh.x, sh.y + s * 0.05, 1.5 * a, 1.5 * a),
                                                 (sh.z - 2.2, sh.x, sh.y + s * 0.1, 1.45 * a, 1.45 * a)],
                                M['shirt'], segs=14, ragged=1.2, seed=11 if side == 'l' else 13), f'shoulder_{side}')
            sk.attach(ell(f'elbow_{side}', el, (0.95 * a,) * 3, M['skin']), f'elbow_{side}')
            sk.attach(limb(f'fore_{side}', el, wr, 0.95 * a, 0.62 * a, M['skin']), f'elbow_{side}')
        else:
            sk.attach(ell(f'delt_{side}', (sh.x - 0.05, sh.y + s * 0.1, sh.z - 0.3), (1.35 * a, 1.25 * a, 1.35 * a),
                          M['shirt']), f'shoulder_{side}')
            sk.attach(shell(f'cap_{side}', [(sh.z + 1.6, sh.x - 0.1, sh.y - s * 0.3, 0.25, 0.25),
                                            (sh.z + 1.15, sh.x - 0.05, sh.y - s * 0.2, 1.3 * a, 1.2 * a),
                                            (sh.z - 0.2, sh.x - 0.05, sh.y + s * 0.1, 1.6 * a, 1.5 * a),
                                            (sh.z - 1.5, sh.x - 0.05, sh.y + s * 0.2, 1.5 * a, 1.45 * a)],
                                M['linen'], segs=14, ragged=0.9, seed=17 if side == 'l' else 19), 'chest')
            sk.attach(limb(f'sleeve_{side}', sh, el, 1.25 * a, 1.1 * a, M['shirt']), f'shoulder_{side}')
            sk.attach(ell(f'cuff_{side}', (el.x, el.y, el.z + 0.2), (1.3 * a, 1.3 * a, 0.8), M['shirt']),
                      f'shoulder_{side}')
            sk.attach(limb(f'fore_{side}', el, wr, 0.72 * a, 0.55 * a, M['skin']), f'elbow_{side}')
        # Cloth strips round the wrist and the hand.
        sk.attach(limb(f'fore_wrap_{side}', lerp(el, wr, 0.55), wr, 0.7 * a + 0.05, 0.58 * a + 0.05, M['wrap']),
                  f'elbow_{side}')
        hs = 1.15 if B['bare'] else 1.0
        sk.attach(ell(f'hand_{side}', (wr.x + 0.05, wr.y, wr.z - HAND * a), (0.75 * hs * a, 0.55 * hs * a,
                                                                            0.95 * hs * a), M['wrap']),
                  f'wrist_{side}')


def head(sk, M, B, dress, eyes):
    """The neck, the thin face, the eyes (glowing in some looks), and on top the head wrap and the scarf, or the
    Disciple's hood and shawl."""
    k = B['k']
    na = max(1.0, B['arm'] * 0.9)
    sk.attach(limb('neck', (0.3, 0.0, 27.4), (0.5, 0.0, 30.4), 0.85 * na, 0.8 * na, M['skin']), 'neck')
    sk.attach(ell('head', (0.6, 0.0, 32.1), (2.1, 1.7, 2.35), M['skin'], segs=20, rings=12), 'head')
    sk.attach(ell('nose', (2.55, 0.0, 31.9), (0.5, 0.32, 0.6), M['skin'], segs=10, rings=6), 'head')
    if eyes:
        # The Disciple's eyes shine from the hood's shadow (C6-N-DS4): larger than an eye, as the glow is painted,
        # so they show as a bright spot in the hood at game size (smaller, they drop out of the pixel).
        e, ex, ey = ((0.5, 0.72, 0.5), 2.45, 0.74) if dress == 'hood' else ((0.22, 0.33, 0.21), 2.42, 0.62)
        for s in (1, -1):
            sk.attach(ell(f'eye_{s}', (ex, s * ey, 32.55), e, M['eyes'], segs=8, rings=5), 'head')
    if B['veins']:
        for s in (1, -1):
            sk.attach(limb(f'face_vein_{s}', (2.2, s * 1.05, 31.0), (2.35, s * 0.85, 32.6), 0.14, 0.12, M['vein'],
                           segs=6), 'head')
            sk.attach(limb(f'neck_vein_{s}', (0.75, s * 0.75 * na, 27.9), (1.05, s * 0.8 * na, 30.0), 0.15, 0.13,
                           M['vein'], segs=6), 'neck')
    if dress == 'wrap':
        if not B['tail']:
            # The head wrap, wound snugly: over the brow, round the back of the head to the nape, bulked on top.
            sk.attach(ell('wrap', (0.2, 0.0, 33.5), (2.4, 2.0, 1.7), M['team'], segs=20, rings=12), 'head')
            sk.attach(ell('wrap_back', (-0.5, 0.0, 32.4), (1.9, 1.85, 1.95), M['team']), 'head')
            sk.attach(ell('wrap_top', (0.0, 0.2, 34.4), (1.65, 1.5, 0.8), M['team']), 'head')
        else:
            # Metabolism (C3-P-RM): the wrap tied flat round the head, a bandana, knotted at the back.
            sk.attach(ell('wrap', (0.3, 0.0, 33.15), (2.3, 1.95, 1.45), M['team'], segs=20, rings=12), 'head')
            sk.attach(ell('wrap_back', (-0.6, 0.0, 32.6), (1.75, 1.8, 1.6), M['team']), 'head')
            sk.attach(ell('wrap_knot', (-1.75, -0.3, 33.2), (0.7, 0.8, 0.7), M['team'], segs=10, rings=6), 'head')
        if B['tail']:   # Metabolism: the wrap's loose end streams out behind
            # (wide enough to hold together at game size: a narrow strip breaks into dots)
            sk.attach(ribbon('wrap_tail', [(-1.5, -0.5, 33.4), (-3.6, -1.9, 33.9), (-5.8, -3.7, 33.9),
                                           (-7.8, -5.3, 33.3), (-9.0, -6.4, 32.6)], 1.4, 0.8, M['team'],
                             across=(-0.2, 0.25, 0.95), thin=0.65), 'head')   # thick enough not to break up edge-on
        # The scarf: a thick roll round the neck up to the chin, one end hanging down the chest. The same size on the
        # broad looks (their concepts don't enlarge it). Metabolism and Both (C3-P-RM, C5-N-MM17, C5-N-MB19): slimmer,
        # below the chin, so the gaunt face shows between it and the bandana.
        if B['tail']:
            sk.attach(ell('scarf', (0.35, 0.0, 27.9), (2.35, 2.7, 1.1), M['team']), 'chest')
            sk.attach(ell('scarf_top', (0.45, 0.0, 28.75), (1.8, 2.1, 0.7), M['team']), 'chest')
            end_w = (1.1, 0.85)
        else:
            sk.attach(ell('scarf', (0.4, 0.0, 28.0), (2.55, 2.9, 1.3), M['team']), 'chest')
            sk.attach(ell('scarf_top', (0.55, 0.0, 29.05), (2.0, 2.3, 0.9), M['team']), 'chest')
            end_w = (1.25, 0.9)
        front = 0.25 + 2.15 * k
        sk.attach(ribbon('scarf_end', [(2.2, 1.7 * k, 27.8), (front + 0.25, 2.05 * k, 25.6),
                                       (front + 0.3, 2.2 * k, 23.4)], *end_w, M['team']), 'chest')
    else:
        # The hood, rising to a soft peak, the face in its opening; the shawl over the shoulders and upper arms to
        # below the chest, its edge ragged (C2-P-RH1, C6-N-DS4).
        hk = max(1.0, k * 0.9)
        sk.attach(ell('hood', (-0.15, 0.0, 32.55), (2.75, 2.35 * hk, 2.8), M['team'], segs=20, rings=12), 'head')
        sk.attach(geo.tube('hood_peak', [p(-0.4, 0.0, 34.4), p(-0.95, 0.0, 35.4), p(-1.6, 0.0, 35.95)], s_(1.35),
                           s_(0.3), M['team'], segs=10), 'head')
        rim = [(2.4, -1.45, 30.5), (2.38, -1.85, 32.2), (2.28, -1.15, 33.85), (2.2, 0.0, 34.3), (2.28, 1.15, 33.85),
               (2.38, 1.85, 32.2), (2.4, 1.45, 30.5)]
        sk.attach(geo.tube('hood_rim', [p(q) for q in rim], s_(0.45), s_(0.45), M['team'], segs=8), 'head')
        w = max(0.95, k)
        if B['bare']:
            # Constitution and both (C7-P-DC11, C7-N-DB): a short capelet over the shoulders to the upper chest, the
            # crystals of the shoulders through its edge and the bare upper arms below it.
            rings = [(30.1, 0.15, 0.0, 2.2, 2.4), (29.0, 0.2, 0.0, 2.9 * w, 4.1 * w),
                     (27.8, 0.3, 0.0, 3.05 * w, 4.5 * w)]
            droop, token = -0.9, (0.25 + 2.15 * k + 0.15, 0.4, 25.9)    # on the bare chest, as the others'
        else:
            # (as painted: to the chest's middle in front, lower over the upper arms at the sides; the tunic, the
            # sash and the bag show below it)
            rings = [(30.1, 0.15, 0.0, 2.2, 2.4), (28.9, 0.2, 0.0, 2.95 * w, 4.45 * w),
                     (27.5, 0.3, 0.0, 3.15 * w, 5.0 * w), (26.0, 0.4, 0.0, 3.3 * w, 5.4 * w)]
            droop, token = -1.5, (0.4 + 3.3 * w + 0.1, 0.4, 25.9)
        sk.attach(shell('shawl', rings, M['team'], segs=28, ragged=1.2, droop=droop, seed=5), 'chest')
        # The token, larger than the others' (C6-N-DS4: a pendant), at the shawl's front edge or on the bare chest.
        sk.attach(shard('token', token, (0.12, 0.0, -1.0), 1.7, 0.95, M['crystal'], sides=5), 'chest')


CRYSTAL_SIZE = 1.2     # the plates' length and thickness, times the block-out's: as large as the concepts paint them


def crystals(sk, M, B):
    """Constitution: crystal plates grown through the skin of the shoulders, the arms and the upper back."""
    k, a = B['k'], B['arm']
    G = CRYSTAL_SIZE

    def shard(name, base, d, length, thick, mat, sides=6, spin=0.0):
        return globals()['shard'](name, base, d, length * G, thick * G, mat, sides=sides, spin=spin)

    for side, s in (('l', 1), ('r', -1)):
        r = biped.rest(side)
        sh, el, wr = Vector(r['shoulder']), Vector(r['elbow']), Vector(r['wrist'])
        # Spikes rising from the top of the shoulder.
        for i, (at, d, ln, th) in enumerate([((-0.1, 4.0, 28.4), (-0.15, 0.45, 1.0), 3.6, 1.35),
                                             ((-1.0, 3.2, 28.2), (-0.55, 0.3, 1.0), 2.7, 1.1),
                                             ((0.7, 4.7, 27.8), (0.35, 0.75, 0.75), 2.0, 0.95)]):
            sk.attach(shard(f'sh_shard{i}_{side}', (at[0], s * at[1] * (0.85 + 0.15 * k), at[2]),
                            (d[0], s * d[1], d[2]), ln, th, M['crystal'], spin=17 * i), 'chest')
        # Plates on the upper arm's outside, and on the forearm.
        out = 1.1 * a
        for i, (t, d, ln, th) in enumerate([(0.35, (0.2, 1.0, 0.35), 1.9, 1.15), (0.65, (-0.35, 1.0, 0.15), 1.5, 0.95)]):
            at = lerp(sh, el, t)
            sk.attach(shard(f'arm_shard{i}_{side}', (at[0], at[1] + s * (out - 0.3), at[2]), (d[0], s * d[1], d[2]),
                            ln, th, M['crystal'], spin=9 * i), f'shoulder_{side}')
        out = 0.75 * a
        for i, (t, d, ln, th) in enumerate([(0.25, (0.25, 1.0, 0.3), 1.8, 1.05), (0.55, (-0.3, 1.0, 0.1), 1.4, 0.9),
                                            (0.4, (0.9, 0.45, 0.2), 1.2, 0.8)]):
            at = lerp(el, wr, t)
            off = (out - 0.25) if i < 2 else 0.0
            dx = 0.55 * a if i == 2 else 0.0
            sk.attach(shard(f'fore_shard{i}_{side}', (at[0] + dx, at[1] + s * off, at[2]), (d[0], s * d[1], d[2]),
                            ln, th, M['crystal'], spin=23 * i), f'elbow_{side}')
    for i, (y, z, ln) in enumerate([(0.7, 26.6, 2.5), (-0.6, 25.0, 2.2), (0.3, 23.4, 1.8)]):
        sk.attach(shard(f'back_shard{i}', (0.25 - 2.0 * k, y, z), (-1.0, 0.25 * y, 0.55), ln, 1.15, M['crystal'],
                        spin=11 * i), 'chest')
    for i, (y, z, d) in enumerate([(-1.7, 25.9, (0.9, -0.4, 0.6)), (-2.4, 24.6, (0.8, -0.7, 0.2))]):
        sk.attach(shard(f'chest_shard{i}', (0.25 + 2.0 * k, y * k, z), d, 1.3, 0.85, M['crystal'], spin=5 * i),
                  'chest')


def veins(sk, M, B):
    """Metabolism: crystal in the blood, glowing veins down the arms (and the bare chest)."""
    a = B['arm']
    for side, s in (('l', 1), ('r', -1)):
        r = biped.rest(side)
        sh, el, wr = Vector(r['shoulder']), Vector(r['elbow']), Vector(r['wrist'])
        ro = (0.95 if B['bare'] else 0.72) * a
        for i, (ang, z0) in enumerate([(70, 0.0), (20, 0.15)]):
            c, sn = math.cos(math.radians(ang)), math.sin(math.radians(ang))
            o = Vector((ro * c * 0.9, s * ro * sn * 0.95, 0.0))
            a0, a1 = lerp(el, wr, 0.05 + z0), lerp(el, wr, 0.9)
            mid = Vector(lerp(a0, a1, 0.5)) + o * 1.02 + Vector((0.0, s * 0.12 * (i - 0.5), 0.0))
            sk.attach(geo.tube(f'vein{i}_{side}', [p(Vector(a0) + o), p(mid), p(Vector(a1) + o * 0.85)], s_(0.17),
                               s_(0.13), M['vein'], segs=6), f'elbow_{side}')
        if B['bare']:
            ru = 1.25 * a
            o = Vector((0.3 * ru, s * 0.95 * ru, 0.0))
            sk.attach(geo.tube(f'arm_vein_{side}', [p(Vector(lerp(sh, el, 0.25)) + o), p(Vector(lerp(sh, el, 0.6)) + o),
                                                   p(Vector(lerp(sh, el, 0.95)) + o * 0.85)], s_(0.17), s_(0.14),
                               M['vein'], segs=6), f'shoulder_{side}')
    if B['chest']:
        k = B['k']
        for s in (1, -1):
            sk.attach(geo.tube(f'chest_vein_{s}', [p(0.3 + 2.25 * k, s * 0.6, 27.0), p(0.3 + 2.35 * k, s * 1.4, 24.8),
                                                   p(0.2 + 2.1 * k, s * 1.0, 21.6)], s_(0.17), s_(0.14), M['vein'],
                               segs=6), 'chest')


def figure(sk, M, unit, look):
    B = BUILD[look]
    eyes = B['eyes'] or unit == 'disciple' or (look == 'constitution' and unit in ('militant', 'gunner'))
    legs(sk, M, B, unit, look)
    L = skirt(sk, M, B)
    sash(sk, M, L, end=12.8 if unit == 'disciple' else 9.8)
    torso(sk, M, B, token=unit != 'disciple')
    arms(sk, M, B)
    head(sk, M, B, 'hood' if unit == 'disciple' else 'wrap', eyes)
    if B['shards']:
        crystals(sk, M, B)
    if B['veins']:
        veins(sk, M, B)
    return L


# -- weapons and gear --

def frame(origin, x_axis, z_axis):
    """A 4x4 placing a weapon built along +X (top +Z) at `origin` (base su), its +X along `x_axis`, top toward
    `z_axis`."""
    X = Vector(x_axis).normalized()
    Z = Vector(z_axis)
    Z = (Z - Z.dot(X) * X).normalized()
    Y = Z.cross(X)
    m = Matrix((X, Y, Z)).transposed().to_4x4()
    m.translation = Vector(origin)
    return m


def place(objs, m):
    """Moves meshes built in a weapon's own frame (base su as Blender units) by `m` (base su)."""
    mb = m.copy()
    mb.translation = U.p(m.translation)
    for o in objs:
        if o.type == 'MESH':
            o.data.transform(mb)
        else:
            o.location = mb @ o.location
    return objs


def militant_rifle(M, m):
    """The Militant's cheap automatic rifle (C4-N-MI7): blackened steel and reddish varnished wood, a curved magazine,
    wire and cloth bindings, a rope sling. Built along +X, the origin at the top of the grip, then placed by `m`."""
    o = [
        geo.tube('rifle_stock', [p(-0.6, 0.0, 0.2), p(-3.0, 0.0, -0.15), p(-5.4, 0.0, -0.5)], s_(0.62), s_(0.95),
                 M['redwood'], segs=8, flat=0.5, up=(0.0, 0.0, 1.0)),
        box('rifle_butt', (-5.45, 0.0, -0.5), (0.35, 0.9, 1.95), M['steel'], bevel=0.1),
        box('rifle_receiver', (2.0, 0.0, 0.3), (5.6, 1.05, 1.5), M['steel'], bevel=0.25),
        box('rifle_cover', (2.0, 0.0, 1.0), (5.0, 0.95, 0.45), M['steel'], bevel=0.2),
        box('rifle_handguard', (6.4, 0.0, 0.3), (2.9, 1.2, 1.2), M['redwood'], bevel=0.35),
        box('rifle_gas_tube', (6.6, 0.0, 1.05), (3.2, 0.7, 0.55), M['redwood'], bevel=0.2),
        limb('rifle_barrel', (7.8, 0.0, 0.4), (11.0, 0.0, 0.4), 0.33, 0.3, M['steel'], segs=8),
        box('rifle_sight', (10.1, 0.0, 0.95), (0.35, 0.3, 0.9), M['steel']),
        limb('rifle_grip', (-0.1, 0.0, -0.35), (-0.75, 0.0, -2.35), 0.45, 0.42, M['redwood'], segs=8),
        geo.tube('rifle_mag', [p(2.7, 0.0, -0.3), p(2.95, 0.0, -1.7), p(3.6, 0.0, -3.0), p(4.5, 0.0, -4.0)],
                 s_(0.68), s_(0.62), M['steel'], segs=8, flat=0.6, up=(1.0, 0.0, 0.0)),
        limb('rifle_binding0', (5.55, 0.0, 0.35), (5.95, 0.0, 0.35), 0.75, 0.75, M['wrap'], segs=10),
        limb('rifle_binding1', (7.15, 0.0, 0.35), (7.5, 0.0, 0.35), 0.72, 0.72, M['wrap'], segs=10),
        geo.tube('rifle_sling', [p(-5.0, -0.1, -1.1), p(-2.6, -0.3, -3.4), p(1.5, -0.4, -4.6), p(5.0, -0.3, -3.2),
                                 p(7.2, -0.1, -0.6)], s_(0.24), s_(0.24), M['rope'], segs=6),
        geo.empty('muzzle', p(11.05, 0.0, 0.4)),
    ]
    return place(o, m)


def gunner_rifle(M, m):
    """The Gunner's heavy rifle (C4-N-GS): the one well-made object on the figure, dark oiled steel and dark wood, a
    big muzzle brake, a box magazine, a scope, a folded bipod; 23.6 su long. Built along +X, the origin at the top
    of the grip, then placed by `m`."""
    o = [
        box('rifle_butt_pad', (-5.7, 0.0, -0.15), (0.4, 1.25, 2.6), M['leather'], bevel=0.12),
        geo.tube('rifle_stock', [p(-5.5, 0.0, -0.2), p(-3.0, 0.0, 0.05), p(-0.6, 0.0, 0.35)], s_(1.25), s_(0.85),
                 M['oiled'], segs=8, flat=0.52, up=(0.0, 0.0, 1.0)),
        box('rifle_receiver', (2.2, 0.0, 0.45), (5.8, 1.35, 1.9), M['gunsteel'], bevel=0.25),
        limb('rifle_scope', (0.1, 0.0, 2.15), (4.1, 0.0, 2.15), 0.5, 0.5, M['gunsteel'], segs=10),
        limb('rifle_scope_eye', (-0.55, 0.0, 2.15), (0.15, 0.0, 2.15), 0.62, 0.55, M['gunsteel'], segs=10),
        limb('rifle_scope_bell', (4.05, 0.0, 2.15), (4.85, 0.0, 2.15), 0.55, 0.7, M['gunsteel'], segs=10),
        box('rifle_mount0', (1.0, 0.0, 1.55), (0.5, 0.6, 0.9), M['gunsteel']),
        box('rifle_mount1', (3.3, 0.0, 1.55), (0.5, 0.6, 0.9), M['gunsteel']),
        limb('rifle_grip', (-0.1, 0.0, -0.4), (-0.8, 0.0, -2.5), 0.5, 0.46, M['oiled'], segs=8),
        box('rifle_mag', (2.5, 0.0, -1.45), (1.8, 1.0, 2.3), M['gunsteel'], bevel=0.15),
        limb('rifle_handguard', (5.1, 0.0, 0.5), (8.6, 0.0, 0.5), 0.74, 0.72, M['gunsteel'], segs=10),
        limb('rifle_barrel', (8.6, 0.0, 0.5), (15.9, 0.0, 0.5), 0.45, 0.42, M['gunsteel'], segs=10),
        box('rifle_brake', (16.75, 0.0, 0.5), (1.9, 1.5, 1.3), M['gunsteel'], bevel=0.2),
        geo.empty('muzzle', p(17.7, 0.0, 0.5)),
    ]
    for s in (1, -1):
        o.append(limb(f'rifle_bipod{s}', (8.2, s * 0.42, -0.15), (13.6, s * 0.42, -0.15), 0.17, 0.15,
                      M['gunsteel'], segs=6))
    return place(o, m)


def bandolier(M, pts, k=1.0):
    """Big brass cartridges on a leather strap across the chest, from the left shoulder to the right hip."""
    objs = [ribbon('bandolier', pts, 1.3, 1.2, M['leather'], across=(0.0, 0.0, 1.0), thin=0.35)]
    lens = [(Vector(b) - Vector(a)).length for a, b in zip(pts, pts[1:])]
    total = sum(lens)
    for i, t in enumerate((0.14, 0.24, 0.34, 0.6, 0.7, 0.8)):
        d, j = t * total, 0
        while d > lens[j]:
            d -= lens[j]
            j += 1
        a, b = Vector(pts[j]), Vector(pts[j + 1])
        c = a + (b - a) * (d / lens[j]) + Vector((0.45, 0.0, 0.0))
        objs.append(limb(f'round{i}', c - Vector((0.0, 0.0, 0.8)), c + Vector((0.12, 0.0, 0.85)), 0.32, 0.22,
                         M['brass'], segs=8))
    return objs


def staff(sk, M, look):
    """The Disciple's staff (C6-N-DS's stick): plain wood, a raw crystal bound to its top with cloth strips and wire.
    Built at rest on the `staff` joint (the right hand's centre), standing straight: the hand holds it `grip` above
    its foot."""
    j = sk.rest['staff'] / U.k
    grip = {'base': 18.6, 'constitution': 19.6, 'metabolism': 15.2, 'both': 15.8}[look]
    foot = Vector((j.x, j.y, j.z - grip))
    top = foot + Vector((0.0, 0.0, 36.4))
    objs = [limb('staff', foot, top, 0.58, 0.5, M['wood'], segs=10)]
    for i, dz in enumerate((1.9, 1.0)):
        objs.append(limb(f'staff_binding{i}', top - Vector((0, 0, dz + 0.35)), top - Vector((0, 0, dz - 0.35)), 0.75,
                         0.72, M['wrap'], segs=10))
    objs.append(limb('staff_wire', top - Vector((0, 0, 0.35)), top + Vector((0, 0, 0.1)), 0.66, 0.66, M['steel'],
                     segs=10))
    for i, (d, ln, th) in enumerate([((0.0, 0.0, 1.0), 2.9, 1.25), ((0.45, 0.4, 0.8), 1.8, 0.85),
                                     ((-0.4, -0.45, 0.8), 1.6, 0.75), ((0.3, -0.45, 0.6), 1.2, 0.6)]):
        objs.append(shard(f'staff_crystal{i}', top - Vector((0.0, 0.0, 0.3)), d, ln, th, M['crystal'], spin=13 * i))
    for o in objs:
        sk.attach(o, 'staff')


def sand_bag(M, L):
    """The Disciple's one cloth bag of sand, hung from the sash at the front, right of the knot."""
    x, y, z = 0.25 + 2.85 * L, -1.35 * L, 16.4
    return [ell('bag', (x, y, z), (1.2, 1.05, 1.45), M['sack'], segs=12, rings=8),
            ell('bag_neck', (x + 0.05, y, z + 1.4), (0.5, 0.5, 0.42), M['sack'], segs=8, rings=5),
            limb('bag_cord', (x + 0.05, y, z + 1.6), (x - 0.15, y, 18.2), 0.16, 0.16, M['rope'], segs=6)]


# -- posing --

def trunk(sk, P, chest_turn):
    """The idle's pelvis, spine, chest, neck and head for a posture, and the legs to its stance."""
    sk.reset()
    sk.move('pelvis', (P['shift'], 0.0, -P['drop']))
    sk.turn('pelvis', (0, 0, 1), P['yaw'])
    sk.turn('spine', (0, 1, 0), P['lean'])
    for side in 'lr':
        ax, ay = P['ankles'][side]
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', (ax, ay, ANKLE_Z), P['knee'][side], (0, 1, 0))
        sk.set_world_rot(f'ankle_{side}', Matrix.Rotation(math.radians(P['toe'][side]), 3, 'Z').to_quaternion())
    sk.turn('chest', (0, 0, 1), P['chest_yaw'] - P['yaw'] + chest_turn)
    sk.turn('chest', (0, 1, 0), P['stoop'])
    sk.turn('neck', (0, 1, 0), P['neck'])
    sk.turn('head', (0, 0, 1), -0.8 * (P['chest_yaw'] + chest_turn))


def run_pose(sk, P, k, chest_turn, speed):
    """The run at frame k (0-7), the biped's (biped.run_legs) with the look's lowering, lean and track. Returns the
    hips' yaw."""
    R = P['run']
    sk.reset()
    f = speed / REF_SPEED
    yaw = -7.0 * f * math.cos(2 * math.pi * (k - 1.5) / STRIDE_FRAMES)
    sk.move('pelvis', (P['shift'], 0.0, -R['drop'] - DROP[k] * min(1.0, f)))
    sk.turn('pelvis', (0, 0, 1), yaw)
    sk.turn('spine', (0, 1, 0), R['lean'] + LEAN * min(1.0, f))
    sk.turn('chest', (0, 0, 1), chest_turn - 0.6 * yaw)
    sk.turn('chest', (0, 1, 0), P['stoop'])
    sk.turn('neck', (0, 1, 0), R['neck'])
    sk.turn('head', (0, 0, 1), -0.8 * chest_turn)
    for side, s, kk in (('r', -1, k), ('l', 1, (k + 4) % STRIDE_FRAMES)):
        x, lift, pitch = FOOT[kk]
        x, lift = x * f, lift * min(1.0, f) ** 0.5
        y = s * TRACK * R['track']
        target = (PELVIS[0] + P['shift'] + x, y, ANKLE_Z + lift)
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', target, (x + 12.0, y, 12.0 - R['drop']), (0, 1, 0))
        sk.set_world_rot(f'ankle_{side}', Matrix.Rotation(math.radians(pitch), 3, 'Y').to_quaternion())
    return yaw


def reach(sk, side, hand, pole, a):
    """The wrist's place (base su) that puts the hand's centre at `hand` in the current pose, the elbow toward
    `pole`: two passes of the arm's IK."""
    H = Vector(hand)
    E = sk.u.base(sk.world(f'shoulder_{side}'))
    w = H
    for _ in range(3):
        w = H - HAND * a * (H - E).normalized()
        sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', w, pole, (0, -1, 0))
        E = sk.u.base(sk.world(f'elbow_{side}'))
    return tuple(w), tuple(pole)


def pose_arms(sk, P, hold, carry=None, swing=None):
    """The hands: each held side's wrist to its place (with its elbow's pole), moved with the chest by `carry` (4x4,
    Blender units) in the run; a free hand hangs as the look's posture has it, and pumps against its leg in the run
    by `swing` (base su), as the biped's."""
    for side, s in (('r', -1), ('l', 1)):
        if side in hold:
            target, pole = hold[side]
        else:
            target, pole = P['hang'][side]
            if swing is not None:
                x, y, z = target
                d = swing if side == 'l' else -swing
                target = (x + 0.9 + d, y - s * 0.6, z + 3.2 + 0.25 * abs(d))
                pole = (pole[0], pole[1], pole[2] - 2.0)
        if carry is not None:
            target, pole = sk.u.base(carry @ sk.u.p(target)), sk.u.base(carry @ sk.u.p(pole))
        sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', target, pole, (0, -1, 0))


def skirts(sk):
    """The tunic's halves swing with the thighs, by SKIRT_FOLLOW of each thigh's turn from hanging straight."""
    qp = sk.world_rot('pelvis')
    for side in 'lr':
        d = qp.inverted() @ (sk.world(f'knee_{side}') - sk.world(f'hip_{side}'))
        q = Vector((0.0, 0.0, -1.0)).rotation_difference(d.normalized())
        sk.set_world_rot(f'skirt_{side}', qp @ Quaternion().slerp(q, SKIRT_FOLLOW))


def hang(sk, o, joint):
    """Hangs a mesh or an empty built at rest on a joint, keeping its place."""
    if o.type == 'MESH':
        return sk.attach(o, joint)
    loc = o.location.copy()
    o.parent = sk.obj[joint]
    o.location = loc - sk.rest[joint]
    return o


def animate(sk, look, setup=None, chest_turn=0.0, post=None, speed=144.0):
    """Keys the idle at frame 1 and the run at frames 2-9 (asset.toml). `setup(sk)`, called on the idle's trunk and
    legs, returns the hands' holds (per side, the hand's centre and the elbow's pole, base su; a side left out hangs
    free and pumps in the run), the run's holds where they differ (in the idle's frame, moved with the chest) and
    an `attach()` that hangs the gear placed on the idle pose. `post(sk, k)` poses extra joints after the arms (k
    None at the idle)."""
    P = POSTURE[look]
    a = BUILD[look]['arm']
    trunk(sk, P, chest_turn)
    holds, run_holds, attach = setup(sk) if setup else ({}, {}, None)
    hold = {side: reach(sk, side, H, pole, a) for side, (H, pole) in holds.items()}
    run_hold = dict(hold)
    for side, (H, pole) in (run_holds or {}).items():
        run_hold[side] = reach(sk, side, H, pole, a)
    pose_arms(sk, P, hold)
    skirts(sk)
    if post:
        post(sk, None)
    if attach:
        attach()
    sk.key(1)
    chest_idle = sk.obj['chest'].matrix_world.copy()
    f = speed / REF_SPEED
    for k in range(STRIDE_FRAMES):
        run_pose(sk, P, k, chest_turn, speed)
        sk.world_rot('chest')
        carry = sk.obj['chest'].matrix_world @ chest_idle.inverted()
        pose_arms(sk, P, run_hold, carry, 0.45 * FOOT[k][0] * f)
        skirts(sk)
        if post:
            post(sk, k)
        sk.key(2 + k)


# -- the units --

def militant_frame(look):
    """The Militant's rifle low at the hip, pointing forward (C4-N-MI7; the augmented looks C5-N-MC7, C5-N-MM17,
    C5-N-MB19): the grip by the right hip, the muzzle forward and a little down and in."""
    at = {'base': (2.5, -2.7, 20.2), 'constitution': (2.9, -3.5, 20.8), 'metabolism': (3.6, -2.6, 16.6),
          'both': (3.6, -3.4, 17.2)}[look]
    pitch = {'base': -8.0, 'constitution': -6.0, 'metabolism': -12.0, 'both': -11.0}[look]
    yaw = 10.0
    d = Vector((math.cos(math.radians(pitch)) * math.cos(math.radians(yaw)),
                math.cos(math.radians(pitch)) * math.sin(math.radians(yaw)), math.sin(math.radians(pitch))))
    return frame(at, d, (0.0, 0.0, 1.0))


def gunner_frame(sk, look):
    """The Gunner's rifle over the right shoulder (C4-N-GS; C5-N-GC, C5-N-GM, C5-N-GB2), on the idle pose: resting
    on top of the shoulder at its middle, the barrel back and up behind the head at 35 degrees, the stock in front,
    the right hand on the grip; the scope's side up and forward. The muzzle stands about 37 su high."""
    B = BUILD[look]
    el = math.radians(35.0)
    u = Vector((-math.cos(el), -0.03, math.sin(el)))
    top = Vector((math.sin(el), 0.0, math.cos(el)))
    S = sk.u.base(sk.world('shoulder_r'))
    lift = (-0.4 if B['bare'] else -0.3) + 1.35 * B['arm'] + 0.72     # the shoulder's top, the handguard's radius
    rest = S + sk.world_rot('chest') @ Vector((0.15, -0.1, lift))
    m = frame((0.0, 0.0, 0.0), u, top)
    m.translation = rest - m.to_3x3() @ Vector((6.1, 0.0, 0.5))   # the rifle's point 6.1 su ahead of the grip
    return m


def build(unit, look):
    """The model of `unit` in `look`: `Asset` with the one part `body`. Timeline frame 1 is the idle; frames 2 to 9
    the move (asset.toml)."""
    assert unit in UNITS and look in LOOKS, (unit, look)
    asset = geo.empty('Asset')
    body = geo.empty('body', parent=asset)
    M = materials(unit, look)
    sk = skeleton(body, unit, look)
    L = figure(sk, M, unit, look)
    B = BUILD[look]
    setup, chest_turn, post = None, 0.0, None

    if unit == 'militant':
        chest_turn = -20.0
        sk.attach(box('spare_mag', (0.4 + 2.75 * L, 2.1 * L, 19.6), (0.65, 1.0, 2.6), M['steel'], bevel=0.12,
                      rot=(0, -12, 0)), 'pelvis')

        def setup(sk_):
            m = militant_frame(look)
            grip = m @ Vector((-0.45, 0.0, -1.35))
            fore = m @ Vector((5.6, 0.0, -0.55))   # the handguard's rear half (the arms are short)
            holds = {'r': (tuple(grip), tuple(m.translation + Vector((-7.0, -6.0, 2.0)))),
                     'l': (tuple(fore), tuple(m.translation + Vector((1.0, 8.0, 0.0))))}

            def attach():
                for o in militant_rifle(M, m):
                    sk_.attach_posed(o, 'chest')
            return holds, {}, attach

    elif unit == 'gunner':
        k = B['k']
        front = 0.25 + 2.15 * k
        strap = [(-0.6, 3.1 * k, 29.0), (1.2, 2.7 * k, 27.8), (front + 0.3, 1.1 * k, 25.0),
                 (front + 0.2, -1.4 * k, 21.8), (1.6, -3.3 * k, 19.2)]
        for o in bandolier(M, strap, k):
            sk.attach(o, 'chest')

        def setup(sk_):
            m = gunner_frame(sk_, look)
            grip = m @ Vector((-0.45, 0.0, -1.35))
            holds = {'r': (tuple(grip), tuple(grip + Vector((-2.0, -6.0, -6.0))))}

            def attach():
                for o in gunner_rifle(M, m):
                    sk_.attach_posed(o, 'chest')
            return holds, {}, attach

    elif unit == 'disciple':
        staff(sk, M, look)
        for o in sand_bag(M, L):
            sk.attach(o, 'skirt_r')
        hand = {'base': (1.45, -6.5, 18.6), 'constitution': (1.4, -7.4, 19.6), 'metabolism': (3.6, -6.2, 15.2),
                'both': (3.6, -7.0, 15.8)}[look]
        tilt = {'base': (0.0, 0.0), 'constitution': (0.0, 0.0), 'metabolism': (-3.0, 4.0), 'both': (-3.0, 4.0)}[look]

        def setup(sk_):
            holds = {'r': (hand, (-6.0, -12.0, 20.0))}
            run_holds = {'r': ((hand[0] + 2.2, hand[1] + 1.4, hand[2] + 2.4), (-6.0, -12.0, 20.0))}
            return holds, run_holds, None

        def post(sk_, k):
            if k is None:   # standing on its foot, near upright
                q = Matrix.Rotation(math.radians(tilt[0]), 3, 'Y') @ Matrix.Rotation(math.radians(tilt[1]), 3, 'X')
            else:           # carried in the run, the top forward
                q = Matrix.Rotation(math.radians(24.0), 3, 'Y') @ Matrix.Rotation(math.radians(-6.0), 3, 'X')
            sk_.set_world_rot('staff', q.to_quaternion())

    animate(sk, look, setup, chest_turn, post, SPEED[unit])
    return asset
