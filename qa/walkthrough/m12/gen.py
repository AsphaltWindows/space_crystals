#!/usr/bin/env python3
"""Writes the M12 to M14 research scenes' --commands and --input-script files (syndicate_labs.commands.json, ...) for run.sh.

It reuses the Scene class of ../m6/gen_gdo.py (read, not imported: importing would rewrite the GDO's files). Every scene
is on dev_skirmish with player 1 Syndicate, Cults or Colonists against GDO. The camera starts at
(CX, CY) su, and a world point maps to the screen as x = 640 + (wx - CX) * 0.715, y = 288 + (wy - CY) * 0.715.
Spawned objects take their ids after the map's and the starts' objects (FIRST_ID, set by a probe run).
The CommandPanel's buttons (`crates/game/src/hud/layout.rs`, the 1280x720 window) are 49 px squares
52.85 px apart, Q's centre at (1087, 581): see slot().
Re-run it after changing a scene: `python3 qa/walkthrough/m12/gen.py`.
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


FIRST_ID = {"syndicate": 25, "cults": 30, "colonists": 28}  # the first spawned object's id, from a run's state
CAMERA_Y = {"syndicate": 512, "cults": 640, "colonists": 512}  # where each faction's camera starts (x is 896)


def rsc(name, faction):
    """`sc` over the faction's start, with every resource player 1 spends set high."""
    s = sc(name, cy=CAMERA_Y[faction], first_id=FIRST_ID[faction])
    s.cmds[0] = s.cmd(1, 1, {"Debug": {"SetResources": {"player": 1, "crystals": 5000, "supplies": 5000, "alloys": 5000,
                                                        "essence": 5000, "flux": 5000}}})
    return s


def row(s, kinds, tick0=2, step=6, y=6):
    """The buildings `kinds` at tiles (10 + 4i, y), each selected by a click `step` ticks after the last, the pointer
    moved off it a tick later (shots at tick0 + 3 + step * i)."""
    for i, kind in enumerate(kinds):
        s.build(kind, 10 + 4 * i, y)
        s.click(tick0 + step * i, (10 + 4 * i) * 64 + 64, y * 64 + 64)
        away(s, tick0 + step * i + 1)


# syndicate_labs: an Optics Lab, a Chemical Plant and a Null Chamber selected in turn: each one's panel
# (factions/syndicate/structures/{optics_lab,chemical_plant,null_chamber}.md > Panel)
s = rsc("syndicate_labs", "syndicate")
row(s, ["OpticsLab", "ChemicalPlant", "NullChamber"])
s.write()

# syndicate_labs_late: a Forge and an Orbital Command selected in turn, then an Optics Lab with Laser Weapons Level 1
# granted and no Aerospace Assembly: Q is Level 2, R greyed, hovered (factions/syndicate/structures/optics_lab.md >
# Research)
s = rsc("syndicate_labs_late", "syndicate")
grant(s, "LaserWeaponsL1")
row(s, ["Forge", "OrbitalCommand", "OpticsLab"])
hover(s, 16, "R"); s.key(17, "R")
s.write()

# refract: a Shadebringer and a Phantom selected, no Refract: D greyed, hovered; Refract granted, the Shadebringer
# alone selected and D pressed: it refracts (factions/syndicate/units/shadebringer.md > Refract)
s = rsc("refract", "syndicate")
s.spawn("Shadebringer", 860, 520)
s.spawn("Phantom", 860, 600)
s.drag(2, (800, 480), (920, 660)); hover(s, 5, "D"); s.key(6, "D")
grant(s, "Refract", 8)
s.click(10, 860, 520); away(s, 11); s.key(12, "D"); away(s, 13)
s.write()

# gunworks_staff: a Gunworks with Gun Tuning Level 1 queued and no Recruit inside: staff 0, the progress held; three
# Recruits enter: staff 3, the progress moving; one released (A): staff 2 (core/tech_and_research.md > Research >
# Faction Exceptions)
s = rsc("gunworks_staff", "cults")
g = s.build("Gunworks", 14, 6)
s.build("Generator", 18, 6)
rec = [s.spawn("Recruit", 880, 420 + 30 * i) for i in range(3)]
s.click(2, *BUILDING); s.key(3, "Q"); away(s, 4)
s.order(10, rec, {"Enter": g})
s.key(160, "A"); away(s, 161)
s.write()

# cults_labs: a Grease Pit, a Scrap Hangar and a Temple selected in turn: each one's panel
s = rsc("cults_labs", "cults")
row(s, ["GreasePit", "ScrapHangar", "Temple"])
s.write()

# colonists_labs: a Fusion Core, a Structural Analyzer and an Exophysics Engine selected in turn
s = rsc("colonists_labs", "colonists")
row(s, ["FusionCore", "StructuralAnalyzer", "ExophysicsEngine"])
s.write()

# colonists_labs_late: a Psionic Amplifier, a Navigation Spire and a Relay Array
s = rsc("colonists_labs_late", "colonists")
row(s, ["PsionicAmplifier", "NavigationSpire", "RelayArray"])
s.write()

# energy_weapons: Energy Weapons Level 1 granted, a Fusion Core selected: W is Level 2, hovered (name and price); W
# pressed: In progress; W is Level 3, greyed while Level 2 is under way, hovered (its reason)
s = rsc("energy_weapons", "colonists")
grant(s, "EnergyWeaponsL1")
s.build("FusionCore", 14, 6)
s.build("Generator", 18, 6)
s.click(2, *BUILDING); away(s, 3); hover(s, 4, "W")
s.key(8, "W"); away(s, 9); hover(s, 14, "W"); s.key(15, "W")
s.write()

# stasis_shield: a Shield Battery selected, no Stasis Shield: F greyed, hovered; Stasis Shield granted, F pressed and a
# click on a friendly Rifle Legionnaire: the shield on it (factions/colonists/units/shield_battery.md > Stasis Shield)
s = rsc("stasis_shield", "colonists")
s.spawn("ShieldBattery", 860, 520)
s.spawn("RifleLegionnaire", 960, 560)
s.click(2, 860, 520); hover(s, 5, "F"); s.key(6, "F")
grant(s, "StasisShield", 8)
s.key(1320, "F"); s.click(1322, 960, 560); away(s, 1323)
s.write()


