# 0776 — Max-energy upgrades also raise energy regeneration by 25%

- **Date**: 2026-12-17T00:25:00Z
- **Answers**: —
- **Docs**: `systems/mechanics/energy_and_effects.md > Energy pools`; `factions/cults/structures/temple.md > Fervor`; `factions/colonists/structures/fusion_core.md > Power Cells`; `factions/colonists/structures/psionic_amplifier.md > Psionic Resonance`; energy lines in `factions/cults/units/{disciple,prayer_mobile}.md`, `factions/cults/structures/shrine.md`, `factions/colonists/units/{psion,transporter,shield_battery}.md`

## What changed and why
The user ruled that any research raising MaxEnergy by 25% (200 → 250) **also raises energy regeneration by 25%**.

| Research | Unit | Regeneration |
|---|---|---|
| Fervor | Disciple, Prayer-mobile | 0.5 → 0.625 per second |
| Fervor | Shrine | 0.25 → 0.3125 per Recruit inside (2.5 per second when full) |
| Power Cells | Transporter, Shield Battery | 0.75 → 0.9375 per second |
| Psionic Resonance | Psion | 0.75 → 0.9375 per second |

The designer read the rule as multiplying each pool's own base rate (the per-Recruit rate for the Shrine). It does not multiply timed boosts such as Empowerment's +1 per second. The user has not confirmed this reading.

## Implementation impact
New effect on three existing one-off researches: when one completes, the affected pools regenerate 1.25 times faster from then on. The MaxEnergy increases are unchanged. All rates are still placeholders.

## Verification
- Time a Disciple's energy regeneration before and after Fervor. It goes from 0.5 to 0.625 per second.
- Under Empowerment after Fervor, it regenerates 1.625 per second (0.625 + 1).
