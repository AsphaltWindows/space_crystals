"""Study 0005, Colonists round 3: the Legionnaire's head.

The user (2026-12-16), on round 2: "L2-N-LR looks close though"; "Let's make the skull shape a little more reliable
[relatable, I read] as well... And maybe give them a helmet". So round 2's body and pose (figures_col2.body) with a
new head: a skull closer to a human's, high and rounded and only a little longer at the back (round 2's swept back
into a tall cone), in three versions: bare; an open-faced helmet of the suit's pearl armour, with cheek guards and a
low crest in player colour along the top; and a closed helmet with a dark visor band the eyes glow through. The
holstered gun moves lower on the back, its top well below the shoulders: something rising past the shoulder is the
Slinger's tell (factions/colonists/units/slinger_missile.md > Look), and it did in five of round 2's six paintings.
The look (skin, suit, colours) comes from L2-N-LR, given to the painters as a reference (prompts_col3/).

Built at 35 su (BASE_H) and scaled to 38.5 su. Front = +X, left = +Y, space units.
"""
import figures_col2 as c2
from figures import P, S, seg
from figures_r2 import SU, R
from stage import mat, box, ball

BASE_H = 35


# The skull: one egg, its back end a little raised; the helmets are the same egg, scaled up and shifted.
EGG_C, EGG_R, EGG_T = (0.4, 0, 32.4), (2.35, 1.6, 2.45), 15


def skull(root, M):
    """High and rounded, about 10% longer front to back than figures_r2's human head and as tall."""
    ball('head', S(*EGG_R), P(*EGG_C), M['skin'], root, segs=20, rings=12, rot=(0, R(EGG_T), 0))


def eyes(root, M):
    for s in (1, -1):
        ball(f'eye{s}', S(0.38, 0.45, 0.28), P(2.45, s * 0.7, 32.2), M['eyes'], root, segs=8, rings=4)


def gun(root, M):
    """Holstered low on the back, from below the left shoulder blade to the right hip, muzzle down."""
    seg('holstered_gun', (-3.0, 2.6, 23.4), (-3.2, -2.0, 18.4), 3.0, 2.6, M['gun'], root)
    seg('gun_muzzle', (-3.2, -2.0, 18.4), (-3.3, -2.9, 17.2), 2.0, 2.0, M['gun'], root)


def open_helmet(root, M):
    """A pearl shell over the top and back of the skull down to the brow, cheek guards, a crest in player colour."""
    c, r = (0.15, 0, 32.85), (2.54, 1.8, 2.57)
    ball('helmet', S(*r), P(*c), M['suit'], root, segs=24, rings=14, rot=(0, R(EGG_T), 0))
    ball('crest', S(2.3, 0.28, 2.95), P(*c), M['tc'], root, segs=24, rings=14, rot=(0, R(EGG_T), 0))
    for s in (1, -1):
        box(f'cheek{s}', S(1.8, 0.4, 2.2), P(1.1, s * 1.65, 30.6), M['suit'], root, bevel=0.15 * SU)


def closed_helmet(root, M):
    """A pearl shell over the whole head; a dark visor across the front at eye level, the eyes glowing on it."""
    ball('helmet', S(2.6, 1.85, 2.65), P(*EGG_C), M['suit'], root, segs=24, rings=14, rot=(0, R(EGG_T), 0))
    ball('visor', S(1.0, 1.55, 0.42), P(2.35, 0, 32.25), M['visor'], root, segs=20, rings=8)
    for s in (1, -1):
        ball(f'eye{s}', S(0.2, 0.3, 0.12), P(3.3, s * 0.55, 32.25), M['eyes'], root, segs=8, rings=4)


def legionnaire(root, look):
    M = c2.mats()
    M['visor'] = mat('visor', '#221c30', rough=0.25, metal=0.3)
    c2.body(root, M)
    skull(root, M)
    if look == 'closed':
        closed_helmet(root, M)
    else:
        eyes(root, M)
        if look == 'open':
            open_helmet(root, M)
    gun(root, M)


# key, title, faction, build, height (su)
UNITS = [
    ('legionnaire_bare', 'Legionnaire (Sabre), bare head', 'Colonists', lambda r: legionnaire(r, 'bare'), 38.5),
    ('legionnaire_open', 'Legionnaire (Sabre), open helmet', 'Colonists', lambda r: legionnaire(r, 'open'), 38.5),
    ('legionnaire_closed', 'Legionnaire (Sabre), closed helmet', 'Colonists', lambda r: legionnaire(r, 'closed'), 38.5),
]
