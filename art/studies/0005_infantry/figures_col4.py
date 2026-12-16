"""Study 0005, Colonists round 4: a shorter head and a thinner tail.

The user (2026-12-16), on round 3: "Those heads are still a bit too long. Also the tail is too thick". So the skull
is now a human's length (figures_r2's head, a little narrower), not an egg longer at the back; the helmets follow it;
the tail is 40% thinner at the root (1.3 su), tapering the same way. Round 3's body, pose and gun otherwise
(figures_col2.body, figures_col3.gun). The paintings come from Pro edits of round 3's (prompts_col4e/), with this
block-out's head as the target outline in one of each pair.

Built at 35 su (BASE_H) and scaled to 38.5 su. Front = +X, left = +Y, space units.
"""
import figures_col2 as c2
import figures_col3 as c3
from figures_r2 import SU
from stage import mat, box, ball

BASE_H = 35
SKULL_C, SKULL_R = (0.45, 0, 32.3), (2.1, 1.6, 2.4)  # figures_r2's human head: (0.4, 0, 32.4), (2.15, 1.75, 2.5)
TAIL_W = 1.3


def skull(root, M):
    ball('head', S_(SKULL_R), P_(SKULL_C), M['skin'], root, segs=20, rings=12)


def eyes(root, M):
    for s in (1, -1):
        ball(f'eye{s}', S_((0.38, 0.45, 0.28)), P_((2.25, s * 0.68, 32.2)), M['eyes'], root, segs=8, rings=4)


def open_helmet(root, M):
    """The pearl shell over the top and back of the skull to the brow, cheek guards, a crest in player colour."""
    c = (0.2, 0, 32.75)
    ball('helmet', S_((2.3, 1.8, 2.5)), P_(c), M['suit'], root, segs=24, rings=14)
    ball('crest', S_((2.1, 0.28, 2.85)), P_(c), M['tc'], root, segs=24, rings=14)
    for s in (1, -1):
        box(f'cheek{s}', S_((1.8, 0.4, 2.2)), P_((1.1, s * 1.65, 30.6)), M['suit'], root, bevel=0.15 * SU)


def closed_helmet(root, M):
    """A pearl shell over the whole head; a dark visor across the front at eye level, the eyes glowing on it."""
    ball('helmet', S_((2.35, 1.8, 2.65)), P_(SKULL_C), M['suit'], root, segs=24, rings=14)
    ball('visor', S_((1.0, 1.55, 0.42)), P_((2.2, 0, 32.25)), M['visor'], root, segs=20, rings=8)
    for s in (1, -1):
        ball(f'eye{s}', S_((0.2, 0.3, 0.12)), P_((3.15, s * 0.55, 32.25)), M['eyes'], root, segs=8, rings=4)


def legionnaire(root, look):
    M = c2.mats()
    M['visor'] = mat('visor', '#221c30', rough=0.25, metal=0.3)
    c2.body(root, M, tail_w=TAIL_W)
    skull(root, M)
    if look == 'closed':
        closed_helmet(root, M)
    else:
        eyes(root, M)
        if look == 'open':
            open_helmet(root, M)
    c3.gun(root, M)


def S_(v):
    from figures import S
    return S(*v)


def P_(v):
    from figures import P
    return P(*v)


# key, title, faction, build, height (su)
UNITS = [
    ('legionnaire_bare4', 'Legionnaire (Sabre), bare head', 'Colonists', lambda r: legionnaire(r, 'bare'), 38.5),
    ('legionnaire_open4', 'Legionnaire (Sabre), open helmet', 'Colonists', lambda r: legionnaire(r, 'open'), 38.5),
    ('legionnaire_closed4', 'Legionnaire (Sabre), closed helmet', 'Colonists', lambda r: legionnaire(r, 'closed'), 38.5),
]
