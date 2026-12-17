"""Study 0005, Syndicate round 6: the Grenadier's launcher on the mount agreed with the user (2026-12-17).

The mechanism (grenadier_mount_diagram3.png, mount_diagram_strut.py): the forearm and hand go into a level sleeve; a
telescopic strut hangs perfectly vertical under the forearm by the elbow, its foot hinged to the launcher's rear,
where the drum sits; a hinged collar under the sleeve's front edge holds the barrel, which tilts and slides in it; the
strut's length sets the angle (about 20 to 45 degrees); the barrel reaches well past the collar and the hand; all in
one line under the arm, the weight close to the body. The user: "the barrel can be supported by the edge of the sleeve
with some mobile attachment ... the angle can then be adjusted by the extension or contraction of the (now still
perfectly vertical offset)"; "barrel still maybe to stick out a little farther than this just to be safe".

The rest is round 5's Grenadier (figures_syn5), the right forearm held level. A block-out for the paint-over: the
parts' shapes, sizes and places, not their finish. Front = +X, left = +Y, space units, in the 'Body' empty.
"""
import math

import bpy
from mathutils import Matrix

from figures import P, S, SU, chain, seg
from figures_r2 import joint, limb
from figures_syn3 import belt
from figures_syn4 import add, exo_arm, length, mul, perp, sub, unit
from figures_syn5 import base, head
from stage import _finish, ball, box, cyl

ANGLE = 35.0          # the barrel's tilt, degrees (the strut's length follows)
SLEEVE_R = 1.0        # the sleeve round the forearm and hand (1.35 read as a cannon of its own)
COLLAR_DROP = 1.1     # the collar's centre below the sleeve's underside
BEYOND = 1.3          # the barrel past the collar, as a share of the strut-to-collar length (0.66 the diagram's
                      # 165/250; 1.3: the muzzle about 87 px past the sleeve at 1024 px, halfway between
                      # O-GR52's (45) and P-GR53's (128), the user 2026-12-17)
DRUM_L, DRUM_R = 2.4, 0.95   # the drum's length along the barrel and its radius (1.85, 1.18 before 2026-12-17)
REV_L, REV_R = 1.8, 1.15     # the first launcher's revolving cylinder (S5-P-GR9, C-GR23): short and wide
REV_BEYOND = 2.25            # its barrel past the collar (BEYOND's 1.3 extended, the user 2026-12-17: "extend that
                             # barrell"), its muzzle about where the painted 3b barrel's is (C-GR88, C-GR109)
SUPPORT_W, SUPPORT_H = 0.6, 0.62   # the support beam under that barrel: its width and its depth
MOD_BEYOND, MOD_R = 0.3, 0.6  # the under-barrel launcher: its muzzle past the collar (a share of the strut-to-collar
                              # length), its tube's radius (the wide bore)
STRUT_AT = 1.6        # the strut's place along the forearm from the elbow (at 1.0 the elbow's parts hid it)


def rod(name, p0, p1, r, m, parent, verts=14):
    """A round bar from p0 to p1 (space units), radius r."""
    a, b = P(*p0), P(*p1)
    ax = b - a
    bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=r * SU, depth=ax.length, location=(0, 0, 0))
    o = bpy.context.object
    o.name = name
    o.matrix_world = Matrix.Translation((a + b) / 2) @ ax.normalized().to_track_quat('Z', 'Y').to_matrix().to_4x4()
    return _finish(o, m, parent, 0.0)


def cone(name, p0, p1, r0, r1, m, parent, verts=18):
    """A round bar tapering from radius r0 at p0 to r1 at p1 (space units)."""
    a, b = P(*p0), P(*p1)
    ax = b - a
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r0 * SU, radius2=r1 * SU, depth=ax.length,
                                    location=(0, 0, 0))
    o = bpy.context.object
    o.name = name
    o.matrix_world = Matrix.Translation((a + b) / 2) @ ax.normalized().to_track_quat('Z', 'Y').to_matrix().to_4x4()
    return _finish(o, m, parent, 0.0)


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def prism(name, p0, p1, r0, r1, m, parent, sides=8):
    """A faceted bar, one flat face on top, tapering from r0 at p0 to r1 at p1 (space units), its edges bevelled."""
    a, b = P(*p0), P(*p1)
    ax = b - a
    bpy.ops.mesh.primitive_cone_add(vertices=sides, radius1=r0 * SU, radius2=r1 * SU, depth=ax.length,
                                    location=(0, 0, 0))
    o = bpy.context.object
    o.name = name
    o.matrix_world = (Matrix.Translation((a + b) / 2) @ ax.normalized().to_track_quat('Z', 'Y').to_matrix().to_4x4()
                      @ Matrix.Rotation(math.pi / sides, 4, 'Z'))
    return _finish(o, m, parent, 0.05 * SU)


def sleeve(body, M, s0, s1, r0, r1, side, closed):
    """The sleeve, made less like a smooth closed tube (the user, 2026-12-17: "Can we make the sleeve look a little
    bit less like a metal condom"): a faceted, machined housing in two segments with a joint between, a cuff at the
    elbow, a spine along the top, the hinge it opens on along its upper outer edge and two latches below it; closed
    by a bevelled flat front plate (A), or open at the wrist with a lip, the hand out in front (B)."""
    d = unit(sub(s1, s0))
    up = (0, 0, 1)
    m = lerp(s0, s1, 0.5)
    rm = (r0 + r1) / 2
    prism('sleeve_rear', s0, add(m, mul(d, -0.09)), r0, rm + 0.02, M['steel'], body)
    prism('sleeve_joint', add(m, mul(d, -0.12)), add(m, mul(d, 0.12)), rm - 0.14, rm - 0.14, M['rubber'], body)
    prism('sleeve_front', add(m, mul(d, 0.09)), s1, rm, r1, M['steel'], body)
    prism('sleeve_cuff', add(s0, mul(d, -0.3)), add(s0, mul(d, 0.3)), r0 + 0.2, r0 + 0.2, M['frame'], body)
    if closed:
        prism('sleeve_nose', s1, add(s1, mul(d, 0.35)), r1, r1 - 0.3, M['frame'], body)
    else:
        prism('sleeve_lip', add(s1, mul(d, -0.22)), add(s1, mul(d, 0.04)), r1 + 0.12, r1 + 0.12, M['frame'], body)
    seg('sleeve_spine', add(s0, mul(up, r0 + 0.02)), add(s1, mul(up, r1 + 0.0)), 0.45, 0.3, M['frame'], body)
    hi = add(mul(side, 0.7), mul(up, 0.7))
    rod('sleeve_hinge', add(s0, mul(hi, r0 + 0.05)), add(s1, mul(hi, r1 + 0.05)), 0.13, M['worn'], body, verts=8)
    lo = add(mul(side, 0.85), mul(up, -0.42))
    for t, nm in ((0.25, 'latch0'), (0.75, 'latch1')):
        p = add(lerp(s0, s1, t), mul(lo, r0 + (r1 - r0) * t + 0.05))
        seg(f'sleeve_{nm}', add(p, mul(d, -0.25)), add(p, mul(d, 0.25)), 0.25, 0.3, M['worn'], body)


def drum_launcher(body, M, foot, collar, u, n, w, inner, span):
    """C-GR62's launcher to C-GR100's: a big revolving drum under the barrel's line, long windows down its sides glowing
    with the grenades' amber lights, its loading gate on the inner side; a top strap from the hinge over the drum to the
    barrel; the barrel up through the collar and on to C-GR62's reach. The drum longer and slimmer (the user,
    2026-12-17: "Can we make the drum a little longer and a little narrower?"): DRUM_L along the barrel (was 1.85),
    DRUM_R across (was 1.18). Returns the muzzle's back."""
    ax = add(foot, mul(n, -(DRUM_R - 0.46)))         # the drum's axis, under the barrel's
    df = 0.2 + DRUM_L                                # its front, along the barrel from the hinge
    rod('drum_plate', add(ax, mul(u, -0.12)), add(ax, mul(u, 0.2)), DRUM_R + 0.14, M['frame'], body, verts=18)
    rod('drum', add(ax, mul(u, 0.2)), add(ax, mul(u, df)), DRUM_R, M['worn'], body, verts=18)
    rod('drum_front', add(ax, mul(u, df)), add(ax, mul(u, df + 0.2)), DRUM_R + 0.08, M['frame'], body, verts=18)
    for i in range(6):
        t = math.radians(30 + 60 * i)
        o = add(mul(n, math.cos(t)), mul(w, math.sin(t)))
        if sum(x * y for x, y in zip(o, inner)) > 0.6:
            continue                                  # the gate's side
        c = add(ax, mul(o, DRUM_R - 0.03))
        seg(f'drum_window{i}', add(c, mul(u, 0.4)), add(c, mul(u, df - 0.2)), 0.36, 0.12, M['glow'], body)
    gc = add(add(ax, mul(inner, DRUM_R + 0.04)), mul(u, 0.2 + DRUM_L / 2))   # the loading gate, on the inner side
    seg('drum_gate', add(gc, mul(u, -0.6)), add(gc, mul(u, 0.6)), 0.14, 1.0, M['frame'], body)
    ball('drum_gate_latch', S(0.2, 0.2, 0.2), P(*add(add(gc, mul(inner, 0.12)), mul(u, 0.45))), M['worn'], body,
         segs=8, rings=4)
    rod('top_strap', add(foot, mul(u, -0.25)), add(foot, mul(u, df + 0.35)), 0.36, M['frame'], body, verts=10)
    b1 = add(collar, mul(u, span * BEYOND))
    rod('barrel', add(foot, mul(u, df + 0.2)), b1, 0.5, M['steel'], body)
    rod('muzzle', b1, add(b1, mul(u, 0.55)), 0.66, M['worn'], body)
    rod('collar_ring', add(collar, mul(u, -0.35)), add(collar, mul(u, 0.35)), 0.8, M['worn'], body, verts=16)
    return b1


def revolver(body, M, foot, collar, u, n, w, inner, span):
    """The first launcher's look (S5-P-GR9, its barrel extended in C-GR23) on the agreed mount (the user, 2026-12-17:
    "Going back to how originally accepted grenade launcher looked. What if we take that drum with that barrell, extend
    that barrell and add a support underneath that runs alongside the barrel back to the drum and inside that support
    we put one strip of this yellow light thing"): a short, wide revolving cylinder, fluted, the chambers in its face,
    the barrel in line with its top chamber; a plain, thick barrel with a ring at the breech, a front sight and a
    muzzle ring, extended (REV_BEYOND); under it a support beam from the cylinder's face (below its axis) to just
    behind the muzzle, clamped to the barrel twice, a slot down each side with the launcher's one amber light inside;
    the collar round barrel and support together; a top strap over the cylinder. Returns the muzzle's back."""
    ax = add(foot, mul(n, -(REV_R - 0.5)))           # the cylinder's axis, the barrel in line with its top chamber
    c0, c1 = 0.25, 0.25 + REV_L                      # its back and front, along the barrel from the hinge
    rod('drum_plate', add(ax, mul(u, c0 - 0.3)), add(ax, mul(u, c0)), REV_R, M['frame'], body, verts=24)
    rod('drum', add(ax, mul(u, c0 + 0.04)), add(ax, mul(u, c1)), REV_R, M['worn'], body, verts=24)
    for i in range(6):
        t = math.radians(60 * i)
        o = add(mul(n, math.cos(t)), mul(w, math.sin(t)))
        if i:                                        # the top chamber is behind the barrel
            f = add(add(ax, mul(o, REV_R * 0.6)), mul(u, c1))
            rod(f'drum_chamber{i}', add(f, mul(u, -0.02)), add(f, mul(u, 0.05)), 0.3, M['rubber'], body, verts=10)
        o = add(mul(n, math.cos(t + math.pi / 6)), mul(w, math.sin(t + math.pi / 6)))
        c = add(ax, mul(o, REV_R - 0.12))            # the flutes, between the chambers
        rod(f'drum_flute{i}', add(c, mul(u, c0 + 0.35)), add(c, mul(u, c1 - 0.35)), 0.2, M['rubber'], body, verts=8)
    gc = add(add(ax, mul(inner, REV_R + 0.04)), mul(u, (c0 + c1) / 2))   # the loading gate, on the inner side
    seg('drum_gate', add(gc, mul(u, -0.5)), add(gc, mul(u, 0.5)), 0.14, 0.9, M['frame'], body)
    seg('top_strap', add(add(foot, mul(u, c0 - 0.3)), mul(n, 0.66)), add(add(foot, mul(u, c1 + 0.45)), mul(n, 0.66)),
        0.55, 0.3, M['frame'], body)
    b1 = add(collar, mul(u, span * REV_BEYOND))
    rod('barrel_breech', add(foot, mul(u, c1 + 0.04)), add(foot, mul(u, c1 + 0.5)), 0.64, M['frame'], body)
    rod('barrel', add(foot, mul(u, c1 + 0.5)), b1, 0.5, M['steel'], body)
    rod('muzzle', b1, add(b1, mul(u, 0.45)), 0.64, M['worn'], body)
    seg('barrel_sight', add(add(b1, mul(u, -0.95)), mul(n, 0.5)), add(add(b1, mul(u, -0.55)), mul(n, 0.5)), 0.16, 0.5,
        M['frame'], body)
    off = -(0.5 + 0.08 + SUPPORT_H / 2)              # the support's centre line, under the barrel's
    p0, p1 = add(add(foot, mul(u, c1)), mul(n, off)), add(add(b1, mul(u, -0.5)), mul(n, off))
    seg('barrel_support', p0, p1, SUPPORT_W, SUPPORT_H, M['frame'], body)
    for sgn, nm in ((1, 'o'), (-1, 'i')):            # the slot down each side, the light inside it
        q0, q1 = add(add(p0, mul(u, 0.45)), mul(w, sgn * SUPPORT_W / 2)), add(add(p1, mul(u, -0.35)), mul(w, sgn * SUPPORT_W / 2))
        seg(f'barrel_slot_{nm}', q0, q1, 0.06, 0.36, M['rubber'], body)
        seg(f'barrel_light_{nm}', q0, q1, 0.1, 0.2, M['glow'], body)
    lo = 0.5 + 0.08 + SUPPORT_H                       # the support's underside, below the barrel's axis
    for i, k in enumerate((0.45, 0.82)):              # the clamps round barrel and support
        c = lerp(p0, p1, k)
        c = add(c, mul(n, -off + (0.6 - lo) / 2))
        seg(f'barrel_clamp{i}', add(c, mul(u, -0.17)), add(c, mul(u, 0.17)), SUPPORT_W + 0.62, 0.6 + lo + 0.06, M['worn'],
            body)
    c = add(collar, mul(n, (0.68 - lo - 0.1) / 2))    # the collar, round both
    seg('collar_ring', add(c, mul(u, -0.35)), add(c, mul(u, 0.35)), 1.4, 0.68 + lo + 0.1, M['worn'], body)
    return b1


def module(body, M, foot, collar, u, n, w, inner, span):
    """An under-barrel launcher on the agreed mount (the design, grenadier.md: "think of an under-barrel grenade
    launcher such as the M4A1's"; the user, 2026-12-17, on the drum and barrel launchers: "Ok this honestly looks
    ridiculous. Let's scrap the drum. Scrap the current barrell. Look up M4A1 grenadier launcher and let's go from
    there. The whole drum and barrell idea looks outright phallic at this point"). The compact, single-shot kind:
    short and wide-bored, nothing round at its back. A flat-sided receiver hinged at the strut's foot, holding the
    firing mechanism (the trigger line comes down the strut), one small amber ready light on its outer side, a latch
    by its front; a short, wide tube from it through the collar, its rear half in a ribbed guard, its muzzle just past
    the sleeve's front (MOD_BEYOND), ending in a plain ring; the tube swings out to the inner side to load (where the
    left hand reaches), on a hinge at the receiver's inner front edge. The sights are on the sleeve (mount()).
    Returns the muzzle's back."""
    r0, r1 = -0.95, 1.05                             # the receiver along the barrel from the hinge: back, front
    rc = add(foot, mul(n, -0.12))                    # its centre line, a little under the barrel's
    seg('recv', add(rc, mul(u, r0)), add(rc, mul(u, r1)), 1.25, 1.55, M['frame'], body)
    seg('recv_rail', add(add(rc, mul(u, r0 + 0.1)), mul(n, 0.82)), add(add(rc, mul(u, r1 - 0.1)), mul(n, 0.82)),
        0.7, 0.14, M['worn'], body)
    seg('recv_light', add(add(rc, mul(u, r0 + 0.35)), add(mul(w, 0.63), mul(n, 0.3))),
        add(add(rc, mul(u, r0 + 1.05)), add(mul(w, 0.63), mul(n, 0.3))), 0.08, 0.2, M['glow'], body)
    seg('recv_latch', add(add(rc, mul(u, r1 - 0.45)), add(mul(w, 0.66), mul(n, -0.35))),
        add(add(rc, mul(u, r1 - 0.05)), add(mul(w, 0.66), mul(n, -0.35))), 0.12, 0.32, M['worn'], body)
    hp = add(add(foot, mul(u, r1 - 0.05)), mul(inner, 0.66))    # the tube's hinge, on the inner side
    rod('barrel_hinge', add(hp, mul(n, -0.55)), add(hp, mul(n, 0.55)), 0.13, M['worn'], body, verts=8)
    b1 = add(collar, mul(u, span * MOD_BEYOND))
    rod('barrel', add(foot, mul(u, r1)), b1, MOD_R, M['steel'], body, verts=18)
    g1 = r1 + (length(sub(b1, foot)) - r1) * 0.5     # the ribbed guard over the tube's rear half
    rod('barrel_guard', add(foot, mul(u, r1)), add(foot, mul(u, g1)), MOD_R + 0.07, M['frame'], body, verts=18)
    for i in range(4):
        k = r1 + 0.3 + (g1 - r1 - 0.6) * i / 3
        rod(f'barrel_rib{i}', add(foot, mul(u, k - 0.07)), add(foot, mul(u, k + 0.07)), MOD_R + 0.13, M['worn'], body,
            verts=18)
    rod('muzzle', b1, add(b1, mul(u, 0.3)), MOD_R + 0.07, M['worn'], body, verts=18)
    rod('collar_ring', add(collar, mul(u, -0.35)), add(collar, mul(u, 0.35)), MOD_R + 0.28, M['worn'], body, verts=16)
    return b1


def mount(body, M, elbow, hand, angle=ANGLE, style='closed', launcher='drum'):
    """The agreed mount (2026-12-17), with the user's additions on O-GR52 and C-GR62: the trigger with the hand (inside
    a closed sleeve, A; or the hand out in front on a stick with the fire button under the thumb, B: "maybe we can
    have the hand be free on the end of the tube holding onto some joystick-type thing with button to shoot under the
    thumb"); a revolving drum under the barrel's line, its loading gate on the inner side, where the left hand
    reaches ("a drum that probably gets loaded from the side of the other hand"); and, so the gun tells the unit from
    the Agent, the amber light moved off the sleeve to the drum and made bigger, its windows showing the grenades'
    lights beside the barrel's base ("maybe the yellow light thing should be bigger and along side the base of the
    barrel"); the trigger line coiled down the strut; the barrel's reach C-GR62's."""
    d = unit(sub(hand, elbow))                       # along the level forearm
    side = perp(d, (0, -1, 0))                       # square to it, outward (the hinge pins' axis)
    inner = mul(side, -1)                            # toward the body's middle and the left hand
    grip = style == 'grip'
    for nm in ('farm_strut_r', 'wrist_cuff_r') + (() if grip else ('hand_r',)):   # inside the sleeve now
        o = bpy.data.objects.get(nm)
        if o:
            bpy.data.objects.remove(o, do_unlink=True)
    s0 = add(elbow, mul(d, 0.45))
    s1, r1 = (add(hand, mul(d, -0.75)), SLEEVE_R - 0.08) if grip else (add(hand, mul(d, 1.15)), SLEEVE_R - 0.15)
    sleeve(body, M, s0, s1, SLEEVE_R + 0.05, r1, side, not grip)
    top = add(add(elbow, mul(d, STRUT_AT)), (0, 0, -SLEEVE_R))            # the strut's head, under the sleeve
    collar = add(add(hand, mul(d, 0.9)), (0, 0, -SLEEVE_R - COLLAR_DROP))  # under the sleeve's front (A), the grip (B)
    run = math.hypot(collar[0] - top[0], collar[1] - top[1])
    foot = (top[0], top[1], collar[2] - run * math.tan(math.radians(angle)))
    # the strut: a fixed outer cylinder and a rod sliding out of it, perfectly vertical
    mid = add(top, (0, 0, -1.6))
    box('strut_head', S(1.1, 1.1, 0.5), P(*add(top, (0, 0, -0.1))), M['frame'], body, bevel=0.1 * SU)
    rod('strut_outer', top, mid, 0.55, M['frame'], body)
    rod('strut_rod', mid, foot, 0.32, M['worn'], body)
    u = unit(sub(collar, foot))                      # along the barrel
    n = perp(u, (0, 0, 1))                           # square to it, upward
    w = cross(u, n)
    span = length(sub(collar, foot))
    chain('trigger_line', [add(add(top, mul(side, 0.75)), (0, 0, -0.2)), add(add(mid, mul(side, 0.95)), (0, 0, 0.3)),
                           add(add(mid, mul(side, 0.6)), (0, 0, -0.6)), add(add(foot, mul(side, 0.8)), mul(u, 0.5))],
          0.26, 0.26, M['rubber'], body)
    # the launcher, its frame hinged to the strut's foot
    build = {'revolver': revolver, 'module': module}.get(launcher, drum_launcher)
    b1 = build(body, M, foot, collar, u, n, w, inner, span)
    hl = {'revolver': 1.3, 'module': 0.85}.get(launcher, 0.75)
    if launcher == 'module':
        # the sights on the sleeve: a quadrant on its outer side by the front, a flat arc with range marks and a
        # pointer (the angle the strut has set); a folded ladder sight on top of its front
        qc = add(add(s1, mul(d, -0.9)), add(mul(side, r1 + 0.1), (0, 0, -0.15)))
        cyl('sleeve_quadrant', 0.62 * SU, 0.06 * SU, P(*qc), M['worn'], body, axis='Y', verts=16)
        for i in range(5):
            a = math.radians(-60 + 30 * i)
            mk = add(qc, add(mul(d, 0.55 * math.cos(a)), (0, 0, 0.55 * math.sin(a))))
            seg(f'sleeve_qmark{i}', add(mk, mul(side, 0.03)), add(mk, mul(side, 0.06)), 0.1, 0.1, M['rubber'], body)
        seg('sleeve_qpointer', add(qc, mul(side, 0.06)), add(add(qc, mul(side, 0.06)), add(mul(d, 0.5), (0, 0, 0.3))),
            0.08, 0.08, M['frame'], body)
        lb = add(add(s1, mul(d, -0.55)), (0, 0, r1 + 0.05))
        seg('sleeve_leaf', lb, add(lb, add(mul(d, -0.35), (0, 0, 0.45))), 0.55, 0.07, M['frame'], body)
    rod('hinge', add(foot, mul(side, hl)), add(foot, mul(side, -hl)), 0.36, M['frame'], body)
    rod('collar_pin', add(collar, mul(side, 0.95)), add(collar, mul(side, -0.95)), 0.24, M['frame'], body)
    if not grip:
        # A: the collar hung from a bracket under the sleeve's front
        rod('collar_bracket', add(collar, (0, 0, COLLAR_DROP)), add(collar, (0, 0, 0.45)), 0.32, M['frame'], body)
        return foot, collar, b1
    # B: the hand out in front of the sleeve, round a stick with the fire button under the thumb; a bracket from the
    # sleeve's front, under the fist, carries the stick's foot and, below, the barrel's collar; the fire line runs
    # back under the sleeve to the strut and down it
    g0 = (hand[0] - 0.15, hand[1], hand[2] - 1.3)     # the stick's foot, under the fist
    g1 = (hand[0] + 0.2, hand[1], hand[2] + 1.1)      # its top, under the thumb
    ball('grip_gimbal', S(0.5, 0.5, 0.38), P(*g0), M['frame'], body, segs=12, rings=6)
    rod('grip_stick', g0, g1, 0.33, M['steel'], body, verts=10)
    rod('grip_button', g1, add(g1, (0.05, 0, 0.22)), 0.21, M['worn'], body, verts=10)
    pin_out = add(collar, mul(side, 0.95))
    chain('grip_bracket', [add(s1, (0, 0, -r1 + 0.15)), add(g0, (-0.1, 0, -0.35)), add(pin_out, (0, 0, 0.1))],
          0.5, 0.4, M['frame'], body)
    chain('grip_line', [add(g0, (-0.3, 0, -0.3)), add(add(s1, mul(d, -1.2)), (0, 0, -r1 - 0.05)),
                        add(add(top, mul(side, 0.6)), (0, 0, -0.15))], 0.22, 0.22, M['rubber'], body)
    return foot, collar, b1


OLD_LEGS = ('thigh_{s}', 'knee_{s}', 'shin_{s}', 'boot_shaft_{s}', 'boot_{s}', 'hip_act_{s}', 'thigh_strut_{s}',
            'knee_act_{s}', 'shin_strut_{s}', 'thigh_cuff_{s}', 'shin_cuff_{s}', 'footplate_{s}', 'stilt_{s}', 'foot_{s}',
            'spring_{s}0', 'spring_{s}1', 'spring_{s}2', 'spring_{s}_j0', 'spring_{s}_j1')


def lerp(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def canon_legs(body, M, E, k=0.92):
    """The canon legs and stance (the user, 2026-12-16; style guide, Syndicate, Legs and stance; the painted N-GU7
    legs on S6-C-GU13, C-GR21, C-AG32), built anew in place of round 5's: the feet side by side, both legs alike;
    the hips extended and locked, the thighs near upright; the knees slightly bent; the shin sloping back to the
    ankle; the boot pitched toe-down on its footplate, the heel up; a post straight down from under the ball of the
    foot to a rubber pad on the ground; and a curved blade from the knee down behind the calf and the heel, bending
    forward into the pad's back. Front = +X, left = +Y, space units in the Body (z = 0 the old sole line; the
    ground at z = -E)."""
    gone = {n.format(s=side) for n in OLD_LEGS for side in 'lr'}
    for o in list(body.children):
        if o.name in gone:
            bpy.data.objects.remove(o, do_unlink=True)
    F, g = M['frame'], -E
    for side in 'lr':
        s = 1 if side == 'l' else -1
        hip, knee, ankle = (0.15, s * 1.7, 18.0), (1.0, s * 2.0, 10.2), (-2.1, s * 2.3, 2.7)
        heel, toe = (-2.5, s * 2.3, 2.4), (1.9, s * 2.4, 0.9)
        limb(f'thigh_{side}', hip, knee, 3.2 * k, 2.3 * k, M['cloth'], body, dr=1.08)
        joint(f'knee_{side}', knee, 1.15 * k, M['cloth'], body)
        limb(f'shin_{side}', knee, ankle, 2.3 * k, 1.5 * k, M['cloth'], body, dr=1.05)
        seg(f'boot_shaft_{side}', lerp(ankle, knee, 0.33), lerp(ankle, heel, 0.5), 2.1, 2.1, M['rubber'], body)
        seg(f'boot_{side}', heel, toe, 1.9, 2.0, M['rubber'], body, taper=0.55)
        u = unit(sub(toe, heel))
        nd = (u[2], 0.0, -u[0])                                   # square to the foot, downward
        plate0, plate1 = add(heel, mul(nd, 1.25)), add(toe, mul(nd, 0.8))
        seg(f'footplate_{side}', add(plate0, mul(u, -0.3)), add(plate1, mul(u, 0.4)), 2.6, 0.45, F, body)
        ball_x = 1.1
        top = lerp(plate0, plate1, (ball_x - plate0[0]) / (plate1[0] - plate0[0]))
        seg(f'post_{side}', top, (ball_x, s * 2.3, g + 0.6), 0.8, 0.8, F, body)
        box(f'foot_{side}', S(3.6, 2.2, 0.7), P(ball_x, s * 2.3, g), M['rubber'], body, bevel=0.2 * SU)
        hip_a, knee_a = (0.15, s * 3.8, 18.0), (1.0, s * 3.6, 10.2)
        cyl(f'hip_act_{side}', 1.0 * SU, 0.8 * SU, P(*hip_a), F, body, axis='Y', verts=14)
        seg(f'thigh_strut_{side}', hip_a, knee_a, 0.6, 0.6, F, body)
        cyl(f'knee_act_{side}', 0.9 * SU, 0.8 * SU, P(*knee_a), F, body, axis='Y', verts=14)
        chain(f'blade_{side}', [knee_a, (-1.6, s * 3.0, 6.2), (-3.5, s * 2.5, 2.4), (-3.9, s * 2.3, -1.4),
                                (-3.1, s * 2.3, -4.4), (-1.4, s * 2.3, g + 0.75), (0.0, s * 2.3, g + 0.7)],
              1.0, 0.75, F, body, taper=0.85)


def grenadier(root, angle=ANGLE, style='closed', launcher='drum'):
    """Round 5's Grenadier, the right forearm level in the sleeve of the new mount."""
    k = 0.92
    M, body = base(root, 7.0, k)
    belt(body, M)
    chain('bandolier', [(1.7, 3.4, 27.8), (2.4, 0.0, 23.6), (2.0, -3.2, 19.4)], 0.9, 0.5, M['leather'], body)
    for i, (x, y, z) in enumerate([(2.3, 2.3, 26.6), (2.6, 0.9, 24.8), (2.6, -0.6, 22.8), (2.4, -2.0, 21.0)]):
        ball(f'grenade{i}', S(0.75, 0.75, 0.75), P(x + 0.4, y, z), M['steel'], body, segs=10, rings=6)
        ball(f'grenade_light{i}', S(0.25, 0.25, 0.25), P(x + 1.1, y, z + 0.2), M['glow'], body, segs=8, rings=4)
    head(body, M)
    elbow, hand = (0.9, -5.0, 23.0), (5.6, -4.0, 23.0)
    exo_arm(body, M, 'r', k, elbow, hand)
    mount(body, M, elbow, hand, angle, style, launcher)
    exo_arm(body, M, 'l', k, (0.4, 4.8, 21.8), (2.2, 4.2, 17.2))
    canon_legs(body, M, 7.0, k)


# key, title, faction, build
UNITS = [
    ('grenadier', 'Grenadier', 'Syndicate', grenadier),
    ('grenadier_grip', 'Grenadier (hand on a grip)', 'Syndicate', lambda root: grenadier(root, style='grip')),
    ('grenadier_rev', 'Grenadier (the first launcher, a support under the barrel)', 'Syndicate',
     lambda root: grenadier(root, launcher='revolver')),
    ('grenadier_mod', 'Grenadier (an under-barrel launcher, 35 degrees)', 'Syndicate',
     lambda root: grenadier(root, launcher='module')),
    ('grenadier_mod20', 'Grenadier (an under-barrel launcher, 20 degrees)', 'Syndicate',
     lambda root: grenadier(root, angle=20.0, launcher='module')),
]
