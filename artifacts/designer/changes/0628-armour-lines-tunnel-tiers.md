# 0628 — Syndicate armour lines: levels 2 and 3 need Tunnel tiers

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/overview.md > Research` (rule extended to armour lines)
  - `factions/syndicate/structures/forge.md > Research > Level requirements`
  - `README.md` (overview row)

## What changed and why
The user (option a): the Forge's armour lines follow the same rule as the weapon lines (0618): **level 2 needs a Tier 2+ Tunnel, level 3 a Tier 3 Tunnel**, anywhere in the network; level 1 needs only the Forge. So every Syndicate level line now uses Tunnel tiers.

## Implementation impact
- Combat Suits, Armored Chassis and Hardened Fuselages: level 2 greyed "Requires a Tier 2 Tunnel" (in practice always met, since the Forge is a Tier 2 expansion), level 3 "Requires a Tier 3 Tunnel" until one is finished.
- Replaces 0627's "TBD".

## Verification
- With a Forge but no Tier 3 Tunnel, after level 2 of any armour line completes, level 3 is greyed with the reason; once a Tunnel finishes upgrading to Tier 3, it can be queued.
