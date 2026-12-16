# 0754 — Phase splits: Rocketman, Sabre, Recruit, Grenadier

- **Date**: 2026-12-16T20:35:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Phase splits` (new); timing notes in `factions/gdo/units/rocketman.md`, `factions/colonists/units/legionnaire_sabre.md`, `factions/cults/units/recruit.md`, `factions/syndicate/units/grenadier.md`

## What changed and why
The user gave the phase splits for four units. **Firing is short for all of them** (the user isn't sure yet how long).

| Unit (cycle) | Split |
|---|---|
| Rocketman (2.5 s) | moderate Aim, short Cooldown, longer Reload |
| Legionnaire (Sabre) (0.875 s) | half Cooldown; the rest split evenly (designer reading: Aim, Firing, Reload about 0.146 s each) |
| Recruit (0.75 s) | half Cooldown (0.375 s); the rest split evenly (designer reading: Aim, Firing, Reload 0.125 s each) |
| Grenadier (1.5 s) | half Reload (0.75 s); the rest mostly Cooldown, with short Aim and Firing |

## Implementation impact
- **Recruit** at 16 fps: Aim 2, Firing 2, Cooldown 6, Reload 2 frames. Augmentation's attack speed then applies.
- **Sabre** at 16 fps: Cooldown 7 frames; the other 7 split as evenly as whole frames allow (e.g. 2 / 2 / 3; Director's rounding).
- **Rocketman** and **Grenadier**: exact numbers are still to confirm with the user. Until then, use the qualitative shape within the new cycles (0751, 0752).

## Verification
- A Sabre Legionnaire or Recruit stands still for about half of each attack cycle after the hit.
- A Grenadier can move again for the last half of each cycle.
