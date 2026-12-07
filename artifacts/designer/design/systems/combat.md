# Combat

## AttackAttributes
Combat statistics for a unit that can attack. Only present on units that can attack. The attack source is the turret if the unit has TurretAttributes (possible only if its UnitBase has CanHaveTurret = true), otherwise the unit base. When attacking from a turret, the turret rotates to aim independently of the unit base. When attacking from the unit base, the entire unit must turn to face the target.

### AttackType - AttackTypeEnum (FullyConnected | HeadDisjointed | TailDisjointed | DoublyDisjointed)
### TargetDomain - TargetDomainEnum (Ground | Air | Universal)
### TargetType - TargetTypeEnum (SingleTarget | AoE)
### AoERadius - number (AoE only)
### Damage - number (or MaxDamage/MinDamage for Damage by distance)
### Range - number
### MinRange - number
### ProjectileSpeed - number (HeadDisjointed / DoublyDisjointed only)
### AimDuration - number
### FiringDuration - number
### CooldownDuration - number
### ReloadDuration - number

### Range Measurement
Range and MinRange are measured **edge to edge** (user, 2026-11-23): the shortest distance between the attacker's shape and the target's shape, i.e. the gap between them. Shapes are a unit's Silhouette and a structure's footprint. "Range 5" means the gap between attacker and target is at most 5 grid units.
- Big targets are not harder to reach than small ones, and a big attacker's or turret's own body doesn't eat into its range.
- Melee has a short **reach**: **8 space units** for every melee attack for now (placeholder; user, 2026-11-24). Melee units should have some reach, not exactly 0 (an exact 0 would fail on tiny collision gaps).
- Ground-location targets (Attack Ground, TailDisjointed artillery): measured from the attacker's shape to the target point.
- ElevationModifier adds to Range as before (core/vision.md > ElevationModifier).

### Damage by distance
(user, 2026-12-01; first user: the Colonists Lancer) An attack whose damage **depends on how close the target is**: more damage the closer it is.
- **Parameters**: **MaxDamage** (at a gap of 0, point-blank) and **MinDamage** (at the attack's base Range). These replace the single Damage value.
- **Smooth falloff** (designer placeholder, from the user's choice of "more damage at shorter distance"): damage scales **linearly** with the gap between MaxDamage and MinDamage, rounded down to a whole number.
- **The gap** is measured **edge to edge**, as Range is (Range Measurement above), **at the moment the hit is delivered** (for a FullyConnected attack, when the damage lands at the end of Firing).
- **Beyond the base Range** (e.g. with a range bonus, or ElevationModifier): **MinDamage**. The falloff is anchored to the base Range, so a range bonus never changes the damage at a given distance.
- After the falloff, the hit is an ordinary damage event: **armor** and **attack upgrades** apply to it once (Damage Calculation; Multi-hit attacks).

## AttackPhase
An attack sequence consists of four phases executed in order. Each phase has a duration and determines what actions the attacking unit or turret may perform.

### Value - AttackPhaseEnum

## Aiming
The unit or turret rotates to face the target. If the unit is given a different command during this phase, the attack sequence is interrupted. The target must remain valid throughout this phase or the attack sequence is cancelled. The unit will attempt to maintain target validity (e.g., turning to keep target in arc).

### Interruptible - true
### UnitBaseSourceActions - Turning
### TurretSourceActions - Turning
### TurretSourceBaseActions - Moving, Turning

## Firing
The attack effect takes place or becomes imminent. Once the Firing phase begins it cannot be interrupted.

### Interruptible - false
### UnitBaseSourceActions - None
### TurretSourceActions - None
### TurretSourceBaseActions - Moving, Turning

### Multi-hit attacks
(user, 2026-11-29) An attack whose **one attack cycle delivers several hits**. First users: the Colonists Slinger (Missile) and Skysling (their salvos of antimatter missiles).
- **Parameters**: **HitCount** (number of deliveries per cycle; 1 = an ordinary single-hit attack) and **HitInterval** (frames between deliveries).
- **Deliveries inside Firing**: the Firing phase contains HitCount **delivery moments**. A delivery is what the end of Firing does for a single-hit attack of that AttackType: the **damage lands** (FullyConnected; TailDisjointed at the locked location) or a **projectile is spawned** (HeadDisjointed, DoublyDisjointed), each projectile then flying by its normal rules.
  - The **last delivery is at the end of Firing**; the others come HitInterval frames apart before it (3 hits, 2 frames apart: at end − 4, end − 2, end).
  - So **FiringDuration ≥ (HitCount − 1) × HitInterval + 1 frame** (the **lead-in is 1 frame**, as a single-hit attack's shortest Firing; user, 2026-12-01; Q0229): a definition with a shorter Firing is invalid. The cycle keeps **one Aim** at the start and **one Cooldown and Reload** at the end.
  - Firing is uninterruptible, so a started sequence always finishes.
- **Each delivery is its own damage event** (user): armor applies to **each hit** (Damage Calculation), as do the minimum damage, overkill (a hit landing on a destroyed target hits nothing) and, for an AoE hit, the share rule. **Attack upgrades too** (user, 2026-11-29): a research damage bonus (+N per level, core/tech_and_research.md > Research) is added **once to every damage instance**, so a 3-hit salvo gains 3 × N per cycle. Armor and attack upgrades both apply once per instance of damage. So many small hits are weak against heavy armor, and gain the most from attack upgrades.
- **One target per sequence** (user): all deliveries go at the target (or locked location) the sequence started on; it never switches mid-sequence. If the target is destroyed partway, the remaining deliveries are wasted (designer reading: an instant hit lands on nothing, and no further projectile is spawned at it; projectiles already in flight follow their normal rules; a location-locked attack keeps delivering to its locked location). **A burst round the attacker** (an AoE centred on the attacker itself, not on its target; user, 2026-12-01; Q0229) **keeps blasting** after its target is destroyed: it needs no target, like a location-locked attack.
- **Ammo and charge are spent per cycle, not per hit** (user, 2026-12-01; Q0229): a multi-hit attack on a unit with limited ammo (systems/mechanics/aircraft_landing.md > Rearming) spends **one round per cycle**, so its ammo counts salvos and a salvo is always whole; a unit firing charged attacks (e.g. the Laser Battery's surges) draws **one attack's charge per cycle**. The cycle needs one round (or the charge rules allow it) to start; it is spent with the first delivery (designer reading).
- **Attack speed** (systems/combat.md > AttackSpeed; confirmed by the user, 2026-11-29): the HitInterval scales with the cycle in proportion, keeping the last delivery at the end of Firing; minimum 1 frame.

## Cooldown
A short phase during which the unit is still unresponsive, occurring after the attack effect takes place or becomes imminent.

### Interruptible - false
### UnitBaseSourceActions - None
### TurretSourceActions - None
### TurretSourceBaseActions - Moving, Turning

## Reloading
The main delay between attacks. The unit may engage in other behavior unrelated to the attack sequence.

### Interruptible - true
### UnitBaseSourceActions - Turning, Moving
### TurretSourceActions - Turning
### TurretSourceBaseActions - Moving, Turning

## AttackSpeed
(user, 2026-11-27; Q0180) Some effects change a unit's **attack speed** (attacks per second): the Cults' Metabolism increments (factions/cults/augmentation.md) and Inspire (factions/cults/units/prayer_mobile.md). The same rules apply to **movement speed** (MaxSpeed), which needs no rounding.
- **Combining**: augmentation percentages **add** (each Metabolism increment ±15%); a buff (Inspire ×1.25) then **multiplies** the result. Factor = (1 + 0.15 × Metabolism increments) × (1.25 if inspired).
- **Frames**: the new attack cycle = base cycle (Aim + Firing + Cooldown + Reload) ÷ factor, **rounded once, to the nearest frame** (halves up). The phases then share the new cycle **in proportion** to their base lengths. **Minimums**: FiringDuration never below **2 frames**; Aim, Cooldown and Reload never below **1 frame** (designer's reading, so no phase disappears); when a phase is at its minimum, the others take on the rest of the change. The shortest cycle is therefore 5 frames. How the rounding inside the phases is shared out is the Director's call, as long as they sum to the rounded cycle.
- **Example** (Recruit, base 2/8/1/1 = 12 frames): Metabolism −3 → 22 (inspired 17); −1 → 14 (11); 0 → 12 (10); +2 → 9 (7); +4 → 8 (6); +6 → 6 (5).

## AttackTarget
The target of an attack action. Constrained by AttackType: FullyConnected and HeadDisjointed require UnitTarget, TailDisjointed and DoublyDisjointed accept both.

### Value - UnitTarget | LocationTarget

## UnitTarget
A specific object instance being targeted. The attack tracks this target.

### Target - ObjectInstance

## LocationTarget
A specific map location being targeted. The attack is applied to this location.

### Target - Coordinates

## ValidTarget
An enemy object, **unit or structure**, is a valid target for an attacker if all of the following are true (structures included: user, 2026-11-24). Enemy structures that can't attack count as non-threatening, so threatening targets (including defensive structures that can attack) are picked first (systems/controls/behaviors.md > BaseAutoTargeting > Target Selection Priority). This concept is referenced by turret autonomous scanning, attack-move scanning, hold position engagement, and idle auto-attack.

1. The enemy is a Destructible ObjectInstance
2. The enemy is visible to the attacker's owner
3. The enemy's domain is compatible with the attacker's AttackAttributes.TargetDomain (Ground attacks can target Ground and surfaced Underground units, Air attacks can target Air units, Universal attacks can target any unit)

Range and arc checks are applied separately by the specific behavior or context using ValidTarget. (ValidTarget covers enemies for automatic targeting. An explicit Attack order may also target own and neutral destructible objects: systems/controls/commands.md > Attack.)

## AttackType
Determines the relationship between the attack animation, projectile, and effect on the target. CanMiss and CanTargetGround are derived directly from the AttackType.

### Value - AttackTypeEnum
### CanMiss - derived (false for FullyConnected/HeadDisjointed, true for TailDisjointed/DoublyDisjointed)
### CanTargetGround - derived (false for FullyConnected/HeadDisjointed, true for TailDisjointed/DoublyDisjointed)
### ValidAttackTarget - derived (UnitTarget only for FullyConnected/HeadDisjointed, UnitTarget | LocationTarget for TailDisjointed/DoublyDisjointed)

## FullyConnected
The animation and the effect on the target are a single unified animation during the Firing phase. Neither the animation nor the effect can miss the target.

**Hit timing and overkill** (user, 2026-11-23): the hit lands at the **end** of the Firing phase. If the target is destroyed before then (e.g. by another unit), the shot hits nothing, and the attacker still goes through Cooldown and Reloading. Overkill is intentionally wasteful: focusing too many units on one weak target costs shots and time.

### Subtype - FullyConnectedSubtypeEnum (Ranged | Melee)

### Ranged
Standard ranged FullyConnected attack. Has meaningful Range. Benefits from ElevationModifier on range.

### Melee
Close-quarters FullyConnected attack. Short reach: 8 space units for all melee attacks for now (placeholder; user, 2026-11-24); may become a per-attack value later. ElevationModifier does NOT apply to range.

## HeadDisjointed
The Firing phase is short and spawns a projectile which tracks the target independently of the attacking unit's further actions. The unit enters Cooldown and Reloading while the projectile is in flight. The effect of the attack is delayed until the projectile reaches the target. The projectile cannot miss.

### RequiresProjectileSpeed - true

## TailDisjointed
The target location is locked at the end of the Aiming phase. The animation and effect are applied to that location. The unit remains locked during the Firing phase. The effect applies to whatever units are at the target location at the end of the Firing phase. Targets can dodge by moving out of the locked location. **Structures count too** (Q0126): whatever object (unit or structure) covers the locked point is hit; if several do, the one the shot was aimed at, if it still covers the point, otherwise any one of them (Director's choice).

## DoublyDisjointed
Combination of Head and Tail disjointed. The Firing phase is short and spawns a projectile which travels to the location the target was at at the end of the Aiming phase. The unit is free after the projectile spawns. The effect applies to whatever units are at the target location when the projectile arrives. Targets can dodge by moving out of the locked location.

### RequiresProjectileSpeed - true

## AttackSource
Determines whether the attack originates from the unit base or from a turret. This affects what actions the unit can perform during each attack phase.

### Value - AttackSourceEnum (UnitBase | Turret)

## UnitBaseSource
The unit attacks from its base. The entire unit must turn to face the target to aim. The unit cannot move during Aiming, Firing, or Cooldown phases.

## TurretSource
The unit attacks from its turret. The turret rotates independently to aim while the unit base is free to move and turn during all attack phases.

## DamageCalculation
Defines how damage is calculated for single-target and AoE attacks, including directional armor.

## DirectionalArmor
For units with DirectionalArmor = true, damage is modified based on the angle of attack. The attack direction is determined by the vector from the attacker's position to the target (for single-target attacks) or from the AoE center to the target (for AoE attacks). Facing the attack source grants a damage reduction bonus, while being hit from the rear grants a damage increase penalty.

The modifier is a **multiplier on damage after armor is applied** (it does not change the armor value). One global rule for every unit with DirectionalArmor = true:

| Zone (angle between the unit's facing and the direction to the attack source) | Damage multiplier |
|---|---|
| Front: within ±45° of facing (90° arc) | × 0.75 |
| Sides: the two 90° arcs between front and rear | × 1.0 |
| Rear: within ±45° of directly behind (90° arc) | × 1.25 |

Order of application: armor → directional multiplier → MinimumDamage.

## SingleTargetDamage
Only valid against targets whose domain matches the attack's TargetDomain: Ground attacks can target Ground and surfaced Underground units, Air attacks can target Air units, Universal attacks can target any unit. Damage taken = max((Attack Damage × pre-armor multipliers - PointArmor) × directional multiplier, 0.5) (see DirectionalArmor and MinimumDamage; the multiplier is 1 for units without directional armor). PointArmor is checked at the projectile hit location on the unit's silhouette. The directional zone is determined by the angle from the target to the attacker.

## AoEDamage
Damage is uniform across the AoE circle. AoE only affects units whose domain matches the attack's TargetDomain: Ground AoE hits Ground and Underground objects, Air AoE hits Air units, Universal AoE hits all units regardless of domain. **Friendly fire** (user, 2026-11-26; Q0083): area damage hits **every** object in the circle whose domain matches, **whoever owns it**: own units and structures, the attacker itself, allies, enemies and neutral objects. **Underground objects are hit by area damage too** (user, 2026-11-25, Q0071; Ground and Universal AoE): underground DrillUnits, Syndicate expansions, a retracted pop-up Laser Turret and GDO mines take their share of any blast over them, even unseen. **Expansions and the pop-up turret have high armor while underground** (factions/syndicate/structures/README.md), so blind shelling wears them down only slowly. (Building armor follows core/entities.md > Structure Type > Building armor rule.) A unit's damage share = Attack Damage × (unit overlap area / AoE area). Effective armor = FullArmor × (unit overlap area / unit total area). Damage taken = max((damage share × pre-armor multipliers - effective armor) × directional multiplier, 0.5 × overlap fraction), where overlap fraction = unit overlap area / unit total area (see DirectionalArmor and MinimumDamage). The directional zone is determined by the angle from the unit's center to the AoE center.

## DamageModifierOrder
All damage against HP is resolved in this order (shared by single-target and AoE):

1. **Pre-armor percentage reductions** — each is a multiplier on the incoming damage (or AoE damage share). Multiple reductions **multiply** together (e.g. 50% and 20% → × 0.5 × 0.8 = 40% of the damage remains). Current sources:
   - RuggedTerrainDefenseBonus (Light Infantry on Rugged tiles, systems/units.md)
   - Null Chamber exit buff damage reduction (factions/syndicate/structures/null_chamber.md)
   - Peacekeeper Riot Shield, 50% while raised (factions/gdo/units/peacekeeper.md > Riot Shield)
2. **Armor** — subtract PointArmor (single-target) or effective FullArmor (AoE).
3. **Post-armor multipliers** — DirectionalArmor (front × 0.75 / sides × 1.0 / rear × 1.25).
4. **MinimumDamage** — floor of 0.5 (× overlap fraction for AoE; capped at shield overflow).

Colonists Shields are resolved before all of this: Shields take incoming damage at full value, and only the overflow enters step 1. "Full value" means **no modifier of any step touches Shields**: no pre-armor reductions, no armor, no DirectionalArmor, no minimum. For AoE, the full value is the unit's damage share. Every modifier applies only to the overflow, in the order above (clarified 2026-11-24, Q0042).

## MinimumDamage
Every hit deals at least a minimum amount of damage, regardless of armor. HP is tracked as a fractional value (AoE damage shares and the minimum below can produce fractions).

### MinimumDamage - 0.5 per hit
- **Single-target**: the minimum is 0.5.
- **AoE**: the minimum is 0.5 × overlap fraction — a unit entirely inside the AoE takes at least 0.5; a unit only partly inside takes at least that fraction of 0.5 (e.g. 20% inside → at least 0.1).
- Armor and then the directional multiplier are applied first; the minimum is applied to the result.
- **Shield overflow** (Colonists): when damage breaks through Shields, the minimum on the HP portion is capped at the overflow amount — HP damage = max(overflow - armor, min(minimum, overflow)). The minimum can never make HP damage exceed the damage that actually passed the Shields.

## Shields
A Colonists-only stat. Every Colonists unit and building has a MaxShields value in addition to MaxHP.

### MaxShields - number (Colonists units/buildings only; defined per-entity alongside MaxHP)

### Display
(user, 2026-11-24) On the map, a **shield bar sits directly above the HP bar** of every object with Shields. The InfoPanel shows **"Shields current/max"** next to the HP line. (Colours and styling: HUD pass.)
### ShieldRegenRate - 4 Shields per second (0.25 per frame). Constant base rate shared by all Colonists units and buildings. Shields regenerate continuously (not gated by a delay after taking damage). Regeneration applies to **every** object with Shields, including **neutral** ones (a defeated player's units; user, 2026-11-24), and runs up to the current MaxShields (for a transforming Colonists object, the current interpolated maximum: factions/colonists/economy.md > Beacon Deployment > HP/Shields Interpolation). Raised for a time by the Shield Battery's Overcharge (MaxShields too) and Regeneration Field (factions/colonists/units/shield_battery.md). Upgradeable via the Fusion Core's shield upgrades (factions/colonists/structures/fusion_core.md > Research), each level increasing the rate; per-level values TBD.

### Shield Damage Resolution
Incoming damage is applied to Shields first, at full value — PointArmor and FullArmor do NOT reduce damage against Shields. If damage exceeds current Shields, Shields drop to 0 and the remaining (overflow) damage is applied to HP using the normal SingleTargetDamage / AoEDamage armor calculations above (PointArmor for single-target, FullArmor for AoE), with the MinimumDamage capped at the overflow amount (see MinimumDamage > Shield overflow). If a unit's current Shields fully absorb the incoming damage, no HP is lost and armor is never consulted.

## LocomotionOrientationConstraints[MovementModel]
Defines the valid combinations of Locomotion and Orientation channel states for each movement model, and the constraints on turn rate for each combination. MaxTurnRate is the ceiling on how fast the unit can turn in a given combination — the engine applies up to this rate each tick.

## LocomotionOrientationConstraints[TurnRateMovement]

- Stationary + Turning: maxTurnRate = TurnRate
- Stationary + Maintaining: valid
- Moving + Turning: maxTurnRate = TurnRate
- Moving + Maintaining: valid
- Stopping + Turning: maxTurnRate = TurnRate
- Stopping + Maintaining: valid

## LocomotionOrientationConstraints[FixedTurnRadiusMovement]

- Stationary + Turning: invalid
- Stationary + Maintaining: valid
- Moving + Turning: maxTurnRate = currentSpeed / MinimumTurnRadius
- Moving + Maintaining: valid
- Reversing + Turning: maxTurnRate = currentSpeed / MinimumTurnRadius
- Reversing + Maintaining: valid
- Stopping + Turning: invalid
- Stopping + Maintaining: valid

## LocomotionOrientationConstraints[SpeedTurnRadiusMovement]

- Stationary + Turning: maxTurnRate = SpinRate (the turning law at speed 0; Q0176: "unconstrained" was text from before 0417)
- Stationary + Maintaining: valid
- Moving + Turning: maxTurnRate = SpinRate × (1 − |currentSpeed| ÷ MaxSpeed) (systems/units.md > SpeedTurnRadiusMovement > The turning law)
- Moving + Maintaining: valid
- Reversing + Turning: maxTurnRate = SpinRate × (1 − |currentSpeed| ÷ MaxSpeed), the same law
- Reversing + Maintaining: valid
- Stopping + Turning: maxTurnRate = SpinRate × (1 − |currentSpeed| ÷ MaxSpeed), the law at the current speed (Q0176)
- Stopping + Maintaining: valid

## LocomotionOrientationConstraints[DragMovement]

- Stationary + Turning: maxTurnRate = TurnRate
- Stationary + Maintaining: valid
- Moving + Turning: maxTurnRate = TurnRate
- Moving + Maintaining: valid
- Stopping + Turning: maxTurnRate = TurnRate
- Stopping + Maintaining: valid

## LocomotionOrientationConstraints[GliderMovement]

- Moving + Turning: maxTurnRate = f(currentSpeed, MaxCentripetalAcceleration)
- Moving + Maintaining: valid
