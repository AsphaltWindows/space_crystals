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
skeleton in every look but for the shoulders, set wider in the broad looks (SHOULDER_OUT); the augmented looks change
the meshes, the posture and the stance. Front +X, the figure's left
+Y, places in base su.

Player colour (TeamColor): the head wrap and the scarf (the Disciple: the hood and the shawl), the sash, the patch on
one leg (as each concept paints it: `legs`). Fixed for every player and lighting nothing: the crystals (the token,
the augmented looks' clusters, the Disciple's staff) and the glowing eyes and veins, in the pale aqua the concepts paint the
crystals' placeholder cyan with (CRYSTAL_PAINTED; the crystals' look isn't chosen).

This module keeps its own posing (`trunk`, `run_pose`, `reach`, `pose_arms`, `skirts`, `animate`): the biped's, with a
posture per look (the stoop, Metabolism's crouch, Constitution's wide stance), hands placed by their centres, and the
tunic's skirt swinging with the thighs. The rest pose, the joints and the run's foot path are the biped's. The cloth's
brightness follows each concept (TONE, TONE_LOOK). Read at game size: the scarf keeps its size on the broad looks and
sits slimmer, below the chin, in Metabolism and Both (the gaunt face shows); the Disciple's eyes are modelled larger
than an eye, as the glow is painted, so they show as a bright spot in the hood; the Metabolism wrap's two streaming
ends are narrow ribbons, apart, thick enough to hold together edge-on. Read under this camera (53 degrees, steeper than
the paintings', which shows the top of the head large): the head wrap and the hood sit close round a small skull and
the face stands in front of them, long and large, so that the face and not the wrap is the head's main read; the
idle heads look up 8 degrees (POSTURE chin; the paintings glance down, more looks at the sky) and turn a little
toward the viewer (look); the hooded face is a shade lighter (skin_hood, beard_hood) so it reads in the hood's shade.
The crystals are sharp prisms, their faces darker and their edges glowing in their own aqua, not white, so that at
64 px they keep the painted aqua (crystal_material). The tunic is measured against the figure, not the frame: the
concept frames stand the painted figures about 2 native px higher than the model's ground point. In the run a free arm
swings back near straight, only to the hip: bent behind the body, the far arm reads as raised behind the head.
"""
import math
import random

import bmesh
import bpy
from mathutils import Euler, Matrix, Quaternion, Vector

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
                 tail=False, skin='#d0a88e', beard='#9a8a7e'),
    'constitution': dict(k=1.25, arm=1.5, legs=1.12, bare=True, chest=False, shards=True, veins=False, eyes=False,
                         tail=False, skin='#cca286', beard='#7a6a5e'),
    'metabolism': dict(k=0.9, arm=0.92, legs=0.88, bare=False, chest=False, shards=False, veins=True, eyes=True,
                       tail=True, skin='#ccaa94', beard='#9a8a7e'),
    'both': dict(k=1.2, arm=1.4, legs=1.0, bare=True, chest=True, shards=True, veins=True, eyes=True, tail=True,
                 skin='#d0ae98', beard='#8a7a6e'),
}

# The idle's posture per look (base su, degrees): the pelvis lowered (drop) and moved back (shift), its yaw (the left
# hip forward when negative), the spine's lean and the chest's stoop forward, the chest's net yaw, the neck's pitch
# (negative: the head back up), the head turned to the figure's right (look: the upright concepts look toward the
# viewer); the feet (ankle places, toes turned out, the knees' poles); the free hands' places
# and the elbows' poles. `run`: the run's lowering, lean, neck and the feet's track (times the biped's).
POSTURE = {
    'base': dict(drop=0.4, shift=0.0, yaw=-6.0, lean=2.0, stoop=6.0, chest_yaw=0.0, neck=-6.0, look=22.0, chin=8.0,
                 ankles={'l': (3.0, 2.9), 'r': (-2.8, -3.1)}, toe={'l': 10.0, 'r': -18.0},
                 knee={'l': (12.0, 3.5, 11.0), 'r': (8.0, -4.5, 11.0)},
                 hang={'l': ((1.0, 4.4, 17.2), (-8.0, 6.0, 22.0)), 'r': ((1.0, -4.4, 17.2), (-8.0, -6.0, 22.0))},
                 run=dict(drop=0.0, lean=0.0, neck=-8.0, track=1.0)),
    'constitution': dict(drop=0.7, shift=0.0, yaw=-4.0, lean=-1.0, stoop=0.0, chest_yaw=0.0, neck=0.0, look=16.0, chin=8.0,
                         ankles={'l': (2.3, 3.8), 'r': (-1.9, -4.0)}, toe={'l': 14.0, 'r': -20.0},
                         knee={'l': (12.0, 6.0, 11.0), 'r': (9.0, -7.0, 11.0)},
                         hang={'l': ((0.8, 6.5, 17.6), (-6.0, 10.0, 22.0)),
                               'r': ((0.8, -6.5, 17.6), (-6.0, -10.0, 22.0))},
                         run=dict(drop=0.3, lean=0.0, neck=-6.0, track=1.3)),
    'metabolism': dict(drop=5.0, shift=-0.6, yaw=-16.0, lean=12.0, stoop=7.0, chest_yaw=-12.0, neck=-18.0, chin=8.0,
                       ankles={'l': (4.6, 3.1), 'r': (-4.2, -6.4)}, toe={'l': 12.0, 'r': -38.0},
                       knee={'l': (16.0, 6.0, 11.0), 'r': (6.0, -14.0, 11.0)},
                       hang={'l': ((5.6, 7.4, 13.8), (-2.0, 12.0, 19.0)), 'r': ((5.8, -4.6, 11.0), (-2.0, -10.0, 18.0))},
                       run=dict(drop=2.8, lean=10.0, neck=-22.0, track=1.2)),
    'both': dict(drop=4.7, shift=-0.6, yaw=-16.0, lean=11.0, stoop=6.0, chest_yaw=-12.0, neck=-16.0, chin=8.0,
                 ankles={'l': (4.6, 3.6), 'r': (-4.2, -6.8)}, toe={'l': 12.0, 'r': -38.0},
                 knee={'l': (16.0, 7.0, 11.0), 'r': (6.0, -15.0, 11.0)},
                 hang={'l': ((5.4, 8.4, 14.2), (-2.0, 13.0, 19.0)), 'r': ((5.6, -5.8, 11.4), (-2.0, -11.0, 18.0))},
                 run=dict(drop=2.6, lean=9.0, neck=-20.0, track=1.35)),
}


def p(x, y=None, z=None):
    return U.p(x, y, z)


def s_(v):
    return U.s(v)


# -- materials --

def crystal_material(name='crystal', colour=CRYSTAL_PAINTED, glow=0.3):
    """A crystal that shines by itself but lights nothing (geo.light_material's rule): to camera rays a glossy,
    sunlit surface whose facets turned to the viewer stay darker and whose facets seen edge-on, along the shard's
    outline, glow in its own aqua, not paler (the painted shards' bright edges and darker faces, and at 64 px the
    painted aqua mass rather than pale specks), plus a faint glow of `glow` times its colour all over; to every other
    ray black (it lights nothing and casts a shadow like any surface). One hue for every player and look:
    `colour`."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    out = nt.nodes.new('ShaderNodeOutputMaterial')
    path = nt.nodes.new('ShaderNodeLightPath')
    dark = nt.nodes.new('ShaderNodeBsdfDiffuse')
    dark.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    bsdf = nt.nodes.new('ShaderNodeBsdfPrincipled')
    bsdf.inputs['Base Color'].default_value = geo.lin(toned(colour, 0.55))
    bsdf.inputs['Roughness'].default_value = 0.3
    bsdf.inputs['Specular IOR Level'].default_value = 0.12
    emit = nt.nodes.new('ShaderNodeEmission')
    emit.inputs['Color'].default_value = geo.lin(colour)
    # the facet's angle to the viewer (flat-shaded: one value per facet): facing 0, edge-on 1
    lw = nt.nodes.new('ShaderNodeLayerWeight')
    lw.inputs['Blend'].default_value = 0.5
    ramp = nt.nodes.new('ShaderNodeMapRange')
    ramp.inputs['From Min'].default_value = 0.25
    ramp.inputs['From Max'].default_value = 0.75
    ramp.inputs['To Min'].default_value = glow * 0.5
    ramp.inputs['To Max'].default_value = glow * 5.0
    nt.links.new(lw.outputs['Facing'], ramp.inputs['Value'])
    nt.links.new(ramp.outputs['Result'], emit.inputs['Strength'])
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
        'linen': geo.material('linen', toned('#bcac90', t), rough=0.95),  # the tunic, sun-bleached, dusty grey
        'shirt': geo.material('shirt', toned('#9a907e', t), rough=0.95),  # the loose shirt under it
        'torn': geo.material('torn', toned('#aaa498', t), rough=0.95),    # Constitution's torn shirt, grey
        'trousers': geo.material('trousers', '#52473a', rough=0.95),    # dusty dark brown
        'wrap': geo.material('wrap', '#8e8270', rough=0.95),            # the ankle and hand wraps
        'wrap2': geo.material('wrap2', '#4e463c', rough=0.95),          # the wraps' strip edges
        'leather': geo.material('leather', '#4a3527', rough=0.8),       # sandals, straps
        'skin': geo.material('skin', B['skin'], rough=0.7),
        'skin_hood': geo.material('skin_hood', toned(B['skin'], 1.14), rough=0.7),   # the face in the hood's shade
        'rip': geo.material('rip', '#2a2420', rough=0.95),              # the dark edge of a tear
        'sore': geo.material('sore', '#b87466', rough=0.6),             # the skin inflamed round the crystals
        'socket': geo.material('socket', '#4a3328', rough=0.8),         # the eye sockets in the brow's shade
        'hollow': geo.material('hollow', toned(B['skin'], 0.74), rough=0.8),   # the hollow cheeks in shade
        'beard': geo.material('beard', B['beard'], rough=0.95),         # the grey stubble
        'beard_hood': geo.material('beard_hood', toned(B['beard'], 1.2), rough=0.95),   # in the hood's shade
        'rope': geo.material('rope', '#7d6646', rough=0.9),
        'sack': geo.material('sack', '#9a8558', rough=0.95),
        'wood': geo.material('wood', '#6a4a2e', rough=0.75),            # the Disciple's staff
        'steel': geo.material('steel', '#3a3734', rough=0.5, metal=0.4),          # the Militant's blackened steel
        'redwood': geo.material('redwood', '#b0552a', rough=0.45),               # the Militant's varnished wood
        'gunsteel': geo.material('gunsteel', '#363a40', rough=0.35, metal=0.6),  # the Gunner's dark oiled steel
        'oiled': geo.material('oiled', '#4e3420', rough=0.45),                   # the Gunner's dark wood
        'brass': geo.material('brass', '#d4aa4c', rough=0.3, metal=0.7),
        'copper': geo.material('copper', '#a8603a', rough=0.35, metal=0.7),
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


def shell(name, rings, mat, arc=(0.0, 360.0), segs=24, ragged=0.0, droop=0.0, seed=1, folds=0.0, nfold=7):
    """A cloth shell through elliptical rings [(z, x, y, rx, ry), ...] (base su: height, centre, half-depth,
    half-width), top to bottom, over the angles `arc` (degrees about +Z from the front, +Y at 90): a skirt, a sleeve,
    a shawl. The last ring is the hem: raised by `droop` at the sides (|sin|), and frayed: every other point hangs
    up to `ragged` lower, at random (fixed by `seed`). `folds`: the cloth's vertical folds, their depth (a share of
    the radius) growing toward the hem."""
    rnd = random.Random(seed)
    ph = rnd.random() * 6.28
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
            f = 1.0 + folds * (j / max(1, len(rings) - 1)) * math.sin(nfold * a + ph)
            row.append(bm.verts.new(p(x + rx * f * math.cos(a), y + ry * f * math.sin(a), zz)))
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


def gem(name, base, d, length, thick, mat, sides=6, spin=0.0):
    """A raw crystal (C3-P-RC): a faceted prism from `base` along `d`, `thick` across, wider at its shoulder, ending
    in a long, sharp pyramid (base su)."""
    base, d = Vector(base), Vector(d).normalized()
    rot = d.to_track_quat('Z', 'Y').to_matrix()
    r = thick / 2
    bm = bmesh.new()

    def v(x, y, z):
        return bm.verts.new(p(base + rot @ Vector((x, y, z))))

    a = [2 * math.pi * i / sides + math.radians(spin) for i in range(sides)]
    r0 = [v(0.8 * r * math.cos(t), 0.8 * r * math.sin(t), 0.0) for t in a]
    r1 = [v(r * math.cos(t), r * math.sin(t), 0.56 * length) for t in a]
    tip = v(0.1 * r, 0.0, length)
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


def _rot(r):
    """Euler degrees (XYZ) or a matrix as a 3x3 matrix."""
    if r is None:
        return Matrix.Identity(3)
    if isinstance(r, Matrix):
        return r.to_3x3()
    return Euler([math.radians(a) for a in r]).to_matrix()


def ring(name, centre, rx, ry, r, mat, rot=None, flat=1.0, segs=28, tsegs=8, wobble=0.0, seed=0, lump=0.0):
    """A roll of cloth: a tube `r` thick round an ellipse of half-axes rx (along +X) and ry (+Y) about `centre`,
    its section `flat` times as tall as it is thick, turned by `rot` (Euler degrees) about the centre (base su): a
    turban's band, a scarf's roll, a cuff. `wobble` varies the thickness round the ring (bunched cloth), `lump`
    the ring's own radius."""
    rnd = random.Random(seed)
    R = _rot(rot)
    c = Vector(centre)
    bm = bmesh.new()
    rows = []
    ph = rnd.random() * 6.28
    for i in range(segs):
        u = 2 * math.pi * i / segs
        g = 1.0 + lump * math.sin(3 * u + ph)
        cu = Vector((rx * g * math.cos(u), ry * g * math.sin(u), 0.0))
        n = Vector((ry * math.cos(u), rx * math.sin(u), 0.0)).normalized()
        rr = r * (1.0 + wobble * math.sin(5 * u + 2 * ph) + 0.5 * wobble * (rnd.random() - 0.5))
        row = []
        for j in range(tsegs):
            v = 2 * math.pi * j / tsegs
            q = cu + rr * math.cos(v) * n + rr * flat * math.sin(v) * Vector((0.0, 0.0, 1.0))
            row.append(bm.verts.new(p(c + R @ q)))
        rows.append(row)
    for i in range(segs):
        a, b = rows[i], rows[(i + 1) % segs]
        for j in range(tsegs):
            j2 = (j + 1) % tsegs
            bm.faces.new((a[j], b[j], b[j2], a[j2]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return _obj(name, bm, mat)


def dome(name, centre, radii, mat, z0, slope=0.0, side=0.0, segs=24, rings=14, rot=None):
    """An ellipsoid (base su) cut flat below the plane z = z0 + slope * (x - cx) + side * |y|: a head wrap's crown,
    the cloth over a skull, its lower edge higher in front (slope > 0)."""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=1.0)
    c = Vector(centre)
    R = _rot(rot)
    for v in bm.verts:
        q = c + R @ Vector((v.co.x * radii[0], v.co.y * radii[1], v.co.z * radii[2]))
        zc = z0 + slope * (q.x - c.x) + side * abs(q.y)
        if q.z < zc:
            q.z = zc
        v.co = p(q)
    return _obj(name, bm, mat)


def strip(name, pts, w, mat, across, thick=0.3, fray=0.0, seed=0, steps=5):
    """A strip of cloth along a smooth curve through `pts` (base su): `w` wide (one value, or the two ends'), its
    width along `across` (one vector, or one per point: the cloth turning as it goes), `thick` thick; the far end
    cut in a frayed zigzag up to `fray` long."""
    rnd = random.Random(seed)
    P = geo._spline([Vector(q) for q in pts], steps)
    n = len(P)
    acr = [Vector(a) for a in across] if isinstance(across[0], (tuple, list, Vector)) else [Vector(across)] * len(pts)
    w0, w1 = (w, w) if not isinstance(w, (tuple, list)) else w
    seg_len = [0.0]
    for a, b in zip(P, P[1:]):
        seg_len.append(seg_len[-1] + (b - a).length)
    total = seg_len[-1]
    bm = bmesh.new()
    rows = []
    for i, q in enumerate(P):
        t = (P[min(i + 1, n - 1)] - P[max(i - 1, 0)]).normalized()
        f = i / (n - 1) * (len(acr) - 1)
        k0 = min(int(f), len(acr) - 2) if len(acr) > 1 else 0
        a = acr[k0].lerp(acr[min(k0 + 1, len(acr) - 1)], f - k0) if len(acr) > 1 else acr[0]
        a = (a - a.dot(t) * t).normalized()
        nn = t.cross(a)
        hw = 0.5 * (w0 + (w1 - w0) * seg_len[i] / total)
        row = []
        for sa, sn in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
            off = Vector((0.0, 0.0, 0.0))
            if i == n - 1 and fray:
                off = t * (fray * (0.3 + 0.7 * rnd.random()) * (1 if sa > 0 else 0.4))
            row.append(bm.verts.new(p(q + sa * hw * a + sn * 0.5 * thick * nn + off)))
        rows.append(row)
    for ra, rb in zip(rows, rows[1:]):
        for j in range(4):
            bm.faces.new((ra[j], rb[j], rb[(j + 1) % 4], ra[(j + 1) % 4]))
    bm.faces.new(list(reversed(rows[0])))
    bm.faces.new(rows[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return _obj(name, bm, mat, smooth=False)


def blob(name, at, radii, mat, rot=None, segs=14, rings=9, noise=0.0, seed=0):
    """An ellipsoid (base su) turned by `rot`, its surface pushed in and out by up to `noise` of its size: a muscle, a
    lump of cloth."""
    rnd = random.Random(seed)
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=1.0)
    R = _rot(rot)
    c = Vector(at)
    for v in bm.verts:
        g = 1.0 + noise * (rnd.random() - 0.5) * 2
        v.co = p(c + R @ Vector((v.co.x * radii[0] * g, v.co.y * radii[1] * g, v.co.z * radii[2] * g)))
    return _obj(name, bm, mat)


# -- the skeleton --

HAND = 0.85     # the hand's centre below the wrist, along the forearm (base su, times the arm's thickness)
SKIRT_FOLLOW = 0.45


# The broad looks' shoulders further out than the biped's (base su): Constitution's and Both's arms (1.5 and 1.4 times
# as thick) hang beside their broad chests, as painted, instead of half inside them.
SHOULDER_OUT = {'base': 0.0, 'constitution': 0.95, 'metabolism': 0.0, 'both': 0.8}


def rest(side, look):
    """A side's rest joints (base su), the biped's with the look's shoulders moved out."""
    r = dict(biped.rest(side))
    d = SHOULDER_OUT[look] * (1 if side == 'l' else -1)
    for j in ('shoulder', 'elbow', 'wrist'):
        x, y, z = r[j]
        r[j] = (x, y + d, z)
    return r


def skeleton(body, unit, look):
    """The biped's joints (the shoulders moved out for the broad looks), the tunic's two halves at the hips (they
    swing with the thighs), and the Disciple's staff at its right hand (turned on its own in the run)."""
    extra = [('skirt_l', (PELVIS[0], 1.8, PELVIS[2]), 'pelvis'), ('skirt_r', (PELVIS[0], -1.8, PELVIS[2]), 'pelvis'),
             ('sash', (PELVIS[0] + 2.6, 0.4, PELVIS[2]), 'pelvis')]
    if unit == 'disciple':
        x, y, z = biped.rest('r')['wrist']
        extra.append(('staff', (x + 0.05, y, z - HAND * BUILD[look]['arm']), 'wrist_r'))
    sk = biped.skeleton(body, U, extra=extra)
    for side, s in (('l', 1), ('r', -1)):
        d = U.p(0.0, s * SHOULDER_OUT[look], 0.0)
        o = sk.obj[f'shoulder_{side}']
        o.location = o.location + d
        sk.rest_loc[f'shoulder_{side}'] = o.location.copy()
        for j in (f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}') + (('staff',) if side == 'r' and unit ==
                                                                          'disciple' else ()):
            sk.rest[j] = sk.rest[j] + d
    return sk


# -- the body --

def legs(sk, M, B, unit, look):
    """Baggy trousers (C2-N-RE5): full at the thigh and the knee, the cloth ballooning over the shin and gathered
    above cloth wraps at the ankle, where it bunches in folds; bare feet in leather sandals; a rip at one knee, the
    player-colour patch sewn on the other shin."""
    L = B['legs']
    bunch = {}
    for side, s in (('l', 1), ('r', -1)):
        r = biped.rest(side)
        hip, knee, ankle = Vector(r['hip']), Vector(r['knee']), Vector(r['ankle'])
        y = hip.y * 1.04
        sk.attach(limb(f'thigh_{side}', (hip.x, y, hip.z + 0.6), (knee.x, y, knee.z + 0.3), 2.05 * L, 1.9 * L,
                       M['trousers']), f'hip_{side}')
        sk.attach(blob(f'knee_{side}', (knee.x + 0.15, y, knee.z - 0.1), (1.9 * L, 1.86 * L, 1.75 * L),
                       M['trousers'], noise=0.04, seed=7 + s), f'knee_{side}')
        sk.attach(limb(f'shin_{side}', (knee.x, y, knee.z), (ankle.x + 0.1, y, 6.0), 1.82 * L, 2.05 * L,
                       M['trousers']), f'knee_{side}')
        c = (ankle.x + 0.22, y + s * 0.08, 6.35)
        bunch[side] = (c, 2.25 * L, 2.2 * L, 2.35)
        sk.attach(blob(f'bunch_{side}', c, (2.25 * L, 2.2 * L, 2.35), M['trousers'], noise=0.05, seed=11 + s),
                  f'knee_{side}')
        for i, (dz, g) in enumerate(((-1.0, 0.93), (0.9, 0.98))):   # the folds
            sk.attach(ring(f'fold{i}_{side}', (c[0], c[1], c[2] + dz), 2.12 * L * g, 2.07 * L * g, 0.24, M['trousers'],
                           rot=(s * (6 - 5 * i), 8 - 6 * i, 0), flat=0.9, wobble=0.25, seed=13 + i + s),
                      f'knee_{side}')
        sk.attach(ring(f'gather_{side}', (ankle.x + 0.15, y, 4.35), 1.12, 1.1, 0.38, M['trousers'], wobble=0.2,
                       seed=3 + s), f'knee_{side}')
        # the ankle wrap: cloth strips from the gathered cuff to the foot
        wraps(sk, M, side, 1.0, Vector((ankle.x, y, 4.5)), Vector((ankle.x, y, 1.15)), 1.02, 0.86, f'knee_{side}',
              seed=31 + s)
        # The foot in a sandal: a leather sole, the bare foot and toes, straps over the toes and round the ankle.
        sk.attach(blob(f'sole_{side}', (ankle.x + 1.05, y, 0.2), (2.45, 1.05, 0.2), M['leather'], segs=16, rings=6),
                  f'ankle_{side}')
        sk.attach(blob(f'foot_{side}', (ankle.x + 1.05, y, 0.68), (1.85, 0.76, 0.48), M['skin'], segs=12, rings=8),
                  f'ankle_{side}')
        sk.attach(blob(f'toes_{side}', (ankle.x + 2.65, y, 0.52), (0.5, 0.72, 0.3), M['skin'], segs=10, rings=6),
                  f'ankle_{side}')
        for i, (dx, rr) in enumerate(((2.0, 0.82), (1.25, 0.84), (0.45, 0.86))):
            sk.attach(ring(f'strap{i}_{side}', (ankle.x + dx, y, 0.66), 0.4, rr, 0.22, M['leather'], segs=14,
                           tsegs=5, rot=(0, 14 - 18 * i, 0), flat=0.8), f'ankle_{side}')
        sk.attach(ring(f'strap_ankle_{side}', (ankle.x, y, 1.35), 0.95, 0.92, 0.16, M['leather'], segs=14, tsegs=5),
                  f'ankle_{side}')
    # The rip at one knee, bare skin in a dark tear; the patch on the other shin, front and outside: as each concept
    # paints them. The base Recruit's (C2-N-RE5) the rip left, the patch right, and so the armed units' and every
    # Metabolism and Both look's; mirrored in every Constitution concept (painted from C3-P-RC) and the base
    # Disciple's (C6-N-DS4).
    mirror = look == 'constitution' or (unit == 'disciple' and look == 'base')
    rip, pat = ('r', 'l') if mirror else ('l', 'r')
    kn = biped.rest(rip)['knee']
    sr = 1 if rip == 'l' else -1
    kx, ky = kn[0] + 0.15 + 2.0 * L * 0.94, kn[1] * 1.04 + sr * 0.5
    sk.attach(blob('rip_edge', (kx - 0.05, ky, kn[2] - 0.2), (0.3, 1.05, 0.95), M['rip'], rot=(0, 0, sr * 15)),
              f'knee_{rip}')
    sk.attach(blob('rip', (kx + 0.05, ky, kn[2] - 0.2), (0.2, 0.72, 0.62), M['skin'], rot=(0, 0, sr * 15)),
              f'knee_{rip}')
    sp = 1 if pat == 'l' else -1
    if mirror:   # on the left knee, at its front (C3-P-RC, C6-N-DS4)
        kp = biped.rest(pat)['knee']
        c, rx, ry, rz = (kp[0] + 0.15, kp[1] * 1.04, kp[2] - 0.1), 1.9 * L, 1.86 * L, 1.75 * L
        mid, zs, joint = -5.0, (11.0, 10.3, 9.6, 8.9), f'knee_{pat}'
    else:        # on the right shin, front and outside (C2-N-RE5)
        c, rx, ry, rz = bunch[pat]
        mid, zs = 40.0 * sp, (7.7, 7.0, 6.3, 5.6)
    rings = []
    for z in zs:
        f = math.sqrt(max(0.0, 1.0 - ((z - c[2]) / rz) ** 2)) * 1.1 + 0.05
        rings.append((z, c[0], c[1], rx * f, ry * f))
    sk.attach(shell('patch', rings, M['team'], arc=(mid - 21, mid + 21), segs=6, ragged=0.25, seed=17),
              f'knee_{pat}')


def skirt(sk, M, B):
    """The tunic below the sash: to mid-thigh, hanging nearly straight, its hem torn ragged (longer on the right,
    as painted), in two halves that swing with the thighs. Measured against the figure, not the frame: the concept
    frames stand the painted figures about 2 native px higher than the model's ground point."""
    L = max(B['legs'], B['k'] * 0.95)
    for side, arc, hem, rag, seed in (('l', (0.0, 180.0), 14.2, 1.3, 3), ('r', (180.0, 360.0), 13.7, 1.7, 7)):
        rings = [(19.4, 0.1, 0.0, 2.5 * L, 3.38 * L), (16.9, 0.12, 0.0, 2.64 * L, 3.58 * L),
                 (hem, 0.14, 0.0, 2.84 * L, 3.84 * L)]
        sk.attach(shell(f'skirt_{side}', rings, M['linen'], arc=arc, segs=14, ragged=rag, seed=seed, folds=0.05),
                  f'skirt_{side}')
    return L


def sash(sk, M, L, end=9.8):
    """The sash in player colour (C2-N-RE5): a wide cloth wound twice round the waist, knotted at the front, a long
    end hanging to the knee (to `end`, base su; the Disciple's to mid-thigh, as painted) and a short one."""
    sk.attach(shell('sash', [(20.2, 0.12, 0.0, 2.32 * L, 3.32 * L), (19.85, 0.12, 0.0, 2.52 * L, 3.52 * L),
                             (18.9, 0.12, 0.0, 2.58 * L, 3.58 * L), (17.95, 0.12, 0.0, 2.58 * L, 3.58 * L),
                             (17.45, 0.12, 0.0, 2.4 * L, 3.4 * L)], M['team'], segs=28, folds=0.02), 'pelvis')
    sk.attach(ring('sash_fold', (0.12, 0.0, 18.95), 2.6 * L, 3.6 * L, 0.16, M['team'], flat=0.8, wobble=0.1, seed=81,
                   rot=(0, -4, 0)), 'pelvis')
    fx = 0.12 + 2.58 * L + 0.25
    sk.attach(blob('sash_knot', (fx + 0.1, 0.45, 18.85), (0.72, 1.05, 0.88), M['team'], noise=0.08, seed=4),
              'pelvis')
    e = 18.4 - end
    sk.attach(strip('sash_end', [(fx + 0.1, 0.75, 18.4), (fx + 0.35, 0.9, 18.4 - 0.33 * e),
                                 (fx + 0.42, 1.0, 18.4 - 0.68 * e), (fx + 0.35, 1.1, end)], (1.85, 1.45), M['team'],
                    (0.0, 1.0, 0.1), thick=0.34, fray=1.0, seed=43), 'sash')
    sk.attach(strip('sash_end2', [(fx + 0.1, 0.1, 18.4), (fx + 0.3, -0.25, 16.6), (fx + 0.35, -0.55, 14.7)],
                    (1.5, 1.2), M['team'], (0.0, 1.0, -0.15), thick=0.3, fray=0.8, seed=44), 'sash')


def chest_front(k, z=25.9):
    """The chest's front surface (x, base su) at height z, for build k."""
    return 0.24 + 2.22 * k if z < 27.0 else 0.2 + 2.1 * k


def torso(sk, M, B, token=True):
    """The waist and the chest, sloping to narrow shoulders: the tunic over the shirt (unaugmented, Metabolism: the
    shirt shows in the neck's V), the torn shirt (Constitution: a deep V, the chest bare in it), or bare and muscled
    (both)."""
    k = B['k']
    upper = M['skin'] if B['chest'] else (M['torn'] if B['bare'] else M['linen'])
    sk.attach(box('seat', (-0.1, 0.0, 17.5), (4.6 * B['legs'], 6.6 * B['legs'], 4.4), M['trousers'], bevel=1.2,
                  segs=3), 'pelvis')
    sk.attach(shell('belly', [(24.0, 0.22, 0.0, 2.08 * k, 3.05 * k), (21.8, 0.17, 0.0, 2.06 * k, 3.0 * k),
                              (19.8, 0.12, 0.0, 2.12 * k, 3.1 * k), (17.9, 0.1, 0.0, 2.2 * k, 3.2 * k)], upper,
                    segs=24), 'spine')
    sh = 3.55 * k if not B['bare'] else 3.4 * k
    rings = [(28.85, 0.15, 0.0, 0.95, 1.15), (28.45, 0.15, 0.0, 1.55 * k, 2.3 * k), (27.75, 0.18, 0.0, 2.0 * k, sh),
             (26.6, 0.22, 0.0, 2.18 * k, 3.5 * k), (25.2, 0.25, 0.0, 2.25 * k, 3.4 * k),
             (23.6, 0.24, 0.0, 2.2 * k, 3.25 * k), (22.2, 0.2, 0.0, 2.1 * k, 3.1 * k)]
    sk.attach(shell('torso', rings, upper, segs=28), 'chest')
    f = chest_front(k)
    if B['chest']:      # bare: the chest's and the belly's muscles
        for s in (1, -1):
            sk.attach(blob(f'pec_{s}', (f - 0.35, s * 1.35 * k, 25.9), (0.7, 1.4 * k, 1.1), M['skin'],
                           rot=(s * 8, 0, 0)), 'chest')
            for i, z in enumerate((23.4, 22.1, 20.8)):
                sk.attach(ell(f'abs_{s}{i}', (0.17 + 2.06 * k - 0.12, s * 0.55 * k, z), (0.3, 0.5 * k, 0.55),
                              M['skin'], segs=10, rings=6), 'spine' if z < 23.0 else 'chest')
    else:
        # The V of the neck: the shirt under the tunic, or the bare chest in the torn shirt's deep V.
        v = M['skin'] if B['bare'] else M['shirt']
        sk.attach(blob('neck_v', (f - 0.24, 0.0, 26.9 if not B['bare'] else 26.0), (0.32, 0.8 * k if not B['bare'] else
                                                                                    1.0 * k, 1.35 if not B['bare'] else 2.4),
                       v, segs=12, rings=8), 'chest')
    if token:   # a crystal shard on a cord at the chest (the Disciple's hangs over its shawl: shawl())
        sk.attach(shard('token', (f + 0.2, 0.35, 25.9), (0.12, 0.0, -1.0), 1.3, 0.75, M['crystal'], sides=5),
                  'chest')
        sk.attach(geo.tube('token_cord', [p(f + 0.15, 0.4, 26.6), p(f - 0.2, 1.0, 27.6), p(0.9, 1.3, 28.3)],
                           s_(0.09), s_(0.09), M['leather'], segs=5), 'chest')


def hand(sk, M, side, a, wr, claws=False, big=1.0):
    """A hand wrapped in cloth strips, hanging from the wrist `wr` (the rest pose): the palm, the fingers a little
    curled, the thumb; Metabolism's (claws) long, spread fingers, clawed, the skin showing."""
    s = 1 if side == 'l' else -1
    g = a * big
    cx, cy, cz = wr.x + 0.05, wr.y, wr.z - HAND * a
    sk.attach(blob(f'palm_{side}', (cx, cy, cz + 0.12 * g), (0.6 * g, 0.4 * g, 0.66 * g), M['wrap'], seed=3),
              f'wrist_{side}')
    if not claws:
        sk.attach(blob(f'fingers_{side}', (cx + 0.12 * g, cy, cz - 0.62 * g), (0.52 * g, 0.36 * g, 0.48 * g), M['wrap'],
                       rot=(0, -22, 0), seed=5), f'wrist_{side}')
    else:
        for i, dx in enumerate((-0.42, -0.14, 0.14, 0.42)):
            b = Vector((cx + dx * g, cy - s * 0.05 * g, cz - 0.35 * g))
            m = b + Vector((0.12 * g + 0.1 * g * i, -s * 0.05 * g, -0.75 * g))
            t = m + Vector((0.45 * g, -s * 0.12 * g, -0.35 * g))
            sk.attach(geo.tube(f'claw{i}_{side}', [p(b), p(m), p(t)], s_(0.17 * g), s_(0.07 * g), M['skin'],
                               segs=6), f'wrist_{side}')
    th = Vector((cx + 0.5 * g, cy - s * 0.18 * g, cz + 0.05 * g))
    sk.attach(geo.tube(f'thumb_{side}', [p(th), p(th + Vector((0.3 * g, -s * 0.12 * g, -0.45 * g))),
                                         p(th + Vector((0.42 * g, -s * 0.2 * g, -0.85 * g)))], s_(0.2 * g),
                       s_(0.14 * g), M['wrap'] if not claws else M['skin'], segs=6), f'wrist_{side}')


def wraps(sk, M, side, a, a0, a1, r0, r1, joint, seed=0):
    """Cloth strips wound round the forearm from a0 to a1 (rest places, base su): the cloth, and the dark edges of
    the strips crossing it."""
    sk.attach(limb(f'fore_wrap_{side}', a0, a1, r0, r1, M['wrap']), joint)
    rnd = random.Random(seed)
    for i in range(3):
        t = (i + 0.6) / 3.4
        c = lerp(a0, a1, t)
        r = r0 + (r1 - r0) * t
        sk.attach(ring(f'strip{i}_{side}', c, r * 0.98, r * 0.98, 0.09, M['wrap2'], rot=(rnd.uniform(-16, 16),
                                                                                       rnd.uniform(-16, 16), 0),
                       segs=16, tsegs=5), joint)


def arms(sk, M, B, look, caps=True):
    """The arms. Unaugmented and Metabolism: the shirt's loose sleeves of grey-beige linen under the sleeveless
    tunic, rolled below the elbow (Metabolism: at the elbow, the forearms bare), the forearms and hands wrapped in
    cloth strips. Constitution and both: the arms bare and thick (Constitution: the torn shirt's ragged edge at the
    shoulder), the wrists and hands wrapped."""
    a = B['arm']
    claws = look in ('metabolism', 'both')
    for side, s in (('l', 1), ('r', -1)):
        r = rest(side, look)
        sh, el, wr = Vector(r['shoulder']), Vector(r['elbow']), Vector(r['wrist'])
        top = Vector((sh.x - 0.05, sh.y - s * 0.15, sh.z - 0.45))
        if not B['bare']:
            sk.attach(blob(f'shoulder_{side}', top, (0.98 * a, 0.96 * a, 0.9 * a), M['shirt']), f'shoulder_{side}')
            sk.attach(limb(f'sleeve_{side}', top, el, 1.06 * a, 1.0 * a, M['shirt']), f'shoulder_{side}')
            sk.attach(ell(f'elbow_{side}', el, (1.0 * a,) * 3, M['shirt']), f'elbow_{side}')
            t = 0.38 if look == 'base' else 0.08
            cuff = Vector(lerp(el, wr, t))
            if t > 0.1:
                sk.attach(limb(f'sleeve_low_{side}', el, cuff, 1.0 * a, 0.92 * a, M['shirt']), f'elbow_{side}')
            sk.attach(ring(f'cuff_{side}', cuff, 0.82 * a, 0.82 * a, 0.36 * a, M['shirt'], flat=1.1, wobble=0.15,
                           seed=17 if side == 'l' else 19), f'elbow_{side}')
            if look == 'base':
                wraps(sk, M, side, a, cuff, wr, 0.7 * a, 0.58 * a, f'elbow_{side}', seed=5 + s)
            else:       # Metabolism: the bare forearm, wrapped at the wrist
                sk.attach(limb(f'fore_{side}', cuff, wr, 0.72 * a, 0.55 * a, M['skin']), f'elbow_{side}')
                wraps(sk, M, side, a, Vector(lerp(el, wr, 0.68)), wr, 0.64 * a, 0.58 * a, f'elbow_{side}', seed=5 + s)
            # the tunic's ragged armhole round the sleeve's top
            # the tunic over the shoulder, sloping from the neck, its ragged armhole round the sleeve's top (under
            # the Disciple's shawl, only the armhole)
            hole = [(sh.z + 0.62, top.x - 0.05, top.y - s * 0.55, 0.62 * a, 0.7 * a),
                    (sh.z + 0.3, top.x, top.y - s * 0.22, 1.0 * a, 1.02 * a)] if caps else []
            hole += [(sh.z - 0.4, top.x, top.y, 1.12 * a, 1.1 * a), (sh.z - 1.1, top.x, top.y + s * 0.05, 1.14 * a, 1.12 * a)]
            sk.attach(shell(f'armhole_{side}', hole, M['linen'], segs=16, ragged=0.8, seed=21 if side == 'l' else 23),
                      f'shoulder_{side}')
            if caps:
                sk.attach(blob(f'shoulder_top_{side}', (top.x - 0.05, top.y - s * 0.45, sh.z + 0.5),
                               (0.66 * a, 0.74 * a, 0.28 * a), M['linen'], segs=12, rings=6), f'shoulder_{side}')
        else:
            sk.attach(blob(f'delt_{side}', (sh.x - 0.05, sh.y + s * 0.05 * a, sh.z - 0.95 * a),
                           (1.1 * a, 1.05 * a, 1.45 * a), M['skin']), f'shoulder_{side}')
            sk.attach(limb(f'upper_{side}', top, el, 1.1 * a, 0.88 * a, M['skin']), f'shoulder_{side}')
            sk.attach(blob(f'bicep_{side}', Vector(lerp(sh, el, 0.58)) + Vector((0.32 * a, 0.0, 0.0)),
                           (0.78 * a, 0.78 * a, 1.25 * a), M['skin']), f'shoulder_{side}')
            sk.attach(ell(f'elbow_{side}', el, (0.86 * a,) * 3, M['skin']), f'elbow_{side}')
            sk.attach(blob(f'fore_m_{side}', Vector(lerp(el, wr, 0.27)) + Vector((0.08 * a, s * 0.05 * a, 0.0)),
                           (0.9 * a, 0.86 * a, 1.35 * a), M['skin']), f'elbow_{side}')
            sk.attach(limb(f'fore_{side}', el, wr, 0.86 * a, 0.6 * a, M['skin']), f'elbow_{side}')
            wraps(sk, M, side, a, Vector(lerp(el, wr, 0.62)), wr, 0.68 * a, 0.62 * a, f'elbow_{side}', seed=5 + s)
            if not B['chest']:   # Constitution: the torn shirt's ragged edge over the shoulder
                sk.attach(shell(f'stub_{side}', [(sh.z + 0.75, top.x, top.y - s * 0.25, 1.05 * a, 1.0 * a),
                                                 (sh.z - 0.2, top.x, top.y, 1.22 * a, 1.18 * a),
                                                 (sh.z - 0.95, top.x, top.y + s * 0.05, 1.22 * a, 1.18 * a)],
                                M['torn'], segs=16, ragged=1.0, seed=11 if side == 'l' else 13), f'shoulder_{side}')
        hand(sk, M, side, a, wr, claws=claws, big=1.12 if B['bare'] else (1.15 if claws else 1.0))


def face(sk, M, B, look, glow, hooded=False):
    """The head under the wrap or the hood: the skull and a gaunt old man's face, large for the head as the concepts
    paint it (C2-N-RE5) and set high, right under the wrap's edge: the brow ridge over deep-set eyes (dark sockets),
    a long nose, high cheekbones over hollow cheeks, a drooping moustache, the jaw and chin shaded by a grey stubble;
    the neck. Constitution and both: a heavier brow and jaw. Glowing eyes in the sockets for the looks that have
    them."""
    broad = B['k'] >= 1.2
    sm = M['skin_hood'] if hooded else M['skin']
    jw = 1.36 if broad else 1.24           # the jaw's half-width
    na = max(1.0, B['arm'] * 0.85)
    sk.attach(limb('neck', (0.25, 0.0, 27.2), (0.55, 0.0, 30.5), 0.85 * na, 0.78 * na, M['skin']), 'neck')
    # the skull small and set back, under the wrap; the face in front of it, long, its features large
    sk.attach(ell('skull', (0.2, 0.0, 32.35), (1.64, 1.53, 1.72), sm, segs=20, rings=12), 'head')
    sk.attach(ell('jaw', (1.0, 0.0, 30.75), (1.55, jw, 1.62), sm, segs=18, rings=10), 'head')
    sk.attach(ell('brow', (2.08, 0.0, 32.45), (0.4, 1.32 if broad else 1.24, 0.28 if broad else 0.26), sm,
                  segs=12, rings=6), 'head')
    sk.attach(blob('nose', (2.55, 0.0, 31.62), (0.34, 0.25, 0.78), sm, rot=(0, -16, 0), segs=10, rings=6),
              'head')
    for s in (1, -1):
        sk.attach(ell(f'socket_{s}', (2.0, s * 0.6, 32.05), (0.3, 0.46, 0.32), M['socket'], segs=10, rings=6), 'head')
        sk.attach(ell(f'cheek_{s}', (1.98, s * 1.02, 31.58), (0.5, 0.45, 0.42), sm, segs=10, rings=6), 'head')
        # the hollow under the cheekbone, in shade
        sk.attach(ell(f'hollow_{s}', (1.95, s * 0.9, 30.8), (0.22, 0.34, 0.4), M['hollow'], segs=10, rings=6),
                  'head')
    # the stubble: a grey-brown shade over the jaw, the chin and the upper lip; the moustache's ends drooping
    bm_ = M['beard_hood'] if hooded else M['beard']
    sk.attach(ell('beard', (1.12, 0.0, 30.1), (1.55, jw + 0.06, 1.05), bm_, segs=18, rings=10), 'head')
    sk.attach(ell('chin', (2.12, 0.0, 29.62), (0.44, 0.56, 0.45), bm_, segs=10, rings=6), 'head')
    sk.attach(ell('moustache', (2.46, 0.0, 30.9), (0.24, 0.68, 0.19), bm_, segs=10, rings=5), 'head')
    for s in (1, -1):
        sk.attach(ell(f'moustache_{s}', (2.28, s * 0.68, 30.6), (0.2, 0.2, 0.34), bm_, segs=8, rings=5), 'head')
    if glow:
        e = (0.2, 0.42, 0.21) if hooded else (0.16, 0.34, 0.17)
        for s in (1, -1):
            sk.attach(ell(f'eye_{s}', (2.24, s * 0.6, 32.05), e, M['eyes'], segs=8, rings=5), 'head')
    if B['veins']:
        for s in (1, -1):
            sk.attach(geo.tube(f'face_vein_{s}', [p(2.2, s * 1.0, 31.7), p(2.3, s * 1.1, 31.1),
                                                   p(2.12, s * 1.2, 30.5)], s_(0.11), s_(0.09), M['vein'], segs=6),
                      'head')
            sk.attach(geo.tube(f'neck_vein_{s}', [p(0.7, s * 0.72, 27.6), p(0.95, s * 0.78, 28.8),
                                                   p(1.0, s * 0.72, 30.0)], s_(0.13), s_(0.11), M['vein'], segs=6),
                      'neck')


def on_dome(centre, radii, o, d):
    """Where the ray from `centre` + o along d leaves the ellipsoid of `radii` about `centre` (base su), and the
    surface's normal there."""
    A = sum((d[i] / radii[i]) ** 2 for i in range(3))
    b = 2 * sum(o[i] * d[i] / radii[i] ** 2 for i in range(3))
    c = sum((o[i] / radii[i]) ** 2 for i in range(3)) - 1.0
    t = (-b + math.sqrt(max(0.0, b * b - 4 * A * c))) / (2 * A)
    q = o + t * d
    n = Vector((q.x / radii[0] ** 2, q.y / radii[1] ** 2, q.z / radii[2] ** 2)).normalized()
    return Vector(centre) + q, n


def fold(name, centre, radii, rot, lift, r, mat, cut, out=0.04, flat=0.6, segs=40, wobble=0.0, seed=0):
    """A fold of cloth lying on an ellipsoid (base su; a head wrap's crown): a flat roll `r` wide round the curve
    where a plane meets the surface, the plane through the centre turned by `rot` (Euler degrees) and moved `lift`
    along its normal; held `out` off the surface and above the crown's cut edge (`cut(x)`, its height)."""
    rnd = random.Random(seed)
    R = _rot(rot)
    o = R @ Vector((0.0, 0.0, lift))
    pts, nrm = [], []
    for i in range(segs):
        u = 2 * math.pi * i / segs
        q, n = on_dome(centre, radii, o, R @ Vector((math.cos(u), math.sin(u), 0.0)))
        q = q + n * out
        q.z = max(q.z, cut(q.x) + 0.5 * r)
        pts.append(q)
        nrm.append(n)
    ph = rnd.random() * 6.28
    bm = bmesh.new()
    rows = []
    for i, (q, n) in enumerate(zip(pts, nrm)):
        t = (pts[(i + 1) % segs] - pts[i - 1]).normalized()
        nn = (n - n.dot(t) * t).normalized()
        bn = t.cross(nn)
        rr = r * (1.0 + wobble * math.sin(5 * 2 * math.pi * i / segs + ph))
        rows.append([bm.verts.new(p(q + rr * (flat * math.cos(v) * nn + math.sin(v) * bn)))
                     for v in (2 * math.pi * j / 6 for j in range(6))])
    for i in range(segs):
        ra, rb = rows[i], rows[(i + 1) % segs]
        for j in range(6):
            bm.faces.new((ra[j], rb[j], rb[(j + 1) % 6], ra[(j + 1) % 6]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return _obj(name, bm, mat)


# The head wrap's crown: an ellipsoid a little larger than the skull (face()), cut along the brow in front, over the
# ears at the sides and low at the back (base su: centre, radii, the cut's height at the centre and its slope).
CROWN = ((0.2, 0.0, 32.4), (1.82, 1.74, 1.85), 31.85, 0.42)


def turban(sk, M):
    """The head wrap wound snugly round the head (C2-N-RE5): a cap of cloth following the skull, from the brow and
    over the ears to the rounded crown, the folds of its windings crossing on the forehead and lying flat; the tied
    end tucked in at the left side."""
    c, R, z0, slope = CROWN
    sk.attach(dome('wrap', c, R, M['team'], z0=z0, slope=slope), 'head')

    def cut(x):
        return z0 + slope * (x - c[0])
    for i, (rot, lift, r) in enumerate((((14, -8, 0), 0.22, 0.17), ((-16, -14, 0), 0.75, 0.16),
                                        ((8, 10, 0), 1.3, 0.14))):
        sk.attach(fold(f'wrap_fold{i}', c, R, rot, lift, r, M['team'], cut, wobble=0.2, seed=31 + i), 'head')
    sk.attach(blob('wrap_tuck', (-0.55, 1.62, 33.2), (0.55, 0.3, 0.42), M['team'], rot=(15, 0, 20), seed=3), 'head')


def bandana(sk, M):
    """Metabolism and both (C3-P-RM, C3-P-RB2): the wrap tied flat and tight round the head, a bandana from the brow
    over the skull, knotted at the back, its two loose ends streaming back as two narrow ribbons, apart."""
    c, R, z0, slope = (0.2, 0.0, 32.4), (1.8, 1.7, 1.82), 31.8, 0.42
    sk.attach(dome('wrap', c, R, M['team'], z0=z0, slope=slope), 'head')

    def cut(x):
        return z0 + slope * (x - c[0])
    th = math.atan(slope)
    sk.attach(fold('wrap_edge', c, R, (0, -math.degrees(th), 0), (z0 - c[2]) * math.cos(th), 0.15, M['team'], cut,
                   wobble=0.1, seed=51), 'head')
    sk.attach(blob('wrap_knot', (-1.72, -0.1, 32.5), (0.48, 0.58, 0.5), M['team'], seed=5), 'head')
    # The ends: from the knot back and to the figure's right (so that, seen facing south-east, they stream to the
    # left of the picture as painted), waving; one rising and one falling, so that they part as they go.
    d = Vector((-0.74, -0.56, -0.42)).normalized()
    wv = Vector((-0.56, 0.8, 0.0))
    for i, (dy, dz, w, ln, rise) in enumerate(((0.25, 0.3, 0.62, 11.0, 1.1), (-0.3, -0.3, 0.52, 8.5, -1.3))):
        pts, acr = [], []
        for j in range(7):
            t = j / 6
            q = Vector((-1.85, -0.1 + dy, 32.55 + dz)) + d * (ln * t) + Vector((0.0, 0.0, rise * t))
            q += Vector((0.0, 0.0, 0.5 * math.sin(2.4 * math.pi * t + 1.1 * i) * t)) + wv * (0.35 * math.sin(
                1.9 * math.pi * t + 0.7 + i) * t)
            pts.append(tuple(q))
            a = math.radians(15 + 60 * t + 25 * i * t)     # the cloth turning a little as it streams
            acr.append(tuple(Vector((0.0, 0.0, 1.0)) * math.cos(a) + wv * math.sin(a)))
        sk.attach(strip(f'wrap_tail{i}', pts, (w, w * 0.7), M['team'], acr, thick=0.28, fray=0.7, seed=61 + i),
                  'head')


def scarf(sk, M, B, slim):
    """The scarf (player colour): soft, thin folds wound loosely round the neck up under the jaw, the lowest draped
    over the top of the chest, one long end hanging down the chest on the left to the sash. Metabolism and both
    (C3-P-RM, C5-N-MM17, C5-N-MB19): slimmer, below the chin."""
    k = B['k']
    if slim:
        rolls = [((0.25, 0.0, 27.7), 1.55, 1.85 + 0.3 * (k - 0.85), 0.36, (0, 10, 0)),
                 ((0.3, 0.0, 28.22), 1.3, 1.52, 0.31, (0, 8, 0)), ((0.22, 0.0, 28.7), 1.15, 1.3, 0.27, (0, 16, 0)),
                 ((0.1, 0.0, 29.1), 1.05, 1.18, 0.24, (0, 26, 0))]
        w = (1.0, 0.8)
    else:
        rolls = [((0.25, 0.0, 27.6), 1.85, 2.3 + 0.3 * (k - 0.9), 0.46, (0, 9, 0)),
                 ((0.32, 0.0, 28.25), 1.55, 1.9, 0.4, (0, 8, 0)), ((0.28, 0.0, 28.85), 1.32, 1.58, 0.35, (0, 14, 0)),
                 ((0.15, 0.0, 29.35), 1.15, 1.36, 0.3, (0, 26, 0))]
        w = (1.4, 1.1)
    for i, (c, rx, ry, r, rot) in enumerate(rolls):
        sk.attach(ring(f'scarf{i}', c, rx, ry, r, M['team'], rot=rot, flat=0.8, wobble=0.22, lump=0.04, seed=71 + i),
                  'chest')
    front = 0.25 + 2.15 * k
    y0 = 1.75 + 0.2 * (k - 0.9)
    pts = [(1.0, y0 + 0.2, 28.2), (front + 0.4, y0 + 0.1, 26.7), (front + 0.5, y0, 24.6), (front + 0.42, y0 - 0.1, 22.4),
           (front + 0.5, y0 - 0.15, 20.7)]
    sk.attach(strip('scarf_end', pts, w, M['team'], (0.0, 1.0, 0.0), thick=0.34, fray=0.9, seed=41), 'chest')


def _table(tab, z):
    """Linear interpolation in a table of rows (z, values...) sorted by z downward; held at its ends."""
    if z >= tab[0][0]:
        return list(tab[0][1:])
    for u, v in zip(tab, tab[1:]):
        if v[0] <= z <= u[0]:
            t = (u[0] - z) / (u[0] - v[0])
            return [a + (b - a) * t for a, b in zip(u[1:], v[1:])]
    return list(tab[-1][1:])


# The Disciple's hood (base su): its outer surface, rings (z, x, rx, ry) from the peak down to the shoulders, close
# round the skull (face(): about a third of a su of cloth and air over it) but for the soft peak at the back; and
# its opening, the half-width (degrees from the front) by height: closed above the brow, wide round the face, open
# below onto the chest.
HOOD = [(34.55, -0.75, 0.2, 0.2), (34.45, -0.6, 0.6, 0.55), (34.25, -0.4, 1.0, 0.88), (33.9, -0.12, 1.3, 1.12),
        (33.4, -0.02, 1.66, 1.46), (32.7, 0.05, 1.95, 1.78), (31.9, 0.1, 2.05, 1.88), (31.05, 0.08, 2.18, 2.02),
        (30.3, 0.08, 2.42, 2.44), (29.65, 0.08, 2.7, 3.15), (29.0, 0.12, 2.92, 4.05)]
HOOD_OPEN = [(33.12, 0.0), (33.0, 40.0), (32.8, 56.0), (32.3, 64.0), (31.5, 68.0), (30.7, 74.0), (30.0, 86.0),
             (29.3, 100.0), (29.0, 106.0)]


def hood(sk, M, B):
    """The Disciple's hood (C2-P-RH1, C6-N-DS4): soft cloth draped over the head, close round the skull and rising to
    a soft peak at the back, its wide opening framing the whole face (its edge over the brow; the lit face and the
    glowing eyes plainly visible); below the face it falls open onto the shoulders, over the shawl, in folds."""
    zs = [34.55 - 0.15 * i for i in range(38)]         # 34.55 to 29.0
    n = 44
    rnd = random.Random(9)
    bm = bmesh.new()
    rows, edges = [], []
    for j, z in enumerate(zs):
        x, rx, ry = _table(HOOD, z)
        e = _table(HOOD_OPEN, z)[0] if z <= HOOD_OPEN[0][0] else 0.0
        edges.append(e)
        g = 0.015 + 0.09 * max(0.0, (31.5 - z) / 2.5)      # the folds, deeper as the cloth falls
        row = []
        for i in range(n + 1):
            a = math.radians(e + (360.0 - 2 * e) * i / n)
            f = 1.0 + g * math.sin(7 * a + 0.35 * j) + 0.01 * rnd.random()
            row.append(bm.verts.new(p(x + rx * f * math.cos(a), ry * f * math.sin(a), z)))
        rows.append(row)
    for ra, rb in zip(rows, rows[1:]):
        for i in range(n):
            bm.faces.new((ra[i], rb[i], rb[i + 1], ra[i + 1]))
    top = bm.verts.new(p(-0.88, 0.0, 34.62))
    for i in range(n):
        bm.faces.new((rows[0][i], rows[0][i + 1], top))
    # the closed rings' two ends meet at the front: one seam vertex
    bmesh.ops.remove_doubles(bm, verts=[r[0] for r, e in zip(rows, edges) if e == 0.0] +
                             [r[n] for r, e in zip(rows, edges) if e == 0.0], dist=1e-5)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    rim = [tuple(v.co) for v in reversed([r[0] for r, e in zip(rows, edges) if e > 0.0])]
    last = max(j for j, e in enumerate(edges) if e == 0.0)
    rim.append(tuple(rows[last][0].co if rows[last][0].is_valid else rows[last][n].co))
    rim += [tuple(r[n].co) for r, e in zip(rows, edges) if e > 0.0]
    sk.attach(_obj('hood', bm, M['team']), 'head')
    # The opening's rim: the cloth's thick edge round the face.
    sk.attach(geo.tube('hood_rim', [Vector(q) for q in rim[::2] + [rim[-1]]], s_(0.17), s_(0.17), M['team'], segs=8,
                       steps=2), 'head')


def shawl(sk, M, B, unit, look):
    """The Disciple's shawl (player colour) over the shoulders and upper arms to below the chest, its edge ragged and
    folded; long in every look (in Constitution and both, C7-P-DC11 and C7-N-DB, to below the chest too, the crystals
    of the shoulders and upper arms through it). The token, larger than the others' (C6-N-DS4: a
    pendant), at the shawl's front edge."""
    k = B['k']
    w = max(0.95, k)
    if B['bare']:
        rings = [(29.4, 0.15, 0.0, 2.6, 3.4), (28.6, 0.2, 0.0, 2.9 * w, 4.1 * w), (27.7, 0.3, 0.0, 3.0 * w, 4.45 * w),
                 (26.4, 0.34, 0.0, 3.02 * w, 4.7 * w), (25.0, 0.36, 0.0, 3.05 * w, 4.85 * w)]
        droop, token = -0.6, (0.36 + 3.05 * w + 0.12, 0.4, 25.4)
    else:
        rings = [(29.4, 0.15, 0.0, 2.6, 3.4), (28.6, 0.2, 0.0, 2.85 * w, 4.6 * w), (27.5, 0.28, 0.0, 2.9 * w, 5.3 * w),
                 (26.2, 0.32, 0.0, 2.92 * w, 5.65 * w), (24.7, 0.34, 0.0, 2.95 * w, 5.8 * w)]
        droop, token = -0.9, (0.34 + 2.95 * w + 0.12, 0.4, 25.4)
    sk.attach(shell('shawl', rings, M['team'], segs=32, ragged=1.3, droop=droop, seed=5, folds=0.07), 'chest')
    sk.attach(shard('token', token, (0.12, 0.0, -1.0), 1.7, 0.95, M['crystal'], sides=5), 'chest')


def head(sk, M, B, unit, look, eyes):
    """The face, and on it the head wrap and the scarf, or the Disciple's hood and shawl."""
    hooded = unit == 'disciple'
    face(sk, M, B, look, eyes, hooded)
    if hooded:
        hood(sk, M, B)
        shawl(sk, M, B, unit, look)
        return
    if B['tail']:
        bandana(sk, M)
    else:
        turban(sk, M)
    scarf(sk, M, B, slim=B['tail'])


def cluster(sk, M, name, base, normal, joint, n=5, size=2.6, spread=34.0, seed=0, sore=True, dense=False):
    """A cluster of crystals grown out of the skin at `base` (base su, rest pose): `n` faceted shards of mixed sizes,
    one large and the rest smaller, pointing along `normal` and fanned out by up to `spread` degrees, their roots
    sunk in the skin; round them the skin inflamed (C3-P-RC)."""
    rnd = random.Random(seed)
    nrm = Vector(normal).normalized()
    t1 = nrm.orthogonal().normalized()
    t2 = nrm.cross(t1)
    base = Vector(base)
    for i in range(n):
        big = i == 0
        ln = size * (1.0 if big else (rnd.uniform(0.5, 0.85) if dense else rnd.uniform(0.4, 0.75)))
        th = ln * (rnd.uniform(0.36, 0.43) if dense else rnd.uniform(0.32, 0.39))
        a = 2 * math.pi * i / max(1, n - 1) + rnd.uniform(-0.5, 0.5)
        rr = 0.0 if big else size * (rnd.uniform(0.16, 0.3) if dense else rnd.uniform(0.22, 0.4))
        side = math.cos(a) * t1 + math.sin(a) * t2
        tilt = math.radians(rnd.uniform(0.0, 0.25) * spread if big else rnd.uniform(0.45, 1.0) * spread)
        d = (nrm * math.cos(tilt) + side * math.sin(tilt)).normalized()
        root = base + rr * side - nrm * 0.3 * th
        sk.attach(gem(f'{name}{i}', root, d, ln, th, M['crystal'], sides=6 if big else 5, spin=rnd.uniform(0, 60)),
                  joint)
    if sore:
        q = nrm.to_track_quat('Z', 'Y').to_matrix()
        sk.attach(blob(f'{name}_sore', base - nrm * 0.15, (size * 0.42, size * 0.42, 0.32), M['sore'], rot=q,
                       segs=12, rings=6), joint)


def crystals(sk, M, B, unit, look):
    """Constitution and both: clusters of crystals grown through the skin (C3-P-RC, C3-P-RB2): on the top of each
    shoulder, the outside of the upper arm and the forearm, pointing out and up, of mixed sizes; and on the upper
    back. The Gunner's right shoulder, where its rifle rests, has its cluster further out."""
    k, a = B['k'], B['arm']
    for side, s in (('l', 1), ('r', -1)):
        r = rest(side, look)
        sh, el, wr = Vector(r['shoulder']), Vector(r['elbow']), Vector(r['wrist'])
        rifle = unit == 'gunner' and side == 'r'
        top = Vector((sh.x - 0.1, sh.y + s * (0.75 if rifle else 0.35) * a, sh.z + (0.1 if rifle else 0.38) * a))
        D = B['chest']      # both: dense masses
        cluster(sk, M, f'sh_cr_{side}', top, (-0.15, s * (1.1 if rifle else 0.55), 1.0), f'shoulder_{side}',
                n=8 if D else 7, size=3.5 if D else 3.2, seed=3 + s, dense=D, spread=28.0 if D else 34.0)
        up = Vector(lerp(sh, el, 0.48)) + Vector((0.1 * a, s * 0.98 * a, 0.0))
        cluster(sk, M, f'arm_cr_{side}', up, (0.2, s * 1.0, 0.35), f'shoulder_{side}', n=7 if D else 6,
                size=2.9 if D else 2.5, seed=7 + s, dense=D, spread=26.0 if D else 34.0)
        if not D:
            cluster(sk, M, f'elb_cr_{side}', Vector(el) + Vector((-0.2 * a, s * 0.7 * a, 0.2)), (-0.3, s * 1.0, 0.2),
                    f'elbow_{side}', n=2, size=1.3, seed=9 + s, sore=False)
        fo = Vector(lerp(el, wr, 0.38)) + Vector((0.15 * a, s * 0.78 * a, 0.0))
        cluster(sk, M, f'fore_cr_{side}', fo, (0.35, s * 1.0, 0.3), f'elbow_{side}', n=7 if D else 5,
                size=2.8 if D else 2.0, seed=11 + s, dense=D, spread=26.0 if D else 34.0)
        cluster(sk, M, f'back_cr_{side}', (0.2 - 2.05 * k, s * 1.4 * k, 26.2), (-1.0, s * 0.35, 0.55), 'chest', n=3,
                size=2.0, seed=13 + s)
    if not B['chest']:   # Constitution: through the torn shirt at the chest (C3-P-RC)
        cluster(sk, M, 'chest_cr', (chest_front(k) - 0.1, 1.5 * k, 25.0), (1.0, 0.45, 0.3), 'chest', n=3, size=1.5,
                seed=21, sore=False)


def vein(sk, M, name, a0, a1, r0, r1, ang0, ang1, joint, seed=0, width=0.12, out=0.04):
    """A glowing vein winding over a limb's surface from a0 to a1 (rest places, base su, the limb round the line
    between them, r0 to r1 thick), turning from the angle ang0 to ang1 about it (degrees from the front, +Y at 90),
    with a little wobble."""
    rnd = random.Random(seed)
    a0, a1 = Vector(a0), Vector(a1)
    ax = (a1 - a0).normalized()
    f0 = Vector((1.0, 0.0, 0.0))
    f0 = (f0 - f0.dot(ax) * ax).normalized()
    f1 = ax.cross(f0)
    pts = []
    for i in range(6):
        t = i / 5
        ang = math.radians(ang0 + (ang1 - ang0) * t + rnd.uniform(-9, 9))
        r = r0 + (r1 - r0) * t + out
        q = a0 + (a1 - a0) * t + r * (math.cos(ang) * f0 + math.sin(ang) * f1)
        pts.append(p(q))
    sk.attach(geo.tube(name, pts, s_(width), s_(width * 0.75), M['vein'], segs=6), joint)


def veins(sk, M, B, look):
    """Metabolism: crystal in the blood, glowing veins winding down the forearms, branching (and up the bare arms
    and over the bare chest in both)."""
    a = B['arm']
    for side, s in (('l', 1), ('r', -1)):
        r = rest(side, look)
        sh, el, wr = Vector(r['shoulder']), Vector(r['elbow']), Vector(r['wrist'])
        if B['bare']:
            r0, r1 = 0.9 * a, 0.62 * a
        else:
            r0, r1 = 0.74 * a, 0.56 * a
        e0 = Vector(lerp(el, wr, 0.12))
        e1 = Vector(lerp(el, wr, 0.7))
        vein(sk, M, f'vein0_{side}', e0, e1, r0, r1 * 1.05, s * 70, s * 35, f'elbow_{side}', seed=1 + s)
        vein(sk, M, f'vein1_{side}', e0, e1, r0, r1 * 1.05, s * 10, s * -15, f'elbow_{side}', seed=2 + s)
        vein(sk, M, f'vein2_{side}', Vector(lerp(el, wr, 0.35)), Vector(lerp(el, wr, 0.62)), r0 * 0.92, r1 * 1.08,
             s * 40, s * 85, f'elbow_{side}', seed=3 + s, width=0.1)
        if B['bare']:
            vein(sk, M, f'arm_vein0_{side}', Vector(lerp(sh, el, 0.3)), Vector(lerp(sh, el, 0.95)), 1.08 * a, 0.9 * a,
                 s * 30, s * 55, f'shoulder_{side}', seed=4 + s)
            vein(sk, M, f'arm_vein1_{side}', Vector(lerp(sh, el, 0.45)), Vector(lerp(sh, el, 0.9)), 1.02 * a,
                 0.9 * a, s * 100, s * 80, f'shoulder_{side}', seed=5 + s, width=0.1)
    if B['chest']:
        k = B['k']
        f = chest_front(k)
        for s in (1, -1):
            sk.attach(geo.tube(f'chest_vein_{s}', [p(f - 0.45, s * 0.75, 27.8), p(f - 0.1, s * 1.2, 26.6),
                                                   p(f + 0.1, s * 1.7, 25.3), p(f - 0.05, s * 1.5, 23.8)], s_(0.12),
                               s_(0.09), M['vein'], segs=6), 'chest')
            sk.attach(geo.tube(f'chest_vein_b{s}', [p(f + 0.05, s * 1.25, 26.4), p(f + 0.12, s * 0.7, 25.4),
                                                    p(f + 0.05, s * 0.45, 24.2)], s_(0.1), s_(0.08), M['vein'],
                               segs=6), 'chest')


def figure(sk, M, unit, look):
    B = BUILD[look]
    eyes = B['eyes'] or unit == 'disciple' or (look == 'constitution' and unit in ('militant', 'gunner'))
    legs(sk, M, B, unit, look)
    L = skirt(sk, M, B)
    sash(sk, M, L, end=12.8 if unit == 'disciple' else 9.8)
    torso(sk, M, B, token=unit != 'disciple')
    arms(sk, M, B, look, caps=unit != 'disciple')
    head(sk, M, B, unit, look, eyes)
    if B['shards']:
        crystals(sk, M, B, unit, look)
    if B['veins']:
        veins(sk, M, B, look)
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
    """Big brass cartridges on a wide leather strap across the chest (C4-N-GS), from the left shoulder to the right
    hip: each round stands across the strap, its copper bullet up, as the painting shows them."""
    objs = [ribbon('bandolier', pts, 1.55, 1.45, M['leather'], across=(0.0, 0.0, 1.0), thin=0.35)]
    P = [Vector(q) for q in pts]
    lens = [(b - a).length for a, b in zip(P, P[1:])]
    total = sum(lens)
    for i in range(13):
        t = 0.06 + 0.88 * i / 12
        d, j = t * total, 0
        while d > lens[j]:
            d -= lens[j]
            j += 1
        a, b = P[j], P[j + 1]
        c = a + (b - a) * (d / lens[j])
        along = (b - a).normalized()
        out = Vector((1.0, 0.0, 0.0)) if c.x > 0.6 else Vector((0.0, 1.0 if c.y > 0 else -1.0, 0.0))
        up = (Vector((0.0, 0.0, 1.0)) - Vector((0.0, 0.0, 1.0)).dot(along) * along).normalized()
        c = c + out * 0.45
        objs.append(limb(f'round{i}', c - up * 1.0, c + up * 0.7, 0.4, 0.4, M['brass'], segs=8))
        objs.append(limb(f'bullet{i}', c + up * 0.7, c + up * 1.45, 0.36, 0.1, M['copper'], segs=8))
    return objs


def hip_rounds(sk, M, L):
    """The Gunner's cartridge belt over the sash at the right hip (C4-N-GS): a row of big brass rounds standing in
    their leather loops."""
    rx, ry = 2.58 * L + 0.32, 3.58 * L + 0.32
    sk.attach(shell('hip_belt', [(19.0, 0.12, 0.0, rx + 0.05, ry + 0.05), (18.1, 0.12, 0.0, rx + 0.05, ry + 0.05)],
                    M['leather'], arc=(-118.0, -28.0), segs=10), 'pelvis')
    for i in range(8):
        a = math.radians(-36.0 - 10.5 * i)
        c = Vector((0.12 + (rx + 0.35) * math.cos(a), (ry + 0.35) * math.sin(a), 0.0))
        sk.attach(limb(f'hip_round{i}', c + Vector((0.0, 0.0, 17.7)), c + Vector((0.0, 0.0, 19.55)), 0.4, 0.4,
                       M['brass'], segs=8), 'pelvis')
        sk.attach(limb(f'hip_bullet{i}', c + Vector((0.0, 0.0, 19.55)), c + Vector((0.0, 0.0, 20.3)), 0.36, 0.1,
                       M['copper'], segs=8), 'pelvis')


def staff(sk, M, look):
    """The Disciple's staff (C6-N-DS's stick): plain wood, a raw crystal bound to its top with cloth strips and wire.
    Built at rest on the `staff` joint (the right hand's centre), standing straight: the hand holds it `grip` above
    its foot."""
    j = sk.rest['staff'] / U.k
    grip = {'base': 18.6, 'constitution': 19.6, 'metabolism': 14.0, 'both': 14.6}[look]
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
    sk.turn('head', (0, 0, 1), -0.8 * (P['chest_yaw'] + chest_turn) - P.get('look', 0.0))
    sk.turn('head', sk.world_rot('head') @ Vector((0.0, 1.0, 0.0)), -P.get('chin', 0.0))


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
    Blender units) in the run; a free hand hangs as the look's posture has it, and swings with the opposite leg in
    the run by `swing` (base su): forward it bends up and pumps, back it swings only to the hip, the arm near
    straight. A bent arm behind the body reads as raised behind the head from this camera: the far arm's depth
    lifts it on screen to the head's height."""
    for side, s in (('r', -1), ('l', 1)):
        if side in hold:
            target, pole = hold[side]
        else:
            target, pole = P['hang'][side]
            if swing is not None:
                x, y, z = target
                d = swing if side == 'l' else -swing
                v = min(1.0, max(0.0, d) / 4.0)
                target = (x + 0.9 + (d if d > 0.0 else 0.3 * d), s * (min(abs(y), 6.0) - 0.6 * v),
                          z + 3.2 + 0.25 * max(d, 0.0))
        if carry is not None:
            target, pole = sk.u.base(carry @ sk.u.p(target)), sk.u.base(carry @ sk.u.p(pole))
        if swing is not None and side not in hold:
            # the hand dropped until the arm is near straight (bent only as it pumps forward); the elbow toward the
            # back and down, hardly out
            sh = sk.u.base(sk.world(f'shoulder_{side}'))
            t = Vector(target)
            reach_min = 10.6 - 2.4 * v
            dv = t - sh
            if dv.length < reach_min:
                t.z = sh.z - math.sqrt(max(0.0, reach_min ** 2 - dv.x ** 2 - dv.y ** 2))
            target = tuple(t)
            pole = (sh.x - 6.0, sh.y + s * 0.4, sh.z - 9.0)
        sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', target, pole, (0, -1, 0))


def skirts(sk):
    """The tunic's halves swing with the thighs, by SKIRT_FOLLOW of each thigh's turn from hanging straight."""
    qp = sk.world_rot('pelvis')
    for side in 'lr':
        d = qp.inverted() @ (sk.world(f'knee_{side}') - sk.world(f'hip_{side}'))
        q = Vector((0.0, 0.0, -1.0)).rotation_difference(d.normalized())
        sk.set_world_rot(f'skirt_{side}', qp @ Quaternion().slerp(q, SKIRT_FOLLOW))
    # The sash's hanging ends: pushed forward by the thigh further forward, half as far as the tunic.
    fw = {}
    for side in 'lr':
        d = qp.inverted() @ (sk.world(f'knee_{side}') - sk.world(f'hip_{side}'))
        fw[side] = (d.x, Vector((0.0, 0.0, -1.0)).rotation_difference(d.normalized()))
    side = max('lr', key=lambda q: fw[q][0])
    q = fw[side][1]
    yz = Quaternion(Vector((0.0, 1.0, 0.0)), q.to_euler().y)       # its forward swing only
    sk.set_world_rot('sash', qp @ Quaternion().slerp(yz, 0.5 * SKIRT_FOLLOW))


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
    at = {'base': (2.5, -2.7, 20.2), 'constitution': (2.9, -3.9, 20.8), 'metabolism': (3.9, -2.8, 15.4),
          'both': (3.9, -3.7, 16.0)}[look]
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
    a = B['arm']
    lift = (0.5 * a if B['bare'] else -0.45 + 0.98 * a) + 0.72     # the shoulder's top, the handguard's radius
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
        hip_rounds(sk, M, max(B['legs'], B['k'] * 0.95))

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
        hand = {'base': (1.45, -6.5, 18.6), 'constitution': (1.4, -7.9, 19.6), 'metabolism': (4.0, -6.4, 14.0),
                'both': (4.0, -7.5, 14.6)}[look]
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
