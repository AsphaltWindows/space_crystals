# Shield Battery

(Named by the user, 2026-12-06.)

(user, 2026-12-06) A Colonists **treaded support vehicle with no attack**, built around the Colonists' shields. It has **energy** and three abilities: **Overcharge** (raises one unit's shields beyond its maximum for a while), a **shield regeneration aura** (switched on, draining energy) and **Stasis Shield** (puts one unit, own or enemy, in stasis: it can't move, attack or take damage).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - TrackedVehicle (turns in place; **directional armor** and **crushes enemy Light Infantry**, as every tracked vehicle: systems/units.md)
## Produced at - Heavy Portal
## Unit Prerequisite - player owns at least one **Fusion Core** and at least one **Structural Analyzer** (user, 2026-12-06; the Structural Analyzer is the rule for every Colonists treaded vehicle)
## TurretAttributes - None
## AttackAttributes - None (no attack)

## Energy
Uses **Energy, Casts and Timed Effects** (systems/mechanics/energy_and_effects.md): an energy pool; **Overcharge** and **Stasis Shield** are **Targeted unit casts**; the **Regeneration Field** is a **Drain toggle** on the Battery's own energy. Not Groupable (one cast spends one Battery's energy).
- **Cast source**: CastArc **360°** (energy_and_effects.md > Cast source): it never turns to cast.
- **Cast range** (designer reading): a targeted cast needs the target within the cast range (edge to edge, as weapon Range). **Like a turret** (user, 2026-12-07; Q0235; energy_and_effects.md > Targeted unit cast > Casting and the caster's orders): in range, the Battery casts at once and **keeps driving** on its orders; out of range, the cast is an order that **replaces** them: it drives into range, casts, then stands. A new cast on a unit in range while it is driving to cast on a far one **drops the far one**, so it stops.

## Overcharge
(user, 2026-12-06) Targets **one own unit** (with Shields). A **timed effect** (buff):
- On the cast, the unit gets **+X MaxShields and +X current Shields** (user).
- For the duration, its **natural shield regeneration** refills up to the **raised maximum** (user).
- When it **wears off**, MaxShields drop back and current Shields are **cut down to no more than the maximum** (user).
- **Through a transformation** (user, 2026-12-07; Q0238):
  - **A unit switching forms keeps it** (e.g. a Slinger or Legionnaire converting its weapon: factions/colonists/units/weapon_conversion.md): same unit, so the raised maximum and the remaining time carry over.
  - **A unit becoming a building loses it** (a Drone deploying into a Beacon: factions/colonists/economy.md > Beacon Deployment), because Overcharge is for units only: it ends when the unit becomes a structure, and its Shields are cut down to no more than the new maximum at once (as when it wears off).
- **Recast on the same unit** (designer reading, energy_and_effects.md > Timed effects: doesn't stack with itself): restarts the duration and grants +X current Shields again, up to the raised maximum.

## Regeneration Field
(user, 2026-12-06) A **regeneration aura**, switched **on and off** by the player, **draining the Battery's energy** while on (energy_and_effects.md > Drain toggle; its pool is the Battery's energy).
- While on, own Colonists units **and buildings** whose **centre** is within its radius **regenerate Shields faster** (designer reading: buildings included, as shield regeneration covers both; how much: placeholder below).
- Not a timed effect: it applies only while they are inside and the field is on. Several fields **don't stack** (the fastest applies) (designer reading).
- It switches off when energy runs out, as every drain toggle.

## Stasis Shield
(user, 2026-12-06) Puts **one unit, own or enemy**, in **stasis** (systems/mechanics/stasis.md: it can't act and nothing can affect it, frozen in time, no early release; rules moved there 2026-12-11, unchanged).
- **Targets**: **units only**, never buildings (user, 2026-12-06); an enemy must be visible, i.e. detected if hidden.
- **A unit already in stasis can't be targeted** (user, 2026-12-06): the click is refused with the unavailable-command feedback (systems/controls/interface.md > Pressing an unavailable command), and no energy is spent. A Shift-queued Stasis Shield whose target is in stasis when its turn comes is dropped likewise. Likewise refused on a unit being transported (Q0234).
- Duration, cost and cast range: placeholder stats below.

**Placeholder stats** (designer, 2026-12-06, user's standing permission; tune in the numbers pass):
- Silhouette **64x48 su** (length x width); MaxHP **200**; MaxShields **150**; PointArmor **2**, FullArmor **2**; SightRange **8 grid units**; **Groupable false**; **BeaconCapacityCost 3**.
- SpeedTurnRadiusMovement: MaxSpeed **4 su/frame**; Acceleration 0.3 su/frame²; Deceleration 1 su/frame²; TrackWidth 36 su; ReverseMaxSpeed 2.
- Energy: **MaxEnergy 200**; starts at **50**; regenerates **0.75 per second**.
- **Overcharge** (hotkey **R**): **50 energy**; cast range **6 grid units**; **+50 MaxShields and Shields** for **20 s (320 frames)**.
- **Regeneration Field** (hotkey **D**, toggles on/off): drains **2 energy per second** while the Battery's own 0.75 per second regeneration goes on (Q0240): **net −1.25 per second**, so a full Battery (200) holds the field on for **160 s**; needs **10 energy** to switch on; radius **5 grid units** from the Battery's centre; Shields regenerate **×3** (12 per second at the base rate; a Fusion Core upgrade raises the base it multiplies).
- **Stasis Shield** (hotkey **F**): **100 energy**; cast range **7 grid units**; **8 s (128 frames)**.
- Cost: Heavy Portal, **150 Space Crystals, 480 frames (30 s)**; hotkey **W** (greyed until both a Fusion Core and a Structural Analyzer stand).
- ObjectInterfaceState: BasicCombatUnitInterfaceState **without attack commands** (Q Move, W Reverse, E Hold Position, S Patrol, X Stop), plus **R: Overcharge**, **D: Regeneration Field** (on/off), **F: Stasis Shield**. Right-click: as a vehicle without an attack.
