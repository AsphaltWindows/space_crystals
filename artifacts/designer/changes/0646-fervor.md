# 0646 — Temple one-off: Fervor (max energy for Disciple, Prayer-mobile, Shrine)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/temple.md > Research (one-offs) > Fervor`, Placeholder stats (panel)
  - `factions/cults/units/disciple.md > Energy`, `factions/cults/units/prayer_mobile.md` (Placeholder stats), `factions/cults/structures/shrine.md` (Placeholder stats)
  - Indexes: `README.md`, `factions/cults/structures/README.md`

## What changed and why
The user: a Temple research, **Fervor** (user's pick from suggestions), raising **maximum energy** of the **Disciple**, **Prayer-mobile** and **Shrine**.

## Implementation impact
- Placeholder: MaxEnergy 200 → 250 for all three. Existing ones gain the maximum on completion with the extra empty, filling at their normal regeneration (designer reading).
- Temple panel adds **E: Fervor**. Placeholder 150 SC, BaseResearchTime 960 frames; no extra requirement (designer reading).

## Verification
- After Fervor, a Disciple at 200/200 shows 200/250 and keeps regenerating to 250; a Shrine likewise fills to 250 at its Recruit-driven rate.
