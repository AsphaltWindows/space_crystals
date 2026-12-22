"""The Syndicate Agent's head (component): the hood (a hard, rubberised helmet in a satin dark charcoal), the goggles'
padded side frames, the goggle band round it, the goggles (the right lens the one green eye light, the left lens
dark), the moulded respirator and its one round filter, the padded roll round the hood's lower back, a neck sleeve
under it, and the socket there where the pack's hose plugs in (`_hose_socket`).

Look: the views the user approved on 2026-12-18 (scratchpad views/agent/body_final), with the user's notes: the hood
is the RIGHT view's hard helmet-like hood with its band (the left view's soft cowl is wrong); the green eye is on
the right goggle lens only, the left lens dark (the left view's lit near lens is wrong); the top view tips the face
up and is not a true plan view. The right view governs the hood. Measured on the views in the model's frame (su, the
Syndicate at scale 1.0) by the team's mapping (each view's figure 40.6 su tall; tools/refmap.py = compose_syn.py):
- The head is pitched 10 degrees nose up (kit/syndicate.py HEAD_FIT['agent']). The dome: top 40.6, back -2.2 (right
  view -2.21..-2.27 at z 39.0..38.75), 1.72 each side. No brim (the right, front and left views draw none).
- The hood's surface: its own material, `agent_head_hood` (#383b40, rough 0.48, no coat): a satin, rubberised skin
  (not leather: the style guide), its broad soft highlight steady as the unit turns (at native: the head's median
  luma about 60, its brightest pixel 86..106 over the 16 facings). The shared `helmet` is not used here.
- The goggles' side frames: a padded rim (lighter steel) round a rounded outline on the shell right behind each cup,
  level with it, taller at the cup than at the band (x 0.60..1.81, z 38.87..39.89; the right view 0.56..1.83,
  38.8..39.95), a glass skin inside following the shell.
- The goggle band: 0.46 wide, worn grey, from behind the frames round the back (the right view), falling toward the
  back (38.54..39.0 there); a slider just behind each frame and a tab on the back seam (the back view's).
- The goggles: two round cups turned 15 degrees outward (the top view's lens leans 18) and 2 up, their front middles
  at (2.22, 0.75, 39.30) (front view y 0.73, z 39.27..39.37); the lenses 0.56 round (LENS_R; 0.39, the rim 0.56,
  until the assembly's review of 2026-12-22: at 64 px the eye blinked out in the run in facings 0, 1 and 6), the dim
  ring (0.05 showing) and the rim (0.61..0.68) moved out round them, the cups with them, the goggles 0.03 further
  apart (|y| 0.75; 0.72 before) so the rims keep a gap over the bridge (0.06), the lenses and the ring brought 0.08
  forward (the dome 0.20 proud of the rim) so the eye shows side-on past the rim. The right lens glows green (the
  kit's eye light, the same for every player) in a dim green ring; the left lens is dark glass in a dark bezel. A
  bridge between them runs back into the forehead.
- The respirator: the mask moulded in the hood's own skin (its edge where the right view draws it, 70 degrees
  round), a rounded snout, a cone from the cheeks onto the filter's collar and a nose ridge between the cups; the
  filter on the middle line, centre z 37.55, radius 0.72, the grille face at x 3.2 (right view 3.25).
- The seams: the ridge from the forehead (39.8, over the goggles' bridge) over the crown and down the back, and the
  top view's cross seam over the crown from the band to the band.
- The nape roll: round the hood's lower back, z 37.14..37.86, 0.24 proud at the back (x -2.17; the right view -2.14
  at 37.5), running into the hood at the sides, a clip at each end. The thicker gaiter under it (the right view, out
  to x -2.43 at 37.0) is the body's.
- Departures: the filter is on the middle line (front, back and top views), not offset to the right as in the kit.
  The back view's brim is not followed (the right view governs). The goggles face nearly level (the side views'
  lower rims recede). The front view's short strap stubs beside the cups are the side frames' rims here (the right
  view's frame governs their size).

The neck seam: the head is closed underneath by a flat dark cap, level at z 37.15 behind x -0.29 (just over the
body's collar ring, top 37.03) and rising forward on z = 37.10 - 0.175 x to 36.9 at the chin; the body's neck (to
37.43) goes up into it. A dark sleeve (radius 1.15) stands in the ring's bore from 36.70, and a flange (radius 1.45)
over the ring's top under the hood, so no slit shows from the rear quarters. All of it hangs on the `head` joint
(0.4, 0, 37.6).

The hose's socket: the empty `_hose_socket` at the body's hose end, its +Z the way the hose leaves (back and down, so
the hose rises from below as the views draw it), with a collar round the hose under the roll, its lower lip no lower
than the hood's underside (clear of the ring). Both come from the body's module (agent_body.HOSE_PLUG, HOSE_OUT), one
source; HOSE_OUT_LOCAL stands in if the body has no HOSE_OUT.

How: the hood's shell is parametric (superellipse rings fitted to the views' silhouettes), its underside cut by
plane bisects and closed by flat faces (no boolean, no temporary meshes); the mask is its own faces in front, sliced
on clean lines and raised a little. The frames, the band and the roll are swept along the shell's surface (round
sections shade round); the goggles, the filter, the cone and the socket are solids of revolution.
"""
import math

import bmesh
import bpy
from mathutils import Matrix, Vector

from kit import geo
from kit.components.forms import mesh, offset_region, paint, slice_plane, surface

HOOD, MASK, CAP = 0, 1, 2             # the shell's slots: the glossy hood, the rubber mask, the flat cap underneath

PITCH = 10.0                          # degrees nose up
PIVOT = Vector((-0.2, 0.0, 38.64))    # the head's frame's origin (the old kit's dome centre, about)
ROT = Matrix.Rotation(math.radians(-PITCH), 3, 'Y')    # the head's frame: local +X turned up by PITCH


def W(v):
    """A place in the head's own frame (su, about the dome's centre, unpitched) in the model's frame."""
    return PIVOT + ROT @ Vector(v)


def D(v):
    """A direction in the head's frame in the model's frame."""
    return ROT @ Vector(v)


def L(v):
    """A place in the model's frame in the head's frame."""
    return ROT.transposed() @ (Vector(v) - PIVOT)


GOGGLE_TILT = 2.0                      # degrees up: the goggles look nearly level (the side views' lower rims recede)
GOGGLE_YAW = 15.0                      # degrees outward (the top view's lens ellipses lean 18, the right view sees ~25)
GOGGLE_FRONT = (2.22, 0.75, 39.30)     # each goggle's front middle (x, |y|, z): the cups turn about it (|y| 0.72,
                                       # the front view's 0.73, until the lenses grew: 0.75 keeps the rims apart)
LENS_R = 0.56                          # each lens's radius (0.39 before the assembly's review, 2026-12-22)
HALO_W, RIM_W = 0.05, 0.07             # the dim ring's showing width, the rim's width (0.09 and 0.08 before)
LENS_FWD = 0.08                        # the lenses and the ring brought forward (su): the dome 0.20 proud of the rim
HALO = (LENS_R - 0.02, LENS_R + HALO_W)   # the dim green ring round the right lens (the left's dark bezel)
RIM = (HALO[1], HALO[1] + RIM_W)        # the rim round it (0.48..0.56 before)
CUP_R = RIM[0]                         # the cup inside the rim (0.48 before)
FRAME_Z = 39.36                        # the goggles' side frames: level, their middle here (the right view)
FRAME_ARC = (23.0, 60.0)               # the frames' rims' path: degrees round from the front (about x -0.2)
FRAME_DZ = (0.49, 0.26)                # the path's half-height at the cup and at the band (the rear edge the shorter)
NAPE_Z = 37.5                          # the nape roll's middle (the right view: 37.15..37.85, under a notch at 37.8)
UNDER_BACK = 37.15                     # the underside, level behind x -0.29 (just over the body's collar ring)
HOSE_OUT_LOCAL = (-0.6, 0.0, -0.8)     # until the body exports HOSE_OUT: back and down, the hose rising from below


def _body_hose():
    """The hose's end from the body's module, one source: HOSE_PLUG, and HOSE_OUT (the way the hose leaves the
    socket) if the body exports it, else HOSE_OUT_LOCAL. Returns (plug, out, out_from_body)."""
    import importlib.util
    import os
    path = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'agent_body', 'agent_body.py')
    if os.path.exists(path):          # the draft beside this one (scratch)
        spec = importlib.util.spec_from_file_location('_agent_head_body_ref', path)
        body = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(body)
    else:                             # in the kit
        from kit.components import agent_body as body
    out = getattr(body, 'HOSE_OUT', None)
    return tuple(body.HOSE_PLUG), tuple(out or HOSE_OUT_LOCAL), out is not None


def under_z(x):
    """The underside's plane (model frame): the hood's lower edge, rising toward the back, level behind x -0.29."""
    return min(UNDER_BACK, 37.10 - 0.175 * x)


def materials():
    return {
        'agent_head_strap': geo.material('agent_head_strap', '#57524b', rough=0.5, metal=0.25),  # the goggle band
        'agent_head_hood': geo.material('agent_head_hood', '#383b40', rough=0.48),  # the hood: satin, rubberised
    }


# -- shapes --------------------------------------------------------------------------------------------------------

# The hood's shell, fitted to the views' silhouettes as drawn (not pitched; the team's mapping, tools/refmap.py):
# each extent above its own equator a quarter ellipse closing at the crown (TOP, at x XM): the front (the forehead
# over the goggles: 0.82 at 40.475, 1.45 at 40.1, 1.64 at 39.75), the back (-0.95 at 40.475, -1.64 at 40.1, -2.05 at
# 39.6, the fullest -2.22 at 38.7 (-2.27 with the band), the head pitched nose up) and the sides (the front view: 0.65 at 40.475, 1.18 at
# 40.1, 1.56 at 39.6; 1.74 below 38.9). Below: the front under the goggles (the mask) bulging to 2.02 at 38.6 and
# drawing back to the chin; the back drawing in toward the nape (-2.09 at 38.1, -1.94 at 37.6); the sides straight,
# narrowing a little to 1.66 at 37.6. In plan a superellipse, a little square at the walls (n 2.3), round at the crown.
XM, TOP = -0.08, 40.6
FRONT_EQ, AF = 39.75, 1.72
BACK_EQ, AB = 38.72, 2.14
SIDE_EQ, B = 38.88, 1.72
FRONT_LOW = [(39.75, 1.64), (39.3, 1.74), (38.9, 1.92), (38.6, 2.02), (38.25, 2.0), (37.85, 1.86), (37.4, 1.62),
             (36.9, 1.3), (36.3, 0.9), (35.7, 0.5)]


def _cap(z, eq):
    return math.sqrt(max(0.0, 1.0 - ((z - eq) / (TOP - eq)) ** 2))


def smooth(table, z):
    """A Catmull-Rom curve through [(z, v), ...] (z falling), held at the ends."""
    if z >= table[0][0]:
        return table[0][1]
    if z <= table[-1][0]:
        return table[-1][1]
    i = next(k for k in range(len(table) - 1) if table[k + 1][0] <= z)
    p = [table[max(i - 1, 0)][1], table[i][1], table[i + 1][1], table[min(i + 2, len(table) - 1)][1]]
    t = (table[i][0] - z) / (table[i][0] - table[i + 1][0])
    return 0.5 * (2 * p[1] + (-p[0] + p[2]) * t + (2 * p[0] - 5 * p[1] + 4 * p[2] - p[3]) * t * t
                  + (-p[0] + 3 * p[1] - 3 * p[2] + p[3]) * t ** 3)


def section(z):
    """The shell's plan at height z: (x of the widest point, its reach forward, its reach back, its half-width, the
    superellipse's exponent)."""
    front = XM + AF * _cap(z, FRONT_EQ) if z >= FRONT_EQ else smooth(FRONT_LOW, z)
    back = XM - AB * _cap(z, BACK_EQ) if z >= BACK_EQ else \
        -2.22 + 0.36 * (1.0 - math.exp(-((BACK_EQ - z) / 0.95) ** 2))
    if z >= SIDE_EQ:
        half = B * _cap(z, SIDE_EQ)
    else:
        t = min(1.0, max(0.0, (38.1 - z) / 0.5))
        half = B - 0.08 * t * t * (3 - 2 * t)
    return XM, front - XM, XM - back, half, 2.0 + 0.3 * (1.0 - ((max(z, SIDE_EQ) - SIDE_EQ) / (TOP - SIDE_EQ)) ** 2)


def shell_mesh(na=80, n_dome=26, z_low=36.3, step=0.1):
    """The shell as a closed BMesh (su): rings from the crown down past the underside's plane, a flat bottom."""
    levels = [SIDE_EQ + (TOP - SIDE_EQ) * math.sin(math.radians(90.0 * i / n_dome)) for i in range(n_dome - 1, -1, -1)]
    z = SIDE_EQ - step
    while z > z_low - 1e-6:
        levels.append(z)
        z -= step
    bm = bmesh.new()
    rings = []
    for z in levels:
        xm, af, ab, b, n = section(z)
        ring = []
        for k in range(na):
            t = 2 * math.pi * k / na
            c, s_ = math.cos(t), math.sin(t)
            x = xm + (af if c > 0 else ab) * math.copysign(abs(c) ** (2.0 / n), c)
            y = b * math.copysign(abs(s_) ** (2.0 / n), s_)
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
    for f in bm.faces:
        f.material_index = HOOD
    return bm


MASK_TOP = -0.22          # the mask's top (head frame z): just under the goggles' cups
MASK_ANGLE = 70.0         # the mask's edge round the face, degrees from the front about MASK_AXIS
MASK_AXIS = 0.4           # head frame x of the vertical axis the mask's edge is measured round
MASK_RAISE = 0.03         # the mask (moulded with the hood, the same skin) stands this far proud of it


def _in_mask(c):
    q = L(c)
    ang = math.degrees(math.atan2(abs(q.y), q.x - MASK_AXIS))
    return q.z < MASK_TOP and ang < MASK_ANGLE


def paint_shell(c, n):
    return MASK if _in_mask(c) else HOOD


def lathe(profile, centre, axis, segs=32, crease=40.0):
    """A solid of revolution (BMesh, su): `profile` [(r, t, slot), ...] from the axis round and back to it (r the
    radius, t the place along `axis` from `centre`), each segment's faces in the slot of its first point. A segment
    across the axis is shaded flat; one along it smooth; the edges where the profile turns by more than `crease`
    degrees are split, so the edge is crisp."""
    ax = Vector(axis).normalized()
    u = ax.orthogonal().normalized()
    v = ax.cross(u)
    bm = bmesh.new()
    rings = []
    closed = len(profile) > 2 and profile[0][:2] == profile[-1][:2]
    for i, (r, t, _) in enumerate(profile):
        c = Vector(centre) + ax * t
        if closed and i == len(profile) - 1:
            rings.append(rings[0])
        elif r < 1e-6:
            rings.append([bm.verts.new(c)])
        else:
            rings.append([bm.verts.new(c + (u * math.cos(a) + v * math.sin(a)) * r)
                          for a in (2 * math.pi * k / segs for k in range(segs))])
    for i in range(len(profile) - 1):
        A, B = rings[i], rings[i + 1]
        if len(A) == 1 and len(B) == 1:
            continue
        flat = abs(profile[i + 1][1] - profile[i][1]) < 1e-6
        for k in range(segs):
            k2 = (k + 1) % segs
            if len(A) == 1:
                f = bm.faces.new((A[0], B[k2], B[k]))
            elif len(B) == 1:
                f = bm.faces.new((A[k], A[k2], B[0]))
            else:
                f = bm.faces.new((A[k], A[k2], B[k2], B[k]))
            f.material_index = profile[i][2]
            f.smooth = not flat
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    sharp = set()
    for e in bm.edges:
        if len(e.link_faces) == 2 and e.link_faces[0].smooth != e.link_faces[1].smooth:
            sharp.add(e)
    for i in range(1, len(profile) - 1):
        (r0, t0, _), (r1, t1, _), (r2, t2, _) = profile[i - 1], profile[i], profile[i + 1]
        d1, d2 = Vector((r1 - r0, t1 - t0)), Vector((r2 - r1, t2 - t1))
        if d1.length > 1e-6 and d2.length > 1e-6 and len(rings[i]) > 1:
            if math.degrees(d1.angle(d2)) > crease:
                ring = set(rings[i])
                sharp |= {e for e in bm.edges if e.verts[0] in ring and e.verts[1] in ring}
    if sharp:
        bmesh.ops.split_edges(bm, edges=list(sharp))
    return bm


def sweep(frames, section, slot=0, closed=False, crease=40.0):
    """A bar swept along `frames` [(p, n, up), ...] (su): its section [(a, b), ...] (a polygon, a along n, b along
    up), shaded smooth; where the section's outline turns by more than `crease` degrees its strips get their own
    vertices, so that corner stays crisp (a band), and a round section shades round (a roll). Open ends are capped
    flat."""
    bm = bmesh.new()
    pts = [[p + n * a + up * b for a, b in section] for p, n, up in frames]
    mids = [p + n * sum(a for a, _ in section) / len(section) + up * sum(b for _, b in section) / len(section)
            for p, n, up in frames]
    m = len(section)
    nf = len(frames)
    crisp = []
    for k in range(m):
        u = Vector(section[k]) - Vector(section[k - 1])
        w = Vector(section[(k + 1) % m]) - Vector(section[k])
        crisp.append(u.length > 1e-9 and w.length > 1e-9 and math.degrees(u.angle(w)) > crease)
    cols = [[bm.verts.new(f[k]) for f in pts] for k in range(m)]
    rng = range(nf if closed else nf - 1)
    for k in range(m):
        k2 = (k + 1) % m
        for i in rng:
            j = (i + 1) % nf
            f = bm.faces.new((cols[k][i], cols[k2][i], cols[k2][j], cols[k][j]))
            f.normal_update()
            if f.normal.dot(f.calc_center_median() - (mids[i] + mids[j]) / 2) < 0:
                f.normal_flip()
            f.smooth = True
            f.material_index = slot
    split = [bm.edges.get((cols[k][i], cols[k][(i + 1) % nf])) for k in range(m) if crisp[k] for i in rng]
    if split:
        bmesh.ops.split_edges(bm, edges=[e for e in split if e is not None])
    if not closed:
        for i, out in ((0, frames[0][0] - frames[1][0]), (nf - 1, frames[-1][0] - frames[-2][0])):
            f = bm.faces.new([bm.verts.new(q) for q in pts[i]])    # its own vertices: a crisp flat end
            f.normal_update()
            if f.normal.dot(out) < 0:
                f.normal_flip()
            f.smooth = False
            f.material_index = slot
    return bm


def plane_frames(hit, o, ex, ey, up, a0, a1, n, hug=False):
    """Frames along the shell's surface in the plane through `o` spanned by ex and ey (`up` its normal), from angle
    a0 to a1 (degrees from ex toward ey): each the surface point, the outward direction in that plane and `up`; with
    `hug`, the surface's own normal and the surface's tangent across the path instead (the section leans with it)."""
    out = []
    for i in range(n + 1):
        t = math.radians(a0 + (a1 - a0) * i / n)
        d = ex * math.cos(t) + ey * math.sin(t)
        p, nrm = hit(o + d * 8.0, -d)
        if p is None:
            continue
        nh = (nrm - up * nrm.dot(up))
        nh = nh.normalized() if nh.length > 1e-6 else d
        if hug:
            n3 = nrm.normalized()
            out.append((p, n3, n3.cross(up.cross(nh)).normalized()))
        else:
            out.append((p, nh, up))
    return out


def cut_under(bm):
    """The hood's underside, cut without a boolean (no temporary meshes): bisect by the level plane (UNDER_BACK) and
    the sloped one (z = 37.10 - 0.175 x) and along their fold, drop what lies under both, and close the opening with
    two flat faces (the CAP slot) meeting on the fold."""
    x_lvl = (37.10 - UNDER_BACK) / 0.175
    for co, no in ((Vector((0.0, 0.0, UNDER_BACK)), Vector((0.0, 0.0, 1.0))),
                   (Vector((0.0, 0.0, 37.10)), Vector((0.175, 0.0, 1.0)).normalized())):
        bmesh.ops.bisect_plane(bm, geom=list(bm.verts) + list(bm.edges) + list(bm.faces), dist=1e-5,
                               plane_co=co, plane_no=no)
    slice_plane(bm, (x_lvl, 0.0, 0.0), (1.0, 0.0, 0.0), lambda c: c.z < 37.6)
    gone = [f for f in bm.faces if f.calc_center_median().z < under_z(f.calc_center_median().x) - 1e-4]
    bmesh.ops.delete(bm, geom=gone, context='FACES')
    new = bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0)['faces']
    fold = [v for f in new for v in f.verts if abs(v.co.x - x_lvl) < 1e-4]
    if len(fold) >= 2:
        a, b = min(fold, key=lambda v: v.co.y), max(fold, key=lambda v: v.co.y)
        bmesh.ops.connect_verts(bm, verts=[a, b])
    for f in bm.faces:
        if f.calc_center_median().z < under_z(f.calc_center_median().x) + 1e-3 and abs(f.normal.z) > 0.9:
            f.material_index = CAP
    bmesh.ops.dissolve_degenerate(bm, dist=0.004, edges=bm.edges)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)


def frame_loop(hit, s, n=48, m=3.2):
    """The goggle's side frame's rim path, closed, on the shell: a rounded trapezoid in (angle round x -0.2, z) about
    FRAME_Z, FRAME_DZ[0] high at the cup tapering to FRAME_DZ[1] at the band. Frames (p, the surface's normal, the
    surface's tangent across the path)."""
    a0, a1 = FRAME_ARC
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        c, sn = math.cos(t), math.sin(t)
        u = 0.5 - 0.5 * math.copysign(abs(c) ** (2 / m), c)          # 0 at the cup, 1 at the band
        dz = FRAME_DZ[0] + (FRAME_DZ[1] - FRAME_DZ[0]) * u
        a = math.radians(s * (a0 + (a1 - a0) * u))
        z = FRAME_Z + dz * math.copysign(abs(sn) ** (2 / m), sn)
        d = Vector((math.cos(a), math.sin(a), 0.0))
        p, nrm = hit(Vector((-0.2, 0.0, z)) + d * 8.0, -d)
        pts.append((p, nrm.normalized()))
    return [(p, nr, nr.cross((pts[(i + 1) % n][0] - pts[i - 1][0]).normalized()).normalized())
            for i, (p, nr) in enumerate(pts)]


def glass_patch(hit, loop, lift=0.05, rings=4):
    """A glass skin inside a closed loop of frames on the shell, following the shell `lift` proud: rings shrunk
    toward the loop's middle and laid back on the surface, a fan at the middle."""
    centre = sum((p for p, _, _ in loop), Vector()) / len(loop)
    nc = sum((nr for _, nr, _ in loop), Vector()).normalized()
    pc, nrc = hit(centre + nc * 3.0, -nc)
    bm = bmesh.new()
    ringv = []
    for r in range(rings, 0, -1):
        f = r / rings
        row = []
        for p, _, _ in loop:
            q = pc + (p - pc) * f
            h, hn = hit(q + nc * 3.0, -nc)
            row.append(bm.verts.new(h + hn.normalized() * lift if h is not None else q + nc * lift))
        ringv.append(row)
    mid = bm.verts.new(pc + nrc.normalized() * lift)
    n = len(loop)
    for ra, rb in zip(ringv, ringv[1:]):
        for i in range(n):
            bm.faces.new((ra[i], ra[(i + 1) % n], rb[(i + 1) % n], rb[i]))
    for i in range(n):
        bm.faces.new((ringv[-1][i], ringv[-1][(i + 1) % n], mid))
    for f in bm.faces:
        f.normal_update()
        if f.normal.dot(nc) < 0:
            f.normal_flip()
        f.smooth = True
    return bm


def band_frames(hit, z, a0, a1, n=72, centre=(0.0, 0.0), hug=False):
    """Frames along the shell in the head's plane at height `z` (head frame), from angle a0 to a1 (degrees round the
    head's axis: 0 the front, 90 its left, 180 the back)."""
    return plane_frames(hit, W((centre[0], centre[1], z)), D((1, 0, 0)), D((0, 1, 0)), D((0, 0, 1)), a0, a1, n, hug)


def tapered(frames, a, b, ends):
    """The frames with the outward direction's length running from `a` at the ends to `b` over `ends` frames: a
    section built on them stands out less toward its ends."""
    n = len(frames)
    return [(p, nh * (a + (b - a) * min(1.0, (min(i, n - 1 - i) + 0.5) / ends)), up)
            for i, (p, nh, up) in enumerate(frames)]


def round_section(a0, a1, hb, m=4.0, k=16):
    """A rounded box section: from a0 to a1 along the outward direction, ±hb along up, its corners rounded
    (a superellipse of exponent m)."""
    am, ar = (a0 + a1) / 2, (a1 - a0) / 2
    out = []
    for i in range(k):
        t = 2 * math.pi * i / k
        c, s_ = math.cos(t), math.sin(t)
        out.append((am + ar * math.copysign(abs(c) ** (2 / m), c), hb * math.copysign(abs(s_) ** (2 / m), s_)))
    return out


def _ring_profile(r_in, r_out, t0, t1, slot, round_front=0.0):
    """An annulus from t0 to t1 (along the axis), its front edge rounded by `round_front`."""
    rf = round_front
    p = [(r_in, t0, slot), (r_out, t0, slot), (r_out, t1 - rf, slot)]
    if rf > 0:
        p.append((r_out - rf * 0.3, t1 - rf * 0.3, slot))
        if r_out - rf > r_in + 1e-6:
            p.append((r_out - rf, t1, slot))
    p.append((r_in, t1, slot))
    p.append((r_in, t0, slot))
    return p


# -- the build -----------------------------------------------------------------------------------------------------

def build(sk, M):
    """The head on the skeleton `sk` (rest pose), hung on the `head` joint; returns its objects."""
    U = sk.u
    out = []

    def put(name, bm, mats, flat=(), smooth=True):
        o = mesh(U, name, bm, mats, flat=flat, smooth=smooth)
        sk.attach(o, 'head')
        out.append(o)
        return o

    def put_own(name, bm, mats):
        """An object keeping its faces' own smooth flags."""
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

    # the hood's shell
    shell = shell_mesh()
    front = lambda c: L(c).x > 0.0
    slice_plane(shell, W((0, 0, MASK_TOP)), D((0, 0, 1)), front)       # the mask's edges
    for s in (1, -1):
        a = math.radians(MASK_ANGLE)
        slice_plane(shell, W((MASK_AXIS, 0, 0)), D((-math.sin(a), s * math.cos(a), 0)), front)
    bmesh.ops.dissolve_degenerate(shell, dist=0.004, edges=shell.edges)
    paint(shell, paint_shell)
    offset_region(shell, [f for f in shell.faces if f.material_index == MASK], MASK_RAISE)
    cut_under(shell)
    hit = surface(shell)
    hood = M['agent_head_hood']
    put('hood', shell, [hood, hood, M['mask']], flat=(CAP,))      # the mask moulded in the hood's own skin

    # the goggles' side frames: a padded rim round a rounded outline right behind each cup, level with it, the glass
    # inside (the right view: frame x 0.56..1.83, z 38.8..39.95; glass x 0.81..1.69, z 38.9..39.74)
    ex, ey, ez = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))
    for side, s in (('l', 1), ('r', -1)):
        loop = frame_loop(hit, s)
        put_own(f'goggle_side_{side}', sweep(loop, round_section(-0.05, 0.15, 0.09, m=2.0, k=10), closed=True),
                [M['edge']])
        put_own(f'goggle_window_{side}', glass_patch(hit, loop), [M['glass']])

    # the goggle band, from behind the side frames round the back (the right view: 0.45 wide, over the back)
    fr = band_frames(hit, 0.5, 58.0, 302.0, n=80, hug=True)
    put_own('goggle_band', sweep(fr, [(-0.04, -0.23), (0.05, -0.23), (0.05, 0.23), (-0.04, 0.23)]),
            [M['agent_head_strap']])
    for name, ang in (('band_buckle_l', 72.0), ('band_buckle_r', -72.0), ('band_buckle_back', 180.0)):
        t = math.radians(ang)
        d = D((math.cos(t), math.sin(t), 0.0))
        p, nrm = hit(W((0, 0, 0.5)) + d * 8.0, -d)
        n = nrm.normalized()                     # on the surface, leaning with it as the band does
        across = D((0, 0, 1)).cross(n).normalized()
        rot = Matrix((n, across, n.cross(across))).transposed()
        o = geo.rbox(name, U.p(p + n * 0.035), (U.s(0.07), U.s(0.2), U.s(0.52)), M['edge'], bevel=U.s(0.03), rot=rot)
        sk.attach(o, 'head')
        out.append(o)

    # the seams: the ridge over the middle line from the forehead (39.8, over the goggles' bridge) over the crown and
    # down the back, and the top view's cross seam over the crown from the band to the band, sunk a little
    def seam_tube(name, dirs, keep):
        pts = []
        for d in dirs:
            p, _ = hit(W((0, 0, 0)) + d * 8.0, -d)
            if p is not None and keep(p):
                pts.append(p - d * (0.045 if not pts else 0.025))
        o = geo.tube(name, [U.p(q) for q in pts], U.s(0.055), U.s(0.055), hood, segs=6, up=(0, 1, 0), steps=2)
        sk.attach(o, 'head')
        out.append(o)
    seam_tube('hood_seam', [D((math.cos(math.radians(28.0 + k * 7.0)), 0.0, math.sin(math.radians(28.0 + k * 7.0))))
                            for k in range(24)], lambda p: p.z > NAPE_Z + 0.5)
    seam_tube('hood_seam_cross', [D((0.0, math.sin(math.radians(k * 10.0)), math.cos(math.radians(k * 10.0))))
                                  for k in range(-8, 9)], lambda p: L(p).z > 0.78)

    # the nape guard: the right view's padded roll round the hood's lower edge, from the back round each side
    no = Vector((-0.3, 0.0, NAPE_Z))
    fr = plane_frames(hit, no, ex, ey, ez, 88.0, 272.0, 60)
    n = len(fr)
    fr = [(p, nh * min(0.02 + 0.22 * (i + 0.5) / 12, 0.02 + 0.22 * (n - i - 0.5) / 12,    # its ends run into the shell
                       0.05 + 0.19 * ((1.0 - nh.x) / 2) ** 3), up)      # 0.24 proud at the back, 0.07 at the sides
          for i, (p, nh, up) in enumerate(fr)]
    guard = sweep(fr, round_section(-1.0, 1.0, 0.36, m=2.2))
    hit_guard = surface(guard)
    put_own('nape_guard', guard, [hood])
    for side, s in (('l', 1), ('r', -1)):                    # a clip at each of its front ends (the front view)
        t = math.radians(s * 96.0)
        d = ex * math.cos(t) + ey * math.sin(t)
        p, nrm = hit_guard(no + d * 8.0, -d)
        nrm = (nrm - ez * nrm.dot(ez)).normalized()
        rot = Matrix((nrm, ez.cross(nrm).normalized(), ez)).transposed()
        o = geo.rbox(f'nape_clip_{side}', U.p(p - nrm * 0.03), (U.s(0.12), U.s(0.3), U.s(0.44)), M['edge'],
                     bevel=U.s(0.05), rot=rot)
        sk.attach(o, 'head')
        out.append(o)

    # the goggles: a cup each side, a rim round its front; the right lens the green eye light, the left dark glass.
    # Sizes (LENS_R, HALO, RIM, CUP_R): the lens 0.56 round (0.39 before the assembly's review, 2026-12-22: at 64 px
    # the eye blinked out in the run in facings 0, 1 and 6), the dim ring and the rim moved out round it, the cup with
    # them; each profile's radii scaled from the earlier lens's by LENS_R / 0.39 (the left's by LENS_R / 0.38), its
    # depths along the axis kept
    tl, yw = math.radians(GOGGLE_TILT), math.radians(GOGGLE_YAW)
    kr, kl = LENS_R / 0.39, LENS_R / 0.38
    for side, s in (('l', 1), ('r', -1)):
        ax = Vector((math.cos(tl) * math.cos(yw), s * math.cos(tl) * math.sin(yw), math.sin(tl)))
        c = Vector((GOGGLE_FRONT[0], s * GOGGLE_FRONT[1], GOGGLE_FRONT[2])) - ax * 0.86     # the cup's back
        put_own(f'goggle_cup_{side}', lathe([(0, 0, 0), (CUP_R, 0, 0), (CUP_R, 0.72, 0), (0, 0.72, 0)], c, ax),
                [M['frame']])
        put_own(f'goggle_rim_{side}', lathe(_ring_profile(RIM[0], RIM[1], 0.62, 0.86, 0, 0.08), c, ax), [M['edge']])
        f = LENS_FWD
        if s < 0:
            put_own('goggle_halo_r', lathe([(HALO[0], 0.81 + f, 0), (HALO[1], 0.81 + f, 0), (HALO[1], 0.84 + f, 0),
                                            (HALO[0], 0.84 + f, 0), (HALO[0], 0.81 + f, 0)], c, ax), [M['eye_dim']])
            put_own('goggle_lens_r', lathe([(0, 0.74 + f, 0), (0.39 * kr, 0.74 + f, 0), (0.39 * kr, 0.80 + f, 0),
                                            (0.36 * kr, 0.88 + f, 0), (0.27 * kr, 0.944 + f, 0),
                                            (0.14 * kr, 0.975 + f, 0), (0, 0.98 + f, 0)], c, ax, crease=60.0),
                    [M['eye']])      # domed 0.12 proud of the rim: it shows side-on
        else:
            put_own('goggle_bezel_l', lathe([(HALO[0], 0.76 + f, 0), (HALO[1], 0.76 + f, 0), (HALO[1], 0.8 + f, 0),
                                             (HALO[0], 0.8 + f, 0), (HALO[0], 0.76 + f, 0)], c, ax), [M['frame']])
            put_own('goggle_lens_l', lathe([(0, 0.72 + f, 0), (0.38 * kl, 0.72 + f, 0), (0.38 * kl, 0.78 + f, 0),
                                            (0.35 * kl, 0.86 + f, 0), (0.26 * kl, 0.92 + f, 0),
                                            (0.13 * kl, 0.95 + f, 0), (0, 0.955 + f, 0)], c, ax, crease=60.0),
                    [M['glass']])
    o = geo.rbox('goggle_bridge', U.p((2.035, 0.0, GOGGLE_FRONT[2] + 0.04)), (U.s(0.57), U.s(0.34), U.s(0.16)),
                 M['frame'], bevel=U.s(0.04))      # between the cups' inner rims, back into the forehead (x 1.75..2.32)
    sk.attach(o, 'head')
    out.append(o)

    # the respirator: a rounded snout under the goggles, its filter forward on the middle line, a little up
    fa = Vector((math.cos(math.radians(4.0)), 0.0, math.sin(math.radians(4.0))))
    o = geo.ellipsoid('respirator', U.p((1.42, 0.0, 37.78)), (U.s(0.95), U.s(0.95), U.s(0.98)), M['edge'],
                      segs=28, rings=16)
    sk.attach(o, 'head')
    out.append(o)
    f0 = Vector((1.85, 0.0, 37.55 - 1.85 * fa.z / fa.x))           # the filter's back on its axis
    cone = lathe([(0, -1.0, 0), (1.02, -1.0, 0), (0.98, -0.55, 0), (0.82, -0.1, 0), (0.66, 0.3, 0), (0, 0.3, 0)],
                 f0, fa)
    zc = f0.z
    for v in cone.verts:                 # its lower half pressed up, so it ends at the chin (36.86), not under it
        if v.co.z < zc:
            v.co.z = zc - (zc - v.co.z) * 0.52
    put_own('respirator_cone', cone, [M['edge']])
    o = geo.ellipsoid('respirator_nose', U.p((1.72, 0.0, 38.55)), (U.s(0.42), U.s(0.30), U.s(0.55)), M['edge'],
                      segs=16, rings=10)
    sk.attach(o, 'head')
    out.append(o)
    put_own('filter_collar', lathe([(0, 0, 0), (0.6, 0, 0), (0.62, 0.38, 0), (0, 0.38, 0)], f0, fa), [M['edge']])
    put_own('filter', lathe([(0, 0.3, 0), (0.7, 0.3, 0), (0.72, 0.36, 0), (0.72, 1.12, 0), (0, 1.12, 0)], f0, fa),
            [M['steel']])
    put_own('filter_rib', lathe(_ring_profile(0.6, 0.76, 0.66, 0.78, 0), f0, fa), [M['edge']])
    put_own('filter_rim', lathe(_ring_profile(0.52, 0.76, 1.08, 1.36, 0, 0.06), f0, fa), [M['bright']])
    put_own('filter_face', lathe([(0, 1.0, 0), (0.56, 1.0, 0), (0.56, 1.3, 0), (0, 1.3, 0)], f0, fa), [M['rubber']])
    put_own('filter_ring', lathe(_ring_profile(0.26, 0.36, 1.28, 1.33, 0), f0, fa), [M['edge']])
    put_own('filter_hub', lathe([(0, 1.28, 0), (0.12, 1.28, 0), (0.12, 1.35, 0), (0, 1.35, 0)], f0, fa), [M['edge']])

    # the hose's socket, where the body's hose ends (its HOSE_PLUG, at the hood's lower back, under the roll): a
    # collar round the hose's end; the empty `_hose_socket` at the plug, its +Z the way the hose leaves (HOSE_OUT)
    plug, d, _ = _body_hose()
    plug, d = Vector(plug), Vector(d).normalized()
    ts = [(plug + d * 3.0 - q).length for q in (hit(plug + d * 3.0, -d)[0], hit_guard(plug + d * 3.0, -d)[0])
          if q is not None]
    t_out = 3.0 - min(ts) if ts else 0.0                          # the outer surface along the hose's axis
    t_low = (plug.z - 0.39 * math.sqrt(max(0.0, 1.0 - d.z * d.z)) - (UNDER_BACK - 0.01)) / max(1e-6, -d.z)
    t_end = min(t_out + 0.04, t_low)                              # no lower than the hood's underside (the ring under it)
    put_own('hose_socket_collar', lathe([(0.33, -0.1, 0), (0.39, -0.1, 0), (0.39, t_end - 0.04, 0),
                                         (0.36, t_end, 0), (0.33, t_end, 0), (0.33, -0.1, 0)],
                                        plug, d), [M['edge']])

    # a neck sleeve inside the body's collar ring's bore (1.25), and over the ring's top (37.03) a flange to the hood's
    # underside, so no slit shows between the ring and the hood from the rear quarters at eye level
    put_own('neck_sleeve', lathe([(0, 0, 0), (1.15, 0, 0), (1.15, 0.55, 0), (0, 0.55, 0)], Vector((0.1, 0.0, 36.70)),
                                 Vector((0, 0, 1))), [M['mask']])
    put_own('neck_flange', lathe([(0, 0, 0), (1.45, 0, 0), (1.45, 0.25, 0), (0, 0.25, 0)], Vector((-0.25, 0.0, 37.05)),
                                 Vector((0, 0, 1))), [M['mask']])
    e = geo.empty('_hose_socket')
    e.parent = sk.obj['head']
    e.location = U.p(plug) - sk.rest['head']
    e.rotation_euler = Vector((0, 0, 1)).rotation_difference(d).to_euler()
    out.append(e)
    return out
