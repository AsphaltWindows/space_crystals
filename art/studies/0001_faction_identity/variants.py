"""Study 0001: three identity directions per faction, each on the faction's fast light vehicle.

The four vehicles are peers by design (factions/colonists/units/lancer.md): GDO Raptor 48x32 su,
Syndicate Assault Bike 56x32 su, Cults Seeker 56x40 su, Colonists Lancer 48x32 su.
Block-outs only: shapes, palette, materials and where team colour sits. Front = +X, 1 BU = 64 su.
"""
import math
from stage import (mat, team_mat, empty, tbox, box, prism, cyl, ball, wheel)
from meta import VARIANT_META

R = math.radians


def rider(name, loc, suit, helmet, parent, lean=0.0, visor=None):
    x, y, z = loc
    tbox(name + '_torso', (0.07, 0.085, 0.11), (x, y, z), suit, parent, tx=0.8, ty=0.85, bevel=0.01,
         rot=(0, R(lean), 0))
    ball(name + '_head', (0.034, 0.032, 0.034), (x + 0.012, y, z + 0.135), helmet, parent, segs=10, rings=6)
    if visor:
        box(name + '_visor', (0.012, 0.045, 0.018), (x + 0.04, y, z + 0.128), visor, parent)


# ---------------------------------------------------------------------------------------------- GDO: Raptor
def raptor(style):
    root = empty('Root')
    tire = mat('tire', '#1c1d20', rough=0.9)
    if style == 'A':  # Corporate white
        body = mat('body', '#d9dcd6', rough=0.35, metal=0.05)
        frame = mat('frame', '#3b4046', rough=0.6)
        glass = mat('glass', '#1f2e38', rough=0.15)
        tc = team_mat(rough=0.35)
        bev = 0.022
    elif style == 'B':  # Military olive
        body = mat('body', '#5f6c3b', rough=0.85)
        frame = mat('frame', '#3a4027', rough=0.85)
        glass = mat('glass', '#2a3330', rough=0.3)
        tc = team_mat(rough=0.8)
        bev = 0.006
    else:  # Contractor charcoal
        body = mat('body', '#30343a', rough=0.6, metal=0.15)
        frame = mat('frame', '#1f2226', rough=0.7)
        glass = mat('glass', '#202a33', rough=0.2)
        haz = mat('hazard', '#e3b322', rough=0.5)
        tc = team_mat(rough=0.5)
        bev = 0.012
    hub = frame
    for i, (x, y) in enumerate([(0.24, 0.2), (0.24, -0.2), (-0.23, 0.2), (-0.23, -0.2)]):
        wheel(f'w{i}', (x, y, 0.075), 0.075, 0.07, tire, hub, root)
    tbox('chassis', (0.74, 0.44, 0.11), (0, 0, 0.07), frame if style != 'A' else body, root, tx=0.98, bevel=bev)
    tbox('hood', (0.24, 0.44, 0.06), (0.24, 0, 0.18), body, root, tx=0.9, dx=-0.01, bevel=bev)
    tbox('cabin', (0.34, 0.42, 0.12), (-0.03, 0, 0.18), body, root, tx=0.8, ty=0.88, dx=-0.01, bevel=bev)
    tbox('windshield', (0.02, 0.34, 0.075), (0.115, 0, 0.205), glass, root, rot=(0, R(-28), 0))
    box('bed', (0.18, 0.44, 0.05), (-0.27, 0, 0.18), body, root, bevel=bev)
    # Turret: launcher pod on a ring over the rear of the cabin.
    tur = empty('Turret', (-0.1, 0, 0.30), root)
    cyl('ring', 0.075, 0.03, (0, 0, 0.015), frame, tur, verts=16)
    pod_m = tc if style in ('A',) else body
    tbox('pod', (0.22, 0.17, 0.1), (0.0, 0, 0.03), pod_m, tur, tx=0.95, bevel=bev * 0.6, rot=(0, R(-6), 0))
    box('pod_face', (0.012, 0.15, 0.08), (0.112, 0, 0.042), frame, tur)
    for j, (yy, zz) in enumerate([(-0.04, 0.065), (0.04, 0.065), (-0.04, 0.1), (0.04, 0.1)]):
        cyl(f'tube{j}', 0.016, 0.01, (0.12, yy, zz), mat('tube', '#0c0c0e', rough=0.9), tur, axis='X', verts=8)
    if style == 'A':
        for s in (1, -1):
            box(f'stripe{s}', (0.5, 0.006, 0.03), (0.0, s * 0.223, 0.135), tc, root)
        box('lightbar', (0.04, 0.3, 0.015), (0.08, 0, 0.30), mat('lb', '#e8f4ff', emit='#bfe6ff', emit_strength=3), root)
    elif style == 'B':
        box('roof_panel', (0.2, 0.3, 0.008), (-0.05, 0, 0.30), tc, root)
        for s in (1, -1):
            box(f'pod_plate{s}', (0.16, 0.006, 0.07), (0.0, s * 0.087, 0.045), tc, tur, rot=(0, R(-6), 0))
        box('jerry1', (0.06, 0.1, 0.07), (-0.31, 0.12, 0.23), frame, root, bevel=0.005)
        box('jerry2', (0.06, 0.1, 0.07), (-0.31, -0.12, 0.23), frame, root, bevel=0.005)
        box('spare', (0.05, 0.16, 0.12), (-0.385, 0, 0.12), tire, root, bevel=0.02)
    else:
        box('bumper_f', (0.04, 0.48, 0.05), (0.375, 0, 0.09), haz, root, bevel=0.006)
        box('bumper_r', (0.04, 0.48, 0.05), (-0.375, 0, 0.09), haz, root, bevel=0.006)
        for s in (1, -1):
            box(f'door{s}', (0.2, 0.006, 0.08), (-0.02, s * 0.215, 0.12), tc, root)
        box('pod_top', (0.18, 0.15, 0.008), (0.0, 0, 0.13), tc, tur, rot=(0, R(-6), 0))
        box('pod_haz', (0.03, 0.172, 0.101), (-0.07, 0, 0.032), haz, tur, rot=(0, R(-6), 0))
        box('beacon', (0.03, 0.03, 0.02), (-0.2, 0.0, 0.30), mat('amber', '#ffb020', emit='#ffa000', emit_strength=4), root)


# ------------------------------------------------------------------------------------ Syndicate: Assault Bike
def assault_bike(style):
    root = empty('Root')
    tire = mat('tire', '#18191b', rough=0.9)
    tc = team_mat(rough=0.4)
    if style == 'A':  # Stealth black: motorcycle with a mortar sidecar, faceted, red slits
        body = mat('body', '#1c1e23', rough=0.55, metal=0.2)
        dark = mat('dark', '#0f1013', rough=0.7)
        red = mat('red', '#ff2a2a', emit='#ff2020', emit_strength=6)
        suit = mat('suit', '#24262c', rough=0.8)
        by = -0.12
        for x in (0.3, -0.3):
            wheel(f'w{x}', (x, by, 0.09), 0.09, 0.06, tire, dark, root)
        prism('fairing', [(-0.38, 0.12), (0.2, 0.12), (0.4, 0.17), (0.2, 0.25), (-0.05, 0.24), (-0.3, 0.2)],
              0.12, (0, by, 0), body, root)
        box('tank_stripe', (0.36, 0.124, 0.02), (0.05, by, 0.205), tc, root)
        box('slit', (0.02, 0.07, 0.012), (0.36, by, 0.17), red, root)
        rider('rider', (-0.06, by, 0.22), suit, body, root, lean=20, visor=red)
        # Sidecar mortar pod (the turret)
        box('strut', (0.3, 0.16, 0.035), (0.0, 0.0, 0.07), dark, root)
        tbox('sidecar', (0.44, 0.2, 0.11), (0.0, 0.1, 0.06), body, root, tx=0.75, ty=0.8, dx=0.03)
        wheel('w_side', (-0.02, 0.2, 0.07), 0.07, 0.04, tire, dark, root)
        box('sidecar_tc', (0.22, 0.16, 0.006), (0.1, 0.1, 0.17), tc, root)
        tur = empty('Turret', (-0.06, 0.1, 0.17), root)
        cyl('mortar_base', 0.05, 0.03, (0, 0, 0.015), dark, tur)
        cyl('mortar', 0.03, 0.17, (0.04, 0, 0.09), dark, tur, verts=10, axis='Z').rotation_euler = (0, R(35), 0)
    elif style == 'B':  # Street trike: chopper front, gunmetal and chrome, teal paint
        body = mat('body', '#2e4a4c', rough=0.3, metal=0.4)
        metal = mat('gun', '#4b5058', rough=0.4, metal=0.6)
        chrome = mat('chrome', '#c8ccd2', rough=0.15, metal=1.0)
        suit = mat('suit', '#3a2e2a', rough=0.8)
        helm = mat('helm', '#111214', rough=0.3)
        wheel('wf', (0.33, 0, 0.08), 0.08, 0.05, tire, chrome, root)
        for s in (1, -1):
            wheel(f'wr{s}', (-0.27, s * 0.19, 0.1), 0.1, 0.09, tire, chrome, root)
        cyl('fork', 0.012, 0.26, (0.27, 0, 0.17), chrome, root, verts=6).rotation_euler = (0, R(-35), 0)
        tbox('frame', (0.42, 0.1, 0.08), (0.02, 0, 0.1), metal, root, tx=0.8, bevel=0.01)
        ball('tank', (0.11, 0.06, 0.045), (0.1, 0, 0.21), tc, root, segs=12, rings=6)
        box('axle', (0.12, 0.32, 0.08), (-0.27, 0, 0.08), metal, root, bevel=0.01)
        for s in (1, -1):
            ball(f'fender{s}', (0.11, 0.05, 0.05), (-0.27, s * 0.19, 0.19), tc, root, segs=12, rings=6)
            cyl(f'pipe{s}', 0.014, 0.3, (-0.18, s * 0.07, 0.1), chrome, root, axis='X', verts=8)
        rider('rider', (-0.08, 0, 0.17), suit, helm, root, lean=-5)
        tur = empty('Turret', (-0.3, 0, 0.17), root)
        box('rack', (0.14, 0.2, 0.03), (0, 0, 0), metal, tur, bevel=0.005)
        cyl('mortar', 0.032, 0.18, (0.0, 0, 0.1), metal, tur, verts=10).rotation_euler = (0, R(35), 0)
        box('mortar_band', (0.03, 0.07, 0.02), (0.03, 0, 0.12), body, tur, rot=(0, R(35), 0))
    else:  # Tunnel rat: armoured quad, dusty umber, headlamp, roll cage
        body = mat('body', '#4a3b30', rough=0.85)
        plate = mat('plate', '#5d5346', rough=0.7, metal=0.3)
        lamp = mat('lamp', '#fff2d0', emit='#fff0c8', emit_strength=8)
        orange = mat('orange', '#c8641e', rough=0.7)
        suit = mat('suit', '#3a3631', rough=0.9)
        for i, (x, y) in enumerate([(0.27, 0.19), (0.27, -0.19), (-0.27, 0.19), (-0.27, -0.19)]):
            wheel(f'w{i}', (x, y, 0.085), 0.085, 0.08, tire, plate, root)
        tbox('hull', (0.66, 0.3, 0.13), (0.0, 0, 0.08), body, root, tx=0.85, ty=0.85, bevel=0.01)
        tbox('nose', (0.16, 0.34, 0.12), (0.3, 0, 0.07), plate, root, tx=0.5, dx=-0.03, bevel=0.01)
        box('nose_tc', (0.006, 0.26, 0.06), (0.385, 0, 0.09), tc, root, rot=(0, R(-30), 0))
        cyl('headlamp', 0.03, 0.02, (0.31, 0, 0.2), lamp, root, axis='X', verts=10)
        rider('rider', (-0.02, 0, 0.2), suit, orange, root, lean=10, visor=lamp)
        for s in (1, -1):
            box(f'cage{s}', (0.015, 0.015, 0.2), (-0.1, s * 0.13, 0.2), plate, root)
        box('cage_top', (0.015, 0.275, 0.015), (-0.1, 0, 0.4), plate, root)
        box('seat_tc', (0.2, 0.2, 0.006), (-0.24, 0, 0.21), tc, root)
        tur = empty('Turret', (-0.24, 0, 0.21), root)
        cyl('mortar', 0.035, 0.17, (0.0, 0, 0.09), plate, tur, verts=10).rotation_euler = (0, R(35), 0)


# --------------------------------------------------------------------------------------------- Cults: Seeker
def seeker(style):
    root = empty('Root')
    tire = mat('tire', '#1d1b19', rough=0.95)
    tc = team_mat(rough=0.8)
    if style == 'A':  # Desert scrap: rust and bleached sand, roll cage, rag flag
        p1 = mat('rust', '#8a4a2a', rough=0.9, metal=0.2)
        p2 = mat('sand', '#c4aa7a', rough=0.9)
        pipe = mat('pipe', '#5a4a3e', rough=0.8, metal=0.4)
        suit = mat('suit', '#a08868', rough=0.95)
        head = mat('wrap', '#d8cdb0', rough=0.95)
    elif style == 'B':  # Devotional: whitewashed scrap, gold trim, sun disc, cloth banners
        p1 = mat('white', '#e6dfcc', rough=0.85)
        p2 = mat('gold', '#c9a13b', rough=0.35, metal=0.8)
        pipe = mat('pipe', '#8b7a5a', rough=0.7, metal=0.4)
        suit = mat('robe', '#efe8d8', rough=0.95)
        head = p1
    else:  # Crystal-touched: dark weathered metal, glowing violet crystal shards
        p1 = mat('dark', '#3c3631', rough=0.85, metal=0.3)
        p2 = mat('rust', '#5e3d2c', rough=0.9, metal=0.2)
        pipe = mat('pipe', '#2a2522', rough=0.8, metal=0.4)
        suit = mat('robe', '#2c2633', rough=0.95)
        head = mat('hood', '#3a2f45', rough=0.95)
        crys = mat('crystal', '#c27bff', rough=0.1, emit='#b05cff', emit_strength=5)
    for i, (x, y) in enumerate([(0.29, 0.25), (0.29, -0.25), (-0.28, 0.25), (-0.28, -0.25)]):
        wheel(f'w{i}', (x, y, 0.095), 0.095, 0.09, tire, pipe, root, verts=10)
    tbox('tub', (0.6, 0.34, 0.09), (0, 0, 0.09), p1, root, tx=0.9, bevel=0.004)
    tbox('hood', (0.2, 0.32, 0.06), (0.25, 0, 0.17), p2 if style != 'B' else p1, root, tx=0.8, dx=0.02)
    box('engine', (0.16, 0.26, 0.08), (-0.26, 0, 0.17), p2, root, rot=(0, 0, R(4)))
    # roll cage
    for s in (1, -1):
        box(f'cage_l{s}', (0.015, 0.015, 0.2), (0.07, s * 0.15, 0.17), pipe, root, rot=(0, R(-15), 0))
        box(f'cage_r{s}', (0.015, 0.015, 0.2), (-0.15, s * 0.15, 0.17), pipe, root)
        box(f'cage_t{s}', (0.26, 0.015, 0.015), (-0.05, s * 0.15, 0.365), pipe, root)
    rider('driver', (0.03, 0.06, 0.17), suit, head, root, lean=-10)
    # Turret: pintle MG with a gunner, 360 degrees
    tur = empty('Turret', (-0.12, -0.02, 0.18), root)
    rider('gunner', (-0.03, 0, 0.0), suit, head, tur)
    box('mg', (0.2, 0.025, 0.03), (0.09, 0, 0.13), pipe, tur)
    box('mg_shield', (0.012, 0.12, 0.08), (0.05, 0, 0.1), p2 if style != 'B' else p2, tur)
    if style == 'A':
        box('hood_tc', (0.16, 0.24, 0.006), (0.24, 0, 0.23), tc, root, rot=(0, R(6), 0))
        cyl('pole', 0.016, 0.3, (-0.33, 0.12, 0.36), pipe, root, verts=6)
        box('flag', (0.15, 0.012, 0.09), (-0.405, 0.12, 0.42), tc, root, rot=(0, 0, R(10)))
        box('patch', (0.12, 0.006, 0.05), (-0.05, 0.172, 0.13), p2, root)
    elif style == 'B':
        cyl('pole', 0.016, 0.34, (-0.3, 0, 0.38), p2, root, verts=6)
        cyl('sundisc', 0.075, 0.016, (-0.3, 0, 0.57), p2, root, axis='X', verts=16)
        for s in (1, -1):
            box(f'banner{s}', (0.006, 0.07, 0.16), (-0.18, s * 0.17, 0.25), tc, root)
            box(f'trim{s}', (0.6, 0.008, 0.015), (0, s * 0.17, 0.17), p2, root)
        box('hood_tc', (0.14, 0.2, 0.006), (0.24, 0, 0.23), tc, root, rot=(0, R(6), 0))
    else:
        for k, (x, y, z, h, rx, ry) in enumerate([(-0.3, 0.08, 0.25, 0.16, 15, -20), (-0.3, -0.06, 0.25, 0.2, -10, -15),
                                                   (-0.25, 0.0, 0.25, 0.13, 0, -30), (0.3, 0.09, 0.22, 0.1, 10, 30),
                                                   (0.3, -0.08, 0.22, 0.09, -10, 25)]):
            c = cyl(f'crys{k}', 0.035, h, (x, y, z + h / 2), crys, root, verts=5, r2=0.0)
            c.rotation_euler = (R(rx), R(ry), 0)
        for s in (1, -1):
            box(f'side_tc{s}', (0.3, 0.006, 0.06), (0.02, s * 0.172, 0.12), tc, root)
        box('hood_tc', (0.14, 0.22, 0.006), (0.23, 0, 0.23), tc, root, rot=(0, R(6), 0))


# -------------------------------------------------------------------------------------- Colonists: Lancer
def lancer(style):
    root = empty('Root')
    hz = 0.09  # hover height
    tc = team_mat(rough=0.3, metal=0.2)
    if style == 'A':  # Pearl and cyan: smooth ceramic hull, glowing crystal core
        shell = mat('pearl', '#e7eaf1', rough=0.25, metal=0.1)
        under = mat('under', '#9aa3b5', rough=0.4, metal=0.3)
        glow = mat('cyan', '#7ff0ff', emit='#3fe0ff', emit_strength=7)
        ball('hull', (0.33, 0.21, 0.075), (0, 0, hz + 0.075), shell, root, segs=24, rings=12)
        ball('belly', (0.28, 0.17, 0.05), (-0.01, 0, hz + 0.045), under, root, segs=20, rings=10)
        ball('canopy', (0.11, 0.08, 0.05), (0.02, 0, hz + 0.135), glow, root, segs=16, rings=8)
        for s in (1, -1):
            ball(f'pod{s}', (0.15, 0.06, 0.045), (-0.12, s * 0.2, hz + 0.06), shell, root, segs=16, rings=8)
            ball(f'pod_glow{s}', (0.04, 0.035, 0.03), (-0.26, s * 0.2, hz + 0.06), glow, root, segs=10, rings=6)
            ball(f'fin{s}', (0.13, 0.018, 0.075), (-0.18, s * 0.12, hz + 0.16), tc, root, segs=12, rings=6,
                 rot=(R(s * 30), 0, 0))
            ball(f'pod_tc{s}', (0.1, 0.062, 0.03), (-0.08, s * 0.2, hz + 0.08), tc, root, segs=16, rings=8)
        ball('trim', (0.2, 0.215, 0.01), (-0.04, 0, hz + 0.105), tc, root, segs=24, rings=6)
        tur = empty('Turret', (0.16, 0, hz + 0.09), root)
        cyl('lance', 0.022, 0.26, (0.13, 0, 0), shell, tur, axis='X', verts=12, r2=0.008)
        ball('lance_tip', (0.02, 0.02, 0.02), (0.26, 0, 0), glow, tur, segs=10, rings=6)
        cyl('hoverglow', 0.18, 0.01, (0, 0, hz - 0.01), glow, root, verts=24)
    elif style == 'B':  # Chitin bronze: segmented carapace, mandible emitter, amber glow
        shell = mat('chitin', '#4a3a2e', rough=0.25, metal=0.6)
        shell2 = mat('chitin2', '#6b5440', rough=0.3, metal=0.5)
        glow = mat('amber', '#ffc070', emit='#ff9a2a', emit_strength=6)
        ball('thorax', (0.15, 0.16, 0.08), (0.06, 0, hz + 0.08), shell, root, segs=16, rings=8)
        ball('abdomen', (0.2, 0.19, 0.075), (-0.16, 0, hz + 0.07), shell2, root, segs=16, rings=8)
        ball('head', (0.08, 0.1, 0.055), (0.2, 0, hz + 0.07), shell, root, segs=14, rings=7)
        ball('dorsal_tc', (0.2, 0.05, 0.02), (-0.1, 0, hz + 0.14), tc, root, segs=16, rings=6)
        for s in (1, -1):
            for k, x in enumerate((0.08, -0.06, -0.2)):
                cyl(f'leg{s}{k}', 0.012, 0.16, (x, s * 0.2, hz + 0.04), shell2, root, axis='Y', verts=6,
                    r2=0.004).rotation_euler = (R(s * 70), 0, R(s * (10 - 12 * k)))
        tur = empty('Turret', (0.24, 0, hz + 0.07), root)
        for s in (1, -1):
            cyl(f'mandible{s}', 0.02, 0.15, (0.07, s * 0.05, 0), shell2, tur, axis='X', verts=8, r2=0.006)
        ball('emitter', (0.025, 0.025, 0.025), (0.03, 0, 0), glow, tur, segs=10, rings=6)
        cyl('hoverglow', 0.2, 0.01, (-0.04, 0, hz - 0.02), glow, root, verts=20)
    else:  # Crystal violet: faceted hull, magenta core
        shell = mat('indigo', '#2d2763', rough=0.2, metal=0.3)
        shell2 = mat('indigo2', '#4b3f9a', rough=0.15, metal=0.2)
        glow = mat('magenta', '#ff7ae6', emit='#ff3fd8', emit_strength=7)
        ball('hull', (0.3, 0.17, 0.085), (0, 0, hz + 0.075), shell, root, segs=6, rings=3, smooth=False)
        ball('core', (0.09, 0.07, 0.07), (-0.02, 0, hz + 0.12), glow, root, segs=6, rings=3, smooth=False)
        for s in (1, -1):
            ball(f'blade{s}', (0.2, 0.06, 0.04), (-0.08, s * 0.19, hz + 0.06), tc, root, segs=6, rings=3,
                 smooth=False, rot=(0, 0, R(s * 8)))
            ball(f'shard{s}', (0.1, 0.03, 0.06), (-0.2, s * 0.08, hz + 0.16), shell2, root, segs=4, rings=3,
                 smooth=False, rot=(R(s * 30), R(20), 0))
        tur = empty('Turret', (0.2, 0, hz + 0.08), root)
        ball('lance', (0.13, 0.025, 0.025), (0.1, 0, 0), shell2, tur, segs=4, rings=3, smooth=False)
        ball('lance_tip', (0.03, 0.02, 0.02), (0.22, 0, 0), glow, tur, segs=4, rings=3, smooth=False)
        cyl('hoverglow', 0.17, 0.01, (0, 0, hz - 0.015), glow, root, verts=6)


BUILDERS = {'gdo': raptor, 'syndicate': assault_bike, 'cults': seeker, 'colonists': lancer}
VARIANTS = [(f, v, s, BUILDERS[f], t, n) for f, v, s, t, n in VARIANT_META]
