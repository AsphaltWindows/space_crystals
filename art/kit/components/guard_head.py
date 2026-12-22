"""The Syndicate Guard's head (component): the hard helmet (a worn satin dark steel dome, a lip round its brim, the
shell coming down behind), the goggles' strap under the lip, the ear plates, the goggles (the right lens the one green
eye light, the left lens dark), the moulded mask with a plate on each cheek and the respirator with its one round
filter, the cloth hood's drape from under the helmet down round the neck onto the shoulders, and the socket in the
drape's back where the pack's hose plugs in (`_hose_socket`).

Shared with the Agent's head (agent_head, the kit's, imported, not copied): its solids of revolution and sweeps
(`lathe`, `sweep`, `plane_frames`, `tapered`, `_ring_profile`), and the goggles' sizes, read from its module so the
Guard's goggles follow the Agent's (LENS_R, HALO, RIM, CUP_R, LENS_FWD: the lens 0.56 round since the Agent's
assembly review of 2026-12-22). The goggles' cup, rim, ring and lens are built as the Agent's are, their profiles'
radii scaled by LENS_R as the Agent's. Built new for the Guard: the helmet (the Agent wears a rubberised hood), the
lip and the strap, the ear and cheek plates, the drape, the mask's and the respirator's places, the hose's socket in
the drape.

Look: the views the user approved on 2026-12-18 (scratch views/guard/body_final), with the user's notes: the RIGHT
view's hood; the green lens on his right goggle (the left dark). Measured on the views in the model's frame (su; they
share the Agent's views' frame: guard_body/tools/refmap.py), the head not pitched (the views draw it level):
- The helmet: a dome, its top 41.75 at x -0.2; a superellipse profile (exponent 1.6: the crown narrower, as the
  views draw it, the Fable review) from its equator at 40.3 (front 1.95, back -2.55, 1.97 each side). Below the
  equator the shell goes down to 39.75 all round and, behind x -1.5, to 38.9 (the right view: the back -2.78 at 39.3;
  the back view 2.12 each side). The faction's helmet colour, satin and worn (`guard_head_helmet`: no clear coat,
  roughness 0.55, a fine noise darkening and lightening it 0.72-1.22 and its roughness 0.49-0.67: with the
  faction's coat it read as glossy plastic, both reviews). Crown luma at the views' scale p5/p50 53-56/67-69 (the
  views 43-53/77-84: theirs the darker cracks and brighter highlights).
  Over the crown its seams (the front, back, top and right views; the top view's cross): a raised rib front to back,
  over the top and down the back to the shell's foot, and one side to side down to the lip, 0.2 wide and 0.07 proud
  (`crown_ribs`: under the 0.5 su the 4K target keeps, built as four views draw it).
  Model against view, each side (the front view): 0.83 at 41.6 (0.66), 1.18 at 41.4 (1.13), 1.45 at 41.2 (1.35),
  1.67 at 41.0 (1.54); the right view within 0.1.
- The lip round the brim: z 40.17..40.35, 0.12 proud (the front view's 2.11 at 40.3), the helmet's steel, its
  chamfers worn `bright`. Under it the
  goggles' strap (`frame`) from behind each cup back to 150 degrees round (the right view's band; the back view
  shows none across the back).
- The ear plates: an oval plate each side under the strap (the right view: x -1.5..0.9, z 38.6..39.75; the front view
  2.12 out), the faction's `steel`, their faces dished 0.08 (PLATE_DISH), their chamfers worn `bright` (luma p50 43,
  p95 53; the views 47-54, 67-77; flat in the helmet's steel they read as pale discs, 73-75: the Fable review); the
  cheek plates: smaller, on the mask under each goggle, facing 56 degrees out from the front (the right view's plate
  x 1.0..2.4, z 38.2..39.4), the helmet's steel, dished and chamfered the same.
- The goggles: the rims' fronts at (2.5, 0.85, 39.95) (the front view: the lenses' middles |y| 0.85, z 39.95; the
  right view: the lens to 2.75), turned 15 degrees outward, level. A bridge between them. The green lens is the eye
  light and its ring the dim glow, both lit only while seen from the lens's front half (`eye_facing`, LENS_CUT):
  from behind the dome's rim showed over the crown as green.
- The mask: the face under the goggles (`mask`), from the drape's edge round the cheeks (60 degrees round) up to the
  goggles; the respirator: a snout, a cone onto the filter on the middle line (centre z 37.75, the cone's base 0.95
  round: the front view's 36.85..38.6), the filter 0.64 round, its rim's front at x 3.47 (the right view 3.47..3.5).
- The drape: the hood's cloth (`suit`, matte) under the helmet, down round the neck: 2.0 to 2.17 each side from 39.0
  to 38.0 (the views 2.0 to 2.14), 1.82 at 37.4 (1.80); its back -2.95 at 38.0..38.3 (-2.9), drawing in toward the
  neck (the right view); onto the chest and the shoulders at 36.3.

Departures from the views: the lenses are the Agent's (0.56 round, 0.68 with the rim) where the front view draws
them 0.5 (0.62), as the brief asks; and their domes come 0.12 further forward than the Agent's (LENS_OUT: the dome
0.32 proud of the rim, the lens's green side showing from the side), the goggles turned 15 degrees out (the front
view draws them straight). The lens's light follows the view (`eye_facing`): a model of no real thing, the one way
found to keep the eye from the side and lose it from behind. Tried first at 64 px (facings 0, 6-14, frames 1, 3, 5,
7, the 64 offsets: guard_body/lens_trials.json): its dome's shoulder ring dim, or shoulder and outer face dim, left
green over the crown from behind (in up to 136 of 256 samples a facing); the domes back at the Agent's depth
(LENS_OUT 0) cleared it but lost the side-on eye (facing 7 none at 185 of 256, 69 lit as built), at 0.06 both. At 64
px (idle and run, 576 frame-offsets a facing) the eye shows at 1-4 px in facings 1-5 at every one; facing 0 none at
6, 6 at 1, 7 (the left front quarter, the lens behind the respirator) at 134, 8 at 128, 15 at 99; from behind (9-14)
none at all, at 128 px none. The lip's bolt (0.3 su) and the plates' rivets are under the 0.5 su the 4K target
keeps; the helmet's other panel seams are not cut (the views paint them as lines). The drape is one smooth form: the
views' folds are finer than 0.5 su.

The neck seam: the drape's foot is cut flat at z 36.3 over the body's shoulders and neck (the body's neck rod to
37.4 inside it); the helmet, the plates and the goggles stand on the drape's field. All of it hangs on the `head`
joint (0.4, 0, 37.6).

The hose's socket: the empty `_hose_socket` at the body's hose end (guard_body.HOSE_PLUG), its +Z the way the hose
leaves (guard_body.HOSE_OUT: back and down, the hose dropping to the pack as the right view draws it), with a collar
round the hose at the drape. One source: the body's module (the draft beside this one when there is one, else the
kit's).
"""
import importlib.util
import math
import os

import bmesh
from mathutils import Vector

from kit import geo
from kit.components.forms import ell, field, mesh, paint, slice_plane, surface, trim

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def _sibling(name, kit_name):
    """The module `name` from the draft beside this one (scratch) if there is one, else the kit's."""
    path = os.path.join(HERE, name, name + '.py')
    if os.path.exists(path):
        try:
            spec = importlib.util.spec_from_file_location('_guard_head_' + name, path)
            m = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(m)
            return m
        except Exception:
            pass
    return importlib.import_module('kit.components.' + kit_name)


from kit.components import agent_head as AH     # the Agent's head, the kit's (its lenses 0.56 since 2026-12-22)
LENS_R = getattr(AH, 'LENS_R', 0.39)
HALO = getattr(AH, 'HALO', (0.37, 0.48))
RIM = getattr(AH, 'RIM', (0.48, 0.56))
CUP_R = getattr(AH, 'CUP_R', 0.48)
LENS_FWD = getattr(AH, 'LENS_FWD', 0.0)

# the helmet
XM, TOP, EQ = -0.2, 41.75, 40.3        # its middle (x), top, equator (z)
AF, AB, B = 2.15, 2.35, 1.97           # its reach forward, back and to each side at the equator
PROFILE_N, PLAN_N = (1.6, 1.6), 2.25   # the dome's profile's exponents (front to back, across), its plan's
BAND = (39.75, 40.35, 0.12)            # the band: foot, top, how far proud (the lip at its top all round, the strap
STRAP_ARC = (22.0, 150.0)              # under it from the goggles back to 150 degrees round from the front)
SKIRT = (38.9, -1.5)                   # the shell's foot behind x SKIRT[1]
RIB = (0.1, 0.07)                      # the crown's seams: half-width, how far proud
EAR = ((-0.3, 1.8, 39.17), (1.2, 0.58), 0.3)   # the ear plate: its middle (|y|: its back), half-sizes (x, z), depth
CHEEK = ((1.25, 1.2, 38.8), (0.55, 0.83), (0.62, 0.45))   # the cheek plate: aimed at, facing, half-sizes
PLATE_DISH = 0.08                      # the plates' faces dished this much in their middles
# the goggles
GOGGLE_FRONT = (2.5, 0.85, 39.95)      # each rim's front middle (x, |y|, z)
GOGGLE_YAW = 15.0                      # degrees outward
LENS_OUT = 0.12                        # the Guard's lens domes this much further forward than the Agent's
LENS_CUT = (-0.32, -0.22)              # the green lens's light by the view: dark where the eye's view along its axis
                                       # (dot) is under the first, full over the second (`eye_facing`)
LENS_DIM = (0, 0, 0, 0)                # the green lens's rings, slot 0 lit, 1 dim: its side wall, the dome's
                                       # shoulder (radius 0.39-0.36, scaled), its outer face (0.36-0.27), inner face
# the respirator
FILTER = (2.55, 37.75)                 # the cone's front plane (x) and the filter's axis (z)
MASK_FOOT, MASK_ANGLE, MASK_AXIS = 37.35, 60.0, 0.2
DRAPE_FOOT = 36.3
HOSE_OUT_LOCAL = (-0.6, 0.0, -0.8)

HELMET, DRAPE, MASK = 0, 1, 2


def _body_hose():
    """The hose's end from the body's module, one source: (HOSE_PLUG, HOSE_OUT)."""
    body = _sibling('guard_body', 'guard_body')
    return tuple(body.HOSE_PLUG), tuple(getattr(body, 'HOSE_OUT', HOSE_OUT_LOCAL))


HELMET_STEEL = ('#3b3f46', 0.55, 0.3)   # the helmet's steel: the faction's colour, roughness, metal (no coat)
HELMET_WEAR = dict(scale=95.0, dark=0.72, light=1.22, rough=0.12)   # its wear: noise scale (object space), the
                                       # colour's range about the base, the roughness's spread


def materials():
    """The head's own: the helmet's steel (`guard_head_helmet`), the faction's colour but satin, not glossy (the
    reviews: the faction's `helmet`, roughness 0.3 under a clear coat, read as glossy plastic): roughness 0.55, no
    coat, and worn: a noise in the object's own space darkens it in patches and lifts it in scuffs (HELMET_WEAR), the
    rougher where darker (the views' crown: grimy darks, worn lights). Deterministic (the noise is a function of the
    position); it averages out at native size."""
    hexc, rough, metal = HELMET_STEEL
    w = HELMET_WEAR
    m = geo.material('guard_head_helmet', hexc, rough=rough, metal=metal)
    nt = m.node_tree
    b = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    tc, nz = nt.nodes.new('ShaderNodeTexCoord'), nt.nodes.new('ShaderNodeTexNoise')
    nz.inputs['Scale'].default_value, nz.inputs['Detail'].default_value = w['scale'], 4.0
    nt.links.new(tc.outputs['Object'], nz.inputs['Vector'])
    rp = nt.nodes.new('ShaderNodeValToRGB')
    base = geo.lin(hexc)
    e = rp.color_ramp.elements
    e[0].position, e[0].color = 0.36, tuple(c * w['dark'] for c in base[:3]) + (1.0,)
    e[1].position, e[1].color = 0.68, tuple(min(1.0, c * w['light']) for c in base[:3]) + (1.0,)
    nt.links.new(nz.outputs['Fac'], rp.inputs['Fac'])
    nt.links.new(rp.outputs['Color'], b.inputs['Base Color'])
    mr = nt.nodes.new('ShaderNodeMapRange')
    mr.inputs['From Min'].default_value, mr.inputs['From Max'].default_value = 0.3, 0.7
    mr.inputs['To Min'].default_value, mr.inputs['To Max'].default_value = rough + w['rough'], rough - w['rough'] / 2
    nt.links.new(nz.outputs['Fac'], mr.inputs['Value'])
    nt.links.new(mr.outputs['Result'], b.inputs['Roughness'])
    return {'guard_head_helmet': m, 'guard_head_eye_r': eye_facing('guard_head_eye_r', '#5dff4a'),
            'guard_head_eye_dim_r': eye_facing('guard_head_eye_dim_r', '#2a8a26')}


def eye_facing(name, colour):
    """The green lens's light (`guard_head_eye_r`; its ring's dim glow, `guard_head_eye_dim_r`): the faction's eye light
    (#5dff4a, the glow #2a8a26: to the camera the colour as it is, to every other ray black), lit only while the
    eye looks along the lens's own forward half: the camera's direction in the lens's object space against its
    axis (GOGGLE_YAW out), dark under LENS_CUT[0], full over LENS_CUT[1], smooth between. From behind (facings
    9-14, the dot -0.3 to -0.6) the dome's rim showed over the crown as green; dimming its shoulder ring or its
    wall left it there, and bringing the lens back to the Agent's depth cost the side-on facings their eye (the
    Fable review, round 2: lens_trials.json in the body's folder)."""
    m = geo.light_material(name, colour)
    nt = m.node_tree
    path = next(n for n in nt.nodes if n.type == 'LIGHT_PATH')
    mix = next(n for n in nt.nodes if n.type == 'MIX_SHADER')
    g = nt.nodes.new('ShaderNodeNewGeometry')
    vt = nt.nodes.new('ShaderNodeVectorTransform')
    vt.vector_type, vt.convert_from, vt.convert_to = 'VECTOR', 'WORLD', 'OBJECT'
    nrm = nt.nodes.new('ShaderNodeVectorMath')
    nrm.operation = 'NORMALIZE'
    dot = nt.nodes.new('ShaderNodeVectorMath')
    dot.operation = 'DOT_PRODUCT'
    yw = math.radians(GOGGLE_YAW)
    dot.inputs[1].default_value = (math.cos(yw), -math.sin(yw), 0.0)       # the right lens's axis (the model's)
    mr = nt.nodes.new('ShaderNodeMapRange')
    try:
        mr.interpolation_type = 'SMOOTHSTEP'
    except TypeError:
        pass
    mr.inputs['From Min'].default_value, mr.inputs['From Max'].default_value = LENS_CUT
    mr.inputs['To Min'].default_value, mr.inputs['To Max'].default_value = 0.0, 1.0
    mul = nt.nodes.new('ShaderNodeMath')
    mul.operation = 'MULTIPLY'
    nt.links.new(g.outputs['Incoming'], vt.inputs['Vector'])
    nt.links.new(vt.outputs['Vector'], nrm.inputs[0])
    nt.links.new(nrm.outputs['Vector'], dot.inputs[0])
    nt.links.new(dot.outputs['Value'], mr.inputs['Value'])
    nt.links.new(path.outputs['Is Camera Ray'], mul.inputs[0])
    nt.links.new(mr.outputs['Result'], mul.inputs[1])
    nt.links.new(mul.outputs['Value'], mix.inputs['Fac'])
    return m


# -- the shapes ----------------------------------------------------------------------------------------------------

def section(z):
    """The helmet's plan at height z: (front reach, back reach, half-width) from XM."""
    if z >= EQ:
        t = min(1.0, (z - EQ) / (TOP - EQ))
        f, g = (max(0.0, 1.0 - t ** n) ** (1.0 / n) for n in PROFILE_N)
        return AF * f, AB * f, B * g
    u = min(1.0, (EQ - z) / 0.6)
    return AF, AB + 0.23 * u, B + 0.08 * u


def helmet_mesh(na=72, n_dome=22, step=0.1):
    """The helmet's shell (BMesh, su): rings from the crown down to the skirt's foot, then the front and sides cut
    away under the band's foot (bisected, no boolean), the opening closed."""
    levels = [EQ + (TOP - EQ) * math.sin(math.radians(90.0 * i / n_dome)) for i in range(n_dome - 1, -1, -1)]
    z = EQ - step
    while z > SKIRT[0] - 1e-6:
        levels.append(z)
        z -= step
    bm = bmesh.new()
    rings = []
    for z in levels:
        af, ab, b = section(z)
        ring = []
        for k in range(na):
            t = 2 * math.pi * k / na
            c, s_ = math.cos(t), math.sin(t)
            x = XM + (af if c > 0 else ab) * math.copysign(abs(c) ** (2.0 / PLAN_N), c)
            y = b * math.copysign(abs(s_) ** (2.0 / PLAN_N), s_)
            ring.append(bm.verts.new((x, y, z)))
        rings.append(ring)
    top = bm.verts.new((XM, 0.0, TOP))
    for k in range(na):
        bm.faces.new((top, rings[0][(k + 1) % na], rings[0][k]))
    for ra, rb in zip(rings, rings[1:]):
        for k in range(na):
            k2 = (k + 1) % na
            bm.faces.new((ra[k], ra[k2], rb[k2], rb[k]))
    bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    # the front and the sides end at the band's foot; the skirt behind x SKIRT[1] comes down to SKIRT[0]
    for co, no in (((0, 0, BAND[0]), (0, 0, 1)), ((SKIRT[1], 0, 0), (1, 0, 0))):
        bmesh.ops.bisect_plane(bm, geom=list(bm.verts) + list(bm.edges) + list(bm.faces), dist=1e-5,
                               plane_co=co, plane_no=no)
    gone = [f for f in bm.faces if f.calc_center_median().z < BAND[0] - 1e-4 and f.calc_center_median().x > SKIRT[1]]
    gone += [f for f in bm.faces if len(f.verts) > 8]          # the old foot
    bmesh.ops.delete(bm, geom=list(set(gone)), context='FACES')
    new = bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0)['faces']
    bmesh.ops.triangulate(bm, faces=new)
    bmesh.ops.dissolve_degenerate(bm, dist=0.004, edges=bm.edges)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index = 0
    return bm


def drape_elems():
    """The hood's cloth under the helmet and the face under the mask: round the head, fuller behind (the drape's
    back), drawing in round the neck, the face forward under the goggles."""
    return [
        ell((-0.3, 0, 38.95), (2.35, 1.85, 1.1)),       # the head under the helmet
        ell((-0.55, 0, 38.1), (2.15, 1.95, 0.85)),      # the drape's fullness behind
        ell((-0.1, 0, 37.15), (1.95, 1.65, 0.85)),      # round the neck
        ell((1.0, 0, 38.55), (1.3, 1.5, 1.05)),         # the face
        ell((0.25, 0, 36.75), (1.85, 2.0, 0.5)),        # the collar onto the chest and the shoulders
    ]


def paint_drape(c, n):
    ang = math.degrees(math.atan2(abs(c.y), c.x - MASK_AXIS))
    return MASK if (c.z > MASK_FOOT and ang < MASK_ANGLE) else DRAPE


def oval_plate(centre, normal, half, depth, bevel=0.1, dish=PLATE_DISH):
    """A plate (the ear plates, the mask's cheek plates): an oval (half-sizes across, up) `depth` thick, its outer
    face toward `normal` (level), chamfered round (the chamfer in slot 1: the worn `bright`), the face dished `dish`
    su in its middle (so it shades across, as the views paint it, not one flat tone)."""
    prof = [(0, 0, 0), (1.0, 0, 0), (1.0, depth - bevel, 1), (1.0 - bevel / min(half), depth, 0),
            (0.6, depth - 0.55 * dish, 0), (0, depth - dish, 0)]
    c, n = Vector(centre), Vector(normal).normalized()
    u, w = Vector((-n.y, n.x, 0.0)).normalized(), Vector((0.0, 0.0, 1.0))
    bm = AH.lathe(prof, c, n, segs=36, crease=30.0)
    for v in bm.verts:
        d = v.co - c
        v.co = c + u * d.dot(u) * half[0] + w * d.dot(w) * half[1] + n * d.dot(n)
    return bm


def crown_ribs(hit):
    """The crown's raised seams (the front, back, top and right views; the top view's cross): one front to back over
    the crown and down the back to the shell's foot, one side to side down to the lip; RIB wide and proud, rounded
    on top, following the shell. BMeshes (su)."""
    hw, pr = RIB
    sec = [(-0.03, -hw), (0.6 * pr, -hw), (pr, -0.5 * hw), (pr, 0.5 * hw), (0.6 * pr, hw), (-0.03, hw)]
    o = Vector((XM, 0.0, 39.9))
    out = []
    for ex, up, a1, keep in ((Vector((1, 0, 0)), Vector((0, 1, 0)), 215.0,
                              lambda p: p.z > (BAND[1] - 0.1 if p.x > XM else SKIRT[0] + 0.1)),
                             (Vector((0, 1, 0)), Vector((1, 0, 0)), 180.0, lambda p: p.z > BAND[1] - 0.1)):
        fr = AH.plane_frames(hit, o, ex, Vector((0, 0, 1)), up, 0.0, a1, 150, hug=True)
        fr = [f for f in fr if keep(f[0])]
        out.append(AH.sweep(fr, sec, crease=30.0))
    return out


# -- the build -----------------------------------------------------------------------------------------------------

def build(sk, M):
    """The head on the skeleton `sk` (rest pose), hung on the `head` joint; returns its objects."""
    U = sk.u
    out = []

    def put(name, bm, mats, flat=(), smooth=True):
        o = mesh(U, name, bm, mats, flat=flat, smooth=smooth)
        bm.free()
        sk.attach(o, 'head')
        out.append(o)
        return o

    def put_own(name, bm, mats):
        """An object keeping its faces' own smooth flags."""
        import bpy
        bmesh.ops.scale(bm, vec=Vector((U.k, U.k, U.k)), verts=bm.verts)
        me = bpy.data.meshes.new(name)
        bm.to_mesh(me)
        bm.free()
        for m in mats:
            me.materials.append(m)
        o = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(o)
        sk.attach(o, 'head')
        out.append(o)
        return o

    # the drape and the face under the helmet
    dr = field(U, 'guard_drape', drape_elems())
    trim(dr, (0, 0, DRAPE_FOOT), (0, 0, -1))
    front = lambda c: c.x > MASK_AXIS
    slice_plane(dr, (0, 0, MASK_FOOT), (0, 0, 1), front)
    for s in (1, -1):
        a = math.radians(MASK_ANGLE)
        slice_plane(dr, (MASK_AXIS, 0, 0), (-math.sin(a), s * math.cos(a), 0), lambda c: c.z > MASK_FOOT - 0.2)
    paint(dr, paint_drape)
    hit_dr = surface(dr)
    HM = M['guard_head_helmet']
    put('drape', dr, [HM, M['suit'], M['mask']])

    # the helmet: the shell, the band round it, the ear plates
    sh = helmet_mesh()
    hit = surface(sh)
    for f in sh.faces:
        f.smooth = True
    put_own('helmet', sh, [HM])
    for i, bm in enumerate(crown_ribs(hit)):
        put_own(f'helmet_seam_{i}', bm, [HM])
    zb = (BAND[0] + BAND[1]) / 2
    hb = (BAND[1] - BAND[0]) / 2
    fr = AH.plane_frames(hit, Vector((XM, 0, zb)), Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1)), 0.0, 360.0,
                         96)
    lip = AH.plane_frames(hit, Vector((XM, 0, BAND[1] - 0.09)), Vector((1, 0, 0)), Vector((0, 1, 0)),
                          Vector((0, 0, 1)), 0.0, 360.0, 96)
    w = BAND[2]
    bm = AH.sweep(lip[:-1], [(-0.04, -0.09), (w - 0.04, -0.09), (w, -0.05), (w, 0.05), (w - 0.04, 0.09), (-0.04, 0.09)],
                  closed=True)
    for f in bm.faces:                           # its chamfers worn bright
        if 0.4 < abs(f.normal.z) < 0.9:
            f.material_index = 1
    put_own('helmet_lip', bm, [HM, M['bright']])
    for side, s in (('l', 1), ('r', -1)):        # the goggles' strap under the lip, from the cups to the back
        a0, a1 = STRAP_ARC
        fr = AH.plane_frames(hit, Vector((XM, 0, zb - 0.09)), Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1)),
                             s * a0, s * a1, 40)
        fr = AH.tapered(fr, 0.4, 1.0, 6)
        put_own(f'goggle_strap_{side}', AH.sweep(fr, [(-0.04, -hb + 0.09), (0.09, -hb + 0.09), (0.09, hb - 0.09),
                                                      (-0.04, hb - 0.09)]), [M['frame']])
    for side, s in (('l', 1), ('r', -1)):
        c, half, depth = EAR
        put_own(f'ear_plate_{side}', oval_plate((c[0], s * c[1], c[2]), (0, s, 0), half, depth),
                [M['steel'], M['bright']])
        c, nrm, half = CHEEK                       # the mask's cheek plate, under the goggle, toward the front
        n = Vector((nrm[0], s * nrm[1], 0.0)).normalized()
        q, _ = hit_dr(Vector((c[0], s * c[1], c[2])) + n * 3.0, -n)        # on the mask, sunk 0.13
        put_own(f'cheek_plate_{side}', oval_plate(q - n * 0.13, n, half, 0.2, bevel=0.07), [HM, M['bright']])

    # the goggles (the Agent's, its sizes from its module): a cup each side, a rim round its front; the right lens
    # the green eye light, the left dark glass
    yw = math.radians(GOGGLE_YAW)
    kr, kl = LENS_R / 0.39, LENS_R / 0.38
    for side, s in (('l', 1), ('r', -1)):
        ax = Vector((math.cos(yw), s * math.sin(yw), 0.0))
        c = Vector((GOGGLE_FRONT[0], s * GOGGLE_FRONT[1], GOGGLE_FRONT[2])) - ax * 0.86     # the cup's back
        put_own(f'goggle_cup_{side}', AH.lathe([(0, 0, 0), (CUP_R, 0, 0), (CUP_R, 0.72, 0), (0, 0.72, 0)], c, ax),
                [M['frame']])
        put_own(f'goggle_rim_{side}', AH.lathe(AH._ring_profile(RIM[0], RIM[1], 0.62, 0.86, 0, 0.08), c, ax),
                [M['edge']])
        f = LENS_FWD + LENS_OUT
        if s < 0:
            h = LENS_FWD                         # the ring stays in the rim's mouth (the Agent's place)
            put_own('goggle_halo_r', AH.lathe([(HALO[0], 0.81 + h, 0), (HALO[1], 0.81 + h, 0), (HALO[1], 0.84 + h, 0),
                                               (HALO[0], 0.84 + h, 0), (HALO[0], 0.81 + h, 0)], c, ax),
                    [M.get('guard_head_eye_dim_r', M['eye_dim'])])
            q = LENS_DIM                       # each ring's slot: the eye light (0) or the dim glow (1)
            put_own('goggle_lens_r', AH.lathe([(0, 0.74 + LENS_FWD, 0), (0.39 * kr, 0.74 + LENS_FWD, q[0]),
                                               (0.39 * kr, 0.80 + f, q[1]),
                                               (0.36 * kr, 0.88 + f, q[2]), (0.27 * kr, 0.944 + f, q[3]),
                                               (0.14 * kr, 0.975 + f, 0), (0, 0.98 + f, 0)], c, ax, crease=60.0),
                    [M.get('guard_head_eye_r', M['eye']), M['eye_dim']])
        else:
            h = LENS_FWD
            put_own('goggle_bezel_l', AH.lathe([(HALO[0], 0.76 + h, 0), (HALO[1], 0.76 + h, 0), (HALO[1], 0.8 + h, 0),
                                                (HALO[0], 0.8 + h, 0), (HALO[0], 0.76 + h, 0)], c, ax), [M['frame']])
            put_own('goggle_lens_l', AH.lathe([(0, 0.72 + LENS_FWD, 0), (0.38 * kl, 0.72 + LENS_FWD, 0),
                                               (0.38 * kl, 0.78 + f, 0),
                                               (0.35 * kl, 0.86 + f, 0), (0.26 * kl, 0.92 + f, 0),
                                               (0.13 * kl, 0.95 + f, 0), (0, 0.955 + f, 0)], c, ax, crease=60.0),
                    [M['glass']])
    o = geo.rbox('goggle_bridge', U.p((GOGGLE_FRONT[0] - 0.35, 0.0, GOGGLE_FRONT[2])), (U.s(0.6), U.s(0.5), U.s(0.2)),
                 M['frame'], bevel=U.s(0.05))
    sk.attach(o, 'head')
    out.append(o)

    # the respirator: a snout under the goggles, a cone onto the filter on the middle line
    xf, zf = FILTER
    fa = Vector((1.0, 0.0, 0.0))
    o = geo.ellipsoid('respirator', U.p((1.55, 0.0, 38.15)), (U.s(0.85), U.s(1.0), U.s(0.95)), M['mask'],
                      segs=28, rings=16)
    sk.attach(o, 'head')
    out.append(o)
    f0 = Vector((xf, 0.0, zf))
    put_own('respirator_cone', AH.lathe([(0, -0.8, 0), (0.95, -0.8, 0), (0.93, -0.45, 0), (0.8, -0.1, 0),
                                         (0.68, 0.12, 0), (0, 0.12, 0)], f0, fa), [M['edge']])
    put_own('filter', AH.lathe([(0, 0.05, 0), (0.62, 0.05, 0), (0.64, 0.1, 0), (0.64, 0.74, 0), (0, 0.74, 0)], f0, fa),
            [M['steel']])
    put_own('filter_rib', AH.lathe(AH._ring_profile(0.56, 0.7, 0.36, 0.48, 0), f0, fa), [M['edge']])
    put_own('filter_rim', AH.lathe(AH._ring_profile(0.46, 0.7, 0.7, 0.92, 0, 0.06), f0, fa), [M['bright']])
    put_own('filter_face', AH.lathe([(0, 0.66, 0), (0.48, 0.66, 0), (0.48, 0.88, 0), (0, 0.88, 0)], f0, fa),
            [M['rubber']])
    put_own('filter_ring', AH.lathe(AH._ring_profile(0.22, 0.32, 0.86, 0.9, 0), f0, fa), [M['edge']])
    put_own('filter_hub', AH.lathe([(0, 0.86, 0), (0.11, 0.86, 0), (0.11, 0.93, 0), (0, 0.93, 0)], f0, fa),
            [M['edge']])

    # the hose's socket in the drape's back, where the body's hose ends: a collar round it; the empty at the plug
    plug, d = _body_hose()
    plug, d = Vector(plug), Vector(d).normalized()
    p, _ = hit_dr(plug + d * 3.0, -d)
    t_out = (p - plug).dot(d) if p is not None else 0.0
    put_own('hose_socket_collar', AH.lathe([(0.34, -0.15, 0), (0.42, -0.15, 0), (0.42, t_out + 0.12, 0),
                                            (0.38, t_out + 0.18, 0), (0.34, t_out + 0.18, 0), (0.34, -0.15, 0)],
                                           plug, d), [M['edge']])
    e = geo.empty('_hose_socket')
    e.parent = sk.obj['head']
    e.location = U.p(plug) - sk.rest['head']
    e.rotation_euler = Vector((0, 0, 1)).rotation_difference(d).to_euler()
    out.append(e)
    return out
