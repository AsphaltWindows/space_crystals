# 0518 — Looks: the Specter's bomb marker, the Transport's burrowing, and ammo pips

- **Date**: 2026-11-29T13:15:00-05:00
- **Answers**: Q0220
- **Docs**:
  - `factions/syndicate/units/specter.md > Looks` (new)
  - `factions/syndicate/units/subterranean_transport.md > Looks` (new)
  - `systems/controls/hud.md > Ammo display` (new)

## What changed and why
The user's decisions. All are placeholder looks until the art pass.
1. **The Specter's falling bomb:** everyone who sees it sees it fall. **Only its owner** also sees a **marker on its landing spot**. Enemies must not see where it was aimed.
2. **Descent and lift-off at an air door:** shrinking and fading is acceptable, but **not required**.
3. **Burrowing and surfacing:** a **progress bar** on the Transport. While it surfaces, its **reserved spot is outlined**.
4. **A burrowed Transport**, to its owner, is drawn as an **outline**.
5. **Ammo**, for units with ammo (Specter, Hornet, Dragonfly), shown to their owner:
   - an **ammo line in the InfoPanel**, for example "Bomb: 1/1" or "Unarmed";
   - **pips on the unit**;
   - **pips on each unit's square in the multi-selection InfoPanel**.

## Implementation impact
- **New client looks:**
  - an owner-only landing marker;
  - burrow and surface progress bars;
  - a reserved-spot outline;
  - an outline draw for burrowed Transports;
  - ammo line and pips, on the unit and on each portrait square.
- **No rules change.**

## Verification
1. Bomb with a Specter. Its owner sees a marker where the bomb will land, and the enemy sees only the bomb.
2. Burrow a Transport. A bar fills, and it is then drawn as an outline.
3. Select several Hornets. Each portrait square shows its ammo pips.
