# 0542 — Form names: Legionnaire (Sabre/Rifle), Slinger (Missile/Rifle)

- **Date**: 2026-12-06T13:45:00-05:00
- **Answers**: —
- **Docs**:
  - Files renamed: `factions/colonists/units/sabre_legionnaire.md` → `legionnaire_sabre.md`; `rifle_legionnaire.md` → `legionnaire_rifle.md`; `missile_slinger.md` → `slinger_missile.md`; `rifle_slinger.md` → `slinger_rifle.md`
  - `factions/colonists/units/weapon_conversion.md` (Naming note) and every reference: `bio_portal.md`, `fusion_core.md`, `exophysics_engine.md`, `skysling.md`, `structures/README.md`, `lancer.md`, `systems/combat.md`, `factions/gdo/units/peacekeeper.md`, `factions/colonists/units/README.md`, `design/README.md`

## What changed and why
The user renamed the weapon forms to **Unit (Form)**: **Legionnaire (Sabre)**, **Legionnaire (Rifle)**, **Slinger (Missile)**, **Slinger (Rifle)**, replacing "Sabre Legionnaire", "Rifle Legionnaire", "Missile Slinger" (0541) and "Rifle Slinger" (0541). Same pattern as Peacekeeper / Peacekeeper (Shielded).

## Implementation impact
- Display names only (unit names, InfoPanel, production button tooltips, Convert labels: "Convert to Legionnaire (Rifle)" etc.). No rule or stat changes. Doc paths moved as listed.

## Verification
- Selecting a converted Legionnaire shows "Legionnaire (Rifle)"; the Bio Portal button reads "Legionnaire (Sabre)"; a new Slinger shows "Slinger (Missile)".
