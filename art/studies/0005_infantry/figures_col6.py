"""Study 0005, Colonists round 6: the Legionnaire (Rifle) fires its gun from the shoulder.

The user (2026-12-16), after round 5: "I kike [like] the LC5 sword" (the sword form is L3-N-LC5), then "I want the
gun to be something that's shot from the shoulder (2 hands)". Read as a rifle braced against the shoulder, not a
launcher resting on top of it: an over-the-shoulder launcher is the Slinger's tell, and both Legionnaire and Slinger
"hold a rifle" (slinger_missile.md > Look). The design's gun is "bulky, not too long but thick" and clunky
(legionnaire_rifle.md, slinger_rifle.md); the user wanted it smaller than L3-N-LC3's launcher. Here: a short, thick
rifle with a stock, raised to the right shoulder and aimed forward, the right hand on the grip, the left under the
front of the rifle; the sabre sheathed at the right hip as in round 5 (figures_col5).

Built at 35 su (BASE_H) and scaled to 38.5 su. Front = +X, left = +Y, space units.
"""
import figures_col2 as c2
import figures_col4 as c4
import figures_col5 as c5
from figures import P, S, seg
from stage import mat, ball

BASE_H = 35


def rifle(root, M):
    """A short, thick, clunky rifle at the right shoulder, aimed forward, its stock in the shoulder pocket."""
    seg('rifle_stock', (2.0, -2.35, 26.9), (4.0, -2.25, 27.4), 1.0, 1.7, M['gun'], root)
    seg('rifle_body', (3.8, -2.2, 27.5), (8.6, -2.1, 27.6), 1.7, 2.1, M['gun'], root)
    seg('rifle_barrel', (8.6, -2.1, 27.75), (10.4, -2.1, 27.75), 1.2, 1.2, M['gun'], root)
    seg('rifle_grip', (4.5, -2.25, 26.7), (4.2, -2.3, 25.5), 0.6, 0.9, M['gun'], root)
    ball('rifle_muzzle', S(0.4, 0.4, 0.4), P(10.6, -2.1, 27.75), M['blade'], root, segs=8, rings=4)


def legionnaire(root):
    M = c2.mats()
    M['visor'] = mat('visor', '#221c30', rough=0.25, metal=0.3)
    c2.body(root, M, tail_w=c4.TAIL_W, sabre=False)
    c4.skull(root, M)
    c4.closed_helmet(root, M)
    c2.arm(root, M, 'r', (0.7, -5.8, 22.5), (4.3, -2.4, 26.0))   # elbow down by the ribs, hand on the grip
    c2.arm(root, M, 'l', (3.9, 1.9, 23.9), (7.6, -2.0, 26.7))    # across the chest, hand under the front
    rifle(root, M)
    c5.sheathed_sabre(root, M)


# key, title, faction, build, height (su)
UNITS = [
    ('legionnaire_rifle6', 'Legionnaire (Rifle)', 'Colonists', legionnaire, 38.5),
]
