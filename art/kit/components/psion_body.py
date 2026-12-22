"""The Psion's body (component): the Colonists' figure (the Legionnaire's species) in the Psion's own armour, from the
neck down. The head with its hair, the tail and the glaive are components of their own.

Look: the views the user approved on 2026-12-18 (the body, hands down: front, right, back, left, top), with the
user's notes at approval: the head faces straight ahead (the right view's; the left view has it turned), the tail is
the Colonists' (another component). A tall, muscular man (the user rejected a feminine physique: broad chest and
shoulders, narrow hips) in the dark violet suit, with pearl-white armour:
- a guard over each shoulder and upper arm: a pearl dome over the shoulder, a broad player-colour band round its
  lower part, three pearl lames below it, each wider than the one above, crossed player-colour laces on them;
- a cuirass shaped on the chest and belly (it follows the muscles under it), a player-colour V from collarbone to
  collarbone down to a point at the breastbone, a player-colour strip down the belly in three rows of two (dark
  grooves between); a back plate with a player-colour V; a high dark collar;
- a dark belt with a buckle, a short skirt of three tiers of pearl plates (tassets) from under the belt over the hips
  and the tops of the thighs, closed in front, open behind between two stacks over the seat for the tail, one short
  plate over the tail's root under the belt (the user, 2026-12-22), the tail coming out from under it;
- pearl bracers on the outside of the forearms, dark gloves; a pearl plate on the outside of each thigh, a round
  knee cap, a shin guard wrapping the front and the outside of the shin, pearl boots on dark soles under a cuff.
Player colour (style_guide.md > Colonists, briefs/psion.md > Materials): the guards' bands and laces, the chest V and
the belly strip, the back V.

Measured on the views (refscale.py, colrows.py): heights from the front and back views; widths from the front and
back views; depths from the right view (the left view shows the trunk turned toward the viewer and draws the
guards 0.4-1.0 su further forward: the right view governs). The views centre the head's top (compose.py), not the body: the body lies 0.45
su to its right in the front view and about 0.9 su forward in the right view (the hair hangs behind the head). The
views' heights are the stance's: the trunk's armour sits 0.4 su higher at rest (the stance drops the pelvis 0.4).

How: the suit is the Colonist body's anatomy (colonist_body: the torso, the arms, the legs, the boots, its cuts and
shingles), but for narrower hips under the belt; all of it dark but the boots. The cuirass, the back plate, the belt,
the bracers, the thigh plates and the shin guards are plates shaped on the suit's own surface (`plate`): the region
of its faces, cut clean along planes, lifted a little off it and thickened, its rim a wall with a sharp lit edge.
The guards, the skirt, the collar and the cuffs are shells (kit.legionnaire.shell). Each guard hangs on a joint of its
own at the shoulder (`guard_l`, `guard_r`, children of the chest) that follows the upper arm part way, and each half
of the skirt on one over the hip under the belt (`skirt_l`, `skirt_r`, children of the pelvis, at SKIRT_PIVOT) that
follows the thigh 1:1 once it swings past the idle's own 17.5 degrees (`follow`, to call after every pose: the idle
level, the run without the thighs through it): JOINTS, added by `build` when the skeleton lacks them. The plates are
shaded by their faces' areas (a WeightedNormal modifier), so the cuts' slivers leave no flecks.

The shoulder girdle stands back (`set_back`, SET_BACK 0.8): the right view carries the head, neck, guards and arms
0.8 su behind the biped's places on a trunk and legs that match it (the second review). `set_back(sk)` moves the
joints `neck`, `shoulder_l/r` (so `head` and the arms) back before anything is attached; `rest(side)` gives the
shifted arm places. It is one shared function: the head's builder and the assembly call `psion_body.set_back(sk)`
first (it marks the skeleton, so a second call does nothing).

The head (stance, base su; the head joint at (-0.35, 0, 30.2)): the neck (head's skin) a capsule from (0.25, 27.2)
up to its top (-0.1, 0, 30.8), 1.15 thick (its dome to z 31.95; above z 30 its back at x -1.25, its front 1.13). The
collar a funnel round it up to z 30.75, its front x 1.94 (z 29.5), 1.69 (30.0), 1.44 (30.5), 1.37 (30.7), its back
-1.56 to -1.66. The trapezius from the neck to under the guards' inner rims (its top z 30.3 at |y| 1.5, 29.8 at 2.5).
The guards' tops at 29.75, their inner sides at |y| 3.25 (z 29.5), 2.5 (29.0), 2.25 (28.5), from x -2.4 to 0.95. The
back plate's top at 27.85, its face at x -2.6 (z 27.5), -2.9 (27.0), -2.95 (26.0), -2.65 (25.0); the cuirass's top at
27.85 in the middle, its front at x 2.85 (z 27.5), 3.15 (27.0 to 26.5), 2.85 (25.0).

Materials: the plates are the faction's satin pearl (`psion_body_pearl`, colonists.psion_materials()'s pearl_satin:
PEARL, rough 0.5, coat 0.15 at 0.4); the glaive's and the head's plates should use the same.

Pose: the views stand in the Psion's idle (`build(..., stand=True)`: the left foot forward, the right back), the arms
hanging straight under the guards (ARMS). Show it with live.show(..., pose='rest', stand=True): pose='views' lays the
generic views_pose over it. `run=k` poses frame k of the biped's run (the skirt following).

For the assembly (not built here):
- biped.animate calls `extra()` before it poses the arms: the guards' and the skirt's `follow` must run after the
  arms and legs are posed (in the assembly's own frame loop), or the guards lag a frame behind the arms.
- Use the Psion's own stance (build's `stand`), not biped.stance.
- colonist_tail's pearl ring (z 18.65-20.55 at x -1.75) cuts through the belt's back; the views show none: drop it.
- The tail (colonist_unit.tail_build) clears the short plate (it rides on the joint `tail`: 0.1 su) and both stacks
  (REAR_END) at the idle and in every frame of the assembly's run with no turn of its own (checked with
  `build(..., tail=True, unit_run=k)`; least 0.18 su, but 0.03 in frame 1, where the right half swings back 27
  degrees with the trailing thigh): the assembly's TAIL_LEFT is no longer needed; a TAIL_GIVE of 0.1 degree per
  degree of that swing (-2.7 in frame 1) gives 0.2.
  The tail's skin is M['skin'] #5d6480; the head and neck use #4a5878 (`psion_body_skin`): one of them should change.
- The glaive's hands: `build(..., fist=True)` gives fists (the hands' elements set back with the arms).
- The skirt's left flap laps over the right; in the run's frame 5 the right thigh, swung forward, shows below the
  lifted right flap in front of the left flap's lap (a thigh under a hem, not through a plate).

Places in base su at the biped's rest pose: front +X, the figure's left +Y.
"""
import math

import bmesh
from mathutils import Matrix, Quaternion, Vector

from kit import biped, geo
from kit import legionnaire as L
from kit.components import colonist_body as CB
from kit.components.forms import around, cap, cut, ell, field, lerp, mesh, paint, ramp, slice_plane

P, T, D = 0, 1, 2            # a plate's material slots: pearl, player colour, dark

SKIRT_PIVOT = 19.5            # the skirt's halves turn about the hips' line raised to here, under the belt: their tops
# stay under it as they swing
SET_BACK = 0.8      # su: the Psion carries his shoulders, neck and head this far behind the biped's (the right view:
# with the trunk and legs on the view's, the head, the guards and the arms' tops stood 0.8 su forward of it)
ARM_JOINTS = ('shoulder', 'elbow', 'wrist')


def rest(side):
    """The biped's rest places for one side (base su), the arm's set back (SET_BACK)."""
    r = dict(biped.rest(side))
    for j in ARM_JOINTS:
        x, y, z = r[j]
        r[j] = (x - SET_BACK, y, z)
    return r


def set_back(sk):
    """The neck's and the arms' rest places SET_BACK behind the biped's: call once on a new skeleton, before anything
    is attached to it (the body, the head and the unit's assembly all call it; it is done once)."""
    if getattr(sk, 'psion_set_back', False):
        return
    off = Vector((-SET_BACK * sk.u.k, 0.0, 0.0))
    for top in ('neck', 'shoulder_l', 'shoulder_r'):
        sk.obj[top].location = sk.obj[top].location + off
        sk.rest_loc[top] = sk.obj[top].location.copy()          # so sk.reset() keeps it
    for n in ('neck', 'head') + tuple(f'{j}_{s}' for j in ARM_JOINTS for s in 'lr'):
        sk.rest[n] = sk.rest[n] + off                           # attach() and ik() read these
    sk.psion_set_back = True


def _back(elems):
    """Metaball elements moved SET_BACK back (an arm's, a hand's)."""
    d = Vector((-SET_BACK, 0.0, 0.0))
    out = []
    for kind, c, r, rot in elems:
        out.append((kind, (c[0] + d, c[1] + d) if kind == 'CAPSULE' else c + d, r, rot))
    return out


JOINTS = [(f'guard_{side}', rest(side)['shoulder'], 'chest') for side, _ in biped.SIDES] + \
         [(f'skirt_{side}', tuple(biped.rest(side)['hip'])[:2] + (SKIRT_PIVOT,), 'pelvis') for side, _ in biped.SIDES]
GUARD_FOLLOW = 0.7           # of the upper arm's swing
SKIRT_FOLLOW, SKIRT_SLACK = 1.0, 17.5    # of the thigh's swing past SKIRT_SLACK degrees: the idle's (its left thigh
# 17.4) leaves the skirt level, as the views stand; in the run (the thighs up to 45) the half keeps up with its thigh


def _satin():
    m = geo.material('psion_body_pearl', L.PEARL, rough=0.5, coat=0.15)
    next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED').inputs['Coat Roughness'].default_value = 0.4
    return m


def materials():
    return {
        'psion_body_skin': geo.material('psion_body_skin', '#4a5878', rough=0.52),   # the head's skin (psion_head)
        # the plates: the faction's pearl, satin (colonists.psion_materials()'s pearl_satin: the views' shading range)
        'psion_body_pearl': _satin(),
        # the shade under a lame's or a tier's edge: a soft grey-violet line, not a black one
        'psion_body_step': geo.material('psion_body_step', '#5e586a', rough=0.6),
    }
ARMS = (4.5, -0.5)           # the views' arms: degrees out, forward (back): hanging straight under the guards
ANKLES = {'l': (2.45, 3.15, biped.ANKLE_Z), 'r': (-3.2, -3.2, biped.ANKLE_Z)}   # the views' feet (the biped's idle:
# (3.0, 2.9) and (-2.8, -3.1)): a little wider and, against the trunk, about half a su further back
SOLE = 0.4                   # the boots' dark soles, su thick (the views)
# The render stage (approved by the user 2026-12-22): the boots' detail at 0.5 su or more that every view draws
ANKLE_CUFF = (2.45, 3.15, 0.1, 0.2)   # the pearl cuff round the ankle: z from, to; off the shin; thick (views: 0.8 tall)
INSTEP = (0.3, 2.3, 0.72, 0.14, 1.05)  # the plate over the instep: x past the ankle from, to; half width; thick; its
                                      # sides' foot (z): a plate laid on the boot, as the views draw it (the right view)


# -- the suit ---------------------------------------------------------------------------------------------------------

def torso_elems():
    """The Colonist's trunk, the hips drawn in under the belt (the views: the belt 5.5 su across, the Colonist's hips
    7), the flanks fuller down to the waist (the views: 5.5 su across the suit at z 22-23, the Colonist 4.7): a
    straight, thick trunk; the pectorals broad and flat, the ribs' sides straight down from the armpits (the views:
    5.8 su across the cuirass from z 26 down to 23.5))."""
    e = []
    for kind, c, r, rot in CB.torso_elems():
        if kind == 'ELLIPSOID' and abs(c.z - 19.0) < 0.01 and abs(abs(c.y) - 2.4) < 0.01:      # the hip
            c, r = Vector((c.x, math.copysign(1.95, c.y), 18.4)), Vector((1.15, 1.0, 1.2))
        elif kind == 'ELLIPSOID' and abs(c.z - 20.9) < 0.01:                                  # the oblique
            c, r = Vector((c.x, math.copysign(1.6, c.y), c.z)), r
        elif kind == 'ELLIPSOID' and abs(c.z - 26.3) < 0.01:          # the pectoral: a man's, broad and flat
            c, r, rot = Vector((1.2, math.copysign(1.35, c.y), 26.6)), Vector((0.8, 1.6, 1.1)), None
        e.append((kind, c, r, rot))
    e.append(ell((1.2, 0.0, 26.5), (0.85, 1.3, 1.35)))                                        # the breastbone
    for s in (1, -1):
        e.append(ell((0.0, s * 1.95, 22.7), (1.2, 0.85, 1.8)))                                # the flank
        e.append(ell((-0.2, s * 1.9, 24.7), (1.1, 1.0, 1.5)))        # the ribs' side: the flanks, no mound in front
        e.append(cap((-0.4, s * 0.9, 30.2), (-0.5, s * 3.2, 29.0), 0.75))   # trapezius: the neck into the shoulder,
        # under the guard's inner rim (the views: 5.5 su across at z 30 with the hair, no gap to the guards)
    return e


def arm_elems(side):
    """The Colonist's arm, the upper arm heavier (the views: 2.5 su across below the guard, the Colonist's 1.9)."""
    s = 1 if side == 'l' else -1
    r = rest(side)
    sh, el, wr = Vector(r['shoulder']), Vector(r['elbow']), Vector(r['wrist'])
    out = Vector((0, s * 0.22, 0))
    return [
        ell(sh + Vector((-0.1, s * 0.15, -0.6)), (0.95, 0.95, 1.2)),            # deltoid, inside the guard
        cap(sh + Vector((0, 0, -0.6)), el, 1.0),                                 # upper arm
        ell(lerp(sh, el, 0.62) + Vector((0.5, 0, 0)) + out, (0.85, 0.85, 1.75)),    # biceps
        ell(lerp(sh, el, 0.55) + Vector((-0.55, 0, 0)) + out, (0.9, 0.95, 1.95)),   # triceps (both low, where
        # they show under the guard)
        cap(el, wr, 0.6),                                                        # forearm
        ell(lerp(el, wr, 0.28), (0.72, 0.8, 1.6)),     # forearm muscle (the views: the forearm 1.6 su both ways)
    ]


def leg_elems(side):
    """The Colonist's leg, the thigh's outside drawn in under the skirt (its tiers 7.6 su across at their feet)."""
    s = 1 if side == 'l' else -1
    e = CB.leg_elems(side)
    kind, c, r, rot = e[0]
    e[0] = (kind, c + Vector((0, -s * 0.1, 0)), Vector((r.x - 0.2, 1.3, r.z)), rot)   # top of the thigh
    kind, c, r, rot = e[2]
    hp, kn = Vector(biped.rest(side)['hip']), Vector(biped.rest(side)['knee'])
    e[2] = (kind, c + Vector((-0.1, -s * 0.27, 0)) + (kn - hp) * 0.08, Vector((1.15, 1.0, 2.7)), rot)  # quadriceps,
    # its top lower (the idle's forward thigh clear inside the skirt's side)
    return e


def hand_elems(side):
    """A relaxed hand, the fingers curled toward the palm (the views: from the cuff at the bracer's foot to about z
    15, 1.4 su across)."""
    s = 1 if side == 'l' else -1
    wr = Vector(rest(side)['wrist'])
    return [ell(wr + Vector((0.0, 0, -0.8)), (0.72, 0.66, 0.95)),              # palm
            ell(wr + Vector((0.45, -s * 0.05, -1.55)), (0.45, 0.6, 0.62)),      # the curled fingers
            ell(wr + Vector((0.6, -s * 0.3, -0.7)), (0.28, 0.28, 0.55), (0, -15, 0))]   # thumb


# -- plates on the suit -----------------------------------------------------------------------------------------------

def raise_faces(bm, faces, depth, wall=None):
    """Extrude the region `faces` and move it `depth` su out along its normals: a plate's face standing proud, walls
    round it (slot `wall`, else each wall its own face's), the edges between them sharp. Returns the top faces."""
    faces = list(faces)
    if not faces:
        return []
    slots = {f.index: f.material_index for f in faces}
    ret = bmesh.ops.extrude_face_region(bm, geom=faces)
    bmesh.ops.delete(bm, geom=faces, context='FACES')
    verts = [v for v in ret['geom'] if isinstance(v, bmesh.types.BMVert)]
    moved = set(verts)
    linked = {f for v in verts for f in v.link_faces}
    top = {f for f in linked if all(v in moved for v in f.verts)}
    bm.normal_update()
    moves = []
    for v in verts:     # along the faces' normals, weighted by their areas (a cut's sliver has no say)
        n = sum((f.normal * f.calc_area() for f in v.link_faces if f in top), Vector())
        moves.append((v, n.normalized() if n.length > 1e-9 else v.normal))
    for v, n in moves:
        v.co += n * depth
    for f in linked - top:
        if wall is not None:
            f.material_index = wall
        else:
            near = [g for e in f.edges for g in e.link_faces if g in top]
            if near:
                f.material_index = near[0].material_index
    for e in {e for f in top for e in f.edges}:
        if any(g not in top for g in e.link_faces):
            e.smooth = False
    return list(top)


RIGID = True                  # the trunk's plates made rigid (smooth_plate)


def smooth_plate(bm, n, where, k=0.5):
    """The surface a plate is cut from made rigid where `where(co)` holds: smoothed across (x and y only, its heights
    kept) `n` times, outward only (it bridges the muscles' valleys, the spine's furrow, and never sinks under a bulge
    of the suit), so the plate no longer follows their waves and its cut rims run level in depth."""
    bm.normal_update()
    vs = [v for v in bm.verts if where(v.co) and abs(v.normal.z) < 0.5]     # its upright parts only
    nrm = {}
    for v in vs:
        h = Vector((v.normal.x, v.normal.y, 0.0))
        nrm[v] = h.normalized() if h.length > 1e-6 else h
    for _ in range(n):
        new = []
        for v in vs:
            nb = [e.other_vert(v) for e in v.link_edges]
            m = sum((u.co for u in nb), Vector()) / len(nb)
            d = Vector((k * (m.x - v.co.x), k * (m.y - v.co.y), 0.0))
            dn = d.dot(nrm[v])
            if dn < 0.0:
                d -= dn * nrm[v]
            new.append((v, v.co + d))
        for v, c in new:
            v.co = c


def plate(src, keep, cuts, gap, thick, rule=lambda c: P, smooth=None):
    """A plate lying on the surface `src` (BMesh, base su): its faces whose centre `keep` accepts, after cutting a
    copy along the planes `cuts` [(point, normal, where), ...] so its rim runs clean; lifted `gap` off the surface,
    made `thick` thick (walls round its rim) and coloured by `rule(centre)`; `smooth` (passes, where): the surface
    made rigid there first (`smooth_plate`)."""
    bm = src.copy()
    if smooth and RIGID:
        smooth_plate(bm, *smooth)
    for co, no, where in cuts:
        slice_plane(bm, co, no, where)
    bmesh.ops.dissolve_degenerate(bm, dist=0.01, edges=bm.edges[:])    # the cuts' slivers
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if not keep(f.calc_center_median())], context='FACES')
    for f in bm.faces:                  # coloured where it lies on the surface, so the colours keep the cuts' lines
        f.material_index = rule(f.calc_center_median())
    for _ in range(2):      # a sliver takes its neighbours' colour (by the length of their shared edges; the grooves
        for f in bm.faces:  # kept)
            if f.material_index == D or f.calc_area() > 0.004:
                continue
            votes = {}
            for e in f.edges:
                for g in e.link_faces:
                    if g is not f and g.material_index != D:
                        votes[g.material_index] = votes.get(g.material_index, 0.0) + e.calc_length()
            if votes:
                f.material_index = max(votes, key=votes.get)
    for f in [f for f in bm.faces if f.material_index == T]:     # a stray fleck of colour: the plate's own
        if sum(1 for e in f.edges for g in e.link_faces if g is not f and g.material_index == T) < 2:
            f.material_index = P
    bm.normal_update()
    lift = []
    for v in bm.verts:                  # off the surface along its normal, weighted by the faces' areas
        n = sum((f.normal * f.calc_area() for f in v.link_faces), Vector())
        lift.append((v, n.normalized() if n.length > 1e-12 else v.normal))
    for v, n in lift:
        v.co += n * gap
    raise_faces(bm, bm.faces, thick)
    return bm


def line_cuts(table, where, sides=(1, -1)):
    """The planes along a line drawn on the front view, [(|y|, z), ...], on both sides: plate cuts."""
    out = []
    for s in sides:
        for (y0, z0), (y1, z1) in zip(table, table[1:]):
            out.append(((0.0, s * y0, z0), (0.0, -s * (z1 - z0), y1 - y0), where))
    return out


def ring_cuts(axis, s, angles, where):
    """Vertical planes through a vertical limb axis (x, y) at the angles round it (0 its front, 90 its outside)."""
    out = []
    for a in angles:
        r = math.radians(a)
        out.append(((axis[0], axis[1], 0.0), (-s * math.sin(r), math.cos(r), 0.0), where))
    return out


def _turn(a, b):
    return (a - b + 180) % 360 - 180


def limb_plate(src, axis, s, a0, a1, z0, z1, gap=0.06, thick=0.2):
    """A plate round a vertical limb (its axis at (x, y)) from angle a0 to a1 and height z0 to z1."""
    mid = (a0 + a1) / 2

    def near(c, half=(a1 - a0) / 2 + 40):
        return abs(_turn(around(c, axis[0], axis[1], s), mid)) < half and z0 - 1.0 < c.z < z1 + 1.0

    def keep(c):
        return abs(_turn(around(c, axis[0], axis[1], s), mid)) < (a1 - a0) / 2 and z0 < c.z < z1
    cuts = [((0, 0, z0), (0, 0, 1), near), ((0, 0, z1), (0, 0, 1), near)]
    cuts += ring_cuts(axis, s, (a0, a1), near)
    return plate(src, keep, cuts, gap, thick)


# -- the trunk's plates -------------------------------------------------------------------------------------------

CUIRASS_X = 0.2               # the cuirass covers the trunk in front of this, the back plate behind -CUIRASS_X
CUIRASS_TOP = [(0.0, 28.05), (1.3, 28.15), (2.2, 28.45), (3.4, 28.7)]      # its top edge round the collar, by |y|
CUIRASS_FOOT = 20.65          # its foot, under the belt
BELLY_HALF = 2.15             # the belly's plate, below the chest's: its half width
CUIRASS_LOW = [(BELLY_HALF, 24.4), (2.35, 25.4), (2.75, 26.0), (3.2, 26.4), (4.0, 27.2)]   # the chest's foot at the
# sides: it narrows under the pectorals (the views, posed: 4.6 su across at z 25, 4.1 at 24, the dark suit beside it)
V_TOP, V_POINT, V_HALF = 27.75, 24.7, 2.85                # the chest's V: its top, its point, its half width at the top
ABDOMEN = [(20.8, 1.15), (22.4, 1.6), (23.4, 1.7), (24.15, 1.65)]     # the belly strip's half width by z
ABD_TOP, ABD_FOOT = 24.15, 20.85
GROOVES = (23.0, 21.95)       # between its rows; the cuirass splits at the upper one (chest above, spine below)
GROOVE = 0.05
BACK_X = 0.05                 # the back plate covers the trunk behind this, round its sides
BACK_FLARE = (1.8, 0.25)      # and flares out past |y| 1.8 by a quarter at its top (the views: 6.9 su across at z 26,
# the trunk 5.6), less toward its foot (6.0 at 24)
BACK_TOP = 28.1
BACK_LO = [(0.0, 23.45), (2.0, 23.4), (3.4, 22.85)]          # the back plate's foot, by |y|
BACK_V = (27.45, 24.4, 2.6)    # the back's V: top, point, half width at the top


def in_cuirass(c):
    y, z = abs(c.y), c.z
    if c.x < CUIRASS_X or z < CUIRASS_FOOT or z > ramp(y, CUIRASS_TOP):
        return False
    return y < BELLY_HALF or z > ramp(y, CUIRASS_LOW)


def paint_cuirass(c):
    y, z = abs(c.y), c.z
    if V_POINT + y * (V_TOP - V_POINT) / V_HALF <= z <= V_TOP:
        return T
    if ABD_FOOT <= z <= ABD_TOP and y < ramp(z, ABDOMEN):
        if y < GROOVE or any(abs(z - g) < GROOVE for g in GROOVES):
            return D
        return T
    return P


BACK_EDGE = (25.0, 0.4)       # below this its front edge draws back 0.4 su per su (its foot's corners hidden from
# the front, as the views')


def back_x(z):
    return BACK_X - BACK_EDGE[1] * max(0.0, BACK_EDGE[0] - z)


def in_back(c):
    y, z = abs(c.y), c.z
    return c.x < back_x(z) and ramp(y, BACK_LO) < z < BACK_TOP


def paint_back(c):
    top, point, half = BACK_V
    y, z = abs(c.y), c.z
    return T if point + y * (top - point) / half <= z <= top else P


def trunk_plates(torso):
    """The cuirass (its chest part on the chest, its belly part on the spine) and the back plate, BMeshes."""
    front = lambda c: c.x > 0
    back = lambda c: c.x < BACK_X + 0.3
    cuts = [((CUIRASS_X, 0, 0), (1, 0, 0), lambda c: c.z > 19.5),
            ((0, 0, CUIRASS_FOOT), (0, 0, 1), front)]
    cuts += line_cuts(CUIRASS_TOP, lambda c: c.x > -0.5 and c.z > 26.5)
    cuts += line_cuts(CUIRASS_LOW, lambda c: c.x > -0.5 and CUIRASS_LOW[0][1] - 1.0 < c.z < CUIRASS_LOW[-1][1] + 0.5)
    cuts += [((0, s * BELLY_HALF, 0), (0, 1, 0), lambda c: front(c) and c.z < CUIRASS_LOW[0][1] + 0.2)
             for s in (1, -1)]
    # the paint's lines, cut clean too
    cuts += line_cuts([(0.0, V_POINT), (V_HALF, V_TOP)], front)
    cuts += [((0, 0, V_TOP), (0, 0, 1), front), ((0, 0, ABD_TOP), (0, 0, 1), front),
             ((0, 0, ABD_FOOT), (0, 0, 1), front)]
    cuts += line_cuts([(w, z) for z, w in ABDOMEN], lambda c: front(c) and c.z < ABD_TOP + 0.3)
    for g in GROOVES:
        cuts += [((0, 0, g - GROOVE), (0, 0, 1), front), ((0, 0, g + GROOVE), (0, 0, 1), front)]
    cuts += [((0, s * GROOVE, 0), (0, 1, 0), lambda c: front(c) and c.z < ABD_TOP + 0.3) for s in (1, -1)]
    cuirass = plate(torso, in_cuirass, cuts, 0.08, 0.25, paint_cuirass)
    raise_faces(cuirass, [f for f in cuirass.faces if f.material_index == T and f.normal.x > 0.2], 0.07, wall=T)
    chest_lift(cuirass)
    top, point, half = BACK_V
    cuts = [((BACK_X, 0, 0), (1, 0, 0), lambda c: c.z > BACK_EDGE[0] - 0.5),
            ((BACK_X, 0, BACK_EDGE[0]), (1, 0, -BACK_EDGE[1]), lambda c: 21.5 < c.z < BACK_EDGE[0] + 0.5),
            ((0, 0, BACK_TOP), (0, 0, 1), back)]
    cuts += line_cuts(BACK_LO, back)
    cuts += line_cuts([(0.0, point), (half, top)], back) + [((0, 0, top), (0, 0, 1), back)]
    bp = plate(torso, in_back, cuts, 0.08, 0.2, paint_back, smooth=(8, lambda c: c.x < 0.8 and 21.5 < c.z < 25.5))
    raise_faces(bp, [f for f in bp.faces if f.material_index == T and f.normal.x < -0.2], 0.07, wall=T)
    y0, k = BACK_FLARE
    for v in bp.verts:
        if abs(v.co.y) > y0:
            kz = 0.4 + 0.6 * min(1.0, max(0.0, (v.co.z - 23.7) / 3.1))
            v.co.y += math.copysign((abs(v.co.y) - y0) * k * kz, v.co.y)
    return cuirass, bp


COLLAR = (0.2, 31.15)         # the collar's axis' top: x, z (the views, posed: up under the chin, 30.75)
# Its section (t, front-back radius, side radius, its middle's shift forward), the axis from (0.2, 27.4): a funnel, wide
# into the cuirass, its front sloping back to the throat and its back over the neck's (the right view, posed, trunk
# aligned: the front 1.95 at z 29.5, 1.7 at 30, the neck's 1.35 at 30.5; the back -1.35 to -1.45).
COLLAR_PROFILE = [(0.0, 1.55, 2.3, 0.0), (0.53, 1.6, 1.53, -0.08), (0.67, 1.55, 1.47, -0.09), (0.8, 1.41, 1.41, -0.19),
                  (0.93, 1.29, 1.35, -0.27), (1.0, 1.26, 1.32, -0.3)]
NECK = (0.7 - SET_BACK, 0, 31.2, 1.15)   # the neck's top (inside the head) and radius: a thick neck (the brief),
# sloping back from its foot (0.25, 27.6) as the view's
CHEST = (0.45, 25.8, 27.4, 28.6)  # the plate's proud chest: forward by up to 0.45 su at z 27.4, from 25.8 to 28.6 (the
# right view: the chest's front 0.4-0.6 su deeper at z 26.5-28 than the suit's; the plate's, not the muscles': a man's
# chest, deepest under the collarbones)


def chest_lift(bm):
    d, z0, zp, z1 = CHEST
    for v in bm.verts:
        x, y, z = v.co
        if x <= 0 or not z0 < z < z1:
            continue
        t = (z - z0) / (zp - z0) if z < zp else (z1 - z) / (z1 - zp)
        v.co.x += d * (3 * t * t - 2 * t ** 3) * max(0.0, 1 - (abs(y) / 3.2) ** 2)


BELT_LO = (19.47, 0.054)      # the belt's lower edge: z at x 0 and its rise per su forward (the views, posed: 19.2
BELT_HI = (20.58, 0.098)      # in front, 18.95 behind), its top (20.2 in front, 19.85 behind)


def belt(torso):
    def z_lo(c):
        return BELT_LO[0] + BELT_LO[1] * c.x

    def z_hi(c):
        return BELT_HI[0] + BELT_HI[1] * c.x

    def keep(c):
        return z_lo(c) < c.z < z_hi(c)
    near = lambda c: 18.0 < c.z < 21.5
    cuts = [((0, 0, BELT_LO[0]), (-BELT_LO[1], 0, 1), near), ((0, 0, BELT_HI[0]), (-BELT_HI[1], 0, 1), near)]
    bm = plate(torso, keep, cuts, 0.34, 0.22, smooth=(10, lambda c: 18.0 < c.z < 21.8))
    for v in bm.verts:      # standing off only where it passes over the cuirass's foot, in front; on the body elsewhere
        k = max(min(max(-v.co.x / 0.5, 0.0), 1.0), min(max((abs(v.co.y) - 2.3) / 0.5, 0.0), 1.0))
        d = Vector((v.co.x - 0.1, v.co.y, 0.0)).normalized()
        v.co -= d * 0.28 * k * k * (3 - 2 * k)
    return bm


# -- the guards ---------------------------------------------------------------------------------------------------

GUARD_AXIS = ((0.05 - SET_BACK, 3.95, 30.05), (0.05 - SET_BACK, 4.3, 22.1))     # top to elbow, base su (the left; the right mirrored)
GUARD_DOME = [(29.95, 0.0, 0.0), (29.82, 0.75, 0.85), (29.55, 1.1, 1.2), (29.2, 1.35, 1.45), (28.6, 1.55, 1.65),
              (28.0, 1.68, 1.8), (27.45, 1.74, 1.88)]       # (z, radius toward the front, toward the outside)
GUARD_BAND = (29.6, 28.3, -24, 204)                         # the player-colour band on it: z from, to; angles
GUARD_LAMES = [(27.72, 26.55, (1.56, 1.8), (1.66, 2.02), 2, 182), (26.7, 25.55, (1.64, 1.96), (1.74, 2.22), 7, 177),
               (25.7, 24.7, (1.7, 2.12), (1.8, 2.3), 12, 172)]   # z top, bottom, radii there, angles
LACES = (58, 124)             # the angles of the crossed laces on each lame (down the outside, two cords)
GUARD_CAP = 28.9              # the dome closed all round above this (its inner side below faces the collar)


def _clean(o, dist=0.003):
    """A shell's mesh (`o`, Blender units) rid of its coincident vertices and zero-area faces (a closed apex, the
    bevel's corners): no dot where they meet."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    d = dist * L.U.k
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=d)
    bmesh.ops.dissolve_degenerate(bm, dist=d, edges=bm.edges[:])
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()
    return o


def _close_apex(o, top, bottom):
    """A closed dome shell (`o`) given its thickness at the apex: the shell thins to nothing there (its normals run
    sideways at the apex), so its outer and inner faces meet in one point and the outer surface dips into it (a dot
    from above). The outer faces get their own apex, the plate's thickness above the inner one."""
    k = L.U.k
    A, d = Vector(top) * k, (Vector(bottom) - Vector(top)).normalized()
    bm = bmesh.new()
    bm.from_mesh(o.data)
    on_axis = [v for v in bm.verts if ((v.co - A) - (v.co - A).dot(d) * d).length < 0.02 * k]
    apex = min(on_axis, key=lambda v: (v.co - A).dot(d)) if on_axis else None
    if apex is not None:
        up = apex.co - d * (L.PLATE * k)
        new = bm.verts.new(up)
        old = []
        for f in list(apex.link_faces):
            f.normal_update()
            if f.normal.dot(-d) > 0.0:
                g = bm.faces.new([new if v is apex else v for v in f.verts])
                g.material_index, g.smooth = f.material_index, f.smooth
                old.append(f)
        bmesh.ops.delete(bm, geom=old, context='FACES_ONLY')
    # the ring's two ends, merged, leave their end walls inside it (a streak down from the apex): removed
    walls = []
    for f in bm.faces:
        f.normal_update()
        q = f.calc_center_median() - A
        p = q - q.dot(d) * d
        if p.length > 1e-9 and abs(f.normal.dot(d.cross(p.normalized()))) > 0.8:
            walls.append(f)
    bmesh.ops.delete(bm, geom=walls, context='FACES_ONLY')
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=0.003 * k)
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()
    return o


def _gt(z):
    """A height as t along the guard's axis."""
    (a, b) = GUARD_AXIS
    return (a[2] - z) / (a[2] - b[2])


def guard(M, side):
    s = 1 if side == 'l' else -1
    a, b = ((x, s * y, z) for x, y, z in GUARD_AXIS)
    kw = dict(left=(0, s, 0))
    out = []
    dome = [(_gt(z), rf, rl) for z, rf, rl in GUARD_DOME]
    # the dome in two: closed all round above GUARD_CAP (one smooth piece: no rim runs up to its apex, its ring's ends
    # merged), open on its inner side below (the bevelled rims start there, under the band)
    out.append(_close_apex(_clean(L.shell(f'guard_{side}0', M['psion_body_pearl'], a, b, dome, -180, 180, L.PLATE,
                                          t0=dome[0][0], t1=_gt(GUARD_CAP), na=48, nl=6, edge=1.0, **kw)), a, b))
    out.append(_clean(L.shell(f'guard_{side}0b', M['psion_body_pearl'], a, b, dome, -40, 220, L.PLATE,
                              t0=_gt(GUARD_CAP), t1=dome[-1][0], na=36, nl=6, crisp=L.BEVEL, **kw)))
    k = L.PLATE - 0.04
    z0, z1, b0, b1 = GUARD_BAND
    band = [(t, rf + k, rl + k) for t, rf, rl in dome]
    out.append(L.shell(f'guard_band_{side}', M['team'], a, b, band, b0, b1, 0.13, t0=_gt(z0), t1=_gt(z1), na=30,
                       nl=8, crisp=0.04, **kw))
    laces = []
    above = GUARD_DOME[-1][0]           # the foot of the piece above
    for i, (zt, zb, (f0, o0), (f1, o1), a0, a1) in enumerate(GUARD_LAMES):
        prof = [(_gt(zt), f0, o0), (_gt(zb), f1, o1)]
        out.append(L.shell(f'guard_{side}{i + 1}', M['psion_body_pearl'], a, b, prof, a0, a1, L.PLATE, t0=_gt(zt), t1=_gt(zb),
                           na=24, nl=4, crisp=L.BEVEL, dip=0.03, **kw))
        if i:   # the step: the lame's top in the shade under the edge of the lame above, a soft line below that edge
            # (under the dome the dome's own rim draws it)
            shade = [(t, rf + L.PLATE + 0.02, rl + L.PLATE + 0.02) for t, rf, rl in prof]
            out.append(L.shell(f'guard_step_{side}{i + 1}', M['psion_body_step'], a, b, shade, a0 + 1, a1 - 1, 0.03,
                               t0=_gt(zt), t1=_gt(above - 0.05), na=24, nl=2, crisp=0.01, dip=0.03, **kw))
        above = zb
        for ang in LACES:
            laces.append(_lace(a, b, prof, ang, zt - 0.38 * (zt - zb), s))
    out.append(mesh(L.U, f'guard_laces_{side}', _merge(laces), [M['team']], smooth=False))
    return out


def _merge(bms):
    out = bmesh.new()
    for bm in bms:
        m = {}
        for v in bm.verts:
            m[v] = out.verts.new(v.co)
        for f in bm.faces:
            out.faces.new([m[v] for v in f.verts])
        bm.free()
    return out


def _lace(a, b, prof, ang, z, s):
    """A crossed lace on a lame at angle `ang` and height `z`: two thin bars laid on its face. BMesh, base su."""
    A, B = Vector(a), Vector(b)
    u = (B - A).normalized()
    f = Vector((1, 0, 0)) - u.x * u
    f.normalize()
    lft = Vector((0, s, 0)) - Vector((0, s, 0)).dot(u) * u - Vector((0, s, 0)).dot(f) * f
    lft.normalize()
    t = _gt(z)
    (t0, f0, o0), (t1, f1, o1) = prof
    k = (t - t0) / (t1 - t0)
    rf, rl = f0 + k * (f1 - f0), o0 + k * (o1 - o0)
    th = math.radians(ang)
    c = A + t * (B - A)
    q = c + rf * math.cos(th) * f + rl * math.sin(th) * lft
    n = (rl * math.cos(th) * f + rf * math.sin(th) * lft).normalized()
    tang = (-rf * math.sin(th) * f + rl * math.cos(th) * lft).normalized()
    at = q + n * (L.PLATE + 0.03)
    bm = bmesh.new()
    for d in ((tang + u).normalized(), (tang - u).normalized()):
        w = n.cross(d).normalized()
        m = Matrix((d * 0.62, w * 0.11, n * 0.07)).transposed().to_4x4()
        m.translation = at
        bmesh.ops.create_cube(bm, size=1.0, matrix=m)
    return bm


# -- the skirt ----------------------------------------------------------------------------------------------------

# Three tiers (z top, z bottom; radii toward the front and toward the side at top and bottom, round the centre at
# SKIRT_X), each tucked under the one above and flaring out past it, a dark step under each edge; each tier of plates
# from the front's middle round to the opening behind, the plates' edges at SEAMS (degrees round from the front),
# every other plate standing a little proud over its neighbours' edges (the views' seams). The views: the tiers'
# feet 3.7, 3.85 and 4.0 su out at the sides, 3.0, 3.45 and 3.6 in front; here 0.15 su wider at the sides, where the
# thighs' tops under it reach out to 3.5.
SKIRT = [(19.7, 17.5, (1.9, 2.75), (3.0, 3.6)), (17.8, 16.1, (2.75, 3.35), (3.45, 3.8)),
         (16.4, 14.6, (3.2, 3.68), (3.6, 3.95))]      # the top tier reaching up under the belt
SKIRT_X = -0.05
SEAMS = (0, 21, 56, 92, 124, 158)
REAR_END = {'l': (157.0, 154.0, 151.0), 'r': (151.0, 147.0, 144.0)}   # where each tier's rear stack ends, degrees
# round from the front (the back view, the idle: the stacks' inner edges at |y| 1.7, 1.8, 2.0, 2.2 on the left at z
# 18.5, 17.5, 16.5, 15.0 and 1.3, 1.5, 1.7, 2.0 on the right, the gap a little to the right where the tail comes out
# through it)
# The short plate over the tail's root, between the stacks (the user, 2026-12-22: "shorter armor plate on top of the
# tail"): one tier from the belt's middle down to above where the tail leaves the seat, flaring out over the tail's
# root (rest z, its back's radius round SKIRT_X and its side's; the tail's back at the idle 0.1 su inside it), its
# ends at TAIL_PLATE_ANGLES, lapping over the stacks' top tiers; it rides on the tail's joint, so the tail's swing
# carries it.
TAIL_PLATE = [(20.25, 2.18, 2.45), (20.0, 2.53, 2.8), (19.6, 2.85, 3.1), (19.2, 3.1, 3.35), (18.7, 3.28, 3.5)]
TAIL_PLATE_ANGLES = (155.0, 205.0)
OVERLAP = 1.5                 # degrees each plate laps over its neighbours
FRONT_LAP = 12.0              # degrees the left's middle plate laps over the right's (the front closed as they part)
SIDE_LAP = 8.0                # degrees the first side plate reaches in under the flap's drawn-up edge
PROUD = 0.04                  # su the flap stands over the side's plate (the left's flap over the right's twice that)
CREASE = (0.08, 12.0)         # the flap's centre crease: su out at the middle, degrees it fades over
FLAP = (0.5, 50.0)            # the front flap (the two front plates of each tier, a side): drawn up toward its sides,
# by up to 0.5 su at 50 degrees round (the views: the hem at 14.5 in the middle, 15.0 at |y| 2.5, the side plates
# down at 14.3 beside it)


def _flap_rise(a):
    rise, at = FLAP
    w = min(abs(a) / at, 1.0)
    return rise * w * w * (3 - 2 * w)


def _lift_flap(o, s):
    """Draws the plate `o` (a skirt shell, Blender units) up by the flap's rise at each vertex's angle round the
    skirt."""
    k = L.U.k
    for v in o.data.vertices:
        x, y = v.co.x / k - SKIRT_X, v.co.y / k
        v.co.z += _flap_rise(math.degrees(math.atan2(s * y, x))) * k


def _crease(o, s):
    """The flap's centre crease: the plate (Blender units) pushed out round the skirt's axis by CREASE at the front's
    middle, fading over CREASE_FADE degrees each side."""
    k = L.U.k
    rise, fade = CREASE
    for v in o.data.vertices:
        x, y = v.co.x / k - SKIRT_X, v.co.y / k
        w = max(0.0, 1.0 - abs(math.degrees(math.atan2(s * y, x))) / fade)
        if w > 0.0:
            d = Vector((x, y, 0.0)).normalized() * rise * w * k
            v.co.x += d.x
            v.co.y += d.y


def skirt(M, side):
    """One side's half of the skirt (to hang on its joint `skirt_<side>`): per tier one plate for the front flap (the
    left's lapping over the right's, so the front stays closed as the halves part; a crease at the middle; its hem
    drawn up toward its side) and one for the side and the seat, tucked under the flap's edge."""
    s = 1 if side == 'l' else -1
    out = []
    for i, (zt, zb, (ft, lt), (fb, lb)) in enumerate(SKIRT):
        flap_up = PROUD * (2 if s > 0 else 1)
        for part, (a0, a1), up in (('f', (SEAMS[0] - (FRONT_LAP if s > 0 else 0.0), SEAMS[2] + OVERLAP), flap_up),
                                   ('r', (SEAMS[2] - SIDE_LAP, REAR_END[side][i]), 0.0)):
            prof = [(0.0, ft + up, lt + up, SKIRT_X), (1.0, fb + up, lb + up, SKIRT_X)]
            if s < 0:
                a0, a1 = -a1, -a0
            o = L.shell(f'skirt_{side}{i}{part}', M['psion_body_pearl'], (0, 0, zt), (0, 0, zb), prof, a0, a1, 0.2,
                        na=20 if part == 'f' else 24, nl=4, crisp=L.BEVEL, dip=0.0 if part == 'f' else 0.025)
            if part == 'f':
                _lift_flap(o, s)
                _crease(o, s)
            _clean(o)
            out.append(o)
        if i:       # the step: the tier's top in the shade under the tier above, a soft line below its edge (the
            # flap's part drawn up with it)
            above = SKIRT[i - 1][1]
            shade = [(0.0, ft + 0.3, lt + 0.3, SKIRT_X), (1.0, fb + 0.3, lb + 0.3, SKIRT_X)]
            lap = FRONT_LAP if s > 0 else 0.0
            for part, (a0, a1) in enumerate(((SEAMS[0] - lap, SEAMS[2] + OVERLAP), (SEAMS[2] - SIDE_LAP, REAR_END[side][i]))):
                if s < 0:
                    a0, a1 = -a1, -a0
                o = L.shell(f'skirt_step_{side}{i}{part}', M['psion_body_step'], (0, 0, zt), (0, 0, zb), shade, a0, a1,
                            0.03, na=12, nl=2, t0=(zt - above - 0.08) / (zt - zb), t1=(zt - above + 0.05) / (zt - zb),
                            crisp=0.01)
                if part == 0:
                    _lift_flap(o, s)
                out.append(o)
    return out


def tail_plate(M):
    """The short plate over the tail's root (TAIL_PLATE), to hang on the joint `tail`."""
    z0, z1 = TAIL_PLATE[0][0], TAIL_PLATE[-1][0]
    prof = [((z0 - z) / (z0 - z1), rf, rl, SKIRT_X) for z, rf, rl in TAIL_PLATE]
    o = L.shell('skirt_back', M['psion_body_pearl'], (0, 0, z0), (0, 0, z1), prof, *TAIL_PLATE_ANGLES, 0.2, na=16,
                nl=8, crisp=L.BEVEL, dip=0.03)
    return [_clean(o)]


# -- the body -----------------------------------------------------------------------------------------------------

def _swing(q):
    """The part of a limb's turn that swings it (the turn taking its rest line, straight down, to where it points
    now), without its twist about itself."""
    down = Vector((0.0, 0.0, -1.0))
    return down.rotation_difference(q @ down)


def follow(sk):
    """Each guard swung part way with its upper arm; each half of the skirt with its thigh, once the thigh swings
    past the slack (their swings only: a twist of the limb about itself would turn the plates round the hips into
    each other). Call after every pose (`stance`, each frame of a run)."""
    for side in 'lr':
        sk.obj[f'guard_{side}'].rotation_quaternion = Quaternion().slerp(
            _swing(sk.obj[f'shoulder_{side}'].rotation_quaternion), GUARD_FOLLOW)
        axis, angle = _swing(sk.obj[f'hip_{side}'].rotation_quaternion).to_axis_angle()
        turn = max(0.0, math.degrees(angle) - SKIRT_SLACK) * SKIRT_FOLLOW
        sk.obj[f'skirt_{side}'].rotation_quaternion = Quaternion(axis, math.radians(turn))


def stance(sk, arms=ARMS, ankles=ANKLES):
    """The views' stance: the biped's idle legs (biped.stance, the feet at `ankles`), the arms hanging a little out
    and back."""
    sk.reset()
    sk.move('pelvis', (0, 0, -biped.PELVIS_DROP))
    sk.turn('pelvis', (0, 0, 1), biped.PELVIS_YAW)
    for side in 'lr':
        sk.ik(f'hip_{side}', f'knee_{side}', f'ankle_{side}', ankles[side], biped.KNEE_POLE[side], (0, 1, 0))
        sk.set_world_rot(f'ankle_{side}', Matrix.Rotation(math.radians(biped.TOE_OUT[side]), 3, 'Z').to_quaternion())
    sk.turn('chest', (0, 0, 1), -biped.PELVIS_YAW)
    for side, s in biped.SIDES:
        sk.turn('shoulder_' + side, (1, 0, 0), s * arms[0])
        sk.turn('shoulder_' + side, (0, 1, 0), -arms[1])
    follow(sk)


def _unit_feet(U, speed=192.0):
    """The assembly's feet for colonist_unit.run_legs (psion_unit.foot_table: the Legionnaire's run at `speed`)."""
    from kit.components import colonist_unit as CU
    f = speed / CU.SPEED
    table = [None if e is None else (e[0] * f, e[1], e[2]) for e in CU.FOOT]
    places = CU.stride_places(speed)
    step = (places[7] - places[6]) / (U.k / geo.SU)
    table[6] = (CU.PLANT_MID + step / 2, 0.0, 0)
    table[7] = (CU.PLANT_MID - step / 2, 0.0, 0)
    return table


def build(sk, M, stand=False, run=None, speed=192.0, fist=False, tail=False, unit_run=None, tail_yaw=0.0):
    """The body on the skeleton `sk` (rest pose): every mesh hung on its joint; returns them. `stand`: then stand it
    as the views do (`stance`). `run`: or pose it in that frame (0-7) of the biped's run at `speed` su/s (a check of
    the skirt's follow). `fist`: the hands closed (to hold the glaive). Checks of the assembly (not part of the
    component): `tail`, the assembly's tail on it (colonist_unit.tail_build in the Psion's skin, no ring); `unit_run`,
    that frame (0-7) of the assembly's run (colonist_unit's legs and tail swing); `tail_yaw`, the tail turned that many
    degrees about the vertical (the assembly's TAIL_LEFT)."""
    U = sk.u
    set_back(sk)
    for name, at, parent in JOINTS:
        if name not in sk.obj:
            sk.joint(name, at, parent)
    out = []

    def put(name, bm, mats, joint, smooth=True, flat=()):
        o = mesh(U, name, bm, mats, smooth, flat)
        if mats is plates or name == 'belt':    # shaded by its faces' areas: the cuts' slivers leave no flecks
            m = o.modifiers.new('weighted', 'WEIGHTED_NORMAL')
            m.mode, m.keep_sharp = 'FACE_AREA', True
        sk.attach(o, joint)
        out.append(o)
        return o

    def hang(objs, joint):
        for o in objs:
            sk.attach(o, joint)
            out.append(o)

    suit = [M['suit_violet']]
    plates = [M['psion_body_pearl'], M['team'], M['suit_violet']]

    torso = field(U, 'torso', torso_elems())

    def shingled(bm, lo):
        bm.normal_update()
        for v in bm.verts:
            t = min(max((v.co.z - lo) / 0.4, 0.0), 1.0)
            v.co -= v.normal * CB.SHINGLE * t
        return bm
    put('torso_lower', shingled(cut(torso, lambda c: c.z < CB.WAIST_CUT[1]), CB.WAIST_CUT[0]), suit, 'pelvis')
    put('torso_belly', shingled(cut(torso, lambda c: CB.WAIST_CUT[0] < c.z < CB.BELLY_CUT[1]), CB.BELLY_CUT[0]), suit,
        'spine')
    put('torso_upper', cut(torso, lambda c: c.z > CB.BELLY_CUT[0]), suit, 'chest')

    cuirass, back = trunk_plates(torso)
    split = GROOVES[0]
    put('cuirass', cut(cuirass, lambda c: c.z > split), plates, 'chest')
    put('cuirass_belly', cut(cuirass, lambda c: c.z < split), plates, 'spine')
    cuirass.free()
    put('back_plate', back, plates, 'chest')
    put('belt', belt(torso), [M['gun_dark']], 'pelvis')
    buckle = bmesh.new()
    hit_x = max(v.co.x for v in torso.verts if abs(v.co.y) < 0.3 and 19.4 < v.co.z < 20.2)
    bmesh.ops.create_cube(buckle, size=1.0, matrix=Matrix.Translation((hit_x + 0.52, 0, 20.16)) @
                          Matrix.Diagonal((0.16, 0.95, 0.78, 1.0)))
    put('buckle', buckle, [M['gun']], 'pelvis', smooth=False)
    torso.free()

    hang([L.shell('collar', M['suit_violet'], (0.2, 0, 27.4), (COLLAR[0], 0, COLLAR[1]), COLLAR_PROFILE, -180, 180,
                  0.28, na=24, nl=12, edge=0.7)], 'chest')
    put('neck', field(U, 'neck', [cap((0.25, 0, 27.6), NECK[:3], NECK[3])]), [M['psion_body_skin']], 'neck')

    for side, s in biped.SIDES:
        r = rest(side)
        el, kn, hp, an = r['elbow'], r['knee'], r['hip'], r['ankle']
        arm = field(U, 'arm_' + side, arm_elems(side))
        put(f'upper_arm_{side}', cut(arm, lambda c, z=el[2]: c.z > z - CB.LIMB_OVERLAP), suit, f'shoulder_{side}')
        put(f'forearm_{side}', cut(arm, lambda c, z=el[2]: c.z < z + CB.LIMB_OVERLAP), suit, f'elbow_{side}')
        put(f'bracer_{side}', limb_plate(arm, el, s, 60, 120, 18.4, 22.0), plates, f'elbow_{side}')
        arm.free()
        put(f'elbow_{side}', field(U, 'elbow_' + side, [ell(el, (0.85, 0.85, 0.85))]), suit, f'elbow_{side}')
        hand = _back(CB.hand_elems(side, fist=True)) if fist else hand_elems(side)
        put(f'hand_{side}', field(U, 'hand_' + side, hand), [M['glove_violet']], f'wrist_{side}')

        hang(guard(M, side), f'guard_{side}')
        hang(skirt(M, side), f'skirt_{side}')
        if s > 0:
            hang(tail_plate(M), 'tail')

        leg = field(U, 'leg_' + side, leg_elems(side))
        put(f'thigh_{side}', cut(leg, lambda c, z=kn[2]: c.z > z - CB.LIMB_OVERLAP), suit, f'hip_{side}')
        put(f'shin_{side}', cut(leg, lambda c, z=kn[2]: c.z < z + CB.LIMB_OVERLAP), suit, f'knee_{side}')
        put(f'thigh_plate_{side}', limb_plate(leg, hp, s, 75, 105, 11.7, 15.0), plates, f'hip_{side}')
        put(f'shin_guard_{side}', limb_plate(leg, kn, s, -75, 115, 3.3, 9.3), plates, f'knee_{side}')
        put(f'ankle_cuff_{side}', limb_plate(leg, an, s, -179.9, 179.9, ANKLE_CUFF[0], ANKLE_CUFF[1],
                                             gap=ANKLE_CUFF[2], thick=ANKLE_CUFF[3]), plates, f'knee_{side}')
        leg.free()
        put(f'knee_fill_{side}', field(U, 'knee_fill_' + side, [ell(kn, (1.0, 1.0, 1.0))]), suit, f'knee_{side}')
        put(f'knee_cap_{side}', field(U, 'knee_cap_' + side, [ell(Vector(kn) + Vector((0.78, 0, 0.25)),
                                                                   (0.62, 1.02, 1.0))]), [M['psion_body_pearl']], f'knee_{side}')

        boot = field(U, 'boot_' + side, CB.boot_elems(side))
        for v in boot.verts:
            v.co.z = max(v.co.z, 0.0)
        paint(boot, lambda c, n: 0 if c.z > 2.15 or c.z < SOLE else 1)   # the suit at the ankle above it, the sole
        x0, x1, w, zl = an[0] + INSTEP[0], an[0] + INSTEP[1], INSTEP[2], INSTEP[4]
        near = lambda c: c.z > zl - 0.5
        instep = plate(boot, lambda c: x0 < c.x < x1 and abs(c.y - an[1]) < w and zl < c.z < 2.15,
                       [((x0, 0, 0), (1, 0, 0), near), ((x1, 0, 0), (1, 0, 0), near),
                        ((0, an[1] + w, 0), (0, 1, 0), near), ((0, an[1] - w, 0), (0, 1, 0), near),
                        ((0, 0, zl), (0, 0, 1), lambda c: abs(c.y - an[1]) < w + 0.3)], 0.02, INSTEP[3])
        put(f'boot_{side}', boot, [M['suit_violet'], M['psion_body_pearl']], f'ankle_{side}')
        put(f'instep_{side}', instep, plates, f'ankle_{side}')
        sole = field(U, 'sole_' + side, [(k, Vector((c.x, c.y, SOLE / 2)), Vector((r.x + 0.15, r.y + 0.12, SOLE * 0.6)),
                                          rot) for k, c, r, rot in CB.sole_elems(side)])     # proud of the boot
        for v in sole.verts:
            v.co.z = max(v.co.z, 0.0)
        put(f'sole_{side}', sole, suit, f'ankle_{side}')
    if tail:
        import bpy
        from kit.components import colonist_unit as CU
        for o in CU.tail_build(sk, dict(M, skin=M['psion_body_skin'])):
            if o.name.split('.')[0] == 'tail_collar':       # the pearl ring: none on the Psion
                me = o.data
                bpy.data.objects.remove(o, do_unlink=True)
                bpy.data.meshes.remove(me)
            else:
                out.append(o)
    if stand:
        stance(sk)
    elif unit_run is not None:
        from kit.components import colonist_unit as CU
        yaw = CU.run_legs(sk, unit_run, _unit_feet(U, speed))
        if tail:
            CU.tail_swing(sk, unit_run, yaw)
        follow(sk)
    elif run is not None:
        biped.run_legs(sk, run, 0.0, speed)
        for side, s in biped.SIDES:
            sk.turn('shoulder_' + side, (1, 0, 0), s * ARMS[0])
        follow(sk)
    if tail and tail_yaw:
        sk.turn('tail', (0, 0, 1), tail_yaw)
    return out
