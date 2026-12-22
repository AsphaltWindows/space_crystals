"""The Guard's hand laser (component, the Syndicate): strapped on the right forearm, the hand inside its receiver.

Look: the views the user approved on 2026-12-18 (views/guard/laser_final): the painting's crop, side, three-quarter,
other side, top, muzzle end and butt end. The side and three-quarter views govern, with the painting; the top, front
and back views are tilted and only approximate (the user's notes at approval). Back to front: the squared rear, a
socket the forearm enters from behind (an octagonal opening; a notch in the rear edge's middle; a slot across the
top and, in each side wall, the side view's dark chevron mouth, from 0.28 su behind the rear edge, 0.1 at the notch);
the receiver, a stepped raised panel (its rear edge following the mouth) and a band above it on each side; on its
deck the cell cradle, five blocks with chamfered tops (as the side view draws them): a plain one with a sloping
back, three with an upright amber cell showing through a window in each side, the last sloping down to the front
with a slanted amber cell set in its slope, framed by the top chamfer; each cell a hot core plate (#ffc85e) on its
amber, the upright windows framed in a dim amber rim (the views' lit frame), a dark base inside the blocks so their
grooves show no daylight; seven flat fins round a dark core, four tall,
then three lower toward the lens (the user: stepped); a plain chamfered block; a plain ring, a knurled collar, the
lens housing with its bright rim and the red lens: a hot centre, a lighter middle ring (#ff8a84, out to 0.56 su),
the red, a darker red ring. A red tube low along each side, bright metal caps at its ends (the other-side and top
views draw the inner one; the painting and the side view show only the outer side, which hides it; the user,
2026-12-22: on both sides); under everything a dark rail from the socket's front ending in a lug angled down, a bolt in its side. On the outer
side, low on the receiver's rear, two hose connectors; the ribbed hoses leave them backward and down, as the painting
draws them (toward the hip and the pack: the assembly continues them, `hose_to`). The side view draws only the
connectors' stubs, the three-quarter view the hoses looping down and back under the rear, the other-side, top and
back views hoses on the inner side too: the painting governs.

Finish (judged in the stage's light, Cycles and its sharp sun, as the game's sprites): the views paint worn dark
steel with a light scuffed line on every edge. The steel keeps its value; its bevel strips (faces narrower than 0.08
su) are a lighter worn steel (#78746c, between the faction's `edge` and `bright`): close-up grey p95 about 92 and
p99 about 126 against the views' 100 and 132, the body's grey median at native 59 (the faction's `bright` there gave
p95 98, p99 130 and a median of 61). Large flat faces are marked sharp against their bevels (an area-ratio rule), so
they stay flat. The red tubes stay one flat red: a hot-centre gradient turns it pink at native size.

Departures: the cells' windows are recessed only 0.05 su and the slanted cell sits 0.03 su under its slope, so they
show from the game camera's height (a deeper recess hides them at 53 degrees). The hoses are 0.3 to 0.35 su in
radius (thicker than painted against the laser) so they hold as a line at native size. At native size (1 px per su) the
cradle reads as a warm amber-brown smear with one orange pixel at the slanted cell, as the painting itself does when
reduced to that size; each tube reads as a line of red pixels from its own side (counts in the round's report). Hose 0 ends 0.3 su shorter than drawn, so its
free end never splits off as a lone pixel (180 degrees); the assembly's `hose_to` replaces both free ends.

Measures: the kit's laser (art/kit/syndicate.py `laser()`, fitted to the figure in the painting) is the scale
anchor: 14.3 su from the rear edge to the lens rim (the side view's 1717 px: 120 px per su); every other measure from
the side view at that scale; the widths from the top and front views' proportions (receiver 2.8 su and its panels
3.0, fins 2.5 and 2.4, the block 2.5, the knurled collar 2.5 across). Height 4.3 su from the lug to the cradle.
Along the length (su, the frame below): rear edge -4.7; the socket's block to -2.9 (its top 1.73); the cradle from
-2.93 to 0.73 (its top 2.23, the deck 0.92; grooves at -2.47, -1.97, -1.41, -0.85), cells 0.29 wide at -2.22,
-1.69, -1.13, the slope from (0.03, 2.23) to (0.73, 1.36); fins centred at 1.16, 1.84, 2.52, 3.2 (top 1.52) and 3.84, 4.48, 5.16 (top 1.18), the core under
them stepped with them; the block 5.5 to 7.55 (top 1.05); the ring to 7.82, the knurled collar to 8.68 (radius
1.24), the housing to 9.62 (1.1), the lens's face 9.8; the rail -3.6 to 6.5 (bottom -1.81, the side view's flat bottom), the lug to 7.62 (-2.07);
the tubes 0.4 to 6.45 at y -1.47 and 1.47, z -0.9 (radius 0.2), their caps to -0.23 and 7.1. Measured against the side view: the
silhouette's top and bottom within 0.1 su from end to end, the fins' edges within 0.04.

The laser's own frame: +X toward the lens, +Z up, +Y its left (the inner side, toward the body); base su. The origin
is the right wrist on the forearm's axis (the kit's frame: the forearm lies along -X into the socket, its elbow just
behind the rear). GRIP is the fist inside the receiver, MUZZLE the contract's `muzzle` point
(the lens's domed face, on its axis z = BZ). HOSE_PORTS are where the hoses leave their connectors.

For the assembly (nothing here changes the laser's own frame): in the Guard's hold (GUARD_HOLD: 26 degrees inward,
4 up) the upper arm, from the elbow at (-5.1, 0, 0) to the shoulder at (-5.54, 2.70, 5.01) in this frame, radius
1.155 to 1.49, lies up to 0.7 su deep in the socket's inner top rear (and 0.3 su into its top at y 0). A chamfer would
take that whole corner; instead the assembly slides the laser ASSEMBLY_SLIDE = 0.8 su forward along the forearm,
`frame = wrist_frame @ Matrix.Translation((ASSEMBLY_SLIDE, 0, 0))`, which clears it (0.7 left 2 vertices 0.02 deep;
0.9 none): the bare forearm behind the rear edge grows from 0.4 to 1.2 su, the forearm (radius about 1.0) still fits
the 1.08 by 1.3 opening, the fist stays under the cradle. Hang the body and the `muzzle` point on `wrist_r` (keep
`hide_in_sleeve`), the hoses on `chest`, and pass `hose_to=HOSE_TO_PACK` (the figure's frame): the kit's route to the
pack's lower right corner, reversed, below the elbow (1.99, -6.29, 29.93) until behind it.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from kit import geo
from kit.components.forms import box, merge, mesh, prism, subtract, trim

STEEL, DARK, EDGE, BRIGHT, AMBER, RED, RED_DIM, RED_HOT, AMBER_DIM, CORE, LENS_MID, WEAR = range(12)
WEAR_TONE = '#78746c'           # the steel's worn edges (its bevel strips): between the faction's `edge` and `bright`
WEAR_WIDTH, WEAR_AREA = 0.08, 0.008   # a steel face narrower (area / longest edge, su) or smaller (su2) is a strip

REAR = -4.7                      # the rear edge (the socket's lips)
BZ = -0.22                       # the lens's axis, below the forearm's
WRIST = (0.0, 0.0, 0.0)          # the right wrist, on the forearm's (the socket's) axis
GRIP = (1.2, 0.0, 0.0)           # the right fist, inside the receiver
MUZZLE = (9.8, 0.0, BZ)          # the contract's `muzzle` point: the lens's domed face
TUBE_Y, TUBE_Z = 1.47, -0.9      # the red tubes' axes, at y -TUBE_Y (outer side) and +TUBE_Y (inner), low
FINS_TALL = (1.16, 1.84, 2.52, 3.2)   # the fins' middles (the side view): four tall, 0.56 thick
FINS_LOW = (3.84, 4.48, 5.16)         # then three lower, 0.48 thick
HOSE_PORTS = [((-3.68, -1.8, -1.14), (0.0, -1.0, 0.0)), ((-2.82, -1.8, -1.14), (0.0, -1.0, 0.0))]
# the hoses as the painting draws them: out of the connectors, backward and down (toward the hip; laser frame)
ASSEMBLY_SLIDE = 0.8             # the assembly slides the laser this far forward along the forearm (see above)
# the hoses' route on to the pack (the figure's frame, su; hung on `chest`): the kit's route to the pack's lower right
# corner, reversed (the Fable review, 2026-12-18); pass it as `hose_to`
HOSE_TO_PACK = [[(-0.6, -6.3 - 0.7 * i, 25.6 + dz), (-2.7, -5.0 - 0.75 * i, 26.4 + dz), (-3.2 - 0.3 * i, -2.3, 28.9 + dz)]
                for i, dz in enumerate((0.0, 1.05))]
HOSE_PATHS = [
    [(-3.68, -1.8, -1.14), (-3.78, -2.12, -1.3), (-4.3, -2.25, -1.85), (-4.95, -2.1, -2.6), (-5.3, -1.925, -3.16)],
    [(-2.82, -1.8, -1.14), (-2.9, -2.24, -1.4), (-3.35, -2.6, -2.15), (-4.2, -2.5, -2.95), (-4.8, -2.2, -3.75)],
]


def materials():
    """The faction's steel, dark steel, edge and bright metal, its amber and laser lights and rubber; and the cells'
    hot cores, the lens's middle ring and the steel's worn edges."""
    return {'guard_laser_cell_core': geo.light_material('guard_laser_cell_core', '#ffc85e'),
            'guard_laser_lens_mid': geo.light_material('guard_laser_lens_mid', '#ff8a84'),
            'guard_laser_wear': geo.material('guard_laser_wear', WEAR_TONE, rough=0.4, metal=0.5)}


def _tint(bm, slot):
    for f in bm.faces:
        f.material_index = slot
    return bm


def _block(profile, hw, top=0.0, bottom=0.0, bevel=0.0, y=0.0, segs=2):
    """A hard block: the side-view polygon `profile` [(x, z), ...] made 2*hw wide across Y (centred at y), its top and
    bottom side edges chamfered 45 degrees by `top` and `bottom` su, then every edge rounded by `bevel`."""
    bm = prism(profile, 2 * hw, 0.0, y)
    zs = [z for _, z in profile]
    zt, zb = max(zs), min(zs)
    for s in (1, -1):
        if top > 0:
            trim(bm, (0.0, y + s * hw, zt - top), (0.0, s, 1.0))
        if bottom > 0:
            trim(bm, (0.0, y + s * hw, zb + bottom), (0.0, s, -1.0))
    if bevel > 0:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, offset_type='OFFSET', segments=segs, profile=0.5,
                        affect='EDGES', clamp_overlap=True)
    return bm


def _along_x(x0, x1, section, y=0.0, z=0.0):
    """A closed prism along X from x0 to x1 on a polygon [(y, z), ...] in the YZ plane."""
    bm = bmesh.new()
    a = [bm.verts.new((x0, y + v, z + w)) for v, w in section]
    b = [bm.verts.new((x1, y + v, z + w)) for v, w in section]
    bm.faces.new(a)
    bm.faces.new(list(reversed(b)))
    n = len(section)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((a[i], b[i], b[j], a[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def _octagon(hy, hz, c):
    return [(hy, hz - c), (hy - c, hz), (-hy + c, hz), (-hy, hz - c), (-hy, -hz + c), (-hy + c, -hz), (hy - c, -hz),
            (hy, -hz + c)]


def _cyl(x0, x1, r, y=0.0, z=0.0, segs=24, r1=None):
    """A cylinder (or a cone to r1) along X from x0 to x1."""
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r,
                          radius2=r if r1 is None else r1, depth=x1 - x0)
    bmesh.ops.rotate(bm, cent=(0, 0, 0), matrix=Matrix.Rotation(math.pi / 2, 3, 'Y'), verts=bm.verts)
    bmesh.ops.translate(bm, vec=Vector(((x0 + x1) / 2, y, z)), verts=bm.verts)
    return bm


def _cyl_y(y0, y1, r, x, z, segs=20):
    """A cylinder along Y from y0 to y1."""
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r, radius2=r, depth=abs(y1 - y0))
    bmesh.ops.rotate(bm, cent=(0, 0, 0), matrix=Matrix.Rotation(-math.pi / 2, 3, 'X'), verts=bm.verts)
    bmesh.ops.translate(bm, vec=Vector((x, (y0 + y1) / 2, z)), verts=bm.verts)
    return bm


def _ell(c, r, segs=20, rings=10):
    """An ellipsoid of radii r round c, its poles on X (so its rings are round the lens's axis)."""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=1.0)
    bmesh.ops.rotate(bm, cent=(0, 0, 0), matrix=Matrix.Rotation(math.pi / 2, 3, 'Y'), verts=bm.verts)
    bmesh.ops.scale(bm, vec=Vector(r), verts=bm.verts)
    bmesh.ops.translate(bm, vec=Vector(c), verts=bm.verts)
    return bm


def _obox(c, u, w, lu, lv, lw, bevel=0.0):
    """A box centred at c (x, y, z): lu long along u (a direction in the XZ plane), lv across Y, lw along w (u's
    normal in the XZ plane)."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=Vector((lu, lv, lw)), verts=bm.verts)
    if bevel > 0:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, offset_type='OFFSET', segments=2, profile=0.5,
                        affect='EDGES', clamp_overlap=True)
    u, w = Vector(u).normalized(), Vector(w).normalized()
    rot = Matrix((u, Vector((0.0, 1.0, 0.0)), w)).transposed().to_4x4()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(Vector(c)) @ rot, verts=bm.verts)
    return bm


def receiver():
    """The squared rear (the socket) and the receiver's body, with their raised side panels."""
    rear = [(REAR, -1.1), (-4.05, -1.7), (-2.9, -1.7), (-2.9, 1.73), (-4.05, 1.73), (REAR, 1.22), (REAR, 0.94),
            (-4.52, 0.94), (-4.52, -0.62), (REAR, -0.62)]
    socket = _block(rear, 1.4, top=0.4, bottom=0.4, bevel=0.05)
    _tint(socket, STEEL)
    mouth = [(-4.42, -0.85), (-4.2, -0.85), (-3.92, -0.45), (-3.92, 0.2), (-4.22, 1.1), (-4.42, 1.1)]
    for cut in (_along_x(-5.2, -3.1, _octagon(1.08, 1.3, 0.42)),            # the opening the forearm enters
                merge(*(prism(mouth, 1.0, 0.0, y=s * 1.5) for s in (1, -1)),   # the side view's dark chevron mouth
                      box(-4.42, -4.15, 1.0, 2.0, 1.8))):  # and a slot over the top (the three-quarter and top views)
        subtract(socket, _tint(cut, DARK))                  # one at a time: overlapping cutters break the boolean
        cut.free()
    body = _tint(_block([(-2.95, -1.7), (0.75, -1.7), (0.75, 0.92), (-2.95, 0.92)], 1.4, top=0.1, bottom=0.25,
                        bevel=0.05), STEEL)
    out = [socket, body]
    panel = [(-4.137, 1.0), (-3.35, 1.04), (-2.66, 0.2), (-1.29, 0.2), (-0.54, -0.5), (-0.54, -1.25), (-2.1, -1.25),
             (-2.43, -0.67), (-4.02, -0.67), (-3.87, -0.45), (-3.87, 0.2)]    # its rear edge 0.05 ahead of the mouth
    band = [(-3.15, 0.84), (0.69, 0.84), (0.69, 0.26), (-2.65, 0.26)]
    for s in (1, -1):
        out.append(_tint(prism(panel, 0.12, 0.035, y=s * 1.44), STEEL))
        out.append(_tint(prism(band, 0.12, 0.035, y=s * 1.44), STEEL))
    return out


def cradle():
    """The cell cradle on the deck: five chamfered blocks (a plain one, three cells', the slanted cell's), the cells'
    amber through their windows."""
    hw, z0, zt = 0.85, 0.85, 2.23
    frames = merge(
        _block([(-2.93, z0), (-2.5, z0), (-2.5, zt), (-2.55, zt), (-2.93, 1.73)], hw, top=0.28, bevel=0.06),
        _block([(-2.44, z0), (-2.0, z0), (-2.0, zt), (-2.44, zt)], hw, top=0.28, bevel=0.06),
        _block([(-1.94, z0), (-1.44, z0), (-1.44, zt), (-1.94, zt)], hw, top=0.28, bevel=0.06),
        _block([(-1.38, z0), (-0.88, z0), (-0.88, zt), (-1.38, zt)], hw, top=0.28, bevel=0.06),
        _block([(-0.82, z0), (0.73, z0), (0.73, 1.36), (0.03, zt), (-0.82, zt)], hw, top=0.28, bevel=0.06))
    _tint(frames, STEEL)
    cells = [(-2.365, -2.075), (-1.835, -1.545), (-1.275, -0.985)]     # 0.29 su wide, as the side view
    cutters = []
    for x0, x1 in cells:              # a window in each side of the three cells' frames, shallow (seen from above)
        for s in (1, -1):
            cutters.append(box(x0 - 0.03, x1 + 0.03, 1.14, 1.9, 0.3, 0.04, y=s * 0.95))
    # the slanted cell: a window in the slope and down each side along it
    a, b = Vector((0.03, 0.0, zt)), Vector((0.73, 0.0, 1.36))
    u = (b - a).normalized()
    w = Vector((-u.z, 0.0, u.x))                            # the slope's outward normal (up and forward)
    if w.z < 0:
        w = -w
    mid = (a + b) / 2
    cutters.append(_obox(mid + w * 0.22, u, w, 0.92, 1.24, 0.56))
    for s in (1, -1):
        cutters.append(_obox(mid - w * 0.27 + Vector((0, s * 1.0, 0)), u, w, 0.9, 0.4, 0.42))
    cut = _tint(merge(*cutters), DARK)
    subtract(frames, cut)
    cut.free()
    lit = [box(x0, x1, 1.2, 1.84, 1.64, 0.06) for x0, x1 in cells]
    slant = _obox(mid - w * 0.255, u, w, 0.84, 1.64, 0.45, bevel=0.04)
    for s in (1, -1):                  # just under the block's top chamfer, which frames it
        trim(slant, (0.0, s * hw, zt - 0.28 - 0.08), (0.0, s, 1.0))
    lit.append(slant)
    core = [box((x0 + x1) / 2 - 0.075, (x0 + x1) / 2 + 0.075, 1.31, 1.73, 1.66, 0.0) for x0, x1 in cells]   # hot cores
    core.append(_obox(mid - w * 0.045, u, w, 0.5, 0.9, 0.05))                      # 0.01 proud of the amber
    bezel = []                        # the frames' lit rim round each upright window (the views' #c5741b)
    for x0, x1 in cells:
        for s in (1, -1):
            for cx, cz, lx, lz in (((x0 + x1) / 2, 1.115, x1 - x0 + 0.16, 0.05),
                                   ((x0 + x1) / 2, 1.925, x1 - x0 + 0.16, 0.05),
                                   (x0 - 0.055, 1.52, 0.05, 0.76), (x1 + 0.055, 1.52, 0.05, 0.76)):
                bezel.append(box(cx - lx / 2, cx + lx / 2, cz - lz / 2, cz + lz / 2, 0.01, 0.0, y=s * 0.852))
    base = box(-2.52, -0.78, z0, 2.0, 1.5, 0.0)   # a dark base inside the blocks: no daylight down their grooves
    return [frames, _tint(merge(*lit), AMBER), _tint(merge(*core), CORE), _tint(merge(*bezel), AMBER_DIM),
            _tint(base, DARK)]


def fins():
    """The core and the seven fins round it: four tall, then three lower toward the lens (the core stepped with
    them: the side view's gaps between the tall fins are shallower)."""
    out = [_tint(_block([(0.6, -1.42), (3.56, -1.42), (3.56, 1.2), (0.6, 1.2)], 0.8, bevel=0.08), DARK),
           _tint(_block([(3.5, -1.42), (5.6, -1.42), (5.6, 0.92), (3.5, 0.92)], 0.8, bevel=0.08), DARK)]
    for c in FINS_TALL:
        out.append(_tint(_block([(c - 0.28, -1.38), (c + 0.28, -1.38), (c + 0.28, 1.52), (c - 0.28, 1.52)], 1.25,
                                top=0.35, bottom=0.25, bevel=0.1), STEEL))
    for c in FINS_LOW:
        out.append(_tint(_block([(c - 0.24, -1.38), (c + 0.24, -1.38), (c + 0.24, 1.18), (c - 0.24, 1.18)], 1.2,
                                top=0.3, bottom=0.25, bevel=0.09), STEEL))
    return out


def front():
    """The plain block, the ring, the knurled collar, the lens housing and the lens."""
    out = [_tint(_block([(5.5, -1.46), (7.55, -1.46), (7.55, 0.8), (7.27, 1.05), (5.5, 1.05)], 1.25, top=0.5,
                        bottom=0.25, bevel=0.08), STEEL),
           _tint(_cyl(7.45, 7.82, 1.02, z=BZ, segs=28), STEEL),
           _tint(_cyl(7.8, 8.68, 1.13, z=BZ, segs=28), DARK)]
    for k in range(24):                                     # the knurl: square ridges round the collar
        r = box(7.86, 8.62, 1.08, 1.24, 0.2, 0.025)
        bmesh.ops.rotate(r, cent=(0, 0, 0), matrix=Matrix.Rotation(2 * math.pi * k / 24, 3, 'X'), verts=r.verts)
        bmesh.ops.translate(r, vec=Vector((0, 0, BZ)), verts=r.verts)
        out.append(_tint(r, STEEL))
    for x0 in (7.8, 8.6):
        out.append(_tint(_cyl(x0, x0 + 0.08, 1.2, z=BZ, segs=28), EDGE))
    out += [_tint(_cyl(8.68, 9.42, 1.08, z=BZ, segs=28), STEEL),
            _tint(_cyl(9.4, 9.62, 1.1, z=BZ, segs=28, r1=0.98), EDGE),           # the bright rim
            _tint(_cyl(9.5, 9.6, 0.92, z=BZ, segs=28), DARK),
            _tint(_cyl(9.55, 9.63, 0.86, z=BZ, segs=28), RED_DIM),              # the lens's darker red ring
            _lens(),                                                            # the lens, a little domed
            _tint(_ell((9.62, 0, BZ), (0.18, 0.34, 0.34), segs=16, rings=8), RED_HOT)]
    return out


def _lens():
    """The lens's dome, its middle (out to 0.56 from the axis) lighter, as painted."""
    bm = _ell((9.55, 0, BZ), (0.24, 0.76, 0.76), segs=28, rings=16)
    for f in bm.faces:
        c = f.calc_center_median()
        f.material_index = LENS_MID if math.hypot(c.y, c.z - BZ) < 0.56 else RED
    return bm


def underside():
    """The rail and its lug; a red tube along each side with its caps; the hose connectors (outer side)."""
    rail = [(-3.6, -1.46), (-3.6, -1.72), (-3.51, -1.81), (6.48, -1.81), (6.82, -2.07), (7.22, -2.07), (7.62, -1.46)]
    out = [_tint(prism(rail, 2.4, 0.08), STEEL)]
    for s in (1, -1):
        out.append(_tint(_cyl_y(s * 1.18, s * 1.27, 0.14, 7.0, -1.84, segs=12), EDGE))   # the lug's bolt
    for ty in (-TUBE_Y, TUBE_Y):                             # the outer tube and its mirror on the inner side
        out.append(_tint(_cyl(0.4, 6.45, 0.2, y=ty, z=TUBE_Z, segs=18), RED))
        for x0, x1 in ((-0.23, 0.48), (6.38, 7.1)):
            out.append(_tint(_cyl(x0, x1, 0.28, y=ty, z=TUBE_Z, segs=18), BRIGHT))
            out.append(_tint(_cyl(x0 + 0.12, x0 + 0.17, 0.295, y=ty, z=TUBE_Z, segs=18), EDGE))
    for (x, y, z), _ in HOSE_PORTS:                          # the connectors, out of the outer side
        out.append(_tint(_cyl_y(-1.1, -1.62, 0.42, x, z), STEEL))       # its base, sunk into the bottom chamfer
        out.append(_tint(_cyl_y(-1.6, y, 0.4, x, z), EDGE))            # the ring the hose (0.35) seats in
    return out


def _sharpen(bm, angle=21.0, small=4.0, ratio=5.0):
    """Smooth faces; sharp edges where the faces meet at more than `angle` degrees, or at more than `small` where one
    face is `ratio` times the other's area (a flat face meeting its bevel strip: flat faces stay flat, the bevels
    catch the light; cylinders, their faces alike, stay smooth)."""
    lim, low = math.radians(angle), math.radians(small)
    for f in bm.faces:
        f.smooth = True
    for e in bm.edges:
        if e.is_boundary or len(e.link_faces) != 2:
            e.smooth = False
            continue
        a = e.calc_face_angle(0.0)
        s0, s1 = sorted(f.calc_area() for f in e.link_faces)
        e.smooth = a < lim and not (a > low and s1 > ratio * s0)


def hose(U, name, pts, M, r=0.3, rib=0.05, pitch=0.24, segs=10):
    """A ribbed rubber hose along a smooth curve through `pts` (base su): one mesh, its radius rising and falling
    with the ribs."""
    path = [Vector(q) for q in geo._spline([Vector(q) for q in pts], 8)]
    acc = [0.0]
    for a, b in zip(path, path[1:]):
        acc.append(acc[-1] + (b - a).length)
    total, step = acc[-1], pitch / 4
    n = max(2, int(total / step) + 1)
    samples, j = [], 0
    for i in range(n):
        t = total * i / (n - 1)
        while j < len(path) - 2 and acc[j + 1] < t:
            j += 1
        f = (t - acc[j]) / max(1e-9, acc[j + 1] - acc[j])
        samples.append((path[j].lerp(path[j + 1], f), t))
    bm = bmesh.new()
    rings, nrm = [], None
    for i, (q, t) in enumerate(samples):
        tg = (samples[min(i + 1, n - 1)][0] - samples[max(i - 1, 0)][0]).normalized()
        if nrm is None:
            nrm = tg.orthogonal().normalized()
        nrm = (nrm - tg * nrm.dot(tg)).normalized()           # carried along the curve (no twist)
        bi = tg.cross(nrm)
        rr = r + rib * (0.5 + 0.5 * math.cos(2 * math.pi * t / pitch))
        rings.append([bm.verts.new(q + (nrm * math.cos(a) + bi * math.sin(a)) * rr)
                      for a in (2 * math.pi * k / segs for k in range(segs))])
    for r0, r1 in zip(rings, rings[1:]):
        for k in range(segs):
            bm.faces.new((r0[k], r0[(k + 1) % segs], r1[(k + 1) % segs], r1[k]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    o = mesh(U, name, bm, [M['rubber']], smooth=True)
    bm.free()
    return o


def laser(sk, M, frame=None, muzzle_point=True, hoses=True, hose_to=None, name='guard_laser'):
    """The laser placed by `frame` (a 4x4 matrix, base su: the laser's frame in the model's), on the skeleton `sk`'s
    units; returns its objects (not yet hung on a joint): the body, the hoses, the `muzzle` point. `hose_to`: for each
    hose, points in the model's frame (su) it runs on through after leaving its connector (to the pack); without it
    the hoses end in a short droop back and down, as painted."""
    U = sk.u
    frame = frame or Matrix.Identity(4)
    bm = merge(*receiver(), *cradle(), *fins(), *front(), *underside())
    bmesh.ops.dissolve_degenerate(bm, dist=1e-3, edges=bm.edges[:])   # the booleans' slivers (bevel steps are ~0.01)
    for f in bm.faces:                      # worn edges: the steel's bevel strips in a lighter steel
        if f.material_index == STEEL:
            a = f.calc_area()
            if a < WEAR_AREA or a / max(e.calc_length() for e in f.edges) < WEAR_WIDTH:
                f.material_index = WEAR
    bmesh.ops.transform(bm, matrix=frame, verts=bm.verts)
    _sharpen(bm)
    mats = [M['steel'], M['dark'], M['edge'], M['bright'], M['amber'], M['laser'], M['laser_dim'], M['laser_hot'],
            M['amber_dim'], M['guard_laser_cell_core'], M['guard_laser_lens_mid'], M['guard_laser_wear']]
    body = mesh(U, name, bm, mats, smooth=True)
    bm.free()
    out = [body]
    if hoses:
        for i, path in enumerate(HOSE_PATHS):
            if hose_to:          # its exit from the connector, then on through the given points (model's frame)
                pts = [frame @ Vector(q) for q in path[:3]] + [Vector(q) for q in hose_to[i]]
            else:
                pts = [frame @ Vector(q) for q in path]
            out.append(hose(U, f'{name}_hose{i}', pts, M))
    if muzzle_point:
        out.append(geo.empty('muzzle', U.p(frame @ Vector(MUZZLE))))
    return out


def build(sk, M, hoses=True, hose_to=None):
    """For the live runner: the laser in its own frame at the model's origin, on the skeleton's part."""
    objs = laser(sk, M, hoses=hoses, hose_to=hose_to)
    for o in objs:
        o.parent = sk.part
    return objs
