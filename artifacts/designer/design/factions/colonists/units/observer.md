# Observer

(Named by the user, 2026-12-03, after briefly "Wisp"; was the placeholder "Scout". The user had in mind a StarCraft-style observer.)

(user, 2026-12-03) Colonists flying machine produced at the Robo Portal: a **flying, invisible, drone-like thing that detects**. Unarmed; its sight is modest until upgraded (Wideband Sensors, user 2026-12-14; it was "a large sight range"). It is **always invisible** to enemies and is a **detector**: it reveals hidden enemy objects near it (systems/mechanics/stealth_and_detection.md).


**Common base frame** (user, 2026-12-16): the **Drone**, the **Observer** and the **Transporter** share **a common base frame** (one family of Colonists machines; factions/colonists/units/drone.md, observer.md, transporter.md). **The octahedron is that frame** (user, 2026-12-25): all three are built on the Drone's **octahedral base** (factions/colonists/units/drone.md > Look), each with its own fittings.

**Lore** (user, 2026-12-25; lore, not its gameplay use): the **same frame repurposed for flight, stealth and detection**.

**Look** (user, 2026-12-25, for the Art Director; **look only**):
- The Drone's **octahedral frame**, **flying**, **corner first** like the Drone (one corner of the octahedron is its nose; user, 2026-12-25).
- **Antennas** for **detection** (its detector role: DetectionRadius).
- A **cloaking field** (it is always invisible to enemies).

## Entity Type - Unit
## Faction - Colonists
## Produced at - Robo Portal
## Unit Prerequisite - player owns at least one Relay Array
## Domain - Air
## UnitBase - HoverCraft (drone-like: hovers in place, turns in place; designer reading)

The Colonists' only air unit not produced at the Star Portal: the Robo Portal carries machines, and the Observer is a machine. (The Star Portal is for air combat units.)

## Stealth and detection (user, 2026-12-03)
- **Always invisible** (systems/mechanics/stealth_and_detection.md > Hidden): hidden from enemies for as long as it lives, with no upkeep and no condition. Enemies can see and target it only while it is inside one of their detectors' DetectionRadius. Area damage still hits it.
- **Detector**: reveals hidden enemy objects (invisible units, and underground ones such as mines, Syndicate expansions and lowered turrets, burrowed DrillUnits) inside its **DetectionRadius**, which **equals its SightRange** (user, 2026-12-14; replaces "slightly shorter than its SightRange"), so whatever it reveals is in its sight.
- **Its owner** sees it drawn as an outline.
- **Enemies** see it, when it is undetected inside their vision, only as a **refraction** (a faint blur in its shape) that can't be selected or targeted (user, 2026-12-07; stealth_and_detection.md > Invisible units show as a refraction).

## TurretAttributes - None
## AttackAttributes - None (unarmed)

**Placeholder stats** (designer, 2026-12-03, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): no weapon; +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Adaptive Spaceframes; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette **36x36 su, turned 45° to its facing: a corner points forward**, as the Drone's (user, 2026-12-25: "same as drone"; was 32x32; one corner of the octahedron is its nose; about 51 su across travelling straight: factions/colonists/units/drone.md > Silhouette); **SeparationRadius 44 su** (Silhouette side + 8 su, as other air units, Q0181; was 40); MaxHP **30** (user, 2026-12-25; was 40); MaxShields **10** (user, 2026-12-25; was 20); PointArmor 0, FullArmor 0; Groupable true; **BeaconCapacityCost 1** (user, 2026-12-25: kept).
- **SightRange 7 grid units**, **DetectionRadius 7 grid units** (user, 2026-12-14; were 11 and 10); **10 and 10 with Wideband Sensors** (Relay Array one-off, user 2026-12-14).
- UnitBaseAttributes[HoverCraft]: **the Drone's movement, flying** (user, 2026-12-25: "the same exact movement stats as the drone except flying"; factions/colonists/units/drone.md > UnitBaseAttributes): ForwardAcceleration **345.6 su/s²**; OmniDirectionalAcceleration **115.2 su/s²**; DragRatio **2.4 per second**; top speed **192 su/s**; TurnRate **720° per second** (were 0.5 and 0.2 su/frame², 0.1 per frame, 15°/frame at 16 fps: top speed 112 su/s, "unhurried, slower than the combat aircraft"). It flies (air domain), so terrain and ground units don't block it.
- **Low-Latency Control** (Relay Array one-off, user 2026-12-14): +20% top speed and acceleration (factions/colonists/structures/relay_array.md > Research).
- Cost: Robo Portal, **50 Space Crystals + 50 Essence** (user, 2026-12-25; briefly 50 + 25 Essence, the designer's proposal; was 75 Space Crystals), 320 frames (20 s); hotkey **W** (greyed "Requires a Relay Array" until one stands).
- ObjectInterfaceState: BasicCombatUnitInterfaceState **without attack commands** (Q Move, E Hold Position, S Patrol, X Stop; no W Reverse, no A Attack); right-click: Move (Follow on a unit, as any unarmed unit).
