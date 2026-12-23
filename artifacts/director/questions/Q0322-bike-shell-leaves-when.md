# Q0322 — When does the Assault Bike's shell leave: 0.125 s or 0.25 s after it starts aiming?

- **Date**: 2026-12-22T22:57:00Z
- **Blocking**: no. Proceeding on the docs as they stand: the shell is spawned at the end of Firing, 0.25 s after
  aiming starts.
- **Docs**: `systems/mechanics/multi_hit_attacks.md` (Deliveries inside Firing), `systems/combat.md >
  DoublyDisjointed`, `factions/syndicate/units/assault_bike.md > AttackAttributes`

## Question
Change entry 0878's Verification says the Bike's shell leaves 0.125 s after it starts aiming at a fresh target. The
docs put it at the end of Firing, 0.125 + 0.125 = 0.25 s after aiming starts. Which is meant?

## Context
While building the light vehicles' new numbers: the Bike's phases are Aim 0.125 s, Firing 0.125 s, Cooldown 0.25 s
and Reload 1.5 s. `systems/mechanics/multi_hit_attacks.md` says a delivery is what the end of Firing does for a
single-hit attack, and for a DoublyDisjointed attack that is a projectile spawning. The sim spawns every projectile
there (the grenade, the missile, the shell). The target location is still locked at the end of Aiming, as
`systems/combat.md > DoublyDisjointed` says. So the shell leaves 0.25 s after aiming starts, not the check's 0.125 s.

## Options
- **The end of Firing (as built)**: the check would read 0.25 s. Nothing changes in the sim.
- **The end of Aiming**: the shell leaves as Firing begins, and the rest of Firing is the unit's follow-through. This
  would change when every DoublyDisjointed and HeadDisjointed projectile spawns (the grenade and the missiles too),
  and the multi-hit rule for those types.
