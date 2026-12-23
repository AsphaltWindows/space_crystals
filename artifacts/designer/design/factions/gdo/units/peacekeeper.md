# Peacekeeper
GDO basic infantry unit. A light infantry soldier armed with a fully connected ground attack.

Targets ground only. This is intended: there are no air units in the early game, and GDO's anti-air comes later (Arsenal missile infantry, Missile Turret).

Lore: "Peacekeeper" is the official name for a sanctioned external operator — hired security working under GDO license beyond the borders (see core/lore.md > Factions > GDO). **Theme** (user, 2026-12-15): a **hired operator**, **well armed for combat** but **more often than not not expecting to find any**.

Look: corporate private security — polished body armor, branded, standardized gear. **Equipment** (user, 2026-12-15): a **helmet**, an **ergonomic weapon**, and a **shield for cover** (the Riot Shield, below).

Role intent: in the early game the Peacekeeper should feel like a great all-rounder. Later in the game it may become slightly redundant as specialized units take over.

**Gameplay uses** (user, 2026-12-15; numbers pass: systems/units.md > Infantry relationships):
- **A great attack for combat and micro**: **not too fast** (so it isn't overly bothered by armour), with **most of its attack cycle in the Reload phase**, during which it can move (systems/combat.md > Reloading), so it can **shoot and move**.
- **Good stats**, and it **doesn't use up a worker** (training a Militant uses up a Recruit).
- **Slower and shorter-ranged than both heavy-infantry factions' generics** (the Syndicate Guard and the Colonists Rifle Legionnaire; the Guard's speed was later set **equal** to the Peacekeeper's, user, 2026-12-15), so it **needs support** from the Rocketman or another long-range unit.
- **The Riot Shield opens up micro in prolonged engagements.**
- GDO **needs no house-style buildings** to support a large army, which benefits it.

## Faction - GlobalDefenseOrganization
## Silhouette - near-circle, **27 su across** (LightInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 24x24 square)
## MaxHP - 75 (**settled**, user, 2026-12-16; was 50: systems/units.md > Infantry relationships > Toughness)
## PointArmor - 1 (**settled**, user, 2026-12-16: Peacekeepers and Guards get 1 armour; systems/units.md > Infantry relationships > Toughness)
## FullArmor - 1 (**settled**, user, 2026-12-16)
## Upgrades per level - +1 Damage (Barrel Weapons); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Field Armor), both forms (designer placeholders, 2026-12-13; **confirmed by the user, 2026-12-16**: +1 kept, not +2, so at level 3 a Peacekeeper's 11 per second is about level with a fully upgraded Militant's 11.2, designer arithmetic)
## SightRange - **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 5)
## Destructible - true
## Groupable - true
## UnitBase - LightInfantry
## UnitControlCost - 1

## UnitBaseAttributes[LightInfantry]:
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- MaxSpeed: **144 su/s** (2.25 grid units per second; tier 3) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers)
- RuggedTerrainDefenseBonus: 50%

## TurretAttributes - None

## AttackAttributes:
- AttackType: FullyConnected
- TargetDomain: Ground
- TargetType: SingleTarget
- Damage: **8** (**settled**, user, 2026-12-16; damage-per-shot ordering: systems/units.md > Infantry relationships > Damage per shot) (was 10)
- Range: **3 grid units** (user, 2026-12-16: systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; was 4, placeholder, and kept at 4 in the first ladder the same day, then lowered with the whole ladder. **Orderings**, user, 2026-12-15: the Rifle Legionnaire, Slinger and Grenadier are **faster and longer-ranged**, so they can kite it; the Guard is longer-ranged at the same speed; the Rocketman is its answer: systems/units.md > Infantry relationships > Kiters of the Peacekeeper)
- MinRange: 0
- AimDuration: **0.125 s** (4/32 s) (user, 2026-12-16; earlier notes: **most of the cycle must be Reload**, and the rate **not too fast**: user, 2026-12-15; **DPS 1.25 times the Militant's**, so it fires 5/8 as often as the Militant: user, 2026-12-16; **the whole attack cycle is 1 s** (Aim + Firing + Cooldown + Reload), so **8 damage per second** before armour: user, 2026-12-16; the split between phases is still to set)
- FiringDuration: **0.0625 s** (1/16 s; the Firing of ranged weapons: user, 2026-12-16; systems/units.md > Infantry relationships > Phase splits)
- CooldownDuration: **0.125 s** (4/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- ReloadDuration: **0.6875 s** (22/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)

## Riot Shield (toggled ability)
The Peacekeeper carries a riot shield that can be raised or lowered (toggle).

**Tech gate: Shield Training** (user, 2026-12-13; core/tech_and_research.md > Tech Gates): the Riot Shield can only be used once the player has researched **Shield Training** at the **Career Campus** (factions/gdo/structures/career_campus.md > Research). Until then **Raise Shield** is shown **greyed**, "Requires Shield Training", and Peacekeepers fight without it. Once researched it works for every Peacekeeper, existing and new (shared research rule 1); being permanent, it is never lost (designer reading: the gate is checked at each press). A possible later alternative, depending on balance (user): Shield Training could become a damage-reduction buff instead.

**Two unit types** (user, 2026-11-24): shield down and shield up are **two unit types**, **Peacekeeper** and **Peacekeeper (Shielded)**, like the Legionnaire (Sabre) and Legionnaire (Rifle) (factions/colonists/units/weapon_conversion.md). They share everything except what the shield changes (below). Raising or lowering the shield switches the unit's type.
- In a selection, the two types form **separate SelectionGroups**; the shield command goes to the ActiveGroup. Example: 6 shielded + 4 unshielded selected → two groups; Tab to the 4, raise → all 10 are one type and form one group.
- The Peacekeeper's panel shows **Raise Shield**; Peacekeeper (Shielded)'s shows **Lower Shield** and no Attack.
- **A toggle sets a target state** (user, 2026-11-25; Q0049/Q0053, same rule as factions/colonists/units/weapon_conversion.md > A toggle sets a target form): pressing R flips the Peacekeeper's target (shield up or down), and the unit works to reach it. The type, and so the SelectionGroup, switches **at the press**, including when the raise is deferred behind a shot. The pressed units join the other type's group, and **that merged group becomes the ActiveGroup**, so a second press reaches all of them and everyone ends in the same state.
- The Barracks produces the unshielded Peacekeeper. Cost and Unit Control are the same for both types.

While the shield is **up**:
- MaxSpeed is halved (144 → 72 su/s).
- The Peacekeeper **cannot attack**.
- Incoming damage is halved — a 50% **pre-armor** reduction (step 1 of systems/combat.md > DamageModifierOrder), multiplying with other pre-armor reductions. The reduction applies to damage from **all directions**.
- Attack orders are not possible: the player must lower the shield before ordering an attack. The Peacekeeper does not auto-target enemies while the shield is up.
- **Explicit Attack (A + click) in a mixed selection** (user, 2026-11-26; Q0151; replaces the 2026-11-24 rule that left shielded Peacekeepers out): an Attack goes to **every selected unit** (systems/controls/interface.md > CommandPanel > Standard Slot Assignments, 0397/0398). Peacekeepers whose shield is up **can't attack**, so they treat it as a Move: on an enemy they **follow** it with the group (as with a right-click while shielded, below), and once the shield is lowered they **resume attacking** that target (Orders are kept, below). The lowered ones attack at once. A + click on **ground** (AttackMove): shielded Peacekeepers take part and simply move, never stopping to fight (systems/controls/commands.md > AttackMove > Units that can't attack).

While the shield is **down**, the Peacekeeper behaves normally.

**Uses Unit Modes, Toggle archetype** (systems/mechanics/modes.md; 2026-11-28): the shared toggle rules (type switches at the press, orders kept, not queueable, deferred mid-attack) are defined there; this section gives the Riot Shield's own parameters and examples. **Pressed again mid-switch: reverses from the current point.**

**Toggle time:** raising and lowering the shield takes a short time, so it cannot be flicked on and off between enemy shots. **6 frames (0.375 s), placeholder** (user, 2026-11-24; should stay under half a second).

**During the toggle** (user, 2026-11-24):
- While raising **or** lowering, the Peacekeeper moves at half speed (as with the shield up) and **cannot attack**.
- The 50% damage reduction applies **only once the shield is fully up**; a half-raised shield gives none.
- Pressing the toggle again mid-way **reverses from the current point** (halfway up → lowering takes only the half it already moved).
- **Pressed mid-attack** (user, 2026-11-24): pressed during the Firing or Cooldown phase (not interruptible), the raise is **deferred**: the shot finishes, then the shield starts rising immediately. Same as the Legionnaires' Convert (factions/colonists/units/weapon_conversion.md > Eligibility), so one press raises a whole fighting group.
- **Lower pressed while a raise is still deferred** (user, 2026-11-25; Q0053): the target flips back to shield down, so the waiting raise is dropped; the shield never starts rising.
- **Orders given during the toggle** (user, 2026-11-25; Q0053): **which orders the unit accepts follows its new type from the press; carrying them out waits for the toggle to finish.** While **lowering**, it is already a Peacekeeper: an explicit Attack or a right-click on an enemy is **accepted and held**, and the attack starts as soon as the shield is fully down. While **raising**, it is already Peacekeeper (Shielded): no Attack, and a right-click on an enemy follows (as with the shield up).

**Right-click on an enemy while the shield is up** (user, 2026-11-24): the Peacekeeper can't attack, so it does what any unit that can't carry out a right-click does (systems/controls/interface.md > RightClickResolution): it **follows** an enemy unit (Move to that unit) and moves to an enemy structure. In a mixed group, the other units attack while the shielded Peacekeepers stay with them.

**Orders are kept** (user, 2026-11-24): raising or lowering the shield is a mode switch, not an order; the Peacekeeper's orders stay. An order it can't carry out while shielded is **on hold**, not dropped:
- an explicit **Attack** order: while the shield is up it follows the target (as with a right-click while shielded); when the shield is lowered it **resumes attacking** that target;
- an **AttackMove** or Patrol: while the shield is up it only moves (systems/controls/commands.md > AttackMove > Units that can't attack); once lowered it engages along the way again.
Same principle as the Colonists' Weapon Conversion (factions/colonists/units/weapon_conversion.md > Orders are kept).

**Not queueable** (user, 2026-11-24): the toggle always happens immediately; holding Shift changes nothing.

**Hotkey: R** (Raise Shield on Peacekeeper, Lower Shield on Peacekeeper (Shielded)), placeholder (user, 2026-11-24).

## ObjectInterfaceState: BasicCombatUnitInterfaceState

## Research upgrades
(user, 2026-12-13) Arsenal: **Barrel Weapons**, **Field Armor** (both forms). Career Campus: **Shield Training** enables the Riot Shield (above). Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats). Advanced Mechanics one-off: **Reinforced Barrels**: Range 3 → **4** grid units (+1; was written 4 → 5 before the 2026-12-16 ranges) (factions/gdo/structures/advanced_mechanics.md > Reinforced Barrels).
