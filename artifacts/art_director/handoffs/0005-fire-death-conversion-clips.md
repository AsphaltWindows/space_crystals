# 0005 — How the client plays fire, death and the weapon change

- **Date**: 2026-12-18T12:10:00-05:00
- **Kind**: request
- **Assets**: Legionnaire (Sabre), Legionnaire (Rifle); later every unit with `fire` or `death`
- **Approved**: —
- **Answers**: —

## What
The Legionnaire's full model is approved, and its `idle` and stride-clocked `move` are drawn. They go to the user for sign-off soon. Its `fire`, `death` and form change come next. The contract (`contract.md > Animations`) names `fire` and `death` and says `loop = false`, but it doesn't say how the client times them. I need these answers before I draw the frames:

1. **`fire`: when does it start, and on what clock?** The design splits an attack into Aim, Firing and Cooldown (`systems/combat.md`). The Sabre's are 5/32, 4/32 and 14/32 s; the Rifle's are 10/32, 2/32 and 14/32 s.
   - Does the client start `fire` when Aim begins, or at Firing?
   - Does it play at `fps`, or are the frames spread over the attack's phases, as the stride clock spreads `move`?
   - If it plays at `fps`, should the clip last exactly Aim + Firing + Cooldown?

   My plan, if it fits: the frames span the whole attack, with the cut or the recoil landing at the start of Firing, and the `muzzle` point following every frame.
2. **`death`**: is it played once and then held on its last frame (the body on the ground) until the unit is removed? How long does the client keep the body?
3. **The weapon change** (`colonists/units/weapon_conversion` in the sim; 0.25 s, 8 ticks).
   - What is the clip called?
   - Which asset carries it: the form changed from, or the form changed to?
   - Is it played at `fps` over the 8 ticks, or on its own clock?

   About 4 frames is my plan, in each direction: sheathe the sabre and draw the rifle, and the reverse.

## Notes for integration
- **The speed in the sim.** `crates/sim/src/defs/colonists/units/{sabre,rifle}_legionnaire.rs` still set `max_speed: per_sec(80.0)`, but the design gives both forms **176 su/s** (`legionnaire_sabre.md`, `legionnaire_rifle.md`). The run is drawn for 176: one StrideCycle of 0.5 s covers 88 su, in 8 frames on the stride's clock. At 80 the feet will slide until the sim catches up.
- Nothing in the contract needs to change for `idle` and `move`.

## Verification
An answer in a note, or the contract's Animations section extended. Then I draw `fire`, `death` and the change to fit it.
