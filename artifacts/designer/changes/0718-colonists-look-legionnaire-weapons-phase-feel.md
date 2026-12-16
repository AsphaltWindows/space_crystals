# 0718 — Colonists species look; Legionnaire weapons; how control-friendly each attack phase is

- **Date**: 2026-12-16T04:54:12Z
- **Answers**: —
- **Docs**: `factions/colonists/overview.md > Look (species)` (new); `factions/colonists/units/legionnaire_sabre.md`, `legionnaire_rifle.md` (weapon and look notes; timing notes); `systems/combat.md > AttackPhase` (new tuning principle); `systems/units.md > Infantry relationships` (new Attack feel bullet)

## What changed and why
- **Colonists species** (user): aliens with a **tail**; a hybrid of the Protoss (StarCraft), Frieza's final form (Dragon Ball Z) and the "Architects" of the Prometheus / Alien films (the Engineers); **pale, bluish, mostly smooth skin**. Their infantry wear **combat suits**.
- **Legionnaire (Sabre)**: an **energy weapon** with **high overall DPS**.
- **Legionnaire (Rifle)**: **a bit clunky**. It's **more bursty than the Guard** but has **lower overall DPS**, and its cycle is **skewed toward Aim and Cooldown**.
- **Phase principle** (user): a long Aim is the **worst**, a long Cooldown is **in the middle**, and a long Reload is the **most control-friendly**. An attack weighted toward Aim and Cooldown is clunky; one weighted toward Reload is microable. The Militant isn't clunky, but there's little to gain from micro on so fast an attack.
- **Orderings**:
  - **Clunkiness**: Gunner > Legionnaire (Rifle) > Guard > Peacekeeper.
  - **Burst per shot**: Legionnaire (Rifle) > Guard, and Peacekeeper > Guard > Militant.
  - **Overall DPS**: Guard > Legionnaire (Rifle).

## Implementation impact
None in code; these guide the numbers pass. The Legionnaire (Rifle)'s placeholder timings (Aim 3, Reload-heavy) don't yet fit "skewed toward Aim and Cooldown". For the Art Director: the species look above applies to every Colonists unit with a visible body.

## Verification
None until values are set.
