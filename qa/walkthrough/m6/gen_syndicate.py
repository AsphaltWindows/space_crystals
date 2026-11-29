#!/usr/bin/env python3
"""Writes the Syndicate's scenes (s1_vehicle ... s9_specter) and the Cults' (c1_bastion_req ... c5_prayer) for run.sh.

It reuses gen_gdo.py's Scene class (read, not imported: importing would rewrite the GDO's files). Structures go at
{"Tile": [x, y]}, 64 su a tile; a structure's centre is ((x + w/2) * 64, (y + h/2) * 64). Re-run: `python3 qa/walkthrough/m6/gen_syndicate.py`.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
src = open(f"{HERE}/gen_gdo.py").read()
exec(src[: src.index("def PK(")])


CY = 512  # the Syndicate's camera starts at (896, 512), the Cults' at (896, 640); set by sc()
TX = 12   # structures and clicked units are moved right of the Syndicate's own Tunnel (512, 512) and the Cults' base


def scr(wx, wy):
    return [round(640 + (wx - 896) * K, 1), round(288 + (wy - CY) * K, 1)]


def ux(x):
    return x + 620 if x < 900 else x


def cen(tx, ty, w, h):
    return (tx + TX + w / 2) * 64, (ty + h / 2) * 64


_spawn, _build, _click = Scene.spawn, Scene.build, Scene.click
Scene.spawn = lambda self, kind, x, y, owner=1, tick=1: _spawn(self, kind, ux(x), y, owner, tick)
Scene.build = lambda self, kind, tx, ty, owner=1: _build(self, kind, tx + TX, ty, owner)
Scene.click = lambda self, tick, wx, wy, shift=False: _click(self, tick, ux(wx), wy)


def sc(name):
    global CY
    s = Scene(name)
    CY = 640 if name.startswith("c") else 512
    s.n = 30 if CY == 640 else 25  # the map's and both starts' objects come first
    s.do(1, 1, {"Debug": {"SetResources": {"player": 2, "crystals": 5000, "supplies": 50, "alloys": 0, "essence": 0, "flux": 0}}})
    return s


def mv(s, tick, units, x, y, player=1):
    s.order(tick, units, {"Move": {"Point": [x, y]}}, player)


def away(s, tick):
    """Moves the cursor off the subject, onto open ground left of the bottom of the view."""
    s.inp.append({"tick": tick, "cursor": [300, 520]})


TUNNEL = 18  # the Syndicate's starting Tunnel


def eject(s, tick, kind):
    """The Vehicle and Aerospace Assemblies train into the Tunnel Network: a unit comes out by a Tunnel's Eject."""
    s.do(tick, 1, {"Tunnel": {"tunnel": TUNNEL, "command": {"Eject": {"kind": kind}}}})


def tier3(s):
    """Air units leave the network only by a Tier 3 Tunnel's air doors (crates/sim/src/network.rs)."""
    s.do(1, 1, {"Debug": {"SetTier": {"id": TUNNEL, "tier": 3}}})


def pk(s, x, y, owner=2):
    return s.spawn("Peacekeeper", x, y, owner)


# s1: the Vehicle Assembly trains an Assault Bike (its W, E, R greyed without a Vault, Optics Lab, Forge)
s = sc("s1_vehicle")
s.build("VehicleAssembly", 4, 3)
s.click(2, *cen(4, 3, 3, 3)); away(s, 4); s.key(8, "Q")
eject(s, 300, "AssaultBike")
s.write()

# s2: the Laser Battery, mobile (R Deploy) then deployed, firing on a Peacekeeper that walks up
s = sc("s2_laser")
lb = s.spawn("LaserBattery", 600, 500)
e = pk(s, 1900, 500)
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": True}}})
s.click(2, 600, 500); away(s, 4); s.key(100, "R")
mv(s, 300, [e], 1600, 500, 2)
s.write()

# s3: the Shadebringer's Sludge (R) trail and Cover (F)
s = sc("s3_shade")
sb = s.spawn("Shadebringer", 80, 500)
g = [s.spawn("Guard", 400, 560), s.spawn("Guard", 460, 560)]
e = pk(s, 1700, 500)
s.click(2, 80, 500); s.key(5, "R"); mv(s, 10, [sb], 1000, 500)
# Cover is laid behind it as it drives: R (Sludge off, which shares its tank), F, then on east, where the water leaves
# room to stop (turning back would need room for its turning circle); a Guard walks into its trail behind it, and the
# other stays beside it: the smoke shows only over the tiles a unit sees, which the parked Shadebringer does not
s.key(148, "R"); s.key(150, "F"); mv(s, 152, [sb], 1340, 500); mv(s, 200, [g[1]], 1080, 525)
s.write()

# s4: the Null Chamber and the Vault: the Vehicle Assembly trains a Shadebringer (W) beside both
s = sc("s4_null_vault")
s.build("Hideout", 1, 3)
s.build("VehicleAssembly", 4, 3)
s.build("Vault", 8, 3)
s.build("NullChamber", 4, 7)
s.click(2, *cen(4, 3, 3, 3)); s.key(6, "W")
eject(s, 400, "Shadebringer")
s.click(30, *cen(8, 3, 2, 2))
s.click(50, *cen(4, 7, 2, 2))
s.write()

# s5: the Forge, the Aerospace Assembly, its air doors and a Phantom (Q)
s = sc("s5_aero")
for k, x, y in [("Hideout", 1, 3), ("OpticsLab", 1, 7), ("ChemicalPlant", 4, 7), ("VehicleAssembly", 4, 3), ("Forge", 8, 3), ("Vault", 8, 7), ("AerospaceAssembly", 12, 3)]:
    s.build(k, x, y)
tier3(s)
s.click(2, *cen(8, 3, 2, 2)); s.click(20, *cen(12, 3, 3, 3)); away(s, 22); s.key(24, "Q")
eject(s, 400, "Phantom")
s.write()

# s6: the Subterranean Transport loads three Guards, burrows (R), surfaces (R) and unloads (F)
s = sc("s6_transport")
st = s.spawn("SubterraneanTransport", 700, 500)
g = [s.spawn("Guard", 640 + 40 * i, 580) for i in range(3)]
s.order(2, g, {"Enter": st})
s.click(200, 700, 500); away(s, 201); s.key(202, "R"); s.key(320, "R"); s.key(420, "F")
s.write()

# s7: the Orbital Command: the Aerospace Assembly trains a Prism (E); s7b: a Prism Thrusts (R) at a point
s = sc("s7_orbital")
for k, x, y in [("Hideout", 1, 3), ("OpticsLab", 1, 7), ("ChemicalPlant", 4, 7), ("VehicleAssembly", 4, 3), ("Forge", 8, 3), ("AerospaceAssembly", 12, 3), ("OrbitalCommand", 8, 7)]:
    s.build(k, x, y)
tier3(s)
s.click(2, *cen(12, 3, 3, 3)); away(s, 4); s.key(6, "E")
eject(s, 500, "Prism")
s.write()
s = sc("s7b_prism")
p = s.spawn("Prism", 700, 500)
s.click(2, 700, 500); s.key(100, "R"); s.click(104, 1300, 600)
s.write()

# s8: the Relay in a live game: two deployed Laser Batteries Relay through a Prism at the Peacekeepers
s = sc("s8_relay")
a = [s.spawn("LaserBatteryDeployed", 500, 400), s.spawn("LaserBatteryDeployed", 500, 560)]
p = s.spawn("Prism", 800, 480)
es = [pk(s, 1500, 460), pk(s, 1500, 520)]
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": True}}})
s.order(2, a, {"Relay": {"prism": p}})
mv(s, 200, es, 1150, 480, 2)
# C Relay aimed by hand: the pointer over the Prism it can reach
s.click(340, 500, 400); s.key(342, "C"); s.move(344, ux(800), 431)  # on its body, drawn 49 su above its shadow
s.write()

# s9: the Specter's bombing run: Attack Ground (D) across a line of GDO units
s = sc("s9_specter")
# It comes in at (650, 520), heading east at the line: a target inside its turning circle it never reaches
# (crates/sim/tests/air_doors/specter.rs, the ignored test of a target inside its turning circle)
sp = s.spawn("Specter", 30, 520)
for i in range(4):
    pk(s, 1000 + 60 * i, 520)
# The click is on its body, drawn 47 su above its shadow (it flies at an altitude)
s.click(2, 36, 472); s.key(5, "D"); s.click(8, 1100, 520); away(s, 10)
# Unarmed with no Tier 3 Tunnel: its A on a Peacekeeper is taken, then dropped with "Out of ammo", and it circles
s.key(210, "A"); s.click(212, 1060, 520); away(s, 214)
s.write()

# ---- the Cults (player 1 Cults, player 2 GDO) ----
# c1: the Chop Shop's R greyed without a Machine Shop; c1b: the Bastion built beside one
s = sc("c1_bastion_req")
# Recruits go in by the entrance, side B, the east side unturned (crates/sim/src/defs/cults/structures/chop_shop.rs)
cs = s.build("ChopShop", 4, 3)
s.order(2, [s.spawn("Recruit", 1260, 240 + 60 * i) for i in range(2)], {"Enter": cs})
s.click(100, *cen(4, 3, 3, 3)); away(s, 102); s.key(120, "Q")
s.write()
s = sc("c1b_bastion_built")
ids = {}
for k, x, y in [("Armory", 1, 3), ("ChopShop", 4, 3), ("MachineShop", 8, 7), ("Temple", 12, 3)]:
    ids[k] = s.build(k, x, y)
s.order(2, [s.spawn("Recruit", 1260, 220 + 50 * i) for i in range(4)], {"Enter": ids["ChopShop"]})
s.click(100, *cen(4, 3, 3, 3)); away(s, 102); s.key(120, "Q"); s.key(124, "R")
s.write()

# c2: the Bastion's riders firing on the move, F Eject All; c2b: destroyed, its riders out alive
s = sc("c2_bastion_ride")
b = s.spawn("Bastion", 1100, 400)
r = [s.spawn("Militant", 1100 + 30 * i, 470) for i in range(4)]
for x in r:
    s.order(2, [x], {"Enter": b})
# The Peacekeepers come once it moves: there from the start, the riders would kill them before it set out
es = [s.spawn("Peacekeeper", 1250, 640, 2, 225), s.spawn("Peacekeeper", 1300, 660, 2, 225)]
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": True}}})
s.click(100, 1100, 400); away(s, 102)
mv(s, 200, [b], 1450, 400)
s.key(302, "F")
s.write()
s = sc("c2b_bastion_dies")
b = s.spawn("Bastion", 700, 450)
r = [s.spawn("Militant", 700 + 30 * i, 520) for i in range(3)]
for x in r:
    s.order(2, [x], {"Enter": b})
es = [s.spawn("Rocketman", 1000 + 40 * i, 400 + 40 * i, 2) for i in range(4)]
# No auto-targeting: the riders would kill the Rocketmen before they could destroy it
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": False}}})
for x in es:
    s.order(100, [x], {"Attack": b}, 2)
s.write()

PILGRIM_DOCKED = (1232, 256)

# c3: the Pilgrim and the Airstrip: the Airstrip trains a Pilgrim (Q, W); a Pilgrim carries units and drops them
s = sc("c3_pilgrim")
ids = {}
for k, x, y in [("Armory", 1, 3), ("ChopShop", 1, 7), ("Airstrip", 4, 3), ("ScrapHangar", 8, 7)]:
    ids[k] = s.build(k, x, y)
s.order(2, [s.spawn("Recruit", 1310, 220 + 60 * i) for i in range(2)], {"Enter": ids["Airstrip"]})
s.click(100, *cen(4, 3, 3, 3)); away(s, 102); s.key(120, "Q"); s.key(124, "W")
pg = s.spawn("Pilgrim", 1100, 640)
m = [s.spawn("Militant", 1300 + 30 * i, 350) for i in range(3)]
# Units board a Pilgrim only while it is docked on an Airstrip (crates/sim/tests/pilgrim_docked/main.rs)
s.order(2, [pg], {"Land": ids["Airstrip"]})
s.order(222, m, {"Enter": pg})
# The docked Pilgrim is at the view's top edge: a middle-button grab 150 px down moves the view 150 px north
s.inp += [{"tick": 200, "cursor": [640, 300], "press": ["MouseMiddle"]}, {"tick": 202, "cursor": [640, 450]},
          {"tick": 204, "cursor": [640, 450], "release": ["MouseMiddle"]}]
CY -= 150 / K
s.click(296, *PILGRIM_DOCKED); away(s, 298); s.key(302, "R"); s.click(304, 1150, 560); away(s, 306)
s.write()

# c4: the Disciple's Shroud (R) and Mirage (F)
s = sc("c4_disciple")
# The Disciple at (720, 500), the Peacekeepers out of its reach and theirs
d = s.spawn("Disciple", 100, 500)
s.spawn("Militant", 160, 500)
e = [pk(s, 1500, 500), pk(s, 1500, 560)]
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": True}}})
s.click(2, 100, 500); away(s, 3); s.key(5, "R")
# Shroud drains the energy Mirage needs: X (Stop) ends the channel, and F comes once the energy is back over Mirage's
# cost, with some to spare (crates/sim/src/defs/cults/units/disciple.rs)
s.key(14, "X")
s.key(190, "F")
s.write()

# c5: the Prayer-mobile's Inspire (R) over Militants
s = sc("c5_prayer")
pm = s.spawn("PrayerMobile", 600, 500)
m = [s.spawn("Militant", 600 + 40 * i, 580) for i in range(3)]
# Inspire costs more energy than the vehicle starts with: R once it has regenerated
# (crates/sim/src/defs/cults/units/prayer_mobile.rs)
s.click(2, 600, 500); away(s, 4); s.key(810, "R")
s.write()
