"""The Colonist's rifle (component): the Legionnaire's gun, held in the rifle form and holstered in the sabre form.

Look: the seven views the user approved on 2026-12-18 (assets.md > The Colonist's views approved): the painting's
crop, side, three-quarter, other side, top, muzzle end and butt end. Back to front: a dark butt plate; the olive
gunmetal stock, its underside rising steeply to the pistol grip; the receiver with a raised rear section and a dark rail
of four ribs on top, a long slot in each side (the left one higher); the dark pistol grip raked back, 0.7 su wide (the
front and back views), capped by a dark frame, its trigger guard closed to the receiver's lower frame, which runs
deeper than the shroud from the guard forward; the shroud, a long box, over a dark foregrip housing with four ribs under it; on the left side a knob, a selector above the grip and a sling loop at the
stock; the muzzle collar, a box taller than the shroud with chamfered corners, lit a deep violet over nearly all its
length (the side, top and three-quarter views); end on, a dark rim round a glowing face and a near-white core (dark when holstered: style_guide.md > Colonists,
"muzzle dark"). Measured on the side view with a half-su grid (13.5 su from the butt to the muzzle's face), widths
on the top view (about 1.4 su at the stock, 1.65 at the receiver and shroud, 1.95 at the foregrip's ribs, 1.8 at the
collar).

The gun's own frame: +X toward the muzzle, +Z up through its top, +Y its left side; base su. GRIP and FORE are where
the right and left fists close; BORE is the muzzle's axis, MUZZLE the point where shots start.
"""
import math

import bmesh
from mathutils import Matrix, Vector

from kit import geo
from kit.components.forms import box, ell, field, merge, mesh, prism

OLIVE, DARK, HALO, CORE = 0, 1, 2, 3

GRIP = (-1.4, 0.0, 0.1)          # the right fist, round the pistol grip
FORE = (5.25, 0.0, -0.35)        # the left fist, under the foregrip housing
BORE = (8.9, 0.0, 1.76)          # the muzzle face's middle, the glowing core
MUZZLE = (9.05, 0.0, 1.76)       # the contract's `muzzle` point


def _tint(bm, slot):
    for f in bm.faces:
        f.material_index = slot
    return bm


def _octagon(x0, x1, cy, cz, half_w, half_h, bevel=0.0, chamfer=None):
    """An octagonal block along X from x0 to x1, flats up, down and to the sides: regular, or with `chamfer` su cut
    off a rectangle's corners."""
    if chamfer is not None:
        w, h, c = half_w, half_h, chamfer
        sec = [(w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c), (-w + c, -h), (w - c, -h), (w, -h + c)]
        bm = bmesh.new()
        a = [bm.verts.new((x0, cy + y, cz + z)) for y, z in sec]
        b = [bm.verts.new((x1, cy + y, cz + z)) for y, z in sec]
        bm.faces.new(list(reversed(a)))
        bm.faces.new(b)
        for i in range(8):
            j = (i + 1) % 8
            bm.faces.new((a[i], a[j], b[j], b[i]))
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        return bm
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=8, radius1=1.0, radius2=1.0, depth=1.0)
    bmesh.ops.rotate(bm, cent=(0, 0, 0), matrix=Matrix.Rotation(math.pi / 8, 3, 'Z'), verts=bm.verts)
    k = 1.0 / math.cos(math.pi / 8)                  # flats, not corners, at the half sizes
    bmesh.ops.scale(bm, vec=(half_h * k, half_w * k, 1.0), verts=bm.verts)   # x becomes the height once turned
    bmesh.ops.rotate(bm, cent=(0, 0, 0), matrix=Matrix.Rotation(math.pi / 2, 3, 'Y'), verts=bm.verts)
    bmesh.ops.scale(bm, vec=(x1 - x0, 1.0, 1.0), verts=bm.verts)
    bmesh.ops.translate(bm, vec=Vector(((x0 + x1) / 2, cy, cz)), verts=bm.verts)
    if bevel > 0:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, offset_type='OFFSET', segments=2, profile=0.5,
                        affect='EDGES', clamp_overlap=True)
    return bm


def parts():
    """The gun's hard-surface blocks, one BMesh, its faces' slots set (OLIVE, DARK, HALO)."""
    b = []
    b.append(_tint(box(-4.54, -3.9, 0.18, 2.73, 1.5, 0.12), DARK))                                  # butt plate
    b.append(_tint(prism([(-3.9, 0.2), (-2.85, 0.2), (-2.35, 0.94), (-1.65, 0.96), (-1.65, 2.65), (-3.9, 2.65)], 1.35, 0.1),
                   OLIVE))                                                                           # stock
    b.append(_tint(box(-1.7, 3.1, 0.96, 2.72, 1.65, 0.1), OLIVE))                                   # receiver
    b.append(_tint(prism([(-0.1, 0.98), (0.3, 0.6), (3.3, 0.6), (3.5, 0.98)], 1.45, 0.08), OLIVE))   # its lower frame
    b.append(_tint(prism([(-1.65, 0.96), (-0.15, 0.96), (-0.35, 1.35), (-1.45, 1.35)], 1.6, 0.05), DARK))   # the grip's frame
    b.append(_tint(prism([(-2.25, 2.0), (0.35, 2.0), (0.35, 2.98), (-2.0, 2.98), (-2.25, 2.7)], 1.45, 0.08),
                   OLIVE))                                                                           # its raised rear
    b.append(_tint(box(0.35, 2.1, 2.7, 3.0, 0.9, 0.05), DARK))                                      # rail
    for x0, x1 in ((0.5, 0.8), (0.98, 1.27), (1.45, 1.74), (1.92, 2.09)):
        b.append(_tint(box(x0, x1, 2.98, 3.13, 0.82, 0.03), DARK))                                  # its ribs
    b.append(_tint(box(0.85, 2.7, 1.45, 1.7, 0.05, 0.02, y=-0.775), DARK))                       # right side's slot
    b.append(_tint(box(0.15, 1.95, 1.8, 2.15, 0.05, 0.02, y=0.775), DARK))                        # left side's slot
    b.append(_tint(box(3.05, 7.98, 0.98, 2.76, 1.65, 0.14), OLIVE))                                 # shroud
    b.append(_tint(box(3.55, 7.95, 0.06, 1.02, 1.35, 0.1), DARK))                                   # foregrip housing
    for x0, x1 in ((4.26, 4.61), (4.79, 5.14), (5.31, 5.67), (5.87, 6.2)):
        b.append(_tint(box(x0, x1, -0.08, 0.85, 1.95, 0.06), DARK))                                 # its ribs
    b.append(_tint(prism([(-1.5, 0.98), (-0.62, 0.98), (-0.95, -0.82), (-2.2, -0.82), (-2.26, -0.4)], 0.7, 0.15),
                   DARK))                                                                            # pistol grip
    b.append(_tint(box(-0.9, 0.42, 0.04, 0.2, 0.28, 0.04), DARK))                                  # trigger guard
    b.append(_tint(prism([(0.26, 0.04), (0.42, 0.04), (0.52, 0.62), (0.36, 0.62)], 0.28, 0.04), DARK))   # its front post
    b.append(_tint(prism([(-0.42, 0.97), (-0.22, 0.97), (-0.26, 0.28), (-0.4, 0.38)], 0.2, 0.03), DARK))  # trigger
    b.append(_tint(_octagon(7.96, 8.06, 0.0, 1.55, 0.9, 1.3, chamfer=0.32), DARK))                  # muzzle collar's foot
    b.append(_tint(_octagon(8.04, 8.86, 0.0, 1.55, 0.88, 1.28, chamfer=0.3), HALO))                 # the collar, lit violet
    b.append(_tint(_octagon(8.84, 8.92, 0.0, 1.55, 0.89, 1.29, chamfer=0.3), DARK))                 # its dark front rim
    b.append(_tint(_octagon(8.88, 8.96, 0.0, BORE[2], 0.62, 0.74, chamfer=0.2), HALO))              # the glowing face
    b.append(_tint(box(1.95, 2.7, 1.75, 2.35, 0.2, 0.06, y=0.85), DARK))                           # knob (left side)
    b.append(_tint(box(-0.75, -0.35, 1.45, 1.8, 0.12, 0.04, y=0.82), DARK))                        # selector (left side)
    b.append(_tint(box(-1.85, -1.65, 1.3, 2.2, 0.1, 0.03, y=0.73), DARK))                          # sling loop (left side)
    return merge(*b)


def gun(sk, M, frame=None, lit=True, muzzle_point=True, name='rifle'):
    """The rifle placed by `frame` (a 4x4 matrix, base su: the gun's frame in the model's), on the skeleton `sk`'s
    units; returns its objects (not yet hung on a joint): the body, the core, and the `muzzle` point."""
    U = sk.u
    frame = frame or Matrix.Identity(4)
    halo, core = (M['rifle_halo'], M['muzzle_glow']) if lit else (M['rifle_dark'], M['visor'])
    bm = parts()
    bmesh.ops.transform(bm, matrix=frame, verts=bm.verts)
    body = mesh(U, name, bm, [M['rifle'], M['rifle_dark'], halo, core], smooth=False)
    c = field(U, name + '_core', [ell(BORE, (0.22, 0.42, 0.42))], res=0.04)
    bmesh.ops.transform(c, matrix=frame, verts=c.verts)
    out = [body, mesh(U, name + '_core', c, [core])]
    if muzzle_point:
        out.append(geo.empty('muzzle', U.p(frame @ Vector(MUZZLE))))
    return out


def build(sk, M, lit=True):
    """For the live runner: the rifle in its own frame at the model's origin, on the skeleton's part."""
    objs = gun(sk, M, lit=lit)
    for o in objs:
        o.parent = sk.part
    return objs
