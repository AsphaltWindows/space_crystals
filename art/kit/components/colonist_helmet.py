"""The Colonist's helmet (component): the closed pearl helmet over the head, with its dark visor and the two glowing
eyes behind it, the grey-blue snout below the visor, the cheek guards down to the jaw and a rounded fin at each
temple. Every Colonist soldier wears it (the Legionnaire, the Slinger).

Look: the views the user approved on 2026-12-18 (assets.md > The Colonist's views approved). Measured on them (base
su, the figure 35 tall): the dome's top at 35.0, widest (1.8 each side, the fins) at 32.6, the visor a dark band
round the front at 32.0 to 33.0 with the brow dipping to it in the middle, the eyes small and bright pale cyan, the
snout tapering to a rounded point at 30.4, the cheek guards narrowing to an angled jaw at 30.3; from the side the
cranium runs from 2.0 behind the head's axis, the face juts to 2.8 in front of it, and the back stops at 31.7 above
the nape, where the neck shows. A faint seam runs over the crown and down the back (the back view; the front has none).

All of it hangs on the `head` joint. Places in base su at the biped's rest pose: front +X, the figure's left +Y.
"""

from kit.components.forms import ell, field, mesh, paint, ramp, surface

PEARL, VISOR, SEAM, SKIN = 0, 1, 2, 3
RES = 0.06               # a finer surface than the body's: the head is small and seen close in the views

# The visor: a band round the front of the face, its top dipping to a point under the brow in the middle, its back
# ends tapering to a point at the temples. By x (su): (x, bottom, top).
SNOUT = [(30.3, 0.1), (30.7, 0.32), (31.4, 0.5), (32.2, 0.62)]   # half the snout's width below the visor, by z
VISOR_BAND = [(1.0, 32.55, 32.6), (1.6, 32.15, 32.95), (2.2, 32.05, 33.0), (2.9, 32.05, 33.0)]


def shell_elems():
    """The helmet's shell: the cranium, the face jutting forward under the brow, the cheek guards narrowing to an
    angled jaw. The back stops above the nape, where the neck shows."""
    e = [
        ell((0.3, 0, 32.95), (2.3, 1.75, 2.05)),          # cranium, reaching forward over the brow in one curve
        ell((1.4, 0, 32.3), (1.4, 1.3, 1.0)),             # the face, under the brow
        ell((2.0, 0, 30.7), (0.38, 0.4, 0.34)),           # the jaw's point
        ell((1.95, 0, 31.45), (0.62, 0.5, 0.95), (0, -10, 0)),   # the snout, blended into the face
    ]
    for s in (1, -1):
        e.append(ell((1.35, s * 0.7, 31.4), (1.0, 0.38, 0.9), (s * 12, 0, -s * 30)))   # cheek guard, closing to the jaw
    return e


def paint_shell(c, n):
    if c.x > VISOR_BAND[0][0] and n.x > -0.3:
        lo, hi = (ramp(c.x, [(x, v[k]) for x, *v in VISOR_BAND]) for k in (0, 1))
        hi -= 0.22 * max(0.0, 1 - abs(c.y) / 0.45)        # the brow's point
        lo += 0.12 * max(0.0, 1 - abs(c.y) / 0.6)         # the snout rises into it
        if lo < c.z < hi:
            return VISOR
        if c.x > 1.4 and n.x > 0.2 and c.z < lo and abs(c.y) < ramp(c.z, SNOUT):
            return SKIN                                     # the snout, between the cheek guards
    if abs(c.y) < 0.045 and c.z > 32.3 and c.x < 0.6:
        return SEAM                                         # the seam over the crown and down the back
    return PEARL


def build(sk, M):
    """The helmet on the skeleton `sk` (rest pose), hung on the `head` joint; returns its meshes."""
    U = sk.u
    out = []

    def put(name, bm, mats):
        o = mesh(U, name, bm, mats)
        sk.attach(o, 'head')
        out.append(o)
        return o

    shell = field(U, 'helmet', shell_elems(), res=RES)
    paint(shell, paint_shell)
    hit = surface(shell)
    put('helmet', shell, [M['pearl'], M['visor'], M['suit'], M['skin']])
    for side, s in (('l', 1), ('r', -1)):
        put(f'fin_{side}', field(U, 'fin_' + side, [ell((0.3, s * 1.66, 32.45), (0.55, 0.28, 0.98), (s * -8, -40, s * -15))],
                                 res=RES), [M['pearl']])
        p, nrm = hit((9.0, s * 0.6, 32.48), (-1, 0, 0))
        eye = p - nrm * 0.03                               # on the visor, just sunk into it
        put(f'eye_{side}', field(U, 'eye_' + side, [ell(eye, (0.1, 0.2, 0.13), (0, 0, s * 25))], res=0.03), [M['eyes']])
        put(f'eye_halo_{side}', field(U, 'eye_halo_' + side, [ell(eye - nrm * 0.05, (0.08, 0.34, 0.24),
                                                                    (0, 0, s * 25))], res=0.04), [M['eye_halo']])
    return out
