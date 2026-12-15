# 0660 — Colonists: armour coverage, per-unit upgrade stats, research panels

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/structural_analyzer.md > Research` (coverage), ObjectInterfaceState
  - `factions/colonists/structures/fusion_core.md > Research` (Shield Generators value), ObjectInterfaceState
  - `factions/colonists/structures/exophysics_engine.md` ObjectInterfaceState
  - Upgrades per level in every Colonists unit (`units/*.md`) and in `structures/plasma_turret.md`, `skysling.md`

## What changed and why
- **Armour coverage** (user: the **Drone takes Adaptive Plating**, the vehicle line): Adaptive Suits: Legionnaire (both forms), Slinger (both forms), Psion. Adaptive Plating: Lancer, Warden, Demolisher, Shield Battery, Drone. Adaptive Spaceframes: Talon, Carrier, Observer, Transporter.
- **Upgrades per level** (designer placeholders, standing permission; core/tech_and_research.md > Upgrade stats): Legionnaire (Sabre) +2, (Rifle) +1, Slinger (Rifle) +1, Psion +3, Lancer +1 per hit (after falloff), Demolisher +1 per hit (ramped), Talon +1, Plasma Turret +2 (Energy Weapons); Slinger (Missile) +1/missile, Warden missiles +1/missile and torpedoes +10 total area, Skysling +1/missile (Antimatter Generators). Armour +1/+1 per level; Demolisher, Shield Battery, Carrier +1/+2.
- **Shield Generators** (designer reading, flagged to the user): one bonus for every Colonists object, as the base rate is shared: +1 Shields/s per level (4 → 7). Aura bonuses add on top.
- **Panels** (designer reading): Fusion Core Q Shield Generators, W Energy Weapons, E Plasma Drills; Exophysics Engine Q Antimatter Generators, W Field Catalysts; Structural Analyzer Q Adaptive Suits, W Adaptive Plating, E Adaptive Spaceframes, R Compact Storage; X Cancel Upgrade; queue 5.

## Implementation impact
- The three tech buildings get research panels (previously "no commands beyond selection").
- Costs/times: numbers pass (gated by resource types, 0656).

## Verification
- After Adaptive Plating 1, a Drone's armour reads +1/+1; after Shield Generators 2, an idle damaged Colonists building regenerates 6 Shields/s.
- A Demolisher with Energy Weapons 1 deals 7 per hit at first, 21 at full ramp.
