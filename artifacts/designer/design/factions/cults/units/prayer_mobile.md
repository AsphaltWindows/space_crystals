# Prayer-mobile

(Name: user, 2026-11-27.)

(user, 2026-11-27) A Cults **energy-based caster vehicle**: a wheeled vehicle carrying a **megaphone**, with **no weapon** (a pure caster). It boosts nearby Cults infantry and silences enemies in front of it.

## Entity Type - Unit
## Faction - TheCults
## UnitBase - WheeledVehicle
## Produced at - Chop Shop (consumes **2 Recruits**; Unit Control cost **2**)
## TechPrerequisite - player owns at least one **Temple** (core/tech_and_research.md > Unit Prerequisites)
## AttackAttributes - None (pure caster)
## Energy - has an energy pool for its abilities (values below). Uses **Energy, Casts and Timed Effects** (systems/mechanics/energy_and_effects.md): Inspire and Suppress are **Instant casts** (around it; an arc in front), applying **timed effects**.

## Abilities
- **Inspire**: buffs nearby own infantry with **increased movement speed** and **increased attack speed** (attack speed: **all infantry**, user, 2026-11-29; Q0221; was Recruits only). **A cast** (user, 2026-11-27): it spends energy and buffs the infantry around it at that moment for a set duration. Area, size of the buff and duration: placeholders to follow.
  - **Who** (user, 2026-11-27): every own infantry type (Recruit, Militant, Gunner, Disciple, and illusions) gets the movement speed **and the attack speed** (user, 2026-11-29; Q0221; replaces "Recruits also get the attack speed"). The attack speed applies to whatever attack the unit fires, including a Recruit's borrowed Militant attack inside a Garrison or Bastion.
  - **Stacks with augmentation** (e.g. Improved Metabolism): Inspire **multiplies** the augmented speeds (user, 2026-11-27; Q0180; systems/combat.md > AttackSpeed). **Recasting** on units that are already inspired **restarts the duration**; Inspire doesn't stack with itself.
- **Suppress**: a screech in an **arc in front of it**. Affected units **temporarily can't attack**. - **Affects every unit in the arc, enemies and own alike** (user, 2026-11-27), like friendly fire. **Not buildings**: attacking structures (turrets, Garrisons) are unaffected. **Air units in the arc are affected** too (user, 2026-11-27).
  - **What it stops** (user, 2026-11-27): **weapon attacks** and **abilities that use a weapon**. A Rocketman's **Target Lock can be maintained**, but no missile can be fired while suppressed. Other abilities (e.g. a Disciple's Shroud) are unaffected.
  - Arc size, duration and cost: placeholders to follow.

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette 56x40 space units; MaxHP 150; PointArmor 1, FullArmor 1; SightRange 7 grid units; **Groupable false** (one cast spends one vehicle's energy, as for the Disciple).
- FixedTurnRadiusMovement as the Seeker, but ForwardMaxSpeed **6 su/frame**.
- Energy: MaxEnergy 200; starts at 50; regenerates 0.5 per second.
- **Inspire** (hotkey **R**, instant, no target): 75 energy; every own infantry unit within **4 grid units** of the vehicle gets **×1.25 movement speed** (MaxSpeed) for **10 s**; they also get **×1.25 attack speed** for the same time (**every infantry unit**, user, 2026-11-29; Q0221; was Recruits only), applying to **whatever attack it fires**, including the Militant's attack a Recruit borrows inside a Garrison or Bastion (user, 2026-11-27; Q0180; replaces +1.5 su/frame and the cycle × 0.75). Both multiply after augmentations; frames: systems/combat.md > AttackSpeed.
- **Suppress** (hotkey **F**, instant, no target): 100 energy; an arc of **90° total** in front of the vehicle's current facing, **5 grid units** long; units whose centre is inside can't attack for **4 s**. The driver aims it by pointing the vehicle (user, 2026-11-27: "for now"; the alternative, clicking a direction, may be revisited).
- Cost: Chop Shop, 2 Recruits, **125 Space Crystals, 400 frames (25 s)**; requires a Temple.
- ObjectInterfaceState: BasicCombatUnitInterfaceState without attack commands, plus **R: Inspire** and **F: Suppress**.
