# 0502 — The Specter's bomb is for buildings and clumps; correction: the Prism never descends into a Tunnel

- **Date**: 2026-11-29T10:15:00-05:00
- **Answers**: Q0218; corrects 0501 (Q0213)
- **Docs**:
  - `factions/syndicate/units/specter.md > AttackAttributes` (role)
  - `systems/mechanics/aircraft_landing.md > Landed aircraft` and `> Used by`

## What changed and why
**Q0218, option 1, intended.** The Specter's bomb is for **buildings and clumps**. By the AoE share rule, a lone unit takes about 10 of the 400. Killing a lone unit with it takes one that is already badly damaged, so the doc's "if the bomb kills the target" branch is mostly reached that way.

**Correction to 0501.** The user pointed out that **the Prism can't descend into Tunnels**: it is the only unit that can't re-enter the network. 0501 and the landing doc's "Used by" wrongly listed it with the air-door landers. Q0213's rule (a unit descending through a destroyed Tunnel's door dies with it) applies to the **Phantom and the Specter** only. The Prism only leaves through an air door, and never lands.

## Implementation impact
- **Specter:** none.
- **Prism:** if anything lets a Prism enter or descend through an air door, that is a bug.

## Verification
- **Specter:** a lone Militant survives one Specter bomb with about 10 damage. A 3x3 building under the circle takes far more.
- **Prism:** it has no Enter on own Tunnels.
