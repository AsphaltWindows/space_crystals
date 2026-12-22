"""The Psion's head (component): a bald-fronted alien man's head, dusky blue-grey, gaunt and stern: a heavy scowling
brow over deep-set, narrow glowing pale-blue eyes, sharp cheekbones over hollow cheeks, deep folds from the nose to a
turned-down mouth, the jaw wide at its angles and tapering in a V to a long chin, a throat under it; large pointed
ears standing off the skull; the Psion's pearl guard plate across the forehead; thick braided near-black locks from
the crown down the back to the shoulder blades (a few bound in the player's colour at the nape), beside the face over
the shoulders to the chest and down beside the neck. Hung on the skeleton's `head` joint; the neck and everything
below are the body's.

Frame: every measure below is a height in the views, which stand in biped.stance (the pelvis, so the head's joint,
PELVIS_DROP = 0.4 su lower than at rest). The head is built at those heights and the finished meshes are lifted by
PELVIS_DROP (end of build), so at rest it stands 0.4 high and the stance puts it on the views.
Not offset in x: its meshes stand at the biped's places. The Psion's set_back (psion_body: the neck, shoulders and
guards 0.8 su behind the biped's) must carry it, so the assembly runs set_back before the head attaches and attaches it
at the set-back `head` joint keeping the biped's rest place (location = minus the head joint's rest place as it was
before set_back). Note: rig.attach() after set_back reads the shifted rest['head'] and so cancels the move, leaving
the head 0.8 su forward of the neck; attaching before set_back (the joint's move then carries it) does the same as the
above.

Governing views (approved 2026-12-18, views/psion/body_final): the right view for the profile, the face, the ear and
the plate (the head faces straight ahead, as the right view draws it: the user's note); the back view for the
locks' spread, their ends and the wraps; the top view for the locks' fan. The front and left views draw the head
turned (about 35 degrees to its right): taken for the colours and the face's parts only.

Measures (base su, the views' heights; the model's profile within 0.1 of the right view from z 30.8 to 34.2 at the
front, 0.1 at the back of the hair from 33.4 down):
- the face: the brow 2.97 at z 33.15, the eyes at z 32.86 (|y| 0.64; slits 0.72 by 0.24, the outer corner 16 degrees
  up: 0.7 by 0.42 in all), the nose's tip 3.18 at 32.45, the lips 2.97 / 2.9 at 32.02 / 31.72 (the mouth 31.88), the
  chin 2.92 at 31.25, under the chin 2.6 at 30.85, the throat 2.25 at 30.6 (into the body's collar); the face 2.9 wide
  at the mouth, 2.0 at z 31.25, 1.45 at 31.0; the cheekbones at |y| 1.15, z 32.6; the ear x -0.2 to 0.58, z 32.0 to
  33.27.
- the plate: an elliptic cone round (0.75, 0), its lower edge z 33.3 at the front rising straight to 33.88 at its
  points (33.5 at 45 degrees round; 86 degrees round, x 0.74-0.89), its top 34.3 at the front falling to 34.02 at
  the points (a slight peak, 34.35, at the front's middle); a lens in section: 0.08 at its rims, 0.3 along a ridge
down the band's middle at the front (0.13 at the points), the ridge a hard lit line with the faces either side rounded
(a third of the drop a straight crease, the rest a curve: they shade by degrees in the stage's sun), its outer face
bowed out to the right view's outline at the ridge; a vertical ridge down the front (0.06); the rims bevelled 0.06; the
satin pearl (the body's; in the stage light its values match the body's guards: luma p10/50/90 122/167/191 against
122/166/194 from the game camera).
- the hair: its top 35.0 over x 0.45, its front 1.88 at z 34.6 (the view 1.86); its back -1.98 at z 33.4, -2.26 at
  32.6 (the view -1.93, -2.28); 43 locks 0.48 su thick; the back locks fanning as they fall to |y| 3 behind the
  guards, their ends on the back plate cut in a ragged V (z 26.3 in the middle to 27.4 at the sides); the shoulder
  locks over the trapezius onto the guards' inner slopes (|y| 3.0-3.2, lying on them, GT_Z), those behind the ears
  out to |y| 2.6; the chest locks ending on the chest at z 26.7-27.4.

Made by lofting plan sections into one smooth head: each section from a few measures (PROFILE, FACE, HALF_W,
WIDE_X, SQUARE, SKULL_BACK), each a smooth curve in height, the face rounding from its front to its sides with no
edge; the sockets, the brow's hard ledge, the crease across the nose's bridge and the frown's lines, the narrow
bridge and wings of the nose, the lines under the eyes, the cheekbones and their deep hollows, the folds from the nose
past the mouth to the jaw, the thin hard mouth and the groove under it, the jaw's angles and the chin sculpted on
(BRUSHES), the painting's lines as relief. The scalp, painted above the
hairline (bare temples in front of it), is the hair's colour. The ears (with a carved bowl) and the eyes are
metaballs. The eyes glow in fixed colours (the same for every player), with a glow spilt on the lids and the
cheek below (a grid laid on the skin, kept within 0.26 su before the eye), brighter than the eye's rim. From the game
camera the brow hides the eyes' upper half: the eyes and the spill are sized so the lower half reads, 2 to 4 px per
eye at 128 px per tile from facings 1-4 for the near eye (the far one behind the nose at the extreme facings), 1 to 2
at 64 (the Fable review: at 0.52 by 0.15 they changed 0-1 px).
The locks are braided ropes (two lobes turning every 0.35 su, notched between the turns, 8 sides, a ring every
0.09 su, a thinner root, the tip tapering over 0.5 su), rooted in rows (the plate's top edge, the crown, under the
plate's points, the temples, behind the ears, staggered rows behind), lying on the scalp and hung under gravity,
kept clear of the head and of the body: a proxy measured from cmp_psion_body as built on 2026-12-18 with the
review's set_back (NECK, COLLAR, TOP_Z, BACK_X, FRONT, GUARD) and the guards' tops as built on 2026-12-22 (GT_Z),
checked against the body itself, the head seated on its joint: no lock deeper than 0.01 su in it, 0.10 clear of the
guards. Six of them bound in the team colour (WRAPS, 1 su tall): four down the upper back, one over each shoulder.

Departures: the head straight, not turned as the front, back and left views draw it. The plate from the front is a
taller band than the front view's thin lens (the right view's profile needs 1.0 su at the front). Right behind the
plate's top edge (z 34.4) the hair stands 0.2 su inside the right view's outline. From above the hair over the
shoulders reaches |y| 3.0-3.2 on the guards' inner slopes (the guards' domes beyond), where the top view's reaches
3.3, and fewer locks cover the upper back between the guards than the top view draws.
"""
import math

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector, kdtree
from mathutils.bvhtree import BVHTree

from kit import legionnaire as leg
from kit import biped, geo
from kit.components.forms import F, UP, cap, ell, mesh, paint, ramp, slice_side_line, surface

SKIN, SCALP = 0, 1                          # the head mesh's material slots
RES = 0.055                                 # su: the head's surface (seen close in the views)


def materials():
    return {
        # the bare skin, dusky blue-grey (the views: 75-90 lit, 45-70 in the shade), matte
        'psion_head_skin': geo.material('psion_head_skin', '#4a5878', rough=0.52),
        # the dreadlocks near-black with a violet cast; the scalp under them the same, matte (a gap reads as hair)
        'psion_head_hair': geo.material('psion_head_hair', '#1e1c29', rough=0.55),
        'psion_head_scalp': geo.material('psion_head_scalp', '#1a1824', rough=0.9),
        # the eyes: a glow of fixed colours, near-white at the middle, pale blue to the rim; a halo on the skin round it
        'psion_head_eye': leg.glow_material('psion_head_eye', '#f2feff', '#79c6ec',
                                            edges=((0.0, 0.0), (0.3, 0.35), (0.8, 1.0))),
        'psion_head_eye_halo': geo.light_material('psion_head_eye_halo', '#8fd2f6'),
        # the plate: the Psion's satin pearl (colonists.psion_materials' `pearl_satin`, as the body's plates)
        'psion_head_pearl': _satin('psion_head_pearl'),
    }


def _satin(name):
    m = geo.material(name, leg.PEARL, rough=0.5, coat=0.15)
    b = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    b.inputs['Coat Roughness'].default_value = 0.4
    return m


# -- metaballs, with negative elements --------------------------------------------------------------------------

def field(U, name, elems, neg=(), res=RES):
    """forms.field with negative elements `neg` (carving): the smooth surface as a BMesh in base su."""
    k = U.k
    mb = bpy.data.metaballs.new('mb_' + name)
    mb.resolution = mb.render_resolution = UP * res * k
    mb.threshold = 0.6
    for sign, group in ((False, elems), (True, neg)):
        for kind, co, r, rot in group:
            e = mb.elements.new()
            e.stiffness = 2.0
            e.use_negative = sign
            if kind == 'ELLIPSOID':
                e.type = 'ELLIPSOID'
                e.co = UP * k * co
                e.radius = UP * k
                e.size_x, e.size_y, e.size_z = (v / F for v in r)
                if rot:
                    e.rotation = Euler([math.radians(a) for a in rot]).to_quaternion()
            else:
                a, b = co
                d = b - a
                e.type = 'CAPSULE'
                e.co = UP * k * (a + b) / 2
                e.radius = UP * k * r / F
                e.size_x = UP * k * d.length / 2
                e.rotation = Vector((1, 0, 0)).rotation_difference(d.normalized())
    ob = bpy.data.objects.new('mb_' + name, mb)
    bpy.context.scene.collection.objects.link(ob)
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(ob)
    bpy.data.metaballs.remove(mb)
    bm = bmesh.new()
    bm.from_mesh(me)
    bpy.data.meshes.remove(me)
    bmesh.ops.scale(bm, vec=Vector((1, 1, 1)) / (UP * k), verts=bm.verts)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=0.1 * res)
    bmesh.ops.dissolve_degenerate(bm, dist=0.1 * res, edges=bm.edges)
    return bm


# -- the head -------------------------------------------------------------------------------------------------------

CRANIUM = ((0.45, 0.0, 33.1), (2.2, 1.66, 1.5))     # the head's middle and its rough size (for the locks' rays)

# The head is lofted through plan sections, from the crown down under the chin (base su, the head straight ahead).
# Each section is made from a few measures, each a smooth function of the height through its keys (z, value), so the
# sections run smoothly into each other: the profile (the right view's front: the brow, the nose, the lips, the chin);
# FACE, the face's front beside the nose; HALF_W, the head's half width, and WIDE_X, where it is; SQUARE, the
# squareness of the face's front in plan (2 an ellipse; the face rounds from its front to its sides with no edge);
# SKULL_BACK, the back of the head (below the mouth the underside, sloping from the nape to the chin, where the body's
# neck goes in). The sockets, the cheekbones, the folds, the brow and the jaw are sculpted on (BRUSHES).
PROFILE = [(34.5, 0.6), (34.3, 1.45), (34.0, 2.22), (33.75, 2.5), (33.5, 2.7), (33.3, 2.88), (33.15, 2.97),
           (33.02, 2.84), (32.92, 2.78), (32.7, 3.05), (32.45, 3.18), (32.33, 3.07), (32.22, 2.92), (32.1, 2.95),
           (32.02, 2.97), (31.88, 2.86), (31.72, 2.9), (31.6, 2.9), (31.48, 2.8), (31.36, 2.86), (31.25, 2.92),
           (31.12, 2.9), (31.0, 2.82), (30.85, 2.6), (30.76, 2.42), (30.6, 2.25), (30.4, 1.95)]
FACE = [(34.5, 0.6), (34.3, 1.43), (34.0, 2.2), (33.5, 2.68), (33.15, 2.9), (32.92, 2.72), (32.45, 2.74),
        (32.02, 2.8), (31.72, 2.81), (31.48, 2.78), (31.25, 2.87), (31.0, 2.79), (30.85, 2.57), (30.76, 2.4), (30.6, 2.25), (30.4, 1.95)]
# How much of the profile's relief (PROFILE less FACE: the nose, the lips, the chin) the face keeps beside the
# middle (|y| 0.16) and at the cheek's front: the nose narrow, the lips 0.33 su to each side, the chin broad.
RELIEF = [(34.5, (1.0, 1.0)), (33.3, (1.0, 0.6)), (33.0, (0.8, 0.2)), (32.9, (0.2, 0.0)), (32.3, (0.2, 0.0)),
          (32.15, (0.85, 0.1)), (31.6, (0.85, 0.1)), (31.4, (1.0, 0.5)), (30.76, (1.0, 0.5))]
HALF_W = [(34.5, 0.6), (34.3, 1.2), (34.0, 1.48), (33.5, 1.62), (33.15, 1.66), (32.9, 1.67), (32.45, 1.64),
          (32.0, 1.45), (31.72, 1.34), (31.48, 1.2), (31.25, 1.0), (31.0, 0.72), (30.85, 0.58), (30.76, 0.68),
          (30.6, 0.95), (30.4, 1.1)]
WIDE_X = [(34.5, 0.15), (34.3, 0.25), (34.0, 0.3), (33.5, 0.28), (33.15, 0.25), (32.45, 0.25), (32.0, 0.3),
          (31.72, 0.4), (31.48, 0.6), (31.25, 0.95), (31.0, 1.4), (30.85, 1.85), (30.76, 1.6), (30.6, 0.9),
          (30.4, 0.7)]
SQUARE = [(34.5, 2.0), (34.0, 2.1), (33.5, 2.3), (33.15, 2.5), (32.45, 2.4), (32.0, 2.3), (31.48, 2.4),
          (31.0, 2.2), (30.76, 2.0)]
SKULL_BACK = [(34.5, 0.05), (34.3, -0.48), (34.0, -0.95), (33.5, -1.33), (33.15, -1.55), (32.9, -1.67), (32.45, -1.78),
          (32.0, -1.74), (31.72, -1.48), (31.48, -1.05), (31.25, -0.55), (31.0, -0.45), (30.85, -0.3),
          (30.76, -0.22), (30.6, -0.2), (30.4, -0.4)]
POLES = ((0.38, 0.0, 34.56), (0.7, 0.0, 30.3))         # the crown's top, the throat's foot (inside the body's collar)
FRONT_T = (20.0, 42.0, 66.0)        # degrees round the front's quarter: the cheek's front, its turn, the side
BACK_U = (35.0, 65.0)               # and round the back's quarter


def _pchip(keys, z):
    """The value at z of a smooth curve through keys [(z, v), ...] (a monotone cubic: no overshoot between them)."""
    ks = sorted(keys)
    zs, vs = [k[0] for k in ks], [k[1] for k in ks]
    if z <= zs[0]:
        return vs[0]
    if z >= zs[-1]:
        return vs[-1]
    n = len(zs)
    h = [zs[i + 1] - zs[i] for i in range(n - 1)]
    d = [(vs[i + 1] - vs[i]) / h[i] for i in range(n - 1)]
    m = [d[0]] + [0.0 if d[i - 1] * d[i] <= 0 else
                  (h[i - 1] + 2 * h[i] + 2 * h[i - 1] + h[i]) / ((2 * h[i] + h[i - 1]) / d[i - 1]
                                                                   + (h[i] + 2 * h[i - 1]) / d[i])
                  for i in range(1, n - 1)] + [d[-1]]
    i = next(k for k in range(n - 1) if z <= zs[k + 1])
    t = (z - zs[i]) / h[i]
    return ((2 * t ** 3 - 3 * t ** 2 + 1) * vs[i] + (t ** 3 - 2 * t ** 2 + t) * h[i] * m[i]
            + (-2 * t ** 3 + 3 * t ** 2) * vs[i + 1] + (t ** 3 - t ** 2) * h[i] * m[i + 1])


def section(z):
    """The left half of the section at height z: nine points from the profile round to the back's middle."""
    xf, w, xw = _pchip(FACE, z), _pchip(HALF_W, z), _pchip(WIDE_X, z)
    n, xb = _pchip(SQUARE, z), _pchip(SKULL_BACK, z)
    e = 2.0 / n

    def front(t):
        t = math.radians(t)
        return xw + (xf - xw) * math.cos(t) ** e, w * math.sin(t) ** e
    t1 = min(FRONT_T[0] - 7.0, math.degrees(math.asin(min(1.0, (0.16 / w) ** (n / 2.0)))))   # beside the nose
    relief = _pchip(PROFILE, z) - xf
    w1, w2 = (_pchip([(k, v[j]) for k, v in RELIEF], z) for j in (0, 1))
    (x1, y1), (x2, y2) = front(t1), front(FRONT_T[0])
    pts = [(xf + relief, 0.0), (x1 + w1 * relief, y1), (x2 + w2 * relief, y2)] + [front(t) for t in FRONT_T[1:]] \
        + [(xw, w)]
    for u in BACK_U:
        u = math.radians(u)
        pts.append((xw - (xw - xb) * math.sin(u), w * math.cos(u)))
    pts.append((xb, 0.0))
    return pts


RINGS = [(z, section(z)) for z in sorted({k[0] for k in PROFILE}, reverse=True)]


def _cr(p0, p1, p2, p3, t):
    return 0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                  + (-p0 + 3 * p1 - 3 * p2 + p3) * t * t * t)


def loft(rings=RINGS, poles=POLES, around=10, down=4):
    """The head's surface through the sections: smooth round each (`around` samples per span) and from one to the
    next (`down`), closed at the crown and under the chin. A BMesh in base su."""
    full = []
    for z, half in rings:
        pts = [Vector((x, y, z)) for x, y in half] + [Vector((x, -y, z)) for x, y in reversed(half[1:-1])]
        n = len(pts)
        dense = []
        for i in range(n):
            for k in range(around):
                dense.append(_cr(pts[i - 1], pts[i], pts[(i + 1) % n], pts[(i + 2) % n], k / around))
        full.append(dense)
    m = len(full[0])
    ext = [[2 * a - b for a, b in zip(full[0], full[1])]] + full + [[2 * a - b for a, b in zip(full[-1], full[-2])]]
    rows = []
    for i in range(1, len(ext) - 2):
        for k in range(down):
            rows.append([_cr(ext[i - 1][j], ext[i][j], ext[i + 1][j], ext[i + 2][j], k / down) for j in range(m)])
    rows.append(full[-1])
    bm = bmesh.new()
    vr = [[bm.verts.new(p) for p in row] for row in rows]
    for ra, rb in zip(vr, vr[1:]):
        for j in range(m):
            bm.faces.new((ra[j], rb[j], rb[(j + 1) % m], ra[(j + 1) % m]))
    top, bot = bm.verts.new(poles[0]), bm.verts.new(poles[1])
    for j in range(m):
        bm.faces.new((vr[0][(j + 1) % m], top, vr[0][j]))
        bm.faces.new((vr[-1][j], bot, vr[-1][(j + 1) % m]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


# Relief pushed into the loft along its normals: (amount su, centre, radii), each centre moved onto the surface
# (nearest point); mirrored where y > 0. The view's face: long, bony, deep-set eyes under a heavy brow, high
# cheekbones over hollow cheeks, deep folds from the nose past a broad turned-down mouth, a square jaw and chin.
BRUSHES = [
    (-0.33, (2.62, 0.62, 32.9), (0.3, 0.33, 0.17)),       # the eyes' sockets
    (+0.14, (2.9, 0.5, 33.12), (0.16, 0.32, 0.055)),      # the brow's ridge over each eye, a hard ledge (the outline
                                                          # holds it: 2.97 at z 33.15)
    (-0.06, (2.95, 0.0, 33.0), (0.1, 0.12, 0.06)),        # the crease across the nose's bridge
    (-0.035, (2.95, 0.12, 33.1), (0.06, 0.035, 0.1)),     # the frown's lines between the brows
    (-0.05, (2.88, 0.24, 32.75), (0.08, 0.06, 0.16)),     # the nose's bridge, narrow: its sides
    (-0.07, (2.75, 0.36, 32.55), (0.12, 0.07, 0.2)),      # the nose's sides falling to the cheeks
    (-0.04, (2.52, 0.7, 32.68), (0.1, 0.22, 0.03)),       # the lines under the eyes
    (+0.2, (2.1, 1.15, 32.6), (0.35, 0.3, 0.12)),         # the cheekbones, a ridge from under the eye toward the ear
    (-0.30, (2.0, 1.15, 32.05), (0.35, 0.25, 0.2)),       # the hollows under them
    (+0.07, (2.86, 0.2, 32.33), (0.08, 0.07, 0.07)),      # the nose's wings, narrow
    (-0.20, (2.8, 0.36, 32.12), (0.07, 0.05, 0.2)),       # the folds from the nose's wings past the mouth to the jaw
    (-0.20, (2.68, 0.5, 31.85), (0.07, 0.05, 0.2)),
    (-0.15, (2.56, 0.62, 31.58), (0.07, 0.05, 0.18)),
    (+0.05, (2.72, 0.58, 32.02), (0.08, 0.08, 0.2)),      # the cheek's edge standing beside the fold
    (-0.09, (2.92, 0.0, 31.88), (0.1, 0.3, 0.025)),       # the mouth's line: thin hard lips
    (-0.07, (2.84, 0.32, 31.82), (0.1, 0.08, 0.04)),      # its corners, turned down
    (-0.05, (2.86, 0.0, 31.62), (0.08, 0.22, 0.04)),      # the groove under the lower lip
    (+0.08, (0.9, 1.25, 31.35), (0.3, 0.15, 0.25)),       # the jaw's angle
    (+0.05, (2.9, 0.0, 31.15), (0.08, 0.32, 0.14)),       # the chin, heavier
]


def sculpt(bm, brushes):
    """Push the surface along its normals by each brush: a smooth bump (or dent) on an ellipsoid falloff, its centre
    on the surface."""
    bm.normal_update()
    tree = BVHTree.FromBMesh(bm)
    placed = []
    for amt, (bx, by, bz), r in brushes:
        for sy in ((1, -1) if by else (1,)):
            q = tree.find_nearest(Vector((bx, sy * by, bz)))[0]
            placed.append((amt, q, r))
    moves = []
    for v in bm.verts:
        c, n = v.co, v.normal
        dz = 0.0
        for amt, q, (rx, ry, rz) in placed:
            d2 = ((c.x - q.x) / rx) ** 2 + ((c.y - q.y) / ry) ** 2 + ((c.z - q.z) / rz) ** 2
            if d2 < 9.0:
                dz += amt * math.exp(-d2)
        if dz:
            moves.append((v, n * dz))
    for v, m in moves:
        v.co += m
    bm.normal_update()


EYE = (0.64, 32.86)       # |y|, z of the eyes
LIFT = biped.PELVIS_DROP   # su: the views' stance below the rest pose (see the end of build)


# The hairline as drawn on the side views, [(x, z), ...]: under the plate's lower edge, from the plate's end down
# over the temple (bare in front of it) to behind the ear's top, behind the ear and down to the nape.
HAIRLINE = [(-2.2, 31.25), (-0.65, 31.55), (-0.35, 32.2), (-0.22, 33.0), (0.1, 33.45), (0.45, 33.8), (0.8, 34.02),
            (1.1, 33.7), (1.45, 33.49), (3.2, 33.42)]


def hairline(c):
    """The scalp (the hair's dark ground) is above this height."""
    return ramp(c.x, HAIRLINE)


def paint_head(c, n):
    """The scalp above the hairline, the skin below (the mouth is in the relief, not painted)."""
    return SCALP if c.z > hairline(c) else SKIN


EAR_TURN = 24.0      # degrees: the ear turned out about its front edge, its back edge standing about 0.3 su off


def _ear_y(x, s):
    """The ear's outer face at x (its plane, turned out about its front edge)."""
    return s * (1.66 + (0.58 - x) * math.sin(math.radians(EAR_TURN)) + 0.06)


def ear_elems(s):
    """An ear (the right view: x -0.18 to 0.58, z 32.07 to 33.07): large, fleshy and pointed. An oval standing off the
    skull (turned out about its front edge), a thick rim (the helix) from the lobe up the back to a point up and
    behind, down the front to the ear's root; a heavy lobe. Its bowl is carved (ear_bowl)."""
    out = [ell((0.24, s * 1.74, 32.6), (0.32, 0.1, 0.46), (0, -14, -s * EAR_TURN))]
    rim = [(0.48, 32.1, 0.1), (0.18, 32.2, 0.1), (-0.04, 32.45, 0.1), (-0.14, 32.78, 0.095), (-0.15, 33.02, 0.08),
           (-0.17, 33.16, 0.06), (-0.2, 33.27, 0.04)]
    for (x0, z0, r0), (x1, z1, r1) in zip(rim, rim[1:]):
        out.append(cap((x0, _ear_y(x0, s), z0), (x1, _ear_y(x1, s), z1), 0.5 * (r0 + r1)))
    front = [(-0.15, 33.02, 0.07), (0.1, 33.0, 0.07), (0.36, 32.82, 0.06), (0.5, 32.6, 0.05)]
    for (x0, z0, r0), (x1, z1, r1) in zip(front, front[1:]):
        out.append(cap((x0, _ear_y(x0, s) - s * 0.02, z0), (x1, _ear_y(x1, s) - s * 0.02, z1), 0.5 * (r0 + r1)))
    out.append(ell((0.42, s * 1.72, 32.1), (0.15, 0.09, 0.14)))           # the lobe
    return out


def ear_bowl(s):
    """The ear's bowl (the concha), carved into its outer face."""
    return [ell((0.22, _ear_y(0.22, s) + s * 0.07, 32.6), (0.16, 0.08, 0.26), (0, -14, -s * EAR_TURN))]


# -- the plate ------------------------------------------------------------------------------------------------------

# The guard plate: a band round the forehead from temple to temple, tall in the middle and drawn to points at the
# temples (a crescent from above), its lower edge on the brow, leaning back, its top edge standing off the forehead
# so the locks rise behind it (the right view: the front 2.97 at its lower edge, z 33.3, and 2.55 at its top, 34.3;
# its ends at x 0.74, z 33.9). Its inner face: an elliptic cone round the axis PLATE_AXIS, its radii toward the front
# and the side at the lower edge and at the top.
PLATE_AXIS = (0.75, 0.0)
PLATE_Z = (33.3, 34.3)
PLATE_IN = ((2.1, 1.72), (1.68, 1.56))
PLATE_TH = 86.0                     # degrees round to each end
# its lower edge (z) by |angle|: straight up from the brow to the point in the right view (33.5 at 45 degrees round)
PLATE_LO = [(0.0, 33.3), (25.0, 33.36), (45.0, 33.5), (70.0, 33.72), (86.0, 33.88)]
PLATE_HI = [(0.0, 34.35), (12.0, 34.3), (35.0, 34.26), (65.0, 34.12), (80.0, 34.04), (86.0, 34.02)]  # its top edge,
                                    # a slight peak at the front's middle; the tip 0.14 tall
PLATE_THICK = 0.14                  # su: its outer face at the ridge this far before the inner cone (the right view)
PLATE_SECTION = (0.08, 0.3, 0.13)   # its section, a lens (the views): the rims, the ridge at the front, at the points
PLATE_BULGE = 0.6                   # the share of the ridge's thickness standing out before the rims (the rest inward)
PLATE_CREASE = (0.06, 15.0)         # a ridge down its middle: the radius 0.06 more at the front, fading by 15 degrees
PLATE_BEVEL = 0.06
PLATE_ROUND = (0.35,)               # the share of the lens's drop from its ridge that is the crease's (the rest rounds)


def plate_inner(th, z):
    """The plate's inner face at angle th (degrees) and height z, and its outward normal in plan."""
    t = (z - PLATE_Z[0]) / (PLATE_Z[1] - PLATE_Z[0])
    (f0, l0), (f1, l1) = PLATE_IN
    rf, rl = f0 + (f1 - f0) * t, l0 + (l1 - l0) * t
    a = math.radians(th)
    n = Vector((rl * math.cos(a), rf * math.sin(a), 0.0)).normalized()
    ridge = PLATE_CREASE[0] * max(0.0, 1.0 - abs(th) / PLATE_CREASE[1])
    p = Vector((PLATE_AXIS[0] + rf * math.cos(a), PLATE_AXIS[1] + rl * math.sin(a), z)) + n * ridge
    return p, n, rf, rl


def plate_ridge(th):
    """The plate's thickness along its ridge at angle th (degrees round from the front)."""
    rim, front, ends = PLATE_SECTION
    return front + (ends - front) * min(1.0, abs(th) / PLATE_TH) ** 1.2


def plate_t(th, v):
    """The plate's thickness at angle th and v (0 its lower edge, 1 its top): a lens, its ridge along the middle, a
    crease (PLATE_ROUND[0] of the drop is the crease's, straight) with rounded faces either side (the rest, a
    parabola), so each face turns from the ridge to its rim and shades by degrees in the sun."""
    rim, a = PLATE_SECTION[0], PLATE_ROUND[0]
    x = abs(2.0 * v - 1.0)
    return rim + (plate_ridge(th) - rim) * (1.0 - a * x - (1.0 - a) * x * x)


def under_plate(bm, margin=0.05):
    """The forehead kept inside the plate (`margin` su under its inner face, the lens's back) over the band it
    covers."""
    ax, ay = PLATE_AXIS
    for v in bm.verts:
        c = v.co
        th = math.degrees(math.atan2(c.y - ay, c.x - ax))
        if abs(th) > PLATE_TH or not ramp(abs(th), PLATE_LO) - 0.02 < c.z < ramp(abs(th), PLATE_HI) + 0.4:
            continue
        _, _, rf, rl = plate_inner(th, min(c.z, PLATE_Z[1]))
        m = margin + max(0.0, plate_ridge(th) - PLATE_THICK)        # the lens's back, deepest at its ridge
        rf, rl = rf - m, rl - m
        q = math.sqrt(((c.x - ax) / rf) ** 2 + ((c.y - ay) / rl) ** 2)
        if q > 1.0:
            c.x = ax + (c.x - ax) / q
            c.y = ay + (c.y - ay) / q


def plate(U, mat, na=64, nl=14):
    """The plate: a lens in section (PLATE_SECTION: thin rims, a ridge along its middle, thickest at the front), its
    outer face bowed out at the ridge from the old even plate's (PLATE_THICK, the right view's outline at the rims less
    the bow), its rim bevelled (the faction's cut plates with lit edges)."""
    bm = bmesh.new()
    ro, ri = [], []
    for i in range(nl + 1):
        o_, i_ = [], []
        for j in range(na + 1):
            th = -PLATE_TH + 2 * PLATE_TH * j / na
            lo, hi = ramp(abs(th), PLATE_LO), ramp(abs(th), PLATE_HI)
            p, n, _, _ = plate_inner(th, lo + (hi - lo) * i / nl)
            t = plate_t(th, i / nl)
            out_ = p + n * (PLATE_THICK - PLATE_BULGE * (plate_ridge(th) - t))
            i_.append(bm.verts.new(U.p(out_ - n * t)))
            o_.append(bm.verts.new(U.p(out_)))
        ro.append(o_)
        ri.append(i_)
    ridge = [v.co.copy() for v in ro[nl // 2]]          # the ridge's line along the middle, kept a hard lit edge
    outer, inner = [], []
    for i in range(nl):
        for j in range(na):
            outer.append(bm.faces.new((ro[i][j], ro[i][j + 1], ro[i + 1][j + 1], ro[i + 1][j])))
            inner.append(bm.faces.new((ri[i][j], ri[i + 1][j], ri[i + 1][j + 1], ri[i][j + 1])))
    for i in range(nl):
        for j in (0, na):
            bm.faces.new((ro[i][j], ro[i + 1][j], ri[i + 1][j], ri[i][j]))
    for i in (0, nl):
        for j in range(na):
            bm.faces.new((ro[i][j], ri[i][j], ri[i][j + 1], ro[i][j + 1]))
    o = leg._crisp('psion_plate', bm, mat, outer, inner, PLATE_BEVEL)
    # the bevel leaves slivers and slits at the points: cleared and closed
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=2e-3 * U.k)
    bmesh.ops.dissolve_degenerate(bm, dist=2e-3 * U.k, edges=bm.edges)
    bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0)
    rest = [e for e in bm.edges if e.is_boundary]
    if rest:
        bmesh.ops.contextual_create(bm, geom=rest)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    kd = kdtree.KDTree(len(ridge))
    for k, co in enumerate(ridge):
        kd.insert(co, k)
    kd.balance()
    on = {v for v in bm.verts if kd.find(v.co)[2] < 1e-4 * U.k}
    for e in bm.edges:
        if e.verts[0] in on and e.verts[1] in on:
            e.smooth = False
    bm.to_mesh(o.data)
    bm.free()
    return o


def plate_top(th):
    """The plate's top edge (z) at angle th (degrees round from the front)."""
    return ramp(abs(th), PLATE_HI)


# -- the dreadlocks -------------------------------------------------------------------------------------------------

LOCK_R = 0.24          # su: a lock's radius (the right view: 7 to 8 locks across the crown's 3.9 su, 0.5 each)
LOCK_TWIST, LOCK_PITCH = 0.2, 0.35   # the rope's two lobes (their bulge, a fraction of r) and their turn's length (su)
LOCK_NOTCH = 0.1                     # the braid's notches: the radius that much less between the turns
POLE = Vector((3.6, 0.0, 33.6))   # the locks are swept back from the forehead, away from here, and fall


class Scalp:
    """The head's surface (a BVH of its mesh) for the locks to lie on."""

    def __init__(self, tree):
        self.tree = tree

    def at(self, p, h):
        """The surface's point nearest p, `h` su off it, and its normal."""
        q, n, _, _ = self.tree.find_nearest(Vector(p))
        return q + n * h, n

    def toward(self, th, z, h):
        """The surface's point at angle th round the head (0 the front, 90 the left) and height z, h su off it: the
        first hit of a ray from outside toward the head's axis."""
        (cx, cy, _), _ = CRANIUM
        t = math.radians(th)
        d = Vector((math.cos(t), math.sin(t), 0.0))
        o = Vector((cx, cy, z)) + d * 6.0
        q, n, _, _ = self.tree.ray_cast(o, -d)
        return q + n * h, n


def crawl(scalp, root, lift, grav, length, release=-0.2, step=0.08):
    """A lock lying on the scalp from `root`: swept away from the forehead (POLE) and falling (`grav`, growing along
    it), `lift(p)` su off the scalp, until it has run `length` or the scalp turns under (its normal's z below
    `release`). Returns its points and its direction at the end."""
    p, n = scalp.at(root, lift(root))
    pts, d, s = [p], Vector((0, 0, -1)), 0.0
    while s < length:
        g = grav[0] + (grav[1] - grav[0]) * s / length
        d = (p - POLE).normalized() + Vector((0, 0, -g))
        d -= d.dot(n) * n
        d.normalize()
        q = p + d * step
        p, n = scalp.at(q, lift(q))
        pts.append(p)
        s += step
        if n.z < release:
            break
    return pts, d


# The body the locks lie on, from the body component (cmp_psion_body as built on 2026-12-18 after the review's
# set_back: its neck, shoulders and guards 0.8 su behind the biped's, so its trunk stands 0.8 nearer the back of the
# head; measured by rays in the stance, in this head's frame: the head's joint at (0.45, 0, 30.2)): the neck, the
# collar round it (a cone, its top 30.75), the shoulders' and the upper back's tops (a height field), the back (the
# back plate, its top edge at about 27.8, the upper back above it) and the chest in front; the guards beside, their
# inner faces by height (GUARD).
NECK = ((0.7, 0.0), 1.15, 31.5)            # axis (x, y), radius, top (the head covers it above; its own top 31.94)
COLLAR = ((1.0, 0.0), 1.6, 30.75)          # its front 2.54-2.67, its back -0.55, its sides 1.5-1.65
TOP_X = [-3.2, -3.0, -2.8, -2.6, -2.4, -2.2, -2.0, -1.8, -1.6, -1.4, -1.2, -1.0, -0.8, -0.6, -0.4, -0.2, 0.0, 0.2, 0.4, 0.6, 0.8, 1.0, 1.2, 1.4, 1.6, 1.8, 2.0, 2.2, 2.4, 2.6]
TOP_Y = [0.0, 0.3, 0.6, 0.9, 1.2, 1.5, 1.8, 2.1, 2.4, 2.7, 3.0]
TOP_Z = [
    [24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00],
    [24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00],
    [24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00],
    [24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00, 24.00],
    [24.00, 24.00, 24.00, 26.68, 26.91, 26.76, 24.00, 14.64, 24.00, 24.00, 24.00],
    [24.00, 26.80, 27.13, 27.29, 27.39, 27.34, 27.11, 26.94, 14.71, 24.00, 24.00],
    [27.15, 27.24, 27.53, 27.71, 27.78, 27.75, 27.60, 27.35, 27.13, 14.63, 24.00],
    [27.51, 27.62, 27.84, 27.79, 27.76, 27.77, 27.84, 27.71, 27.39, 27.04, 14.38],
    [27.77, 27.77, 27.60, 27.77, 27.84, 27.81, 27.66, 27.81, 27.70, 27.25, 27.28],
    [27.71, 27.79, 27.91, 28.00, 28.03, 28.00, 27.87, 27.60, 27.83, 27.55, 28.30],
    [28.47, 28.44, 28.36, 28.26, 28.19, 28.14, 28.02, 27.78, 27.77, 27.73, 28.80],
    [29.54, 29.51, 29.40, 29.13, 28.47, 28.26, 28.12, 27.90, 27.48, 28.43, 29.03],
    [29.72, 29.70, 29.62, 29.48, 29.19, 28.57, 28.26, 28.04, 27.62, 28.79, 29.12],
    [29.82, 29.82, 29.80, 29.73, 29.57, 29.32, 28.56, 28.23, 27.90, 28.99, 29.24],
    [29.89, 29.93, 30.01, 30.02, 29.91, 29.76, 29.58, 29.37, 29.18, 29.09, 29.29],
    [29.96, 30.06, 30.21, 30.26, 30.17, 30.04, 29.89, 29.74, 29.59, 29.46, 29.31],
    [30.03, 30.17, 30.36, 30.43, 30.36, 30.21, 30.06, 29.91, 29.76, 29.62, 29.47],
    [30.08, 30.24, 30.46, 30.52, 30.46, 30.31, 30.15, 30.00, 29.85, 29.69, 29.54],
    [30.07, 30.26, 30.49, 30.55, 30.48, 30.33, 30.17, 30.02, 29.86, 29.70, 29.54],
    [29.96, 30.21, 30.46, 30.52, 30.45, 30.30, 30.14, 29.97, 29.81, 29.65, 29.49],
    [29.48, 30.03, 30.36, 30.43, 30.35, 30.19, 30.02, 29.86, 29.69, 29.52, 29.35],
    [28.99, 29.07, 30.13, 30.25, 30.14, 29.96, 29.79, 29.61, 29.42, 29.24, 29.06],
    [28.48, 28.63, 28.99, 29.31, 29.53, 29.51, 29.33, 28.82, 28.49, 28.23, 28.93],
    [28.36, 28.43, 28.67, 28.94, 29.06, 29.01, 28.75, 28.47, 28.27, 28.21, 28.63],
    [28.34, 28.38, 28.48, 28.62, 28.71, 28.64, 28.48, 28.32, 28.10, 28.28, 27.94],
    [28.33, 28.35, 28.40, 28.45, 28.47, 28.43, 28.33, 28.17, 28.16, 28.16, 27.14],
    [28.31, 28.32, 28.34, 28.37, 28.36, 28.32, 28.21, 28.04, 28.26, 27.91, 27.19],
    [28.26, 28.27, 28.29, 28.31, 28.29, 28.24, 28.12, 28.07, 28.13, 27.75, 27.31],
    [28.19, 28.20, 28.22, 28.24, 28.22, 28.16, 28.03, 28.15, 28.02, 27.63, 26.95],
    [28.08, 28.09, 28.12, 28.14, 28.12, 28.04, 27.89, 28.16, 27.89, 27.47, 26.64],
]
BACK_Z = [25.0, 25.15, 25.3, 25.45, 25.6, 25.75, 25.9, 26.05, 26.2, 26.35, 26.5, 26.65, 26.8, 26.95, 27.1, 27.25, 27.4, 27.55, 27.7, 27.85, 28.0, 28.15, 28.3, 28.45, 28.6, 28.75, 28.9, 29.05, 29.2, 29.35, 29.5, 29.65, 29.8]
BACK_X = [
    [-1.86, -1.91, -1.98, -2.01, -1.92, -1.85, -1.72, -1.55, -1.36, -1.14, -0.86],
    [-1.93, -1.98, -2.05, -2.09, -2.01, -1.95, -1.83, -1.66, -1.44, -1.19, -0.89],
    [-1.99, -2.04, -2.12, -2.16, -2.16, -2.03, -1.92, -1.77, -1.54, -1.26, -0.93],
    [-2.04, -2.09, -2.17, -2.22, -2.23, -2.11, -2.01, -1.86, -1.65, -1.34, -0.97],
    [-2.08, -2.13, -2.22, -2.27, -2.28, -2.25, -2.07, -1.94, -1.74, -1.43, -1.03],
    [-2.12, -2.17, -2.26, -2.32, -2.33, -2.30, -2.13, -2.00, -1.81, -1.53, -1.10],
    [-2.15, -2.20, -2.29, -2.35, -2.37, -2.34, -2.25, -2.05, -1.88, -1.61, -1.18],
    [-2.17, -2.22, -2.32, -2.38, -2.40, -2.37, -2.29, -2.09, -1.92, -1.67, -1.26],
    [-2.18, -2.23, -2.33, -2.40, -2.42, -2.39, -2.31, -2.21, -1.96, -1.72, -1.33],
    [-2.18, -2.24, -2.34, -2.41, -2.43, -2.40, -2.33, -2.22, -1.98, -1.75, -1.38],
    [-2.18, -2.23, -2.34, -2.41, -2.43, -2.41, -2.34, -2.23, -2.08, -1.76, -1.40],
    [-2.17, -2.22, -2.33, -2.40, -2.43, -2.41, -2.34, -2.23, -2.08, -1.76, -1.39],
    [-2.14, -2.20, -2.31, -2.39, -2.42, -2.40, -2.32, -2.22, -2.07, -1.85, -1.37],
    [-2.11, -2.17, -2.29, -2.36, -2.39, -2.37, -2.30, -2.20, -2.04, -1.82, -1.48],
    [-2.06, -2.13, -2.25, -2.33, -2.36, -2.34, -2.27, -2.16, -2.01, -1.78, -1.62],
    [-1.93, -2.00, -2.12, -2.21, -2.25, -2.23, -2.15, -2.04, -1.86, -1.60, -1.60],
    [-1.86, -1.93, -2.06, -2.16, -2.19, -2.18, -2.10, -1.98, -1.79, -1.51, -1.59],
    [-1.78, -1.84, -1.99, -2.09, -2.13, -2.11, -2.03, -1.90, -1.71, -1.40, -1.57],
    [-1.70, -1.75, -1.90, -2.01, -2.05, -2.03, -1.94, -1.81, -1.60, -1.24, -1.54],
    [-1.36, -1.37, -1.79, -1.91, -1.95, -1.93, -1.84, -1.69, -1.45, -0.34, -1.51],
    [-1.31, -1.32, -1.35, -1.40, -1.44, -1.40, -1.23, -0.85, -0.54, -0.34, -1.48],
    [-1.27, -1.27, -1.28, -1.27, -1.25, -1.18, -0.95, -0.69, -0.46, -0.35, -1.44],
    [-1.23, -1.23, -1.22, -1.18, -1.10, -0.96, -0.76, -0.55, -0.41, -0.36, -1.40],
    [-1.20, -1.20, -1.17, -1.12, -1.01, -0.85, -0.65, -0.46, -0.53, -0.99, -1.35],
    [-1.18, -1.18, -1.15, -1.08, -0.96, -0.79, -0.59, -0.44, -0.41, -0.94, -1.30],
    [-1.18, -1.17, -1.13, -1.06, -0.93, -0.76, -0.56, -0.43, -0.40, -0.83, -1.24],
    [-1.19, -1.18, -1.13, -1.04, -0.90, -0.72, -0.55, -0.44, -0.42, -0.69, -1.12],
    [-1.20, -1.18, -1.12, -1.02, -0.86, -0.68, -0.54, -0.44, -0.42, -0.49, -0.97],
    [-1.17, -1.15, -1.09, -0.97, -0.79, -0.64, -0.52, -0.43, -0.40, -0.36, -0.67],
    [-1.12, -1.10, -1.03, -0.90, -0.72, -0.59, -0.49, -0.41, -0.35, -0.28, -0.16],
    [-1.03, -1.01, -0.93, -0.78, -0.64, -0.53, -0.43, -0.35, -0.27, -0.16, 0.07],
    [-0.89, -0.86, -0.77, -0.66, -0.55, -0.46, -0.37, -0.27, -0.15, 0.07, 0.50],
    [-0.66, -0.63, -0.60, -0.55, -0.47, -0.38, -0.27, -0.15, 0.07, 0.50, 0.50],
]      # by height (rising) and |y|; 0.5: nothing behind
FRONT = {0.0: [(25.0, 3.66), (25.5, 3.71), (26.0, 3.83), (26.5, 3.95), (27.0, 3.97), (27.5, 3.67), (28.0, 2.77),
               (28.5, 2.75), (29.0, 2.72)],
         1.0: [(25.0, 3.37), (25.5, 3.53), (26.0, 3.66), (26.5, 3.8), (27.0, 3.93), (27.5, 3.69), (28.0, 2.78),
               (28.5, 2.51), (29.0, 2.42)],
         2.0: [(25.0, 2.89), (25.5, 3.12), (26.0, 3.28), (26.5, 3.46), (27.0, 3.52), (27.5, 3.3), (28.0, 2.89),
               (28.5, 1.44), (29.0, 1.21)]}
GUARD = [(27.0, 2.86), (27.5, 2.83), (28.0, 2.8), (28.5, 2.31), (29.0, 2.54), (29.3, 2.97), (29.6, 3.3)]   # z, |y|


# the guards' tops over (x, |y|) (rays down on the guards of cmp_psion_body as built on 2026-12-22, in this head's
# frame): a lock over the shoulder may lie on a guard's inner slope (the top view: the hair to |y| 3.2), never in it
GT_X = [-1.8, -1.5, -1.2, -0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 0.9, 1.2, 1.5]
GT_Y = [2.0, 2.2, 2.4, 2.6, 2.8, 3.0, 3.2, 3.4, 3.6, 3.8]
GT_Z = [
    [None, None, None, None, None, None, None, None, 28.04, 28.18],   # x -1.8
    [None, None, None, None, None, 27.91, 28.32, 28.80, 28.90, 28.95],   # x -1.5
    [None, None, None, None, 28.45, 28.80, 28.97, 29.16, 29.19, 29.21],   # x -1.2
    [None, None, None, 28.67, 28.94, 29.13, 29.24, 29.33, 29.38, 29.41],   # x -0.9
    [None, None, 28.62, 28.96, 29.16, 29.31, 29.38, 29.44, 29.49, 29.53],   # x -0.6
    [None, None, 28.84, 29.10, 29.28, 29.37, 29.46, 29.53, 29.60, 29.64],   # x -0.3
    [None, 28.42, 28.90, 29.15, 29.31, 29.40, 29.49, 29.59, 29.68, 29.75],   # x 0.0
    [None, 28.35, 28.87, 29.13, 29.29, 29.39, 29.47, 29.56, 29.64, 29.69],   # x 0.3
    [None, None, 28.73, 29.02, 29.21, 29.33, 29.41, 29.48, 29.53, 29.57],   # x 0.6
    [None, None, None, 28.80, 29.04, 29.20, 29.32, 29.37, 29.42, 29.45],   # x 0.9
    [None, None, None, None, 28.71, 28.94, 29.08, 29.19, 29.25, 29.29],   # x 1.2
    [None, None, None, None, 27.74, 28.31, 28.64, 28.96, 29.04, 29.09],   # x 1.5
]


def guard_top(x, ay):
    """The guards' top at (x, |y|), or None off them (a cell half off a guard counts as its highest corner)."""
    if not (GT_X[0] <= x <= GT_X[-1] and GT_Y[0] <= ay <= GT_Y[-1]):
        return None
    i = min(len(GT_X) - 2, int((x - GT_X[0]) / (GT_X[1] - GT_X[0])))
    j = min(len(GT_Y) - 2, int((ay - GT_Y[0]) / (GT_Y[1] - GT_Y[0])))
    c = [GT_Z[i][j], GT_Z[i + 1][j], GT_Z[i][j + 1], GT_Z[i + 1][j + 1]]
    known = [v for v in c if v is not None]
    if not known:
        return None
    if len(known) < 4:
        return max(known)
    u = (x - GT_X[i]) / (GT_X[i + 1] - GT_X[i])
    w = (ay - GT_Y[j]) / (GT_Y[j + 1] - GT_Y[j])
    return (1 - u) * (1 - w) * c[0] + u * (1 - w) * c[1] + (1 - u) * w * c[2] + u * w * c[3]


def _bilinear(xs, ys, zs, x, y):
    x = max(xs[0], min(xs[-1], x))
    y = max(ys[0], min(ys[-1], y))
    i = max(0, min(len(xs) - 2, next((k for k in range(len(xs) - 1) if x <= xs[k + 1]), len(xs) - 2)))
    j = max(0, min(len(ys) - 2, next((k for k in range(len(ys) - 1) if y <= ys[k + 1]), len(ys) - 2)))
    u = (x - xs[i]) / (xs[i + 1] - xs[i])
    v = (y - ys[j]) / (ys[j + 1] - ys[j])
    return ((1 - u) * (1 - v) * zs[i][j] + u * (1 - v) * zs[i + 1][j] + (1 - u) * v * zs[i][j + 1]
            + u * v * zs[i + 1][j + 1])


def _by_y(table, y, z):
    ay = min(2.0, abs(y))
    lo, hi = (0.0, 1.0) if ay <= 1.0 else (1.0, 2.0)
    k = (ay - lo) / (hi - lo)
    return (1 - k) * ramp(z, table[lo]) + k * ramp(z, table[hi])


def push_body(p, r):
    """`p` moved out of the body (proxy), `r` su clear of it."""
    p = Vector(p)
    for (ax, ay), rad, top in (COLLAR, NECK):
        h = Vector((p.x - ax, p.y - ay, 0.0))
        if p.z < top + r and h.length < rad + r:
            p += h.normalized() * (rad + r - h.length)
    ay = abs(p.y)
    # the tables' samples are 0.25-0.6 su apart: the envelope of the neighbours, so the curved back stays outside
    zt = max(_bilinear(TOP_X, TOP_Y, TOP_Z, p.x + dx, ay + dy) for dx in (-0.1, 0, 0.1) for dy in (-0.15, 0, 0.15))
    xb = min(_bilinear(BACK_Z, TOP_Y, BACK_X, p.z + dz, ay + dy) for dz in (-0.15, 0, 0.15) for dy in (-0.15, 0, 0.15))
    xf = _by_y(FRONT, p.y, p.z)
    if p.z < zt + r and xb - r < p.x < xf + r and abs(p.y) < 3.3:
        moves = [(zt + r - p.z, 'up'), (p.x - (xb - r), 'back'), ((xf + r) - p.x, 'front')]
        d, how = min(moves)
        if how == 'up':
            p.z = zt + r
        elif how == 'back':
            p.x = xb - r
        else:
            p.x = xf + r
    g = ramp(p.z, GUARD)
    if p.z < 29.6 + r and abs(p.y) > g - r and -2.1 < p.x < 2.1:
        zg = guard_top(p.x, abs(p.y))
        if zg is not None and p.z > zg - 0.5 * r:      # over a guard: on its top
            p.z = max(p.z, zg + r)
        else:                                          # beside it: off its inner face
            p.y = math.copysign(g - r, p.y)
    return p


def back_x(y, z, r):
    """The x of a lock's end lying on the back plate at (y, z)."""
    return min(_bilinear(BACK_Z, TOP_Y, BACK_X, z + dz, abs(y) + dy) for dz in (-0.15, 0, 0.15)
               for dy in (-0.15, 0, 0.15)) - (1.0 + LOCK_TWIST) * r - 0.06


def hang(start, d, end, solid, r, n=28):
    """A lock's hanging part from `start` (leaving the scalp along `d`) to `end`: a curve falling to hang straight at
    the end, kept `r` clear of the head (`solid`: a BVH) and the body."""
    a, b = Vector(start), Vector(end)
    L = (b - a).length
    c1 = a + d * (0.35 * L)
    c2 = b + Vector((0, 0, 0.4 * L))
    pts = []
    for i in range(1, n + 1):
        t = i / n
        pts.append((1 - t) ** 3 * a + 3 * (1 - t) ** 2 * t * c1 + 3 * (1 - t) * t * t * c2 + t ** 3 * b)
    return settle([a] + pts, solid, r)[1:]


def _inside(solid, p, d=Vector((0.31, 0.17, 0.93)).normalized()):
    n = 0
    for _ in range(40):
        h = solid.ray_cast(p, d)
        if h[0] is None:
            break
        n += 1
        p = h[0] + d * 1e-5
    return n % 2 == 1


def clear_head(p, solid, r):
    """`p` moved `r` clear of the head. Near the surface its face says which side p is on; further off (where the
    nearest point can be an edge seen from the wrong face: below the throat's rim) a ray's crossings do."""
    q, nrm, _, dist = solid.find_nearest(p)
    if q is None:
        return p
    if dist > 0.3:
        if not _inside(solid, p):
            return p
        return q + (q - p).normalized() * r
    side = (p - q).dot(nrm)
    if side < 0 or dist < r:
        return q + nrm * r
    return p


def settle(pts, solid, r, rounds=4):
    """Push the points out of the head and the body, smoothing between (the ends stay); `r` the lock's radius, kept
    clear with its twist's bulge."""
    r = r * (1.0 + LOCK_TWIST)
    pts = [Vector(p) for p in pts]
    for _ in range(rounds):
        for i in range(1, len(pts)):
            pts[i] = push_body(clear_head(pts[i], solid, r + 0.02), r + 0.06)
        sm = pts[:]
        for i in range(1, len(pts) - 1):
            sm[i] = 0.25 * pts[i - 1] + 0.5 * pts[i] + 0.25 * pts[i + 1]
        pts = sm
    for i in range(1, len(pts)):
        pts[i] = push_body(clear_head(pts[i], solid, r + 0.02), r + 0.06)
    return pts


def _catmull(points, steps):
    p = [Vector(q) for q in points]
    ext = [2 * p[0] - p[1]] + p + [2 * p[-1] - p[-2]]
    out = []
    for i in range(1, len(ext) - 2):
        p0, p1, p2, p3 = ext[i - 1], ext[i], ext[i + 1], ext[i + 2]
        for j in range(steps):
            t = j / steps
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t * t * t))
    out.append(p[-1])
    return out


def lock_tube(bm, pts, r, phase=0.0, step=0.09, segs=8, twist=LOCK_TWIST, pitch=LOCK_PITCH, notch=LOCK_NOTCH):
    """A dreadlock along `pts` (base su) into `bm`: a rope of radius `r`, its section two-lobed and turning along it,
    notched between the turns (a braided lock, as painted), thinner at the root, tapering over its last 0.5 su."""
    P = _catmull(pts, 3)
    L = [0.0]
    for a, b in zip(P, P[1:]):
        L.append(L[-1] + (b - a).length)
    total = L[-1]
    n_s = max(4, int(total / step))
    samples, j = [], 0
    for k in range(n_s + 1):
        d = total * k / n_s
        while j < len(L) - 2 and L[j + 1] < d:
            j += 1
        f = (d - L[j]) / max(L[j + 1] - L[j], 1e-9)
        samples.append((P[j].lerp(P[j + 1], f), d))
    nrm = None
    rings = []
    for k, (q, d) in enumerate(samples):
        tan = (samples[min(k + 1, n_s)][0] - samples[max(k - 1, 0)][0]).normalized()
        if nrm is None:
            nrm = tan.orthogonal().normalized()
        nrm = (nrm - nrm.dot(tan) * tan).normalized()          # carried along (no flips)
        bn = tan.cross(nrm)
        root = min(1.0, 0.7 + 0.3 * d / 0.3)
        f = min(1.0, (total - d) / 0.5)
        tip = 0.3 + 0.7 * f * f * (3 - 2 * f)
        rr = r * root * tip * (1.0 - notch * (0.5 + 0.5 * math.cos(2 * math.pi * d / pitch + phase)))
        ring = []
        for m in range(segs):
            t = 2 * math.pi * m / segs
            w = rr * (1.0 + twist * math.cos(2 * t - 2 * math.pi * d / pitch + phase))
            ring.append(bm.verts.new(q + w * (math.cos(t) * nrm + math.sin(t) * bn)))
        rings.append(ring)
    for ra, rb in zip(rings, rings[1:]):
        for m in range(segs):
            bm.faces.new((ra[m], ra[(m + 1) % segs], rb[(m + 1) % segs], rb[m]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])


# The player's colour on the hair: blue wraps round a few locks (the back and left views), WRAP_TALL su tall, where
# the locks lie in the open from the game camera: four down the upper back below the skull, one beside each side of
# the neck (the temple locks on their way to the shoulders, where they run straight: clear of the joins in their
# paths): (the lock: its tag, the wrap's middle height). All the blue on the Colonists is the player's. At 0.3 su,
# round the locks at the nape under the skull, they showed in 1 px at most at 64 px per tile (the Fable review).
WRAPS = [(('front', -48), 29.3), (('front', -12), 29.0), (('front', 24), 29.15), (('front', 48), 29.4),
         (('temple', 1), 30.0), (('back', -135), 29.4)]
WRAP_TALL = 1.0


def wrap_tube(bm, pts, r, z, tall=WRAP_TALL, segs=10):
    """A band round the lock along `pts` where it passes height z: `tall` su long (along the lock, a ring every 0.1 su
    so it follows the lock's bend), its edges rounded, standing just proud of the rope's lobes."""
    P = _catmull(pts, 3)
    L = [0.0]
    for a, b in zip(P, P[1:]):
        L.append(L[-1] + (b - a).length)
    k = next((j for j in range(1, len(P)) if P[j - 1].z >= z > P[j].z), None)
    if k is None:
        return
    mid = L[k]
    rings = []
    nrm = None
    n = max(1, round((0.84 * tall) / 0.1))
    prof = [(-0.5, 0.9)] + [(-0.42 + 0.84 * k / n, 1.0) for k in range(n + 1)] + [(0.5, 0.9)]
    for off, f in prof:
        d = min(max(mid + off * tall, 0.0), L[-1])
        j = max(1, next((m for m in range(1, len(L)) if L[m] >= d), len(L) - 1))
        u = (d - L[j - 1]) / max(L[j] - L[j - 1], 1e-9)
        q = P[j - 1].lerp(P[j], u)
        tan = (P[j] - P[j - 1]).normalized()
        if nrm is None:
            nrm = tan.orthogonal().normalized()
        nrm = (nrm - nrm.dot(tan) * tan).normalized()
        bn = tan.cross(nrm)
        rr = r * (1.0 + LOCK_TWIST + 0.08) * f
        rings.append([bm.verts.new(q + rr * (math.cos(2 * math.pi * m / segs) * nrm
                                              + math.sin(2 * math.pi * m / segs) * bn)) for m in range(segs)])
    for ra, rb in zip(rings, rings[1:]):
        for m in range(segs):
            bm.faces.new((ra[m], ra[(m + 1) % segs], rb[(m + 1) % segs], rb[m]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])


def _rand(i, k):
    """A fixed pseudo-random number in [0, 1) for lock i (so a build is always the same)."""
    return (math.sin(i * 12.9898 + k * 78.233) * 43758.5453) % 1.0


def _lift_front(p):
    """The front row lies over the others behind the crown (it covers their roots), sunk a little into the scalp
    (painted the hair's colour) so the crown stays low."""
    behind = min(1.0, max(0.0, (0.8 - p.x) / 1.6))
    # just behind the plate's top edge they stand off the skull, filling up to the plate (the right view)
    edge = min(1.0, max(0.0, (34.5 - p.z) / 0.25)) * min(1.0, max(0.0, (p.x - 1.4) / 0.4))
    return 0.02 + 0.45 * LOCK_R + 0.06 * behind + 0.2 * edge


def _lift_low(p):
    return 0.02 + 0.4 * LOCK_R


def locks(scalp, solid):
    """The dreadlocks' paths: (points, radius). Rooted in rows: along the plate's top edge (swept back over the crown
    and down the back; the outer ones over the shoulders to the chest); a short row round the crown's top; under the
    plate's ends (back over the temples); above and behind the ears (down beside the neck, filling behind the jaw, and
    to the chest); round the back of the head in staggered rows (down the back)."""
    r = LOCK_R
    out, tags = [], {}
    i = 0
    # the front row, on top: behind the plate's top edge, temple to temple
    for th in [-72 + 12 * k for k in range(13)]:
        root = scalp.toward(th, plate_top(th) - 0.12, 0.0)[0]
        front = abs(th) >= 60
        pts, d = crawl(scalp, root, _lift_front if not front else (lambda q: 0.02 + r + 0.04),
                       (0.25, 1.2 if front else 0.6), 6.0 if not front else 2.4)
        s = math.copysign(1.0, th) if th else 1.0
        pts = [clear_head(q, solid, r + 0.02) for q in pts]
        tags[('front', th)] = len(out)
        if front:
            out.append((pts + chest_path(pts[-1], d, s, i, solid), r))
        else:
            out.append((pts + back_path(pts[-1], d, i, solid), r))
        i += 1
    # the crown's top, under the front row: a short fan, back and down
    for th in (180, 140, -140):
        root = scalp.toward(th, 34.5, 0.0)[0]
        pts, d = crawl(scalp, root, _lift_low, (0.5, 1.3), 5.0)
        pts = [clear_head(q, solid, r + 0.02) for q in pts]
        out.append((pts + back_path(pts[-1], d, i, solid), r))
        i += 1
    # under the plate's ends: back over the temples above the ears, down the back
    for th in (88,):
        for s in (1, -1):
            root = scalp.toward(s * th, 33.9 - 0.006 * (th - 84), 0.0)[0]
            pts, d = crawl(scalp, root, _lift_low, (0.15, 0.9), 2.6)
            pts = [clear_head(q, solid, r + 0.02) for q in pts]
            tags[('temple', s)] = len(out)
            out.append((pts + shoulder_path(pts[-1], d, s, i, solid), r))
            i += 1
    # the temples, above the ears: down steeply beside the face, over the shoulders to the chest
    for th in (98, 108):
        for s in (1, -1):
            root = scalp.toward(s * th, 33.62 - 0.006 * (th - 98), 0.0)[0]
            pts, d = crawl(scalp, root, lambda q: 0.02 + r + 0.06, (1.0, 2.5), 1.4)
            pts = [clear_head(q, solid, r + 0.02) for q in pts]
            out.append((pts + chest_path(pts[-1], d, s, i, solid), r))
            i += 1
    # behind the ears: straight down beside the neck (the views fill behind the jaw, under the ear)
    for th, z in ((114, 33.3), (126, 33.08), (138, 32.85)):
        for s in (1, -1):
            root = scalp.toward(s * th, z, 0.0)[0]
            pts, d = crawl(scalp, root, lambda q: 0.02 + r + 0.02, (1.6, 3.0), 0.5)
            pts = [clear_head(q, solid, r + 0.02) for q in pts]
            out.append((pts + neck_path(pts[-1], d, s, i, solid), r))
            i += 1
    # the crown and the back of the head: down the back, under the front row (staggered rows, no parting)
    rows = [(34.4, (90, 115, 140, 165, -165, -140, -115, -90)),
            (33.6, (135, 160, -160, -135)), (32.75, (150, 180, -150))]
    for z, ths in rows:
        for th in ths:
            root = scalp.toward(th, z, 0.0)[0]
            pts, d = crawl(scalp, root, _lift_low, (0.6, 1.4), 5.0)
            pts = [clear_head(q, solid, r + 0.02) for q in pts]
            if z == 33.6:
                tags[('back', th)] = len(out)
            if abs(th) <= 150 and z < 34:
                out.append((pts + shoulder_path(pts[-1], d, math.copysign(1.0, th), i, solid), r))
            else:
                out.append((pts + back_path(pts[-1], d, i, solid), r))
            i += 1
    return out, tags


def back_path(start, d, i, solid):
    """Down the back from the head, over the back plate's top edge, to the shoulder blades, fanning out over the
    upper back to |y| 3 behind the guards (the top view; the back view: the ends at z 25.9 in the middle to 26.8 at
    |y| 2, staggered up to 0.9 su: a ragged V)."""
    y = max(-3.0, min(3.0, start.y * 1.9))
    z = 25.9 + 0.9 * min(1.0, abs(y) / 2.0) + 0.9 * _rand(i, 1)
    end = Vector((back_x(y, z, LOCK_R + 0.03), y, z))
    drop = push_body(Vector((start.x - 0.12, 0.3 * start.y + 0.7 * y, 28.4)), LOCK_R + 0.03)   # fanning as they fall
    return hang(start, d, drop, solid, LOCK_R, n=16) + hang(drop, Vector((0, 0, -1)), end, solid, LOCK_R, n=10)


def shoulder_path(start, d, s, i, solid):
    """Down behind the ear beside the neck, over the top of the back between the collar and the guard, onto the
    guard's inner slope (|y| 2.3 to 3.25)."""
    x = -0.9 - 0.6 * _rand(i, 6)
    y = s * (2.3 + 0.95 * _rand(i, 7))          # over the trapezius onto the guard's inner slope (the top view)
    top = max(_bilinear(TOP_X, TOP_Y, TOP_Z, x, abs(y)), guard_top(x, abs(y)) or 0.0)
    end = Vector((x, y, top + LOCK_R + 0.03))
    return hang(start, d, end, solid, LOCK_R)


def neck_path(start, d, s, i, solid):
    """Down from behind the ear beside the neck (x -0.3 to 0.6), out onto the shoulder's top toward the guard (|y| 1.95
    to 2.6: the top view's hair over the shoulders)."""
    x = -0.3 + 0.9 * _rand(i, 8)
    y = s * (1.95 + 0.65 * _rand(i, 9))
    top = max(_bilinear(TOP_X, TOP_Y, TOP_Z, x, abs(y)), guard_top(x, abs(y)) or 0.0)
    end = Vector((x, y, top + LOCK_R + 0.03))
    return hang(start, Vector((0, 0, -1)), end, solid, LOCK_R, n=20)


def chest_path(start, d, s, i, solid):
    """Beside the neck, over the shoulder's top and down the chest beside its panel, lying on it (their ends at z
    26.7-27.6)."""
    y = s * (1.45 + 1.0 * _rand(i, 2))
    z = 26.7 + 0.9 * _rand(i, 3)
    end = Vector((_by_y(FRONT, y, z) + LOCK_R * (1.0 + LOCK_TWIST) + 0.04 + 0.12 * _rand(i, 4), y, z))
    mid = push_body(Vector((1.25, s * 1.9, 30.0)), LOCK_R + 0.02)      # steeply down from the ear (x 1.0-1.5 at z 30)
    a = hang(start, d, mid, solid, LOCK_R, n=12)
    b = hang(mid, (mid - Vector(start)).normalized(), end, solid, LOCK_R, n=22)
    return a + b


# -- eyes -------------------------------------------------------------------------------------------------------------

HALO = (0.68, 32.79, 0.56, 0.25)      # the glow's spill round each eye: its middle (|y|, z) and half sizes (along, up)
HALO_REACH = 0.26                    # su: the spill drawn only where the skin stands less far before the eye's middle
EYE_SIZE = (0.12, 0.36, 0.12)        # the eye's half sizes (deep, along, up): a narrow slit under the scowl
EYE_SINK = -0.04                      # su: the eye's middle sunk below the socket's skin
EYE_TILT = 16.0                      # degrees: its outer corner up (the two make the scowl's V)


def _halo(hit, eye, nrm, s, segs=24, rings=5, lift=0.015):
    """The eye's glow spilt on the skin, as the painting has it: an oval round the eye's lower half, over the lower
    lid and the outer cheekbone (so it shows from the game camera, which never sees the deep-set eye itself). A polar
    grid, every point laid on the skin by a ray from the front (it follows the socket and the lid), drawn in where the
    skin stands more than 0.12 su before the eye's middle (no streak forward in profile, no tear toward the nose)."""
    y0, z0, a, b = HALO
    limit = eye.x + HALO_REACH
    ct, st = math.cos(math.radians(EYE_TILT)), math.sin(math.radians(EYE_TILT))

    def at(f, t):          # a point of the oval (tilted as the eye, its outer end up), as (y, z)
        u, v = f * a * math.cos(t), f * b * math.sin(t)
        return s * (y0 + u * ct - v * st), z0 + u * st + v * ct
    bm = bmesh.new()
    c, cn = hit((9.0, s * y0, z0), (-1, 0, 0))
    mid = bm.verts.new(c + cn * lift)
    grid = []
    for k in range(segs):
        t = 2 * math.pi * k / segs
        reach = 1.0
        while reach > 0.3:
            h, _ = hit((9.0,) + at(reach, t), (-1, 0, 0))
            if h.x <= limit:
                break
            reach -= 0.05
        col = []
        for j in range(1, rings + 1):
            h, n = hit((9.0,) + at(reach * j / rings, t), (-1, 0, 0))
            col.append(bm.verts.new(h + n * lift))
        grid.append(col)
    faces = []
    for k in range(segs):
        c0, c1 = grid[k], grid[(k + 1) % segs]
        faces.append(bm.faces.new((mid, c0[0], c1[0])))
        for j in range(rings - 1):
            faces.append(bm.faces.new((c0[j], c0[j + 1], c1[j + 1], c1[j])))
    for f in faces:
        f.normal_update()
        if f.normal.x < 0:
            f.normal_flip()
    return bm


def build(sk, M):
    """The head on the skeleton `sk` (rest pose), hung on the `head` joint; returns its meshes."""
    U = sk.u
    out = []

    def put(name, bm, mats, flat=(), smooth=True):
        o = mesh(U, name, bm, mats, flat=flat, smooth=smooth)
        sk.attach(o, 'head')
        out.append(o)
        return o

    head = loft()
    under_plate(head)
    sculpt(head, BRUSHES)
    slice_side_line(head, HAIRLINE, lambda c: abs(c.y) > 0.8)     # a clean hairline at the temples
    paint(head, paint_head)
    hit = surface(head)
    solid = bmesh.new()
    me = bpy.data.meshes.new('_solid')
    head.to_mesh(me)
    solid.from_mesh(me)
    put('psion_head', head, [M['psion_head_skin'], M['psion_head_scalp']])
    for side, s in (('l', 1), ('r', -1)):
        ear = field(U, 'ear_' + side, ear_elems(s), neg=ear_bowl(s), res=0.035)
        ear.to_mesh(me)
        solid.from_mesh(me)
        put(f'psion_ear_{side}', ear, [M['psion_head_skin']])
        y, z = EYE
        p, nrm = hit((9.0, s * y, z), (-1, 0, 0))
        rot = (s * EYE_TILT, -math.degrees(math.asin(max(-1.0, min(1.0, nrm.z)))),
               math.degrees(math.atan2(nrm.y, nrm.x)))
        put(f'psion_eye_{side}', field(U, 'eye_' + side, [ell(p - nrm * EYE_SINK, EYE_SIZE, rot)],
                                       res=0.03), [M['psion_head_eye']])
        put(f'psion_eye_halo_{side}', _halo(hit, p, nrm, s), [M['psion_head_eye_halo']], smooth=False)
    bpy.data.meshes.remove(me)
    o = plate(U, M['psion_head_pearl'])      # the Psion's satin pearl (the body's plates)
    sk.attach(o, 'head')
    out.append(o)
    tree = BVHTree.FromBMesh(solid)
    hair = bmesh.new()
    paths, tags = locks(Scalp(BVHTree.FromBMesh(head)), tree)
    for i, (pts, r) in enumerate(paths):
        lock_tube(hair, pts, r, phase=6.28 * _rand(i, 5))
    solid.free()
    put('psion_locks', hair, [M['psion_head_hair']])
    wraps = bmesh.new()
    for tag, z in WRAPS:
        pts, r = paths[tags[tag]]
        wrap_tube(wraps, pts, r, z)
    put('psion_lock_wraps', wraps, [M['team']])
    # Every measure above is a height in the views, which stand in biped.stance (the pelvis, so the head's joint,
    # PELVIS_DROP lower than at rest): the finished meshes are lifted by it, so the stance puts the head on the views.
    lift = Matrix.Translation((0.0, 0.0, LIFT * U.k))
    for o in out:
        o.data.transform(lift)
    return out
