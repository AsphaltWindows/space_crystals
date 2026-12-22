"""The Syndicate Grenadier's head (component): the Agent's hood (`agent_head`) worn level and 0.3 su lower, with the
Grenadier's goggles on a wide band and its respirator's filter set lower: the hood (the rubberised helmet in a satin
dark charcoal), the moulded mask, the two eyepieces (the right lens the one green eye light, the left lens dark), the
band round the hood through a slider at each eyepiece, the respirator's snout and its one round filter, the padded
cowl round the hood's foot, the neck sleeve and flange, and the socket where the pack's hose plugs in
(`_hose_socket`).

Shared with the Agent (agent_head, imported, not copied): the whole head is built by the Agent's own `build`, on a
private instance of its module (`_agent_head`: the shared module is not touched) set for the Grenadier: the head
level (PITCH 0: the head frame's mask edges, band plane and seams level; the shell's tables are in the model frame
and keep the Agent's form), the eyepieces lower (GOGGLE_FRONT) and tilted 8 degrees up (GOGGLE_TILT, the Agent's 2),
the hose's end from the Grenadier's body. Its shell (the hood fitted to the Agent's views), mask, cups, rims, lenses
(0.56 round: the eye holds at game size, the Agent's assembly review of 2026-12-22), halo, bridge, seams, neck
sleeve and flange and the socket are the Agent's. Then it removes what the Grenadier's views draw differently (and
stops if any of those parts is missing from the Agent's head: REMOVE) and builds it here: the goggles' side frames
and their glass (the Grenadier's views draw none), the band and its buckles, the filter and its cone, the nape roll
and its clips (under the cowl); adds the cowl (`cowl`), a ring round each eyepiece's barrel and the lens's dim green glow on the right
rim's rounded front (`goggle_glow_r`, the kit's `eye_dim`: the front view lights that rim green); and moves the
whole head down HEAD_DROP (read from the body: the collar ring and the hose's end come down with it).

Look: the views the user approved on 2026-12-18 (scratch views/grenadier/body_final), in the Agent's views' frame
(31.8 px per su; the body's tools/refmap.py). Measured on them (su, model frame), against the Agent's views:
- The head stands 0.25-0.3 lower: the hood's top 40.25-40.35 (the Agent's 40.55-40.6), the lenses' middles 38.75
  (39.05), the band 38.46-39.17 level all round (the right view), the filter's middle 36.8-36.95 (37.4-37.55). As the
  kit's HEAD_FIT has it (the Grenadier's head level and 0.3 lower; the Agent's pitched 10 degrees nose up).
- The eyepieces: the lenses' middles at |y| 0.71 and 0.65 (the front view; the Agent's 0.72 and 0.65): the Agent's
  |y| 0.75 kept; the barrel seen from the side from x 1.6 to 2.35 with a ring at its back (the right view): a ring
  round each cup's back (`eyepiece_ring_*`).
- The band: 0.65 wide (the right view's 0.71 with its edges), in a dark leather (`grenadier_head_strap`, about 0.05
  linear: the views' 35-56) with an `edge` strip along each rim (BAND_RIM), round the back from each eyepiece's outer side,
  through a slider plate just behind each eyepiece (x 0.7-1.5, the right view), a tab on the back seam.
- The filter: 0.55 lower than the Agent's before the head's drop (its face's middle at 36.68: the side views draw the
  filter from 36.05 to 37.33, its middle 36.7; the front view draws it 0.15 higher, the side views followed), its
  face at x 3.06 (the right view 3.0-3.03, the left 3.05-3.1; the Agent's 3.2), 0.95 times the Agent's across (the
  rim 0.72 round, its face 0.53: the front view's outer ring 0.72, its face ring 0.53), the Agent's tilt (4 degrees
  up; its face near upright in the right view).
- The cowl: the right, left and back views draw a padded roll under the hood round its back and sides, resting on
  the collar ring and the yoke, in a matte black darker than the hood's (`grenadier_head_cowl`, about 0.022 linear:
  the views' 38-43 against the crown's 60-70). COWL and COWL_PROFILE: z 36.58-37.98, back to x -2.66
  (the side views -2.55 to -2.73 over z 36.8-37.5, -2.36 at 37.8), its half-width 1.94 at z 37.3 flaring to 2.08 at
  36.9 (the back view 1.80 at 37.5, 1.93-1.99 at 37.2, 2.0 at 37.0), its top turning into the hood at 37.9-38; its ends
  tucked into the hood beside the mask, 40 degrees round from the front. It covers the Agent's nape roll and its
  clips (removed) and the hose's socket: the hose rises into its underside (the back view: into the cowl).

Departures from the views: the eyepieces tilted 8 degrees up (the right view: level), so the green lens faces the
game's camera a little more (at 64 px per tile the lens is about one pixel: with the Agent's 2 degrees it dropped out
at 10-15% of the sub-pixel offsets in facings 5 and 6, at 7% with 8). The left view's green lens on the left
eyepiece is wrong (the front view and the design: the one green eye on the right; as the left view's blue forearm).
The lenses keep the Agent's 0.56 radius and its thin rims (the front view draws smaller
lenses, about 0.4, in thick warm rims: with the larger lens such rims would overlap over the bridge); the rims and
the filter's rim stay steel (the views paint them a warm bronze-grey: the style guide's "no brass", the shells' bronze
being the one exception, as ammunition). The cheek valves the front view draws beside the filter (about 0.35 across)
are under the 0.5 su the 4K target keeps. The Agent's hood keeps its shape: the Grenadier's views draw it about 4%
fuller across and at the back (the front view 1.86 each side at z 38 against the model's 1.75; the right view's back
-2.35 at 38.8 against -2.2), within the views' painting; its seams and mask are the Agent's.

The neck seam: the Agent's, HEAD_DROP lower (the hood's underside level at 36.85 behind x -0.29, rising forward to
the chin; the sleeve in the body's collar ring's bore from 36.4, the flange over its top under the hood); the body's
collar ring, neck and hose's end are lowered by the same HEAD_DROP. All of it hangs on the `head` joint (0.4, 0, 37.6).

The hose's socket: the body's HOSE_PLUG and HOSE_OUT (one source: the draft beside this one, else the kit's
grenadier_body), its +Z the way the hose leaves.
"""
import importlib.util
import math
import os

import bmesh
import bpy
from mathutils import Matrix, Vector

from kit import geo
from kit.components.forms import surface

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

GOGGLE_FRONT = (2.22, 0.75, 39.05)     # each rim's front middle before the drop (the Agent's 39.30): 38.75 after
GOGGLE_TILT = 8.0                      # degrees up (the Agent's 2): the eyepieces tilted toward the game's camera so
                                       # the green lens holds at 64 px in the run (the body's tools/game_check.py)
BAND = (0.46, 36.0, 0.33, 0.05)        # the band: its plane (head frame z: 39.10 before the drop, 38.80 after), the
                                       # angle round from the front where it leaves the eyepiece, half its width,
                                       # how far it stands proud
BAND_RIM = (0.08, 0.03)                # its rims: an `edge` strip along each edge, this wide, this much proud of it
SLIDER = (50.0, (0.1, 0.8, 0.74))      # the sliders: degrees round from the front, size (thick, long, tall)
FILTER = (-0.55, -0.15, 0.95)          # the filter against the Agent's (before the drop): down, back, across
# the cowl (final heights, after the drop): its middle (x, y) and half-lengths along x and y at its fullest; where its
# ends stop (degrees round from the front) and from where they tuck in toward them, by how much
COWL = ((-0.5, 0.0), (2.16, 2.0), 40.0, 75.0, 0.15)
# its section, the same all round: (x scale, y scale, z), round from the inside of its foot, out and up its roll, over
# its top into the hood; the inside straight up (under the hood and round the neck)
COWL_PROFILE = ((0.62, 0.62, 36.62), (0.80, 0.82, 36.58), (0.92, 0.97, 36.63), (0.98, 1.03, 36.75), (1.0, 1.04, 36.9),
                (1.0, 1.02, 37.1), (0.99, 0.97, 37.3), (0.98, 0.91, 37.5), (0.94, 0.88, 37.66), (0.88, 0.86, 37.8),
                (0.80, 0.82, 37.9), (0.73, 0.76, 37.97), (0.62, 0.66, 37.98))
REMOVE = ('goggle_side_l', 'goggle_side_r', 'goggle_window_l', 'goggle_window_r', 'goggle_band', 'band_buckle_l',
          'band_buckle_r', 'band_buckle_back', 'respirator_cone', 'filter_collar', 'filter', 'filter_rib',
          'filter_rim', 'filter_face', 'filter_ring', 'filter_hub', 'nape_guard', 'nape_clip_l', 'nape_clip_r')


def _sibling(name, kit_name):
    """The draft beside this one (scratch) if there is one, else the kit's module."""
    path = os.path.join(HERE, name, name + '.py')
    if os.path.exists(path):
        spec = importlib.util.spec_from_file_location('_grenadier_head_' + name, path)
        m = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(m)
        return m
    return importlib.import_module(kit_name)


BODY = _sibling('grenadier_body', 'kit.components.grenadier_body')
HEAD_DROP = BODY.HEAD_DROP


def _agent_head():
    """A private instance of the Agent's head module (kit.components.agent_head), set for the Grenadier: level, the
    eyepieces at GOGGLE_FRONT, the hose's end the Grenadier body's (raised by HEAD_DROP: the head is built at the
    Agent's height, then dropped). The shared module is left as it is."""
    from kit.components import agent_head as shared
    spec = importlib.util.spec_from_file_location('_grenadier_head_agent', shared.__file__)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    m.PITCH = 0.0
    m.ROT = Matrix.Identity(3)
    m.GOGGLE_FRONT = GOGGLE_FRONT
    m.GOGGLE_TILT = GOGGLE_TILT
    plug = Vector(BODY.HOSE_PLUG) + Vector((0.0, 0.0, HEAD_DROP))
    m._body_hose = lambda: (tuple(plug), tuple(BODY.HOSE_OUT), True)
    return m


def cowl():
    """The padded cowl round the hood's foot (base su, built before the drop): COWL_PROFILE swept round COWL's
    ellipse from one end to the other behind the neck, its ends tucked into the hood beside the mask and capped; one
    smooth mesh."""
    (xc, yc), (ax, by), end, tuck, tk = COWL
    n = int(round((360.0 - 2 * end) / 4.0))
    bm = bmesh.new()
    rings = []
    for i in range(n + 1):
        a = end + (360.0 - 2 * end) * i / n
        f = min(a, 360.0 - a)                     # degrees from the front
        u = min(1.0, max(0.0, (tuck - f) / (tuck - end)))
        k = 1.0 - tk * u * u
        t = math.radians(a)
        rings.append([bm.verts.new((xc + ax * sx * k * math.cos(t), yc + by * sy * k * math.sin(t), z + HEAD_DROP))
                      for sx, sy, z in COWL_PROFILE])
    m = len(COWL_PROFILE)
    mids = [sum((v.co for v in r), Vector()) / m for r in rings]
    for i in range(n):
        for j in range(m):
            f = bm.faces.new((rings[i][j], rings[i][(j + 1) % m], rings[i + 1][(j + 1) % m], rings[i + 1][j]))
            f.normal_update()
            if f.normal.dot(f.calc_center_median() - (mids[i] + mids[i + 1]) / 2) < 0:
                f.normal_flip()
            f.smooth = True
    for r, out in ((rings[0], mids[0] - mids[1]), (rings[-1], mids[-1] - mids[-2])):
        f = bm.faces.new([bm.verts.new(v.co) for v in r])     # its own vertices: a crisp flat end
        f.normal_update()
        if f.normal.dot(out) < 0:
            f.normal_flip()
        f.smooth = False
    return bm


def materials():
    """The hood's (the Agent's value), the band's (darker than the Agent's: the views paint it near the hood's black,
    lit at its edged rims) and the cowl's (a matte black darker than the hood: the views' 38-43 against the crown's
    60-70)."""
    return {
        'grenadier_head_strap': geo.material('grenadier_head_strap', '#403e3b', rough=0.5, metal=0.25),
        'grenadier_head_hood': geo.material('grenadier_head_hood', '#383b40', rough=0.48),
        'grenadier_head_cowl': geo.material('grenadier_head_cowl', '#292a2d', rough=0.82),
    }


def build(sk, M):
    """The head on the skeleton `sk` (rest pose), hung on the `head` joint; returns its objects."""
    U = sk.u
    AH = _agent_head()
    MA = dict(M)
    MA['agent_head_hood'], MA['agent_head_strap'] = M['grenadier_head_hood'], M['grenadier_head_strap']
    out, found = [], set()
    for o in AH.build(sk, MA):
        if o.name.split('.')[0] in REMOVE:
            found.add(o.name.split('.')[0])
            data = o.data
            bpy.data.objects.remove(o, do_unlink=True)
            if data is not None and data.users == 0:
                bpy.data.meshes.remove(data)
        else:
            out.append(o)
    if found != set(REMOVE):              # the Agent's head changed: what this module replaces is not all there
        raise RuntimeError(f'grenadier_head: not in the Agent head: {sorted(set(REMOVE) - found)}')

    def put_own(name, bm, mats):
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

    # the hood's surface, from the Agent's shell as built (base su)
    hood = next(o for o in out if o.name.split('.')[0] == 'hood')
    sb = bmesh.new()
    sb.from_mesh(hood.data)
    bmesh.ops.scale(sb, vec=Vector((1 / U.k,) * 3), verts=sb.verts)
    hit = surface(sb)

    # the eyepieces: a ring round each cup's back (the right view's barrel)
    tl, yw = math.radians(AH.GOGGLE_TILT), math.radians(AH.GOGGLE_YAW)
    for side, s in (('l', 1), ('r', -1)):
        ax = Vector((math.cos(tl) * math.cos(yw), s * math.cos(tl) * math.sin(yw), math.sin(tl)))
        c = Vector((GOGGLE_FRONT[0], s * GOGGLE_FRONT[1], GOGGLE_FRONT[2])) - ax * 0.86
        put_own(f'eyepiece_ring_{side}', AH.lathe(AH._ring_profile(AH.CUP_R - 0.02, AH.CUP_R + 0.07, 0.3, 0.46, 0,
                                                                     0.04), c, ax), [M['edge']])
        if s < 0:      # the lens's glow on the right rim's rounded front (the front view: the rim lit green round it)
            r0, r1 = AH.RIM[0] - 0.01, AH.RIM[1] - 0.005
            put_own('goggle_glow_r', AH.lathe([(r0, 0.845, 0), (r1, 0.82, 0), (r1, 0.84, 0), (r0, 0.872, 0),
                                               (r0, 0.845, 0)], c, ax), [M['eye_dim']])

    # the band: from each eyepiece's outer side round the back, level, through a slider behind each eyepiece and a
    # tab on the back seam
    zb, a0, hw, proud = BAND
    fr = AH.band_frames(hit, zb, a0, 360.0 - a0, n=96, hug=True)
    put_own('goggle_band', AH.sweep(fr, [(-0.04, -hw), (proud, -hw), (proud, hw), (-0.04, hw)]),
            [M['grenadier_head_strap']])
    rw, rp = BAND_RIM
    for nm, e in (('goggle_band_rim_t', 1), ('goggle_band_rim_b', -1)):     # its edged rims (the views' lit edges)
        put_own(nm, AH.sweep(fr, [(proud - 0.06, e * (hw - rw)), (proud + rp, e * (hw - rw)), (proud + rp, e * (hw + 0.01)),
                                  (proud - 0.06, e * (hw + 0.01))]), [M['edge']])
    ang, (st, sl, sh) = SLIDER
    for name, a in (('band_slider_l', ang), ('band_slider_r', -ang), ('band_tab_back', 180.0)):
        t = math.radians(a)
        d = AH.D((math.cos(t), math.sin(t), 0.0))
        p, nrm = hit(AH.W((0, 0, zb)) + d * 8.0, -d)
        n = nrm.normalized()
        across = AH.D((0, 0, 1)).cross(n).normalized()
        rot = Matrix((n, across, n.cross(across))).transposed()
        size = (st, sl, sh) if 'slider' in name else (st, 0.3, sh * 0.9)
        o = geo.rbox(name, U.p(p + n * (proud + size[0] / 2 - 0.02)), tuple(U.s(v) for v in size), M['edge'],
                     bevel=U.s(0.035), rot=rot)
        sk.attach(o, 'head')
        out.append(o)

    # the respirator's filter and its cone, lower and a little back, wider (FILTER), the Agent's tilt
    dz, dx, kr = FILTER
    fa = Vector((math.cos(math.radians(4.0)), 0.0, math.sin(math.radians(4.0))))
    fx = 1.85 + dx
    f0 = Vector((fx, 0.0, 37.55 + dz - fx * fa.z / fa.x))
    cone = AH.lathe([(0, -1.0, 0), (1.02 * kr, -1.0, 0), (0.98 * kr, -0.55, 0), (0.82 * kr, -0.1, 0),
                     (0.66 * kr, 0.3, 0), (0, 0.3, 0)], f0, fa)
    zc = f0.z
    for v in cone.verts:                 # its lower half pressed up toward the chin
        if v.co.z < zc:
            v.co.z = zc - (zc - v.co.z) * 0.52
    put_own('respirator_cone', cone, [M['edge']])
    put_own('filter_collar', AH.lathe([(0, 0, 0), (0.6 * kr, 0, 0), (0.62 * kr, 0.38, 0), (0, 0.38, 0)], f0, fa),
            [M['edge']])
    put_own('filter', AH.lathe([(0, 0.3, 0), (0.7 * kr, 0.3, 0), (0.72 * kr, 0.36, 0), (0.72 * kr, 1.12, 0),
                                (0, 1.12, 0)], f0, fa), [M['steel']])
    put_own('filter_rib', AH.lathe(AH._ring_profile(0.6 * kr, 0.76 * kr, 0.66, 0.78, 0), f0, fa), [M['edge']])
    put_own('filter_rim', AH.lathe(AH._ring_profile(0.52 * kr, 0.76 * kr, 1.08, 1.36, 0, 0.06), f0, fa),
            [M['bright']])
    put_own('filter_face', AH.lathe([(0, 1.0, 0), (0.56 * kr, 1.0, 0), (0.56 * kr, 1.3, 0), (0, 1.3, 0)], f0, fa),
            [M['rubber']])
    put_own('filter_ring', AH.lathe(AH._ring_profile(0.26 * kr, 0.36 * kr, 1.28, 1.33, 0), f0, fa), [M['edge']])
    put_own('filter_hub', AH.lathe([(0, 1.28, 0), (0.12 * kr, 1.28, 0), (0.12 * kr, 1.35, 0), (0, 1.35, 0)], f0, fa),
            [M['edge']])
    sb.free()

    # the padded cowl round the hood's foot (the right, left and back views), in the hood's material, over the
    # Agent's nape roll and its clips (removed)
    put_own('cowl', cowl(), [M['grenadier_head_cowl']])

    # the whole head down HEAD_DROP (the body's collar ring, neck and hose's end come down with it)
    T = Matrix.Translation((0.0, 0.0, -HEAD_DROP * U.k))
    for o in out:
        if o.type == 'MESH':
            o.data.transform(T)
        else:
            o.location.z -= HEAD_DROP * U.k
    return out
