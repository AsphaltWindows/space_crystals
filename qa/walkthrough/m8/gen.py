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

# The Carrier's scenes (factions/colonists/units/carrier.md). The Carrier hovers at CARRIER; its Talons start about 100 su
# south of it and are ordered in at tick 2 (a few ticks at 11 su a tick), charging one at a time from boarding on
# (128 frames each).
CARRIER = (900, 500)
RAPTOR = (1150, 500)  # an enemy Raptor 250 su east of the Carrier
PORTAL = (736, 480)  # a Star Portal built at tile (10, 6), about its middle


def enter(s, tick, talons, carrier):
    s.order(tick, talons, {"Enter": carrier})


def carrier_scene(name, talons=2, raptor=False):
    """A Carrier with `talons` Talons ordered aboard at tick 3, the Carrier clicked at tick 2: it moves toward them (ids: the Carrier, then the Talons, then the Raptor)."""
    s = sc(name)
    c = s.spawn("Carrier", *CARRIER)
    ts = [s.spawn("Talon", 860 + 80 * k, 600) for k in range(talons)]
    r = s.spawn("Raptor", *RAPTOR, owner=2) if raptor else None
    if ts:
        enter(s, 3, ts, c)
    return s, c, ts, r


# carrier_panel: the Carrier selected with two Talons aboard: its panel (Q, E, S, X, F Launch Talons), pips and ring
s, c, ts, r = carrier_scene("carrier_panel")
s.click(2, *CARRIER); away(s, 4)
s.write()

PIPS_REMOVE = 280  # the tick the Dragonfly is removed and Talon 2 ordered in

# carrier_pips: Talon 1 boards first and charges; Talon 2 is hurt by an enemy Missile Turret (removed after, then ordered in), so
# that one pip shows the Charged mark and the other a part-filled health bar
s = sc("carrier_pips")
c = s.spawn("Carrier", *CARRIER)
t1 = s.spawn("Talon", 860, 600)
t2 = s.spawn("Talon", 1500, 900)
df = s.build("MissileTurret", 23, 15, owner=2)  # both far from the Carrier: its aura would shield the Talon
s.order(2, [t2], "Hold")  # the Talon stays where it is, not hitting back
s.do(2, 1, {"Debug": {"SetAutoTargeting": {"on": True}}})  # the turret fires on its own (a structure takes no Attack)
s.do(PIPS_REMOVE - 1, 1, {"Debug": {"SetAutoTargeting": {"on": False}}})
s.do(PIPS_REMOVE, 1, {"Debug": {"Remove": {"id": df}}})
enter(s, 3, [t1], c); enter(s, PIPS_REMOVE + 2, [t2], c)
s.click(2, *CARRIER); away(s, 4)
s.write()

# carrier_target: F pressed with an enemy Raptor in view, the pointer over it (the Attack pointer)
s, c, ts, r = carrier_scene("carrier_target", raptor=True)
s.click(2, *CARRIER); s.key(32, "F"); s.move(34, *RAPTOR)
s.write()

LAUNCH_F = 60  # F pressed once both Talons are aboard

# carrier_launch: F, then a click on the Raptor: a Talon leaves every 8 frames (two aboard), then they attack it
s, c, ts, r = carrier_scene("carrier_launch", raptor=True)
s.click(2, *CARRIER); s.key(LAUNCH_F, "F"); s.click(LAUNCH_F + 2, *RAPTOR); away(s, LAUNCH_F + 4)
s.write()

# carrier_empty: F on an empty Carrier: greyed, its refusal when pressed
s, c, ts, r = carrier_scene("carrier_empty", talons=0, raptor=True)
s.click(4, *CARRIER); away(s, 6); s.key(10, "F")
s.write()

# star_portal_w: a Star Portal selected with no Navigation Spire (W greyed, its reason), then with one (W ready)
s = sc("star_portal_w")
sp = s.build("StarPortal", 10, 6)
s.click(4, *PORTAL); s.key(8, "W"); away(s, 10)
s.do(14, 1, {"Debug": {"Spawn": {"kind": "NavigationSpire", "owner": 1, "at": {"Tile": [14, 6]}}}})
s.write()

# carrier_rally: a Star Portal selected with its rally on a Carrier (the marker), a Talon trained and delivered aboard
# (400 frames, then the pips filling)
s = sc("carrier_rally")
sp = s.build("StarPortal", 10, 6)
c = s.spawn("Carrier", *CARRIER)
s.do(2, 1, {"Production": {"objects": [sp], "command": {"SetRally": {"Object": c}}}})
s.do(3, 1, {"Production": {"objects": [sp], "command": {"Train": "Talon"}}})
s.click(4, *PORTAL); away(s, 6)
s.click(436, *CARRIER); away(s, 438)
s.write()

# carrier_destroyed: a Carrier with two Talons aboard removed (the debug Remove): the Talons thrown out where it was
s, c, ts, r = carrier_scene("carrier_destroyed")
s.click(2, *CARRIER)
s.do(34, 1, {"Debug": {"Remove": {"id": c}}})
s.write()
