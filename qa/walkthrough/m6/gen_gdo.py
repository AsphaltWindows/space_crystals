#!/usr/bin/env python3
"""Writes the GDO scenes' --commands and --input-script files (g1_radar.commands.json, ...) into this directory.

Every scene is on dev_skirmish with player 1's view: the camera starts at (896, 448) su, and a world point maps to the
screen as x = 640 + (wx - 896) * 0.715, y = 288 + (wy - 448) * 0.715 (the 1280x720 window, the map's area 29..547).
Spawned objects take the ids from 26 on, in the order of the spawns (the map's own objects are 1..25).
Re-run it after changing a scene: `python3 qa/walkthrough/m6/gen_gdo.py`.
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
K = 0.715


def scr(wx, wy):
    return [round(640 + (wx - 896) * K, 1), round(288 + (wy - 448) * K, 1)]


class Scene:
    def __init__(self, name, crystals=5000, supplies=50):
        self.name = name
        self.cmds = [self.cmd(1, 1, {"Debug": {"SetResources": {"player": 1, "crystals": crystals, "supplies": supplies,
                                                                "alloys": 0, "essence": 0, "flux": 0}}})]
        self.inp = []
        self.n = 26

    @staticmethod
    def cmd(tick, player, command):
        return {"tick": tick, "player": player, "command": command}

    def spawn(self, kind, x, y, owner=1, tick=1):
        self.cmds.append(self.cmd(tick, 1, {"Debug": {"Spawn": {"kind": kind, "owner": owner, "at": {"Point": [x, y]}}}}))
        self.n += 1
        return self.n - 1

    def build(self, kind, tx, ty, owner=1):
        self.cmds.append(self.cmd(1, 1, {"Debug": {"Spawn": {"kind": kind, "owner": owner, "at": {"Tile": [tx, ty]}}}}))
        self.n += 1
        return self.n - 1

    def do(self, tick, player, command):
        self.cmds.append(self.cmd(tick, player, command))

    def order(self, tick, units, kind, player=1):
        self.do(tick, player, {"Order": {"units": units, "kind": kind, "queue": False}})

    def click(self, tick, wx, wy, shift=False):
        step = {"tick": tick, "cursor": scr(wx, wy), "tap": ["MouseLeft"]}
        self.inp.append(step)

    def move(self, tick, wx, wy):
        self.inp.append({"tick": tick, "cursor": scr(wx, wy)})

    def key(self, tick, k):
        self.inp.append({"tick": tick, "tap": ["Key" + k]})

    def drag(self, tick, a, b):
        pa, pb = scr(*a), scr(*b)
        self.inp.append({"tick": tick, "cursor": pa, "press": ["MouseLeft"]})
        self.inp.append({"tick": tick, "cursor": pb})
        self.inp.append({"tick": tick, "cursor": pb, "release": ["MouseLeft"]})

    def write(self):
        json.dump(self.cmds, open(f"{HERE}/{self.name}.commands.json", "w"), indent=1)
        self.inp.sort(key=lambda s: s["tick"])
        json.dump(self.inp, open(f"{HERE}/{self.name}.input.json", "w"), indent=1)


def PK(s, x, y, owner=1, tick=1):
    return s.spawn("Peacekeeper", x, y, owner, tick)


# g1: the Radar Station and its Scan (run with --unexplored)
s = Scene("g1_radar")
s.build("RadarStation", 15, 4)
# the enemy stands on land west of the lake (the lake covers x 1408..1920 su, y 384..896), 7 GU from the station
PK(s, 1340, 520, 2)
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": False}}})
s.click(2, 992, 288); s.key(5, "Q"); s.click(8, 1340, 520)
s.write()

# g2: the Defense System and its Missile Turrets
s = Scene("g2_defense")
ds = s.build("DefenseSystem", 12, 4)
s.build("MissileTurret", 15, 6)
s.build("MissileTurret", 15, 8)
e = [PK(s, 1300, 480, 2), PK(s, 1300, 520, 2)]
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": True}}})
s.order(60, e, {"Move": {"Point": [1060, 480]}}, 2)
s.click(2, 800, 288); s.key(5, "Q"); s.move(8, 900, 330)
s.write()

# g3: the Drone Operator
s = Scene("g3_drone")
d = s.spawn("DroneOperator", 800, 500)
PK(s, 1200, 450, 2)
s.click(2, 800, 500); s.key(5, "R")
s.write()

# g4: the Factory with the Raptor, the Twister and its mines
s = Scene("g4_factory")
s.build("Factory", 12, 3)
s.build("AdvancedMechanics", 16, 3)
tw = s.spawn("Twister", 800, 600)
e = PK(s, 1150, 640, 2)
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": False}}})
s.click(2, 800, 600); s.key(5, "R"); s.click(8, 1000, 640); s.move(14, 700, 300)  # the cursor off the mine
# a second Lay Mine, Shift-queued: its point marked in green while the first is laid
s.inp += [{"tick": 10, "press": ["ShiftLeft"]}, {"tick": 10, "tap": ["KeyR"]},
          {"tick": 10, "cursor": scr(1000, 540), "tap": ["MouseLeft"]}, {"tick": 10, "release": ["ShiftLeft"]}]
s.move(12, 700, 300)
# then the first again, unqueued, so that the scene runs on as without the second
s.key(18, "R"); s.click(20, 1000, 640); s.move(22, 700, 300)
# the Twister lays where it stands, so it drives off the mine before the Peacekeeper walks over it
s.order(75, [tw], {"Move": {"Point": [800, 520]}})
s.order(80, [e], {"Move": {"Point": [880, 640]}}, 2)
s.key(92, "F")  # F Buy Mine, a mine laid: a purchase queued, its V Cancel Purchase shown
s.click(150, 800, 224); s.key(152, "Q"); s.key(154, "W")
s.write()

# g5: the Artillery Rig deployed
s = Scene("g5_rig")
s.spawn("ArtilleryRig", 800, 600)
e = PK(s, 1250, 330, 2)
PK(s, 1200, 360)
s.click(2, 800, 600); s.key(5, "R")
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": False}}})  # the Peacekeepers stay put: the spotter sees the target
s.click(100, 800, 600); s.key(102, "A"); s.click(104, 1250, 330)
s.write()

# g6: the Prospector, an Outpost and the build area round it
s = Scene("g6_outpost")
s.spawn("Prospector", 700, 650)
s.click(2, 700, 650); s.key(4, "R"); s.click(6, 900, 600); s.move(8, 1100, 300)  # the cursor off the site
s.click(300, 448, 448); s.key(302, "Q"); s.key(304, "Q")
s.click(1500, 448, 448); s.key(1502, "Q"); s.move(1504, 880, 520); s.key(1506, "Q"); s.move(1508, 880, 520)
s.write()

# g7: the Field Engineer and the Bunker; g8: the First Aid Tent
s = Scene("g7_engineer")
s.spawn("FieldEngineer", 700, 600)
bk = s.build("Bunker", 17, 4)
pks = [PK(s, 1000 + 30 * i, 360) for i in range(4)]
s.click(2, 700, 600); s.key(4, "W"); s.key(8, "Q"); s.move(10, 900, 520); s.click(12, 900, 520)
s.click(120, 900, 520)
s.order(100, pks, {"Enter": bk})
e = [PK(s, 1250, 330, 2, 100), PK(s, 1250, 290, 2, 100)]
s.click(210, 1120, 288); s.key(222, "A")
s.write()

s = Scene("g8_tent")
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": False}}})
s.build("FirstAidTent", 10, 4)
a = PK(s, 780, 340)
b = PK(s, 1000, 340)
e = [PK(s, 890, 250, 2), PK(s, 890, 440, 2)]
s.order(2, [e[0]], {"Attack": a}, 2)
s.order(2, [e[1]], {"Attack": b}, 2)
for x in e:
    s.do(70, 1, {"Debug": {"Remove": {"id": x}}})
s.write()

# g9: the Airfield, Hornets landing and rearming
s = Scene("g9_airfield")
s.build("Airfield", 15, 6)
h = [s.spawn("Hornet", 700, 200), s.spawn("Hornet", 760, 230)]
s.drag(2, (650, 150), (820, 280))
s.inp.append({"tick": 5, "cursor": scr(992, 416), "tap": ["MouseRight"]})
s.write()

# g10: Propulsion Labs and a Dragonfly
s = Scene("g10_dragonfly")
s.build("PropulsionLabs", 10, 4)
af = s.build("Airfield", 15, 6)
s.click(2, 992, 416); s.key(4, "W"); s.move(1000, 1100, 100)
s.write()

# g11: the Supply Tower, a Chopper's supply run, a transport of infantry
R_SCHEDULE, R_ENTER, R_UNLOAD = 480, 480, 700
s = Scene("g11_supply")
st = s.build("SupplyTower", 10, 4)
sds = s.build("SupplyDeliveryStation", 19, 4, None)  # neutral, and in sight of the rally point: a Schedule needs a known station
pk = [PK(s, 900 + 30 * i, 760) for i in range(3)]
# a spawned Tower comes alone: both Choppers it trains fly to its rally point, and the first is sent to attach to it
for t in (2, 3):
    s.do(t, 1, {"Production": {"objects": [st], "command": {"Train": "SupplyChopper"}}})
s.do(4, 1, {"Production": {"objects": [st], "command": {"SetRally": {"Point": [1250, 560]}}}})
first, second = s.n, s.n + 1
s.click(3, 736, 352)
s.order(200, [first], {"AttachToTower": st})
s.do(R_SCHEDULE, 1, {"Schedule": {"towers": [st], "station": sds}})
s.move(210, 300, 900)  # the cursor off the subjects
s.order(R_ENTER, pk, {"Enter": second})
s.order(R_UNLOAD, [second], {"UnloadAllAt": [480, 740]})
s.write()

# g12: the Raptor in a fight: player 2's Peacekeeper, 400 su east of it, runs off north-east, and the Raptor chases it
# with its homing missiles from Range 6, its turret on the Peacekeeper while the hull drives (the layout of the sim's
# tests/factory/raptor.rs)
s = Scene("g12_raptor")
rp = s.spawn("Raptor", 520, 640)
e = PK(s, 920, 640, 2)
s.do(1, 1, {"Debug": {"SetAutoTargeting": {"on": False}}})
s.order(2, [e], {"Move": {"Point": [1360, 400]}}, 2)
s.order(2, [rp], {"Attack": e})
s.click(3, 520, 640); s.move(5, 300, 150)  # the Raptor selected, the cursor off the fight
s.write()
