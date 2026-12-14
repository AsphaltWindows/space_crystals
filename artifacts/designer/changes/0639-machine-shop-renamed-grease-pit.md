# 0639 — Cults Machine Shop renamed Grease Pit

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/machine_shop.md` → **`factions/cults/structures/grease_pit.md`** (renamed file, note at the top)
  - Every reference updated: `README.md`, `systems/controls/commands.md`, `factions/cults/economy.md`, `factions/cults/structures/README.md`, `junkyard.md`, `factions/cults/units/README.md`, `recruit.md`, `bastion.md`

## What changed and why
The user: the Cults **Machine Shop** (vehicle/air research, unlocks the Bastion) is renamed **Grease Pit**, so it and the Junkyard (0638) are clearly distinct. Name only; no rule changed.

## Implementation impact
- Rename the structure (display name, identifiers, build menu label, "Requires a Grease Pit" for the Bastion). Behaviour unchanged.

## Verification
- The Recruit's build menu, the building's info panel and the Bastion's greyed button ("Requires a Grease Pit") say "Grease Pit"; nothing says "Machine Shop".
