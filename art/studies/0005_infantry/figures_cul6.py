"""Study 0005, Cults round 6: the Disciple, the Cults' spell caster.

The design (factions/cults/units/disciple.md): trained from a single Recruit at the Cathedral, it "ties into the Cults
lore of figures who rise by consuming Space Crystals"; no weapon; it channels Shroud, a cloud centred on it, standing
still, and casts Mirage, four illusions of itself. LightInfantry, 27 su across, the Recruit's four augmented looks.

The user (2026-12-16): "Save the hoods for disciples maybe I like them" (C2-P-RH1, C2-N-RH1). So, on the base Recruit's
body (figures_cul4's base look): the hood and shawl in player colour in place of the head wrap and scarf; the sash and
the trouser patch kept, as on every Cults infantry unit; and a caster's prop, in three variants:
- disciple_staff: a tall staff of old wood held upright in the right hand, a raw crystal bound to its top;
- disciple_hands: a raw crystal cradled in both hands before the chest;
- disciple_lantern: a staff with a hook at the top, a small scrap-metal cage hanging from it with a glowing crystal
  inside.
And on the sash, cloth bags of sand (the user): the sand it throws for Shroud.
The crystal is the cyan of every approved Cults look. Built at 35 su (head top). Front = +X, left = +Y, space units.
"""
import figures_cul3
import figures_cul4 as c4
from figures import P, S, seg
from figures_cul2 import mats
from stage import ball, box

BASE_H = 35
LEAN = 0.6
HANG_L = ((0.5, 4.9, 21.6), (1.3, 4.75, 16.5))  # the left arm hanging, as the Gunner's
STAFF_FOOT, STAFF_TOP = (1.6, -6.6, 0.0), (0.6, -6.1, 36.5)  # at the right side, clear of the body on screen
STAFF_ARM = ((0.0, -5.6, 22.9), None)  # the right elbow; the hand on the staff at 18.5 su


def staff_at(z):
    t = z / STAFF_TOP[2]
    return tuple(f + t * (tp - f) for f, tp in zip(STAFF_FOOT, STAFF_TOP))


def crystal(root, M, base, scale=1.0, up=(0, 0, 1)):
    """A raw crystal: a long shard along `up` and three shorter ones around it."""
    for i, (d, length, thick) in enumerate([(up, 2.6, 1.1), ((0.5, 0.45, 0.8), 1.8, 0.8),
                                            ((-0.45, -0.5, 0.8), 1.6, 0.7), ((0.3, -0.4, -0.5), 1.2, 0.6)]):
        figures_cul3.shard(f'focus{i}', base, d, length * scale, thick * scale, M, root)


def disciple(root, key, arms):
    figures_cul3.LOOKS[key] = dict(c4.look(LEAN, arms), hood=True)
    figures_cul3.recruit(root, key)
    M = mats()
    bags(root, M)
    return M


def bags(root, M):
    """Cloth bags of sand on the sash, at the front and on the right side, which face the camera (the user,
    2026-12-16: "some cloth bags on this waist presumably with some sand to use the shroud with")."""
    for i, (x, y, z, s) in enumerate(((2.5, 2.3, 15.6, 0.9), (2.6, -2.2, 15.5, 1.0), (0.7, -4.1, 15.4, 0.95))):
        ball(f'bag{i}', S(1.15 * s, 1.0 * s, 1.5 * s), P(x, y, z), M['sack'], root, segs=12, rings=6)
        ball(f'bag_neck{i}', S(0.5 * s, 0.5 * s, 0.45 * s), P(x + 0.05, y, z + 1.45 * s), M['sack'], root, segs=8,
             rings=4)
        seg(f'bag_cord{i}', (x + 0.05, y, z + 1.6 * s), (x - 0.1, y * 0.95, 17.4), 0.22, 0.22, M['rope'], root)


def staff(root, M, top=STAFF_TOP):
    seg('staff', STAFF_FOOT, top, 0.8, 0.8, M['wood'], root, taper=0.8)
    for i, z in enumerate((top[2] - 1.6, top[2] - 0.7)):  # the bindings under the head
        x, y, _ = staff_at(z)
        box(f'binding{i}', S(1.2, 1.2, 0.7), P(x, y, z), M['wrap'], root)


def disciple_staff(root):
    M = disciple(root, 'disciple_staff', {'r': (STAFF_ARM[0], staff_at(18.5)), 'l': HANG_L})
    staff(root, M)
    crystal(root, M, (STAFF_TOP[0], STAFF_TOP[1], STAFF_TOP[2] - 0.5), 1.05)


def disciple_hands(root):
    M = disciple(root, 'disciple_hands', {'r': ((0.4, -4.6, 21.8), (4.2, -1.0, 22.2)),
                                          'l': ((0.4, 4.6, 21.8), (4.2, 1.0, 22.2))})
    crystal(root, M, (4.9, 0.0, 23.2), 1.15)


def disciple_lantern(root):
    top = (0.6, -6.1, 35.0)
    M = disciple(root, 'disciple_lantern', {'r': (STAFF_ARM[0], staff_at(18.5)), 'l': HANG_L})
    staff(root, M, top)
    hook = (top[0] + 2.0, top[1] + 0.4, top[2] + 0.4)
    seg('hook', top, hook, 0.6, 0.6, M['wood'], root)
    seg('chain', hook, (hook[0], hook[1], hook[2] - 1.4), 0.2, 0.2, M['rust'], root)
    cx, cy, cz = hook[0], hook[1], hook[2] - 3.0  # the cage: plates top and bottom, four bars
    for name, z in (('cage_top', cz + 1.5), ('cage_bottom', cz - 1.5)):
        box(name, S(1.9, 1.9, 0.25), P(cx, cy, z), M['rust'], root)
    for i, (dx, dy) in enumerate(((0.8, 0.8), (0.8, -0.8), (-0.8, 0.8), (-0.8, -0.8))):
        seg(f'cage_bar{i}', (cx + dx, cy + dy, cz - 1.5), (cx + dx, cy + dy, cz + 1.5), 0.2, 0.2, M['rust'], root)
    crystal(root, M, (cx, cy, cz - 1.0), 0.6)


# key, title, faction, build, height (su)
UNITS = [
    ('disciple_staff', 'Disciple, crystal staff', 'Cults', disciple_staff, 35),
    ('disciple_hands', 'Disciple, crystal in its hands', 'Cults', disciple_hands, 35),
    ('disciple_lantern', 'Disciple, crystal lantern', 'Cults', disciple_lantern, 35),
]
