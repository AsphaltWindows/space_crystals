# 0612 — Disabled becomes its own vehicle-state mechanic

- **Date**: 2026-12-14T09:30:00Z
- **Answers**: —
- **Docs**: `systems/mechanics/disabled.md` (new); `systems/mechanics/disable.md > Rules` (now the tether only); `systems/mechanics/shield_regeneration_aura.md` (reference); `README.md`

## What changed and why
(user: "disabled state should definitely be its own mechanic for vehicles") The rules for what a disabled vehicle can't do (shut down, held in place, can't be pushed, attack abandoned, orders held, processes pause, auras stop, takes damage; which units: ground vehicles and a surfaced DrillUnit) move unchanged from the Psion's tether doc into a shared **Disabled (vehicle state)** mechanic, so other sources (first: the Guard's EMP Grenade, 0613) can disable vehicles. The tether doc keeps delivery: enemy-only, visible target, leash, caster stasis, queueing.

## Implementation impact
- Refactor: the disabled state should be a state any source can apply, separate from the Psion's tether. No behaviour change for the Psion.
- New designer readings: disabled by two sources at once → stays disabled until the last ends; a Psion tether on a vehicle already disabled by anything is refused; a disabled vehicle shows a timer to its owner.

## Verification
- A Psion's Disable behaves exactly as before.
- A vehicle hit by an EMP while tethered stays disabled until the later of the two ends.
