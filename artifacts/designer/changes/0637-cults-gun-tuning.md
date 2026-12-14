# 0637 — Cults Gunworks: Gun Tuning weapon line (Gunworks now enterable)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/gunworks.md > Research` (Gun Tuning, Level requirements, Costs, Panel), Placeholder stats
  - `factions/cults/units/recruit.md` (Enter Gunworks; right-click resolution)
  - `systems/controls/commands.md` (Enter targets)
  - Upgrades per level: `factions/cults/units/militant.md`, `gunner.md`, `seeker.md`, `sparrow.md`
  - Indexes: `README.md`, `factions/cults/structures/README.md`

## What changed and why
Cults research begins. The user: the Gunworks researches **Gun Tuning** (user's name), **3 levels**, raising the Damage of the **Militant, Gunner, Seeker, Sparrow**, and thereby the Garrison and Bastion (whose occupants fire). The **Hand of Heaven is excluded** (user).

## Implementation impact
- **The Gunworks becomes enterable** by Recruits (staffing research; Cults exception) with its panel: Q Gun Tuning, A/S/D/F release a kind, V Eject All, X Cancel Upgrade. Replaces "not enterable until its research is designed" (Q0093/0319) for the Gunworks; the Machine Shop stays unenterable for now.
- Recruits in a Garrison/Bastion fire the Militant's attack **including** Gun Tuning (designer reading).
- Per-level placeholders: Militant +1, Gunner +2, Seeker +1, Sparrow +1 Damage.
- Costs (placeholders, Space Crystals only): 100 / 175 / 250 SC; BaseResearchTime 960 / 1200 / 1440 frames (with 1 Recruit).
- **TBD**: level 2/3 requirements.

## Verification
- Right-click an own Gunworks with Recruits: they enter; Q queues Gun Tuning 1, which progresses faster with more Recruits inside and pauses with none.
- After level 1, a Militant hits a 0-armour target for 5 (was 4); a Recruit firing from a Garrison does 5 too; a Hand of Heaven is unchanged.
