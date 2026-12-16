# 0702 — Militant and Gunner: theme, and the Gunner's effective damage

- **Date**: 2026-12-16T03:03:26Z
- **Answers**: —
- **Docs**: `factions/cults/units/gunner.md` (new "Its real damage is lower than on paper"; new Lore / theme with Look); `factions/cults/units/militant.md` (new Lore / theme with Look); `systems/units.md > Infantry relationships` (Gunner bullet)

## What changed and why
The user set the theme of both Cults rifle infantry:
- **Militant**: a generic grunt, given the cheapest equipment that still works. Its only purpose is to man the ranks.
- **Gunner**: carries the more expensive, harder-to-manufacture high-calibre rifles (anti-tank / anti-materiel style), slow to reload. The Cults don't like training them because of the cost, but sometimes they're needed.

For gameplay, the user added that **a Gunner's effective DPS is lower than its paper DPS**:
- **Overkill**: big shots are wasted on targets that are nearly dead.
- **Re-aiming**: during its long Aim, its targets regularly die (killed by others) and sometimes move out of range before it fires, so it has to aim again. (Corrected the same day: the user meant "die".)

The Militant opens fire more readily. The numbers pass must account for this.

**Looks**: these are designer readings, not yet confirmed by the user:
- **Militant**: cheap, mismatched, improvised kit with a light automatic weapon.
- **Gunner**: a Militant-sized figure with an outsized, well-made heavy rifle, which is what tells it apart.

## Implementation impact
None in code. This guides the numbers pass and gives the Art Director material for both units, with the looks still to be confirmed.

## Verification
None until the numbers pass sets values. Then, in a mixed infantry fight, compare the Gunner's measured damage per second with its paper value: it should come in clearly lower, and the Militant's close to its paper value.
