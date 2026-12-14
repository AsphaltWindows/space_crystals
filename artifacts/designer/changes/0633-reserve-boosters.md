# 0633 — Orbital Command one-off: Reserve Boosters (more Prism thrust charges, new Prisms only)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/orbital_command.md` (intro, Commands, new Research section)
  - `factions/syndicate/units/prism.md > Movement`, Placeholder stats (Thrust charges)
  - `core/tech_and_research.md > Faction Exceptions > Syndicate — Reserve Boosters is for new Prisms only` (new)
  - Indexes: `README.md`, `factions/syndicate/structures/README.md`

## What changed and why
The user: the Orbital Command researches **Reserve Boosters**, which **increases the number of thrust charges** Prisms have. It applies **only to Prisms created after it is fully researched** (production completes after the research completes); existing Prisms keep their charges. This is an exception to research shared rule 1. Numbers later with unit stats (user).

## Implementation impact
- Prism thrust charges become a per-Prism value fixed when the Prism is made: 3 normally, 5 with Reserve Boosters (placeholder).
- Orbital Command gains a research panel: Q Reserve Boosters, X Cancel Upgrade; queue 5. Placeholder 150 SC + 2 Supplies, 960 frames. Requirement: none beyond the Orbital Command (designer reading).

## Verification
- Launch a Prism, then research Reserve Boosters: that Prism still has 3 charges. A Prism produced afterwards has 5.
- A Prism whose production was under way when the research completed: it finishes after, so it gets 5.
