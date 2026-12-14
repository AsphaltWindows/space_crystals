# 0638 — Cults Chop Shop renamed Junkyard

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/chop_shop.md` → **`factions/cults/structures/junkyard.md`** (renamed file, note at the top)
  - Every reference updated: `README.md`, `core/entities.md`, `systems/mechanics/production.md`, `factions/syndicate/tunnels.md`, `factions/cults/economy.md`, `factions/cults/structures/README.md`, `machine_shop.md`, `airstrip.md`, `factions/cults/units/README.md`, `recruit.md`, `seeker.md`, `hand_of_heaven.md`, `bastion.md`, `prayer_mobile.md`

## What changed and why
The user: the Cults vehicle production building **Chop Shop** is renamed **Junkyard**, since "Chop Shop" and "Machine Shop" were too easily confused. Name only; no rule changed.

## Implementation impact
- Rename the structure (display name, identifiers, build menu label, tooltips, "Requires a ..." messages). Behaviour unchanged.

## Verification
- The Recruit's build menu, the building's info panel and any requirement messages say "Junkyard"; nothing says "Chop Shop".
