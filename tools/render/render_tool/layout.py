"""The rows of a part's sheets: unit facings and building orientation classes, and the stage's projection.

Plain Python, no Blender. Blender's axes: +X east, +Y north, +Z up; the sim's +y points south
(`artifacts/director/art/contract.md > Space`).
"""
import math

PX_PER_GU = 64           # artifacts/director/art/contract.md > Space: 1 native px = 1 su
FACINGS = {'infantry': 16, 'vehicle': 32, 'aircraft': 32}
TURRET_FACINGS = 32
CLASSES = ('infantry', 'vehicle', 'aircraft', 'building')

# The sim's `Orientation::ALL` (crates/sim/src/symmetry.rs), in its order: `(xx, xy, yx, yy)` maps a sim offset
# `(x, y)` to `(xx·x + xy·y, yx·x + yy·y)`.
ORIENTATIONS = (
    (1, 0, 0, 1),
    (0, -1, 1, 0),
    (-1, 0, 0, -1),
    (0, 1, -1, 0),
    (-1, 0, 0, 1),
    (0, 1, 1, 0),
    (1, 0, 0, -1),
    (0, -1, -1, 0),
)

# The side letters of each `SymmetryType` (crates/sim/src/defs/structures.rs): top, right, bottom, left.
SYMMETRIES = ('AAAA', 'AAAB', 'AABB', 'ABAB', 'AABC', 'ABAC', 'ABCD')

# The outward normal of each side, in sim axes: top (north), right (east), bottom (south), left (west).
_SIDE_NORMALS = ((0, -1), (1, 0), (0, 1), (-1, 0))


def heading_deg(i, n):
    """The sim heading of facing `i` of `n`, degrees (0 east, growing clockwise on screen)."""
    return i * 360.0 / n


def facing_matrix(i, n):
    """The 3×3 matrix (rows) turning the model for facing `i` of `n`: by −heading about +Z."""
    a = -math.radians(heading_deg(i, n))
    c, s = math.cos(a), math.sin(a)
    return ((c, -s, 0.0), (s, c, 0.0), (0.0, 0.0, 1.0))


def apply_orientation(o, v):
    xx, xy, yx, yy = o
    x, y = v
    return (xx * x + xy * y, yx * x + yy * y)


def placed_letters(symmetry, o):
    """The letters on the top, right, bottom and left sides after orientation `o`."""
    out = [None] * 4
    for side, normal in enumerate(_SIDE_NORMALS):
        out[_SIDE_NORMALS.index(apply_orientation(o, normal))] = symmetry[side]
    return ''.join(out)


def orientation_rows(symmetry):
    """`(row_of, representatives)`: the row of each of the eight orientations, and each row's representative
    orientation (the first in `ORIENTATIONS` putting those letters on those sides)."""
    rows, row_of, reps = {}, [], []
    for o in ORIENTATIONS:
        key = placed_letters(symmetry, o)
        if key not in rows:
            rows[key] = len(reps)
            reps.append(o)
        row_of.append(rows[key])
    return row_of, reps


def orientation_matrix(o):
    """The 3×3 matrix (rows) of sim orientation `o` in Blender's axes (Blender's y is the sim's −y)."""
    xx, xy, yx, yy = o
    return ((float(xx), float(-xy), 0.0), (float(-yx), float(yy), 0.0), (0.0, 0.0, 1.0))


def height_px_per_gu(phi_deg):
    """The screen lift of 1 GU of height, native px: PX_PER_GU × cot φ."""
    return PX_PER_GU / math.tan(math.radians(phi_deg))


def project(p, phi_deg):
    """A world point's `[dx, dy, h]`: its ground position's offset from the origin's projection in native px
    (right, down), and its height as screen lift in native px."""
    x, y, z = p
    return [PX_PER_GU * x, -PX_PER_GU * y, z * height_px_per_gu(phi_deg)]


def screen(p, phi_deg):
    """A world point's position on screen relative to the origin's projection, native px (right, down)."""
    dx, dy, h = project(p, phi_deg)
    return dx, dy - h


def to_light(azimuth_deg, elevation_deg):
    az, el = math.radians(azimuth_deg), math.radians(elevation_deg)
    return (math.cos(az) * math.cos(el), math.sin(az) * math.cos(el), math.sin(el))


def shadow_point(p, light):
    """Where point `p` casts its shadow on the ground, along the direction away from the light."""
    x, y, z = p
    k = z / light[2]
    return (x - k * light[0], y - k * light[1], 0.0)
