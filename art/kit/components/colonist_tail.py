"""The Colonist's tail (component): slim, tapering, the grey-blue scaled skin of the neck, from a pearl collar at the
base of the spine, just above the seat. Every Colonist has it.

Look: the views the user approved on 2026-12-18 (assets.md > The Colonist's views approved), with the user's earlier
words (insights.md > The Colonists' heads and tails, Where the tail starts): slim and tapering ("the tail is too
thick"), rooted "at the base of the spine, just above the seat, not at the waist", arcing out and curving down to a
thin tip on the ground. Its line, measured on the views (base su): from the root it drops behind the right thigh,
leaves it at about knee height going out to the right and back, and comes down to rest on the ground outside the
right foot, its tip at about 8.2 su to the right and 7.2 behind; seen from above it runs back and curves to the right.

The tube hangs on its own `tail` joint at the root (a child of the pelvis), so a run can swing it; the collar is part
of the suit's band round the hips and hangs on the pelvis. Places in base su at the biped's rest pose: front +X, the
figure's left +Y.
"""
from kit import geo
from kit.components.forms import ell, field, mesh

ROOT = (-1.75, 0.0, 18.1)            # in the pearl collar at the foot of the band round the hips (the views)
PATH = [ROOT, (-2.6, -0.5, 16.9), (-3.5, -1.5, 14.6), (-4.6, -3.1, 12.3), (-6.2, -5.4, 10.0), (-7.3, -7.3, 8.0),
        (-7.85, -8.4, 6.0), (-7.95, -8.8, 4.0), (-7.6, -8.6, 2.0), (-7.2, -8.2, 0.35)]
RADIUS = (0.68, 0.22)                 # at the root and at the tip
JOINTS = [('tail', ROOT, 'pelvis')]  # the extra joint the tail needs on the biped's skeleton


def build(sk, M):
    """The tail on the skeleton `sk` (rest pose; it needs the joint in JOINTS); returns its meshes."""
    U = sk.u
    tube = geo.tube('tail', [U.p(q) for q in PATH], U.s(RADIUS[0]), U.s(RADIUS[1]), M['skin'], segs=16, steps=6,
                    power=0.8)
    sk.attach(tube, 'tail')
    tip = mesh(U, 'tail_tip', field(U, 'tail_tip', [ell(PATH[-1], (RADIUS[1],) * 3)], res=0.05), [M['skin']])
    sk.attach(tip, 'tail')
    x, y, z = ROOT
    collar = mesh(U, 'tail_collar', field(U, 'tail_collar', [ell((x + 0.15, y, z), (0.55, 0.95, 0.95))], res=0.06),
                  [M['pearl']])
    sk.attach(collar, 'pelvis')
    return [tube, tip, collar]
