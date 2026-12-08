# Q0239 — Where does an attacking Lancer come to rest?

- **Date**: 2026-12-07T20:25:00-05:00
- **Blocking**: no — proceeding on option 1 (as built in M7's E4)
- **Docs**: `factions/colonists/units/lancer.md` (How close it fights); `systems/controls/command_behaviors.md > AttackingObject` (Algorithm, step 3); `systems/units.md > HoverVehicle`; change 0550's Verification

## Question
An attacking Lancer starts Stopping the moment its target comes into Range, and its hover momentum carries it on. Ordered to attack a stationary target from 8 GU, it comes to rest about 3.3 GU edge to edge from it, not the 4 GU that 0550's Verification states. Is that slide intended, or should a vehicle brake early enough to come to rest at its Range?

## Context
AttackingObject's step 3 sets Locomotion = Stopping once the target is targetable. A HoverVehicle decelerates by drag and opposing thrust ("momentum-heavy and slidey"), so it stops some way past the point where it began to brake. In the build, the Lancer first hits at 3.65 GU and rests at 3.34 GU. Every hit is still MinDamage 3, as the Verification expects, but only because damage rounds down; a longer slide (a faster approach) would take it to where a hit deals 4.

Every vehicle with momentum slides this way; the Lancer is the one whose damage depends on where it rests. The Lancer's doc ("No special closing-in behaviour for now; the user may revisit how vehicles approach their targets for all vehicles later") may already cover this.

## Options
1. **The slide is intended** (as built): a vehicle brakes when its target comes into Range and rests where its momentum leaves it; 0550's "4 GU" is approximate. The `#[ignore]`d test that expects a rest at 4 GU is then removed.
2. **Vehicles brake ahead**: the approach brakes early, as a Move's arrival does, so it comes to rest at its Range (4 GU for the Lancer); every unit with momentum gets this.
3. **Only units whose damage depends on distance** (the Lancer) brake ahead.
