"""The Syndicate Agent's pickaxe (component): its work tool, carried on the right shoulder (S6-C-AG32).

Look: the views the user approved on 2026-12-18 (scratch views/agent/pickaxe_final/): the painting's crop, side,
three-quarter, other side, top, head end and butt end. The side and three-quarter views govern (the user's notes at
approval): no spike on top of the head (the top view draws one: wrong), the amber windows in the SIDES of the hub,
the butt-end view is tilted; and at review, 2026-12-22, "Pick axe should have that yellow light in the front view as
well": a third window in the hub's end, as the head-end view draws it. A double-ended pick: a straight haft of
dark steel with a worn cap at its butt and a worn ring where it enters the head; the head a squared hub (the motor),
chamfered all round: a central block with a stadium-shaped window in each side, an amber cell glowing in it along
the haft's line (a pill with rounded ends); a squared socket block toward the haft, a raised squared boss on its
end with the third window in its face, its cell lying across, and a chamfered sleeve above and below from which the
two points rise; the points long and symmetric, in a crescent bending toward the grip, a ridge along the outer, convex
edge, the inner face flat, tapering to sharp tips.
Materials (judged in the stage light, art/stage.toml, reduced to native as the contract does): the hub the faction's
`frame` (the component's copy, brushed), its chamfers a worn steel (#6a665f: the views' worn edges); the points
painted as the views draw them, each side's flat dark polished steel, a narrow matte bright crease down the face where
it meets the outer bevel, the bevels lighter, the outer edge bright; the window's floor `dark` (the shadow round the
cell), its walls and bevelled mouth `amber_dim` (lit by the cell: the painted lit rim); the cell a glow hottest along
its top (#ffd77a), `amber` below, its tips `amber_dim`; the haft (#403e3b, darker than `frame`, as the views draw it)
and its cap and ring the component's own, brushed (`materials()`, below).
The window at the game's size (the Art Director, 2026-12-18, after the review): the views' window (0.72 x 0.44, its
cell 0.70 x 0.33) leaves under a third of a native pixel lit and no amber pixel in most facings; it is drawn
0.82 x 0.56 (WIN_L, WIN_H), its cell a pill 0.74 x 0.36 (the views' aspect, about 2) standing 0.07 proud of the face,
for an amber pixel in more facings (a departure like the haft's: the painting governs how it reads on the figure).
The end's window (the user, 2026-12-22) is the same window and cell, lying across: the head-end view's (0.78 x 0.51,
its cell about 0.65 x 0.31) is a little larger than the sides', but the boss's face leaves no room for the sides'
enlargement (0.89 x 0.65), so it keeps their 0.82 x 0.56; the boss's face is widened to the head-end view's 0.92
across (BOSS_FACE; 0.66 before) to hold it clear of the chamfers, its height the side view's 0.72.

The rule (the Art Director, 2026-12-18): the painting governs the pick's size and proportions on the figure, the views
its shape. Its crop (crop.png): a thick haft, about a finger's width; the head's span tip to tip about 1/1.3 of the
haft's length from the hub to the butt; the fist near the butt. Scale: the earlier kit's pick (kit/syndicate.py
`pick`, fitted to the figure in the painting) is the anchor: 11.24 su from the hub's centre (PICK_HUB) to the butt's
end. On side.png that is 1245 px, so 110.8 px per su; every shape is taken from the side view at that scale (widths
across from the head-end and butt-end views, which agree to 0.05 su): the haft 12.05 su to the head's end, the ring
0.32 long (0.38 here, not scaled, 0.36 of it showing), the cap 0.74; the head (hub 1.8 long, 1.6 wide, 1.7 high with
its sleeves; each point 3.5 su from the axis to its tip, 1.0 su wide at its sleeve and 0.8 thick, its tip 0.9 su
nearer the grip than the hub's centre) is then drawn HUB_SCALE (1.25) times that, whole and uniformly about the hub's
centre, for the painting's head: the span tip to tip 8.83 su, 1/1.27 of the haft's 11.24 (the views' 7.06 is 1/1.59);
the whole pick 12.25 su long.
The haft 1.0 su across (HAFT_R; the views 0.6 at this scale), as thick as the painting's and the thinnest that stays
one piece at native size (contract: 1 native px = 1 su, hard alpha): checked at the idle's slope from all 16 game
facings (53.13 deg, its 1/sin pixel aspect) at 20 sub-pixel offsets each (psion_glaive's game_reduce method), 0.9 su
breaks in one facing; the cap and the ring keep the views' margin over it (0.2 su across). HAFT_R = 0.30 and
HUB_SCALE = 1.0 give the views' proportions exactly.
At native size the points are about a pixel across: the head reads as a knot of 4-6 px with a warm pixel in most
facings and the points as a pixel or two of lighter steel across the haft's line (at one offset of 20 in two
facings the upper tip's last pixel stands apart; points 40% thicker toward the tip mend only one of them).
For the assembly: keep the head's plane upright (rolled 0 deg about the haft, the upper point as near the world's up
as the haft allows). Rolled 10 deg either way, the upper tip's last pixel stands apart at 157.5 and 225 deg (the Fable
review); upright, the pick is one piece in all 16 facings at all 16 offsets.

The light strip (the user, 2026-12-23: P2, "P2 I think", after "Maybe pickaxe can also have its lights a little
brighter or another light alongside the handle"; the variants on the Agent at the 40-degree grip, scratch
agent_unit/pick_lights.jpg): not in the approved views, an addition of the user's for telling the Agent's weapon apart
at game size. An amber strip set into the haft on both faces toward +-Y (the windows' sides), from 0.25 su below the
head's ring (x 9.37) for half the haft's length (STRIP_LEN of the cap's end to the socket: 4.64 su) toward the grip,
its lower end at x 4.73. Its place assumes agent_unit's `grip` hold (GRIP = 40 there: the fist's middle 2.0 su from
the butt, the strip's end 2.7 su above it), not this module's GRIP (3.8, the shoulder hold's: the fist would cover the
strip's end): the strip at least 1.397 su from the glove (run frame 5; its channel 1.30), the holster 1.7.
P2 (STRIP_FORM 'P2'): the strip 0.36 su across the face, its ends rounded over half that, standing
0.03 su proud of the haft, in a dark channel (`dark`) 0.10 su wider on every side, 0.01 proud. 'P2 wide' (STRIP_FORM 'P2 wide', the default; the Opus
review, 2026-12-23): 0.36 su is under the 0.5 su floor (0.72 px in the 128 set), and where the
haft lies diagonally the strip's amber breaks at 128 into 2-4 dashes that change from one run frame to the next
(facing 2; at 1440p and 4K); P2 wide makes it 0.50 across, its border 0.07, the same length, place and glow: fewer
dashes (facing 2, frames 1-9: 1 4 1 1 1 3 1 1 2 pieces at 128, P2 wide 1 3 1 1 1 2 1 1 1) and more amber.
Its glow the cells' (`agent_pickaxe_strip`: the cell's material, its own copy, at the same strength, STRIP_GLOW 1.0);
the cells stay as approved.
At the game's size (the render tool's projection, the 64 set the mean of 16 sub-pixel offsets) P2 adds 19.3 amber
pixels over the 16 facings in the idle and 22.8 in run frame 3 (P2 wide 28.0 and 33.0; the 128 set 74 and 86, P2
wide 95 and 106). At 64 it reads as a short line only in facings 0-1 and 14-15, as 1-3 specks in 2-3 and 6-8, and
not at all where it is edge-on or behind him (4-5, 9-12); in facings 13-15 it joins the hub's side cell in one amber
run. Between neighbouring facings it fades; between run frames it pops: behind his legs in facings 6-12 it shows in
some frames and not others (facing 9: two frames on, two off, twice a stride), real occlusion, and the dashes above
move. One piece at 64 as before.

The pick's own frame: origin at the butt's end on the haft's axis, +X along the haft toward the head, +Z the side the
upper point rises toward, +Y = Z x X (the head's left side, looking along the haft); base su (the Syndicate's, scale
1.0). GRIP is where the right fist closes round the haft (near the butt, as painted), HUB the hub's centre (the kit's
PICK_HUB), TIP_UP and TIP_DOWN the points' tips: (10.13, 0, +-4.41).
"""
import math

import bmesh
from mathutils import Matrix, Vector

from kit import geo
from kit.components.forms import merge, subtract

HAFT_R = 0.50                     # the views: 0.30 (see above)
CAP_R, RING_R = HAFT_R + 0.10, HAFT_R + 0.11
HUB_SCALE = 1.25                  # the views: 1.0
HAFT_STEEL = ('#403e3b', 0.5, 0.6)       # materials(): the haft's dark steel (colour, roughness, metallic)
CAP_STEEL = ('#77736b', 0.45, 0.6)       # its cap's and ring's worn steel
POINT_DARK_STEEL = ('#4d4b48', 0.28, 0.75)  # the points' flat inner facets: dark polished steel
POINT_STEEL = ('#8a857b', 0.30, 0.70)       # their bevels
RIDGE_STEEL = ('#d8d3c7', 0.45, 0.30)       # their crease and outer edge: matte, so it stays bright in every facing
HUB_EDGE_STEEL = ('#6a665f', 0.40, 0.60)    # the hub's chamfers: worn steel (no lighter: it lifts the hub at native)
HUB_STEEL = ('#5c5a56', 0.50, 0.40)         # the hub's faces: the faction's `frame` (kit/syndicate.py), copied to
                                            # carry the wear (`_worn`, unstretched)
POINT_AT, POINT_CW = 0.46, 0.06             # the points' crease: its distance from the outer edge and its half
                                            # width, shares of the point's width (the views: 0.46-0.55 from the inner
                                            # edge)
WEAR = dict(scale=260.0, lift=2.2)          # the haft's, cap's and ring's brushed wear (`_worn`)
CELL_HOT, CELL_AMBER, CELL_DIM = '#ffd77a', '#ffa424', '#c06a12'    # the cell's core, body (`amber`), outline

# the windows and their cells, the views' scale (the views: in the sides a window 0.72 x 0.44, the cell 0.70 x 0.33;
# in the end 0.78 x 0.51, the cell about 0.65 x 0.31); all three alike
WIN_H, WIN_L, WIN_RIM = 0.28, 0.41, 0.03       # the window's half height and half length at the face, its mouth's
                                               # bevel (the lit rim)
CELL_L, CELL_RY, CELL_RZ, CELL_Y = 0.37, 0.25, 0.18, 0.62   # the cell's half length, its half depth and half height
                                               # (a pill 0.74 x 0.36), its axis's distance from the hub's middle (the
                                               # window's floor; 0.07 proud of the face)
WIN_D = 0.18                                   # the window's depth, its face to its floor
BOSS_END = 0.81                   # the end boss's face, from the hub's centre (the views' scale)
BOSS_FACE = (0.46, 0.36)          # the end face's half width (across, Y: the head-end view) and half height (Z: the
                                  # side view), round the end's window (the views' scale)
BLOCK = (-0.50, 0.55)             # the central block's ends, from the hub's centre (the views' scale)
WIN_X = sum(BLOCK) / 2            # the window's and cell's middle: the block's face's (the views': 0.07 toward the end)

# the light strip on the haft's two faces (the user, 2026-12-23: P2)
STRIP_LEN = 0.5                   # its length, a share of the haft's (the cap's end to the socket); its place
                                  # assumes agent_unit's `grip` hold (the fist 2.0 su from the butt), not GRIP
STRIP_BELOW = 0.25                # its upper end below the head's ring
STRIP_FORMS = {'P2': (0.36, 0.10),         # the lit strip's width across the face and its dark channel's border:
               'P2 wide': (0.50, 0.07)}    # P2 as chosen; P2 wide, the 0.5 su floor (the Opus review, 2026-12-23)
STRIP_FORM = 'P2 wide'            # the form built: the user, shown both running, "Not sure. Both seem fine"
                                  # (2026-12-23), so the one that meets the 0.5 su floor
STRIP_PROUD, CHANNEL_PROUD = 0.032, 0.012   # their outer faces over the haft's radius
STRIP_GLOW = 1.0                  # its glow's strength (the cells': 1.0)

BUTT = (0.0, 0.0, 0.0)
GRIP = (3.8, 0.0, 0.0)            # the right fist's middle in the shoulder hold (the painting; agent_unit's
                                  # superseded `hold_pick`); the grip hold puts it 2.0 su from the butt
HUB = (11.24, 0.0, 0.0)           # the hub's centre: the head's middle, on the haft's axis
LENGTH = HUB[0] + BOSS_END * HUB_SCALE      # the butt's end to the head's end: 12.25 (the views: 12.05)
VIEW_TIP = (10.35, 0.0, 3.53)     # the upper point's tip in the views
TIP_UP = tuple(h + HUB_SCALE * (t - h) for h, t in zip(HUB, VIEW_TIP))         # (10.13, 0, 4.41)
TIP_DOWN = (TIP_UP[0], 0.0, -TIP_UP[2])

HAFT, CAP, STEEL, EDGE, POINT_SLOT, RIDGE, CELL, GLOW, DARK, POINT_DARK, STRIP_SLOT = range(11)
SLOTS = ('agent_pickaxe_haft', 'agent_pickaxe_cap', 'agent_pickaxe_hub', 'agent_pickaxe_hub_edge',
         'agent_pickaxe_point', 'agent_pickaxe_ridge', 'agent_pickaxe_cell', 'amber_dim', 'dark',
         'agent_pickaxe_point_dark', 'agent_pickaxe_strip')

# The upper point, measured on the side views (both sides, both points, the lower mirrored) and its thickness on the
# end views: (z, its inner edge's x (toward the grip), its outer edge's x, its thickness across y), base su.
POINT = [(1.0, 10.79, 11.77, 0.80), (1.2, 10.80, 11.74, 0.76), (1.4, 10.79, 11.69, 0.74), (1.6, 10.78, 11.64, 0.71),
         (1.8, 10.76, 11.58, 0.68), (2.0, 10.73, 11.51, 0.64), (2.2, 10.69, 11.43, 0.60), (2.4, 10.64, 11.33, 0.55),
         (2.6, 10.58, 11.22, 0.50), (2.8, 10.51, 11.10, 0.44), (3.0, 10.44, 10.96, 0.38), (3.2, 10.35, 10.78, 0.31),
         (3.4, 10.30, 10.57, 0.20), (3.47, 10.31, 10.44, 0.10)]


def _oct(hu, hv, c):
    """A rectangle's outline (half sizes hu, hv) with its corners chamfered by c, counter-clockwise."""
    c = max(0.005, min(c, hu * 0.9, hv * 0.9))
    return [(hu, hv - c), (hu - c, hv), (-hu + c, hv), (-hu, hv - c), (-hu, -hv + c), (-hu + c, -hv), (hu - c, -hv),
            (hu, -hv + c)]


_AXES = {'x': (0, 1, 2), 'y': (1, 2, 0), 'z': (2, 0, 1)}     # the axis, then u and v (u x v along the axis)


def _stadium(hu, hv, c=None, n=6):
    """A stadium's outline: half height hu (its round ends' radius), half length hv along v, counter-clockwise."""
    out = []
    for sv in (1, -1):
        for k in range(n + 1):
            a = math.pi * k / n
            out.append((sv * hu * math.cos(a), sv * (hv - hu + hu * math.sin(a))))
    return out


def loft(axis, sections, slot, outline=_oct, rim=None):
    """A chamfered block lofted along `axis` through `sections` [(t, cu, cv, hu, hv, c)]: at t along the axis, a
    rectangle centred at (cu, cv) in the other two axes (cyclic order), half sizes hu, hv, corners chamfered by c
    (or another `outline` of the same sizes). Flat-shaded, closed. `rim`: the slot of its chamfers (the corners'
    and where the section changes size within 0.2), the views' worn edges."""
    a, iu, iv = _AXES[axis]
    bm = bmesh.new()
    rings = []
    for t, cu, cv, hu, hv, c in sections:
        ring = []
        for u, v in outline(hu, hv, c):
            co = [0.0, 0.0, 0.0]
            co[a], co[iu], co[iv] = t, cu + u, cv + v
            ring.append(bm.verts.new(co))
        rings.append(ring)
    n = len(rings[0])
    edges = set()
    for i, (ra, rb) in enumerate(zip(rings, rings[1:])):
        taper = (any(abs(sections[i][j] - sections[i + 1][j]) > 1e-6 for j in (3, 4))
                 and abs(sections[i + 1][0] - sections[i][0]) <= 0.2)      # a chamfer, not a long slope
        for k in range(n):
            f = bm.faces.new((ra[k], ra[(k + 1) % n], rb[(k + 1) % n], rb[k]))
            if taper or (outline is _oct and k % 2 == 0):
                edges.add(f)
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index, f.smooth = (rim if rim is not None and f in edges else slot), False
    return bm


def block(axis, t0, t1, cu, cv, hu, hv, c, e):
    """`loft` of a straight block from t0 to t1, its end faces' edges chamfered by e."""
    return [(t0, cu, cv, hu - e, hv - e, c), (t0 + e, cu, cv, hu, hv, c), (t1 - e, cu, cv, hu, hv, c),
            (t1, cu, cv, hu - e, hv - e, c)]


def rod(x0, x1, r, slot, c0=0.0, c1=0.0, y=0.0, z=0.0, segs=16):
    """A round bar along X from x0 to x1, radius r, its ends chamfered by c0 and c1: the side smooth, the chamfers
    and the end faces flat."""
    prof = [(x0, r - c0)] if c0 > 0 else []
    prof += [(x0 + c0, r), (x1 - c1, r)]
    prof += [(x1, r - c1)] if c1 > 0 else []
    bm = bmesh.new()
    rings = []
    for x, rr in prof:
        rings.append([bm.verts.new((x, y + rr * math.cos(a), z + rr * math.sin(a)))
                      for a in (2 * math.pi * (k + 0.5) / segs for k in range(segs))])
    for i, (ra, rb) in enumerate(zip(rings, rings[1:])):
        side = prof[i][1] == r and prof[i + 1][1] == r
        for k in range(segs):
            f = bm.faces.new((ra[k], ra[(k + 1) % segs], rb[(k + 1) % segs], rb[k]))
            f.smooth = side
    for ring in (rings[0], rings[-1]):
        bm.faces.new(ring).smooth = False
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index = slot
    return bm


def capsule(x0, x1, ry, rz, slot, y=0.0, z=0.0, segs=20, n=4, ends=None):
    """A round bar along X from x0 to x1 with rounded ends: its section an ellipse of half depth ry (across Y) and
    half height rz (across Z), each end a half ellipsoid reaching rz along X (a pill from the side); n=0: flat ends
    (a band). Smooth. `ends`: the slot of its ends' tips (the outer quarter of each end's curve), if not `slot`."""
    prof = [(x0 + rz - rz * math.cos(a), math.sin(a)) for a in (math.pi / 2 * (k + 0.5) / n for k in range(n))]
    prof += [(x1 - rz + rz * math.cos(a), math.sin(a)) for a in (math.pi / 2 * (n - k - 0.5) / n for k in range(n))]
    prof = prof or [(x0, 1.0), (x1, 1.0)]
    bm = bmesh.new()
    rings = [[bm.verts.new((x, y + ry * s * math.cos(a), z + rz * s * math.sin(a)))
              for a in (2 * math.pi * (k + 0.5) / segs for k in range(segs))] for x, s in prof]
    for ra, rb in zip(rings, rings[1:]):
        for k in range(segs):
            bm.faces.new((ra[k], ra[(k + 1) % segs], rb[(k + 1) % segs], rb[k]))
    tips = set()
    for ring in (rings[0], rings[-1]):
        tips.add(bm.faces.new(ring))
    if n:
        tips |= {f for f in bm.faces if any(v in rings[0] for v in f.verts) and any(v in rings[1] for v in f.verts)}
        tips |= {f for f in bm.faces if any(v in rings[-1] for v in f.verts) and any(v in rings[-2] for v in f.verts)}
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index, f.smooth = (ends if ends is not None and f in tips else slot), True
    return bm


def hub():
    """The head's squared hub at the views' size (base su, the pick's frame; `head` scales it): the central block
    with a window in each side and its amber cell, the socket block toward the haft, the boss on its end with the
    third window and cell, the sleeves above and below; their chamfers in the lighter `EDGE` steel (the views' worn
    edges)."""
    x = HUB[0]
    body = loft('x', block('x', x + BLOCK[0], x + BLOCK[1], 0.0, 0.0, 0.80, 0.52, 0.12, 0.07), STEEL, rim=EDGE)
    xw = x + WIN_X
    # the windows: a stadium-shaped opening in each side, 2 WIN_L x 2 WIN_H at the face, 0.18 deep to its floor (in
    # the dark steel, the shadow round the cell), its walls lit by the cell (`amber_dim`), its mouth bevelled by WIN_RIM
    # all round (the lit rim, `amber_dim`)
    def stadium(hu, hv, c=None):
        return _stadium(hu, hv, n=10)

    def stadium_rim(hu, hv, c=None):         # its corners off the walls' (the boolean leaves no slivers)
        return _stadium(hu, hv, n=13)
    def across(hu, hv, c=None):              # the end's: a stadium lying across (u, Y), its round ends up and down
        return [(b, a) for a, b in reversed(_stadium(hv, hu, n=10))]

    def across_rim(hu, hv, c=None):
        return [(b, a) for a, b in reversed(_stadium(hv, hu, n=13))]
    r = WIN_RIM
    face = 0.80                              # the block's side faces, from the axis
    for s in (1, -1):
        cut = loft('y', [(s * (face - WIN_D), 0.0, xw, WIN_H - r, WIN_L - r, 0), (s * 1.2, 0.0, xw, WIN_H - r,
                                                                                    WIN_L - r, 0)], GLOW, stadium)
        for f in cut.faces:
            f.normal_update()
            if abs(f.normal.y) > 0.9:
                f.material_index = DARK
        subtract(body, cut)
        cut.free()
        cut = loft('y', [(s * (face - r - 0.02), 0.0, xw, WIN_H - r - 0.02, WIN_L - r - 0.02, 0),
                         (s * (face + 0.10), 0.0, xw, WIN_H + 0.10, WIN_L + 0.10, 0)], GLOW, stadium_rim)
        subtract(body, cut)
        cut.free()
    # the end's boss: squared, its face chamfered all round (the side view's slope above and below, the head-end
    # view's across), the third window in its face (the user, 2026-12-22), built as the sides' are, its long axis
    # across: clear of the chamfers by 0.05 across and 0.08 above and below, and of the sleeves (behind the face)
    boss = loft('x', [(x + 0.45, 0.0, 0.0, 0.55, 0.58, 0.10), (x + 0.62, 0.0, 0.0, 0.55, 0.58, 0.10),
                      (x + BOSS_END, 0.0, 0.0, BOSS_FACE[0], BOSS_FACE[1], 0.08)], STEEL, rim=EDGE)
    e = x + BOSS_END
    cut = loft('x', [(e - WIN_D, 0.0, 0.0, WIN_L - r, WIN_H - r, 0), (e + 0.4, 0.0, 0.0, WIN_L - r, WIN_H - r, 0)],
               GLOW, across)
    for f in cut.faces:
        f.normal_update()
        if abs(f.normal.x) > 0.9:
            f.material_index = DARK
    subtract(boss, cut)
    cut.free()
    cut = loft('x', [(e - r - 0.02, 0.0, 0.0, WIN_L - r - 0.02, WIN_H - r - 0.02, 0),
                     (e + 0.10, 0.0, 0.0, WIN_L + 0.10, WIN_H + 0.10, 0)], GLOW, across_rim)
    subtract(boss, cut)
    cut.free()
    for bm in (body, boss):
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
        bmesh.ops.dissolve_degenerate(bm, dist=1e-4, edges=bm.edges)
    # its cell: the sides' pill, lying across the window, its axis on the floor (0.07 proud of the face)
    cell = capsule(-CELL_L, CELL_L, CELL_RY, CELL_RZ, CELL, ends=GLOW)
    bmesh.ops.transform(cell, matrix=Matrix.Translation((e - WIN_D, 0.0, 0.0)) @ Matrix.Rotation(math.pi / 2, 4, 'Z'),
                        verts=cell.verts)
    parts = [body,
             loft('x', [(x - 1.01, 0.0, 0.0, 0.50, 0.50, 0.12), (x - 0.90, 0.0, 0.0, 0.60, 0.60, 0.13),
                        (x - 0.62, 0.0, 0.0, 0.70, 0.70, 0.13), (x - 0.45, 0.0, 0.0, 0.60, 0.60, 0.13)],
                  STEEL, rim=EDGE),            # socket block, its shoulder sloping up toward the sleeves (the views)
             boss, cell]
    for s in (1, -1):        # the sleeves the points rise from: chamfered blocks on the central block's top and bottom
        secs = [(s * 0.40, x - 0.01, 0.0, 0.55, 0.58, 0.10), (s * 0.70, x - 0.01, 0.0, 0.55, 0.58, 0.10),
                (s * 0.88, x, 0.0, 0.47, 0.50, 0.08)]
        parts.append(loft('z', secs, STEEL, rim=EDGE))
        # the amber cell along the haft's line: a pill filling the window, standing 0.07 proud of the face, its ends'
        # tips in `amber_dim`
        parts.append(capsule(xw - CELL_L, xw + CELL_L, CELL_RY, CELL_RZ, CELL, y=s * CELL_Y, ends=GLOW))
    return merge(*parts)


def _point_rows():
    """The upper point's rows at the views' size, from inside its sleeve to near its tip, every 0.1 su: (z, inner x,
    outer x, thickness)."""
    rows = [(0.8,) + POINT[0][1:]] + POINT
    out = []
    z = 0.8
    while z < POINT[-1][0] - 1e-6:
        for (z0, *a), (z1, *b) in zip(rows, rows[1:]):
            if z0 <= z <= z1:
                f = (z - z0) / (z1 - z0)
                out.append((z,) + tuple(p + (q - p) * f for p, q in zip(a, b)))
                break
        z = round(z + 0.1, 3) if z < 3.35 else POINT[-1][0]
    out.append(POINT[-1])
    return out


def point(sign):
    """One point (sign +1 the upper, -1 the lower): lofted through horizontal sections to the tip, each of 11 corners
    (a flat inner face toward the grip with bevelled corners, a ridge along the outer edge), its facets painted as
    the views draw them: each side's flat in the dark polished steel, a narrow bright crease where the flat meets the
    outer bevel (POINT_AT of the width from the outer edge), the bevels in a lighter steel, the outer edge's two
    narrow strips bright."""
    bm = bmesh.new()
    rings = []
    a, cw = POINT_AT, POINT_CW
    for z, xi, xo, t in _point_rows():
        w = xo - xi
        sec = [(xi, -0.30 * t), (xi + 0.16 * w, -0.5 * t), (xo - (a + cw) * w, -0.5 * t),
               (xo - (a - cw) * w, -(0.5 - 0.35 * cw / (a - 0.12)) * t), (xo - 0.12 * w, -0.15 * t), (xo, 0.0)]
        sec = sec + [(x, -y) for x, y in reversed(sec[:-1])]
        rings.append([bm.verts.new((x, y, sign * z)) for x, y in sec])
    n = len(rings[0])
    # faces k -> k+1: the inner bevel, the flat, the crease, the outer bevel, the outer edge's strip; mirrored; the
    # inner face
    kinds = [POINT_SLOT, POINT_DARK, RIDGE, POINT_SLOT, RIDGE, RIDGE, POINT_SLOT, RIDGE, POINT_DARK, POINT_SLOT,
             POINT_SLOT]
    kind = {}
    for ra, rb in zip(rings, rings[1:]):
        for k in range(n):
            kind[bm.faces.new((ra[k], ra[(k + 1) % n], rb[(k + 1) % n], rb[k]))] = kinds[k]
    tip = bm.verts.new((VIEW_TIP[0], 0.0, sign * VIEW_TIP[2]))
    for k in range(n):
        kind[bm.faces.new((rings[-1][k], rings[-1][(k + 1) % n], tip))] = kinds[k]
    bm.faces.new(list(reversed(rings[0])))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index, f.smooth = kind.get(f, POINT_SLOT), False
    return bm


def head():
    """The whole head, the hub and both points, built at the views' size and scaled by HUB_SCALE about the hub's
    centre."""
    bm = merge(hub(), point(1), point(-1))
    c = Vector(HUB)
    bmesh.ops.transform(bm, matrix=Matrix.Translation(c) @ Matrix.Scale(HUB_SCALE, 4) @ Matrix.Translation(-c),
                        verts=bm.verts)
    return bm


def strip(x0, x1, w, r_out, r_in, slot, side, segs=6, ends=4):
    """A curved strip on the haft's face toward +-Y (`side`): an arc shell between the radii r_in and r_out, w wide
    across the face, from x0 to x1 along the haft, its ends rounded (the width easing to nothing over w/2). Smooth,
    closed."""
    bm = bmesh.new()
    hw = w / 2
    xs = [x0 + hw * (1 - math.cos(math.pi / 2 * k / ends)) for k in range(ends)]
    xs += [x1 - hw * (1 - math.cos(math.pi / 2 * k / ends)) for k in range(ends - 1, -1, -1)]
    rows = []
    for x in xs:
        d = min(x - x0, x1 - x, hw)
        h = max(hw * math.sqrt(max(0.0, 1 - ((hw - d) / hw) ** 2)), 0.02)
        row = []
        for r in (r_out, r_in):
            a = h / r
            ts = [a * (2 * j / segs - 1) for j in range(segs + 1)]
            row.append([bm.verts.new((x, side * r * math.cos(t), r * math.sin(t))) for t in ts])
        rows.append(row)
    for ra, rb in zip(rows, rows[1:]):
        for k in (0, 1):
            for j in range(segs):
                bm.faces.new((ra[k][j], ra[k][j + 1], rb[k][j + 1], rb[k][j]))
        for j in (0, segs):
            bm.faces.new((ra[0][j], rb[0][j], rb[1][j], ra[1][j]))
    for row in (rows[0], rows[-1]):
        for j in range(segs):
            bm.faces.new((row[0][j], row[0][j + 1], row[1][j + 1], row[1][j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.material_index = slot
        f.smooth = True
    return bm


def strips():
    """The light strip on both faces (+-Y): the lit strip (STRIP_SLOT) in its dark channel (DARK), its border wider
    all round (STRIP_FORMS[STRIP_FORM]: the strip's width and the border), from STRIP_BELOW under the head's ring
    STRIP_LEN of the haft toward the grip."""
    w, edge = STRIP_FORMS[STRIP_FORM]
    x_sock = HUB[0] - 1.01 * HUB_SCALE            # where the haft enters the socket block
    x1 = x_sock - 0.36 - STRIP_BELOW              # the ring's lower end, less STRIP_BELOW
    x0 = x1 - STRIP_LEN * (x_sock - 0.70)         # the cap's end (0.70) to the socket
    out = []
    for side in (1, -1):
        out.append(strip(x0 - edge, x1 + edge, w + 2 * edge, HAFT_R + CHANNEL_PROUD,
                         HAFT_R - 0.06, DARK, side))
        out.append(strip(x0, x1, w, HAFT_R + STRIP_PROUD, HAFT_R - 0.04, STRIP_SLOT, side))
    return out


def parts():
    """The whole pick, one BMesh in its own frame (base su), its faces' slots set (HAFT ... STRIP_SLOT, in SLOTS'
    order) and their smooth flags."""
    x_sock = HUB[0] - 1.01 * HUB_SCALE            # where the haft enters the socket block
    return merge(
        rod(0.0, 0.74, CAP_R, CAP, c0=0.09, c1=0.05),                         # the butt's cap
        rod(0.70, x_sock + 0.15, HAFT_R, HAFT),                               # the haft
        rod(x_sock - 0.36, x_sock + 0.02, RING_R, CAP, c0=0.06, c1=0.04),     # the ring at the head
        head(), *strips())                                                    # the light strip, both faces


def _cell_material(name, strength=1.0):
    """The cell's glow (as the kit's lights: to the camera its colour as it is, to every other ray black, so it lights
    nothing): hottest (CELL_HOT) along the line where the pill faces the camera and up, turning to `amber`
    (CELL_AMBER) and toward its outline to `amber_dim` (CELL_DIM): a soft lit core along its top, a round pill
    rather than a flat tile. `strength`: the emission's (the cells' 1.0)."""
    import bpy
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    out = nt.nodes.new('ShaderNodeOutputMaterial')
    path = nt.nodes.new('ShaderNodeLightPath')
    dark = nt.nodes.new('ShaderNodeBsdfDiffuse')
    dark.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    turn = nt.nodes.new('ShaderNodeLayerWeight')         # Facing: 0 facing the camera, 1 at the outline
    turn.inputs['Blend'].default_value = 0.5
    normal = nt.nodes.new('ShaderNodeNewGeometry')
    xyz = nt.nodes.new('ShaderNodeSeparateXYZ')
    nt.links.new(normal.outputs['Normal'], xyz.inputs['Vector'])
    up = nt.nodes.new('ShaderNodeMath')                 # the turn, less where the surface faces up
    up.operation = 'MULTIPLY_ADD'
    up.inputs[1].default_value = -0.35
    up.inputs[2].default_value = 0.35
    nt.links.new(xyz.outputs['Z'], up.inputs[0])
    t = nt.nodes.new('ShaderNodeMath')
    t.operation = 'ADD'
    t.use_clamp = True
    nt.links.new(turn.outputs['Facing'], t.inputs[0])
    nt.links.new(up.outputs['Value'], t.inputs[1])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    els = ramp.color_ramp.elements
    els.new(0.5)
    for el, (at, colour) in zip(els, ((0.25, CELL_HOT), (0.6, CELL_AMBER), (1.0, CELL_DIM))):
        el.position, el.color = at, geo.lin(colour)
    nt.links.new(t.outputs['Value'], ramp.inputs['Fac'])
    emit = nt.nodes.new('ShaderNodeEmission')
    emit.inputs['Strength'].default_value = strength
    nt.links.new(ramp.outputs['Color'], emit.inputs['Color'])
    mix = nt.nodes.new('ShaderNodeMixShader')
    nt.links.new(path.outputs['Is Camera Ray'], mix.inputs['Fac'])
    nt.links.new(dark.outputs['BSDF'], mix.inputs[1])
    nt.links.new(emit.outputs['Emission'], mix.inputs[2])
    nt.links.new(mix.outputs['Shader'], out.inputs['Surface'])
    m.cycles.emission_sampling = 'NONE'
    return m


def _worn(key, spec, stretch=(0.12, 1.0, 1.0), scale=WEAR['scale'], lift=WEAR['lift']):
    """Steel with brushed wear (the Fable review's v4): a noise in the object's own space, stretched along X (the
    haft) by `stretch`, lifts the colour up to `lift` times in scuffs and roughens the rest by up to 0.12 (the
    scuffs no glossier than the steel itself: v4's glossier scuffs lift the haft to the points' value at native size
    in the facings that look along the sun, 67.5-90 deg).
    Deterministic (no seed: the noise is a function of the position); it averages out at native size and shows at
    the sheet's. The object's space is the model's (`pickaxe` builds the mesh already placed by its frame), so the
    pattern moves with the hold but not between facings."""
    m = geo.material(key, spec[0], rough=spec[1], metal=spec[2])
    nt = m.node_tree
    b = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    tc, mp, nz = (nt.nodes.new('ShaderNodeTexCoord'), nt.nodes.new('ShaderNodeMapping'),
                  nt.nodes.new('ShaderNodeTexNoise'))
    mp.inputs['Scale'].default_value = stretch
    nz.inputs['Scale'].default_value, nz.inputs['Detail'].default_value = scale, 3.0
    nt.links.new(tc.outputs['Object'], mp.inputs['Vector'])
    nt.links.new(mp.outputs['Vector'], nz.inputs['Vector'])
    rp = nt.nodes.new('ShaderNodeValToRGB')
    e = rp.color_ramp.elements
    base = geo.lin(spec[0])
    e[0].position, e[0].color = 0.48, base
    e[1].position, e[1].color = 0.72, tuple(min(1.0, c * lift) for c in base[:3]) + (1.0,)
    nt.links.new(nz.outputs['Fac'], rp.inputs['Fac'])
    nt.links.new(rp.outputs['Color'], b.inputs['Base Color'])
    mr = nt.nodes.new('ShaderNodeMapRange')
    mr.inputs['From Min'].default_value, mr.inputs['From Max'].default_value = 0.3, 0.7
    mr.inputs['To Min'].default_value, mr.inputs['To Max'].default_value = spec[1] + 0.12, spec[1]
    nt.links.new(nz.outputs['Fac'], mr.inputs['Value'])
    nt.links.new(mr.outputs['Result'], b.inputs['Roughness'])
    return m


def materials():
    """The component's own: the haft's dark steel (#403e3b, darker than `frame`, as the views draw it; the kit's
    glossy `haft` reads near-white at native size from the front) and its cap's and ring's worn steel (the kit's
    `haft_cap` lands at 160-170 sRGB at native size), both brushed (`_worn`); the hub's faces (the faction's
    `frame`, copied to carry the same wear) and its chamfers' worn steel; the points' three: the dark polished flats,
    the lighter bevels and the matte bright crease and edge; the cell's glow; and the light strip's, the cell's
    material made again for it (STRIP_GLOW, the cells' strength), so either can change alone."""
    def steel(key, spec):
        return geo.material(key, spec[0], rough=spec[1], metal=spec[2])
    return {'agent_pickaxe_haft': _worn('agent_pickaxe_haft', HAFT_STEEL),
            'agent_pickaxe_cap': _worn('agent_pickaxe_cap', CAP_STEEL),
            'agent_pickaxe_hub': _worn('agent_pickaxe_hub', HUB_STEEL, stretch=(1.0, 1.0, 1.0), scale=200.0),
            'agent_pickaxe_hub_edge': steel('agent_pickaxe_hub_edge', HUB_EDGE_STEEL),
            'agent_pickaxe_point': steel('agent_pickaxe_point', POINT_STEEL),
            'agent_pickaxe_point_dark': steel('agent_pickaxe_point_dark', POINT_DARK_STEEL),
            'agent_pickaxe_ridge': steel('agent_pickaxe_ridge', RIDGE_STEEL),
            'agent_pickaxe_cell': _cell_material('agent_pickaxe_cell'),
            'agent_pickaxe_strip': _cell_material('agent_pickaxe_strip', STRIP_GLOW)}


def pickaxe(sk, M, frame=None, name='agent_pickaxe'):
    """The pick placed by `frame` (a 4x4 matrix, base su: the pick's frame in the model's), on the skeleton `sk`'s
    units; returns its object (not yet hung on a joint). `M` must hold the faction's materials and this module's
    `materials()`. The slots (SLOTS): the haft and its worn cap and ring, the hub (the faction's `frame`, worn) with
    its chamfers in a worn steel, the points' bevels and their crease and edge, the cell's glow,
    `amber_dim` for the window's lit walls and rim and the cell's tips, `dark` for the window's floor and the strip's
    channel, the points' dark flats, and the light strip's glow."""
    import bpy
    U = sk.u
    bm = parts()
    bmesh.ops.transform(bm, matrix=frame or Matrix.Identity(4), verts=bm.verts)
    bmesh.ops.scale(bm, vec=Vector((U.k, U.k, U.k)), verts=bm.verts)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    for k in SLOTS:
        me.materials.append(M[k])
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    return [o]


def build(sk, M, frame=None):
    """For the live runner: the pick in its own frame at the model's origin (or placed by `frame`), on the
    skeleton's part."""
    objs = pickaxe(sk, M, frame)
    for o in objs:
        o.parent = sk.part
    return objs
