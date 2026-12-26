# Skyhauler
(named by the user, 2026-12-26: "Skyhauler" ("let's start with just Skyhauler"); briefly "Pelican", and "Pelican Skyhauler" was considered; was the **Supply Chopper**)

GDO supply transport air unit. An unarmed hovercraft that collects supplies from Supply Delivery Stations and delivers them to Supply Towers. Automatically picks up all available supplies when landing on a Supply Delivery Station.

**Lore** (user, 2026-12-26; lore, not its gameplay use): a **standard-issue craft** the GDO uses to **supply, support and establish external bases and projects**. An **all-round workhorse** of a vehicle: **licensed deployments** can buy it outright, and it can also be **rented from sanctioned logistics services**.

**Look** (user, 2026-12-26, for the Art Director; **look only**):
- **Lifted by a combination of rotors and thrusters.** Thin rotor blades may overhang the 120 × 120 Silhouette by up to 8 su (core/art_direction.md > Drawn Size).
- **A rear ramp** into the cargo bay (user, 2026-12-26): the infantry, Raptors and Twisters it carries inside walk or drive up it while it is landed (Unit Transport > How each passenger boards). **Lowered, it may lie past the Silhouette**, drawn under the units on it and colliding with nothing, as the Subterranean Transport's ramp does (user, 2026-12-26: core/art_direction.md > Drawn Size).
- **Colouring like the contractor-built vehicles** (user, 2026-12-26), meaning the **Raptor** and the **Twister**, which private contractors build to licensed designs (factions/gdo/units/twister.md > Lore). It does not take the military-grade look of the Artillery Rig and Prospector. This fits its lore: bought by licensed deployments or rented from sanctioned logistics services. The palette itself is the Art Director's, with the user.
- **Cargo shown by what it carries** (user, 2026-12-26):
  - **A Prospector or an Artillery Rig** is carried **underneath**, its **body shown** below the Skyhauler.
  - **Everything else is inside a cargo bay**, out of sight: infantry, the Raptor, the Twister and Supplies.
  - Designer readings:
    - the slung vehicle is **drawn only**: it is aboard like any passenger, so it isn't targetable and collides with nothing;
    - the Skyhauler's Silhouette stays 120 × 120;
    - the slung vehicle faces the Skyhauler's way and turns with it;
    - it may reach past the Silhouette as far as its own size needs (a Rig is 184 × 120; core/art_direction.md > Drawn Size).

## Cargo
A Skyhauler carries one of the following at a time:
- **Units**: any mix of infantry and vehicles up to **4 Unit Control** (**6** with **Expanded Cargo Bay**: factions/gdo/structures/propulsion_labs.md)
- Supplies

**Capacity** (user, 2026-12-26; replaces "4 infantry (8 with Expanded Cargo Bay) or any one vehicle", user, 2026-11-26 and 2026-12-13): each passenger takes **places equal to its UnitControlCost**, out of **4 places** (**6** with Expanded Cargo Bay). Infantry and vehicles can share a load, and several vehicles can ride together. The user wanted the Prospector carried but not the Artillery Rig; the Rig (Unit Control 6) fits only with the upgrade, and then alone.
- Example loads (designer arithmetic, at the current Unit Control costs: infantry 1, Raptor 2, Twister 3, Prospector 4, Artillery Rig 6):
  - **4 places**: 4 infantry; 2 Raptors; a Raptor + 2 infantry; a Twister + 1 infantry; a Prospector alone.
  - **6 places**: 6 infantry; 3 Raptors; 2 Twisters; a Twister + a Raptor + 1 infantry; a Prospector + a Raptor, or + 2 infantry; the Artillery Rig alone.
- **At most one slung vehicle** follows from the costs (user, 2026-12-26: the Prospector raised to Unit Control 4 for it): two Prospectors (8), or a Prospector and a Rig, never fit, so only one vehicle is ever carried underneath (Look).
- A unit whose Unit Control doesn't fit in the places left stays outside (systems/mechanics/carrying.md > Loading).
- **Units or Supplies, never both** (user, 2026-11-26): it can't load units while carrying Supplies, nor pick up Supplies while carrying units.

## Unit Transport
(user, 2026-11-26: "it lands to load and unload and loads and unloads instantly like the Subterranean Transport")
Uses **Carrying, Landing carrier** (systems/mechanics/carrying.md) with **Field landing** (systems/mechanics/aircraft_landing.md), with:
- **Capacity**: as above (4 Unit Control, 6 with Expanded Cargo Bay, in any mix of infantry and vehicles; not while carrying Supplies).
- **Inputs**: **Enter** (right-click the Skyhauler with own infantry or a vehicle selected) and **Load** (with the Skyhauler selected, right-click an own infantry unit or vehicle).
- **F: Unload All**, targeted.
- **Landing and taking off: 16 frames (1 s) each** (as at the Airfield).
- **How each passenger boards** (user, 2026-12-26):
  - **A Prospector or an Artillery Rig**: the Skyhauler **lands on top of it** and takes it aboard, slung underneath (Look). With **Load**, it flies to the vehicle and lands on it, instead of landing beside it as a Landing carrier normally does. The ground under the vehicle counts as its landing spot, though a unit (the vehicle) is there.
  - **Enter by a Prospector or Rig** (user, 2026-12-26: option B, with the addition): the Skyhauler **moves to a spot with room for the vehicle underneath** and **holds there in the air**. The vehicle **drives beneath it**, and it then **lands on top** and takes it aboard. As with any Enter, this interrupts the Skyhauler's orders (systems/mechanics/carrying.md > Landing carrier).
    - Designer reading: "room" means ground the vehicle can drive on, with no building or other unit in the way, large enough for the vehicle's footprint. The spot is the nearest such one to where the Skyhauler is (staying put if its current spot qualifies).
  - **Everyone else** (infantry, Raptors, Twisters) **walks or drives into the cargo bay** while it is landed, as a Landing carrier normally loads.
  - Designer readings:
    - **Unloading**: Unload All sets a slung vehicle down beneath it, on the spot where it lands, while the others come out of the bay around it as usual. It lands only where there is room for the slung vehicle's footprint, or at the nearest such spot.
    - **Loading with a vehicle already slung** (e.g. a Raptor after a Prospector): it lands with the vehicle still held beneath it, resting on the ground, and the Raptor drives into the bay.

## Squaring up on the Supply Tower and Supply Delivery Station
(user, 2026-12-26) When it lands on a **Supply Tower** or a **Supply Delivery Station**, the Skyhauler **turns square to the grid**, so its 120 × 120 Silhouette sits inside the structure's footprint. (Landed at an angle, its corners would reach about 85 su from its centre, past the edge of a 128 × 128 station.)
- Designer reading:
  - it turns to the **nearest** of the four grid-aligned facings, so it turns at most 45°;
  - it turns at its TurnRate while it comes down (at most about 0.3 s at 160° per second), within the landing.
- **Elsewhere** (landing on open ground to load or unload units) it lands facing however it arrived, as before.

## Faction - GlobalDefenseOrganization
## Silhouette - 120x120 space units (square) (user, 2026-12-26: larger; it sits inside a 2 × 2 Supply Delivery Station (128 × 128) with 4 su to spare on each side, and a 3 × 3 Supply Tower (192 × 192) with 36; was 60 × 60)
## SeparationRadius - 128 space units (Silhouette side + 8 su, the rule of Q0181; was 68 for the 60 × 60 Silhouette)
## MaxHP - 175 (user, 2026-12-26; was 150)
## UnitControlCost - 2 (user, 2026-12-26: kept; was a designer placeholder, 2026-11-27, Q0182). The free Skyhauler that comes with a Supply Tower counts too, even past the cap (factions/gdo/economy.md > SupplyTower > On Placement).
## PointArmor - 1 (user, 2026-12-26: kept)
## FullArmor - 25.15 (by the area rule: 1 × 120 × 120 ÷ 572.56, designer arithmetic; was written 1)
## Upgrades per level - +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Reinforced Airframes) (designer placeholders, 2026-12-13)
## SightRange - 7 grid units (user, 2026-12-26; was 5)
## Destructible - true
## Groupable - true
## UnitBase - HoverCraft
## Research upgrades
(user, 2026-12-13) Propulsion Labs: **Reinforced Airframes**; one-off **Expanded Cargo Bay** (4 → 6 Unit Control of passengers; user, 2026-12-26, was 4 → 8 infantry). Lines: factions/gdo/structures/propulsion_labs.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats).

## AttackAttributes - None
## TurretAttributes - None

## UnitBaseAttributes[HoverCraft]:
- **Top speed 264 su/s** (4.125 grid units per second; user, 2026-12-25: slower than the Raptor (288), faster than the fastest infantry (192), and faster than the Twister, Shadebringer and Prayer-mobile (240); briefly 240; was 10 su/frame at 16 fps, 160 su/s).
- Its **floatiness is kept** (designer reading: the old DragRatio and 9 : 1 forward-to-sideways thrust, scaled to the new top speed; written per second):
  - ForwardAcceleration: **380.16 su/s²** (was 0.9 su/frame² at 16 fps)
  - OmniDirectionalAcceleration: **42.24 su/s²** (was 0.1 su/frame² at 16 fps)
  - DragRatio: **1.6 per second** (was 0.1 per frame at 16 fps; (380.16 + 42.24) / 1.6 = 264)
  - In play: about 90% of top speed in about 1.4 s; it drifts longer than the Colonists' machines (drag 2.4).
- TurnRate: **160° per second** (was 10°/frame at 16 fps; unchanged in play).

## SkyhaulerInstanceState:
- CarriedSupplies: number (supplies currently being transported)
- AttachedTower: ObjectInstance | None (the Supply Tower this Skyhauler is attached to)

## Supply Pickup:
- When a Skyhauler lands on a Supply Delivery Station, it automatically picks up all CurrentSupplies from the station.

## ObjectInterfaceState[Skyhauler]:

DefaultState commands:

Right-click resolution:
- Right-click Ground: issues Move command to that location
- Right-click own infantry unit or vehicle: issues **Load** (Unit Transport). Only if the Skyhauler is not carrying Supplies and has room.
- Right-click SupplyDeliveryStation: issues PickUpSupplies command (fly to SDS, land, pick up all available supplies). Only if Skyhauler is not carrying units.
- Right-click own SupplyTower (when carrying supplies): issues DropOffSupplies command (fly to tower, land, drop off all carried supplies, immediately lift off — unless this is the Skyhauler's attached tower)
- Right-click own SupplyTower (when not carrying supplies): issues AttachToTower command (fly to tower, land, attach). Only if Skyhauler is not carrying units.
- Right-click other friendly/neutral Object: issues Move command to that object's location

Immediate commands (CommandIssuingTransition):
- Stop: issues Stop command
- Hold Position: issues HoldPosition command

Target commands (StateOnlyTransition):
- Move: enters AwaitingTarget[Move]
- Pick Up Supplies: enters AwaitingTarget[PickUpSupplies]. Only available if Skyhauler is not carrying units.
- Attach to Tower: enters AwaitingTarget[AttachToTower]. Only available if Skyhauler is not carrying units.
- Drop Off Supplies: enters AwaitingTarget[DropOffSupplies]. Only available if Skyhauler is carrying supplies.
- **F: Unload All** (placeholder letter, as the Subterranean Transport's): enters AwaitingTarget[Unload]; left-click a spot to fly there, land and unload. Only available if the Skyhauler is carrying units.

## AwaitingTarget[PickUpSupplies] resolution:
- Left-click SupplyDeliveryStation: issues PickUpSupplies command (CommandIssuingTransition, returns to DefaultState)
- Left-click anything else: no action
- Escape/right-click: returns to DefaultState (StateOnlyTransition)

## AwaitingTarget[AttachToTower] resolution:
- Left-click own SupplyTower with no attached Skyhauler: issues AttachToTower command (CommandIssuingTransition, returns to DefaultState)
- Left-click anything else: no action
- Escape/right-click: returns to DefaultState (StateOnlyTransition)

## AwaitingTarget[DropOffSupplies] resolution:
- Left-click own SupplyTower with no attached Skyhauler: issues DropOffSupplies command (CommandIssuingTransition, returns to DefaultState)
- Left-click anything else: no action
- Escape/right-click: returns to DefaultState (StateOnlyTransition)

## AwaitingTarget[Move] resolution:
- Left-click ground: issues Move command to that location (CommandIssuingTransition, returns to DefaultState)
- Left-click object: issues Move command to that object's location (CommandIssuingTransition, returns to DefaultState)
- Escape/right-click: returns to DefaultState (StateOnlyTransition)
