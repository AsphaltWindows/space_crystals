"""Study 0003: a detail layer for 64 px per tile, added on top of study 0001's block-outs.

At 64 px per tile one art pixel is 1/64 of a tile (0.0156 BU), so a detail must be about 0.016 BU or more to
show: window panes, lights, a grille, door seams, fender flares, running boards, bed rails, vents, mirrors, an
antenna and hub caps. The block-out's shapes, colours and team-colour areas are kept.
"""
import math

import bpy
from stage import mat, box, tbox, cyl

R = math.radians
CABIN_SLOPE = math.atan((0.21 - 0.21 * 0.88) / 0.12)  # the cabin sides lean in by this angle

STYLE = {
    # seam: a darker line of the body colour; emblem: the door badge
    'A': {'seam': '#8f9693', 'emblem': '#2d3e5c'},
    'B': {'seam': '#3c4524', 'emblem': '#d8d4c0'},
    'C': {'seam': '#1a1d21', 'emblem': '#e3b322'},
}


def raptor_detail(style):
    root = bpy.data.objects['Root']
    tur = bpy.data.objects['Turret']
    body = bpy.data.materials['body']
    frame = bpy.data.materials['frame']
    glass = bpy.data.materials['glass']
    dark = mat('dark', '#121417', rough=0.8)
    seam = mat('seam', STYLE[style]['seam'], rough=0.7)
    emblem = mat('emblem', STYLE[style]['emblem'], rough=0.5)
    head = mat('headlight', '#fff6d8', emit='#fff1c4', emit_strength=1.6)
    tail = mat('taillight', '#a8231b', emit='#ff3a2a', emit_strength=0.9)

    # Cabin side windows (two panes a side), on the inward-leaning cabin sides.
    for s in (1, -1):
        for x0, ln in ((0.045, 0.085), (-0.085, 0.12)):
            box(f'sidewin{s}{x0}', (ln, 0.008, 0.062), (x0, s * 0.2045, 0.212), glass, root, rot=(s * CABIN_SLOPE, 0, 0))
    # Front: headlights, grille, and a bumper bar (C keeps its hazard bumpers).
    for s in (1, -1):
        box(f'headlight{s}', (0.014, 0.065, 0.03), (0.368, s * 0.15, 0.142), head, root)
        box(f'taillight{s}', (0.014, 0.05, 0.03), (-0.372, s * 0.17, 0.142), tail, root)
    box('grille', (0.012, 0.17, 0.05), (0.368, 0, 0.092), dark, root)
    if style != 'C':
        box('bumper_f', (0.035, 0.46, 0.035), (0.388, 0, 0.07), frame, root, bevel=0.006)
        box('bumper_r', (0.03, 0.46, 0.03), (-0.385, 0, 0.075), frame, root, bevel=0.006)
    # Sides: fender flares over the wheels, running boards between them, door seams, a badge.
    for s in (1, -1):
        for wx in (0.24, -0.23):
            tbox(f'flare{s}{wx}', (0.2, 0.03, 0.032), (wx, s * 0.226, 0.148), frame, root, tx=0.78, bevel=0.004)
        box(f'step{s}', (0.28, 0.03, 0.014), (0.005, s * 0.233, 0.082), frame, root)
        for sx in (0.135, -0.005, -0.135):
            box(f'seam{s}{sx}', (0.012, 0.006, 0.105), (sx, s * 0.2215, 0.074), seam, root)
        cyl(f'badge{s}', 0.024, 0.006, (0.065, s * 0.2235, 0.105), emblem, root, axis='Y', verts=12)
        # Mirrors at the front corners of the cabin.
        box(f'mirror{s}', (0.022, 0.032, 0.03), (0.112, s * 0.226, 0.232), frame, root)
    # Hood: two vents in the seam colour (black ones read as holes); a centre seam.
    for s in (1, -1):
        box(f'vent{s}', (0.05, 0.06, 0.004), (0.245, s * 0.1, 0.238), seam, root)
    box('hoodseam', (0.2, 0.012, 0.004), (0.23, 0, 0.238), seam, root)
    # Bed: rails round the edge and two ribs, so it reads as an open bed.
    for s in (1, -1):
        box(f'bedrail{s}', (0.18, 0.018, 0.026), (-0.27, s * 0.211, 0.228), body, root)
    box('tailgate', (0.018, 0.44, 0.026), (-0.351, 0, 0.228), body, root)
    for x in (-0.3, -0.235):
        box(f'rib{x}', (0.014, 0.4, 0.007), (x, 0, 0.228), seam, root)
    # Roof: an antenna at the rear left corner.
    cyl('antenna', 0.009, 0.16, (-0.165, 0.15, 0.38), dark, root, verts=6)
    # Wheels: a dark centre cap on each hub.
    for o in [o for o in bpy.data.objects if o.name.endswith('_hub')]:
        x, y, z = o.location
        cyl(o.name + '_cap', 0.016, 0.008, (x, y + (0.006 if y > 0 else -0.006), z), dark, root, axis='Y', verts=8)
    # Turret: a sight box on the pod's left side, a seam across its top.
    box('sight', (0.06, 0.026, 0.036), (0.03, 0.098, 0.065), frame, tur, rot=(0, R(-6), 0))
    box('podseam', (0.012, 0.172, 0.004), (-0.03, 0, 0.13), seam, tur, rot=(0, R(-6), 0))
    # C: its team-colour door panels sat flush with the body; bring them proud so they show.
    if style == 'C':
        for s in (1, -1):
            d = bpy.data.objects.get(f'door{s}')
            if d:
                d.location.y = s * 0.226
                d.location.z = 0.1
