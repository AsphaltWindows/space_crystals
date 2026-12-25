# 1060 — Prospector: Unit Control 3, freed when deploying starts

- **Date**: 2026-12-25T07:40:00Z
- **Answers**: —
- **Docs**:
  - `factions/gdo/units/prospector.md` (Placeholder stats: UnitControlCost)
  - `factions/gdo/structures/factory.md` (Prospector line)
  - `factions/gdo/overview.md > Unit Control` (exception note)

## What changed and why
The user set the Prospector's **Unit Control to 3** (was 2) and chose when it is freed: **as soon as deploying into an Outpost starts** (option B). This mirrors a Colonists Drone's Beacon Capacity (`factions/colonists/economy.md > Beacon Capacity during deployment`).

Deploying can't be cancelled, so the Unit Control never has to be taken back. The Outpost itself costs no Unit Control. The docs said nothing before: Unit Control counted "for as long as the unit lives", which left the deploy moment open.

## Implementation impact
- **UnitControlCost 2 → 3.** It is reserved when production starts, as for every unit.
- **New**: the Prospector's 3 Unit Control is freed on the first frame of its Deploy into Outpost, not when the Outpost appears 5 s later. Freed room can start a waiting production at once.
- If a Prospector is destroyed before deploying, its Unit Control is freed as usual on death.

## Verification
- Building a Prospector raises used Unit Control by 3.
- Order it to deploy. Used Unit Control drops by 3 the moment deploying begins, not at the end of the 5 s.
- A Factory queue waiting for 3 Unit Control starts production right then.
