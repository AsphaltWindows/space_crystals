#!/usr/bin/env python3
"""Writes the M11 scenes' --commands and --input-script files (labs_panel.commands.json, ...) for run.sh.

It reuses the Scene class of ../m6/gen_gdo.py (read, not imported: importing would rewrite the GDO's files). Every scene
is on dev_skirmish with player 1 GDO against Cults, or Syndicate against GDO for the grenade's. The camera starts at
(CX, CY) su, and a world point maps to the screen as x = 640 + (wx - CX) * 0.715, y = 288 + (wy - CY) * 0.715.
Spawned objects take their ids after the map's and the starts' objects (29 for GDO against Cults, 24 for Syndicate
against GDO). The CommandPanel's buttons (`crates/game/src/hud/layout.rs`, the 1280x720 window) are 49 px squares
52.85 px apart, Q's centre at (1087, 581): see slot().
Re-run it after changing a scene: `python3 qa/walkthrough/m11/gen.py`.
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


def rclick(s, tick, wx, wy):
    s.inp.append({"tick": tick, "cursor": scr(wx, wy), "tap": ["MouseRight"]})


def shift_key(s, tick, k, at=None):
    """Shift + a key, and with `at` a left click there (the point of a cast that takes one)."""
    s.inp.append({"tick": tick, "press": ["ShiftLeft"]})
    s.inp.append({"tick": tick, "tap": ["Key" + k]})
    if at:
        s.inp.append({"tick": tick, "cursor": scr(*at), "tap": ["MouseLeft"]})
    s.inp.append({"tick": tick, "release": ["ShiftLeft"]})


def hold_shift(s, tick, until):
    """Shift held from `tick` to `until`, through a shot between: the queued steps' marks show only while it is."""
    s.inp.append({"tick": tick, "press": ["ShiftLeft"]})
    s.inp.append({"tick": until, "release": ["ShiftLeft"]})


BUILDING = (960, 448)  # a 2x2 building at tile (14, 6), its middle


def building_scene(name, kind):
    """`kind` at tile (14, 6) with two Generators beside it, which keep player 1's Power up."""
    s = sc(name)
    b = s.build(kind, 14, 6)
    s.build("Generator", 18, 6)
    s.build("Generator", 18, 9)
    return s, b


# labs_panel: a Propulsion Labs selected: Q Reinforced Airframes Level 1, W Automated Rearming, E Expanded Cargo Bay,
# X Cancel Upgrade (factions/gdo/structures/propulsion_labs.md > Panel); Q hovered (its name and price), then X
s, l = building_scene("labs_panel", "PropulsionLabs")
s.click(2, *BUILDING); away(s, 4); hover(s, 8, "Q"); hover(s, 12, "X")
s.write()

# labs_requirements: Reinforced Airframes Level 1 granted, no Supply Tower: Q (Level 2) greyed, hovered, then pressed
# (its reason, factions/gdo/structures/propulsion_labs.md > Level requirements)
s, l = building_scene("labs_requirements", "PropulsionLabs")
grant(s, "ReinforcedAirframesL1")
s.click(2, *BUILDING); hover(s, 6, "Q"); s.key(10, "Q")
s.write()

# mechanics_one_offs: an Advanced Mechanics selected: E Reinforced Barrels and R Advanced Minelaying beside Q and W
# (factions/gdo/structures/advanced_mechanics.md > Panel); E hovered, then pressed: Reinforced Barrels in progress
s, m = building_scene("mechanics_one_offs", "AdvancedMechanics")
s.click(2, *BUILDING); away(s, 4); hover(s, 8, "E"); s.key(12, "E"); away(s, 13)
s.write()

# chopper_eight: Expanded Cargo Bay granted, eight Peacekeepers enter a Supply Chopper beside them
# (factions/gdo/units/supply_chopper.md > Cargo); the chopper, selected by a box, shows its pips fill to eight
CHOPPER = (960, 500)
s = sc("chopper_eight")
grant(s, "ExpandedCargoBay")
c = s.spawn("SupplyChopper", *CHOPPER)
pks = [s.spawn("Peacekeeper", 880 + 40 * (i % 4), 580 + 40 * (i // 4)) for i in range(8)]
s.order(2, pks, {"Enter": c})
s.drag(2, (880, 400), (1040, 540)); away(s, 4)
s.write()

# The grenade scenes (factions/syndicate/units/grenadier.md > Sonic Grenade (ability)): two Grenadiers 200 su west of
# a clump of enemy Peacekeepers with a Raptor among them, within the grenade's circle and the Grenadiers' Range. The
# Syndicate's camera starts 64 su further south
GRENADIERS = [(860, 520), (860, 580)]
CLUMP = (1060, 550)
ENEMIES = [("Peacekeeper", 1020, 515), ("Peacekeeper", 1100, 515), ("Peacekeeper", 1020, 585),
           ("Peacekeeper", 1100, 585), ("Raptor", 1060, 550)]  # apart: a spawn must not overlap


def grenade_scene(name):
    """The Grenadiers, selected by a box, and the enemy clump."""
    s = sc(name, cy=512, first_id=25)
    for p in GRENADIERS:
        s.spawn("Grenadier", *p)
    for kind, x, y in ENEMIES:
        s.spawn(kind, x, y, owner=2)
    s.drag(2, (820, 480), (900, 620))
    return s


# grenade_throw: R pressed, the pointer over the clump (the targeting); a click there: the grenades in flight, then
# the burst and the slowed infantry
s = grenade_scene("grenade_throw")
s.key(6, "R"); s.move(7, *CLUMP); s.click(10, *CLUMP); away(s, 12)
s.write()

# grenade_empty: after the throw, R greyed; hovered (its name), then pressed: "No sonic grenade"
s = grenade_scene("grenade_empty")
s.key(6, "R"); s.click(8, *CLUMP); hover(s, 40, "R"); s.key(46, "R")
s.write()

# grenade_queued: a Move, then Shift+R with a click on the clump (a queued throw): the queue's steps, Shift held
s = grenade_scene("grenade_queued")
rclick(s, 4, 820, 720); shift_key(s, 6, "R", CLUMP); away(s, 8); hold_shift(s, 10, 16)
s.write()
