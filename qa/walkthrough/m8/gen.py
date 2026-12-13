#!/usr/bin/env python3
"""Writes the M8 scenes' --commands and --input-script files (psion_panel.commands.json, ...) for run.sh.

It reuses the Scene class of ../m6/gen_gdo.py (read, not imported: importing would rewrite the GDO's files). Every scene
is on dev_skirmish with player 1 Colonists against GDO (the Cults' scene, the Syndicate's scene and its player-2 view
excepted: see sc()). The camera starts at (CX, CY) su, and a world point maps to the screen as
x = 640 + (wx - CX) * 0.715, y = 288 + (wy - CY) * 0.715. Spawned objects take their ids after the map's and the
starts' objects (27 for Colonists against GDO, 24 Syndicate against GDO, 29 Cults against GDO).
Re-run it after changing a scene: `python3 qa/walkthrough/m8/gen.py`.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
src = open(f"{HERE}/../m6/gen_gdo.py").read()
exec(src[: src.index("def PK(")])

CX, CY = 896, 512


def scr(wx, wy):
    return [round(640 + (wx - CX) * K, 1), round(288 + (wy - CY) * K, 1)]


def sc(name, cx=896, cy=512, first_id=28):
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


def psion_scene(name):
    s = sc(name)
    p = s.spawn("Psion", 900, 500)
    return s, p


PSION = (900, 500)
TANK = (1100, 500)  # an enemy Raptor 200 su east of the Psion, inside Disable's range
FLIGHT_POINT = (1150, 420)  # a point for the Phase Anchor, 260 su from the Psion

# psion_panel: the Psion selected, its panel (R Disable, F Phase Anchor, D Preserve)
s, p = psion_scene("psion_panel")
s.click(2, *PSION); away(s, 4)
s.write()

# psion_cooldowns: Disable on the tank (R), a Phase Anchor (F) and Preserve (D) used, all three cooling down
s, p = psion_scene("psion_cooldowns")
t = s.spawn("Raptor", *TANK, owner=2)
s.click(2, *PSION); s.key(4, "R"); s.click(6, *TANK); s.key(8, "F"); s.click(10, *FLIGHT_POINT); s.key(14, "D")
away(s, 88)
s.write()

# psion_disable: Disable (R) on the enemy tank, the tether to it and its disabled ring
s, p = psion_scene("psion_disable")
t = s.spawn("Raptor", *TANK, owner=2)
s.click(2, *PSION); s.key(4, "R"); s.click(6, *TANK); away(s, 8)
s.write()

# psion_anchor: the anchor in flight and F showing Phase Shift; psion_shift: F again, the Psion where the anchor was
for name in ("psion_anchor", "psion_shift"):
    s, p = psion_scene(name)
    s.click(2, *PSION); s.key(4, "F"); s.click(6, *FLIGHT_POINT); away(s, 8)
    if name == "psion_shift":
        s.key(14, "F"); away(s, 16)
    s.write()

# psion_preserve: Preserve (D), then two Move orders given while it holds: refused with one message; then Stop (X),
# and Move (Q) with a ground click, each refused for the stasis too, its button greyed
s, p = psion_scene("psion_preserve")
s.click(2, *PSION); s.key(4, "D")
rclick(s, 10, 1100, 600); rclick(s, 12, 1000, 650)
s.key(22, "X")
s.key(30, "Q"); s.click(32, 1000, 650)
s.write()

# psion_queue: a Move, then Shift+F with a click (a queued Phase Anchor) and Shift+D: the queue's marks, Shift held
s, p = psion_scene("psion_queue")
s.click(2, *PSION); rclick(s, 4, 1000, 620); shift_key(s, 6, "F", FLIGHT_POINT); shift_key(s, 10, "D"); away(s, 12)
hold_shift(s, 14, 18)
s.write()

# queued_preserve_cooling: Preserve (D) used, then a Move and Shift+D while it cools down: at its turn "cooling down"
s, p = psion_scene("queued_preserve_cooling")
s.click(2, *PSION); s.key(4, "D"); rclick(s, 56, 1000, 560); shift_key(s, 58, "D"); away(s, 60)
s.write()

# shield_battery: the Shield Battery selected, its ring and its panel (R Overcharge, F Stasis Shield, D empty)
s = sc("shield_battery")
b = s.spawn("ShieldBattery", 900, 500)
s.click(2, 900, 500); away(s, 4)
s.write()

# prayer_mobile_queue: a Move, then Shift+R (Inspire: no mark) and Shift+F with a click (Suppress: its mark), Shift
# held
s = sc("prayer_mobile_queue", cy=640, first_id=30)
pm = s.spawn("PrayerMobile", 900, 600)
s.click(2, 900, 600); rclick(s, 4, 1100, 700); shift_key(s, 6, "R"); shift_key(s, 8, "F", (1250, 560)); away(s, 10)
hold_shift(s, 12, 16)
s.write()

# surfacing_seen: player 2's view of player 1's burrowed Transport surfacing beside a Peacekeeper and a Twister
s = sc("surfacing_seen", cx=3200, cy=2624, first_id=25)
tr = s.spawn("SubterraneanTransportBurrowed", 3000, 2560)
s.spawn("Peacekeeper", 3120, 2560, owner=2)
s.spawn("Twister", 3000, 2680, owner=2)
s.order(5, [tr], {"VehicleDeploy": {"into": "SubterraneanTransport"}})
s.write()
