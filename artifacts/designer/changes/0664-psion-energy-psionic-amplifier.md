# 0664 — Psion energy; Preserve renamed Preservation; Psionic Amplifier research

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/psion.md > Abilities`, `> Preservation`, Placeholder stats, panel
  - `factions/colonists/structures/psionic_amplifier.md > Research` (Psionic Resonance, Preservation), ObjectInterfaceState
  - `systems/mechanics/ability_cooldowns.md`, `energy_and_effects.md > Used by`, `disable.md` (Shift-queue check), `stasis.md` (rename)
  - `factions/colonists/structures/README.md > Upgrade Layout`, indexes

## What changed and why
The user:
- **The Psion gets an energy pool. Disable and Preservation cost energy; Phase Anchor / Phase Shift keeps its cooldown.** Replaces "all on cooldowns, no energy" (2026-12-11). Disable and Preservation lose their cooldowns (designer reading of the split).
- **Preserve is renamed Preservation** (ability and research), everywhere.
- **Psionic Amplifier** researches two one-offs: **Psionic Resonance** (Psion MaxEnergy up) and **Preservation** (unlocks the ability: Tech gate, checked continuously, existing Psions gain it).

## Implementation impact
- Psion energy (designer placeholders): MaxEnergy 200 (250 with Psionic Resonance), starts 50, regen 0.75/s; none in stasis. Disable **50 energy**, Preservation **75 energy** (user's placeholders, numbers later). Phase Anchor cooldown 15 s unchanged.
- Removes the Disable (20 s) and Preserve (30 s) cooldowns.
- Preservation (D) greyed "Requires Preservation" until researched.
- Energy shown to every player, as every energy pool. Shift-queued Disable/Preservation check energy when their turn comes.
- Psionic Amplifier panel: Q Psionic Resonance, W Preservation, X Cancel Upgrade; queue 5. Costs: one-off placeholders (0661).

## Verification
- A new Psion shows 50/200 energy; Disable is castable at once, then again only after regenerating 50 (about 67 s) — no cooldown timer.
- D is greyed until Preservation is researched; then it costs 75 energy; energy doesn't regenerate during the 3 s stasis.
- Phase Anchor still shows a 15 s cooldown.
- After Psionic Resonance, the Psion's max energy reads 250.
