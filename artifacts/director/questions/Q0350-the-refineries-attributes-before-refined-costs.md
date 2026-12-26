# Q0350 — The refineries' remaining attributes, now that Colonists costs need refined resources

- **Date**: 2026-12-26T00:38:09Z
- **Blocking**: partly. It blocks building the refineries. The costs themselves go ahead as designed: CC1 is charging them now.
- **Docs**: `factions/colonists/economy.md > Refining`, `> Alloy Furnace`, `> Essence Refinery`, `> Flux Reactor` (their TBD attribute lines); `factions/colonists/units/drone.md` (the refinery jobs table, PickUpDuration TBD); `factions/colonists/economy.md > Warp In > Constructs List`

## Question
Can the refineries' remaining attributes be set, so the three refineries can be built? Or should the Director build them on placeholders meanwhile? The attributes are Size, SymmetryType, input and output sides, MaxHP, MaxShields, armour, SightRange, Groupable, panel (ObjectInterfaceState) and the Drone's PickUpDuration at a refinery's output.

## Context
None of the three refineries exists in the game yet: only their Warp In costs do. Until now nothing needed them, because every Colonists cost was in Space Crystals.

The cost entries now gate a great deal on refined resources:
- **Alloys**: the Bio Portal's upgrade to Heavy Portal, so every vehicle; the Exophysics Engine; the Structural Analyzer.
- **Essence**: the Star Portal, so every aircraft; the Fusion Core; the Relay Array.
- Level 2 and 3 research and several one-offs need them too.
- The Psion and the Carrier cost Flux and no Space Crystals.

As soon as CC1 merges, a Colonists player has **no way to earn Alloys, Essence or Flux**. They can't reach vehicles, aircraft, the Psion or any of those buildings, except through the debug command that fills banks. The Colonists AI loses the same.

The refining rules are set: storage 100, 8 per second, Drones hauling input in and output to an Egress Node, the Flux Reactor's separate inputs. What's missing is each building's footprint and sides (where Drones deliver and pick up) and its combat stats. The sides matter most, because the Drones' paths depend on them.

## Options
- **A — Set the attributes now.** The Director then builds the refineries and the Drone's refinery jobs as one task (RF1).
- **B — The Director builds RF1 on stated placeholders, marked as such**, for example:
  - a 2 × 2 footprint like the Egress Node, input on one named side and output on the opposite one;
  - HP, shields and armour copied from the Egress Node's placeholders;
  - PickUpDuration equal to the Drone's drop-off time.

  The Designer replaces them later. This is quick to unblock, but it is design by placeholder.
- **C — Hold the refined costs until the refineries exist.** CC1 would charge Space Crystals placeholders in their place, and the game stays playable meanwhile. This partly reverses 1124 and 1127's "charge these costs now".
