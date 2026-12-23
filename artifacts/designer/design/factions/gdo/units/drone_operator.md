# Drone Operator
GDO specialist infantry, trained at the Barracks once the player owns a Career Campus. Carries explosive suicide drones, launches them one at a time and pilots them into enemies. (User reference: like the Reaver and its Scarabs.)

## Entity Type - Unit
## Faction - GlobalDefenseOrganization
## Produced at - Barracks
## TechPrerequisite - player owns at least one Career Campus (see core/tech_and_research.md > Tech Prerequisites > Unit Prerequisites)

## Drone Stock
Uses **Stocks and Spawned Objects** (systems/mechanics/spawned_objects.md): a stock refilled "only once the previous object has ended", and the drone is a **Piloted object**.
- Starts with **1** drone when trained; holds a **maximum of 1** (changed from 3).
- **Build Drone** is one of the Drone Operator's abilities: once its drone has been used, it purchases/builds a replacement (placeholders below).
- **Not while a drone is out** (user, 2026-11-26; Q0155): Build Drone can start only once the operator's drone has **ended** (detonated, fallen or lost with the leash, battery). Each flight is followed by at least the build time with no drone, so drones stay bursts to time, not a constant presence.

## Launching and piloting
- The Drone Operator launches a drone from its stock. The drone is a separate flying unit **controlled directly by the player**.
- **Launching doesn't change the selection** (user, 2026-11-26; Q0155): the operator stays selected; the player clicks the drone (or uses its portrait) to fly it.
- Only **one drone can be active at a time** per operator.
- The Drone Operator **cannot move** while it has a drone active.
- The drone **can be shot down** — but only by attacks that can hit air (Air or Universal TargetDomain). It is an Air-domain unit.
- **Detonation:** the drone behaves like a combat unit with a **melee-range attack that it can use only once** — the attack is its explosion. It takes normal Attack orders and attacks like any melee unit; using its attack destroys it.
- **Explosion targets ground units only** (TargetDomain: Ground) — the drone cannot attack air units.
- **No recall:** once launched, a drone is spent. It cannot return to the operator's stock.
- The Drone Operator has **no weapon** of its own; its only offense is its drones.

## Drone limits — how a drone ends
| Event | Drone falls | Explodes |
|---|---|---|
| Detonates on enemies (its purpose) | — | Yes |
| Leaves the **leash range** around its operator | Yes | **Yes** (falls and explodes) |
| Runs out of **battery** (time limit) | Yes | No |
| Its **operator dies** | Yes | No |

## Research upgrades
(user, 2026-12-13) Arsenal: **Field Armor** (its drones get no weapon upgrades). Career Campus: **Mechanical Expertise**: **Build Drone** takes **⅔ of its time** (160 → 107 frames), same price (factions/gdo/structures/career_campus.md > Mechanical Expertise). **Improved Communications**: drone SightRange 5 → **7**, drone **leash range 8 → 10 grid units** (factions/gdo/structures/career_campus.md > Improved Communications). Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats).

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Operator: trained at the Barracks on **R** (Q0155); LightInfantry, Silhouette near-circle, **27 su across** (LightInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 24x24 square); MaxHP 45; PointArmor 1, FullArmor 1; SightRange **7 grid units** (user, 2026-12-17: as the basic infantry; was 6; its drone keeps 5); **MaxSpeed 144 su/s** (tier 3, as the Peacekeeper) (user, 2026-12-17; A0005: same as the Peacekeeper; was 4 su/frame = 64 su/s at 16 fps); Groupable true; UnitControlCost 1. Cost: Barracks, 100 Space Crystals **+ 1 Supply** (user, 2026-11-26; was 2), 160 frames.
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Field Armor; the operator only: drones get no upgrades).
- **Build Drone** (hotkey **F**): 50 Space Crystals, 160 frames (10 s).
- **V: Cancel Purchase** (shown while a Build Drone is under way; full refund; designer placeholder key, as on the Twister; Q0223, systems/mechanics/spawned_objects.md > Stock and purchase).
- **Launch Drone** (hotkey **R**).
- Drone (designer placeholders, 2026-11-26; Q0155): UnitBase **HoverCraft**; **Unit Control 0** (it is spent like ammunition); PointArmor 0, FullArmor 0; **Groupable true** (several drones can be flown as one group). Air unit, Silhouette a near-circle **27 su across** (user, 2026-12-15: a circle like infantry, since its detonation is a melee attack whose reach is its radius + 8 su; size: designer placeholder; was 24x24); **SeparationRadius 32 su** (designer placeholder, 2026-11-27; Q0181: Silhouette side + 8 su); MaxHP 30; top speed 10 su/frame (DragMovement ForwardAcceleration 0.9, OmniDirectionalAcceleration 0.1, DragRatio 0.1, TurnRate 10°/frame, as the Supply Chopper; Q0154); SightRange 5; **leash range 8 grid units**, measured from the **operator's centre** to the **drone's edge**, like ranges (systems/combat.md > Range Measurement; Q0155; Q0280: edge to edge until 2026-12-15); **battery 20 s** (320 frames).
- Explosion: **AoE** (user, 2026-11-27), Damage **150** total, AoERadius **48 su**, melee range.
