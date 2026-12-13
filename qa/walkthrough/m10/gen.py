#!/usr/bin/env python3
"""Writes the M10 scenes' --commands and --input-script files (arsenal_panel.commands.json, ...) for run.sh.

It reuses the Scene class of ../m6/gen_gdo.py (read, not imported: importing would rewrite the GDO's files). Every scene
is on dev_skirmish with player 1 GDO against Cults. The camera starts at (CX, CY) su, and a world point maps to the
screen as x = 640 + (wx - CX) * 0.715, y = 288 + (wy - CY) * 0.715. Spawned objects take their ids after the map's and
the starts' objects (29 for GDO against Cults). The CommandPanel's buttons (`crates/game/src/hud/layout.rs`, the
1280x720 window) are 49 px squares 52.85 px apart, Q's centre at (1087, 581): see slot().
Re-run it after changing a scene: `python3 qa/walkthrough/m10/gen.py`.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
src = open(f"{HERE}/../m6/gen_gdo.py").read()
exec(src[: src.index("def PK(")])

CX, CY = 896, 448
ROWS = ["QWER", "ASDF", "ZXCV"]


def scr(wx, wy):
    return [round(640 + (wx - CX) * K, 1), round(288 + (wy - CY) * K, 1)]


def sc(name, cx=896, cy=448, first_id=30):
    """A scene whose camera starts over (cx, cy); its first spawned object takes `first_id`."""
    global CX, CY
    CX, CY = cx, cy
    s = Scene(name)
    s.n = first_id
    s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": False}}})
    return s


def away(s, tick):
    """Moves the cursor off the subject, onto open ground left of the bottom of the view."""
    s.inp.append({"tick": tick, "cursor": [300, 520]})


def slot(k):
    """A point at the lower right of the CommandPanel button whose hotkey is `k`, the pointer clear of its label."""
    row = next(r for r, keys in enumerate(ROWS) if k in keys)
    return [round(1107 + 52.85 * ROWS[row].index(k), 1), round(599 + 52.85 * row, 1)]


def hover(s, tick, k):
    """The pointer over the button of hotkey `k`: the InfoPanel's hint names its command."""
    s.inp.append({"tick": tick, "cursor": slot(k)})


def grant(s, tech, tick=1):
    s.do(tick, 1, {"Debug": {"CompleteResearch": {"player": 1, "tech": tech}}})


BUILDING = (960, 448)  # a 2x2 building at tile (14, 6), its middle
PEACEKEEPERS = [(960, 560), (1020, 560)]


def building_scene(name, kind):
    """`kind` at tile (14, 6) with a Generator beside it, which keeps player 1's Power up."""
    s = sc(name)
    b = s.build(kind, 14, 6)
    s.build("Generator", 18, 6)
    return s, b


# arsenal_panel: an Arsenal selected: Q, W, E (Missile Weapons, Barrel Weapons, Field Armor Level 1), X Cancel Upgrade;
# then X hovered, its name in the InfoPanel
s, a = building_scene("arsenal_panel", "Arsenal")
s.click(2, *BUILDING); away(s, 4); hover(s, 8, "X")
s.write()

# arsenal_requirements: Missile Weapons Level 1 granted, no Supply Tower: Q (Level 2) greyed, hovered (its name and
# price), then pressed (its reason, factions/gdo/structures/arsenal.md > Level requirements)
s, a = building_scene("arsenal_requirements", "Arsenal")
grant(s, "MissileWeaponsL1")
s.click(2, *BUILDING); hover(s, 6, "Q"); s.key(10, "Q")
s.write()

# arsenal_in_progress: Q pressed: Missile Weapons Level 1 queued, Q In progress, the queue showing it
s, a = building_scene("arsenal_in_progress", "Arsenal")
s.click(2, *BUILDING); away(s, 4); s.key(6, "Q")
s.write()

# campus_panel: a Career Campus selected: Q Shield Training, W Mechanical Expertise, E Improved Communications, X
s, c = building_scene("campus_panel", "CareerCampus")
s.click(2, *BUILDING); away(s, 4)
s.write()

# mechanics_panel: Vehicle Plating Level 1 granted, an Advanced Mechanics selected: Q (Vehicle Plating Level 2) greyed
# for want of a Supply Tower, W Reinforced Structures, X; Q hovered, then pressed (its reason)
s, m = building_scene("mechanics_panel", "AdvancedMechanics")
grant(s, "VehiclePlatingL1")
s.click(2, *BUILDING); away(s, 4); hover(s, 8, "Q"); s.key(12, "Q")
s.write()


def shield_scene(name, trained):
    """Two Peacekeepers selected by a box, Shield Training granted if `trained`; R hovered, then pressed."""
    s = sc(name)
    if trained:
        grant(s, "ShieldTraining")
    for p in PEACEKEEPERS:
        s.spawn("Peacekeeper", *p)
    s.drag(2, (920, 520), (1060, 600)); hover(s, 6, "R"); s.key(10, "R")
    return s


# shield_gated: without Shield Training R is greyed (factions/gdo/units/peacekeeper.md > Riot Shield); pressed, its
# refusal
shield_scene("shield_gated", False).write()

# shield_trained: with it R is ready; pressed, the shields go up
shield_scene("shield_trained", True).write()
