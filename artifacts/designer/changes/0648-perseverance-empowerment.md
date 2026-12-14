# 0648 — Shrine abilities named Perseverance and Empowerment; Temple research unlocks Empowerment

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/shrine.md > Abilities` (names, tech gate), Placeholder stats
  - `factions/cults/structures/temple.md > Research (one-offs) > Empowerment`, panel
  - References: `factions/cults/structures/README.md`, `factions/cults/units/disciple.md`, `prayer_mobile.md`, `systems/mechanics/hp_restoration.md`, `systems/mechanics/energy_and_effects.md`, `README.md`

## What changed and why
The user named the Shrine's two abilities: **Perseverance** (health regeneration for own infantry) and **Empowerment** (energy regeneration for own Disciples and Prayer-mobiles, 0647). **Empowerment must be unlocked** by a Temple one-off with the same name (user).

## Implementation impact
- Display names for both Shrine abilities.
- **Changes existing behaviour**: the Shrine's W (Empowerment) is greyed "Requires Empowerment" until the Temple research completes. Perseverance needs no research.
- Temple panel adds **R: Empowerment**. Placeholder 150 SC, BaseResearchTime 960 frames; no extra requirement (designer reading).

## Verification
- A Shrine without the research can cast Perseverance (Q) but W is greyed with the reason; after the Temple's Empowerment completes, W casts Empowerment.
