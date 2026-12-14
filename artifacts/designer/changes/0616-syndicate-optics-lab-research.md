# 0616 — Syndicate Optics Lab research: Laser Weapons line and Refract; UpgradesPerLevel stat field

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `core/entities.md > Object Type > UpgradesPerLevel` (new field)
  - `systems/units.md > Unit` (UpgradesPerLevel field)
  - `core/tech_and_research.md > Research > Upgrade stats (every unit)` (per weapon; in the stat templates)
  - `factions/syndicate/structures/optics_lab.md` (intro, Commands, new Research section)
  - `factions/syndicate/units/assault_bike.md > Refract`, `factions/syndicate/units/shadebringer.md > Refract` (tech gate)
  - `systems/mechanics/refract.md > Tech gate` (new)
  - Upgrades per level: `factions/syndicate/units/guard.md`, `phantom.md`, `laser_battery.md` (Placeholder stats), `factions/syndicate/structures/laser_turret.md` (Placeholder stats)
  - Indexes: `README.md`, `factions/syndicate/structures/README.md`, `factions/syndicate/units/README.md`

## What changed and why
- **UpgradesPerLevel is a stat field of every Object Type** (user): each unit and building lists, per research level line that upgrades it, **+x Damage for each of its weapons** (a value per weapon when it has more than one) and **+y PointArmor / +z FullArmor** for armour lines. This formalises 0600's rule in the stat templates for all factions.
- **Syndicate research begins at the Optics Lab** (user):
  - **Laser Weapons** (user's name), 3 levels: raises Damage of the Guard, Laser Battery, Phantom and Laser Turret. For the Laser Battery the line raises the surge formula's constant (designer reading), so normal, empty-battery and Amplify surges all gain; relayed Prism hits carry it (they sum the Batteries' surges).
  - **Refract** one-off: unlocks Refract (0615) for the Assault Bike and the Shadebringer. Before it, Refract is greyed "Requires Refract".

## Implementation impact
- Refract from 0615 is now **tech-gated**: not available until the Optics Lab's Refract research completes.
- The Optics Lab gains a research panel: Q Laser Weapons (next level), W Refract, X Cancel Upgrade; research queue 5 (designer reading).
- Per-level bonuses (placeholders): Guard +2, Phantom +1, Laser Turret +2 Damage; Laser Battery +0.4 to the surge constant (4 → 4.4 / 4.8 / 5.2).
- Placeholder costs: L1 100 SC / 60 s; L2 175 SC + 2 Supplies / 75 s; L3 250 SC + 4 Supplies / 90 s; Refract 150 SC + 2 Supplies / 60 s.
- **TBD**: Laser Weapons level 2/3 building requirements (only "previous level done" for now); Syndicate armour lines and other research buildings to come.

## Verification
- Build an Optics Lab: its panel shows Laser Weapons 1 and Refract. Before researching Refract, an Assault Bike's and a Shadebringer's D button is greyed "Requires Refract"; after, they can Refract.
- Research Laser Weapons 1: a Guard's shot on a 0-armour target does 20 instead of 18; a Laser Battery's normal surge does about 20.5 instead of 18.6; queuing level 2 becomes possible only once level 1 is done.
- Cancelling a queued level refunds its full cost.
