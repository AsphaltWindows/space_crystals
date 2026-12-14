# 0618 — Syndicate weapon lines: levels 2 and 3 need Tunnel tiers

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/overview.md > Research` (new)
  - `factions/syndicate/structures/optics_lab.md > Research > Level requirements`
  - `README.md` (overview row)

## What changed and why
The user: "the weapon upgrades should just require appropriate tunnel tiers". Every Syndicate **weapon** level line needs, besides the previous level: **level 2 — the player owns a Tier 2+ Tunnel; level 3 — a Tier 3 Tunnel**, anywhere in the network. Level 1 needs only the research building. (Designer readings: level n ↔ Tier n; a Tunnel still upgrading doesn't count yet, per the Counting Rule.) The Syndicate's tech progression already runs through Tunnel tiers, so its research follows them rather than specific buildings.

## Implementation impact
- Laser Weapons 2 is greyed ("Requires a Tier 2 Tunnel") until a Tunnel has finished upgrading to Tier 2 or 3; Laser Weapons 3 likewise needs a finished Tier 3 Tunnel.
- Checked when queued only; losing the Tunnel afterwards cancels nothing (core/tech_and_research.md > Research Prerequisites).
- Applies to future Syndicate weapon lines too (e.g. an explosives line). Refract (one-off) needs only the Optics Lab. Armour lines' requirements not yet decided.

## Verification
- With only Tier 1 Tunnels, after Laser Weapons 1 completes, Laser Weapons 2 is greyed with the reason. Start a Tier 2 upgrade: still greyed until it finishes; then it can be queued. Level 3 likewise with a Tier 3 Tunnel.
