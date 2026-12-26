# 1150 — Supply Chopper: 264 su/s; carries 4 Unit Control of units (6 with Expanded Cargo Bay), in any mix

- **Date**: 2026-12-26T03:00:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/supply_chopper.md` (Cargo; Unit Transport > Capacity; Research upgrades; UnitBaseAttributes[HoverCraft]); `factions/gdo/structures/propulsion_labs.md` (Expanded Cargo Bay)

## What changed and why
The Supply Chopper's numbers pass has started. The user set two things.

**Speed.** Top speed **264 su/s** (4.125 grid units per second; was 160 su/s). The user wanted it faster than the fastest infantry (192), slower than the Raptor (288), and in the end faster than the 240 group (Twister, Shadebringer, Prayer-mobile).
- Its old handling is kept, scaled to the new speed and written per second (designer reading): mostly forward thrust with little sideways thrust, and the old drag.
  - ForwardAcceleration **380.16 su/s²**, OmniDirectionalAcceleration **42.24 su/s²**, DragRatio **1.6 per second**.
  - In play: about 90% of top speed in about 1.4 s.
- TurnRate is unchanged in play: **160° per second** (was 10°/frame at 16 fps).

**Cargo capacity.** This **replaces** "4 infantry (8 with Expanded Cargo Bay) or any one vehicle".
- Each passenger takes **places equal to its UnitControlCost**, out of **4 places**, or **6 with Expanded Cargo Bay**.
- Infantry and vehicles can share a load, and several vehicles can ride together.
- The user wanted the Prospector carried but not the Artillery Rig, except with Expanded Cargo Bay.
- Example loads, at the current Unit Control costs (infantry 1, Raptor 2, Twister 3, Prospector 3, Rig 6):
  - **4 places**: 4 infantry; 2 Raptors; a Raptor + 2 infantry; a Twister or Prospector + 1 infantry.
  - **6 places**: 6 infantry; 3 Raptors; 2 Twisters or Prospectors; a Twister or Prospector + a Raptor + 1 infantry; the Rig alone.
- **Units or Supplies, never both**: unchanged.

## Implementation impact
- **Capacity is weighted.** The Landing-carrier capacity counts each passenger's UnitControlCost against 4 places (6 with Expanded Cargo Bay), instead of "infantry count or one vehicle". A unit that doesn't fit in the places left stays outside, as in `systems/mechanics/carrying.md > Loading`.
- **Expanded Cargo Bay** now raises 4 → 6 places (was 4 → 8 infantry). With 8 infantry aboard, it could previously hold more infantry than it can now.
- **Unloading** several vehicles uses the existing crowded rule: a passenger with no free spot stays aboard.
- **Movement** constants are per second.
- **Still open**: size (60 × 60 placeholder), HP, armour, sight, Unit Control, cost, lore and look.

## Verification
- **Two Raptors** board one Chopper. A third Raptor stays outside.
- **Rig without the upgrade**: an Artillery Rig can't board.
- **Rig with the upgrade**: after Expanded Cargo Bay, the Rig boards alone and nothing else fits beside it.
- **Mixed load**: a Twister + a Raptor + 1 infantry board together.
- **Speed**: a Chopper outpaces a Twister (240) and falls behind a Raptor (288).
