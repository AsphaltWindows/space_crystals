"""Study 0005, Colonists round 5: the Legionnaire's two forms, as pairs.

The user (2026-12-16), on L3-N-LC1 and its gun fixes: "I think the gun needs to be smaller and we probably need to
make the images in pairs. 1 holding rifle 1 holding sword. I like the new tail. The sword can be a bit longer maybe?
I'm not sure or a smoother shape". The sword form comes from Pro edits of L3-N-LC1 (prompts_col5e/: a compact gun at
the hip; the blade smoother, longer, or both). This is the rifle form (factions/colonists/units/legionnaire_rifle.md):
round 4's body, closed helmet and thin tail (figures_col4), holding its gun in both hands at the ready, at waist
height, pointing forward; the gun compact, about as long as the forearm and a little thicker, a faint violet glow at the muzzle. Its
sabre hangs sheathed at the right hip along the thigh, the hilt up by the hip, so it shows from this camera (the left
hip faces away): the sheathed sabre is what tells a Legionnaire (Rifle) from a Slinger (Rifle) (legionnaire_sabre.md
> Look). Both weapons ride on one mount at the right hip: the gun in the sword form, the sabre in the rifle form.

Built at 35 su (BASE_H) and scaled to 38.5 su. Front = +X, left = +Y, space units.
"""
import figures_col2 as c2
import figures_col4 as c4
from figures import P, S, seg, chain
from stage import mat, box, ball

BASE_H = 35


def gun(root, M):
    """The compact gun in both hands, pointing forward and a little down."""
    seg('gun_body', (2.6, -1.9, 21.8), (7.0, -1.1, 21.4), 1.5, 1.9, M['gun'], root)
    seg('gun_barrel', (7.0, -1.1, 21.4), (8.3, -0.9, 21.3), 1.1, 1.1, M['gun'], root)
    seg('gun_grip', (3.4, -1.85, 21.0), (3.1, -1.9, 19.6), 0.6, 0.9, M['gun'], root)
    ball('gun_muzzle', S(0.35, 0.35, 0.35), P(8.45, -0.9, 21.3), M['blade'], root, segs=8, rings=4)


def sheathed_sabre(root, M):
    """The sabre in a pearl scabbard hanging from the right hip along the thigh, its hilt up and forward."""
    box('hip_mount', S(1.2, 0.8, 1.2), P(1.0, -3.6, 16.6), M['gun'], root)
    seg('sheath_hilt', (1.6, -4.0, 17.2), (2.6, -3.9, 19.6), 0.8, 0.8, M['gun'], root)
    chain('scabbard', [(1.6, -4.0, 17.2), (0.6, -4.5, 13.2), (-0.6, -4.9, 9.4), (-2.2, -5.2, 6.0)], 1.5, 0.6,
          M['suit'], root, taper=0.6)


def rifle(root):
    M = c2.mats()
    M['visor'] = mat('visor', '#221c30', rough=0.25, metal=0.3)
    c2.body(root, M, tail_w=c4.TAIL_W, sabre=False)
    c4.skull(root, M)
    c4.closed_helmet(root, M)
    c2.arm(root, M, 'r', (0.0, -5.2, 22.6), (3.3, -1.9, 20.4))
    c2.arm(root, M, 'l', (3.2, 3.4, 22.6), (6.0, -1.0, 21.0))
    gun(root, M)
    sheathed_sabre(root, M)


# key, title, faction, build, height (su)
UNITS = [
    ('legionnaire_rifle5', 'Legionnaire (Rifle)', 'Colonists', rifle, 38.5),
]
