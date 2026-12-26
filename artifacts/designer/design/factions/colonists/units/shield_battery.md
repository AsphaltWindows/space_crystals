# Shield Battery

(Named by the user, 2026-12-06.)

(user, 2026-12-06) A Colonists **treaded support vehicle with no attack**, built around the Colonists' shields. It has **energy** and three abilities: **Overcharge** (raises one unit's shields beyond its maximum for a while), a **shield regeneration aura** (**passive** since 2026-12-12: always on, free; originally switched on, draining energy) and **Stasis Shield** (puts one unit, own or enemy, in stasis: it can't move, attack or take damage).

**Lore** (user, 2026-12-24; lore, not its gameplay use):
- A Colonists **support vehicle dispatched to help standard planetary deployments** cope with **particularly harsh or toxic environments**, or **outright hostile fauna** (military resistance).
- It provides a **mobile power source for nearby units' and buildings' shield generators** (designer reading of "nearby unit and build shield generators": its Regeneration Field), and can put **spare power into energy-shield abilities** (Overcharge, Stasis Shield) that help **preserve Colonist personnel and equipment**.

**Look** (user, 2026-12-24, for the Art Director; **look only**):
- A **relatively compact** vehicle **on treads**: it forgoes the more energy-expensive hovercraft engine (unlike the Colonists' hover vehicles) so that its **power generation goes to its support role** (lore and look).
- A **power generator** on board.
- An **antenna-like fixture** that **emits the shield-reinforcing field** (user, 2026-12-24): the visible source of its Regeneration Field.
- A **centralised 360° turret cabin**: the **driver** sits in it, with a view all round to use the vehicle's functions. One crew member (designer reading). It is a cabin, not a weapon turret: the Shield Battery has no attack. **It is the cast source: it turns to face a target before casting** (user, 2026-12-25; Energy > Cast source, below).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - TrackedVehicle (turns in place; **directional armor** and **crushes enemy Light Infantry**, as every tracked vehicle: systems/units.md)
## Produced at - Heavy Portal
## Unit Prerequisite - player owns at least one **Fusion Core** and at least one **Structural Analyzer** (user, 2026-12-06; the Structural Analyzer is the rule for every Colonists treaded vehicle)
## TurretAttributes - The cabin (cast source only, no weapon): TurnAngle **360°**, TurnRate **180° per second** (user, 2026-12-25: "180/s is good", briefly 120; a half-turn in 1 s, as the Hand of Heaven's turret)
- **At rest** (user, 2026-12-26; Q0351): with no cast to aim, the cabin **turns back to face the hull's front**, at 180° per second.
- **Target leaves range while the cabin turns** (user, 2026-12-26; Q0351): the cast becomes an order and replaces the battery's orders. The battery drives back into range, the cabin finishes turning, the cast goes off, and the battery then stands (systems/mechanics/energy_and_effects.md > Cast source (like a turret)).
## AttackAttributes - None (no attack)

## Energy
Uses **Energy, Casts and Timed Effects** (systems/mechanics/energy_and_effects.md): an energy pool; **Overcharge** and **Stasis Shield** are **Targeted unit casts**. (The **Regeneration Field** is passive and uses no energy: below.) Not Groupable (one cast spends one Battery's energy).
- **Cast source: the cabin** (user, 2026-12-25; was: casts instantly in any direction, "it never turns to cast"): CastArc **360°**, so the **hull never turns to cast**, but the **cabin must turn to face the target** first, at **180° per second**: Overcharge and Stasis Shield go off once the cabin's forward line **crosses the target's shape** (the line-of-fire test: systems/controls/command_behaviors.md > AttackingObject, Aiming). It **keeps driving** while the cabin turns, as a turret does (energy_and_effects.md > Cast source). The Regeneration Field is passive and needs no facing. (Designer's proposal, accepted by the user with the turn rate.)
- **Cast range** (designer reading): a targeted cast needs the target within the cast range (from its centre to the target's edge, as weapon Range: systems/combat.md > Range Measurement). **Like a turret** (user, 2026-12-07; Q0235; energy_and_effects.md > Targeted unit cast > Casting and the caster's orders): in range, the Battery casts at once and **keeps driving** on its orders; out of range, the cast is an order that **replaces** them: it drives into range, casts, then stands. A new cast on a unit in range while it is driving to cast on a far one **drops the far one**, so it stops.

## Overcharge
(user, 2026-12-06) Targets **one own unit** (with Shields). A **timed effect** (buff):
- On the cast, the unit gets **+X MaxShields and +X current Shields** (user).
- For the duration, its **natural shield regeneration** refills up to the **raised maximum** (user).
- When it **wears off**, MaxShields drop back and current Shields are **cut down to no more than the maximum** (user).
- **Through a transformation** (user, 2026-12-07; Q0238):
  - **A unit switching forms keeps it** (e.g. a Slinger or Legionnaire converting its weapon: factions/colonists/units/weapon_conversion.md): same unit, so the raised maximum and the remaining time carry over.
  - **A unit becoming a building loses it** (a Drone deploying into a Beacon: factions/colonists/economy.md > Beacon Deployment), because Overcharge is for units only: it ends when the unit becomes a structure, and its Shields are cut down to no more than the new maximum at once (as when it wears off).
- **Also granted by the Carrier** (user, 2026-12-12): Talons charged aboard a Carrier gain this same Overcharge when they leave it (factions/colonists/units/carrier.md > Charging).
- **Recast on the same unit** (designer reading, energy_and_effects.md > Timed effects: doesn't stack with itself): restarts the duration and grants +X current Shields again, up to the raised maximum.

## Regeneration Field
(user, 2026-12-06; **made passive**, user, 2026-12-12) Uses **Shield Regeneration Aura** (systems/mechanics/shield_regeneration_aura.md): always on, free, no toggle (replaces the energy-draining on/off toggle of 2026-12-06); doesn't stack with other such auras; gives nothing while the Battery is disabled or in stasis.
- **Who it affects**: own Colonists **ground units and buildings** (user, 2026-12-12; replaces "all units, ground and air, and buildings": air units are now the Colonists carrier's aura's job).
- **Bonus**: **+2 Shields per second** (user, 2026-12-12): **4 → 6 per second** at the base rate.
- Radius: placeholder below.

## Stasis Shield
**Tech gate: Stasis Shield** (user, 2026-12-14; the Fusion Core's one-off of the same name; checked continuously, so existing Batteries gain it: core/tech_and_research.md > Tech Gates). Greyed "Requires Stasis Shield" until researched.
(user, 2026-12-06) Puts **one unit, own or enemy**, in **stasis** (systems/mechanics/stasis.md: it can't act and nothing can affect it, frozen in time, no early release; rules moved there 2026-12-11, unchanged).
- **Targets**: **units only**, never buildings (user, 2026-12-06); an enemy must be visible, i.e. detected if hidden.
- **A unit already in stasis can't be targeted** (user, 2026-12-06): the click is refused with the unavailable-command feedback (systems/controls/interface.md > Pressing an unavailable command), and no energy is spent. A Shift-queued Stasis Shield whose target is in stasis when its turn comes is dropped likewise. Likewise refused on a unit being transported (Q0234).
- Duration, cost and cast range: placeholder stats below.

**Placeholder stats** (designer, 2026-12-06, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): no weapon; +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +2) (Adaptive Plating; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette **96x60 su** (length x width; user, 2026-12-24: "relatively compact", between the Raptor's 96 × 52 and the Shadebringer's 104 × 60; was 64x48; a rectangle, designer reading; area ×10.1 a light infantry unit; **60 su wide, it fits one-tile gaps**, 2 su a side); MaxHP **150**; MaxShields **20** (user, 2026-12-24; was 200 HP + 150 Shields; the Warden's and Lancer's 20 Shields); PointArmor **1** (user, 2026-12-24; was 2), FullArmor **about 10.1** (by the area rule); SightRange **6 grid units** (user, 2026-12-24; was 8); **Groupable false**; **BeaconCapacityCost 3** (user, 2026-12-24: kept).
- SpeedTurnRadiusMovement: MaxSpeed **160 su/s** (kept in the revision, 2026-12-24; user, 2026-12-24, treaded vehicle numbers pass: systems/units.md > Treaded vehicle relationships; was 4 su/frame at 16 fps, 64 su/s; the other movement values here are still the old per-frame ones at 16 fps); Acceleration **160 su/s²** (top speed in **1.0 s**, like the Laser Battery); Deceleration **320 su/s²** (stops in **0.5 s**) (designer's proposals, accepted by the user, 2026-12-24; were 0.3 and 1 su/frame² at 16 fps); **treads 12 su wide each**, flush with the sides of its 60 su body, so **TrackWidth 48 su** (user, 2026-12-24; was 36): under law F (systems/units.md > SpeedTurnRadiusMovement) it **spins at about 191° per second** when stopped (Length ÷ TrackWidth = 2.0), none at full speed; ReverseMaxSpeed **160 su/s**, equal to MaxSpeed (the treaded default, accepted by the user, 2026-12-24; was 2 su/frame at 16 fps).
- Energy (kept by the user, 2026-12-24, with the costs of Overcharge 50 and Stasis Shield 100): **MaxEnergy 200** (**250** with **Power Cells**, Fusion Core one-off, user 2026-12-14); starts at **50**; regenerates **0.75 per second** (**0.9375** with Power Cells (user, 2026-12-16: max-energy upgrades raise regeneration by the same 25%: systems/mechanics/energy_and_effects.md > Energy pools)).
- **Overcharge** (hotkey **R**): **50 energy**; cast range **6 grid units**; **+30 MaxShields and Shields** for **25 s** (user, 2026-12-24: first 30 s, then "maybe 25 seconds"; was +50 for 20 s).
- **Regeneration Field** (passive; no hotkey): radius **7 grid units** from the Battery's centre (user, 2026-12-24; was 5); **+2 Shields per second** (user; kept 2026-12-24) to own ground units and buildings inside.
- **Stasis Shield** (hotkey **F**): **100 energy**; cast range **6 grid units** (user, 2026-12-24: "also range 6", as Overcharge and its sight; was 7); lasts **15 s** (user, 2026-12-24; was 8 s).
- Cost: Heavy Portal, **100 Space Crystals + 100 Essence** (user, 2026-12-24; was 150 Space Crystals), **20 s** (user, 2026-12-24; was 30 s, as the Warden); hotkey **W** (greyed until both a Fusion Core and a Structural Analyzer stand).
- ObjectInterfaceState: BasicCombatUnitInterfaceState **without attack commands** (Q Move, W Reverse, E Hold Position, S Patrol, X Stop), plus **R: Overcharge**, **F: Stasis Shield** (D is empty: the Regeneration Field is passive). Right-click: as a vehicle without an attack.
