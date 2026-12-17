"""Study 0005, Colonists round 13: the Slinger's cage launcher at its full size, the cage behind the back when stowed.

The user, 2026-12-16, chose the cage of round 12 ("I like the cage. The orb looks like it would be rather
uncomfortable"), then on the pair L10-P-SM13 + L5-N-LG23: the player-colour band should sit as on the upright one, just
behind the mouths ("I like the one on the right"); and on the upright one's small launcher: "I see it's just really
small!. I think it should be the bigger one with the cage behind his back" ("on the upright ones the whole thing
really is just half as big as on the one where it's being used").

So the launcher is the raised painting's: about 19 su long when scaled, half the figure's height. Its barrels are
thicker than round 12's, and the cage is a wider section behind them, joined by a collar. Stowed upright, the mouths
stand a little higher than round 12's and the cage hangs behind the back. The hinge sits on the barrels at the
shoulder; the grip and the band keep bt_1's distances behind the mouths. Raised, the launcher swings forward on that hinge, the cage going back
behind the shoulders.
Built at 35 su (BASE_H) and scaled to 38.5 su, as the Legionnaire. Front = +X, left = +Y, space units.
"""
import math

import bpy

import figures_col2 as c2
import figures_col4 as c4
import figures_col6 as c6
import figures_col10 as c10
import figures_col12 as c12
from figures import P, S, seg
from stage import ball, box, mat

BASE_H = 35
HINGE = (-3.1, 4.4, 28.9)     # on the barrels, behind the top of the left shoulder
TO_COLLAR = 2.4               # from the hinge down the launcher to the collar between the cage and the barrels
BARRELS_LEN = 11.3            # from the collar to the mouths
CAGE_LEN = 6.0
# Round 14 (the user, on the pair L10-P-SM19 + L5-N-LG43: "I like the dark handle. And the slightly thinner launcher
# barrels" of the upright one): the barrels as LG43 painted them, about 1.2 su across when scaled.
BARREL_R, BARREL_OFF = 0.53, 0.63
CAGE_R = 1.75
# The grip is a fixed part: it keeps its distance behind the mouths in both forms (the user: "The grip should stay a
# constant distance from the end of the barrel though"). The raised hand (L10-P-SM19) grips about 1.9 times as far
# behind the mouths as the band's middle, which is about 3 su: 4.45 and 2.8 here, before the scale of 1.1 (round 14;
# round 13 had the grip at 3.7, right under the band: "somewhat differently distanced from the player color band").
GRIP_BACK, BAND_BACK = 4.45, 2.8
HANDLE_AT = -TO_COLLAR + BARRELS_LEN - GRIP_BACK  # the grip, along from the hinge towards the mouths
HANDLE_OUT = 3.4                                  # and how far it stands out in front
TILT_MISSILE = 62


def at(tilt, s, k=0.0, y=0.0):
    """The point s along the launcher from the hinge (towards the mouths), k out in front, y to the left."""
    d, f = c12.frame(tilt)
    return tuple(p + s * a + k * b + (y if i == 1 else 0.0) for i, (p, a, b) in enumerate(zip(HINGE, d, f)))


def launcher(root, M, tilt, lit):
    tube = c12.tube
    c0 = -TO_COLLAR                    # the collar
    front = c0 + BARRELS_LEN           # the mouths
    rear = c0 - CAGE_LEN               # the cage's rear end
    # the cage: a ring at each end, five ribs, the glowing core
    tube('L_cage_rear', at(tilt, rear), at(tilt, rear + 0.6), CAGE_R, M['suit'], root)
    tube('L_cage_front', at(tilt, c0 - 0.6), at(tilt, c0), CAGE_R, M['suit'], root)
    tube('L_cage_core', at(tilt, rear + 0.4), at(tilt, c0 - 0.4), 1.0, M['core'], root)
    for i in range(5):
        a = math.radians(90 + 72 * i)
        k, y = (CAGE_R - 0.25) * math.cos(a), (CAGE_R - 0.25) * math.sin(a)
        tube(f'L_cage_rib{i}', at(tilt, rear + 0.5, k, y), at(tilt, c0 - 0.5, k, y), 0.24, M['suit'], root)
    # the collar, the three barrels, the band just behind the mouths, the mouths
    tube('L_collar', at(tilt, c0), at(tilt, c0 + 1.0), 1.6, M['suit'], root)
    for i, a in enumerate((90, 210, 330)):
        k, y = BARREL_OFF * math.cos(math.radians(a)), BARREL_OFF * math.sin(math.radians(a))
        tube(f'L_barrel{i}', at(tilt, c0 + 0.5, k, y), at(tilt, front, k, y), BARREL_R, M['suit'], root)
        ball(f'L_mouth{i}', S(0.38, 0.38, 0.38), P(*at(tilt, front + 0.03, k, y)), M['blade'] if lit else M['gun'],
             root, segs=10, rings=5)
    tube('L_band', at(tilt, front - BAND_BACK - 0.4), at(tilt, front - BAND_BACK + 0.4), 1.28, M['tc'], root)
    # the hinge on its mount behind the shoulder, and the handle
    ball('L_hinge', S(0.8, 0.95, 0.8), P(*HINGE), M['gun'], root)
    box('L_mount', S(1.2, 1.2, 1.8), P(-2.4, 4.3, 27.6), M['gun'], root)
    seg('L_handle_arm', at(tilt, HANDLE_AT, 1.2), at(tilt, HANDLE_AT, HANDLE_OUT), 0.45, 0.45, M['gun'], root)
    seg('L_handle', at(tilt, HANDLE_AT - 0.7, HANDLE_OUT), at(tilt, HANDLE_AT + 0.7, HANDLE_OUT), 0.6, 0.6, M['gun'], root)


def base(root, tilt, lit):
    M = c2.mats()
    M['visor'] = mat('visor', '#221c30', rough=0.25, metal=0.3)
    M['core'] = mat('core', '#e2d2ff', emit='#b48cff', emit_strength=3)
    c2.body(root, M, tail_w=c4.TAIL_W, sabre=False)
    c4.skull(root, M)
    c4.closed_helmet(root, M)
    launcher(root, M, tilt, lit)
    return M


def missile(root):
    M = base(root, TILT_MISSILE, True)
    c2.arm(root, M, 'l', (2.0, 7.2, 23.8), at(TILT_MISSILE, HANDLE_AT, HANDLE_OUT))
    c2.arm(root, M, 'r', (0.0, -5.4, 22.2), (1.2, -4.0, 18.4))
    c10.holstered_rifle(root, M)


def rifle(root):
    M = base(root, 0, False)
    c2.arm(root, M, 'r', (0.7, -5.8, 22.5), (4.3, -2.4, 26.0))  # as the Legionnaire (Rifle), figures_col6
    c2.arm(root, M, 'l', (3.9, 1.9, 23.9), (7.6, -2.0, 26.7))
    c6.rifle(root, M)


def rifle_launcher(root):
    """The rifle form with the body unseen and casting no shadow: the launcher alone, whole, and its shadow, to set
    into the painting L5-N-LG23 behind its painted figure (the block-out's body is not quite the painted one, so the
    painting decides what is in front)."""
    rifle(root)
    for o in bpy.data.objects:
        if o.type == 'MESH' and o.name != 'Ground' and not o.name.startswith('L_'):
            o.visible_camera = False
            o.visible_shadow = False


# key, title, faction, build, height (su)
UNITS = [
    ('slinger_missile13', 'Slinger (Missile), full-size cage launcher', 'Colonists', missile, 38.5),
    ('slinger_rifle13', 'Slinger (Rifle), full-size cage launcher', 'Colonists', rifle, 38.5),
    ('slinger_rifle13_launcher', 'Slinger (Rifle), the launcher alone', 'Colonists', rifle_launcher, 38.5),
]
