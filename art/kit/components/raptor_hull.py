"""The Raptor's hull (component): the GDO's light missile vehicle, a Humvee-like armoured patrol truck on four big
off-road wheels, the contract's part `hull` (artifacts/designer/design/factions/gdo/units/raptor.md: a WheeledVehicle,
Silhouette 96 x 52 su; "standard issue" licensed defence equipment, corporate and branded).

Look: the concept the user approved, RA7b (artifacts/art_director/previews/raptor/concept.jpg), and the views approved
on 2026-12-23 (previews/raptor/views.jpg; the paintings in scratch vehicles/views_raptor/paint/RAV1-C-truck_*.png).
A dark charcoal gunmetal body in two tones (the sides #302f2c, the faces looking up #42413c, so the roof, bonnet and
deck read as planes at 53 degrees), its chamfered edges a soft mid grey (#6c6c68, rough 0.7, little metal, so they
read without glinting): a low sloping bonnet, a boxy armoured cab
whose sides lean in, a dark-tinted windscreen and side windows, a riveted hatch on the roof, a light grey whip antenna (#8a8c90) with a pale tip on the
roof's left edge, a closed rear deck carrying the launcher's bolted ring on a darker plate (#2c2b28, x -41 to -15,
+-13 across, 0.3 proud: it stands in for the launcher's shadow, which the client's draw of two sprites can't cast). The player's colour (the faction's
`TeamColor`) on the bumpers, the angular flares over all four wheels and the lower sides, standing 4 su proud of the
body as a shelf whose top edge sweeps up from just ahead of the rear wheel to the bonnet's edge over the front wheels
(the front fenders), a light pinstripe along that edge; on each door a hexagonal riveted plate with small light
markings (`//`, `=` and `III`, mirrored side to side); two square headlights in thin rims in the blue at the front,
which rises to the bonnet's front edge, a dark slatted grille between them; red tail lights in riveted bezels at the back; four big tyres of plain dark
rubber with chunky rounded lugs, on grey rims.

Which views govern: the length and width from the design's 96 x 52 and the block-out (RA1, the views were painted over
it: vehicles/blockouts/vehicles.py `raptor(1)`), the heights and the places along the length from the side views
(RAV1-C-truck_left/right, scaled to 96 su long), the widths from the front and back views (scaled to 52 su over the
tyres). The side views govern the markings (on the doors only; the top views repeat them along the roof's edges) and
the lamps' height (the front view draws them 5 su lower). The wheels as painted (24.4 across; the block-out's 26 would
put the tyres' tops into the flares' painted band).

Front +X, the vehicle's left +Y, the origin at its centre on the ground; places in su (1 su = 1 native px at 64 px per
tile, the model at its true size: geo.Units(1.0)). For the asset's model.py: the part is named `hull` (`name=`), a
direct child of `Asset`, and the launcher (raptor_launcher.turret(..., name='turret')) another, its empty at
(-24, 0, 0); the blue is on the faction's `M['team']` (kit/gdo.py: geo.team_material(rough=0.35), `TeamColor`).

Measures (su): 97.0 long over the bumpers (x -48.6 to +48.4; 96 over the body), 52.3 wide over the tyres (52.0 over the
flares, 50 over the blue skin, 42 over the body); the cab's roof 44.0 (45.4 over the hatch), the rear deck 32.0, the
bonnet 33.6 at the windscreen to 30.8 at the nose; the antenna's tip 63.3; the body's sides upright to z 28.5, then
leaning in to +-17.8 at the roof (the front view's taper); the cab's back at x -10.8, the windscreen from (22.5, 33.6)
to (17.2, 43.0); the blue: a skin standing 4 su proud of the sides (to +-25.0: the top and front views' shelf) from z
15.2 to the sweep (22.6 at x -19.5, 26.4 at x 12, 31.4 at x 26, 30.0 at x 45.6: 0.6 to 2 below the bonnet's edge over
the front wheels), the flares 27.6 high, 32.8 long, their feet at 14.8, out to +-26.0; the front's blue from the bumper
to the bonnet's front edge (z 20.3 to 29.1), the lamps 7 x 4.4 in it in 0.4 su rims; the pinstripe (#b9b7b2) 1.1 down the skin's side and 0.3 across its top (a cap, not a band: a wider top dashed at 64); the bumpers z
14 to 20.5 (front, 47 wide) and 15 to 20 (back, 46 wide); wheels 24.4 across over the lugs,
10.4 wide, at x +-31.5, y +-21, axle 12.2; the launcher's ring (fixed, bolted to the deck: r 9.0, z 32.0 to 34.6) and
`turret_pivot` at (-24, 0, 32), 24 su ahead of the back of the body. With the launcher: 54.35 high at its top.

Departures: the cab's back is at x -10.8, 1.2 su further forward than painted, and the launcher's box 4.1 su further
back over its pedestal (raptor_launcher.py), so the box's corners clear the cab through the +-30 degree turn (BVH: at
least 0.8 su through +-30, 0.5 at the client's +-33.75). The front view's lower lamps and bumper (5 su lower) not followed (the side views govern). The blue rises over
the front wheels to the bonnet's edge (RA7b; the side views sweep it to the nose a little lower). The antenna stands on
the roof's left edge halfway along (base x +2), not at its rear corner: there the launcher's sprite, drawn over the
hull's, hid it at the facings from behind the truck's left (hull facings 9-16: 1459 px lost at 128 over the 32 facings
x 7 turret turns; 98 now, and no other hull part the launcher's sprite wrongly covers). The
launcher's bolted ring is the hull's (it doesn't turn; the client draws the turret over the hull, and the cab must hide
the ring's front from the facings that look over the bonnet). The left side's `//` leans forward like the right side's
(a true mirror; the left painting draws the same glyph, leaning back). The underside is plain (never seen at 53 degrees).

Objects (under the empty `raptor_hull`): `raptor_hull_body` (the dark body, the cab, the plates, hatch, rivets, glass
and the launcher's ring), `raptor_hull_livery` (the player's colour, the pinstripe and the markings),
`raptor_hull_ends` (lamps, grille, tail lights), `raptor_hull_chassis`, `raptor_hull_antenna`,
`raptor_hull_wheel_{fl,fr,rl,rr}` (each at its wheel's centre, to spin about its local +Y), and the empty
`turret_pivot`.
"""
import importlib.util
import math
import os
import sys

import bmesh
from mathutils import Matrix, Vector

from kit import geo
from kit.components.forms import merge


def _launcher():
    """The turret's module (raptor_launcher.py), beside this one in the repository or in the drafts' folders."""
    name = 'kit.components.raptor_launcher'
    here = os.path.dirname(os.path.abspath(__file__))
    path = os.path.join(here, 'raptor_launcher.py')
    if not os.path.exists(path):
        path = os.path.join(here, '..', 'raptor_launcher', 'raptor_launcher.py')
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


L = _launcher()
cyl, blk, lug, torus, disc_ring, bolts, dome, rivets, sprism, clip_z, obj = (
    L.cyl, L.blk, L.lug, L.torus, L.disc_ring, L.bolts, L.dome, L.rivets, L.sprism, L.clip_z, L.obj)
U = L.U

# -- measures (su) ----------------------------------------------------------------------------------------------------
WHEELS = {'fl': (31.5, 21.0), 'fr': (31.5, -21.0), 'rl': (-31.5, 21.0), 'rr': (-31.5, -21.0)}
AXLE_Z = 12.2
PIVOT = (-24.0, 0.0, 32.0)
CREASE = 28.5                  # the body's sides upright below, leaning in above
LEAN = 3.2 / 15.5              # su in per su up: +-21 at the crease to +-17.8 at the roof (44)
CAB_BACK = -10.8
RING_R, RING_Z = 9.0, (32.0, 34.6)


def hw(z):
    """The body's half width at height z."""
    return 21.0 - max(0.0, z - CREASE) * LEAN


# the body above the crease, in the side view: the rear deck, the cab and its windscreen, the bonnet
UPPER = [(-47.5, CREASE), (47.5, CREASE), (47.5, 29.4), (45.6, 30.8), (22.5, 33.6), (17.2, 43.0), (16.0, 44.0),
         (-9.8, 44.0), (CAB_BACK, 42.6), (CAB_BACK, 32.0), (-45.8, 32.0), (-47.5, 30.3)]


def arch(xc, lo, top=24.3, leg=13.3, shoulder=9.2, knee=19.0, extra=0.0):
    """The wheel opening at xc as a run of side-view points, from its rear foot over the wheel to its front foot."""
    return [(xc - leg - extra, lo), (xc - leg - extra, knee), (xc - shoulder - extra, top + extra),
            (xc + shoulder + extra, top + extra), (xc + leg + extra, knee), (xc + leg + extra, lo)]


XR, XF = WHEELS['rl'][0], WHEELS['fl'][0]
# the blue's top edge: the nose, the sweep down to its low point just ahead of the rear flare, the rear flare's top
SWEEP = [(47.7, 29.0), (45.6, 30.0), (26.0, 31.4), (12.0, 26.4), (-19.5, 22.6)]   # up to the bonnet's edge in front
PIN = 1.1
SKIN_LO = 15.2                 # the blue skin's bottom between the wheels (painted 15.6 right, 20.3 left)
SKIN = 25.0                    # the blue skin's outer face: 4 proud of the body's side (the top and front views' shelf)
FLARE = 26.0                   # the flares' outer face (the tyres stand out to 26.15)


# -- materials --------------------------------------------------------------------------------------------------------

def materials():
    """The hull's materials (cmp:raptor_hull_* in the live scene) and the launcher's (raptor_launcher.materials()).
    The blue is the faction's `team` (TeamColor), not here."""
    m = geo.material
    M = {
        'raptor_hull_body': m('raptor_hull_body', '#302f2c', rough=0.5, metal=0.25),     # dark charcoal gunmetal: sides
        'raptor_hull_top': m('raptor_hull_top', '#42413c', rough=0.5, metal=0.25),       # its tops a step lighter
        'raptor_hull_edge': m('raptor_hull_edge', '#6c6c68', rough=0.7, metal=0.1),      # its chamfers (diffuse: no glints)
        'raptor_hull_well': m('raptor_hull_well', '#2c2b28', rough=0.6, metal=0.2),      # the deck round the ring
        'raptor_hull_whip': m('raptor_hull_whip', '#8a8c90', rough=0.5, metal=0.2),      # the antenna
        'raptor_hull_chassis': m('raptor_hull_chassis', '#242528', rough=0.6, metal=0.25),
        'raptor_hull_pin': m('raptor_hull_pin', '#b9b7b2', rough=0.45),                    # the pinstripe
        'raptor_hull_mark': m('raptor_hull_mark', '#c3c6ca', rough=0.45),                  # the door markings
        'raptor_hull_glass': m('raptor_hull_glass', '#1b242c', rough=0.12, metal=0.3),    # dark-tinted
        'raptor_hull_tyre': m('raptor_hull_tyre', '#4a463c', rough=0.92),                  # one plain dark rubber
        'raptor_hull_rim': m('raptor_hull_rim', '#80827f', rough=0.4, metal=0.5),
        'raptor_hull_hub': m('raptor_hull_hub', '#3e3f42', rough=0.45, metal=0.45),
        'raptor_hull_lamp': geo.light_material('raptor_hull_lamp', '#f3ead2'),
        'raptor_hull_tail': geo.light_material('raptor_hull_tail', '#c8321e'),
        'raptor_hull_grille': m('raptor_hull_grille', '#151618', rough=0.7),
    }
    M.update(L.materials())
    return M


SLOTS = ('raptor_hull_body', 'raptor_hull_edge', 'raptor_hull_chassis', 'team', 'raptor_hull_pin', 'raptor_hull_mark',
         'raptor_hull_glass', 'raptor_hull_tyre', 'raptor_hull_rim', 'raptor_hull_hub', 'raptor_hull_lamp',
         'raptor_hull_tail', 'raptor_hull_grille', 'raptor_hull_top', 'raptor_hull_well',
         'raptor_hull_whip')        # team: the faction's TeamColor
(BODY, EDGE, CHASSIS, TEAM, PINS, MARK, GLASS, TYRE, RIM, HUB, LAMP, TAIL, GRILLE, TOP, WELL, WHIP) = range(len(SLOTS))
WELL_XY = ((-41.0, -15.0), 13.0)       # the dark deck plate under the launcher's sweep: x range, half width


def V(x, y, z):
    return Vector((x, y, z))


# -- plates on the body's sides ---------------------------------------------------------------------------------------

def side_plate(poly, side, t, s, lift=0.0, bevel=0.0, edge=None):
    """A plate on the body's side (y = side * hw(z)) over the side-view polygon `poly` [(x, z), ...], `t` thick and
    standing `lift` off the side; cut at the crease so each piece lies flat on its own plane."""
    out = []
    for lo, hi in ((-1e3, CREASE), (CREASE, 1e3)):
        p = clip_z(poly, lo, hi)
        if len(p) < 3:
            continue
        bm = bmesh.new()
        a = [bm.verts.new((x, side * (hw(z) + lift - 0.05), z)) for x, z in p]
        b = [bm.verts.new((x, side * (hw(z) + lift + t), z)) for x, z in p]
        n = len(p)
        bm.faces.new(a)
        bm.faces.new(list(reversed(b)))
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((a[i], a[j], b[j], b[i]))
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        for f in bm.faces:
            f.material_index, f.smooth = s, False
        if bevel > 0:
            top = [e for e in bm.edges if all(v in b for v in e.verts)]
            res = bmesh.ops.bevel(bm, geom=top, offset=bevel, offset_type='OFFSET', segments=1, profile=0.5,
                                  affect='EDGES', clamp_overlap=True)
            for f in res['faces']:
                f.material_index = s if edge is None else edge
        out.append(bm)
    return merge(*out)


def on_side(x, z, side, lift):
    """A point on the body's side, `lift` off it."""
    return V(x, side * (hw(z) + lift), z)


def side_normal(z, side):
    if z <= CREASE:
        return V(0, side, 0)
    return V(0, side, LEAN).normalized()


def plane_plate(A, e, n, t0, t1, half, t, s, bevel=0.0, edge=None):
    """A plate on a plane through the side-view point A (x, z) running along e (x, z) with outward normal n (x, z):
    from t0 to t1 along e, |y| <= half(t), `t` thick; bevelled on its top edges."""
    A, e, n = V(A[0], 0, A[1]), V(e[0], 0, e[1]).normalized(), V(n[0], 0, n[1]).normalized()
    bm = bmesh.new()
    rows = []
    for k, off in enumerate((-0.05, t)):
        rows.append([bm.verts.new(A + e * tt + V(0, sy * half(tt), 0) + n * off)
                     for tt, sy in ((t0, -1), (t1, -1), (t1, 1), (t0, 1))])
    lo, hi = rows
    bm.faces.new(lo)
    bm.faces.new(list(reversed(hi)))
    for i in range(4):
        j = (i + 1) % 4
        bm.faces.new((lo[i], lo[j], hi[j], hi[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index, f.smooth = s, False
    if bevel > 0:
        top = [e_ for e_ in bm.edges if all(v in hi for v in e_.verts)]
        res = bmesh.ops.bevel(bm, geom=top, offset=bevel, offset_type='OFFSET', segments=1, profile=0.5,
                              affect='EDGES', clamp_overlap=True)
        for f in res['faces']:
            f.material_index = s if edge is None else edge
    return bm


def lathe(profile, c, slots, segs=40):
    """A solid of revolution round the vertical through c: profile [(r, z), ...] from the axis out and back to it,
    each segment in its slot (`slots`, one per segment); flat."""
    bm = bmesh.new()
    rings = []
    for r, z in profile:
        if r < 1e-6:
            rings.append([bm.verts.new((c[0], c[1], z))])
        else:
            rings.append([bm.verts.new((c[0] + r * math.cos(2 * math.pi * i / segs),
                                        c[1] + r * math.sin(2 * math.pi * i / segs), z)) for i in range(segs)])
    for (r0, r1), s in zip(zip(rings, rings[1:]), slots):
        for i in range(segs):
            k = (i + 1) % segs
            if len(r0) == 1:
                f = bm.faces.new((r0[0], r1[i], r1[k]))
            elif len(r1) == 1:
                f = bm.faces.new((r0[i], r0[k], r1[0]))
            else:
                f = bm.faces.new((r0[i], r0[k], r1[k], r1[i]))
            f.material_index, f.smooth = s, False
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


# -- the parts --------------------------------------------------------------------------------------------------------

def body():
    """The dark body: above the crease the deck, cab and bonnet (chamfers lighter); below it the sides with the wheel
    openings; the door plates, the side windows and the windscreen, the bonnet's panel, the roof's hatch, the rear
    panel, the deck's two plates, rivets; the launcher's fixed, bolted ring on the deck."""
    b = [sprism(UPPER, BODY, hw=hw, bevel=0.55, edge=EDGE,
                skip=lambda e: all(abs(v.co.z - CREASE) < 1e-4 for v in e.verts))]
    lower = [(-47.5, 14.5)] + arch(XR, 14.5) + arch(XF, 14.5) + [(47.5, 14.5), (47.5, CREASE), (-47.5, CREASE)]
    for s in (1, -1):
        b.append(sprism(lower, BODY, y=(15.0, 21.0) if s > 0 else (-21.0, -15.0)))
    door = [(-10.2, 29.0), (-8.0, 26.8), (8.8, 26.8), (11.0, 29.0), (11.0, 40.4), (8.8, 42.6), (-8.0, 42.6),
            (-10.2, 40.4)]
    win = [(12.0, 34.2), (20.6, 34.2), (16.4, 42.0), (12.0, 42.0)]
    for s in (1, -1):
        b.append(side_plate(door, s, 0.4, BODY, bevel=0.18, edge=EDGE))
        pts = [on_side(x, z, s, 0.4) for x, z in ((-8.5, 28.7), (9.3, 28.7), (-8.5, 40.7), (9.3, 40.7),
                                                   (-8.9, 34.7), (9.7, 34.7))]
        b.append(merge(*[dome(p, side_normal(p.z, s), 0.45, 0.3, BODY, segs=10, rings=3) for p in pts]))
        b.append(side_plate(win, s, 0.12, GLASS))
    # the windscreen, in its frame
    A, Bw = (22.5, 33.6), (17.2, 43.0)
    e = (Bw[0] - A[0], Bw[1] - A[1])
    Lw = math.hypot(*e)
    n = (e[1], -e[0])
    b.append(plane_plate(A, e, n, 0.9, Lw - 0.9, lambda t: hw(A[1] + e[1] * t / Lw) - 1.6, 0.12, GLASS))
    # the bonnet's panel, riveted at its corners
    A, Bh = (22.5, 33.6), (45.6, 30.8)
    e = (Bh[0] - A[0], Bh[1] - A[1])
    n = (-e[1], e[0])
    b.append(plane_plate(A, e, n, 2.6, 20.6, lambda t: 13.4, 0.35, BODY, bevel=0.12, edge=EDGE))
    eh, nh = V(e[0], 0, e[1]).normalized(), V(n[0], 0, n[1]).normalized()
    b.append(merge(*[dome(V(A[0], 0, A[1]) + eh * t + V(0, y, 0) + nh * 0.35, nh, 0.45, 0.3, BODY, segs=10, rings=3)
                     for t in (3.8, 19.4) for y in (12.2, -12.2)]))
    # the roof: the hatch with a bolt in each corner, rivets at the roof's corners (the antenna's base takes one)
    b.append(blk((0.2, 0, 44.7), (9.8, 13.6, 1.4), BODY, bevel=0.35, edge=EDGE))
    b.append(rivets([(x, y, 45.4) for x in (-3.4, 3.8) for y in (5.2, -5.2)], (0, 0, 1), BODY, r=0.4, depth=0.25))
    b.append(rivets([(14.0, 15.4, 44), (14.0, -15.4, 44), (-8.0, 15.4, 44), (-8.0, -15.4, 44)], (0, 0, 1), BODY))
    # the deck: two small plates at its back corners, rivets near its corners
    for s in (1, -1):
        b.append(blk((-43.4, s * 13.5, 32.3), (2.6, 5.0, 0.6), BODY, bevel=0.15, edge=EDGE))
    b.append(rivets([(x, y, 32.0) for x in (-45.0, -13.6) for y in (18.6, -18.6)], (0, 0, 1), BODY))
    # the back: a riveted panel above the tail lights
    b.append(blk((-47.68, 0, 27.2), (0.36, 37.0, 4.6), BODY, bevel=0.14, edge=EDGE))
    b.append(rivets([(-47.86, y, z) for y in (17.2, -17.2) for z in (25.6, 28.8)], (-1, 0, 0), BODY, r=0.4,
                    depth=0.25))
    # the launcher's ring: a bolted flange (its top edge lighter) and the bearing race the pedestal turns on
    px, py, _ = PIVOT
    b.append(lathe([(0.0, RING_Z[0]), (RING_R, RING_Z[0]), (RING_R, 33.3), (RING_R - 0.5, 33.8), (6.4, 33.8),
                    (6.4, RING_Z[1]), (0.0, RING_Z[1])], (px, py), (BODY, BODY, EDGE, BODY, BODY, BODY)))
    b.append(bolts((px, py, 33.8), (0, 0, 1), 7.6, 12, 0.5, 0.45, BODY, start=15))
    # the dark plate on the deck round the ring: the launcher's shadow in the client's draw (it draws the parts apart)
    (wx0, wx1), wy = WELL_XY
    b.append(blk(((wx0 + wx1) / 2, 0, 32.1), (wx1 - wx0, 2 * wy, 0.3), WELL, bevel=0.1))
    bm = merge(*b)
    bm.normal_update()
    for f in bm.faces:              # two tones: the tops (bonnet, roof, deck) a step lighter than the sides
        if f.material_index == BODY and f.normal.z > 0.6:
            f.material_index = TOP
    return bm


def livery():
    """The player's colour: each side's lower skin with the sweep on its top edge, the four flares, the bumpers and
    the blue round the headlights; the pinstripe along the sweep; the door markings (mirrored)."""
    b = []
    # the skin's ends 0.2 short of the flares' (coplanar faces render black in Cycles)
    top = list(SWEEP) + [(-23.0, 27.3), (-41.5, 27.3), (-45.2, 25.8), (-47.7, 21.5)]
    skin = [(-47.7, SKIN_LO)] + arch(XR, SKIN_LO, top=24.4) + arch(XF, SKIN_LO, top=24.4) + [(47.7, SKIN_LO)] + top
    # the pinstripe caps the skin's top outer edge: a light line along the sweep from the side, a narrow one at the
    # blue ledge's outer edge from above
    pin = [(x, z + 0.1) for x, z in SWEEP] + [(x, z - PIN) for x, z in SWEEP[::-1]]
    pin[len(SWEEP)] = (SWEEP[-1][0] + 1.6, SWEEP[-1][1] - 0.6)
    for s in (1, -1):
        y = (19.0, SKIN) if s > 0 else (-SKIN, -19.0)
        b.append(sprism(skin, TEAM, y=y, bevel=0.25))
        b.append(sprism(pin, PINS, y=(SKIN - 0.3, SKIN + 0.06) if s > 0 else (-SKIN - 0.06, -SKIN + 0.3)))
        for xc in (XR, XF):
            flare = [(xc - 16.4, 14.8), (xc - 16.4, 20.2), (xc - 11.6, 27.6), (xc + 11.6, 27.6), (xc + 16.4, 20.2),
                     (xc + 16.4, 14.8)] + arch(xc, 14.8, top=24.4)[::-1]
            b.append(sprism(flare, TEAM, y=(20.9, FLARE) if s > 0 else (-FLARE, -20.9), bevel=0.5))
        # the front's blue round the lamps, from the bumper to the bonnet's front edge and out to the skin
        b.append(blk((47.75, s * (10.4 + SKIN) / 2, 24.7), (0.5, SKIN - 10.4, 8.8), TEAM, bevel=0.2))
        # the markings on the door plate: // (leaning forward), = and III
        marks = [[(-6.9, 36.4), (-5.1, 36.4), (-3.6, 38.6), (-5.4, 38.6)],
                 [(-3.9, 36.4), (-2.1, 36.4), (-0.6, 38.6), (-2.4, 38.6)],
                 [(2.6, 36.4), (8.4, 36.4), (8.4, 37.1), (2.6, 37.1)],
                 [(2.6, 37.9), (8.4, 37.9), (8.4, 38.6), (2.6, 38.6)]]
        marks += [[(x, 28.7), (x + 1.0, 28.7), (x + 1.4, 30.7), (x + 0.4, 30.7)] for x in (3.9, 5.6, 7.3)]
        for mk in marks:
            b.append(side_plate(mk, s, 0.1, MARK, lift=0.43))
    b.append(blk((46.5, 0, 17.25), (3.8, 47.0, 6.5), TEAM, bevel=0.7))       # the front bumper
    b.append(blk((-47.0, 0, 17.5), (2.8, 46.0, 5.0), TEAM, bevel=0.6))       # the rear bumper
    return merge(*b)


def ends():
    """The front: the grille (a dark frame, four slats) and the two headlights in their bezels; the back: the two
    red tail lights in riveted bezels."""
    b = [blk((47.62, 0, 24.5), (0.45, 20.8, 8.0), GRILLE)]
    for z in (21.9, 23.5, 25.1, 26.7):
        b.append(blk((47.95, 0, z), (0.5, 19.0, 0.7), CHASSIS, bevel=0.12))
    b.append(blk((47.95, 0, 28.0), (0.5, 20.6, 0.9), CHASSIS, bevel=0.15))
    for s in (1, -1):
        b.append(blk((48.1, s * 16.4, 24.0), (0.4, 7.8, 5.2), CHASSIS, bevel=0.12))      # a thin rim
        b.append(blk((48.32, s * 16.4, 24.0), (0.1, 7.0, 4.4), LAMP))
        b.append(blk((-47.75, s * 16.4, 22.4), (0.5, 5.6, 3.6), CHASSIS, bevel=0.2))
        b.append(blk((-48.02, s * 16.4, 22.4), (0.1, 3.8, 1.9), TAIL))
        b.append(rivets([(-48.0, s * 16.4 + dy, z) for dy in (2.2, -2.2) for z in (21.1, 23.7)], (-1, 0, 0), CHASSIS,
                        r=0.35, depth=0.2))
    return merge(*b)


def chassis():
    """The dark core between the wheels (the wheel wells' inner walls, the belly, the front and back under the
    bumpers) and the hub carriers."""
    b = [blk((0, 0, (8.0 + CREASE) / 2), (95.0, 30.4, CREASE - 8.0), CHASSIS, bevel=0.6)]
    for x, _ in (WHEELS['fl'], WHEELS['rl']):
        for s in (1, -1):
            b.append(cyl((x, s * 14.0, AXLE_Z), (x, s * 16.4, AXLE_Z), 2.4, CHASSIS, segs=16))
    return merge(*b)


def antenna():
    """The whip antenna on the roof's left edge, halfway along it, on a round base, leaning back, a ball at its tip
    (painted at the rear corner: there the launcher's sprite, drawn over the hull's, hides it at the facings that look
    from behind the truck's left)."""
    a, t = V(2.0, 15.6, 45.0), V(-2.8, 15.6, 62.8)
    return merge(cyl((2.0, 15.6, 43.8), (2.0, 15.6, 45.0), 1.0, CHASSIS, segs=12),
                 cyl(a, t, 0.65, WHIP, segs=8, r2=0.5),
                 dome(t - (t - a).normalized() * 0.1, t - a, 0.62, 0.6, MARK, segs=8, rings=3))


def wheel(s):
    """One wheel in its own frame (the axle +Y, outward on side s): the tyre's carcass and two staggered rows of
    chunky rounded lugs, each row's lug stepping down over its shoulder, all one plain dark rubber; the rim: a light
    lip, a darker dished disc, the hub and six nuts."""
    half = [(6.0, 4.6), (7.8, 4.95), (9.6, 5.0), (10.7, 4.6), (11.2, 3.7), (11.4, 2.0), (11.4, 0.0)]
    prof = half + [(rho, -a) for rho, a in reversed(half[:-1])]
    bm = bmesh.new()
    segs = 48
    rings = [[bm.verts.new((rho * math.cos(2 * math.pi * i / segs), a, rho * math.sin(2 * math.pi * i / segs)))
              for i in range(segs)] for rho, a in prof]
    for r0, r1 in zip(rings, rings[1:]):
        for i in range(segs):
            k = (i + 1) % segs
            f = bm.faces.new((r0[i], r0[k], r1[k], r1[i]))
            f.material_index, f.smooth = TYRE, True
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    b = [bm]
    n = 18
    for row in (1, -1):
        for k in range(n):
            th = 2 * math.pi * (k + (0.5 if row < 0 else 0.0)) / n
            rad, tan = V(math.cos(th), 0, math.sin(th)), V(-math.sin(th), 0, math.cos(th))
            R = Matrix((V(0, 1, 0), tan, rad)).transposed()      # local x across, y along the tread, z out
            Rv = R @ Matrix.Rotation(math.radians(row * 6), 3, 'Z')
            b.append(lug(rad * 11.4 + V(0, row * 2.2, 0), Rv, 4.0, 2.9, 0.8, TYRE, rc=0.9, ch=0.22, crown=0.1))
            Rs = R @ Matrix.Rotation(math.radians(row * 41), 3, 'Y')    # square to the shoulder
            b.append(lug(rad * 10.95 + V(0, row * 4.1, 0), Rs, 1.9, 2.6, 0.7, TYRE, rc=0.8, ch=0.2, crown=0.08))
    b.append(cyl(V(0, -4.6, 0), V(0, 4.2, 0), 5.9, HUB, segs=36, caps=False))          # the rim's barrel
    b.append(torus(V(0, 4.25, 0), V(0, 1, 0), 5.75, 0.5, RIM, segs=36, tsegs=6))       # its light lip
    b.append(cyl(V(0, 3.3, 0), V(0, 3.7, 0), 5.8, HUB, segs=36))                       # the dished disc
    b.append(cyl(V(0, 3.7, 0), V(0, 4.3, 0), 2.6, RIM, segs=20))                       # the hub
    b.append(cyl(V(0, 4.3, 0), V(0, 4.9, 0), 1.3, HUB, segs=16, r2=1.0))               # its cap
    b.append(bolts(V(0, 4.3, 0), V(0, 1, 0), 1.95, 6, 0.36, 0.4, HUB))
    bm = merge(*b)
    if s < 0:
        bmesh.ops.scale(bm, vec=(1, -1, 1), verts=bm.verts)
        bmesh.ops.reverse_faces(bm, faces=bm.faces)
    return bm


def hull(M, parent=None, name='raptor_hull'):
    """The hull's objects under an empty `name` (the contract's part); returns (the empty, the turret_pivot empty)."""
    root = geo.empty(name)
    root.parent = parent
    mats = [M[k] for k in SLOTS]
    for part, fn in (('body', body), ('livery', livery), ('ends', ends), ('chassis', chassis),
                     ('antenna', antenna)):
        obj(f'{name}_{part}', fn(), mats, root)
    for key, (xw, yw) in WHEELS.items():
        o = obj(f'{name}_wheel_{key}', wheel(1 if yw > 0 else -1), mats, root)
        o.location = U.p(xw, yw, AXLE_Z)
    pivot = geo.empty('turret_pivot', U.p(PIVOT), parent=root)
    return root, pivot


def build(sk, M, turret=None):
    """For the live runner: the hull at the model's origin; with `turret` (degrees) the launcher too, turned that
    much about the vertical through the pivot (the assembly: live.show('raptor_hull', tag='raptor_assembly', ...))."""
    root, pivot = hull(M, parent=sk.part)
    if turret is not None:
        at = geo.empty('raptor_turret_at', U.p(PIVOT[0], PIVOT[1], 0.0), parent=sk.part)
        at.rotation_euler = (0.0, 0.0, math.radians(turret))
        L.turret(M, parent=at)
    return root
