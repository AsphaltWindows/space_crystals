"""The Syndicate's exoskeleton legs (component), from the hips down: the wearer's legs in the true-black jumpsuit and
the tall laced boots, and the exoskeleton's leg frame (the hip and knee actuators, the struts, the footplate, the post,
the leaf spring and the ground pad). Shared by the Syndicate's three infantry: the Agent (k 0.95, built and checked
first), the Guard (1.05) and the Grenadier (0.92). The trunk (the hips, the belts, the hip belt joining the two
frames), the holster and everything above are the body's.

Look: the Agent's views the user approved on 2026-12-18 (body_final: front, right, back, left; the top view tips the
figure and is no plan view), with the user's notes at approval: the side views govern the leaf springs (an angular
"C" behind each shin), and the back view's bowed plates are those springs seen from behind, so they must read so
from behind; the holster rides on the right thigh frame only (a body part: the legs leave the point
`_holster_mount` for it). Canon: style_guide.md > Syndicate (from each
knee down the shin, the boot, the footplate, the post, the leaf spring and the pad are one rigid piece);
previews/syndicate/legs.jpg; the kit's legs (art/kit/syndicate.py `legs()`, whose renders the views were painted
from: their silhouettes agree with the kit's within 0.3 su, so its places are kept and the views' details added).

The skeleton is the faction's (kit/syndicate.py `skeleton()`): two segments a leg, on hip_*, knee_* and ankle_* (the
pad's sole). On hip_*: the thigh (ending in a dome about its hip joint), its fold, the hip actuator, the thigh strut,
the left thigh's cargo pocket and the point `_holster_mount` (right). On knee_*: everything rigid from the knee down
(the knee and its pad, the shin and its fold, the boot, the footplate, the knee actuator, the shin strut, the spring
with its eye and its clamp, the post and its collar). On ankle_*: the pad, which the run keeps level on the ground.

Measures (su, rest pose = the kit's; front +X, the figure's left +Y): hip joints (0.15, ±1.9, 25), knees (1.0, ±2.6,
17.2), pads (1.1, ±2.9, 0); the wearer's ankle (-2.1, ±2.9, 7.5), the boot from its heel (-2.5, 7.2) to its toe (1.9,
5.7), pitched toe-down; boot tops at 14.5; the frame down the outside at |y| 3.95-4.1; the spring's "C" from under the
knee hub back to its eye (x -3.65, |y| 3.78, z 16.1), down behind the calf, bowing in to |y| 3.02 at z 12.6, to the
clamp at the footplate's heel (-4.2, 6.7), forward and up onto the post's collar (0.35, 1.2). In the views' stance
(`stance='idle'`, `idle_stance`: the kit's, the right pad 1.6 su back and out, the left 0.3 back and 0.4 out, both
pads on the ground) the views' hood centre stands at x 0.3 and the figure, hood to soles, is 40.6 su tall (the kit's
Agent): measured on the knee hubs, the pads and the footplates.

Added to the kit's legs from the views: the round knee pads (`kneepad='agent'`: a padded disc 0.32 su deep on a knee
no wider than the limbs; the Guard's squared plate and the Grenadier's oval are for their bodies); a fold of the
trousers above each knee pad and where they tuck into the boot; a steel band round each boot's top, a clean toe cap
with the laced instep sloping up behind it into the shaft, the straps behind the cap, and a sole; the footplate's toe
corners cut and a lug on its inner edge opposite the strut's pin; the front view's flat inner upright from the boot
band down to that lug; the spring as a leaf pack, as wide across as the back view's plates (0.95 su, the kit's 0.42),
bowed in toward the calf and hung from a round eye at its top, in a light steel of its own with its chamfers and two
leaf lines along its broad faces brighter still; the pad 1 su tall; the post's collar on it.

Finish (HELPER_RULES.md > Syndicate finish; judged in the stage light, reduced to native): the struts and uprights a
steel of their own (`syndicate_legs_strut`) and the shared `frame` both lighter than the cloth, as the views paint
them; every machined part's chamfers and rims a worn brighter steel (`syndicate_legs_chamfer`), its large faces flat.
At game size (mean over the 8 facings) the suit and the boots read about 46, the frame 65, the struts 61 and the
springs 77, so the frame draws a lighter outline round the black legs.

Width (`k`): a wearer broader than the Agent (k > 0.95, the Guard) grows front to back only (`K_Y`), so the thighs
and shins stay inside the frame, whose places do not scale.

`_holster_mount` (an empty on hip_r; the underscore keeps it out of sprite.json): on the right thigh strut's outer
face, 3.9 su down from the hip actuator (where the kit's holster() hung the holster); its X down the strut, Y forward,
Z outward. The kit's holster frame `Local` is this point moved 0.575 su out and 0.15 forward, its x down the strut and
z back.

Departures from the views: the generator's side views draw both legs' posts and pads overlapping (the "two posts" and
the long pad are the near and the far leg's): one post and one pad a leg, as the front and back views show. The
pocket-like pouch the left view draws on the front of the left thigh is not built (the holster is on the right thigh
only); the left thigh's side cargo pocket is. Small painted details too fine for 1 px per su are left out (rivets, the
knee pads' straps, the clevis at the post's foot, the calf strap the back view draws where the boot band is). The
spring's eye stands up to 0.8 su proud of the side views' rounded top corner, which hides it. The spring's foot: the
side views end it low behind the pad (its bend at z 1.0 reaching x -3.5); here it rises 1 in 4 from its bend (z 1.8)
onto the post's collar, so in the run, where the pad stays level while the shin pitches 17 to 34 degrees, it never
drops below the pad's sole (0.05 su above it at its closest, frames 1 and 5).

The body's side of the seam (`SEAM`, `seam(k)`, `HIP_BALL`, `hip_ball(k)`): the jumpsuit's legs leave the body's hips
at z 22.5 (the crotch, as the views show it); above that each thigh ends in a dome about its hip joint, of the thigh's
own radius (1.72 k), which turns in place as the leg swings. So the body's hips must enclose the two balls
`hip_ball(k)` and cover the hip actuators (`HIP_ACT`), where its hip belt's side plates meet the frame. Below the hips
the run swings each thigh about its hip from 2 degrees back to 48.5 forward (the reaching leg, frames 0 and 4), so at
z 22.5, in the pelvis's frame, the thigh's section ranges over `SEAM_RUN` (x -1.43 to +5.07 at k 0.95, against -1.13
to +1.93 at rest; y within 0.5 to 3.7): the hips' front cannot hang below z 22.5 as a hem, the thigh shows below it as
a swinging leg, and the seat behind needs its own closed shape down to z 22.5 (the thigh's back leaves it by up to 1.8
su).
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from kit import geo
from kit import syndicate as S

p, s_ = S.p, S.s_
PELVIS, HIP_Y, KNEE, PAD, ANKLE, HEEL, TOE = S.PELVIS, S.HIP_Y, S.KNEE, S.PAD, S.ANKLE, S.HEEL, S.TOE
SIDES = S.SIDES

SEAM = 22.5                          # z: where the jumpsuit's legs leave the body's hips (the crotch)
SEAM_RUN = {'x': (-1.43, 5.07), 'y': (0.5, 3.7)}   # the thigh's section at SEAM over the run, in the pelvis's frame
                                     # (k 0.95, |y|): the rest section is seam(k)
THIGH_R = (1.72, 1.36)               # the thigh's radius at the hip and at the knee, times k
HIP_BALL = ((PELVIS[0], HIP_Y, PELVIS[2]), THIGH_R[0])   # each thigh ends in a dome about its hip joint (centre, y
                                     # times the side; radius times k): it turns in place as the leg swings, so the
                                     # body's hips need only enclose these two balls (see hip_ball(k))
SHIN_R = (1.36, 1.05)
HIP_ACT = (PELVIS[0], 3.95, PELVIS[2])     # the hip actuator's centre (y times the side): the hip belt meets it here
KNEE_ACT = (KNEE[0], 4.1, KNEE[2])
HOLSTER_DOWN = 3.9                   # su down the right thigh strut from the hip actuator to `_holster_mount`
K_Y = 0.95                           # the wearer's legs are no wider across (y) than the Agent's, so a broader
                                     # wearer (the Guard, k 1.05) stays inside the frame: its girth goes front-back
SPRING = ((-0.1, 4.06, 16.2), (-3.1, 3.78, 16.2), (-3.26, 3.72, 14.8), (-3.52, 3.02, 12.6), (-4.2, 3.1, 6.7),
          (-2.3, 2.95, 1.8), (0.35, 2.9, 1.2))
SPRING_R = (0.5, 3.0, 3.0, 1.0, 1.5)  # the leaf spring's centre line (x, |y|, z) and its corners' radii. From behind
                                     # it leaves its eye at the top outer corner and bows in toward the calf by z 12.6
                                     # (the back view), straight in the side views' "C". Its foot ends on the post's
                                     # collar and rises toward the back (1 in 4), so it stays above the pad's sole
                                     # when the run pitches the shin 17-34 degrees about the pad
KNEEPADS = ('agent',)                # the kneepad shapes built: the Agent's round padded disc (the Guard's squared
                                     # plate and the Grenadier's oval come with their bodies)
POCKET = (0.5, 140.0, 0.2)           # the cargo pocket: along the thigh (0 hip, 1 knee), degrees round it from the
                                     # front toward the outside, standing off the trousers (su)


def materials():
    return {
        # the round knee pads, as painted: a padded black, a little lighter than the jumpsuit, matte
        'syndicate_legs_kneepad': geo.material('kneepad', '#302f2c', rough=0.6),
        # the leaf springs: light worn steel, the lightest of the frame, as the views paint the plates; their
        # chamfers and the leaves' edges brighter still
        'syndicate_legs_spring': geo.material('spring_steel', '#78756f', rough=0.38, metal=0.45),
        'syndicate_legs_spring_edge': geo.material('spring_edge', '#a39e93', rough=0.3, metal=0.5),
        # the thigh and shin struts and the boots' inner uprights: lighter than the cloth, as the views paint them
        'syndicate_legs_strut': geo.material('strut_steel', '#6a6762', rough=0.4, metal=0.5),
        # the frame's and the struts' worn chamfers: a steel between the kit's `edge` and `bright`
        'syndicate_legs_chamfer': geo.material('chamfer_steel', '#6e6b64', rough=0.4, metal=0.5),
    }


def seam(k=S.AGENT_K):
    """Each thigh's section where the legs leave the body's hips (rest pose): side -> (centre (x, y, z), radius
    front-back, radius across). The run swings it: see SEAM_RUN."""
    out = {}
    for side, s in SIDES:
        hip, knee = Vector((PELVIS[0], s * HIP_Y, PELVIS[2])), Vector((KNEE[0], s * KNEE[1], KNEE[2]))
        t = (hip.z - SEAM) / (hip.z - knee.z)
        r = (THIGH_R[0] + (THIGH_R[1] - THIGH_R[0]) * t)
        out[side] = (tuple(S.lerp(hip, knee, t)), r * k, r * min(k, K_Y))
    return out


def hip_ball(k=S.AGENT_K):
    """The ball each thigh ends in, about its hip joint: side -> (centre (x, y, z), radius). It turns in place as the
    leg swings, so it is all the body's hips must enclose above the seam (its width across is r * min(k, K_Y))."""
    (x, y, z), r = HIP_BALL
    return {side: ((x, s * y, z), r * k) for side, s in SIDES}


def squash(o, a, b, f):
    """Scales a mesh's offsets from the line a-b (su) across y by f (the mesh at rest, its object at the origin)."""
    if f > 0.999:
        return o
    A, B = p(a), p(b)
    d = (B - A).normalized()
    for v in o.data.vertices:
        c = A + d * (v.co - A).dot(d)
        off = v.co - c
        v.co = c + Vector((off.x, off.y * f, off.z))
    return o


# -- shapes ---------------------------------------------------------------------------------------------------------
# The Syndicate finish (HELPER_RULES.md): the dark steel keeps its value and its chamfers are a brighter steel, the
# worn edges the views paint; large flat faces stay flat (sharp against their chamfers), the chamfers and round
# sides smooth.

def _finished(name, bm, mat, bright, chamfers, smooth=()):
    """An object from a bmesh: the `chamfers` faces smooth in `bright` (material slot 1), the `smooth` faces smooth
    in `mat`, every other face flat in `mat`; the edges round the chamfers sharp."""
    ch = {f for f in chamfers if f.is_valid}
    sm = {f for f in smooth if f.is_valid}
    for f in bm.faces:
        f.material_index = 1 if f in ch else 0
        f.smooth = f in ch or f in sm
    for e in bm.edges:
        fs = e.link_faces
        if len(fs) == 2 and (fs[0] in ch) != (fs[1] in ch):
            e.smooth = False
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mat)
    me.materials.append(bright)
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return o


def fbox(name, at, size, mat, bright, bevel, rot=None, taper=(1.0, 1.0), segs=2):
    """The kit's rbox in su (centre `at`, `size`, turned by the matrix `rot`), its rounded edges in `bright`."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:
        if v.co.z > 0:
            v.co.x *= taper[0]
            v.co.y *= taper[1]
    bmesh.ops.scale(bm, vec=Vector((s_(size[0]), s_(size[1]), s_(size[2]))), verts=bm.verts)
    res = bmesh.ops.bevel(bm, geom=list(bm.edges), offset=s_(bevel), offset_type='OFFSET', segments=segs,
                          profile=0.5, affect='EDGES', clamp_overlap=True)
    m = Matrix.Identity(4) if rot is None else rot.to_4x4()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(p(at)) @ m, verts=bm.verts)
    return _finished(name, bm, mat, bright, res['faces'])


def fbar(name, a, b, w, d, mat, bright, across=(0.0, 1.0, 0.0), bevel=0.09, taper=(1.0, 1.0), segs=1):
    """The kit's bar (a box from a to b, su; w wide toward `across`, d deep), its chamfers in `bright`."""
    a, b = Vector(a), Vector(b)
    return fbox(name, (a + b) / 2, (w, d, (b - a).length), mat, bright, min(bevel, w / 2.5, d / 2.5),
                S.frame_rot(b - a, across), taper, segs)


def frod(name, a, b, r, mat, bright, r2=None, segs=16, rim=0.1):
    """The kit's rod (a round bar from a to b, su, radius r to r2), its two rims chamfered `rim` su in `bright`."""
    a, b = Vector(a), Vector(b)
    d = b - a
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=s_(r),
                          radius2=s_(r if r2 is None else r2), depth=s_(d.length))
    side = [f for f in bm.faces if len(f.verts) == 4]
    caps = {f for f in bm.faces if len(f.verts) > 4}
    rims = [e for e in bm.edges if any(f in caps for f in e.link_faces)]
    res = bmesh.ops.bevel(bm, geom=rims, offset=s_(rim), offset_type='OFFSET', segments=1, profile=0.5,
                          affect='EDGES', clamp_overlap=True)
    rot = Vector((0, 0, 1)).rotation_difference(d.normalized()).to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(p((a + b) / 2)) @ rot, verts=bm.verts)
    return _finished(name, bm, mat, bright, res['faces'], side)


def fdisc(name, centre, axis, r, depth, mat, bright, segs=20, rim=0.08):
    """A disc (the kit's), its rims chamfered in `bright`."""
    c, ax = Vector(centre), Vector(axis).normalized()
    return frod(name, c - ax * depth / 2, c + ax * depth / 2, r, mat, bright, segs=segs, rim=rim)


def leaf_bar(name, pts, radii, w, t, mat, bright, side=(0.0, 1.0, 0.0), bevel=0.16, lines=2, lw=0.07):
    """The kit's flat_bar (a leaf spring bent through `pts`, su), its four chamfers and `lines` thin lines along its
    two broad faces across the bend (the leaves' edges, as the back view paints them) in `bright`."""
    path = S.filleted(pts, radii)
    sv = Vector(side).normalized()
    hw, ht, b = w / 2, t / 2, min(bevel, t / 3, w / 3)

    def face(u, v0, v1):              # down a broad face (u fixed) from v0 to v1, with the lines: (u, v, slot)
        out, sg = [(u, v0, 0)], (1 if v1 > v0 else -1)
        for i in range(lines):
            c = v0 + (v1 - v0) * (i + 1) / (lines + 1)
            out += [(u, c - sg * lw / 2, 1), (u, c + sg * lw / 2, 0)]
        return out

    # the section, round the bar; each point's slot is the slot of the strip from it to the next point
    sec = ([(hw, ht - b, 1), (hw - b, ht, 0), (-hw + b, ht, 1)] + face(-hw, ht - b, -ht + b)
           + [(-hw, -ht + b, 1), (-hw + b, -ht, 0), (hw - b, -ht, 1)] + face(hw, -ht + b, ht - b))
    frames = []
    for i, q in enumerate(path):
        tg = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        sd = (sv - tg * sv.dot(tg)).normalized()
        nw = sd.cross(tg).normalized()
        frames.append([q + nw * u + sd * v for u, v, _ in sec])
    bm = bmesh.new()
    ch, flat = [], []
    n = len(sec)
    for k in range(n):                # each side of the section its own strip: crisp edges
        k2 = (k + 1) % n
        col = [(bm.verts.new(p(f[k])), bm.verts.new(p(f[k2]))) for f in frames]
        for (a0, a1), (b0, b1) in zip(col, col[1:]):
            fc = bm.faces.new((a0, a1, b1, b0))
            (ch if sec[k][2] else flat).append(fc)
    for f, rev in ((frames[0], True), (frames[-1], False)):
        cap = [bm.verts.new(p(c)) for c in f]
        bm.faces.new(list(reversed(cap)) if rev else cap)
    return _finished(name, bm, mat, bright, ch, flat)      # wound outward, as the kit's


def capsule(name, top, bottom, r_top, r_bottom, mat, segs=24, dome=8, along=6):
    """A tapered limb from `bottom` (radius r_bottom) up to `top` (r_top), closed over `top` by a dome of radius r_top
    about it: one smooth mesh, so no crease where the dome meets the limb (su)."""
    top, bottom = Vector(top), Vector(bottom)
    ax = (top - bottom).normalized()
    e1 = ax.orthogonal().normalized()
    e2 = ax.cross(e1)
    bm = bmesh.new()

    def ring(c, r):
        return [bm.verts.new(p(c + (e1 * math.cos(a) + e2 * math.sin(a)) * r))
                for a in (2 * math.pi * i / segs for i in range(segs))]

    rings = [ring(bottom.lerp(top, i / along), r_bottom + (r_top - r_bottom) * i / along) for i in range(along + 1)]
    rings += [ring(top + ax * r_top * math.sin(math.pi / 2 * j / dome), r_top * math.cos(math.pi / 2 * j / dome))
              for j in range(1, dome)]
    apex = bm.verts.new(p(top + ax * r_top))
    for r0, r1 in zip(rings, rings[1:]):
        for i in range(segs):
            bm.faces.new((r0[i], r0[(i + 1) % segs], r1[(i + 1) % segs], r1[i])).smooth = True
    for i in range(segs):
        bm.faces.new((rings[-1][i], rings[-1][(i + 1) % segs], apex)).smooth = True
    bm.faces.new(list(reversed(rings[0]))).smooth = False
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return S._obj(name, bm, mat)


def fold(name, a, b, t, r, mat, out, depth=0.16, height=0.42, segs=24):
    """A soft fold of the trousers: a ring round the leg's line a-b (su) at `t` along it, on a section of radius r,
    standing `depth` proud over `height` along the leg, fading out toward `out` (where the frame runs)."""
    a, b = Vector(a), Vector(b)
    d = (b - a).normalized()
    c = a.lerp(b, t)
    e1 = Vector((0.0, 1.0, 0.0)).cross(d).normalized()
    e2 = d.cross(e1).normalized()
    bm = bmesh.new()
    out = Vector(out).normalized()
    rings, nr = [], 8
    for j in range(nr):
        ph = 2 * math.pi * j / nr
        ring = []
        for i in range(segs):
            th = 2 * math.pi * i / segs
            rad = e1 * math.cos(th) + e2 * math.sin(th)
            dp = max(0.03, depth * (1.0 - max(0.0, rad.dot(out)) ** 2))
            rr = r - 0.5 * dp + 1.5 * dp * math.cos(ph) - 0.04
            ring.append(bm.verts.new(p(c + d * (height / 2 * math.sin(ph)) + rad * rr)))
        rings.append(ring)
    for j in range(nr):
        r0, r1 = rings[j], rings[(j + 1) % nr]
        for i in range(segs):
            i2 = (i + 1) % segs
            bm.faces.new((r0[i], r0[i2], r1[i2], r1[i])).smooth = True
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return S._obj(name, bm, mat)

def plate(name, o, u, v, poly, thick, mat, bright, bevel=0.1):
    """A flat plate: the polygon `poly` [(a, b), ...] (su along u and v from o), `thick` su through, centred on its
    plane; its edges chamfered in `bright`."""
    o, u, v = Vector(o), Vector(u).normalized(), Vector(v).normalized()
    n = u.cross(v).normalized()
    bm = bmesh.new()
    vs = [bm.verts.new(p(o + u * a + v * b - n * thick / 2)) for a, b in poly]
    f = bm.faces.new(vs)
    ext = bmesh.ops.extrude_face_region(bm, geom=[f])
    moved = [e for e in ext['geom'] if isinstance(e, bmesh.types.BMVert)]
    bmesh.ops.translate(bm, vec=p(n * thick), verts=moved)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    res = bmesh.ops.bevel(bm, geom=list(bm.edges), offset=s_(bevel), offset_type='OFFSET', segments=1, profile=0.5,
                          affect='EDGES', clamp_overlap=True)
    return _finished(name, bm, mat, bright, res['faces'])


def point(name, at, x_axis, y_axis):
    """An empty at `at` (su), its local X along x_axis, Y toward y_axis, Z = X x Y; shown as arrows."""
    x = Vector(x_axis).normalized()
    y = Vector(y_axis)
    y = (y - y.dot(x) * x).normalized()
    m = Matrix((x, y, x.cross(y))).transposed().to_4x4()
    o = geo.empty(name)
    o.empty_display_type = 'ARROWS'
    o.empty_display_size = s_(2.0)
    o.matrix_world = Matrix.Translation(p(at)) @ m
    return o


# -- the legs ---------------------------------------------------------------------------------------------------------

def thigh(sk, M, side, s, k, pocket, pocket_at=POCKET):
    """The thigh segment, on hip_*: the jumpsuit's thigh, the hip actuator, the flat thigh strut down the outside to
    the knee actuator, the left thigh's cargo pocket, and on the right the holster's mount point."""
    H = f'hip_{side}'
    CH = M['syndicate_legs_chamfer']                 # the worn chamfers (the Syndicate finish)
    hip, knee = Vector((PELVIS[0], s * HIP_Y, PELVIS[2])), Vector((KNEE[0], s * KNEE[1], KNEE[2]))
    td = (knee - hip).normalized()
    fy = min(1.0, K_Y / k)
    # the thigh from a dome about its hip joint (HIP_BALL: it turns in place, so the body's hips need only enclose
    # that ball) to the knee; a fold of the trousers above the knee pad
    sk.attach(squash(capsule(f'thigh_{side}', hip, knee, THIGH_R[0] * k, THIGH_R[1] * k, M['suit']), hip, knee, fy),
              H)
    tf = 0.78                                          # above the knee pad
    sk.attach(squash(fold(f'thigh_fold_{side}', hip, knee, tf, (THIGH_R[0] + (THIGH_R[1] - THIGH_R[0]) * tf) * k,
                          M['suit'], (0, s, 0)), hip, knee, fy), H)
    hip_a = Vector((HIP_ACT[0], s * HIP_ACT[1], HIP_ACT[2]))
    knee_a = Vector((KNEE_ACT[0], s * KNEE_ACT[1], KNEE_ACT[2]))
    sk.attach(fdisc(f'hip_act_{side}', hip_a, (0, 1, 0), 1.05, 0.8, M['frame'], CH), H)
    sk.attach(S.disc(f'hip_hub_{side}', hip_a + Vector((0, s * 0.45, 0)), (0, 1, 0), 0.55, 0.2, M['edge']), H)
    sk.attach(fbar(f'thigh_strut_{side}', hip_a, knee_a, 0.75, 0.55, M['syndicate_legs_strut'], CH,
                   across=(1, 0, 0)), H)
    if pocket:
        # the cargo pocket on the thigh's outer side, behind the strut (the left view), its flap over the top
        t, ang, off = pocket_at
        c = S.lerp(hip, knee, t)
        r = (THIGH_R[0] + (THIGH_R[1] - THIGH_R[0]) * t) * k
        a = math.radians(ang)
        r = 1.0 / math.hypot(math.cos(a) / r, math.sin(a) / (r * fy))      # the (squashed) section's radius there
        rad = Vector((math.cos(a), s * math.sin(a), 0.0))
        tan = Vector((-rad.y, rad.x, 0.0))
        pc = c + rad * (r + off)
        sk.attach(S.bar(f'thigh_pocket_{side}', pc - td * 1.0, pc + td * 1.1, 1.6, 0.55, M['web'], across=tan,
                        bevel=0.2), H)
        fc = pc - td * 0.95 + rad * 0.12
        sk.attach(S.bar(f'thigh_flap_{side}', fc - td * 0.35, fc + td * 0.35, 1.75, 0.4, M['web'], across=tan,
                        bevel=0.12), H)
    if side == 'r':
        # where the holster's bracket clamps onto the strut's outer face: X down the strut, Y forward, Z outward
        at = hip_a + (knee_a - hip_a).normalized() * HOLSTER_DOWN + Vector((0, s * 0.275, 0))
        sk.attach_posed(point('_holster_mount', at, knee_a - hip_a, (1, 0, 0)), H)


def lower_leg(sk, M, side, s, k, spring=SPRING, kneepad='agent'):
    """Everything rigid from the knee down, on knee_*: the knee and its pad, the shin, the tall laced boot pitched
    toe-down on its footplate (strapped over the instep and the toes), the knee actuator, the flat shin strut to a pin
    at the footplate's heel, the leaf spring and its clamp, the post down to the pad."""
    K = f'knee_{side}'
    CH = M['syndicate_legs_chamfer']                 # the worn chamfers (the Syndicate finish)
    knee = Vector((KNEE[0], s * KNEE[1], KNEE[2]))
    ankle, heel, toe = (Vector((v[0], s * v[1], v[2])) for v in (ANKLE, HEEL, TOE))
    pad = Vector((PAD[0], s * PAD[1], PAD[2]))
    out = Vector((0.0, s, 0.0))
    # the wearer's knee and shin in the jumpsuit: the knee no wider than the limbs it joins, so the trouser leg is
    # even; the knee pad on its front (the front view): the Agent's a round padded disc standing 0.25 su proud
    if kneepad not in KNEEPADS:
        raise ValueError(f'kneepad {kneepad!r}: only {KNEEPADS} are built (the Guard\'s and the Grenadier\'s come '
                         'with their bodies)')
    ky = min(k, K_Y)
    sk.attach(S.ball(f'knee_{side}', knee, (1.36 * k, 1.36 * ky, 1.36 * k), M['suit'], segs=24, rings=14), K)
    sk.attach(S.ball(f'kneepad_{side}', knee + Vector((1.36 * k - 0.07, 0, 0.2)), (0.32, 1.15 * k, 1.15),
                     M['syndicate_legs_kneepad'], segs=20, rings=12), K)
    sk.attach(squash(S.limb(f'shin_{side}', knee, ankle, SHIN_R[0] * k, SHIN_R[1] * k, M['suit'], segs=24),
                     knee, ankle, ky / k), K)
    # the boot: a tall laced shaft up the shin, a steel band round its top tied to the strut, the foot
    b0, b1 = ankle + Vector((0.1, 0, -0.3)), S.lerp(ankle, knee, 0.72)
    bd = (b1 - b0).normalized()
    fwd = Vector((bd.z, 0.0, -bd.x))
    sk.attach(S.limb(f'boot_shaft_{side}', b1, b0, 1.42, 1.32, M['boot'], segs=16), K)
    sk.attach(frod(f'boot_band_{side}', b1 - bd * 0.5, b1 - bd * 0.15, 1.55, M['frame'], CH, segs=24,
                   rim=0.06), K)
    # the trousers bunched where they tuck into the boot
    sk.attach(squash(fold(f'shin_fold_{side}', knee, ankle, 0.23, (SHIN_R[0] + (SHIN_R[1] - SHIN_R[0]) * 0.23) * k,
                          M['suit'], out, depth=0.2), knee, ankle, ky / k), K)
    for i in range(6):                                         # the laces up the shaft's front, criss-crossed
        t = 0.13 + 0.135 * i
        c = S.lerp(b0, b1, t) + fwd * (1.32 + 0.1 * t)
        sl = bd * (0.12 if i % 2 else -0.12)
        sk.attach(S.bar(f'boot_lace_{side}{i}', c - Vector((0, 0.55, 0)) - sl, c + Vector((0, 0.55, 0)) + sl, 0.26,
                        0.22, M['edge'], across=bd, bevel=0.07), K)
    u = (toe - heel).normalized()
    nd = Vector((u.z, 0.0, -u.x))                              # square to the sole, downward
    sk.attach(S.bar(f'boot_{side}', heel + nd * 0.1 - u * 0.15, toe + u * 0.6 + nd * 0.12, 2.35, 2.2, M['boot'],
                    across=(0, 1, 0), bevel=0.8, taper=(1.0, 0.9)), K)
    # the laced instep: a tongue sloping from behind the toe cap up into the shaft's front, narrower than the cap
    sk.attach(S.bar(f'boot_instep_{side}', Vector((0.15, s * 2.95, 6.75)), Vector((-0.95, s * 2.93, 8.6)), 1.85, 1.3,
                    M['boot'], across=(0, 1, 0), bevel=0.45, taper=(0.85, 1.0)), K)
    sk.attach(S.bar(f'boot_sole_{side}', heel + nd * 0.65 - u * 0.3, toe + nd * 0.65 + u * 0.72, 2.5, 0.4,
                    M['rubber'], across=(0, 1, 0), bevel=0.12), K)
    # the footplate under the sole, its toe corners cut (the front view), strapped over the instep and the toes
    pl0 = heel + nd * 1.05 - u * 0.5
    pl1 = toe + nd * 0.75 + u * 0.8
    ln = (pl1 - pl0).length
    pu = (pl1 - pl0).normalized()
    pv = Vector((0.0, 1.0, 0.0))
    w, ch = 1.4, 0.55
    sk.attach(plate(f'footplate_{side}', pl0, pu, pv, [(0, -w), (ln - ch, -w), (ln, -w + ch), (ln, w - ch),
                                                         (ln - ch, w), (0, w)], 0.5, M['frame'], CH,
                    bevel=0.1), K)
    for nm, t in (('boot_strap', 0.28), ('foot_strap', 0.52)):         # both behind the toe cap
        c = S.lerp(heel, toe, t)
        sk.attach(fbar(f'{nm}_{side}', c - nd * 1.3, c + nd * 1.1, 2.5, 0.45, M['frame'], CH,
                       across=(0, 1, 0)), K)
        sk.attach(geo.rbox(f'{nm}_buckle_{side}', p(c - nd * 0.55 + out * 1.3), (s_(0.55), s_(0.2), s_(0.5)),
                           M['edge'], bevel=s_(0.06)), K)
    # the knee actuator and hub; the flat shin strut down the outside to a pin at the footplate's heel; the bracket
    # on the footplate's inner edge opposite the pin (the front view)
    knee_a = Vector((KNEE_ACT[0], s * KNEE_ACT[1], KNEE_ACT[2]))
    sk.attach(fdisc(f'knee_act_{side}', knee_a, (0, 1, 0), 0.95, 0.85, M['frame'], CH), K)
    sk.attach(S.disc(f'knee_hub_{side}', knee_a + Vector((0, s * 0.45, 0)), (0, 1, 0), 0.5, 0.2, M['edge']), K)
    foot_a = Vector((pl0.x + 1.2, s * 4.05, pl0.z + 0.35))
    sk.attach(fbar(f'shin_strut_{side}', knee_a, foot_a, 1.0, 0.5, M['syndicate_legs_strut'], CH,
                   across=(1, 0, 0)), K)
    sk.attach(S.disc(f'shin_pin_{side}', foot_a + Vector((0, s * 0.3, 0)), (0, 1, 0), 0.36, 0.16, M['edge']), K)
    lug = Vector((foot_a.x, s * 1.75, foot_a.z))
    sk.attach(fbox(f'footplate_lug_{side}', lug, (0.9, 0.35, 1.0), M['frame'], CH, 0.08, segs=1), K)
    sk.attach(S.disc(f'footplate_lug_pin_{side}', lug - Vector((0, s * 0.2, 0)), (0, 1, 0), 0.3, 0.12, M['edge']),
              K)
    # the flat inner upright (the front view): from under the boot-top band down to the lug, against the shaft's
    # inner side (standing 0.1 su proud of it, as the view draws it)
    top_in = b1 - bd * 0.33 - Vector((0.0, s * 1.3, 0.0))       # the shaft's inner face is 1.42 in
    sk.attach(fbar(f'boot_upright_{side}', top_in, lug + Vector((0.0, 0.0, 0.4)), 0.45, 0.4, M['syndicate_legs_strut'],
                   CH, across=(0, 1, 0)), K)
    # the leaf spring: a flat steel leaf pack in an angular "C" (the side views): from the shin strut under the knee's
    # hub straight back to its eye, a tight corner, down and a little back behind the calf (bowing in toward it, the
    # back view) to the clamp at the footplate's heel, then down and forward onto the post's collar
    pts = [Vector((x, s * y, z)) for x, y, z in spring]
    sk.attach(leaf_bar(f'spring_{side}', pts, SPRING_R, 1.45, 0.95, M['syndicate_legs_spring'],
                       M['syndicate_legs_spring_edge']), K)
    # the eye it hangs from (the back view): a round boss on the top corner's back, domed so that from the side it
    # stays in the C's rounded corner
    eye = Vector((spring[1][0] - 0.55, s * spring[1][1], spring[1][2] - 0.1))
    sk.attach(S.ball(f'spring_eye_{side}', eye, (0.3, 0.72, 0.72), M['syndicate_legs_spring'], segs=20, rings=12), K)
    sk.attach(S.disc(f'spring_eye_hub_{side}', eye - Vector((0.28, 0, 0)), (1, 0, 0), 0.3, 0.12, M['edge']), K)
    cl = Vector((-4.1, s * 2.95, pl0.z + 0.1))                 # a crossbar at the heel, round the spring's bend
    sk.attach(fbox(f'spring_clamp_{side}', cl, (1.62, 2.7, 1.25), M['frame'], CH, 0.1, segs=1), K)
    sk.attach(S.disc(f'spring_pin_{side}', cl + Vector((0, s * 1.38, 0)), (0, 1, 0), 0.34, 0.14, M['edge']), K)
    # the post from under the ball of the foot to the pad, a collar at its foot
    top = S.lerp(pl0, pl1, (pad.x - pl0.x) / (pl1.x - pl0.x))
    px = pad.x + 0.1
    sk.attach(S.rod(f'post_{side}', top, Vector((px, pad.y, 0.75)), 0.4, M['frame']), K)   # into the pad
    sk.attach(frod(f'post_collar_{side}', Vector((px, pad.y, 1.75)), Vector((px, pad.y, 1.05)), 0.62, M['frame'],
                   CH, r2=0.68, rim=0.06), K)


def pad_part(sk, M, side, s):
    """The rubber ground pad, on ankle_* (the run keeps it level), 1 su tall as painted."""
    pad = Vector((PAD[0], s * PAD[1], PAD[2]))
    sk.attach(geo.rbox(f'pad_{side}', p(pad.x - 0.05, pad.y, 0.5), (s_(3.9), s_(2.4), s_(1.0)), M['rubber'],
                       bevel=s_(0.38), segs=3), f'ankle_{side}')


def idle_stance(sk):
    """The kit's idle (STANCE: the views' stance, knees and pads where the views have them), each pad then set down
    on the ground: the right one's place is 0.06 su beyond the straight leg's reach (25.14 su from the hip against
    25.08), so the IK leaves it 0.07 above the ground; its pivot slides that far down the post instead (under the
    post's collar; lowering the pelvis would bend both knees 0.4-0.6 su forward of the views)."""
    S.idle_stance(sk)
    inv = sk.part.matrix_world.inverted()
    for side, _ in SIDES:
        z = (inv @ sk.world(f'ankle_{side}')).z / sk.u.k
        if z > 1e-4:
            down = sk.world_rot(f'knee_{side}').inverted() @ Vector((0.0, 0.0, -z))
            sk.move(f'ankle_{side}', tuple(down))


def build(sk, M, k=S.AGENT_K, stance=None, pockets=('l',), pocket_at=POCKET, spring=SPRING, kneepad='agent'):
    """The legs on the faction's skeleton `sk` at rest; `k` the wearer's width (the Agent 0.95, the Guard 1.05, the
    Grenadier 0.92: the frame, the boots and the pads keep their size); `pockets` the sides with a thigh cargo
    pocket. `stance`: None to leave the rest pose (a unit builds every part at rest, then poses), 'idle' for the
    views' stance (`idle_stance`), ('run', frame) for a frame of the kit's run at the Agent's speed. `pocket_at`:
    the pocket's place (POCKET). `kneepad`: the knee pads' shape (KNEEPADS; the Agent's by default)."""
    for side, s in SIDES:
        thigh(sk, M, side, s, k, side in pockets, pocket_at)
        lower_leg(sk, M, side, s, k, spring, kneepad)
        pad_part(sk, M, side, s)
    if stance == 'idle':
        idle_stance(sk)
    elif isinstance(stance, (tuple, list)) and stance[0] == 'run':
        S.run_legs(sk, stance[1], stance[2] if len(stance) > 2 else S.AGENT_SPEED)
