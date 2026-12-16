"""Study 0005, Cults round 4: the Militant and the Gunner, armed Recruits.

The user (2026-12-16): "The training into militant/gunner should primarily be a question of arming", so both are the
Recruit's body and clothes, the base look picked (C2-N-RE5: the head wrap wound snugly with no loose tail, the thick
scarf, the sash, the patch), with a weapon and its ammunition. This round arms the unaugmented body; the augmented
bodies (C3-P-RC, C3-P-RM, C3-P-RB2) follow once the weapons are agreed.

The design (factions/cults/units/militant.md, gunner.md):
- Militant: the generic grunt with "the cheapest available equipment that still works"; low damage at a high rate,
  at ground and air. A cheap light automatic: a short, crude rifle of rusty scrap and old wood, a curved magazine,
  held together with wire and cloth, a rope sling; a spare magazine in the sash.
- Gunner: "the more expensive, harder-to-manufacture high-calibre rifles", anti-materiel, slow to reload; the slowest
  walker, weighed down by it. The designer's reading: "a long, heavy rifle out of proportion to its body, the one
  well-made object on an otherwise poorly equipped figure". A thick barrel with a big muzzle brake, a folded bipod, a
  box magazine, a scope, dark steel and oiled wood; big brass cartridges on a strap across the chest. Its length keeps
  to the drawn-size rule (core/art_direction.md: thin parts may overhang the 27 su Silhouette by up to 8 su, a reach of
  21.5 su), so it is out of proportion by its bulk more than by its length.
Both hold the weapon at the ready, low at the hip, pointing forward (the default pose; user: "Let's just have default
poses it's enough").

Built at 35 su (head top) on figures_cul3's Recruit. Front = +X, left = +Y, space units.
"""
import math

import figures_cul3
from figures import P, S, seg, chain
from figures_cul2 import mats
from figures_r2 import ANKLES, HIPS, KNEES, R
from stage import mat, box

BASE_H = 35


def look(lean, arms):
    """The base Recruit's body (figures_cul2: thin, slightly stooped) with the arms where the weapon needs them."""
    return dict(k=0.88, arm=0.9, lean=lean, drop=0.3, bare=False, shards=False, veins=False, tail=False,
                hips=(HIPS['l'], HIPS['r']), knees=(KNEES['l'], KNEES['r']), ankles=(ANKLES['l'], ANKLES['r']),
                arms=arms)


def axis(butt, muzzle):
    """A weapon's axis: A(t, off) is the point t su from the butt towards the muzzle, offset by off; and its length."""
    d = [m - b for b, m in zip(butt, muzzle)]
    n = math.sqrt(sum(c * c for c in d))
    u = [c / n for c in d]
    return (lambda t, off=(0, 0, 0): tuple(b + t * c + o for b, c, o in zip(butt, u, off))), n


def part(name, A, t0, t1, w, d, m, root, off=(0, 0, 0), taper=1.0):
    seg(name, A(t0, off), A(t1, off), w, d, m, root, taper=taper)


def along(pts, s):
    """The point at the fraction s of a polyline's length."""
    lens = [math.dist(a, b) for a, b in zip(pts, pts[1:])]
    d = s * sum(lens)
    for (a, b), n in zip(zip(pts, pts[1:]), lens):
        if d <= n:
            return tuple(x + (y - x) * d / n for x, y in zip(a, b))
        d -= n
    return pts[-1]


# The Militant: the rifle's butt against the right hip, the right hand on the grip, the left under the fore-end.
figures_cul3.LOOKS['militant'] = look(0.8, {'r': ((-0.4, -5.3, 21.6), (3.95, -2.9, 19.8)),
                                           'l': ((4.6, 1.2, 22.0), (8.9, -2.4, 19.45))})


def moved(p, d):
    return tuple(a + b for a, b in zip(p, d))


def militant_rifle(root, M, d=(0, 0, 0)):
    """The Militant's cheap rifle held low at the hip, moved by d (figures_cul5 moves it with the body)."""
    A, n = axis(moved((-0.8, -3.0, 21.2), d), moved((15.2, -2.2, 19.4), d))
    part('stock', A, 0, 4.2, 1.1, 1.7, M['wood'], root, taper=0.8)
    part('receiver', A, 4.2, 9.6, 1.2, 1.7, M['rust'], root)
    part('fore_end', A, 9.6, 12.6, 1.2, 1.3, M['wood'], root)
    for i, t in enumerate((10.2, 11.9)):
        part(f'binding{i}', A, t, t + 0.5, 1.45, 1.55, M['wrap'], root)
    part('barrel', A, 12.6, n, 0.55, 0.55, M['rust'], root, off=(0, 0, 0.15))
    seg('grip', A(5.0, (0, 0, -0.6)), A(5.0, (-0.5, 0, -2.3)), 0.8, 1.0, M['wood'], root)
    chain('mag', [A(7.8, (0, 0, -0.6)), A(7.8, (0.5, 0, -2.2)), A(7.8, (1.5, 0, -3.7))], 0.8, 1.3, M['rust'], root)
    chain('sling', [A(0.6, (0, -0.1, -0.85)), moved((4.8, -3.5, 16.2), d), moved((9.6, -3.0, 16.8), d),
                    A(12.2, (0, 0, -0.7))], 0.45, 0.45, M['rope'], root)


def militant(root):
    figures_cul3.recruit(root, 'militant')
    M = mats()
    militant_rifle(root, M)
    box('spare_mag', S(0.6, 0.9, 2.4), P(2.75, 2.0, 18.7), M['rust'], root, rot=(0, R(-10), 0))



# The Militant at port arms, my variant after self-review: held low, the brown rifle is lost against the dark trousers
# at 64 px; across the chest it shows against the light tunic, and its outline differs from the Gunner's.
figures_cul3.LOOKS['militant_port'] = look(0.8, {'r': ((0.6, -5.2, 22.5), (3.3, -1.6, 19.9)),
                                                'l': ((1.6, 5.2, 21.8), (3.9, 2.0, 25.8))})


def militant_port(root):
    figures_cul3.recruit(root, 'militant_port')
    M = mats()
    A, n = axis((2.2, -3.3, 16.6), (3.6, 4.6, 31.0))
    fwd = (0.55, 0, 0)  # the rifle's belly faces forward, away from the chest
    part('stock', A, 0, 4.2, 1.1, 1.7, M['wood'], root, taper=0.8)
    part('receiver', A, 4.2, 9.6, 1.2, 1.7, M['rust'], root)
    part('fore_end', A, 9.6, 12.6, 1.2, 1.3, M['wood'], root)
    for i, t in enumerate((10.2, 11.9)):
        part(f'binding{i}', A, t, t + 0.5, 1.45, 1.55, M['wrap'], root)
    part('barrel', A, 12.6, n, 0.55, 0.55, M['rust'], root)
    seg('grip', A(5.0, fwd), A(5.0, (1.9, 0, -0.6)), 0.8, 1.0, M['wood'], root)
    chain('mag', [A(7.8, fwd), A(7.8, (1.9, 0, 0.2)), A(7.8, (3.4, 0, 1.2))], 0.8, 1.3, M['rust'], root)
    chain('sling', [A(0.6, (0.4, 0, -0.4)), (4.6, -0.6, 18.0), (5.0, 2.6, 22.6), A(12.2, (0.6, 0, 0))],
          0.45, 0.45, M['rope'], root)
    box('spare_mag', S(0.6, 0.9, 2.4), P(2.75, 2.0, 18.7), M['rust'], root, rot=(0, R(-10), 0))


# The Gunner: leaning back a little against the weight; the stock under the right arm, the left hand under the
# receiver's front.
figures_cul3.LOOKS['gunner'] = look(0.5, {'r': ((-1.6, -5.4, 22.2), (2.3, -3.25, 19.5)),
                                         'l': ((4.0, 1.1, 21.8), (7.8, -2.8, 18.95))})


def gunner(root):
    figures_cul3.recruit(root, 'gunner')
    M = mats()
    steel = mat('steel', '#33373b', rough=0.35, metal=0.6)
    oiled = mat('oiled_wood', '#4e3420', rough=0.45)
    brass = mat('brass', '#b08a3a', rough=0.35, metal=0.8)
    A, n = axis((-3.2, -3.4, 21.6), (20.0, -2.4, 17.6))
    part('butt_pad', A, 0, 0.4, 1.4, 2.7, M['leather'], root)
    part('stock', A, 0.4, 5.2, 1.3, 2.6, oiled, root, taper=0.8)
    part('receiver', A, 5.2, 11.0, 1.5, 2.0, steel, root)
    part('scope', A, 6.0, 10.0, 0.95, 0.95, steel, root, off=(0, 0, 1.55))
    part('scope_bell', A, 10.0, 10.8, 1.25, 1.25, steel, root, off=(0, 0, 1.55))
    seg('grip', A(5.9, (0, 0, -0.9)), A(5.9, (-0.6, 0, -2.6)), 0.85, 1.1, oiled, root)
    seg('mag', A(8.2, (0, 0, -0.9)), A(8.2, (0.2, 0, -3.6)), 0.95, 1.6, steel, root)
    part('handguard', A, 11.0, 14.5, 1.25, 1.35, steel, root)
    part('barrel', A, 14.5, n - 1.9, 0.85, 0.85, steel, root)
    part('muzzle_brake', A, n - 1.9, n, 1.45, 1.3, steel, root)
    for s in (1, -1):
        seg(f'bipod{s}', A(14.4, (0, s * 0.45, -0.75)), A(19.8, (0, s * 0.45, -0.75)), 0.3, 0.3, steel, root)
    strap = [(0.3, 3.0, 28.0), (2.5, 1.3, 25.6), (3.0, -1.1, 21.8), (2.3, -3.3, 18.8)]
    chain('bandolier', strap, 0.95, 0.35, M['leather'], root)
    for i, s in enumerate((0.25, 0.42, 0.59, 0.76)):
        x, y, z = along(strap, s)
        seg(f'round{i}', (x + 0.3, y, z - 0.7), (x + 0.3, y, z + 0.9), 0.5, 0.5, brass, root, taper=0.55)



# The Gunner with the rifle over its right shoulder (the user, 2026-12-16: "Big gun should go over the shoulder by
# default I think"): it rests on the shoulder at its balance point, the barrel back and up behind, the right hand on
# the grip in front, the left arm hanging; the bipod folded. Leaning forward a little under the weight.
GS_LEAN = 0.8
GS_EL = math.radians(35)
_S = (0.7, -3.5, 29.9)  # where the rifle rests on the right shoulder
_U = (-math.cos(GS_EL), -0.03, math.sin(GS_EL))  # from the butt towards the muzzle: back and up
GS_TOP = (math.sin(GS_EL), 0, math.cos(GS_EL))  # the rifle's top side (the scope); its belly is the opposite
GS_BUTT = tuple(s - 12.0 * u for s, u in zip(_S, _U))
GS_MUZZLE = tuple(s + 11.56 * u for s, u in zip(_S, _U))


def _side(k):
    return tuple(k * c for c in GS_TOP)


GS_HAND = axis(GS_BUTT, GS_MUZZLE)[0](5.9, _side(-1.75))
figures_cul3.LOOKS['gunner_shoulder'] = look(GS_LEAN, {'r': ((1.4, -4.7, 21.9), GS_HAND),
                                                      'l': ((0.5, 4.9, 21.6), (1.3, 4.75, 16.5))})


GS_STRAP = [(0.3, 3.0, 28.0), (2.5, 1.3, 25.6), (3.0, -1.1, 21.8), (2.3, -3.3, 18.8)]


def shoulder_rifle(root, M, d=(0, 0, 0)):
    """The Gunner's heavy rifle over the right shoulder, moved by d (figures_cul5 moves it with the shoulder)."""
    steel = mat('steel', '#33373b', rough=0.35, metal=0.6)
    oiled = mat('oiled_wood', '#4e3420', rough=0.45)
    A, n = axis(moved(GS_BUTT, d), moved(GS_MUZZLE, d))
    part('butt_pad', A, 0, 0.4, 1.4, 2.7, M['leather'], root)
    part('stock', A, 0.4, 5.2, 1.3, 2.6, oiled, root, taper=0.8)
    part('receiver', A, 5.2, 11.0, 1.5, 2.0, steel, root)
    part('scope', A, 6.0, 10.0, 0.95, 0.95, steel, root, off=_side(1.55))
    part('scope_bell', A, 10.0, 10.8, 1.25, 1.25, steel, root, off=_side(1.55))
    seg('grip', A(5.9, _side(-0.9)), A(5.9, _side(-2.6)), 0.85, 1.1, oiled, root)
    seg('mag', A(8.2, _side(-0.9)), A(8.2, _side(-3.4)), 0.95, 1.6, steel, root)
    part('handguard', A, 11.0, 14.5, 1.25, 1.35, steel, root)
    part('barrel', A, 14.5, n - 1.9, 0.85, 0.85, steel, root)
    part('muzzle_brake', A, n - 1.9, n, 1.45, 1.3, steel, root)
    for s in (1, -1):
        part(f'bipod{s}', A, 14.4, 19.8, 0.3, 0.3, steel, root,
             off=tuple(a + b for a, b in zip(_side(-0.75), (0, s * 0.45, 0))))


def cartridges(root, M, strap):
    """Big brass cartridges on a leather strap across the chest."""
    brass = mat('brass', '#b08a3a', rough=0.35, metal=0.8)
    chain('bandolier', strap, 0.95, 0.35, M['leather'], root)
    for i, s in enumerate((0.25, 0.42, 0.59, 0.76)):
        x, y, z = along(strap, s)
        seg(f'round{i}', (x + 0.3, y, z - 0.7), (x + 0.3, y, z + 0.9), 0.5, 0.5, brass, root, taper=0.55)


def gunner_shoulder(root):
    figures_cul3.recruit(root, 'gunner_shoulder')
    M = mats()
    shoulder_rifle(root, M)
    cartridges(root, M, GS_STRAP)


# key, title, faction, build, height (su)
UNITS = [
    ('militant', 'Militant, unaugmented', 'Cults', militant, 35),
    ('gunner', 'Gunner, unaugmented', 'Cults', gunner, 35),
    ('militant_port', 'Militant at port arms, unaugmented', 'Cults', militant_port, 35),
    ('gunner_shoulder', 'Gunner, rifle over the shoulder, unaugmented', 'Cults', gunner_shoulder, 35),
]
