# 0604 — Propulsion Labs: Automated Rearming, Expanded Cargo Bay

- **Date**: 2026-12-13T15:30:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/propulsion_labs.md > Automated Rearming`, `> Expanded Cargo Bay`, `> Panel`; `factions/gdo/units/supply_chopper.md > Cargo` and `> Research upgrades`; `factions/gdo/units/{hornet,dragonfly}.md > Research upgrades`; READMEs

## What changed and why
(user) Two one-off technologies at the Propulsion Labs (user's names):
- **Automated Rearming**: GDO aircraft rearm faster at their Airfield (Hornet, Dragonfly).
- **Expanded Cargo Bay**: the Supply Chopper carries **8 infantry instead of 4** (user's value).

## Implementation impact
- Automated Rearming placeholder: RearmTimePerAmmo halved (Hornet 32 → 16 frames, Dragonfly 64 → 32); rearming under way speeds up at once (designer reading).
- Expanded Cargo Bay: infantry places 4 → 8, at once for every chopper; a vehicle still takes the whole chopper; Supplies unchanged; passenger pips up to 8.
- Panel W / E; each 150 SC + 4 Supplies, 960 frames; no extra requirement (designer readings).

## Verification
- After Automated Rearming, an empty Hornet landed on its Airfield is full again in 5 s (was 10 s).
- After Expanded Cargo Bay, a Supply Chopper takes 8 Peacekeepers; the 9th stays outside, idle.
