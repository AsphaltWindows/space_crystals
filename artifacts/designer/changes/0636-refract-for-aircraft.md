# 0636 — Refract for the Phantom and Specter; Syndicate research complete

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/units/phantom.md > Refract (ability)` (new), Placeholder stats, ObjectInterfaceState
  - `factions/syndicate/units/specter.md > Refract (ability)` (new), Panel
  - `factions/syndicate/structures/optics_lab.md > Research > Refract`
  - `systems/mechanics/refract.md` (users), `systems/mechanics/stealth_and_detection.md`, `systems/mechanics/ability_cooldowns.md` (indexes)
  - `factions/syndicate/units/README.md`

## What changed and why
The user: Syndicate research is **complete** (Vault and Hideout have none). And the **Phantom** and **Specter** get **Refract** too (not the Prism), unlocked by the same Optics Lab Refract research. Earlier "the Phantom has no ability for now" (0615) is superseded.

## Implementation impact
- Phantom and Specter: **D: Refract**, instant, same rules and placeholders (5 s invisible, 30 s cooldown), Tech gate Refract.
- Phantom: firing its laser ends it. Specter: **dropping its bomb** (its Firing phase) ends it, so the bomb falls from a visible Specter (designer reading).
- Specter can't cast it while inside the network or during landing/lift-off at the air doors (designer reading).
- Refract research requirement unchanged (Vehicle Assembly).

## Verification
- After Refract research, a Phantom pressing D vanishes for enemies (refraction only); its first laser shot makes it visible.
- A refracted Specter flies over enemy anti-air unseen and becomes visible the moment it releases its bomb; enemy detectors reveal it throughout.
