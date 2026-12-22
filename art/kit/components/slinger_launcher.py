"""The Slinger's antimatter launcher (component): one rigid part, the same in both of the unit's forms.

Look: the views the user approved on 2026-12-18 (views/slinger/launcher_final: the painting's crop, side, other side,
top, front, back, three-quarter). Back to front: a dark round knob on the back ring's dark back face; a thick pale
ring; an open cage of ten slim silver ribs round the antimatter core, an elongated glow, near-white at its middle and
violet to its rim (it glows in both forms); a thick front ring; three pale silver barrels bundled in a triangle, one
on top and two below; the player-colour band round all three just behind the mouths; past the band the barrels' ends
glow pink-violet with a near-white bore in the missile form (`lit`), plain silver with dark mouths in the rifle form.
Under it, all dark gunmetal: a clamp round the bottom rib just behind the front ring, the bracket hooked down from it
and up under the front ring, and the hinge's pin across the bracket's foot, its knuckles standing out either side (the
mount for the hinge behind the left shoulder); a rail under the barrels, four shallow notches under it, and the
pistol-style handle hanging from it, a small lip at its foot. A light, silvery metal and soft rounded edges, not
greebled.

Which views govern (the user's notes at approval): the side views for every length and height; the top view for the
cage's width; the front view is not end-on and the back view draws the barrels above the cage, so neither governs: end
on, the three barrels stand in a triangle within the cage's height; the back cap is dark (one view has it grey). The
bracket is under the front ring as both side views draw it (the three-quarter view has it under the back ring); the
hinge's pin is the back view's bar across under the ring, with rounded knuckles at its ends, at the height of the side
views' bracket foot (the back view: 2.18 su below the axis, 1.31 long). Ten ribs, one on top, bunched toward the top
and the bottom (RIB_ANGLES: pairs 31 degrees apart, a 56 degree gap across each side): the back view's stubs, the top
view's five lines and the side views' six agree on ten, and evenly spaced their near ribs would cross the core at z
+-0.49, closing the side views' clear window to 0.6 su; bunched, the side lines fall at +-1.6, +-1.37 and +-0.75
(painted +1.62, +1.30, +0.66 / -0.83) and the window is 1.12 su clear (painted 1.07). The barrels are bundled, the
lower pair 0.16 su apart and the top one 0.27 from each: the brief ("bundled side by side"), the block-out and the
front, other-side and three-quarter views have them touching; only the top view (a view from behind and above) spreads
them, its band 3.1 su across against the model's 2.66.

Measured on the side view (63.1 px per su: 17.4 su from the knob's back to the mouths, the earlier block-out's length
on the figure), base su, x from the hinge: knob -6.73 to -6.45 (1.52 across); back ring -6.45 to -5.15, front ring
0.60 to 2.22, both 3.95 across; ribs 0.38 across on a 1.6 su circle; the core -4.87 to 0.29, 2.1 across; barrels 1.12
across from the front ring to the mouths at 10.70, the top one's axis at z +0.82, the lower ones' at -0.41, 0.64 su
either side; the band 7.71 to 8.91, 0.30 su proud of the barrels (the views allow 0.16 to 0.4 proud and 1.0 to 1.2
long: taken near their top so the player colour shows from every facing: placed as the unit places it, at the game
camera, 16 facings by 16 sub-pixel offsets in both forms, every case keeps at least one native pixel at least half
team colour, the fewest 1 raised and 2 stowed, the mean 3.7 raised and 3.4 stowed; at 0.22 proud the raised launcher
seen mouths-on lost it at 9 of 16 offsets); the lit ends 8.91 to 10.70 (lit from 8.31, under the band); the rail 2.10
to 6.35 under the lower barrels (bottom at z -1.58); the handle 4.96 to 5.94 (1.0 su; 0.65 across: the back view 0.6
to 0.66, the top view 0.8), its foot at -4.58; the clamp at x 0, z -1.61 (0.71 by 0.55 seen from the side); the
bracket's foot z -2.01 to -2.49, from x -0.25 to 0.93; the pin across it 1.26 su long (the back view), 0.48 thick.
Hard-surface shading: support loops beside every round in the lathes and the band, and the flat n-gon sides kept
sharp, so the rings' faces stay flat with a small round, as drawn.

The launcher's own frame: +X toward the mouths, +Z up (the handle hangs toward -Z), +Y its left; the barrels' triangle
centred on the X axis, which is also the cage's axis (every lathe turns round it); origin on that axis straight above
the clamp. HINGE is the hinge pin's middle, its axis along the launcher's Y: 2.25 su below the axis, toward the
handle, 0.34 ahead of the origin and 10.36 behind the mouths (the block-out's pivot was on the axis, 8.9 behind the
mouths, so dropped in at the block-out's hinge with its turn the launcher stands about 2.7 su higher raised and 2.25
further back and toward the spine stowed, and the stowed mouths 1.46 su higher than the block-out's, 10.36 against 8.9
above the pivot: drawn 43.8 su up at the old pivot against the brief's about 42; the assembly picks the figure-side
pivot anew). PIN_LEN and PIN_R are the pin the mount on the back must take; BACK_END the knob's back. The unit places
it with `on_hinge(pivot, axes)`: the frame for `gun()` that puts HINGE at `pivot` (base su, the model's) with the
launcher's axes turned to `axes`; the fist's target is then `frame @ Vector(GRIP)`, and the conversion swing a turn
about `pivot` round the axes' Y. GRIP is where the left fist closes on the handle (the middle of its free length),
MOUTHS the three mouths' faces (top, left, right), MUZZLES the missile points 0.1 su past them, lit only, as empties
named MUZZLE_NAMES (`muzzle_top`, `muzzle_left`, `muzzle_right`: names no other component takes, so the assembly finds
them by name and renames them to the contract's `muzzle`, `muzzle.001`, `muzzle.002`).
"""
import math

import bmesh
from mathutils import Matrix, Vector

from kit import geo
from kit import legionnaire as leg
from kit.components.forms import box, merge, mesh, prism

METAL, DARK, TEAM, TIP, MOUTH = range(5)

R_RING = 1.975                                   # the rings' radius
BACK_RING = (-6.45, -5.15)
FRONT_RING = (0.60, 2.22)
KNOB = (-6.73, 0.76)                             # its back, its radius
BACK_END = KNOB[0]                               # the launcher's back end (x)
DISC_R = 1.42                                    # the dark back face inside the back ring
RIB_ANGLES = (0, 31, 62, 118, 149, 180, -149, -118, -62, -31)   # ten, one on top (degrees from +Z toward +Y),
RIB_AT, RIB_R = 1.6, 0.19                        # bunched to top and bottom: each side view's core window 1.1 su
CORE = (-4.87, 0.29, 1.05)                       # from, to, radius
BARREL_R, BORE_R = 0.56, 0.38
BARRELS = ((0.0, 0.82), (0.64, -0.41), (-0.64, -0.41))   # (y, z): the top, the left, the right; bundled
FRONT = 10.70                                    # the mouths' faces
BAND = (7.71, 8.91, 0.30)                        # from, to, proud of the barrels
LIT_FROM = 8.31                                  # the lit ends start under the band

HINGE = (0.34, 0.0, -2.25)                       # the hinge pin's middle, its axis along Y
PIN_LEN, PIN_R = 1.26, 0.24                      # the pin: its length across (Y) and radius
CLAMP = (0.0, -1.61)                             # (x, z): the clamp round the bottom rib
GRIP = (5.45, 0.0, -2.8)                         # the left fist round the handle
MOUTHS = tuple((FRONT, y, z) for y, z in BARRELS)
MUZZLES = tuple((FRONT + 0.1, y, z) for y, z in BARRELS)
MUZZLE_NAMES = ('muzzle_top', 'muzzle_left', 'muzzle_right')
HANDLE_W = 0.65                                  # the handle across (Y)
SUPPORT = 0.05                                   # the support loops beside the rounds


def materials():
    """The launcher's own: its pale silver, its dark gunmetal, the core's glow, the lit ends and the bores' glow."""
    return {
        # the painted metal: #c4c0bf on the barrels' flank, #f1f2ec in the highlight, #ada7a9 below; neutral
        'slinger_launcher_chrome': geo.material('slinger_launcher_chrome', '#e4e1e0', rough=0.32, metal=0.5, coat=0.3),
        'slinger_launcher_dark': geo.material('slinger_launcher_dark', '#46464a', rough=0.42, metal=0.3),
        # pink-white along its middle, violet to its rim (the side view: #fbddfd in the window, #c775fc at its end),
        # deepened for game size (2026-12-22, the Slinger assembly's review): at 64 px the paler core averaged with the
        # pearl ribs to saturation 0.27 against the concept's 0.42-0.45; now 0.42
        'slinger_launcher_core': leg.glow_material('slinger_launcher_core', '#eaa0ff', '#a028e0',
                                                   edges=((0.0, 0.0), (0.03, 0.45), (0.12, 0.85), (0.3, 1.0))),
        # the barrels' lit ends, pink-violet (#fdf8fd highlight, #eebcfa, #d781f7 toward the outline)
        # (centre deepened from #f8dcff for game size, 2026-12-22: saturation 0.17 -> 0.34 at 64 px)
        'slinger_launcher_tip': leg.glow_material('slinger_launcher_tip', '#e0a0ff', '#bc48f0',
                                                  edges=((0.0, 0.0), (0.1, 0.35), (0.4, 0.8), (0.8, 1.0))),
        'slinger_launcher_mouth': leg.glow_material('slinger_launcher_mouth', '#fff4ff', '#d040f0',
                                                    edges=((0.0, 0.0), (0.1, 0.4), (0.35, 0.85), (0.7, 1.0))),
    }


# -- shapes ---------------------------------------------------------------------------------------------------------

def _arc(cx, cr, rad, a0, a1, slot, n=3):
    """Points (x, r, slot) on a round of radius `rad` about (cx, cr) in a lathe's profile, from angle a0 to a1
    (degrees: 0 toward +x, 90 toward +r)."""
    return [(cx + rad * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
             cr + rad * math.sin(math.radians(a0 + (a1 - a0) * i / n)), slot) for i in range(n + 1)]


def lathe(profile, segs=32, cy=0.0, cz=0.0):
    """A closed solid of revolution about the line along X through (cy, cz): `profile` [(x, r, slot), ...] from
    axis to axis; the faces from each point to the next take its slot. One vertex on top of every ring."""
    bm = bmesh.new()
    rings = []
    for x, r, _ in profile:
        if r < 1e-6:
            rings.append([bm.verts.new((x, cy, cz))])
        else:
            rings.append([bm.verts.new((x, cy + r * math.sin(a), cz + r * math.cos(a)))
                          for a in (2 * math.pi * k / segs for k in range(segs))])
    for i, (A, B) in enumerate(zip(rings, rings[1:])):
        slot = profile[i][2]
        faces = []
        if len(A) == 1 and len(B) > 1:
            faces = [bm.faces.new((A[0], B[k], B[(k + 1) % segs])) for k in range(segs)]
        elif len(B) == 1 and len(A) > 1:
            faces = [bm.faces.new((A[k], A[(k + 1) % segs], B[0])) for k in range(segs)]
        elif len(A) > 1:
            faces = [bm.faces.new((A[k], A[(k + 1) % segs], B[(k + 1) % segs], B[k])) for k in range(segs)]
        for f in faces:
            f.material_index = slot
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def ring(x0, x1, back_round, front_round, back_slot=METAL, disc=None):
    """A thick pale ring (a solid disc), its outer edges rounded; `disc`: a dark back face inset to that radius."""
    R, s = R_RING, SUPPORT
    p = []
    if disc:                                    # the step square, so it shades sharp
        p += [(x0 + 0.03, 0.0, back_slot), (x0 + 0.03, disc, METAL), (x0, disc, METAL)]
    else:
        p += [(x0, 0.0, METAL)]
    p += [(x0, R - back_round - s, METAL)] + _arc(x0 + back_round, R - back_round, back_round, 180, 90, METAL)
    p += [(x0 + back_round + s, R, METAL), (x1 - front_round - s, R, METAL)]
    p += _arc(x1 - front_round, R - front_round, front_round, 90, 0, METAL)
    p += [(x1, R - front_round - s, METAL), (x1, 0.0, METAL)]
    return lathe(p, segs=40)


def barrel(y, z):
    """A barrel from inside the front ring to its mouth: rounded lip, a bore; its end past LIT_FROM in TIP, the bore
    in MOUTH."""
    r, f = BARREL_R, FRONT
    p = [(FRONT_RING[1] - 0.15, 0.0, METAL), (FRONT_RING[1] - 0.15, r, METAL), (LIT_FROM, r, TIP), (f - 0.17, r, TIP)]
    p += _arc(f - 0.12, r - 0.12, 0.12, 90, 0, TIP)
    p += [(f, BORE_R + 0.03, MOUTH), (f - 0.04, BORE_R, MOUTH)]          # the bore: a short wall, then a round
    p += _arc(f - 0.1, 0.0, BORE_R, 90, 180, MOUTH, n=5)                 # dish, white-hot at its middle, magenta
    return lathe(p, segs=24, cy=y, cz=z)


def _hull(r, per=12):
    """The outline round the three barrels' axes at radius r, as [(point (y, z), outward normal), ...] going round
    from the top: each barrel's arc, both its ends included, so the straight runs between the barrels join them."""
    C = [Vector(c) for c in BARRELS]
    g = sum(C, Vector((0.0, 0.0))) / 3
    angs = []
    for i in range(3):
        a, b = C[i], C[(i + 1) % 3]
        d = b - a
        n = Vector((d.y, -d.x)).normalized()
        if n.dot((a + b) / 2 - g) < 0:
            n = -n
        angs.append(math.atan2(n.x, n.y) % (2 * math.pi))      # from +Z toward +Y
    angs.sort()
    out = []
    for i in range(3):
        a0, a1 = angs[i], angs[(i + 1) % 3] + (2 * math.pi if i == 2 else 0.0)
        mid = (a0 + a1) / 2
        c = max(C, key=lambda q: q.dot(Vector((math.sin(mid), math.cos(mid)))))
        k_n = max(2, round(per * (a1 - a0) / math.pi) + 1)
        for k in range(k_n):
            a = a0 + (a1 - a0) * k / (k_n - 1)
            n = Vector((math.sin(a), math.cos(a)))
            out.append((c + r * n, n))
    return out


def band():
    """The player-colour band, a rounded loop round the three barrels, 0.13 su proud of them."""
    x0, x1, t = BAND
    rin, rout, cr, s = BARREL_R - 0.02, BARREL_R + t, 0.06, 0.03
    sec = [(rin, x0), (rout - cr - s, x0), (rout - cr, x0)]
    sec += [(rout - cr + cr * math.sin(math.radians(a)), x0 + cr - cr * math.cos(math.radians(a))) for a in (30, 60)]
    sec += [(rout, x0 + cr), (rout, x0 + cr + s), (rout, x1 - cr - s), (rout, x1 - cr)]
    sec += [(rout - cr + cr * math.cos(math.radians(a)), x1 - cr + cr * math.sin(math.radians(a))) for a in (30, 60)]
    sec += [(rout - cr, x1), (rout - cr - s, x1), (rin, x1)]
    hull = _hull(0.0)
    bm = bmesh.new()
    loops = []
    for (cpt, n) in hull:
        loops.append([bm.verts.new((x, cpt.x + s * n.x, cpt.y + s * n.y)) for s, x in sec])
    m = len(sec)
    for A, B in zip(loops, loops[1:] + loops[:1]):
        for k in range(m):
            f = bm.faces.new((A[k], A[(k + 1) % m], B[(k + 1) % m], B[k]))
            f.material_index = TEAM
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def _tint(bm, slot):
    for f in bm.faces:
        f.material_index = slot
    return bm


def parts():
    """The launcher's hard-surface parts, one BMesh, its faces' slots set (METAL, DARK, TEAM, TIP, MOUTH)."""
    b = [ring(*BACK_RING, 0.25, 0.14, back_slot=DARK, disc=DISC_R),
         ring(*FRONT_RING, 0.14, 0.25)]
    kx, kr, kb = KNOB[0], KNOB[1], 0.14
    b.append(lathe([(kx, 0.0, DARK), (kx, kr - kb - SUPPORT, DARK)] + _arc(kx + kb, kr - kb, kb, 180, 90, DARK) +
                   [(kx + kb + SUPPORT, kr, DARK), (BACK_RING[0] + 0.05, kr, DARK), (BACK_RING[0] + 0.05, 0.0, DARK)],
                   segs=28))
    for adeg in RIB_ANGLES:
        a = math.radians(adeg)
        b.append(lathe([(BACK_RING[1] - 0.1, 0.0, METAL), (BACK_RING[1] - 0.1, RIB_R, METAL),
                        (FRONT_RING[0] + 0.1, RIB_R, METAL), (FRONT_RING[0] + 0.1, 0.0, METAL)],
                       segs=12, cy=RIB_AT * math.sin(a), cz=RIB_AT * math.cos(a)))
    for y, z in BARRELS:
        b.append(barrel(y, z))
    b.append(band())
    # The hinge: the clamp round the bottom rib, the bracket hooked under the ring, the pin across the bracket's foot.
    cx, cz = CLAMP
    b.append(_tint(box(cx - 0.355, cx + 0.355, cz - 0.275, cz + 0.275, 0.62, 0.2, segs=3), DARK))
    h, r = PIN_LEN / 2, PIN_R                   # its knuckles: a groove either side of the bracket's foot
    pin = lathe([(-h, 0.0, DARK), (-h, r - 0.08 - SUPPORT, DARK)] + _arc(0.08 - h, r - 0.08, 0.08, 180, 90, DARK) +
                [(0.08 + SUPPORT - h, r, DARK), (-0.33, r, DARK), (-0.31, r - 0.03, DARK), (-0.29, r, DARK),
                 (0.29, r, DARK), (0.31, r - 0.03, DARK), (0.33, r, DARK), (h - 0.08 - SUPPORT, r, DARK)] +
                _arc(h - 0.08, r - 0.08, 0.08, 90, 0, DARK) + [(h, r - 0.08 - SUPPORT, DARK), (h, 0.0, DARK)], segs=20)
    bmesh.ops.transform(pin, matrix=Matrix.Translation(Vector(HINGE)) @ Matrix.Rotation(math.pi / 2, 4, 'Z'),
                        verts=pin.verts)
    b.append(pin)
    b.append(_tint(prism([(-0.25, -1.75), (-0.25, -2.38), (-0.14, -2.49), (0.93, -2.49), (1.33, -2.0), (1.33, -1.85),
                          (0.84, -1.85), (0.8, -2.01), (0.42, -2.01), (0.3, -1.75)], 0.57, 0.06), DARK))
    # The rail under the lower barrels (risen between them), four shallow notches under it; the handle; its lip.
    bottom = [(2.1, -1.58)]
    for n0, n1 in ((2.58, 2.82), (3.14, 3.41), (3.69, 3.96), (4.33, 4.56)):
        bottom += [(n0, -1.58), (n0, -1.48), (n1, -1.48), (n1, -1.58)]
    b.append(_tint(prism([(2.1, -0.74)] + bottom + [(6.2, -1.58), (6.35, -1.43), (6.35, -0.74)], 0.8, 0.05), DARK))
    b.append(_tint(prism([(4.96, -1.5), (4.96, -4.46), (5.06, -4.58), (6.17, -4.58), (6.23, -4.52), (6.23, -4.15),
                          (6.1, -4.05), (5.94, -3.97), (5.94, -1.5)], HANDLE_W, 0.09, segs=3), DARK))
    bm = merge(*b)
    bmesh.ops.dissolve_degenerate(bm, dist=1e-4, edges=bm.edges)    # the notches' and the lip's bevels eat a wall each
    _sharpen(bm)
    return bm


def core():
    """The antimatter core: an elongated glow, rounded at both ends (a superellipse along X, the painted ends)."""
    x0, x1, r = CORE
    c, h = (x0 + x1) / 2, (x1 - x0) / 2
    p = []
    for i in range(25):
        t = math.sin(math.pi * (i / 24 - 0.5))           # denser toward the ends
        p.append((c + h * t, r * max(0.0, 1 - abs(t) ** 2.4) ** (1 / 2.4), 0))
    return lathe(p, segs=28)


def _sharpen(bm, angle=40.0):
    """Edges between faces turned more than `angle` degrees apart shade sharp, the rest smooth (soft hard surface)."""
    lim = math.radians(angle)
    bm.normal_update()
    for e in bm.edges:
        if len(e.link_faces) == 2 and e.link_faces[0].normal.angle(e.link_faces[1].normal, 0.0) > lim:
            e.smooth = False
    for f in bm.faces:                          # the flat n-gon sides (bracket, rail, handle) stay flat
        if len(f.verts) > 4:
            for e in f.edges:
                e.smooth = False


def on_hinge(pivot, axes):
    """gun()'s frame with the hinge pin's middle at `pivot` (base su, the model's) and the launcher's own axes turned to
    `axes` (3x3, columns its +X, +Y, +Z in the model's: the block-out's Launcher.rot())."""
    return Matrix.Translation(Vector(pivot)) @ axes.to_4x4() @ Matrix.Translation(-Vector(HINGE))


def gun(sk, M, frame=None, lit=True, name='launcher'):
    """The launcher placed by `frame` (a 4x4 matrix, base su: the launcher's frame in the model's), on the skeleton
    `sk`'s units; returns its objects (not yet hung on a joint): the body, the core and, lit, the three muzzle
    points (MUZZLE_NAMES: the top, the left, the right barrel)."""
    U = sk.u
    frame = frame or Matrix.Identity(4)
    tip, mouth = ((M['slinger_launcher_tip'], M['slinger_launcher_mouth']) if lit else
                  (M['slinger_launcher_chrome'], M['slinger_launcher_dark']))
    bm = parts()
    bmesh.ops.transform(bm, matrix=frame, verts=bm.verts)
    body = mesh(U, name, bm, [M['slinger_launcher_chrome'], M['slinger_launcher_dark'], M['team'], tip, mouth])
    c = core()
    bmesh.ops.transform(c, matrix=frame, verts=c.verts)
    out = [body, mesh(U, name + '_core', c, [M['slinger_launcher_core']])]
    if lit:
        for i, p in enumerate(MUZZLES):
            out.append(geo.empty(MUZZLE_NAMES[i], U.p(frame @ Vector(p))))
    return out


def build(sk, M, lit=True):
    """For the live runner: the launcher in its own frame at the model's origin, on the skeleton's part."""
    objs = gun(sk, M, lit=lit)
    for o in objs:
        o.parent = sk.part
    return objs
