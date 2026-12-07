# Q0233 — Damage Ramp: is the ramp kept when the target leaves the turret's arc?

- **Date**: 2026-12-07T13:20:00-05:00
- **Blocking**: no. Proceeding on option 1.
- **Docs**: `systems/mechanics/damage_ramp.md` (the reset list and the designer reading "Not a reset"), `factions/colonists/units/demolisher.md > TurretAttributes`

## Question
A Demolisher (60° turret) is ramping on a target that stays in range and in vision but moves out of its turret's arc. Its hull turns to bring the target back into the arc, and no hits land meanwhile. Is the ramp kept, or reset?

## Context
The reset list names a switch of target, the target destroyed or out of range or vision, and any order. A target outside the arc is none of these, yet the beam is off it while the hull turns, and the ramp counts time, not hits. With a narrow 60° arc this happens whenever a target circles the Demolisher.

## Options
1. **Kept** (proceeding on this): only the listed causes reset. The time keeps counting while the hull turns, so the beam comes back at the ramp it would have reached.
2. **Reset:** the beam leaving the target is a reset, like a switch.
3. **Paused:** the ramp keeps its multiplier but doesn't grow until the beam is back on.
