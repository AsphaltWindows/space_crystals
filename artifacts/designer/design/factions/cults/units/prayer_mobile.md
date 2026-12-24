# Prayer-mobile

(Name: user, 2026-11-27.)

(user, 2026-11-27) A Cults **energy-based caster vehicle**: a wheeled vehicle carrying a **megaphone**, with **no weapon** (a pure caster). It boosts nearby Cults infantry and silences enemies in front of it.

**Look** (user, 2026-12-23, for the Art Director; **look only**):
- A **repurposed civilian vehicle**, "maybe like a **small ambulance**", **very rugged**.
- The **megaphone on the top**.
- **Crew of two**: **one driver** and **one preacher**, which is why it **costs 2 Recruits**.

## Entity Type - Unit
## Faction - TheCults
## UnitBase - WheeledVehicle
## Produced at - Junkyard (consumes **2 Recruits**; Unit Control cost **2**)
## TechPrerequisite - player owns at least one **Temple** (core/tech_and_research.md > Unit Prerequisites)
## AttackAttributes - None (pure caster)
## Energy - has an energy pool for its abilities (values below). Uses **Energy, Casts and Timed Effects** (systems/mechanics/energy_and_effects.md): **Inspire** is an **Instant cast** (around it) and **Suppress** a **Targeted direction cast** (user, 2026-12-07; was an instant cast aimed by the vehicle's facing), both applying **timed effects**. **Cast source**: CastArc **90° total** (±45° from the vehicle's facing; placeholder; energy_and_effects.md > Cast source).

## Abilities
- **Inspire**: buffs nearby own infantry with **increased movement speed** and **increased attack speed** (attack speed: **all infantry**, user, 2026-11-29; Q0221; was Recruits only). **A cast** (user, 2026-11-27): it spends energy and buffs the infantry around it at that moment for a set duration. Area, size of the buff and duration: placeholders to follow.
  - **Who** (user, 2026-11-27): every own infantry type (Recruit, Militant, Gunner, Disciple, and illusions) gets the movement speed **and the attack speed** (user, 2026-11-29; Q0221; replaces "Recruits also get the attack speed"). The attack speed applies to whatever attack the unit fires, including a Recruit's borrowed Militant attack inside a Garrison or Bastion.
  - **Stacks with augmentation** (e.g. Improved Metabolism): Inspire **multiplies** the augmented speeds (user, 2026-11-27; Q0180; systems/combat.md > AttackSpeed). **Recasting** on units that are already inspired **restarts the duration**; Inspire doesn't stack with itself.
- **Suppress**: a screech in an **arc toward a clicked point** (user, 2026-12-07: press F, then left-click a point; the arc is centred on the direction to it). **Within its 90° CastArc** it screeches at once and the vehicle keeps driving on its orders; **outside**, it is an order: the vehicle turns toward the point, screeches, then stands (energy_and_effects.md > Targeted direction cast). The click sets the direction only. (Designer reading: with FixedTurnRadiusMovement it can't turn in place, so "turns" means it **drives round on its turning circle** until the point is within its CastArc, then screeches.) Affected units **temporarily can't attack**. - **Affects every unit in the arc, enemies and own alike** (user, 2026-11-27), like friendly fire. **Not buildings**: attacking structures (turrets, Garrisons) are unaffected. **Air units in the arc are affected** too (user, 2026-11-27).
  - **What it stops** (user, 2026-11-27): **weapon attacks** and **abilities that use a weapon**. A Rocketman's **Target Lock can be maintained**, but no missile can be fired while suppressed.
  - **Abilities can't be cast either** (user, 2026-12-23; replaces "other abilities (e.g. a Disciple's Shroud) are unaffected"): a suppressed unit **can't cast any ability** while it lasts. **Of effects already running, only channels are stopped** (user, 2026-12-23): a **channel** (e.g. a Disciple's Shroud) **ends** when Suppress lands; everything else running **carries on**: toggles (e.g. a Shadebringer's Sludge and Cover), a Rocketman's Target Lock (kept, as before), Refract, and timed effects already applied. **Three edge cases** (user, 2026-12-24; Q0337): (1) **mode switches aren't casts**: a suppressed unit **can still switch modes** (Riot Shield, Convert, Payload, Deploy and Undeploy); (2) **drain toggles are frozen**: a suppressed unit can **neither switch a toggle on nor off** (a Shadebringer's Sludge and Cover stay as they were, draining or not, until Suppress ends; an empty pool still switches them off); (3) **illusions still mirror**: a suppressed illusion still mirrors the Shroud its (unsuppressed) parent starts, even though a suppressed parent couldn't channel (accepted: a watching enemy may spot illusions this way).
  - Arc size, duration and cost: placeholders to follow.

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14; **kept by the user**, 2026-12-23): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Welded Armor) (factions/cults/structures/grease_pit.md > Research).
- Silhouette **88x52 su** (length x width; user, 2026-12-23; a rectangle (designer reading); area ×7.99 a light infantry unit for the FullArmor rule; fits one-tile gaps with 6 su a side; was 56x40); MaxHP **90** (user, 2026-12-23; was 150); PointArmor **0**, FullArmor **0** (user, 2026-12-23; was 1); SightRange **6 grid units** (user, 2026-12-23: "6 is fine"; was 7); **Groupable false** (one cast spends one vehicle's energy, as for the Disciple).
- FixedTurnRadiusMovement (user, 2026-12-23, non-treaded vehicle numbers pass; its own values, Q0323; times are from standstill to top speed and from top speed to a stop; was MinimumTurnRadius 64 su, 96 su/s forward, 48 su/s reverse, as built from the old 6 su/frame):
  - ForwardMaxSpeed **240 su/s**, as the Shadebringer and Twister (user: no need to keep up with infantry fully augmented for Metabolism without Constitution; at 240 it keeps up with plain and Inspired infantry and with Improved Metabolism up to about Level 1).
  - ForwardAcceleration **240 su/s²** (top speed in **1 s**); Deceleration **480 su/s²** (stops in **0.5 s**).
  - ReverseMaxSpeed **210 su/s**; ReverseAcceleration **210 su/s²** (reverse top in **1 s**).
  - MinimumTurnRadius **112 su**, the Raptor's (user).
- The **Shrine's Empowerment** (energy regeneration; user, 2026-12-14) also affects it (factions/cults/structures/shrine.md > Abilities).
- Energy (kept by the user, 2026-12-23, but the regeneration): MaxEnergy 200 (**250** with Fervor, Temple one-off, user 2026-12-14: factions/cults/structures/temple.md > Fervor); starts at 50; regenerates **0.75 per second** (user, 2026-12-23: the same for every energy user, systems/mechanics/energy_and_effects.md > Energy pools; was 0.5) (**0.9375** with Fervor (user, 2026-12-16: max-energy upgrades raise regeneration by the same 25%: systems/mechanics/energy_and_effects.md > Energy pools)).
- **Inspire** (hotkey **R**, instant, no target; numbers kept by the user, 2026-12-23, but the duration): 75 energy; every own infantry unit within **4 grid units** of the vehicle gets **×1.25 movement speed** (MaxSpeed) for **15 s** (user, 2026-12-23: first 20 s, then "or let's do 15 seconds"; was 10 s); they also get **×1.25 attack speed** for the same time (**every infantry unit**, user, 2026-11-29; Q0221; was Recruits only), applying to **whatever attack it fires**, including the Militant's attack a Recruit borrows inside a Garrison or Bastion (user, 2026-11-27; Q0180; replaces +1.5 su/frame and the cycle × 0.75). Both multiply after augmentations; frames: systems/combat.md > AttackSpeed.
- **Suppress** (hotkey **F**, then left-click a point; right-click or Escape cancels the targeting; numbers kept by the user, 2026-12-23): 100 energy; an arc of **90° total** centred on the direction of the clicked point, **5 grid units** long; units whose centre is inside can't attack for **4 s**. CastArc **90° total** (placeholder). (Replaces, user 2026-12-07: aimed by pointing the vehicle, "for now" on 2026-11-27.)
- Cost: Junkyard, **2 Recruits, 125 Space Crystals** (user, 2026-12-23: kept), build time **5 s** (user, 2026-12-23; was 400 frames at 16 fps, 25 s); requires a Temple.
- ObjectInterfaceState: BasicCombatUnitInterfaceState without attack commands, plus **R: Inspire** and **F: Suppress**.
