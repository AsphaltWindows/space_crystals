"""The Legionnaire, the Colonists' heavy infantry, in its two forms: art/assets/sabre_legionnaire (SabreLegionnaire) and
art/assets/rifle_legionnaire (RifleLegionnaire), one model. Its armour (`figure`) is the Colonists' soldier kit: the
Slinger wears it exactly (kit.colonists).

Look: artifacts/art_director/style_guide.md > Colonists, the concepts the user chose on 2026-12-16, L3-N-LC28 (sabre
form) and L5-N-LG7 (rifle form): artifacts/art_director/previews/legionnaire/. Brief:
artifacts/art_director/briefs/legionnaire.md. Proportions: the block-out those concepts were painted over
(art/studies/0005_infantry/figures_col2.py, col4 to col6), modelled at the humans' 35 su and drawn a tenth taller
(38.5 su to the helmet's top). Front +X, its left +Y, places in base su. The skeleton, the idle stance and the run
are the shared biped's (art/kit/biped.py).

The armour as painted: bright, glossy, near-white pearl plates over a near-black violet bodysuit, slim suit limbs,
the plates separate with the suit showing between them as seams: two pectoral plates (the left one carrying the
player-colour panel), flank, hip and back plates on a trunk broad at the chest and narrow at the waist, a dark
collar; a front plate on each thigh, a small plate on the dark knee, a long greave, small pointed pearl boots over
dark soles; a plate down the outside of each upper arm, a dark elbow, a bracer, dark gloves. The closed helmet: a
pearl dome of a skull's length with a low crest ridge, cheek guards sweeping back, the face coming down into a
faceplate that narrows to a beak-like point, dark under it and beside it; a dark glossy visor band across the eyes,
the eyes glowing through it.

Player colour (TeamColor): the shoulder domes and the chest panel. The eyes glow one pale blue for every player (the
user, 2026-12-17: "They shouldn't follow the player color"); the sabre and the rifle's muzzle glow violet.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from kit import biped, geo
from kit.biped import ANKLE_Z, ELBOW_DZ, HIP, KNEE_Z, PELVIS, SHOULDER, WRIST_DZ

SCALE = 38.5 / 35
U = geo.Units(SCALE)
SPEED = 176                      # MaxSpeed, su/s (legionnaire_sabre.md, legionnaire_rifle.md)
TAIL_ROOT = (-1.6, 0.0, 15.6)    # behind the seat, not at the belt (the user, 2026-12-16)
TAIL_R = (0.72, 0.28)            # slim and tapering (the user found thick tails "too thick"): the root's radius,
                                 # the tip's; at 64 px a line 1-2 px wide, no thinner (insights.md)


PEARL = '#c8c4cd'        # the faction's one pearl


def materials():
    return {
        # The paintings' values (512 px): lit pearl about 170-220, near-white with a faint violet cast that deepens
        # only in the shades (the stage's cool ambient); the suit about 30-45, showing at every joint and between the
        # plates as their seams.
        'pearl': pearl_material('pearl', PEARL),
        'suit': geo.material('suit', '#17132a', rough=0.55),
        'glove': geo.material('glove', '#1e1a2c', rough=0.5),
        'suit_violet': geo.material('suit_violet', '#2a2146', rough=0.55),   # the component body's suit (the views)
        'glove_violet': geo.material('glove_violet', '#2e2744', rough=0.5),
        'skin': geo.material('skin', '#5d6480', rough=0.45),
        'snout': geo.material('snout', '#868eb4', rough=0.45),    # the face below the visor, lighter than the neck
        'scabbard': pearl_material('scabbard', '#cbc6e4'),       # the sheathed sabre's pale scabbard
        'visor': geo.material('visor', '#10142c', rough=0.12, metal=0.5),
        'visor_rim': geo.material('visor_rim', '#0c0e1c', rough=0.7),    # the walls round a recessed visor
        'visor_glass': geo.material('visor_glass', '#28304c', rough=0.2, metal=0.4),   # the component helmet's visor (the views)
        'gun': geo.material('gun', '#4d4e50', rough=0.38, metal=0.45),
        'gun_dark': geo.material('gun_dark', '#2a2b2f', rough=0.45, metal=0.3),
        # The rifle's own gunmetal, olive-dark as painted (L5-N-LG7, L3-N-LC28).
        'rifle': geo.material('rifle', '#5b5e4a', rough=0.34, metal=0.5),
        'rifle_dark': geo.material('rifle_dark', '#33352b', rough=0.42, metal=0.35),
        'team': geo.team_material(rough=0.3),
        'eyes': geo.light_material('eyes', '#c8f4ff'),             # small, bright, pale cyan (style_guide.md)
        'eye_halo': geo.light_material('eye_halo', '#2f7fa8'),    # the eyes' faint halo in the visor (same for all)
        'eye_ring': geo.light_material('eye_ring', '#3f6696'),    # the component helmet's eye glow, its outer ring
        'eye_glow': geo.light_material('eye_glow', '#6a9fd6'),    # and nearer the eye (the views: 71-90, 105-116, 147-149)
        'blade': geo.light_material('blade', '#b58df0'),
        'blade_core': geo.light_material('blade_core', '#f3eaff'),
        'muzzle': geo.light_material('muzzle_light', '#b48cff'),
        'muzzle_glow': glow_material('muzzle_glow', '#ffffff', '#a070ff', edges=((0.0, 0.0), (0.2, 0.3), (0.55, 1.0))),
        'muzzle_halo': geo.light_material('muzzle_halo', '#8e58f0'),
        'rifle_halo': geo.light_material('rifle_halo', '#7a3ca8'),      # the component rifle's collar (the views)
        'sabre_blade': geo.light_material('sabre_blade', '#d2a8f8'),    # the component sabre's blade (the views)
        'sabre_steel': geo.material('sabre_steel', '#6e6c7c', rough=0.38, metal=0.45),   # its guard and pommel
    }


def glow_material(name, centre, rim, edges=((0.0, 0.0), (0.38, 0.45), (0.8, 1.0))):
    """A glow of fixed colours, as `geo.light_material` (to the camera its colour as it is, to every other ray black,
    so it lights nothing and casts a shadow like any surface), but brightest at its middle: `centre` where the surface
    faces the camera, turning to `rim` toward its outline, so a round shape reads as a core in a halo from every side.
    `edges`: (where, how far toward `rim`) along the surface's turn from facing the camera to its outline."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    out = nt.nodes.new('ShaderNodeOutputMaterial')
    path = nt.nodes.new('ShaderNodeLightPath')
    dark = nt.nodes.new('ShaderNodeBsdfDiffuse')
    dark.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    turn = nt.nodes.new('ShaderNodeLayerWeight')
    turn.inputs['Blend'].default_value = 0.5
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    c0, c1 = Vector(geo.lin(centre)), Vector(geo.lin(rim))
    els = ramp.color_ramp.elements
    while len(els) < len(edges):
        els.new(0.5)
    for el, (at, k) in zip(els, edges):
        el.position = at
        el.color = tuple(c0.lerp(c1, k))
    nt.links.new(turn.outputs['Facing'], ramp.inputs['Fac'])
    emit = nt.nodes.new('ShaderNodeEmission')
    emit.inputs['Strength'].default_value = 1.0
    nt.links.new(ramp.outputs['Color'], emit.inputs['Color'])
    mix = nt.nodes.new('ShaderNodeMixShader')
    nt.links.new(path.outputs['Is Camera Ray'], mix.inputs['Fac'])
    nt.links.new(dark.outputs['BSDF'], mix.inputs[1])
    nt.links.new(emit.outputs['Emission'], mix.inputs[2])
    nt.links.new(mix.outputs['Shader'], out.inputs['Surface'])
    m.cycles.emission_sampling = 'NONE'
    return m


def pearl_material(name, colour):
    """The pearl armour: a lavender-white base under a clear coat, glossy enough that the sun leaves a sheen on the
    plates turned to it (the paintings' highlights)."""
    m = geo.material(name, colour, rough=0.26, coat=0.85)
    b = m.node_tree.nodes['Principled BSDF']
    b.inputs['Coat Roughness'].default_value = 0.12
    return m


# -- shapes ---------------------------------------------------------------------------------------------------------

def _mesh(name, bm, mat, smooth=True):
    """A mesh object from `bm`: its faces smooth or flat (`smooth`), or as `bm` marks them (`smooth=None`: smooth
    faces split at the edges marked sharp)."""
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    if smooth is not None:
        for poly in me.polygons:
            poly.use_smooth = smooth
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def _profile(prof, t):
    """Linear interpolation in [(t, rf, rl[, dx]), ...]."""
    rows = [tuple(r) + (0.0,) * (4 - len(r)) for r in prof]
    if t <= rows[0][0]:
        return rows[0][1:]
    for a, b in zip(rows, rows[1:]):
        if t <= b[0]:
            k = (t - a[0]) / max(b[0] - a[0], 1e-9)
            return tuple(x + k * (y - x) for x, y in zip(a[1:], b[1:]))
    return rows[-1][1:]


def _frame(a, b, front, left):
    A, B = Vector(a), Vector(b)
    u = (B - A).normalized()
    f = Vector(front) - Vector(front).dot(u) * u
    f.normalize()
    l = Vector(left) - Vector(left).dot(u) * u - Vector(left).dot(f) * f
    l.normalize()
    return A, B, f, l


def _smooth(x, r):
    """0 at the rim, 1 inside, easing over `r` (both ends of [0, 1])."""
    def s(v):
        v = max(0.0, min(1.0, v / r))
        return v * v * (3 - 2 * v)
    return s(x) * s(1 - x)


def shell(name, mat, a, b, prof, a0, a1, thick, front=(1, 0, 0), left=(0, 1, 0), nl=8, na=12, edge=0.3,
          inset=0.08, t0=0.0, t1=1.0, round_=0.3, a0_1=None, a1_1=None, crisp=0.0, dip=0.0, crescent=None):
    """A curved armour plate round the axis a -> b (base su, rest pose): its section an arc of an ellipse whose radii
    toward `front` and toward `left` (and the axis' offset toward `front`) run along the axis as `prof` gives them,
    [(t, rf, rl[, dx]), ...], t from 0 at a to 1 at b; it covers t0..t1 of the axis and the angles a0..a1 (degrees, 0
    toward front, 90 toward left; at t1 a0_1..a1_1 when given, the plate tapering between: a V); `thick` su thick in
    its middle, easing to `edge` x thick at its rims. `crisp` > 0: a cut plate instead, of even thickness, its outer
    rim bevelled `crisp` su wide and shaded sharp (the paintings' flat plates with lit edges, not rounded pads).
    `dip` > 0: the plate drawn back up the axis toward its angular ends by up to `dip` (of t), so its edges curve (a
    lame's curved lower edge). `crescent` (t_lo, t_hi): the plate's edges drawn in toward its angular ends, where it
    covers only t_lo..t_hi of the axis (a crescent: tall in the middle, pointed at the ends)."""
    A, B, f, l = _frame(a, b, front, left)
    p, s_ = U.p, U.s
    a0_1 = a0 if a0_1 is None else a0_1
    a1_1 = a1 if a1_1 is None else a1_1
    if crisp:
        edge = 1.0
    bm = bmesh.new()
    rows_o, rows_i = [], []
    for i in range(nl + 1):
        v = i / nl
        t = t0 + (t1 - t0) * v
        rf, rl, dx = _profile(prof, t)
        c = A + t * (B - A) + dx * f
        b0, b1 = a0 + (a0_1 - a0) * v, a1 + (a1_1 - a1) * v
        ro, ri = [], []
        for j in range(na + 1):
            w = j / na
            th = math.radians(b0 + (b1 - b0) * w)
            if dip:
                tj = t - dip * (2.0 * w - 1.0) ** 2
                rf, rl, dx = _profile(prof, tj)
                c = A + tj * (B - A) + dx * f
            if crescent:
                e = (2.0 * w - 1.0) ** 2
                lo, hi = t0 + (crescent[0] - t0) * e, t1 + (crescent[1] - t1) * e
                tj = lo + (hi - lo) * v
                rf, rl, dx = _profile(prof, tj)
                c = A + tj * (B - A) + dx * f
            q = c + rf * math.cos(th) * f + rl * math.sin(th) * l
            n = rl * math.cos(th) * f + rf * math.sin(th) * l
            n.normalize()
            k = edge + (1 - edge) * _smooth(w, round_) * _smooth(v, round_ * 0.8)
            ro.append(bm.verts.new(p(q + thick * k * n)))
            ri.append(bm.verts.new(p(q - inset * n)))
        rows_o.append(ro)
        rows_i.append(ri)
    outer, inner = [], []
    for i in range(nl):
        for j in range(na):
            outer.append(bm.faces.new((rows_o[i][j], rows_o[i][j + 1], rows_o[i + 1][j + 1], rows_o[i + 1][j])))
            inner.append(bm.faces.new((rows_i[i][j], rows_i[i + 1][j], rows_i[i + 1][j + 1], rows_i[i][j + 1])))
    for i in range(nl):
        for j in (0, na):
            bm.faces.new((rows_o[i][j], rows_o[i + 1][j], rows_i[i + 1][j], rows_i[i][j]))
    for i in (0, nl):
        for j in range(na):
            bm.faces.new((rows_o[i][j], rows_i[i][j], rows_i[i][j + 1], rows_o[i][j + 1]))
    if not crisp:
        return _mesh(name, bm, mat)
    return _crisp(name, bm, mat, outer, inner, crisp)


def _crisp(name, bm, mat, outer, inner, bevel):
    """Finishes a cut plate: the rim of its `outer` faces bevelled `bevel` su wide, the rim and the bevel
    flat-shaded and split from the smooth outer and `inner` faces, so its edges read as hard, lit lines."""
    outer, smooth = set(outer), set(outer) | set(inner)
    rim = [e for e in bm.edges if sum(1 for fc in e.link_faces if fc in outer) == 1]
    for fc in bm.faces:
        fc.smooth = fc in smooth
    res = bmesh.ops.bevel(bm, geom=rim, offset=U.s(bevel), offset_type='OFFSET', segments=1, profile=0.5,
                          affect='EDGES', clamp_overlap=True)
    for fc in res['faces']:
        fc.smooth = False
    for e in bm.edges:
        sm = [fc.smooth for fc in e.link_faces]
        e.smooth = len(sm) == 2 and all(sm)
    return _mesh(name, bm, mat, smooth=None)


def loft(name, mat, rings, segs=20, cap=True):
    """A closed smooth body through elliptical rings [(z, x_centre, r_front, r_side), ...] (base su, rest pose,
    vertical), capped at both ends."""
    p = U.p
    bm = bmesh.new()
    loops = []
    for z, xc, rf, rl in rings:
        loops.append([bm.verts.new(p(xc + rf * math.cos(2 * math.pi * k / segs), rl * math.sin(2 * math.pi * k / segs),
                                     z)) for k in range(segs)])
    for la, lb in zip(loops, loops[1:]):
        for k in range(segs):
            bm.faces.new((la[k], la[(k + 1) % segs], lb[(k + 1) % segs], lb[k]))
    if cap:
        for loop, (z, xc, rf, rl), dz in ((loops[0], rings[0], -1), (loops[-1], rings[-1], 1)):
            c = bm.verts.new(p(xc, 0.0, z + dz * 0.25 * min(rf, rl)))
            for k in range(segs):
                bm.faces.new((loop[k], loop[(k + 1) % segs], c))
    return _mesh(name, bm, mat)


def trunk_rings(z0, z1):
    """The trunk's elliptical rings (z, x_centre, r_front, r_side) from z0 to z1: broad at the chest, narrow at the
    waist (the paintings' V), the hips a little wider."""
    rings = [(14.9, 0.0, 1.35, 1.7), (15.9, 0.05, 1.75, 2.35), (17.2, 0.1, 1.85, 2.5), (18.6, 0.15, 1.6, 2.1),
             (19.8, 0.18, 1.55, 2.05), (21.2, 0.22, 1.7, 2.4), (22.6, 0.28, 1.9, 2.8), (24.0, 0.3, 2.05, 3.1),
             (25.5, 0.3, 2.1, 3.25), (26.8, 0.26, 2.0, 3.2), (27.7, 0.22, 1.6, 2.55), (28.4, 0.22, 1.05, 1.25)]
    return [r for r in rings if z0 - 1e-6 <= r[0] <= z1 + 1e-6]


def trunk_prof(z0, z1):
    """The trunk's profile between z0 and z1 for `shell` along the vertical axis (t 0 at z0)."""
    out = []
    rings = trunk_rings(-1e9, 1e9)
    zs = [r[0] for r in rings]
    for z in sorted(set([z0, z1] + [q for q in zs if z0 < q < z1])):
        for a, b in zip(rings, rings[1:]):
            if a[0] <= z <= b[0]:
                k = (z - a[0]) / (b[0] - a[0])
                xc, rf, rl = (a[i] + k * (b[i] - a[i]) for i in (1, 2, 3))
                out.append(((z - z0) / (z1 - z0), rf, rl, xc))
                break
    return out


def trunk_plate(name, mat, z0, z1, a0, a1, thick=0.4, out=0.0, **kw):
    """A plate on the trunk between heights z0 and z1, angles a0..a1, `out` su off its surface."""
    prof = [(t, rf + out, rl + out, xc) for t, rf, rl, xc in trunk_prof(z0, z1)]
    return shell(name, mat, (0.0, 0.0, z0), (0.0, 0.0, z1), prof, a0, a1, thick, **kw)


def limb_plate(name, mat, a, b, ra, rb, a0, a1, thick, t0, t1, side, front=(1, 0, 0), **kw):
    """A plate round a limb a -> b (radius ra to rb), from t0 to t1 of its length, angles a0..a1 (0 to the limb's
    front, 90 to its outside: `side` +1 left, -1 right)."""
    return shell(name, mat, a, b, [(0.0, ra, ra), (1.0, rb, rb)], a0, a1, thick, front=front, left=(0, side, 0),
                 t0=t0, t1=t1, **kw)


# -- the figure -----------------------------------------------------------------------------------------------------

# The limbs' radii (base su): slim dark suit limbs, the plates over them separate, the suit showing between them as
# their seams (L3-N-LC28, L5-N-LG7).
THIGH_R, KNEE_R, ANKLE_R = 1.36, 0.95, 0.6
ARM_R, ELBOW_R, WRIST_R = 0.86, 0.72, 0.6
PLATE = 0.22          # a limb plate's thickness
BEVEL = 0.07          # the lit bevel round a cut plate's rim


def legs(sk, M):
    """Both legs: the dark suit, a pearl plate down the front of each thigh, the dark knee with a small plate, a long
    pearl greave down the front of each shin, broad pearl boots with a rounded toe cap on dark soles, ankle cuffs."""
    p, s_ = U.p, U.s
    for side, s in (('l', 1), ('r', -1)):
        y = s * HIP
        hip, knee, ankle = (PELVIS[0], y, PELVIS[2]), (PELVIS[0], y, KNEE_Z), (PELVIS[0], y, ANKLE_Z)
        sk.attach(geo.limb(f'thigh_{side}', p(hip), p(knee), s_(THIGH_R), s_(KNEE_R), M['suit']), f'hip_{side}')
        sk.attach(limb_plate(f'thigh_plate_{side}', M['pearl'], hip, knee, THIGH_R + 0.04, KNEE_R + 0.04, -26, 42,
                             PLATE, 0.1, 0.76, s, nl=8, na=10, crisp=BEVEL), f'hip_{side}')
        sk.attach(knee_plate(f'knee_plate_{side}', M['pearl'], y), f'knee_{side}')
        sk.attach(geo.limb(f'shin_{side}', p(knee), p(ankle), s_(KNEE_R), s_(ANKLE_R), M['suit']), f'knee_{side}')
        sk.attach(limb_plate(f'greave_{side}', M['pearl'], knee, ankle, KNEE_R + 0.04, ANKLE_R + 0.04, -30, 30, PLATE,
                             0.1, 0.84, s, nl=8, na=8, crisp=BEVEL), f'knee_{side}')
        feet(sk, M, side, y)


def feet(sk, M, side, y):
    """A boot on its dark sole, the cuff round the ankle above it."""
    p, s_ = U.p, U.s
    sk.attach(boot(f'boot_{side}', M['pearl'], y), f'ankle_{side}')
    sk.attach(boot(f'sole_{side}', M['suit'], y, SOLE, bevel=0.05), f'ankle_{side}')
    z0, z1, r0, r1 = CUFF
    sk.attach(geo.limb(f'cuff_{side}', p(PELVIS[0] - 0.05, y, z0), p(PELVIS[0] - 0.05, y, z1), s_(r0), s_(r1),
                       M['pearl'], segs=14), f'ankle_{side}')


def knee_plate(name, mat, y, a0=-38, a1=38, top=0.75, bottom=0.55, thick=PLATE, crisp=BEVEL):
    """A small pearl plate over the front of the dark knee (the paintings show no round knee caps)."""
    r = KNEE_R
    return shell(name, mat, (PELVIS[0], y, KNEE_Z + top), (PELVIS[0], y, KNEE_Z - bottom),
                 [(0.0, r + 0.12, r + 0.05), (0.45, r + 0.2, r + 0.08), (1.0, r + 0.1, r + 0.04)], a0, a1, thick,
                 nl=5, na=8, crisp=crisp)


# The boot's outline, (x, half width, z) in base su, the ankle at x 0.1: broad armoured boots, a flat sole, the
# collar round the ankle, the instep sloping down to a rounded toe cap; a dark sole a little wider all round shows as
# its edge; a cuff round the ankle above the collar (L3-N-LC28, L5-N-LG7).
BOOT = [(-1.1, 0.5, 0.24), (0.1, 0.66, 0.24), (1.5, 0.72, 0.24), (2.6, 0.68, 0.24), (3.25, 0.55, 0.24),
        (3.62, 0.32, 0.26), (3.72, 0.1, 0.3),
        (-1.12, 0.48, 1.85), (-0.6, 0.62, 1.98), (0.75, 0.64, 1.98), (1.6, 0.66, 1.35), (2.55, 0.64, 0.95),
        (3.2, 0.52, 0.78), (3.55, 0.3, 0.62), (3.68, 0.1, 0.5)]
SOLE = [(x, hw + 0.07, z) for x, hw in ((-1.17, 0.52), (0.1, 0.68), (1.5, 0.74), (2.6, 0.7), (3.25, 0.57),
                                        (3.66, 0.34), (3.79, 0.1))
        for z in (0.0, 0.3)]
CUFF = (1.78, 2.42, 0.76, 0.7)   # the ankle cuff: from z, to z, its radius at the bottom, at the top


def boot(name, mat, y, outline=BOOT, bevel=0.1):
    """An angular boot (sabaton) on the foot at `y`, the ankle inside its collar, or its sole (`outline` SOLE); flat-
    shaded planes with narrow bevels, so its edges catch the light as painted."""
    bm = bmesh.new()
    for x, hw, z in outline:
        for s in (1, -1):
            bm.verts.new(U.p(x, y + s * hw, z))
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=U.s(0.01))
    hull = bmesh.ops.convex_hull(bm, input=list(bm.verts))
    extra = [g for g in hull['geom_interior'] + hull['geom_unused'] if isinstance(g, bmesh.types.BMVert)]
    if extra:
        bmesh.ops.delete(bm, geom=extra, context='VERTS')
    bmesh.ops.dissolve_limit(bm, angle_limit=math.radians(1.0), verts=list(bm.verts), edges=list(bm.edges))
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=U.s(bevel), offset_type='OFFSET', segments=2, profile=0.5,
                    affect='EDGES', clamp_overlap=True)
    return _mesh(name, bm, mat, smooth=False)


def arms(sk, M, upper_plate=True):
    """Both arms: the dark suit, a pearl plate on the outside of each upper arm, the dark elbow, a pearl bracer on the
    outside of each forearm, dark gloves."""
    p, s_ = U.p, U.s
    for side, s in (('l', 1), ('r', -1)):
        x, sy, z = SHOULDER
        sh, el, wr = (x, s * sy, z), (x, s * (sy + 0.3), z - ELBOW_DZ), (x, s * (sy + 0.4), z - ELBOW_DZ - WRIST_DZ)
        sk.attach(geo.limb(f'upper_arm_{side}', p(sh), p(el), s_(ARM_R), s_(ELBOW_R), M['suit']), f'shoulder_{side}')
        if upper_plate:
            sk.attach(limb_plate(f'upper_arm_plate_{side}', M['pearl'], sh, el, ARM_R + 0.04, ELBOW_R + 0.04, 15, 178,
                                 PLATE, 0.14, 0.76, s, nl=8, na=12, crisp=BEVEL), f'shoulder_{side}')
        sk.attach(geo.ellipsoid(f'elbow_{side}', p(el), (s_(ELBOW_R + 0.02),) * 3, M['suit']), f'elbow_{side}')
        sk.attach(geo.limb(f'forearm_{side}', p(el), p(wr), s_(ELBOW_R), s_(WRIST_R), M['suit']), f'elbow_{side}')
        sk.attach(limb_plate(f'bracer_{side}', M['pearl'], el, wr, ELBOW_R + 0.04, WRIST_R + 0.04, 35, 165, PLATE,
                             0.3, 0.9, s, nl=8, na=10, crisp=BEVEL), f'elbow_{side}')
        hand(sk, M, side, wr)


def hand(sk, M, side, wr):
    """A dark gloved fist past the wrist, its thumb along its front."""
    p, s_ = U.p, U.s
    s = 1 if side == 'l' else -1
    sk.attach(geo.ellipsoid(f'hand_{side}', p(wr[0] + 0.05, wr[1], wr[2] - 0.9), (s_(0.74), s_(0.6), s_(0.98)),
                            M['glove']), f'wrist_{side}')
    sk.attach(geo.ellipsoid(f'thumb_{side}', p(wr[0] + 0.55, wr[1] - s * 0.15, wr[2] - 0.6),
                            (s_(0.3), s_(0.3), s_(0.55)), M['glove']), f'wrist_{side}')


def trunk(sk, M):
    """The trunk: the dark suit body (broad at the chest, narrow at the waist), the pearl pectorals with the
    player-colour panel on the left one, flank, hip and back plates, a dark collar."""
    pl = M['pearl']
    sk.attach(loft('hips', M['suit'], trunk_rings(14.9, 19.8)), 'pelvis')
    sk.attach(loft('waist', M['suit'], [(18.2, 0.13, 1.68, 2.2)] + trunk_rings(18.6, 24.0)), 'spine')
    sk.attach(loft('chest', M['suit'], [(22.0, 0.25, 1.8, 2.6)] + trunk_rings(22.6, 28.4)), 'chest')
    for side, s in (('l', 1), ('r', -1)):
        # The pectorals: from the breastbone round to under the arm, the left one under the panel.
        sk.attach(trunk_plate(f'pectoral_{side}', pl, 23.0, 27.15, s * 7, s * 100, 0.42, na=14), 'chest')
        # The flanks: from the pectorals down to the waist, the suit showing down the middle.
        sk.attach(trunk_plate(f'flank_{side}', pl, 19.7, 22.9, s * 48, s * 112, 0.36), 'spine')
        # The hips' side plates.
        sk.attach(trunk_plate(f'hip_plate_{side}', pl, 15.7, 18.3, s * 42, s * 118, 0.34), 'pelvis')
    sk.attach(trunk_plate('chest_panel', M['team'], 23.55, 26.7, 2, 62, 0.62, out=0.0, edge=0.5), 'chest')
    sk.attach(trunk_plate('back_plate', pl, 22.6, 27.0, 118, 242, 0.4), 'chest')
    # The collar dark, the suit's: under the faceplate's pale beak the throat is dark (L3-N-LC28, L5-N-LG7), so the
    # beak reads as a point and the head stands off the chest.
    sk.attach(shell('collar', M['suit'], (0.24, 0, 27.3), (0.24, 0, 28.7), [(0.0, 1.55, 1.8), (1.0, 1.15, 1.3)], -150,
                    150, 0.32, na=16), 'chest')
    sk.attach(geo.limb('neck', U.p(0.25, 0, 27.6), U.p(0.5, 0, 30.4), U.s(0.95), U.s(0.85), M['suit']), 'neck')
    # The shoulder domes, player colour, about the helmet's width (L5-N-LG7).
    for side, s in (('l', 1), ('r', -1)):
        sk.attach(geo.ellipsoid(f'dome_{side}', U.p(0.05, s * 4.25, 28.45), (U.s(1.85), U.s(1.72), U.s(1.56)),
                                M['team'], segs=20, rings=12), 'chest')


# The helmet's sections, top to bottom, (z, x_centre, r_front, r_back, r_side, point): at height z a half-ellipse
# forward and one back round x_centre, `point` drawing the front into a V in plan (0 round, toward 1 a keel). A dome of
# a human skull's length, a little narrower than it is long, widest at the brow; below the brow the face comes down
# nearly upright to the jaw, the sides pale down to it (L3-N-LC28, L5-N-LG7). Zero radii: the top, the chin's foot.
HELM = [(34.12, 0.0, 0.0, 0.0, 0.0, 0.0),
        (34.05, -0.02, 0.66, 0.68, 0.52, 0.0),
        (33.86, -0.04, 1.3, 1.32, 1.02, 0.0),
        (33.56, -0.04, 1.86, 1.84, 1.44, 0.0),
        (33.1, -0.01, 2.36, 2.3, 1.82, 0.02),
        (32.55, 0.05, 2.5, 2.3, 1.94, 0.06),
        (31.95, 0.12, 2.5, 2.15, 1.94, 0.1),
        (31.35, 0.2, 2.47, 1.9, 1.86, 0.16),
        (30.8, 0.28, 2.42, 1.55, 1.7, 0.26),
        (30.3, 0.4, 2.3, 1.12, 1.42, 0.38),
        (29.9, 0.58, 2.05, 0.66, 1.0, 0.5),
        (29.62, 0.85, 1.6, 0.32, 0.52, 0.6),
        (29.52, 1.5, 0.0, 0.0, 0.0, 0.0)]


def _rows(table, steps=3):
    """The table's sections and `steps` - 1 more between each two (a Catmull-Rom curve through each value)."""
    rows = [Vector(r) for r in table]
    ext = [2 * rows[0] - rows[1]] + rows + [2 * rows[-1] - rows[-2]]
    out = []
    for i in range(1, len(ext) - 2):
        p0, p1, p2, p3 = ext[i - 1], ext[i], ext[i + 1], ext[i + 2]
        for j in range(steps):
            t = j / steps
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t * t * t))
    out.append(rows[-1])
    for r in out:
        for k in (2, 3, 4):
            r[k] = max(r[k], 0.0)
    return out


class Head:
    """A closed head shape through sections like HELM's (base su, rest pose): its surface point and normal at any
    angle round it (degrees, 0 forward, 90 to its left) and height, to lay bands and plates on it."""

    def __init__(self, table, steps=3):
        self.rows = _rows(table, steps)

    def ring(self, r, th):
        z, xc, rf, rb, rl, pt = r
        c, s = math.cos(math.radians(th)), math.sin(math.radians(th))
        return Vector((xc + (rf if c > 0 else rb) * c, rl * s * (1.0 - pt * max(c, 0.0)), z))

    def at(self, th, z):
        rows = self.rows
        for a, b in zip(rows, rows[1:]):
            if b[0] <= z <= a[0]:
                k = (a[0] - z) / max(a[0] - b[0], 1e-9)
                return self.ring(a.lerp(b, k), th)
        return self.ring(rows[0] if z > rows[0][0] else rows[-1], th)

    def normal(self, th, z, e=0.5, ez=0.05):
        dth = self.at(th + e, z) - self.at(th - e, z)
        dz = self.at(th, z + ez) - self.at(th, z - ez)
        n = dth.cross(dz)
        return n.normalized() if n.length > 1e-9 else Vector((0.0, 0.0, 1.0))

    def mesh(self, name, mat, segs=40):
        p = U.p
        bm = bmesh.new()
        loops = []
        for r in self.rows:
            if r[2] + r[3] + r[4] < 1e-6:
                loops.append([bm.verts.new(p(r[1], 0.0, r[0]))])
            else:
                loops.append([bm.verts.new(p(self.ring(r, 360.0 * k / segs))) for k in range(segs)])
        for la, lb in zip(loops, loops[1:]):
            if len(la) == 1:
                for k in range(segs):
                    bm.faces.new((la[0], lb[k], lb[(k + 1) % segs]))
            elif len(lb) == 1:
                for k in range(segs):
                    bm.faces.new((la[k], lb[0], la[(k + 1) % segs]))
            else:
                for k in range(segs):
                    bm.faces.new((la[k], lb[k], lb[(k + 1) % segs], la[(k + 1) % segs]))
        return _mesh(name, bm, mat)

    def band(self, name, mat, th0, th1, zlo, zhi, out=0.04, thick=0.14, nth=28, nz=4, bevel=0.05):
        """A cut plate on the surface from angle th0 to th1, from height zlo(th) to zhi(th), standing `out` off it,
        `thick` thick, its rim bevelled (a visor, a cheek guard)."""
        p = U.p
        bm = bmesh.new()
        rows_o, rows_i = [], []
        for i in range(nth + 1):
            th = th0 + (th1 - th0) * i / nth
            lo, hi = zlo(th), zhi(th)
            ro, ri = [], []
            for j in range(nz + 1):
                z = lo + (hi - lo) * j / nz
                q, n = self.at(th, z), self.normal(th, z)
                ro.append(bm.verts.new(p(q + (out + thick) * n)))
                ri.append(bm.verts.new(p(q - 0.12 * n)))
            rows_o.append(ro)
            rows_i.append(ri)
        outer, inner = [], []
        for i in range(nth):
            for j in range(nz):
                outer.append(bm.faces.new((rows_o[i][j], rows_o[i][j + 1], rows_o[i + 1][j + 1], rows_o[i + 1][j])))
                inner.append(bm.faces.new((rows_i[i][j], rows_i[i + 1][j], rows_i[i + 1][j + 1], rows_i[i][j + 1])))
        for i in range(nth):
            for j in (0, nz):
                bm.faces.new((rows_o[i][j], rows_o[i + 1][j], rows_i[i + 1][j], rows_i[i][j]))
        for i in (0, nth):
            for j in range(nz):
                bm.faces.new((rows_o[i][j], rows_i[i][j], rows_i[i][j + 1], rows_o[i][j + 1]))
        return _crisp(name, bm, mat, outer, inner, bevel)

    def on(self, th, z, out):
        """The point `out` off the surface at (th, z), and a frame there (x the normal, y along the band, z up)."""
        q, n = self.at(th, z), self.normal(th, z)
        t = (self.at(th + 0.5, z) - self.at(th - 0.5, z)).normalized()
        up = n.cross(t)
        return q + out * n, Matrix((n, t, up)).transposed()


# The face (deg round the head, base su): a dark eye cavity on the front only, under a pale brow ridge, the two eyes
# glowing in it; under it the pale mandible plate, as wide as the cavity at its top, narrowing to the chin's point;
# dark only in the gaps beside the mandible and under the chin; the dome's pale down the sides to the jaw, a cheek
# guard on each side sweeping back (L3-N-LC28, L5-N-LG7: at game size a pale skull with a dark eye slit).
CAVITY_TH = 36.0                 # the cavity's ends either side of the middle
GAP_TH = 44.0                    # the dark gaps' outer edge, beside the mandible
CHIN_Z = 29.66                   # the mandible's point


def cavity_lo(th):
    return 31.62 + 0.4 * (th / CAVITY_TH) ** 2


def cavity_hi(th):
    return 33.12 - 0.22 * (th / CAVITY_TH) ** 2


EYE_TH, EYE_Z = 15.0, 32.45     # the eyes in the cavity, either side of the middle


def helmet(sk, M):
    """The closed helmet: a pearl dome of a human skull's length with a low crest ridge, pale down the sides to the
    jaw, cheek guards sweeping back; on the front a dark eye cavity under a pale brow, the eyes pale-cyan glows in
    it; under it a pale mandible plate narrowing to a point at the chin, dark beside it and under the chin."""
    p, s_ = U.p, U.s
    H = Head(HELM)
    sk.attach(H.mesh('helmet', M['pearl']), 'head')
    sk.attach(H.band('cavity', M['visor'], -CAVITY_TH, CAVITY_TH, cavity_lo, cavity_hi, out=0.0, thick=0.03, nth=36,
                     nz=4, bevel=0.02), 'head')

    def brow_lo(th):
        return cavity_hi(th) - 0.04

    def brow_hi(th):
        return cavity_hi(th) + 0.3
    sk.attach(H.band('brow', M['pearl'], -CAVITY_TH - 5, CAVITY_TH + 5, brow_lo, brow_hi, out=0.02, thick=0.14,
                     nth=36, nz=3, bevel=0.05), 'head')

    # The dark under the cavity: the gaps beside the mandible and the throat under the chin (the mandible covers the
    # rest of it).
    def dark_lo(th):
        return 29.6

    def dark_hi(th):
        return cavity_lo(min(abs(th), CAVITY_TH)) + (0.0 if abs(th) <= CAVITY_TH else 0.25) - 0.01
    sk.attach(H.band('underface', M['suit'], -GAP_TH, GAP_TH, dark_lo, dark_hi, out=0.0, thick=0.03, nth=44, nz=5,
                     bevel=0.02), 'head')

    def jaw_lo(th):
        k = min(abs(th) / (CAVITY_TH - 2.0), 1.0) ** 0.85
        return CHIN_Z + k * (cavity_lo(th) - 0.32 - CHIN_Z)

    def jaw_hi(th):
        return cavity_lo(th) - 0.06
    sk.attach(H.band('mandible', M['pearl'], -CAVITY_TH + 2.0, CAVITY_TH - 2.0, jaw_lo, jaw_hi, out=0.03, thick=0.12,
                     nth=36, nz=5, bevel=0.05), 'head')
    for side, s in (('l', 1), ('r', -1)):
        def cheek_lo(th):
            return 30.15 + 0.9 * (abs(th) - GAP_TH - 2.0) / 72.0

        def cheek_hi(th):
            return 32.65 - 0.45 * (abs(th) - GAP_TH - 2.0) / 72.0
        a0, a1 = (GAP_TH + 2.0, GAP_TH + 74.0)
        if s < 0:
            a0, a1 = -a1, -a0
        sk.attach(H.band(f'cheek_{side}', M['pearl'], a0, a1, cheek_lo, cheek_hi, out=0.02, thick=0.1, nth=16, nz=4,
                         bevel=0.05), 'head')
    # The crest: a low ridge along the dome's middle, from the brow over the top to the back.
    crest = [H.at(0, z) + 0.08 * H.normal(0, z) for z in (33.36, 33.64, 33.88, 34.02)] + [Vector((-0.02, 0, 34.2))]
    crest += [H.at(180, z) + 0.08 * H.normal(180, z) for z in (34.02, 33.8, 33.4, 32.9)]
    sk.attach(geo.tube('crest', [p(q) for q in crest], s_(0.24), s_(0.16), M['pearl'], segs=10, flat=0.55,
                       up=(0, 0, 1)), 'head')
    for side, s in (('l', 1), ('r', -1)):
        # The eye glows in the cavity: a small bright pale-cyan core in a faint halo.
        at, rot = H.on(s * EYE_TH, EYE_Z, 0.04)
        sk.attach(geo.ellipsoid(f'eye_halo_{side}', p(at), (s_(0.05), s_(0.46), s_(0.26)), M['eye_halo'], rot=rot,
                                segs=12, rings=6), 'head')
        at, rot = H.on(s * EYE_TH, EYE_Z, 0.06)
        sk.attach(geo.ellipsoid(f'eye_{side}', p(at), (s_(0.06), s_(0.28), s_(0.15)), M['eyes'], rot=rot, segs=12,
                                rings=6), 'head')


def tail(sk, M, name='tail'):
    """From behind the seat it arcs out, back and to its right, dropping behind the right thigh, and curves down to a
    thin tip on the ground (L3-N-LC28's line at its facing)."""
    pts = [TAIL_ROOT, (-3.0, -1.6, 14.3), (-4.6, -3.4, 12.4), (-6.4, -5.2, 10.2), (-7.9, -6.6, 7.8),
           (-9.0, -8.0, 4.6), (-9.3, -9.4, 1.9), (-9.0, -10.3, 0.35)]
    sk.attach(geo.tube(name, [U.p(q) for q in pts], U.s(TAIL_R[0]), U.s(TAIL_R[1]), M['skin'], segs=10, power=0.8),
              'tail')


def figure(sk, M):
    """The body at rest, every mesh on its joint."""
    legs(sk, M)
    arms(sk, M)
    trunk(sk, M)
    helmet(sk, M)
    tail(sk, M)


def skeleton(body):
    return biped.skeleton(body, U, extra=[('tail', TAIL_ROOT, 'pelvis')])


# -- the gun --------------------------------------------------------------------------------------------------------

GRIP = (-0.05, 0.0, -0.8)      # the right fist on the pistol grip, in the gun's frame (base su)
FORE = (6.55, 0.0, -0.48)      # the left fist on the foregrip, under the shroud's front half
STOCK_END, MUZZLE_X = -4.5, 9.15
BORE_Z = 1.38                  # the bore's height in the gun's frame: the shroud's and the muzzle's axis


def rifle(M, frame, muzzle_point, lit=True):
    """The gun (the same in both forms, L5-N-LG7's), back to front: the stock at the shoulder; the receiver, a flat-
    sided block with a bevelled top edge and a rail, the pistol grip under it with its trigger guard; a clear step
    down in the top line to the slimmer barrel shroud (two thirds the receiver's height), a slot along each side; the
    ribbed foregrip under the shroud's front half; the muzzle collar a little wider than the shroud, the glowing core
    in it (a near-white point in a violet halo, `lit`), or dark when holstered (style_guide.md > Colonists: "muzzle
    dark"). Built along +X (muzzle forward), its grip down, the origin at the top of the grip, then placed by `frame`
    (a 4x4 matrix in base su). With `muzzle_point`, an empty `muzzle` at the muzzle's face (the contract's point:
    where shots start)."""
    s_ = U.s
    g, d = M.get('rifle', M['gun']), M.get('rifle_dark', M['gun_dark'])
    parts = [   # (name, centre, size, bevel, material, top's taper)
        ('stock', (-3.05, 0, 0.85), (2.9, 1.4, 2.3), 0.35, d, (1.0, 1.0)),
        ('receiver', (0.85, 0, 1.2), (5.4, 1.8, 2.3), 0.1, g, (1.0, 1.0)),
        ('receiver_top', (0.85, 0, 2.58), (5.4, 1.8, 0.46), 0.03, g, (1.0, 0.56)),
        ('rail', (0.6, 0, 2.89), (3.4, 0.6, 0.2), 0.05, d, (1.0, 1.0)),
        ('shroud', (6.0, 0, BORE_Z), (4.9, 1.3, 1.55), 0.2, g, (1.0, 1.0)),
        ('slot_l', (6.1, 0.66, 1.48), (3.2, 0.05, 0.32), 0.02, d, (1.0, 1.0)),
        ('slot_r', (6.1, -0.66, 1.48), (3.2, 0.05, 0.32), 0.02, d, (1.0, 1.0)),
        ('grip', (-0.05, 0, -0.85), (1.0, 0.86, 2.1), 0.2, d, (1.0, 1.0)),
        ('trigger_guard', (1.0, 0, -0.95), (1.55, 0.24, 0.18), 0.05, d, (1.0, 1.0)),
        ('trigger_post', (1.7, 0, -0.45), (0.18, 0.24, 1.0), 0.05, d, (1.0, 1.0)),
        ('trigger', (0.85, 0, -0.27), (0.14, 0.14, 0.55), 0.04, d, (1.0, 1.0)),
        ('foregrip', (6.55, 0, 0.12), (1.9, 1.1, 1.0), 0.16, d, (1.0, 1.0)),
    ]
    parts += [(f'rib{i}', (6.0 + 0.55 * i, 0, 0.1), (0.14, 1.18, 1.03), 0.03, g, (1.0, 1.0)) for i in range(3)]
    objs = []
    place = frame.copy()
    place.translation = U.p(frame.translation)
    for name, at, size, bevel, mat, taper in parts:
        objs.append(geo.rbox(f'rifle_{name}', Vector(at) * U.k, tuple(s_(v) for v in size), mat, bevel=s_(bevel),
                             taper=taper, segs=2))
    # The muzzle collar, its face glowing violet round the core, a near-white point at its middle, violet toward its
    # rim (the paintings' bright point in a purple halo).
    objs.append(geo.limb('rifle_collar', Vector((8.4, 0, BORE_Z)) * U.k, Vector((8.97, 0, BORE_Z)) * U.k, s_(1.0),
                         s_(1.0), d, segs=16))
    objs.append(geo.limb('rifle_halo', Vector((8.95, 0, BORE_Z)) * U.k, Vector((9.03, 0, BORE_Z)) * U.k, s_(0.94),
                         s_(0.94), M['muzzle_halo'] if lit else d, segs=16))
    objs.append(geo.ellipsoid('rifle_bore', Vector((9.03, 0, BORE_Z)) * U.k, (s_(0.4), s_(0.5), s_(0.5)),
                              M['muzzle_glow'] if lit else M['visor'], segs=16, rings=10))
    for o in objs:
        o.data.transform(place)
    if muzzle_point:
        objs.append(geo.empty('muzzle', place @ (Vector((MUZZLE_X + 0.1, 0, BORE_Z)) * U.k)))
    return objs


def held_rifle_frame():
    """The rifle form's gun braced at the right shoulder, level and aimed forward (+X: the unit's heading, where its
    shots go), the stock in the shoulder's pocket beside the cheek, the sights just under the eyes (L5-N-LG7)."""
    m = Matrix.Identity(4)
    m.translation = (4.55, -2.5, 27.85)
    return m


HOLSTER_PSI = -62.0      # the holstered gun's grip side, round from the front toward the right (deg)
HOLSTER_AT = (-1.3, -5.65, 18.2)                     # the top of its grip, idle, base su
HOLSTER_ALONG = Vector((-0.056, -0.101, -0.993))      # the muzzle down along the right thigh (hip to knee, idle)


def holstered_rifle_frame(drop=0.0):
    """The gun holstered snug at the right hip like a sidearm: hung from the belt behind and outside the right thigh,
    the stock up by the hip, the barrel running down along the thigh, the muzzle down at about the knee (`drop` lower
    along the thigh); its slim side (the bottom edge) turned mostly to the camera, so the pistol grip and the ribbed
    foregrip stand out from it to the left at the concepts' facing (style_guide.md > Colonists; L3-N-LC28). Clear of
    the right arm, the thigh and the tail."""
    x = HOLSTER_ALONG.normalized()
    a = math.radians(HOLSTER_PSI)
    z = -Vector((math.cos(a), math.sin(a), 0.0))
    z = (z - z.dot(x) * x).normalized()
    y = z.cross(x)
    m = Matrix((x, y, z)).transposed().to_4x4()
    m.translation = Vector(HOLSTER_AT) + drop * x
    return m


# -- the sabre ------------------------------------------------------------------------------------------------------

GUARD = Vector((6.0, 0.45, 21.7))                  # the sabre's guard, idle, base su
HILT_DIR = Vector((0.62, 0.42, 0.66)).normalized()  # the hilt's line, from the pommel to the guard
TIP = Vector((11.0, 3.9, 35.2))                    # the blade's tip (L3-N-LC28 at its facing)
TIP_DIR = Vector((0.12, 0.18, 1.0)).normalized()    # the blade's line at its tip
HILT_LEN = 4.2


def blade_points(n=9):
    """The blade's one smooth curve: a cubic from the guard (along the hilt) to the tip (near upright)."""
    P0, P3 = GUARD, TIP
    k = (P3 - P0).length
    P1, P2 = P0 + 0.38 * k * HILT_DIR, P3 - 0.33 * k * TIP_DIR
    out = []
    for i in range(n):
        t = i / (n - 1)
        out.append((1 - t) ** 3 * P0 + 3 * (1 - t) ** 2 * t * P1 + 3 * (1 - t) * t * t * P2 + t ** 3 * P3)
    return out


def sabre_fists():
    """Where the fists close on the hilt at the idle: the left just under the guard, the right below it."""
    return GUARD - 1.15 * HILT_DIR, GUARD - 3.05 * HILT_DIR


def sabre(sk, M):
    """The two-handed curved sabre at the ready, both hands on the hilt before the waist, the blade rising up and
    forward to the left in one smooth curve (L3-N-LC5's blade), glowing pale violet with a bright core."""
    p, s_ = U.p, U.s
    pommel = GUARD - HILT_LEN * HILT_DIR
    objs = [
        geo.limb('sabre_hilt', p(pommel), p(GUARD), s_(0.4), s_(0.44), M['gun_dark']),
        geo.ellipsoid('sabre_pommel', p(pommel), (s_(0.52),) * 3, M['gun']),
        geo.ellipsoid('sabre_guard', p(GUARD), (s_(0.78), s_(0.78), s_(0.3)), M['gun'],
                      rot=Vector((0, 0, 1)).rotation_difference(HILT_DIR).to_matrix()),
    ]
    pts = blade_points()
    objs.append(geo.tube('sabre_blade', [p(q) for q in pts], s_(0.62), s_(0.08), M['blade'], segs=12, flat=0.42,
                         up=(1.0, -0.3, 0.0), power=1.6))
    core = [GUARD + 0.4 * (pts[1] - GUARD)] + pts[1:-1]
    objs.append(geo.tube('sabre_core', [p(q) for q in core], s_(0.2), s_(0.06), M['blade_core'], segs=8, flat=2.2,
                         up=(1.0, -0.3, 0.0), power=1.2))
    for o in objs:
        sk.attach_posed(o, 'wrist_r')


def sheathed_sabre(sk, M):
    """The rifle form's sabre, sheathed high at the right hip: the hilt up and forward at the belt, the pale
    curved scabbard angled back and out behind the hip and curving down (L5-N-LG7)."""
    p, s_ = U.p, U.s
    mouth = Vector((0.9, -3.4, 19.4))
    objs = [
        geo.limb('sheath_hilt', p(mouth), p(mouth + Vector((1.7, 0.35, 1.5))), s_(0.38), s_(0.38), M['gun_dark']),
        geo.ellipsoid('sheath_guard', p(mouth), (s_(0.42), s_(0.62), s_(0.62)), M['gun']),
        geo.tube('scabbard', [p(mouth), p(-1.75, -4.85, 17.0), p(-4.0, -5.85, 14.2), p(-5.6, -6.65, 11.6),
                              p(-6.5, -7.0, 9.6)],
                 s_(0.72), s_(0.22), M['scabbard'], segs=10, flat=0.5, up=(0.3, 0.0, 1.0)),
    ]
    for o in objs:
        sk.attach_posed(o, 'pelvis')


# -- holds and the build ----------------------------------------------------------------------------------------------

FIST = 0.9     # the fist's centre past the wrist, along the forearm (`hand`)


def fist_hold(sk, chest_turn, fists):
    """The `hold` for fists closing on points of the idle's world (base su): per side (fist, elbow pole). The wrist
    is set back along the forearm so the fist closes on its point."""
    biped.stance(sk)
    sk.turn('chest', (0, 0, 1), chest_turn)
    hold = {}
    for side, (fist, pole) in fists.items():
        target, wrist = Vector(fist), Vector(fist)
        for _ in range(4):
            sk.ik(f'shoulder_{side}', f'elbow_{side}', f'wrist_{side}', wrist, pole, (0, -1, 0))
            elbow = U.base(sk.world(f'elbow_{side}'))
            wrist = target - FIST * (target - elbow).normalized()
        hold[side] = (tuple(wrist), tuple(pole))
    sk.reset()
    return hold


def rifle_hold(sk, chest_turn):
    f = held_rifle_frame()
    return fist_hold(sk, chest_turn, {'r': (f @ Vector(GRIP), (0.5, -9.0, 20.5)),
                                      'l': (f @ Vector(FORE) + Vector((0, -0.1, 0)), (6.0, 6.5, 19.5))})


def sabre_hold(sk):
    left, right = sabre_fists()
    return fist_hold(sk, 0.0, {'r': (right, (1.5, -8.5, 21.0)), 'l': (left, (1.0, 8.5, 21.5))})


# The rifle form bladed, the left shoulder forward, the right back: at the concepts' facing the shoulders land on
# L5-N-LG7's (its gun is painted about 30 degrees left of the heading; ours points along it, where the shots go).
CHEST_TURN = {'sabre': 0.0, 'rifle': -30.0}
HEAD_TURN = {'sabre': -10.0, 'rifle': 14.0}     # the sabre's head a little toward its right (as painted); the rifle
                                                # form's turned back toward the sights
HEAD_PITCH = {'sabre': 0.0, 'rifle': -2.0}      # the head level, as painted (the face in view)


def pose_head(sk, yaw, pitch):
    """Turns the head by `yaw` about +Z, then bows it by `pitch` about its own left-right axis."""
    if yaw:
        sk.turn('head', (0, 0, 1), yaw)
    if pitch:
        sk.turn('head', sk.world_rot('head') @ Vector((0.0, 1.0, 0.0)), pitch)


def tail_swing(sk, k, yaw):
    """The run's tail: the tip kept off the ground as the hips drop, swinging against the hips."""
    sk.turn('tail', (0, 1, 0), 4.5 * biped.DROP[k])
    sk.turn('tail', (0, 0, 1), -1.2 * yaw)


def head_turn(yaw, pitch=0.0, then=None):
    """A run `extra` that poses the head (`pose_head`) after `then`."""
    def extra(sk, k, hips_yaw):
        if then:
            then(sk, k, hips_yaw)
        pose_head(sk, yaw, pitch)
    return extra


def build(form):
    """The model for one form ('sabre' or 'rifle'): `Asset` with the one part `body`. Timeline frame 1 is the idle;
    frames 2 to 9 the move (asset.toml)."""
    asset = geo.empty('Asset')
    body = geo.empty('body', parent=asset)
    M = materials()
    sk = skeleton(body)
    figure(sk, M)
    hold = sabre_hold(sk) if form == 'sabre' else rifle_hold(sk, CHEST_TURN['rifle'])

    def attach():
        pose_head(sk, HEAD_TURN[form], HEAD_PITCH[form])
        if form == 'sabre':
            sabre(sk, M)
            for o in rifle(M, holstered_rifle_frame(), muzzle_point=False, lit=False):
                sk.attach_posed(o, 'pelvis')
        else:
            for o in rifle(M, held_rifle_frame(), muzzle_point=True):
                sk.attach_posed(o, 'wrist_r')
            sheathed_sabre(sk, M)

    biped.animate(sk, U, hold, CHEST_TURN[form], attach=attach,
                  extra=head_turn(HEAD_TURN[form], HEAD_PITCH[form], tail_swing), speed=SPEED)
    return asset
