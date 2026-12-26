# Combat

Read this when you touch weapons, damage, projectiles, shields, energy, armor or anything that kills.

## Combat

Combat (`combat.rs`, `combat/`, `elevation.rs`; `systems/combat.md`). A unit that can attack has an `AttackState`:
the target its behaviour engages (`target`, set by its Attack order in 5a), the phase of the running sequence and the
ticks spent in it. Hashed and serialized like all state.

- **Phases** (`combat/phases.rs`, its tests in `combat/phases/tests.rs`): Aiming → Firing → Cooldown → Reloading, each
  lasting exactly its duration in ticks (zero included). A sequence starts in 5e when none runs and the engaged target
  is valid and in range; the next one at the earliest in the tick after Reloading ends, so a cycle takes Aim + Firing +
  Cooldown + Reload ticks (Peacekeeper 17, Guard 24: its laser rifle). Ordered in tick `t`, the first hit lands at the
  end of tick `t + Aim + Firing − 1`. Aiming turns the base towards the target's centre at TurnRate (the attack writes
  `facing`), and so does every later phase of the sequence while the target is seen and in range
  (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2, Aiming). Aiming lasts until the unit may
  fire: its line of fire meets the target's shape within Range and beyond MinRange (`targeting::fires_along`, the
  turret's direction or the base's facing: *Range*), wherever on the shape; at a location, until it faces it within
  `Combat::facing_tolerance`. Aiming and Reloading are interruptible: another order,
  or a target that is gone or out of range, cancels an aim; a reload keeps counting. Firing and Cooldown run on whatever
  happens. **A switch of weapon** (a unit with two, *The weapons in hand*) happens in 5e before a sequence starts or
  goes on (`combat/step.rs`, `wanted`): when the engaged target needs the other weapon, `take_weapon` switches at once
  from Aiming or Reloading, while a Firing or Cooldown runs to its end first, the unit keeping its target, lock or
  location engaged meanwhile (`Shooter::holding`, `may_hold`). The new weapon starts with its own Aim, and fires once
  its own reload is over. **Multi-hit attacks** (`systems/mechanics/multi_hit_attacks.md`; `AttackAttrs::hit_count`,
  `hit_interval`, 1 and 0 for a single hit, which every built-in attack is): the Firing makes HitCount deliveries, the
  last at its end and the others HitInterval ticks apart before it, each found off the Firing's own clock
  (`phases::delivers_early`: no state of its own). A delivery (`phases::deliver`) is what the end of a single hit's
  Firing does for its AttackType, events and a surge's damage included, and each is its own damage event; the cycle
  spends one ammo round and one surge's charge, with its first delivery (`phases::opens_cycle`, off the same clock), so
  an aircraft's ammo counts salvos. One at a target since destroyed is wasted; one at a locked spot, or a burst round
  the attacker, lands all the same; projectiles in flight fly on. `Ruleset::check` refuses a Firing shorter than
  `(hit_count − 1) × hit_interval + 1` ticks, or a HitInterval of 0 for several hits. Under AttackSpeed
  (`attack_speed::frames`) the HitInterval scales as the Firing does, rounded, at least 1 tick and at most what keeps
  the hits in it, and the Firing keeps HitCount ticks at the least. Tests: `combat/phases/tests/multi_hit.rs`. **Damage
  by distance** (`systems/mechanics/damage_by_distance.md`; `AttackAttrs::falloff`, a `Falloff` holding MinDamage,
  `None` for every built-in attack): the attack's Damage is its MaxDamage, and each single-target hit
  (`Shooter::damage`, from `effects::hit`, so a FullyConnected hit and a TailDisjointed one on the object at its spot)
  takes the distance from the shooter's centre to its target's shape as it is delivered (`Shape::range_to`;
  `systems/combat.md > Range Measurement`, `systems/mechanics/damage_by_distance.md`; the damage is the MaxDamage up to
  point-blank, the attacker's own extent along the line from its centre to the target's point nearest it,
  `Shape::extent_toward`: half its length along its axis, half its width square to it, the nearer edge the line crosses
  between; so a target touching it on any side takes the MaxDamage), each delivery of a multi-hit attack its own.
  `damage::falloff_damage` falls linearly from MaxDamage at point-blank (`falloff_damage`'s `point_blank`) to MinDamage
  at the def's Range (no ElevationModifier), rounded down; the point-blank and the rounding both keep a slack of 0.001,
  so that a touch or a whole number a distance in `f32` misses by a hair counts (a touching target takes the MaxDamage;
  6 at half the Range, not 5); MinDamage beyond it. The hit then takes armour and the minimum damage as any other; a
  research bonus (**Weapon upgrades**, below) goes after the falloff and before armour, in the weapon's copy that
  `combat::weapons` makes (`combat/upgrades.rs`). An attack without a falloff computes no gap.
  `Ruleset::check` refuses a falloff on a projectile, area or surge attack, and a MinDamage above the Damage. Tests:
  `combat/phases/tests/damage_by_distance.rs`.

  **Damage ramp** (`systems/mechanics/damage_ramp.md`; `AttackAttrs::ramp`, a `RampDef` of a Step per hit and an
  optional Cap, `None` for every built-in attack but the Demolisher's and the Lancer's; `combat::ramp`):
  `AttackState::ramp` holds the target and the attack's hits on it so far (`Ramp`), saved and hashed (tag 5 of the
  attack state) only while set. `effects::hit` counts the hit through `ramp::Holding` and takes `ramp::ramped`: the
  shot's Damage (`Shooter::damage`, with the weapon's upgrades, so they start the ramp higher) plus Step × (hits − 1),
  at most the Cap, before armour; the first hit on a target starts the ramp at the Damage. The attack speed changes
  how soon the hits land, not what each deals. Every reset goes through
  `AttackState::end_ramp`: `ramp::check` at the top of `phases::run` (the attack aims at another target, a turret's
  LockedTarget else the engaged target; or its target is gone, out of range, unseen or out of the turret's arc), an
  `engage` of another target or of nothing (Stop, Move, an Attack elsewhere; an Attack on the same target keeps it),
  `engage_ground`, `forget`, a kind change that keeps the weapon (`on_change_kind`), a toggle (`patches::switch`), and
  a carrier, which resets the whole attack. An attack with no ramp under way pays one test of the `Option` per tick.
  `Ruleset::check` refuses a ramp on a projectile, area or surge attack, beside a falloff, a negative or NaN Step and
  a Cap below the Damage. Tests: `combat/ramp/tests.rs`.
- **Weapon upgrades** (`combat/upgrades.rs`; `factions/gdo/structures/arsenal.md > Research`, `core/tech_and_research.md >
  Research > Shared Rules`): `AttackAttrs::upgrade`, a `WeaponUpgrade` of a `ResearchLine` and a `per_level` Damage,
  `None` in `AttackAttrs::BASE`. `combat::weapons` adds `per_level` times the owner's level in that line
  (`Research::lines_of`) to the weapon's copy, on its Damage and on a falloff's MinDamage, so the bonus lands after the
  falloff and before armour (`systems/mechanics/damage_by_distance.md`); an area weapon's Damage is its total, so the
  bonus raises the total (`systems/combat.md > AoEDamage`); a ramp multiplies the raised Damage; a projectile keeps the
  damage it was launched with. Research is retroactive and nothing is stored on the unit. **Cost:** the line levels are
  looked up only for a unit whose weapons follow a line (`upgrades::follows_a_line`), and no copy is made when the
  bonus is 0. `Ruleset::check` refuses a negative or NaN `per_level`. On a surge attack it raises the base damage, every surge in
  proportion (**Surge attacks**, below). A defeated
  player's unit with a raised weapon keeps its research as it turns neutral (`economy::defeat::keeps`).
  **The Syndicate's lines** (`factions/syndicate/structures/optics_lab.md > Research > Laser Weapons`,
  `factions/syndicate/structures/chemical_plant.md > Research > Explosive Weapons`, `factions/syndicate/structures/forge.md
  > Research`): each unit's and the Laser Turret's own `per_level` is in its def (the Upgrades per level line of its design
  file); the Laser Battery's laser follows Laser Weapons on its base damage (**Surge attacks**, below); the Agent's pistol and the Prism follow no weapon line, and the Sonic
  and EMP Grenades do no damage. The armour lines are `ObjectDef::armor_upgrade`, a unit with two forms (the Laser
  Battery) having it once, on the def both share. Tests: `crates/sim/tests/syndicate_research/amounts.rs`.
  **Range** (`factions/gdo/structures/advanced_mechanics.md > Reinforced Barrels`): `combat::weapons` then adds
  `tech_effects::range`, the grid units of the `Effect::Range`s among the owner's completed technologies that name the
  unit's form (`toggle::form`), to every weapon's Range, so firing, the acquisition reach and approach
  (`systems/controls/behaviors.md > Acquisition reach`), attack-ground and an occupant's fire all read the longer
  Range; MinRange stays. A player without technologies adds nothing (one check). `Ruleset::check` refuses a Range on
  an unarmed kind and a negative or non-finite count. Tests: `combat/upgrades/tests.rs` (the line levels),
  `crates/sim/tests/mechanics_research/barrels.rs` (Range).
- **Armour upgrades** (`combat/upgrades.rs`; `factions/gdo/structures/arsenal.md > Research > Field Armor`,
  `core/tech_and_research.md > Research > Shared Rules`): `ObjectDef::armor_upgrade`, an `ArmorUpgrade` of a
  `ResearchLine` and a `per_level` `Armor`, `None` in `ObjectDef::NONE`. `Object::armor_with(research)` is what every
  hit meets (`Targets::snapshot`, phase 5e): `Object::armor` (the type's, or a fully lowered pop-up turret's own
  underground armour, which research doesn't raise) plus `per_level` times the level that applies to the object in
  that line (`Research::lines_of`), on PointArmor alone, which single-target hits meet; area damage meets FullArmor, which follows from it and the
  shape's area (`systems/combat.md > SingleTargetDamage`, `systems/combat.md > AoEDamage`, `systems/units.md >
  FullArmor`). Retroactive, nothing stored.
  Each object type states its own `per_level` (`core/tech_and_research.md > Research > Upgrade stats (every unit)`):
  each GDO vehicle its own Vehicle Plating amount (`defs/gdo/units.rs`' `plating`), each GDO building its Reinforced
  Structures amount (`defs/gdo/structures.rs`' `reinforced`), and the Hornet, the Dragonfly and the Supply Chopper
  their own Reinforced Airframes amounts (`airframes`; `factions/gdo/structures/propulsion_labs.md > Research >
  Reinforced Airframes`).
  **Cost:** the levels are looked up only for a type with an armour upgrade (a check on the def first).
  `Ruleset::check` refuses a negative or NaN amount on either armour. `Object::armor_with` also adds
  `tech_effects::armor`: the `Effect::Armor`s naming its type among the completed technologies of the player whose
  research applies to it (`factions/gdo/structures/advanced_mechanics.md > Advanced Minelaying`: the Twister's mines, laid ones
  included), not to a fully lowered pop-up's underground armour; `Ruleset::check` refuses it on an indestructible
  kind. A defeated player's unit whose armour a level or a technology raises keeps its research as it turns neutral
  (`economy::defeat::keeps`; `core/game_rules.md > On Defeat`). Tests: `combat/upgrades/tests/armor.rs`,
  `crates/sim/tests/mechanics_research/minelaying.rs`, `crates/sim/tests/labs_research/armour.rs`.
- **The weapons in hand** (`combat/weapons.rs`; `systems/mechanics/multiple_weapons.md`): `combat::weapons(o,
  research, &mut WeaponSlots)` is a `Weapons` view of the weapons `o` fights with now, its form's (`toggle::form`)
  with its Augmentations and buffs applied (a copy in the caller's `WeaponSlots` only when they change it);
  `combat::weapons_in_hand(o)` is the same before them (TargetDomains and ranges, which they leave as they are), and
  `combat::weapons_of(kind)` a type's. A `Weapons` is a small `Copy` view, built per read with no allocation. Each
  reader asks it by what it needs: `for_target(domain)` (the weapon whose TargetDomain takes a target: the
  behaviours' scans, holds and pursuits, `can_attack_now`), `farthest()` (a scan's reach before it knows the
  candidate), `ground()` (Attack Ground's), `cycling()` (the weapon whose attack cycle runs: phase 5e, a unit's
  turret, kept reloads), `armed()`, `can_hit(domain)` and `targets_ground()` (the order gates), and `threat()` (the
  union of the TargetDomains, `combat::threat`). A one-weapon view returns its weapon to every question.
  **A second weapon** is `UnitDef::second_attack`, its TargetDomain disjoint from the first's (`Ruleset::check`
  refuses an overlap). One attack sequence runs at a time, with the weapon in
  hand: `AttackState::weapon`, the slot (0 or 1) that `cycling()` returns, `hand()` reads and `slot(n)` gives;
  `slot_for_target(domain)` and `ground_slot()` name the slot a target or Attack Ground needs. **`combat::take_weapon(o,
  slot, Clock)`** is the one function that changes it: refused during Firing and Cooldown (the switch waits for their
  end), else it stashes the old weapon's running reload in `kept_reloads` (each weapon's reload runs on while the
  other fires), cancels the sequence (an Aim is dropped), sets the slot and resumes the new weapon's kept reload
  (`kept_reloads::stash`/`resume` read their own slot's). `WeaponSlots` holds one copy per weapon, each changed from
  its own attributes. **The turret and the scan per weapon**: a unit's turret (`orders/turret.rs`) and the
  behaviours' scan (`World::pick`) judge each candidate by the weapon that would hit it (`for_target`: its
  TargetDomain, its range for the reach, its MinRange). **`combat::Threat`** is a bitset of the domains a unit's
  weapons hit together (`Threat::of`, `with`, `hits`): the threat the scans rank by and `orders::Abilities::attack`,
  in place of one TargetDomain. In the behaviours the view is `orders::world::Unit::weapons()`, empty while the unit
  may not attack.
- **Queries**: `combat::may_move(&Object)` and `may_turn(&Object)`: whether the attack leaves the base free to move
  or turn this tick (`systems/combat.md > UnitBaseSource`: not while Aiming, Firing or in Cooldown; turret units
  always), and never while the unit converts its weapon (see Weapon Conversion). Phase 5d
  holds a unit that may not: it stands, keeping its goal, path and stuck clock (`movement::wait`). The behaviours
  start a chase only when `may_move` holds.
- **One turn budget per tick**: a unit turns at most its TurnRate per tick in all. Phase 5d turns it first and notes
  the angle (`movement::Turns`, in the movement scratch); the aim in 5e turns it only by what is left
  (`Shooter::turn_left`). Both turn through `math::turn_toward`, which completes a turn whose remainder is over the
  budget by no more than a float's rounding (`TURN_ROUNDING`, so that the rounding a turn's earlier ticks left in the
  facing costs it no extra tick), the angle it notes then the budget. It matters in the tick a unit that moved comes
  into range and begins to aim. The record is transient: 5d writes it afresh and 5e of the same tick reads it, so it
  is neither hashed nor saved; it follows from the state the tick began with and the tick's inputs.
- **Range** (`shape.rs`; `combat/targeting.rs`; `systems/combat.md > Range Measurement`): **from the attacker's
  centre**, so the attacker's own size adds nothing to its reach. An attack's Range and MinRange are measured **along
  a line, to where it first meets the target's shape** (`Shape::ray_entry`: a circle, a rectangle or a polygon):
  firing along the attacker's current line of fire, the turret's direction or the base's facing
  (`targeting::fires_along`, the permission to fire); the approach, auto-targeting, the start of a sequence and the
  ramp's hold along the line to the target's centre (`Shape::line_range_to`, `combat::range_distance`,
  `combat::reaches`), so that a target a unit takes on or closes in on is one it may fire at from there. A long
  target seen at an angle is so reached from a little nearer than its nearest point; a round one from the same
  distance (it takes `Shape::range_to` itself). An aim on the centre, to within `targeting::CENTRED`, is decided by
  `combat::reaches`, so that the two agree to the last float step. A melee attack's reach runs along the same line
  from the attacker's edge; the garrisons' occupants measure from the garrison's centre (their Range plus the
  garrison's bonus by kind; `systems/mechanics/garrisoning.md`). Ground points, the casts, the leashes, the relay and
  sight keep the nearest point (`Shape::range_to`, from a centre to a shape; `Shape::distance_to` to a point).
  `Shape::of(object)` is a unit's Silhouette or a tile-based object's footprint; `Shape::gap` measures between two
  shapes (Proximity). A Silhouette that isn't square turns with its unit's facing
  (`Shape::silhouette` takes the facing; `ObjectDef::silhouette_turns`), as does a square one flown corner first (a
  diamond, `ObjectDef::corner_first`), and the gap is then the least distance from a corner of one shape to the
  other; other square ones stay axis-aligned, and round ones (the infantry's,
  `systems/units.md > Unit > Silhouette`) are circles whatever the facing (`Shape::circle`, `Shape::round`). Range and
  proximity changed in `shape.rs` alone.
  `combat::reaches(attrs, attacker shape, elevation, target shape, elevation)` is the one range check: within Range and
  beyond MinRange, both inclusive, with the ElevationModifier. `can_attack_now(map, vision, attacker, target)` adds the
  rest for two objects: destructible, seen, an allowed domain.
- **Vision** (`systems/combat.md > ValidTarget` 2): a sequence starts, and an aim goes on, only while the attacker's
  owner sees the target (`PlayerVision::sees_object_box`: the fog delay and a reveal count), by the vision 5f left
  at the end of the tick before. What a unit does about a target out of range or out of sight is its behaviour's; a
  neutral attacker sees nothing. Once the tick's hits are applied, each one reveals its attacker to the owner of the
  object hit if that player doesn't see it (`Vision::reveal`, see Vision).
- **ElevationModifier** (`elevation.rs`, shared with vision): `Elevation::of` an object is its elevation level (the
  height rounded down), or `Exempt` for air units; `modifier(source, target)` is +1/−1/0 grid unit, binary.
  `attack_range` and `sight_range` apply it; melee attacks don't take it.
- **Melee** (`systems/combat.md > FullyConnected > Melee`; the Sabre Legionnaire): every melee attack has the Range
  `defs::MELEE_CONTACT_GU`, a gap of 8 su, the one that counts as Proximity (`tuning::orders::Orders::proximity_su`),
  and no MinRange (`defs_are_consistent` checks both). It is a placeholder: exactly 0 would be fragile, since a unit
  closing in may stop a little short of touching. `max_range` gives melee no ElevationModifier.
- **Hits** (`combat/damage.rs`): every attacker acts against one snapshot of the targets, and an attack's effect
  lands at the end of Firing as a `Hit` on the tick's list. The list is applied once all have acted, so every hit
  counts, including those on a unit another hit has killed and those of a unit that dies in the same tick.
  `hit_damage` follows `systems/combat.md > SingleTargetDamage` and `systems/combat.md > DamageModifierOrder` (pre-armor
  multipliers, PointArmor, directional multiplier, MinimumDamage); HP is fractional, nothing is rounded. PointArmor is
  the target's `ObjectDef::armor`, a structure's too: a Peacekeeper's 8 damage takes 7 HP off a Generator and 6 off a
  plate. An object at 0 HP or less dies; a structure that dies frees its tiles (the navigation grids are rebuilt).
- **Shields** (`shields.rs`; `combat/damage.rs`; `systems/combat.md > Shields`): an
  object whose kind has MaxShields (the Colonists') has `Object::shields`, full when it is inserted (and when a save
  from before Shields loads). A `Hit` carries the raw damage and the target's modifiers as the shot saw them
  (pre-armor multiplier, PointArmor, directional multiplier), and `damage::resolve` settles it when the list is
  applied, hit by hit, so the second hit of a tick meets the Shields the first left. The Shields take the damage
  first, at full value; an overflow goes through `hit_damage` with the MinimumDamage capped at it (`systems/combat.md >
  MinimumDamage > Shield overflow`: 10.25 on 10 Shields and PointArmor 1 takes 0.25 HP); a hit the Shields take whole
  costs no HP, and no armour is consulted. No modifier touches the Shields: the pre-armor multipliers and the
  DirectionalArmor touch the overflow only. `SimEvent::Hit` says what each hit took (`damage` of
  the HP, `shield_damage`). The Shields regenerate 0.25 a tick (`Shields::shield_regen_per_tick`; `systems/combat.md >
  ShieldRegenRate`) up to the maximum now, a neutral object's
  too, in their own step (see *Tick pipeline*). Each level of its owner's Colonists Shield Generators adds 1 Shield a
  second (`Shields::shield_regen_per_level_per_tick`, a 32nd of a Shield a tick; `shields::rate`;
  `factions/colonists/structures/fusion_core.md > Research`) to every object of theirs with Shields, on the map already
  or not, and an aura's bonus adds on top; MaxShields is unchanged. A defeated player's units keep that research as they
  turn neutral (`Object::kept_research`; `economy::defeat::keeps_research`). A transforming object's follow its
  interpolated maximum as its HP do and regenerate up to it (`transform::follow_max`), and a cancel
  keeps their fraction, with no minimum (`transform::keep_fraction`). The vision's records keep no Shields.
- **Pools** (`pool.rs`; `systems/mechanics/energy_and_effects.md > Energy pools`,
  `systems/mechanics/energy_and_effects.md > Drain toggle`): the one kind of pool of the energy and of a unit's tank. Its def, `PoolDef`, in points: its maximum, its start (`PoolStart::At`,
  `Full` or `Empty`), how it refills (`Refill::PerSecond`, `PerUnitInside`, or `Service`: a Vault's in the Tunnel
  Network) and the least it holds for a toggle to switch on with. Its state, `pool::Pool`, is a level and a maximum in
  one fixed point (`pool::ONE`, `RATIO_ONE` a point); each use keeps its own number in its object, hashed and saved as
  it is (the energy its level, the tank what is used of it), and makes a `Pool` of it to fill, spend or drain. One
  regeneration step, `Pool::regenerate`, takes what each use adds as its parameters (`pool::Regen`: the units inside,
  the network's service, the timed effects' boost). The spells' costs and casts stay with the energy, the toggles that
  drain a tank with the tank (`patches/tank.rs`).
  **Pressurized Tanks** (`factions/syndicate/structures/chemical_plant.md > Research`): `Effect::Capacity { kinds, pool:
  PoolUse::Tank, points }` (`tech_effects::capacity`) raises a tank's maximum. `Tank::raised` is the room gained (out
  of saves at 0, hashed only when not 0), read by `Tank::pool`; an existing tank, on the map or held, is raised empty
  when the tech is new (`Sim::give_tech`, `Tank::raise`), a new one starts raised (`tank::raised`, `Sim::new_object`).
- **Energy** (`energy.rs`; `factions/cults/units/disciple.md > Energy`): an object whose kind has an energy pool
  (`ObjectDef::energy`, a `PoolDef` in points as the design gives them: its maximum, its start and its regeneration,
  `Refill::PerSecond` or, for the Shrine, `PerUnitInside`: so many a second for each unit inside, everyone held
  counted, those on their way out too, a Placeholder) has `Object::energy`, a whole number of `energy::ONE`s
  (`RATIO_ONE`) a point, so that the design's rates add up exactly (0.75 a second is 1536 a tick, `energy::per_tick`:
  50 to 200 in 6400 ticks, 200 s to the tick) and a spell's threshold compares exactly. It has its type's start as it
  comes into the game (`energy::start`, `Sim::new_object`) or gains a pool (`energy::after_change`), and regenerates in
  `Phase::Energy` (`energy::step`) up to its maximum, whoever owns it, a unit held inside a building too (Placeholder:
  the design states no exception to the regeneration). Hashed (tag 7) and saved only while set, so that a save
  from before loads with none and a game without a pool hashes as it did. Spending is the spells' (Shroud's drain; the
  Shrine's casts; Mirage's cost). The client reads it in points (`energy::of`): the energy bar and the InfoPanel's line,
  through `Sim::energy_shown`, which for an illusion, which has no pool, is its parent's, live. E1 (*Movement and
  collision > Invariants*) holds it within the pool. Research raises a type's pool (`Effect::Capacity` with
  `PoolUse::Energy`: High-Density Batteries, `factions/syndicate/structures/optics_lab.md > Research`) by
  `Object::energy_raised` (tag 51, hashed only when not 0) on top of its type's maximum (`energy::max_of`): an object on
  the map gains it empty when the tech is new (`Sim::give_tech`), a new one starts at its start at the raised maximum
  (`energy::raised`), and a change of kind into a type with a pool keeps it (`energy::after_change`).
- **Buffs** (`buffs.rs`; `defs/cults/abilities.rs`; `sim/casts.rs`; `factions/cults/structures/shrine.md > Abilities`):
  an area ability (`AreaAbility`, the Shrine's two, Q Perseverance and W Empowerment; its numbers an `AbilityDef`: cost,
  radius, duration, the kinds it affects, its `BuffEffect`) is cast by a structure whose type lists it
  (`StructureDef::abilities`), at a point (`Command::Cast`, *Commands, events and replays*; an ability with a `gate`,
  Empowerment's research of the same name, is refused as `Reject::RequiresTech` by `Sim::can_cast` until its owner has
  it, after the under-construction check: `factions/cults/structures/temple.md > Research (one-offs)`), and every unit
  of the caster's owner on the map whose centre is in its circle as the last tick left it (`buffs::in_circle`, the edge
  included: a Placeholder), of a kind it affects, gets its `Buff` until the cast's tick plus its duration
  (`Object::buffs`: one of an ability at most, a recast restarting it, so that effects never stack). It works every tick
  from its cast's on (*Tick pipeline*: Perseverance's 0.125 HP a tick in the Buffs step, up to `Object::max_hp_with`;
  Empowerment's 4096 in the energy step, up to the MaxEnergy), wherever the unit goes, into a building too (a
  Placeholder), and the unit keeps it through a change of kind its ability still affects. Units inside a building or a
  Tunnel Network aren't in the area, and the buff stays when its caster is gone (a Placeholder). Hashed (tag 9) and
  saved only while a unit has one. `Buff::ability` is a `BuffKind`: an area ability's (`BuffKind::Area`), or a buff no
  cast gives, the Null Chamber exit buff's (`BuffKind::NullChamber`, *The Null Chamber*; `BuffKind::duration` and
  `affects` in place of an `AbilityDef`'s, `effect()` `None`); an area ability's hashes and saves as the ability did, so
  no state moved. So is the sludge's slow (`BuffKind::Sludge`, *The Vault and the Sludge*): held while a unit's centre
  is in a sludge patch and for 2 s after, its top speeds × 0.6 (`patches::speed_factor`). So is the Overcharge's
  (`BuffKind::Overcharge`, *The Overcharge*), the one buff that carries an amount: `Buff::max_shields`, which
  `Object::max_shields` adds (hashed, and in files, only for it); at its wear-off `buffs::step_object` cuts the Shields
  down to the maximum. F1 (*Movement and collision > Invariants*) checks them. The client marks each buff a seen unit
  has beside its HP bar's place (`combat_effects/buffs.rs`, *Client architecture*).
- **Inspire and Suppress** (`buffs.rs`; `suppress.rs`; `defs/cults/units/prayer_mobile.rs`;
  `factions/cults/units/prayer_mobile.md`): the Prayer-mobile's two casts are area abilities too, which a unit casts
  from where it stands (`UnitDef::spells`, `SpellDef::Cast`; `buffs::casts`), its area taken from the caster as the
  last tick left it (`AbilityDef::area`: the Shrine's `AtPoint`, Inspire's `AroundCaster`, a circle of 4 grid units
  round it, cast at once with no target, and Suppress's `Toward { arc }`, a targeted direction cast: 90° centred on the
  direction from the vehicle to the command's point, which sets the direction only, its facing for a point at its
  centre, and 5 grid units long, `suppress::in_arc`, its bounds and edge inside: a Placeholder). Suppress aimed within
  the vehicle's CastArc (`ObjectDef::cast_arc`, 90°) is cast at once, its orders kept; outside it the gate gives it as
  an **`OrderKind::CastToward`** (`orders/cast_toward.rs`; *Targeted unit casts* below for the one rule,
  `Sim::casts_at_once`), which drives it round its turning circle until the point is within its arc, then casts it in
  the step after 5a (`Sim::step_casts`, paid then) or drops it with `SimEvent::OrderDropped`, and leaves it standing.
  Shift-queued (`systems/mechanics/energy_and_effects.md > Queueing`), either is a `Command::Order` of a
  `CastToward` with `queue` (without it, `Reject::LacksAbility`), taken by one caster, the first operational one
  (`check` in `orders/cast_toward.rs`): Suppress approaches and turns as above; Inspire, stopped, is cast round where
  the caster stands at its turn. At its turn `Sim::cast_toward` (`sim/cast_on.rs`) judges `can_cast` (the energy then)
  and drops a failure (`OrderDropped`, nothing paid). The caster isn't in its own area.
  `Affects::Own(kinds)` takes in its owner's units of those kinds, Inspire's the four infantry kinds;
  `Affects::EveryUnit`, Suppress's, every unit of any owner, air units too, but no structure. **Inspire**
  (`BuffEffect::Inspire`) adds 1.5 su a tick to the unit's MaxSpeed on top of its Augmentations'
  (`buffs::max_speed_bonus`, in `Object::movement`), and gives a Recruit's own weapon its attack cycle × 0.75, to the
  nearest tick, the ticks saved taken off its FiringDuration (`buffs::inspired`, after `augmentation::augmented`: 12 →
  9, a Firing of 8 → 5; an Improved Metabolism Recruit's 10 → 8): **Placeholder (not in the design: which phases)**,
  Firing being its longest phase, the one Improved Metabolism shortens too. **Suppress** (`BuffEffect::HoldFire`) is the
  status that bars attacking and casting for 4 s: a unit that holds fire (`suppress::holds_fire`) starts no attack
  sequence in phase 5e, on the map or from inside a building, and casts no ability (`suppress::may_cast`): every cast's
  gate refuses it, `Reject::Suppressed`, where it judges the cast's cooldown and energy, at the press, or at a queued
  step's turn, which drops it (`OrderDropped`, nothing paid). As it lands (`buffs::give`, `suppress::lands`) a Shroud
  channelled ends, its order gone and its cloud lingering, but an illusion's mirror of its parent's Shroud is no channel
  and runs on; a toggle on, a Refract and timed effects run on. It moves,
  takes its orders and builds as ever; a Rocketman's Target Lock goes on counting and stays locked, and its first
  missile's sequence starts after the status.
  **Placeholder (not in the design)**, an attack under way as it lands: its aim is cancelled, and a Firing, a Cooldown
  or a reload under way runs on, the Firing's hit landing (a Recruit's punch up to 7 ticks after the cast). A recast
  restarts either (one buff of an ability at most). Both are `Buff`s, hashed and saved only while set; their ends are
  the Buffs step's. Tests: `crates/sim/tests/prayer_mobile/` (`energy.rs`, `inspire.rs`, `suppress.rs`, `queued.rs`, `production.rs`,
  `saves.rs`), `suppress.rs`'s and `buffs/tests.rs`'s unit tests, and the golden `cults_prayer_mobile` (*Replays and
  golden hashes*).
- **Scan and cooldowns** (`cooldown.rs`; `sim/casts.rs`; `defs/gdo/structures/radar_station.rs`;
  `factions/gdo/structures/radar_station.md > Placeholder stats`): the Radar Station's Scan is an area ability
  (`AreaAbility::Scan`; its numbers the GDO's rules', `GdoRules::scan`: radius 6, 8 seconds, a 60-second cooldown,
  free), cast at any point on the map (`AbilityArea::AnyPoint`: no sight needed), whose effect is sight
  (`BuffEffect::Sight`: no buff, its owner's scan, *Vision > Scans*). An ability with a cooldown
  (`AbilityDef::cooldown`, seconds) starts its caster's `Object::cooldown` as it is cast, a `Progress` of its frames,
  which the economy phase advances by the owner's Power ratio, the cast's tick the first, and drops once done
  (`cooldown::step`): a station that scans in tick `t` at full Power is refused through `t + 959`
  (`Reject::CoolingDown`) and scans again in `t + 960`; at 30/51 its cooldown takes 1632 ticks, 51 s. It is not kept as
  a fixed tick, which the ratio couldn't slow. Hashed (tag 10) and saved only while set. Each station has its own:
  Ungroupable, each press goes to one. Tests: `crates/sim/tests/radar/` (`building.rs`, `scans.rs`, `cooldown.rs`,
  `power.rs`, `saves.rs`), `vision/scans.rs`'s unit test and the golden `gdo_defense`.
- **Thrown grenades** (`grenades.rs`, whose module docs are the rules as built; `sim/throws.rs`;
  `orders/throw_grenade.rs`; `defs/syndicate/units/grenadier.rs`, `defs/syndicate/units/guard.rs`;
  `factions/syndicate/units/guard.md > Sonic Grenade (ability)`, `factions/syndicate/units/grenadier.md > EMP Grenade
  (ability)`): one mechanic for the Guard's Sonic Grenade and the Grenadier's EMP Grenade
  (`AreaAbility::SonicGrenade`, `AreaAbility::EmpGrenade`, their numbers `SyndicateRules::sonic_grenade` and
  `SyndicateRules::emp_grenade`, each an `AbilityDef` whose effect is a `BuffEffect`: `Slow` for the one, `Disable` for
  the other). A unit's type throws one at most (`grenades::thrown`). Each is thrown, not cast where it stands:
  `AbilityArea::Thrown`. `sim/casts.rs` routes a `Command::Cast` of one to `Sim::check_throw`, which gives each
  selected unit that throws that grenade and carries it an `OrderKind::ThrowGrenade` (registry tag 57); a Shift-queued
  `Command::Order` of it goes to every unit that carries any, each its own. **The Vault gate**
  (`AbilityDef::requires`; `factions/syndicate/structures/vault.md`): the gate refuses either grenade while its owner
  has no Vault in operation (`Reject::Requires`, via `Sim::check_requires`), judged at each command and again at the
  throw; then its technology gate if set (`Reject::RequiresTech`), stasis (`Reject::InStasis`) and the spent charge,
  each grenade its own reject (`grenades::spent`: `Reject::NoSonicGrenade`, `Reject::NoEmpGrenade`). A grenade in
  flight bursts whatever became of the Vault. The order walks the unit into its ground weapon's Range of the point,
  measured from its edge (*Range Measurement*); `Sim::step_throws`, right after `step_casts`, then launches the
  grenade at its def's speed (`Projectile::thrown`, its arrival fixed then) and spends the charge
  (`Object::grenade_thrown`). **The burst**: on arrival, in phase 5e ahead of `projectiles::land`,
  `Projectile::burst` makes no blast and no damage; `grenades::burst` reads the grenade's effect. A slow gives every
  unit `Affects::Infantry` takes (whoever owns it, the thrower too) whose centre is in the circle, and not in stasis,
  the buff `BuffEffect::Slow` (`systems/mechanics/energy_and_effects.md > Timed effects (buffs and debuffs)`),
  restarted, never deepened, by another burst: a movement percent and an attack-cycle percent (`buffs::movement_speed`,
  `buffs::attack_speed`, `SpeedFactor::cycle_percent`), terms of the same factor as Inspire's (`systems/combat.md >
  AttackSpeed`). `Effect::Radius { abilities, gu }` (`tech_effects::radius`; Concussive Charges, `factions/syndicate/structures/
  chemical_plant.md > Research`) widens an ability grenade's circle, read at the burst, so a grenade in flight when the
  tech completes uses the wider one (`grenades::burst`; `buffs::give` and `buffs::in_wider_circle` for the slow, the
  `wider` flag of `Sim::disable_round` for the disable); the Grenadier's normal grenade is an attack, not widened.
  A disable is collected in 5e and applied once 5e's dead are removed (`Sim::disable_round`, from
  `sim/phase.rs`): every unit `disabled::can_be` takes (a ground vehicle on the surface, not in stasis) whose centre is
  in the circle, whoever owns it, seen or not, gets a timed source of the grenade's duration (`Sim::disable_for`;
  *Disabled, the state*), one already disabled keeping the later end (`systems/mechanics/disabled.md > Duration and
  overlap`). Units off the map (in a building, a carrier or the Tunnel Network) aren't in a circle. The spent charge
  is hashed as `GrenadeCapability` (tag 47) only while `grenade_thrown` is set. **The rearm** (`grenades::rearm`, in
  `network::services::vaults`): a unit that has thrown its grenade, held in its owner's Tunnel Network while they own
  a Vault in operation, waits in the Vault's queue and takes one of its places as any re-arming does
  (`factions/syndicate/structures/vault.md > Throughput`); free, after its grenade's `AbilityDef::rearm` it carries it
  again (`grenade_thrown` cleared). Its progress is `Service::grenade`, hashed (sub-tag 2) and saved only while under
  way, and lost when the unit leaves the network: in again, the turn starts over (*Object model > Holding > The Vault
  and the Sludge*). Tests: `crates/sim/tests/sonic_grenade/` (`main.rs`, `refusals.rs`, `spared.rs`, `vault.rs`),
  `crates/sim/tests/emp_grenade/main.rs`, `tests/rules/sonic_grenade.rs`, and `grenadier.rs`'s and `guard.rs`'s unit
  tests.
- **Powered weapons** (`combat/power.rs`): a structure that consumes Power and
  attacks, the Missile Turret, runs its whole attack cycle (Aim, Firing, Cooldown, Reload) at its owner's Power ratio.
  Each tick it banks the ratio (`AttackState::power_carry`, in `RATIO_ONE`s), and its phases take a tick only once a
  whole one is banked (`phases::Shooter::speed`, `power::spend`): at 30/51 the turret's 24-tick cycle takes 41 and its
  launch comes in tick 10 of a sequence, not 5. Each sequence starts with nothing banked, and a cancelled attack
  drops what was (`AttackState::cancel`); at full Power nothing is ever banked, so that every other weapon is as
  before. A consumer whose owner generates nothing never fires (ratio 0). `combat::step` reads the summaries only while
  such a weapon exists (`power::summaries`). Hashed (the attack state's tag 4) and saved only while not 0. **The
  Missile Turret** (`defs/gdo/structures/missile_turret.rs`) fires a homing missile, a HeadDisjointed
  (*HeadDisjointed and Target Lock* below; Universal, 18 damage, range 6, 16 su a frame; Aim 4, Fire 2, Cooldown 4,
  Reload 14), picking its targets as the Laser Turret does:
  `crates/sim/tests/defense_system/turret.rs` has it hit a circling Sparrow and a running Peacekeeper, never missing,
  from its first tick.
- **Weapon Conversion** (`toggle.rs`, a `MidSwitch::FinishThenBack` toggle, see *Object model > Type and form*;
  `conversion.rs`; `sim/modes.rs`; `factions/colonists/units/weapon_conversion.md`):
  `Ability::Convert` flips the target form of each Legionnaire it goes to, a Sabre's to the Rifle Legionnaire and a
  Rifle's to the Sabre (`toggle::converts_to`): its type switches at the press, and the unit converts to it (*Object
  model > Type and form*). The gate drops the units without another form (`Reject::LacksAbility` when none has one) and
  takes every other, whatever it is doing: a press is never refused. `Object::mode_toggle` holds the form the unit has
  (`toggle::form`, whose weapon it fights with, `combat::weapons`) and the frames left of the conversion under way.
  **Pressed mid-attack** (the order is deferred, not rejected), a unit Firing or in Cooldown fights on with its form's
  weapon (`toggle::waits`, *Changes that wait for an attack* below), and its conversion begins in the
  first Modes step after its Cooldown's last tick; so one R converts the units in a fight, those mid-swing 1 to 18 ticks
  later (a Sabre's Firing and Cooldown, 4 and 14 ticks). **Pressed again**
  (`factions/colonists/units/weapon_conversion.md > A toggle sets a target form`): a unit that waits takes the new
  target, and doesn't convert at all if that is its form; one converting finishes, then converts back (16 ticks for
  the round trip); one converted converts back. A conversion
  cancels an Aim or a Reload, keeping the target (the new weapon starts ready; with `ModeToggleDef::keeps_reloads`,
  the Slinger's, each weapon keeps its own reload: `crate::kept_reloads` keeps the tick a reload under way ends in
  while its weapon is away, and resumes it as the weapon is in hand again), and lasts `CONVERT_TICKS`, 8 ticks: the
  unit holds still and doesn't turn (`may_move`, `may_turn`; its behaviours see it can't move; `Mover::speed_factor` 0,
  so it yields to nobody), its attack idles, and it can be attacked throughout
  (`factions/colonists/units/weapon_conversion.md > Vulnerability`). Pressed in tick `t`, it is of its new type from `t`
  on, converts through tick `t + 3`, and the Modes step of `t + 4` gives it its other form, HP and Shields unchanged
  (their maxima are equal), so it fights as that from `t + 4`. Nothing cancels a conversion under way
  (`factions/colonists/units/weapon_conversion.md > Completion`), a Stop changes nothing. The orders stay, and it
  carries on with the other weapon (`factions/colonists/units/weapon_conversion.md > Orders are kept`). Convert isn't
  queued (Shift makes no difference).
- **Changes that wait for an attack** (`sim/modes.rs`): a conversion or a raise of the
  Riot Shield whose unit is Firing or in Cooldown (`combat::mid_attack`: the phases that can't be interrupted) when it
  would begin waits, the unit's type switched already: the first Modes step after the Cooldown's last tick begins
  it, before the Reloading that followed runs a tick, so the unit acts as if pressed in that tick and the Reloading
  never runs (a raised shield's Reloading goes on behind it: the weapon is kept). No ability is stored: the type and
  the form's state say it (`toggle::waits`, `ShieldMode::Deferred`). A lowering never waits (a shield
  off the ground has no shot to wait for), and one pressed while a raise waits drops it: the shield never starts
  rising.
- **Removal path**: `Sim::remove_objects` (`sim/removal.rs`) is the one way objects leave the game, for deaths and debug
  removals alike. It emits `Removed` and clears every reference to the removed: a current order naming one completes,
  queued ones are dropped, a move towards one ends `TargetLost`, an attack on one stops (an aim is cancelled, a shot
  being fired hits nothing). An order outlives its target by one rule (`Order::outlives_target`): an Attack, a Move to
  an object or a Gather on an object its holder's owner still remembers goes on to the last-known position, and a Gather
  whose patch leaves heads for where the patch was (`Gather::spot`, see *Behaviours > Gathering*); the next tick's
  snapshot sees such a target Remembered until its place is seen, and Gone then (`sim/removal.rs::forget_seen_gone` ends
  what names it). `testing::dangling_references` checks that nothing else names a removed object. A Tunnel taken,
  whatever took it, leaves its expansions neutral, destroys its unfinished ones and strands the network units no
  remaining Tunnel lets out, once everything of the call has gone (`Sim::lost_tunnels` before; `Sim::lose_tunnels`
  after; *Object model > Losing Tunnels*). The units inside a building that holds units come out alive inside its former
  footprint in the same way (`Sim::evacuations` first; before the refunds; `Sim::evacuate` once the building and every
  reference to it are gone; *Object model > Buildings that hold units*).
- **Riot Shield** (`toggle.rs`, a `MidSwitch::Reverse` toggle; `riot_shield.rs`; `factions/gdo/units/peacekeeper.md >
  Riot Shield (toggled ability)`): its two states are the unit types `Peacekeeper` and `PeacekeeperShielded`, which
  carry the same `ModeToggleDef`, naming both; the Barracks trains the first, and the Unit Control, a sum over the
  objects, is the same. `Object::mode_toggle` (read as `RiotShield { up }`, `Object::riot_shield`) is how many ticks of
  the toggle time the shield is up (`ModeToggleDef::ticks`, 6); the
  type says which way it goes (*Object model
  > Type and form*), and `riot_shield::mode` tells it as the design does (`ShieldMode`: Lowered, Deferred, Raising,
  Raised, Lowering). `Command::Ability` switches the type at the press, a raise that waits for a shot included
  (`Sim::change_kind` from `sim/modes.rs`: the orders; the move; the HP and the whole attack kept), and the Modes step
  takes the shield a tick on (`toggle::step`), so a toggle in tick `t` is done at the end of tick `t + ticks
  − 1`; a reversal turns back from where the shield is. A raise pressed during Firing or Cooldown waits for the shot,
  the shield down meanwhile (`ShieldMode::Deferred`, *Changes that wait for an attack*), and a lowering pressed then
  drops it. From the start of a raise to the end of a lowering the unit moves at half speed (`Mover::speed_factor`, from
  how far up the shield is: `toggle::speed_factor`, `Between::speed`) and can't attack (`toggle::allows_attack(object)`,
  the one whether-it-may-attack-now check: the behaviours, 5e and auto-targeting ask it; the client draws the shield
  from `riot_shield::mode`). Which orders it takes follows its type (`toggle::takes_attack_orders(kind)`, which
  `combat::takes_attack_orders(kind)` joins to the weapon: the gate, the default command and the client's panel and
  right-click ask the latter): a Peacekeeper (Shielded) takes no Attack (the gate drops it from new Attack orders;
  `Reject::CannotAttack` when none is left; the client's Attack gives it a Move on its target instead), and a
  right-click on an enemy makes it follow; so does a type without a weapon (`UnitDef::attack` none, the Disciple:
  "AttackAttributes - None"), which has no `attack` capability and so never auto-targets; a Peacekeeper whose shield is
  on its way down takes one, accepted and held until the shield is down, and attacks once the shield is down. Meanwhile its behaviours see no
  attack (`Unit::weapons`: no auto-targeting, Hold disengages), and 5e cancels an aim (`can_attack_now` is false); a shot
  already being fired lands. **Orders are kept**: an Attack it had goes on hold, following its target as a Move to it
  would (`AttackOrder::on_hold`), and attacks again once the shield is down; an AttackMove or a Patrol only moves
  meanwhile; the toggle never touches the queue, and Shift means nothing for it. Only once the shield is all the way up
  is the damage it takes halved, a pre-armor multiplier (`toggle::damage_factor` in `damage::pre_armor_multiplier`,
  with the Rugged bonus: a shield only half raised gives no bonus). A mode is not a task: the unit keeps its orders and
  yields like any other. The placeholders are listed in the module docs. The shield and the conversion are one
  toggle (`toggle.rs`) with other def values: the shield's switch reverses, moves at the raised type's speed and
  engages nothing between forms; the conversion's runs to its end once begun and holds the unit still.
- **Projectiles** (`combat/projectiles.rs`; `systems/combat.md >
  DoublyDisjointed`): a DoublyDisjointed attack (`Shooter::locks`) locks its target's position at the end of Aiming
  (`AttackPhase::FiringAt { at, target }`) and at the end of Firing launches a `Projectile` into `Sim::projectiles`, in
  launch order: its shooter and the shooter's owner, the object it was locked on (cleared when that object leaves:
  `projectiles::forget`; a homing one's flight, *HeadDisjointed and Target Lock* below), its start, the locked
  point, its arrival tick (`flight_ticks`: the distance over the attack's ProjectileSpeed, rounded up: 32 ticks for 4
  GU at 8 su per tick), and the attack's Damage, AoE radius and TargetDomain, copied at launch (the
  TargetDomain its blast hits, `area::blast_domain`, the Rocketman's that of its target). The unit goes
  on into Cooldown and Reloading, its base free from the launch (`base_is_free`). In 5e, after every attacker has acted,
  the due projectiles land in launch order (`projectiles::land`), whether their shooter lives or not: each a
  `SimEvent::Blast` and its area's hits, put on the tick's list before the single-target hits. The store is serialized
  and hashed only while it holds a projectile, and `AttackState::location` only while set, so a game without them
  hashes as before (the goldens unchanged). Its golden, a fight of test throwers (`combat::testing`), is a unit test
  (`combat/projectiles/golden.rs`, see *Replays and golden hashes*), and so is the ignored `projectiles_perf` (200 in
  flight). The game's throwers are the Grenadier (`defs/syndicate/units/grenadier.rs`), played with its
  own numbers in `tests/grenadier.rs`, and the Rocketman, whose missiles burst
  (`tests/rocketman/bursts.rs`); the mechanics' tests keep their test throwers, whose numbers stay put, among them a
  single-target dart (`combat::testing::DART`, the Rocketman's missile before the design), since no type of
  the game fires a single-target projectile now.
- **Blight** (`blight.rs`, `sim/blight.rs`; `systems/mechanics/blight.md`; `factions/cults/units/hand_of_heaven.md >
  Payloads: Smite and Blight`): the Hand of Heaven's second missile payload, `Ability::Payload { blight }` (a toggle
  gated by `Tech::BlightPayload`, `Object::payload`, not an order). The missile takes the payload at its launch: a
  Blight one carries the def's `BlightDef` in `Projectile::blight` and, landing in `Sim::step_blight`, makes no blast
  and no hit but lays a `Patch`, a bitset of 8 su cells aligned to the world, those whose centres lie in its circle
  (`BlightDef::radius`, its own, not the missile's AoERadius), stored in `Sim::blights` (`Blights`; hashed and saved
  only while a patch lives or an object is poisoned, so no golden moves). Each cell is picked up once, by an object of
  `blight::picks_up` (a destructible ground object not in stasis, never an aircraft, an underground unit or a held one)
  whose shape covers its centre (`Shape::covers`): at the landing every such object near the patch, then each tick the
  ground units on the map. A pickup adds `cells x remaining` parts to the object's `Poisoned` timer (`Object::blight`),
  which `blight::poison` runs down each tick; the object loses the patch's pulse (`PoisonPulse`) from its HP, past
  Shields and armour, a whole one at each `every` ticks of the timer's run, counted from its start, and a share of one
  when the timer ends between two; a pickup lengthens a running timer, and one refilled after it ran out counts afresh.
  Each layer under a shape is picked up, and each expires on its own lifetime. The timer keeps running aboard a carrier,
  in a building or in the network, and stasis pauses it (the stasis step moves its clock). The objects it kills leave
  through the removal path, credited to no one. The landing reveals the shooter (`Vision::reveal`) to the owners of the
  objects that picked up. The client draws the patches (`crates/game/src/blight_view.rs`), a poisoned object's mark and
  its owner's timer (`combat_effects/buffs.rs`, `blight_marks`) and the Hand of Heaven's R Payload (see
  `client-architecture-visuals.md` and `client-architecture-command-ui.md`).
- **TailDisjointed attacks** (`combat/phases.rs`; `systems/combat.md > TailDisjointed`; the Cults'
  Gunner's): locked as a DoublyDisjointed attack is (`Shooter::locks`, `AttackPhase::FiringAt`),
  at an object or a location, with no projectile. At the end of Firing it strikes the locked spot (`phases::strike`):
  a single-target attack hits what stands there then (`phases::at_the_spot`: a destructible object whose shape, a
  Silhouette or a footprint, covers the point, in a domain the attack can target, whoever owns it, seen or not), with
  its single-target hit and a `SimEvent::Attacked` drawn to the spot; with nothing there it misses
  (`SimEvent::Missed`), so a target that has left the spot dodges. Placeholder (not in the design): of two objects at
  the spot, the one aimed at while it covers it, else the first in id order. An area one (the Artillery Rig's, not
  built) blasts the spot as a landing projectile does. The base stays held through Firing and Cooldown, as for a
  FullyConnected attack. No unit walks off the spot in the Gunner's two frames of Firing: each one's Silhouette
  reaches further from its centre than it moves in two frames (the nearest, the Drone's: 18 su against 16). So its
  tests move the target with a debug teleport (`tests/gunner.rs`), and the dodge on foot is tested with a longer
  Firing (`combat/phases/tests/tail_disjointed.rs`).
- **Area damage** (`combat/area.rs`; `systems/combat.md > AoEDamage`): the one path of every area attack, a blast's hits
  (a suicide charge's too: *Behaviours > Suicide charge*). A blast takes every object whose domain its TargetDomain hits
  (`hits_domain`: Ground hits ground and underground objects, Air the air, Universal all: underground and hidden ones
  too), that TargetDomain fixed as the attack fires by its def (`TargetType::AoE`'s `BlastDomain`,
  `area::blast_domain`): the attack's own for every area attack but the Rocketman's, whose missiles keep the domain of
  what they were fired at (`factions/gdo/units/rocketman.md > AttackAttributes (normal attack)`: Air at an aircraft,
  Ground at anything else or the ground; Placeholder: Ground for a missile whose target left the game during its Firing,
  launched at the spot alone), whoever owns it, its attacker and the attacker's own objects included (point 1: friendly
  fire), by the exact overlap of its circle with the object's shape (`area::overlap`, a closed form through `math::asin`
  and `math::sqrt`, whose bits a test pins): a share of the Damage of overlap / circle, the PointArmor times overlap /
  `LIGHT_INFANTRY_AREA`, the round light infantry Silhouette's area (FullArmor × the fraction covered), the directional
  zone from the blast's centre, a minimum of 0.5 × the overlap fraction (`Hit::minimum`), the
  Shields first at full value (`damage::resolve`). Nothing in it asks `hidden_from`. The reveal after the hits (see
  Vision) shows the attacker, if it still exists, to each damaged object's owner, when the damage lands: a dodged
  grenade reveals nothing (point 2).
- **Attack Ground** (`orders/attack_ground.rs`; `systems/controls/command_behaviors.md > AttackingLocation`):
  `OrderKind::AttackGround(point)` sets `AttackState::location`; 5e aims at a point in reach (`reaches_point`, from the
  unit's shape) and fires. The behaviour walks the unit into range, and backs it off a point inside its MinRange by an
  Attack's own rule and code (`engage::too_close`; *Behaviours*), letting go of the location while it does; a unit that
  can't back off gives the order up with `SimEvent::LocationTooClose` (`"Target` `too close"`). A unit that can't turn
  in place stops only where the location will be in its arc at rest, and one in range that can't aim from where it
  stands repositions as for an Attack (`aim::Mark::point`; `AttackGround::repositioning`; *Behaviours*). **It keeps
  firing**: the location stays engaged after each shot (a launch, or a TailDisjointed strike: the Gunner's), so the
  attack cycles at it until another order or a Stop, and the orders queued behind it never start on their own; only the
  Failure rule, or a weapon that can no longer attack the location, ends it. The gate takes it only for units whose
  weapon can target the ground (`combat::can_target_ground`, `Reject::CannotTargetGround`).
- **Structures that attack** (`combat/structures.rs`; the Laser Turret;
  `factions/syndicate/structures/laser_turret.md`): **`StructureDef::attack`** is the type's AttackAttributes
  (`combat::weapon_of` reads a unit's or a structure's), and **`phases::Shooter::new(map, object, attrs, sight,
  turned)`** takes the attack and the object, a unit's silhouette or a structure's footprint (`Shape::of`,
  `Elevation::of_object`), so a structure runs the units' phases and deals their damage, with no turn rate (it fires in
  any direction: `turn_left` infinite, it faces its target as a turret does) and no orders. In 5e, before its sequence,
  a complete structure (`Object::is_operational`: a site holds its fire, and is no threat) **picks its own target**
  (`structures::pick`; `factions/syndicate/structures/laser_turret.md > Targeting`): an enemy's ValidTarget within
  Range, threatening targets first (`TargetView::threat`; `combat::threat`: an attack that can target the ground; a
  manned Garrison's occupants'), then the smallest gap, then the lowest id; none while auto-targeting is off. Its
  `facing` snaps to what it fires at (`structures::face`), for the client's barrel only. Its `AttackState` comes with
  its kind (`sim/kinds.rs`, `Capabilities`), so hashed and saved as a unit's; the goldens, which have no such structure,
  are as they were. **A pop-up fires only while raised** (`popup::may_fire`; no fire while the turret rises or
  retracts): lowered, rising and retracting it picks and faces its target as ever and starts no sequence (an aim is
  cancelled, a reload runs on); **and only while active**, inside its Tunnel's area: an inactive one, a neutral one
  among them, stays down and never fires. Its armour is `Object::armor()`, the underground one while fully lowered
  (*Object model > The pop-up form*).
- **Units' turrets** (`combat/turret.rs`; `orders/turret.rs`; `systems/combat.md > TurretSource`;
  `systems/controls/commands.md > TurretCommandState`): a unit whose type has TurretAttributes (`UnitDef::turret`)
  attacks from its turret (`turret::Source`). **`AttackState::turret: Option<TurretState { facing, locked }>`**: its
  facing relative to the base's, within ±TurnAngle/2, and its LockedTarget; none until it first locks or turns (a
  default one is a turret centred with nothing locked), so it is saved and hashed (a tag) only while set, and every
  state without one, the goldens', is as it was. `AttackState::target` stays what the base's behaviour engages; the
  turret's sequence runs at `locked` (`Shooter::aimed`). **In 5e**, before the phases (`turret::step`): a lock its
  attack can't target at all is let go, then the turret turns toward an Attack Ground's location or its LockedTarget,
  the latter only while its owner sees it, by its TurnRate, a full circle (`turret::full_turn`, within
  `Combat::facing_tolerance` of 360°) the shorter way, a limited arc only within it, to its edge toward a point outside;
  in every phase, toward the target's centre (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2,
  Aiming). A turret of TurnAngle 0 (the Demolisher's) is fixed to the hull, which aims it. A sequence starts at a seen
  lock
  in range and in the arc (`turret::in_arc`, bounds included; a limited-arc turret holds a target when any part
  of its shape, a unit's Silhouette or a building's footprint, is in the arc, `systems/controls/command_behaviors.md >
  AttackingObject > Algorithm` 2; for TurnAngle 0, the hull's line crosses its shape), Aiming lasts until the turret's
  line of fire meets it and is cancelled when it leaves the arc, and an Attack Ground's location takes the same arc.
  The base turns only in 5d:
  `base_is_free` holds throughout. **A hull that aims too**: a unit whose turret's arc is less than a full turn
  (`turret::full_turn`), a Glider apart (it strafes: `systems/controls/command_behaviors.md > AttackingObject >
  GliderMovement exception`), that can't fire from where it stands goes the soonest way to a firing position, its end
  heading included (`orders/approach.rs`, asked each tick by `engage::close_in` once the unit's centre is within its
  Range plus `Orders::approach_reach_gu` of the target: `systems/controls/command_behaviors.md > AttackingObject >
  Algorithm` 4, Approach to a firing position); farther out, or with no way found, it drives toward the target. A way
  that drives goes to a tile's centre, the move's goal set only when that tile changes; one that turns where it stands,
  for a base that turns in place (a TrackedVehicle or a HoverVehicle: the Hand of Heaven, whose launcher turns 20° in
  all, `factions/cults/units/hand_of_heaven.md`, the Lancer, `factions/colonists/units/lancer.md > TurretAttributes`,
  the Laser Battery, the Demolisher), stops it and asks 5d to turn its hull to the way's heading (`Unit::turn_hull`:
  `Mover::turn_to`, taken in the same tick, so neither saved nor hashed). **Turret first, then hull**
  (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 2, Aiming): standing in Range with its target
  in the arc, such a unit turns its hull only as far as its turret can't reach the target's centre (`turret::hull_turn`,
  asked by `engage::close_in`), the centre brought to the arc's edge, not faced squarely; with TurnAngle 0, onto the
  centre. A unit on a plain Move never turns its hull toward a target. **The approach look-ahead**
  (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4): a vehicle closing on a target that isn't
  moving away brakes from the tick in which, at the velocities they have, the target will be in Range within
  `Orders::pursuit_margin_ticks` (`engage::stops_ahead`), and brakes on to a stop; Pursuit braking against such a target
  brakes to a stop as well, and against a target moving away keeps its Margin. Planned afresh each tick, the way the
  unit is on is kept while it is no slower than the soonest by more than a tick (`approach::KEEP_TICKS`), so that a
  target on the move doesn't set it dithering between two ways.
  An Attack Ground's location is planned for as a target standing
  still (`orders/attack_ground.rs`: `Shape::point`, no motion, so no chase; no leash), its way followed alike, its
  turret locking no unit (`systems/controls/command_behaviors.md > AttackingLocation > Algorithm`). 5d turns a unit at
  rest without a goal so (`movement::turn_in_place`, `Tracked::spin`): at its SpinRate, as far as its Silhouette stays
  free (`World::turn`); a spin cut short is pushed clear by the least push in any direction, or creeps one tick's
  Acceleration toward the target, out of the contact (I5 and I7 allow it that), and an own idle unit that stopped it
  is asked to make way; the spin crushes as any
  spin in place does. A HoverVehicle that still slides (the Lancer) turns so at its TurnRate as it brakes off its
  momentum the way it was going (`movement::turn_while_sliding`), its momentum not following its facing; the HoverCraft,
  drifting by its drag alone, turns once it holds still. One whose turn the tiles cut where it stands and wherever that
  creep would take it can't aim from where it stands, and repositions (*Behaviours*; `orders/aim.rs`). Only what its
  base engages turns its hull: a lock its turret keeps on its own (on Hold, on a Move) turns none. **A base that can't
  turn in place with a narrow turret** (`engage::brakes_into_arc`: FixedTurnRadiusMovement and an arc short of a full
  turn, the Assault Bike's 40°, the Raptor's 60°) stops for a target in range only where the target will still be in its
  arc at rest (`engage::rests_in_arc`: the point the coast's braking along its facing brings it to, its facing as it is,
  since a unit that is stopping may not also turn); until then `close_in` keeps driving it toward the target, turning.
  Stopping as soon as the target came into its arc, it coasted on straight, the target slipped out again, and it ended
  beside the target and gave the Attack up. A target inside a circle it turns on, or less than a grid unit beyond its
  rim, it reached only in contact, where it gave up or fired from within its own round's blast (the design question's
  readings): now it can't aim from where it stands, and repositions first, straight on (a vehicle backs up only on the
  Reverse order) until the target lies beyond by the margin and its weapon's MinRange, from where it comes round to rest
  beyond that (*Behaviours*). An Attack Ground's location takes the same rules (under the literal rule the Bike circled
  a location in range far out of its arc for good, halting once a lap), and the Bike's mortar has a MinRange of a grid
  unit and a half, so that a Bike at rest is never within its own round's blast (one that fires while moving can drive
  into it and take its share; `factions/syndicate/units/assault_bike.md > Placeholder stats`). **In 5a**, right after
  the base's behaviour, the turret's own (`orders/turret.rs::run`): it keeps a lock its base engages; any other it keeps
  only while it could fire at it from where it stands (`fireable`: seen; a valid domain; Range and MinRange; the arc;
  `systems/controls/commands.md > TurretCommandState > When a lock ends`), else lets it go; with nothing locked it scans
  (`World::turret_pick`: `World::pick` with `Scan::Weapon` and the arc as `admit`, a Move's tick included) and locks the
  best. The rotation a scan measures, the base's (`BaseAutoTargeting`) and the turret's alike, is from the turret's
  facing (`Unit::aim_facing`). **Who sets the lock**: `close_in` once the target is in range and in the arc (out of the
  arc the approach goes on, the move turning the base; a hull that aims too, in range wherever the target is), the idle
  and the AttackMove acquisitions; a Hold's base engages nothing and leaves it to the turret's scan; a Stop clears it
  (`orders::run::start`: Stop clears the lock), and the turret scans in the same tick; every other order leaves it (a
  Move keeps a lock from an Attack, a friendly one too); the removal path clears it (`AttackState::forget`); a kind
  change keeps it only for a type with a turret (`sim/kinds.rs`). **Not shared with the Laser Turret** (*Structures that
  attack*), which has no arc and no turn rate, snaps its facing and picks by the gap in 5e: its code and its golden
  (`cults_vs_syndicate`) are as they were. Tests on test turret units (`combat/turret/testing.rs`: the Guard on a Mech's
  base, a 90°, 45° or 360° turret, a fixed gun), in `combat/turret/tests.rs` and `orders/turret/tests.rs`; the ignored
  `turrets_perf` (`combat/turret/perf.rs`, 96 turret units passing each other) runs as `projectiles_perf` does.
- **Units that fire from inside a building** (`combat/occupants.rs`; the Garrison;
  `factions/cults/structures/garrison.md > Garrisoning`): **`StructureDef::occupants_fire: Option<OccupantFire {
  stand_in, bonuses, other_bonus_gu }>`** (a Range bonus by kind, and one for any other kind inside;
  `OccupantFire::range_bonus`), the Garrison's: the Recruit fires the Militant's AttackAttributes (the design: Disciples
  and illusions don't fire from inside, so the Disciple, which has no weapon, has no stand-in either, and a Garrison
  holding only Disciples and illusions fires nothing and is no threat), the Militant and the Gunner their own
  (`combat::weapons`) with the garrison's Range bonus (`systems/mechanics/garrisoning.md`; `OccupantFire::weapon_kind`,
  `range_bonus`; measured from the Garrison's centre; `occupants::weapon` returns the attack as fired, owned, so the
  stand-in's is the Militant's def as it is). In 5e, after every object's own attack (`occupants::firing`, then
  `occupants::step`, a Garrison in operation from before the tick, its units by `(building, since, id)`), each unit
  inside runs its own `AttackState` (it keeps the one it had; one whose type has none would have one made for it, none
  since the design) with a **`Shooter::occupant`**: the Garrison's footprint, elevation, owner and vision, firing any
  way as a structure does, its id the unit's (its hits and events name the unit). Its target is **picked as a
  structure's** (`structures::pick`, the design's rule reused: kept while valid and in range, threatening first, then
  the smallest gap, then the id; none while auto-targeting is off), so each picks its own. Range and MinRange are
  measured as a structure's are, from the footprint's centre along the line to the target's centre
  (`targeting::reaches` on its shape; *Range*). **Its shots leave from the footprint's edge nearest the target**
  (`Shooter::muzzle`: the
  target's point clamped into the footprint; a unit's or a structure's own is its centre): `SimEvent::Attacked::from`,
  `Missed::from`, a projectile's start and the side directional armour is hit from. A hit's reveal (`vision.reveal`)
  names the Garrison (`occupants::building_of`), which the victim then sees. **No spells from inside**: only the attack
  runs. **It is a threat while manned** (`systems/controls/behaviors.md > TurretAutonomousScanning > Target Selection
  Priority` 1; the Militant stand-in included): **`combat::Threats::of(objects, held)`**, one pass over the held units
  as each snapshot is taken, gives each building in operation whose units inside have an attack there the TargetDomain
  all of theirs cover (`occupants::domain_inside`: `occupants::weapon`'s, as they fire; Ground with Air makes Universal,
  which no building's units can mix today), and both snapshots add it to the building's own threat
  (`World::with_occupants` in 5a, `Targets::with_occupants` in 5e), so a scan still reads one `threat` a target (tests:
  `combat/occupants/tests/threat.rs`, the design's Verification among them, and `combat/structures/tests.rs`). Leaving
  clears the unit's attack (`Sim::put_on_map`, a made one gone). Tests: `combat/occupants/tests.rs` (the weapons, the
  muzzle) and `tests/garrison/fire.rs`, `tests/garrison/protection.rs` (range 5: 4.9 grid units off the footprint hit,
  5.1 never; the stand-in at 4 with an augmented Recruit's blow unchanged; the Gunner's band from the edge; no fire
  while empty; the design's Verification, Disciples inside firing nothing and a Recruit with them the Militant's attack,
  illusions nothing, `tests/mirage/garrison.rs`; each its own target; no damage inside, a Grenadier's blasts on the
  footprint included).
  - **Measured** (`tests/garrisons_perf.rs`, ignored, release): ten full Garrisons, forty inside, under ten waves of
    30 Peacekeepers walking down the lane between their rows (all 300 killed, 5430 shots from inside): a mean of
    0.064 ms and a p99 of 0.12 ms a whole tick, the combat phase's 0.018 ms (0.007 ms and 0.003 ms with nothing in
    range) (load average 1.7). `structures_perf` and `holding_perf` (no Garrison in them) ran A/B against master
    (build), 12 interleaved rounds: the same games, the same timings within noise (medians:
    `structures_perf` 0.371 and 0.374 ms a whole tick, its combat phase 0.026 ms on either side; `holding_perf`
    cycling 0.036 and 0.037 ms, the evacuation's one tick 0.134 and 0.140 ms) (load average 1.5 to 2.6).
- **Shroud** (`shroud.rs`; `orders/shroud.rs`; `combat/damage.rs` as the design amends them;
  `factions/cults/units/disciple.md > Spells > Shroud`): the Disciple's channel is its order, **`OrderKind::Shroud`**,
  which the units whose type casts the spell take (`UnitDef::spells`, `SpellDef::Shroud`, its `ShroudDef`: the drain, the 10 energy it needs to start, which the gate checks without Shift; a Shift-queued one is judged at its turn:
  below it the step is dropped in its first tick, `OrderDropped`, nothing drained, the orders behind going on; the
  drops are `Unit::dropped`, which `orders::update` returns and `sim/phase.rs` turns into events after 5a). The unit stands; each tick it pays the drain from its pool, its regeneration going on, and the
  channel ends when the pool can't pay, at a Stop or any other order, or with the unit (`SimEvent::ShroudStarted`,
  `ShroudEnded`). **`Sim::clouds`** (`shroud::Clouds`) keeps the clouds: each a connected component of the channelling
  units' circles (touching or overlapping), with its buffer and its timer, updated at the end of 5a and again at the end
  of the tick (*Tick pipeline*). The cloud is a ground field as the trails are (`Ruleset::fields`, its row
  `FieldKind::Cloud`, `CLOUD` beside the Disciple's def): its circles' radius and their linger are that row's
  (`FieldDef::radius`, `FieldDef::linger`); a circle has no life of its own (`FieldDef::life` 0), lasting while its
  channel does. A circle is a `field::Disc` (`Piece for Member`), the one disc of the fields: a point under it by the
  disc's rule, edge included, and two circles connected when their discs touch. **A channel's circle lingers**: a channel that ends, for any reason, its unit's death
  included, leaves its circle where it was for its field's linger (`shroud::linger`), 1.5 s (a Placeholder), a member of
  its cloud as any
  other (`shroud::Member::until`, the tick it vanishes in, hashed under a sub-tag of its own only while set), which
  joins, splits, absorbs and releases as any; a channel whose circle moves under it (a debug teleport, new rules) goes
  on, its old circle replaced, not lingering. A cloud whose members change (a circle's vanishing, a split, a join, a new
  channel joining it) releases its buffer over its own circles as they were, and the clouds that follow start empty. In
  5e, while there is a cloud, **`damage::absorb`** takes off the tick's list each hit on an object whose centre is under
  a cloud, by an anti-ground attack (`hits_domain(Ground)`: ground and underground targets; an air unit's hits stay, a
  case to test), whose attack doesn't leave from under the same cloud (`damage::Origins`, where each attack left, kept
  only while there is a cloud; Placeholder: a projectile's launch point, judged as it lands), into the cloud's buffer at
  its raw damage; the first starts the 8-tick timer (`tuning::spells::Spells::release_delay`). An absorbed hit still
  reveals its attacker to the target's owner, as if it had landed (whether a direct shot, a projectile or an area hit).
  Then **`damage::release`** turns each buffer due into one area hit: `SimEvent::ShroudReleased`, which every player is
  told of, then a `Hit` for each object under the cloud by its overlap share of the cloud's area (counted on a lattice,
  `shroud::lattice`), under the AoE rules (`area::share`) but without directional armour; the share over empty cloud is
  lost, and a release reveals no one (its attacker is the cloud's first member). Hashed under tag 3 of `Sim::state_hash`
  and saved only while there is a cloud or a buffer waiting, so that a game without Shroud hashes as before; C1
  (*Movement and collision > Invariants*) holds the clouds to the channels. Without a cloud none of it runs. Tests:
  `tests/shroud/` (absorption, the clouds, the channel, the linger after a Stop and after a death, the design's
  Verification step 8, their state through splits and joins, a replay and a save, and what an absorbed hit and a release
  reveal) and the golden `cults_shroud` (*Replays and golden hashes*; linger moved it, and only it: with
  the cloud's linger at 0 it gives its old hashes); a 3x3 building wholly under a circle, which no Disciple can stand in,
  is a unit test's (`combat/damage/tests.rs`). The client draws the clouds (`shroud_view`, *Client architecture >
  Visuals*), a lingering circle as any, the channelling stance (`shroud_view::stance`), and puts the spell in the
  Disciple's R.
  - **Measured** (`tests/shroud_perf.rs`, ignored, release): eight Disciples, four clouds of two circles, over sixty
    Militants under the fire of forty (711 ticks, 236 releases, 3540 hits, none killed): over six runs, a mean of
    0.032 to 0.047 ms and a p99 of 0.067 to 0.10 ms a whole tick, the combat phase's 0.010 to 0.014 ms (p99 0.04 to
    0.06 ms); the same game without the clouds 0.014 ms (p99 0.045 ms), its combat phase 0.002 ms (load average 0.8 to
    1.0). Without a cloud there is nothing to measure: `structures_perf` and `movement_perf` ran A/B against master
    (build), interleaved, 12 and 8 rounds: medians of 0.358 and 0.360 ms a whole tick for
    `structures_perf` (its combat phase 0.026 ms on either side), 0.475 and 0.472 ms for `movement_perf` (load
    average 0.9 to 1.0).
- **Mirage** (`mirage.rs`; `sim/mirage.rs`; `orders/run.rs`; `orders/shroud.rs` with
  the design's and the design's; `factions/cults/units/disciple.md > Spells > Mirage`): the Disciple's second spell
  (`SpellDef::Mirage`, its `MirageDef`: the cost, 25; the illusions, 4; their offset, 1 grid unit; the damage they
  take, twice), an **`Ability::Mirage`** the gate takes of a unit of a type that casts it with the energy
  (`Reject::NotEnoughEnergy`) and no illusion (`Reject::IllusionsCantCast`, which refuses an illusion's Shroud too).
  **`Sim::cast_mirage`** casts it at once in the commands phase: it spends the cost, ends a Shroud channel under way
  (its circle lingers), removes the old set and makes the new one north, east, south and west of the Disciple
  (`mirage::compass`), a blocked spot's illusion at the first free point of the rings round it (Placeholder:
  `Spells::mirage_search_step_su`, 8, apart out to `mirage_search_radius_gu`, 3; none made without one), each a new
  object of the Disciple's kind and owner, with its HP, its Augmentations (so its MaxHP and its speed) and its facing,
  idle, with no energy, and **`Object::illusion_of`** the Disciple's id (`SimEvent::Mirage`, told to its owner only,
  after the illusions' `Spawned`). **An illusion is a Disciple**: its kind is its parent's, so every path that shows
  an enemy a Disciple (the map, the InfoPanel, the computer players' `View`, every other event) shows one of an
  illusion with no masking code, and what the link makes of it is read where each rule is: `mirage::damage_taken`
  doubles the HP each hit takes, a release's share too (`combat::damage::apply`); `recruitment::Lineages` gives it no
  Unit Control; it has no `Object::energy`, and `Sim::energy_shown` is its parent's, wherever the parent is;
  the Altar, a building that augments, doesn't take it in (`mirage::admitted`: the gate's `Reject::NotAccepted`, the
  right-click's `Aimed::refuses_illusions`); a Garrison does, and it fires nothing there, as a Disciple doesn't;
  a buff affects it as a Disciple. **Mirroring** (`orders::run::update`): in 5a, its parent having had its turn (an
  illusion's id is above its parent's), an illusion whose parent's channel started in this phase takes a Shroud order
  of its own in place of its orders: it stands as a channel does, drains nothing and casts no circle (`shroud::member`
  leaves it out), completes once its parent channels no more, and ends at a Stop or an order of its own. Placeholder:
  an illusion made in the tick its parent's channel starts doesn't mirror it. **How illusions end**: by death, as any
  unit; with the parent, whose removal (`Sim::remove_objects`, `Sim::remove_held`, `Sim::illusions_of`) takes them
  along, those held too, each with a `Removed` and no death; and at a recast. M1 (*Movement and collision >
  Invariants*) holds the links. Hashed under tag 15 and saved only while set, so that a game without illusions hashes
  as before. Tests: `tests/mirage/` (Verification but step 8, which is `tests/shroud/linger.rs`'s; the design's
  step 3; the design's three steps; the Altar, the Shrine, a save and a replay), `tests/garrison/fire.rs` (first two
  steps), the golden `cults_mirage` (a cast, two illusions dying of double damage, a recast, the parent's death
  taking its new set along), the fuzz's Mirages, the soak's (each player's first Disciple casts one,
  `tests/pairings/soak/fight.rs`) and the structure test (`ruleset/tests.rs`). The client puts the spell in the
  Disciple's F (`PanelCommand::Mirage`); its owner sees an illusion washed out, on the map (`MeshKey::illusion`,
  keyed on the local player) and in the SelectionPanel's portraits, and named "Disciple (illusion)", its R and F
  greyed (`"Illusions can't cast"`), and every other player a
  Disciple (`crates/game/tests/commands/mirage.rs`; the computer players', `crates/ai/src/view/tests.rs`).
- **Targeted unit casts** (`sim/cast_on.rs`; `orders/cast_on.rs`; `systems/mechanics/energy_and_effects.md > Cast
  archetypes > Targeted unit cast`, `systems/mechanics/energy_and_effects.md > Queueing`): a unit type's
  **`SpellDef::OnUnit`** (`OnUnitDef`: its effect, which also names it among its type's spells; its cost,
  `CastCost::Fixed` or `CastCost::PerCapacity`, so much a point of the target's BeaconCapacityCost, or `CastCost::Free`,
  which a unit without an energy pool casts, no energy checked or spent (`SpellDef::affordable`); its range in grid
  units, from the caster's centre to the target's shape, or none for anywhere on the map; its targets,
  `CastTargets::Own` or `Any`). **`Ability::CastOn { spell, target }`**: the gate (`Sim::check_cast_on`) takes it from
  the first of the units in id order that may cast it (one cast a press), refusing a target the cast doesn't take
  (`Reject::InvalidCastTarget`: not a unit on the map, a building, an enemy for an own-only cast, an enemy its owner
  doesn't see, a hidden one undetected included), a caster whose cooldown of the cast is under way
  (`Reject::CoolingDown`, below) and a caster without the energy for that target (`Reject::NotEnoughEnergy`), nothing
  spent. Within range, or without one, it casts at once in the commands phase (`Sim::cast_on`: paid then, the effect and
  its `SimEvent::CastOn`), the caster's orders kept; out of range the gate turns it into an **`OrderKind::CastOn`**
  given without Shift. Shift queues that order, its cooldown and energy judged at its turn. The order
  (`Behaviour::Approach`) closes in with `MoveGoal::Object` until the gap is within range, following a target that
  moves, then stands in the plain state, and the step right after 5a (`Sim::step_casts`, one scan with the queued
  Mirages) casts it, or drops it with `SimEvent::OrderDropped` if the target is no longer valid (gone, out of sight, out
  of range after a failed move), the energy short or its cooldown under way. The order outlives its target
  (`Order::outlives_target`) so that it is judged at its turn. Its effect (`OnUnitEffect`): `Mark` (a placeholder, the
  event alone), `Transport`, `Overcharge`, `Stasis` and `Disable` (below). `OnUnitDef::time` is an effect's time in
  ticks (the Transport's delay, the Overcharge's and the Stasis's durations), `OnUnitDef::amount` its amount. Tests:
  `sim/cast_on/tests.rs`. **Ability cooldowns** (`ability_cooldown.rs`, `sim/ability_cooldown.rs`;
  `systems/mechanics/ability_cooldowns.md`): `OnUnitDef::cooldown`, ticks (0: none; `SpellDef::cooldown`;
  `Ruleset::check` refuses 0 for a `CastCost::Free` cast). The cast (`Sim::cast_on`, at once or at its order's turn)
  starts the caster's timer of that spell (`ability_cooldown::start`); a refused press or a dropped step starts none,
  and a new unit has none. The timers are `Object::ability_cooldowns` (capability tag 44, saved and hashed only while
  one runs), sorted entries `AbilityCooldown { spell, left }` keyed by `SpellKey` (`SpellDef::key`: the spell's kind and
  effect, never its place in `UnitDef::spells`, so they stay right across `SetRules`). Each spell its own timer;
  `Sim::may_cast_on` refuses one under way (`Reject::CoolingDown`). The economy phase (`ability_cooldown::step`, beside
  the Radar Station's `cooldown::step`, at no Power's speed) takes a tick off each and drops it at 0, skipping a caster
  in stasis: cast in tick `t` with a cooldown of `n`, cast again from `t + n`, and `t + n + s` across a stasis of `s`
  ticks. The units held off the map (`Sim::held`: the Tunnel Network among others) wait too: `Sim::step` steps their
  timers right after `economy::step` (`systems/mechanics/ability_cooldowns.md`); stasis is the only pause. The client's
  query: `Sim::ability_cooldown(unit, spell) -> Option<(left, total)>`. Tests: `sim/ability_cooldown/tests.rs`. **At
  once or an order** (`Sim::casts_at_once`, `systems/mechanics/energy_and_effects.md > Cast source (like a turret)`):
  the one rule of the targeted unit and direction casts: a cast given without Shift is made at once, the caster's orders
  kept, when it is aimed within the caster's CastArc (`ObjectDef::cast_arc`, a full turn but the Prayer-mobile's 90°;
  `cast_on::within_cast_arc`), its target is within range (a direction cast has none), and the caster isn't on a cast
  order (`CastOn` or `CastToward`); else it becomes the caster's order. **A cast source with a turn rate**
  (`crate::cast_source`, whose module docs are the rules as built; the Shield Battery's cabin): a unit type with
  TurretAttributes and no attack casts its targeted unit casts from that turret, `Object::cast_source` (`CastSource`:
  its facing on the hull's and its `pending` cast, a capability hashed under tag 54 and saved only while set).
  `Sim::step_cast_sources`, right after phase 5a and before `Sim::step_casts`, turns it toward its pending cast's
  target, else its current `CastOn` order's, at its TurnRate (`combat::turret::turn`), and casts when the line
  ahead of it meets the target's Silhouette or footprint (`cast_source::faces`, the line of fire's test); the cast
  range keeps its own measure. With nothing to aim at it is at rest and turns back to the hull's front at its TurnRate
  (`cast_source::rest`), where a weapon's turret keeps its last facing. A cast made at once (`Sim::cast_at_once`) goes
  off at the press when the source faces the target, else waits as its pending cast, the caster's orders kept, and is
  dropped with `SimEvent::OrderDropped` once it may not be made. Once its target is out of range, whichever moved, it
  is given as the caster's `CastOn` order instead (`Sim::give_order`, without Shift: the caster's orders are dropped),
  aimed at in that tick still and started by the next tick's phase 5a; a `CastOn` order in range stands in
  `Behaviour::Plain` until the source faces its target, and leaves the caster standing after the cast. The energy is
  paid when the cast goes off. Every other caster aims at once. The client draws it as a unit's turret
  (`combat::turret_facing` gives the source's facing). Tests: `cast_source/tests.rs`, `tests/shield_battery/cabin.rs`,
  and a weapon's turret keeping its facing in `combat/turret/tests.rs`.
- **The Transport** (`crate::transport`; `sim/transport.rs`; `factions/colonists/units/transporter.md > Transport`):
  `OnUnitEffect::Transport`, its delay `OnUnitDef::time` (ticks; `Ruleset::check` refuses 0). The effect's own targets
  (`transport::takes`, in `Sim::may_cast_on`: not the caster, not a unit in a delay or a vehicle deploy; Stasis's
  refusal goes there too). The cast (`Sim::freeze`) sets `Object::transport` (`Transport { caster, arrives }`, a
  capability hashed and saved only while set), ends the target's orders, stops its mover and abandons its attack but
  for a cooldown or a reload. During the delay the unit is held as a falling one: `Object::holds_orders`,
  `orders::run` skips it, `movement` holds it still, phase 5e's `may_attack` is false (its reload runs on), the gate
  gives it no ability; a Weapon Conversion runs on (`crate::toggle`). The economy phase's `Sim::step_falls` scan also
  returns the units in a delay, of which `Sim::step_transports` puts those due at the caster (an aircraft beside it, a
  ground unit below it or at the Paradrop's `nearest_spot`), with `SimEvent::Transported`. The caster removed, the
  capability's `forget` releases the unit in place, idle; off the map any other way, `Sim::step_transports` does in
  the next tick. The invariants count an arrival as a teleport (`testing/invariants.rs`). The client's query:
  `Sim::transport_of`. Tests: `sim/transport/tests.rs`.
- **The Overcharge** (`crate::overcharge`, whose module docs are the rules as built; `sim/overcharge.rs`;
  `factions/colonists/units/shield_battery.md > Overcharge`): `OnUnitEffect::Overcharge`, its duration
  `OnUnitDef::time` and its amount `OnUnitDef::amount` (`Ruleset::check` refuses a time of 0 and an amount not above 0).
  Its own targets (`overcharge::takes`, in `Sim::may_cast_on`): units whose type has Shields. The cast
  (`Sim::overcharge`, `overcharge::give`) gives the target a `BuffKind::Overcharge` buff (*Buffs* above) until the cast's
  tick and the time, its amount in `Buff::max_shields`, a recast restarting it (`buffs::keep`), and raises its Shields
  by the amount up to the raised maximum. `Object::max_shields` adds the amount (`overcharge::raise`, a fast path
  without buffs), on top of a transforming object's interpolated maximum, so regeneration, damage, the hit-point
  invariant, `SetRules` and the client's bars and InfoPanel follow it; `Sim::change_kind` and a cancelled transform keep
  it on a unit with Shields (`overcharge::holds`: a Weapon Conversion keeps the raise and the time left), and a unit
  that becomes a building loses it at once, its Shields cut down to the new maximum as at a wear-off
  (`factions/colonists/units/shield_battery.md > Overcharge`). At the wear-off the Shields are cut down to the maximum
  (`overcharge::cut`), those below it kept. The client marks it with a cross in the shield bar's blue
  (`combat_effects/buffs.rs`). Tests: `overcharge/tests.rs`, `sim/overcharge/tests.rs`.
- **The Shield Regeneration Aura** (`crate::regeneration_aura`, whose module docs are the rules as built;
  `systems/mechanics/shield_regeneration_aura.md`), the Shield Battery's Regeneration Field
  (`factions/colonists/units/shield_battery.md > Regeneration Field`): a passive aura, no command, no energy, no state
  (nothing saved or hashed). `UnitDef::regeneration_aura` (`RegenAuraDef`: its radius in grid units, its bonus a
  second, in Shields' points, and who it affects, a `TargetDomain` read against the type's domain,
  `regeneration_aura::affects`: the Battery's Ground, its owner's ground units and buildings; `Ruleset::check` refuses
  a radius or bonus not above 0). `regeneration_aura::gives`: an owned unit on the map of a type with an aura, not held
  (`acts::held`; `systems/mechanics/stasis.md`, `systems/mechanics/disable.md`). The phase gathers the auras that give
  once a tick, just before `shields::step` (`regeneration_aura::Auras::of`; none, the plain path): an object of the
  giver's owner's with Shields that the aura affects, its centre within the radius of the giver's, edge included,
  regenerates at its rate plus the bonus, flat (`shields::regenerate_by`), up to its maximum (an Overcharge's raised
  one included); under several auras, of one source's type or several, by the highest bonus once, never their sum.
  The client rings each Battery whose field gives (`combat_effects/stasis_looks.rs`). Tests:
  `regeneration_aura/tests.rs`, invariant N2 (`testing/invariants/fields.rs`).
- **The Stasis** (`crate::stasis`, whose module docs are the rules as built; `sim/stasis.rs`;
  `factions/colonists/units/shield_battery.md > Stasis Shield`): `OnUnitEffect::Stasis`, `CastTargets::Any`, its
  duration `OnUnitDef::time` (`Ruleset::check` refuses 0); also a cast on itself (*Casts on itself*, below). Its own targets (`stasis::takes`, in `Sim::may_cast_on`):
  not a unit already in stasis (as for every targeted cast), nor one in a Transport's delay. The cast (`Sim::stasis`) sets `Object::stasis`, the
  tick it ends in (the cast's and the duration; a capability hashed under tag 43 and saved only while set), and drops
  its orders (`stasis::drops_orders`; `systems/mechanics/stasis.md > Rules`): its current order and its queue, each with
  a `SimEvent::OrderDropped`, its move stopped and its attack disengaged, so that it is idle at its end; a channel (a
  Shroud) ends with its order, its cloud lingering. A vehicle deploy under way (`Orders::deploying`) is a process, kept;
  its modes are kept too. The gate refuses an order to it (`Sim::check_order`) and an area cast by it (`Sim::can_cast`)
  with `Reject::InStasis`, a group's units in stasis left out. The economy phase's `Sim::step_falls` scan releases it at
  the end of its last tick (`stasis::ends`): no early release. While set, `combat::damage::apply` skips every hit on it
  (single-target and area; no `SimEvent::Hit`), though it stays a target; `orders::run` runs none of its orders;
  `movement::step` leaves it and its mover as they are; phase 5e skips it (its attack sequence and turret kept); the
  gate gives it no ability (`Reject::InStasis` when only units in stasis would take it). Frozen in time: its Shields
  (`shields::step`), HP in a Healing area (`hp_restoration::healing::step`) and energy (`energy::step`) don't
  regenerate; its Shield Regeneration Aura gives nothing (`regeneration_aura::gives`); its drain toggles stay on but
  paused, a tank's toggles draining and laying nothing
  (`patches::lay`), and no sludge slows it (`patches::slow`). `buffs::step` gives it `stasis::pause` in place of its
  buffs' tick: each absolute clock on it (a buff's `until`, a kept reload's `ready_at`, a
  drone's `battery_until`) moves on a tick, so that each resumes with the time it had left. Its progress holds, each
  step that counts it skipping it: a transformation (`Sim::step_transforms`), a vehicle deploy (`vehicle_deploy::step`),
  a toggle's switch (`toggle::step_one`), a purchase (`stock::step`) and its ability cooldowns
  (`ability_cooldown::step`). It works for no one: not at a spot
  (`spot_work::at_work`, so no site's builder nor repairer; `Sim::step_spots` keeps its claim but moves and ends
  nothing), nor at a repair (`Sim::step_repairs`), a gathering's timed work (`gathering::step`), an arrival
  (`Sim::step_deployments`), a launch (`Sim::step_launches`) or a relay (`relay::step`), a Prism in stasis being
  no link nor target of one. A repair of a unit in stasis
  restores and costs nothing, the order kept (Placeholder (not in the design)). Nothing affects or moves it: every
  targeted unit cast on it is refused in `Sim::may_cast_on` (`stasis::untouched`, `Reject::TargetInStasis`: a Stasis,
  a Transport, an Overcharge), a Stasis on a unit in a Transport's delay with `Reject::TargetBeingTransported`, and a
  queued one whose target is in stasis at its turn is dropped (`Sim::step_casts`); no area buff reaches it
  (`buffs::give`); a carrier's Load of it is refused (`Sim::check_load`) or, its unit not yet sent, dropped
  (`Sim::step_loads`, `SimEvent::OrderDropped`), and it boards and enters nothing (`Sim::step_entries`); a carrier in
  stasis loads and unloads nothing. In movement it is an idle obstacle that doesn't yield and isn't
  crushed (`movement-and-collision.md > Crushing`). An aircraft in stasis holds its place in the air, isn't pushed
  apart (`air::separate`), lands nowhere (`Sim::step_landings` keeps its frame) and rearms nothing (`landing::rearm`); a
  supply chopper's run waits (`supply_run::step`). A Transporter put in stasis during a delay still lands its unit at
  the delay's end, beside itself where it is frozen (`Sim::step_transports`). The client's query: `Sim::stasis_of`.
  Tests: `stasis/tests.rs`, `sim/stasis/tests.rs`, `sim/stasis/tests/frozen.rs`, `sim/stasis/tests/paused.rs`,
  `sim/stasis/tests/untouched.rs`.
- **Disabled, the state** (`crate::disabled`, whose module docs are the rules as built; `sim/disabled.rs`;
  `systems/mechanics/disabled.md`): a ground vehicle (`disabled::VEHICLES`, on the surface, not in stasis:
  `disabled::can_be`) shut down by one source or more. `Object::disabled` (`Disabled { tether, timed }`, at least one
  set) holds its sources, each with the tick it ends in: the tether (`disable::Tether`, below) and the timed sources'
  latest end (`Disabled::timed`, sources with no caster that nothing but stasis ends early). Each source is a
  capability hashed only while set: the tether under tag 45 (as the whole state was before it had other sources), the
  timed sources under tag 48; in files a tether alone is written as `{ caster, until }` and a timed source adds
  `timed`. `disabled::holds` is the one query of the state for its readers. A source on a vehicle not disabled yet
  shuts it down (`Sim::shut_down`): it stops dead where it is (velocity, momentum and sidestep gone, its mover's goal
  and path kept) and abandons its attack sequence as `Sim::freeze` does (a cooldown or a reload runs on); its orders
  are kept, a current Attack marked (`AttackOrder::shut_down`, hashed under tag 7 only while set) to engage its target
  again as it next runs, once released. **Can't act** (`crate::acts::can_act`, the one test of falling, a Transport's delay, stasis and being
  disabled): `orders::run` runs none of its orders, `Object::holds_orders` holds those given meanwhile,
  `movement::step` holds it where it stands (its goal, path and stuck clock kept), phase 5e drops what its attack
  engages and locks so that it fires at nothing and its turret holds its facing, and the gate gives it no ability
  (`Reject::Disabled` when only disabled units, none in stasis, would take it). Unlike a unit in stasis it is not
  untouched: it takes damage, is cast on and buffed, and its clocks run (Shields, cooldowns, reloads). **Held**: in
  movement an idle obstacle that doesn't yield, isn't pushed and isn't crushed (`movement::scratch::body_of`,
  `movement::yielding::can_yield`), the others pathing round it. **Its process under way paused**
  (`crate::acts::held`, stasis or disabled; `systems/mechanics/disabled.md > What it does`): a vehicle deploy,
  undeploy, burrow or surface (`vehicle_deploy::step`) and a transformation (`Sim::step_transforms`) hold their frames;
  as a carrier it takes no one in (`Sim::board`: the unit waits beside it), sends for no one (`Sim::step_loads`) and
  lets no one out (`Sim::step_unloads`), its passengers staying aboard; as a Laser Battery it relays nothing
  (`relay::step`: its lock dropped, its Relay kept), and a disabled unit on an Enter goes in nowhere
  (`Sim::step_entries`); a Load waits to send for a disabled unit. Each goes on from where it was once released; no
  source is refused for a process under way. **Two sources** (`systems/mechanics/disabled.md > Duration and
  overlap`): each ends on its own and the vehicle is released only when the last has ended; a timed source on a
  vehicle already disabled adds its time (`Sim::disable_for`, `pub(crate)`: a timed source with no caster, refused
  but for a unit `disabled::can_be` takes; `SimEvent::TimedDisable { unit, until }`). The economy phase's
  `Sim::step_disables` ends a timed source at the end of its last tick (`SimEvent::TimedDisableEnded { unit, why }`,
  via `Sim::end_timed_disable`); stasis ends every source at once (`Sim::stasis` calls `Sim::end_disabled`), each
  with its event. A removed unit takes its state with it. The client's queries: `Sim::disabled_of` (the state, for
  the disabled look) and `Sim::disabled_left` (the ticks to its release, for the owner's timer). Tests:
  `disable/tests.rs`, `disable/tests/paused.rs`, and both sources at once in `disable/tests/sources.rs`.
- **The Disable** (`crate::disable`, whose module docs are the rules as built; `sim/disable.rs`;
  `systems/mechanics/disable.md > Rules`): a tether, one source of the state above. `OnUnitEffect::Disable` (hash
  sub-tag 4), cast on another player's unit only (`CastTargets::Enemy`: not an own nor a neutral one), of the cast's
  unit bases (`OnUnitDef::bases`, empty for any), on the surface (`underground::below_ground`: a DrillUnit surfacing
  included), not disabled already by any source (`disable::takes`, in `Sim::may_cast_on`; `Reject::TargetDisabled`) and,
  as for every targeted cast, not in stasis; a building is no target. `OnUnitDef::leash` (grid units, edge to edge) and
  `OnUnitDef::queueable` (true: Shift-queued as an `OrderKind::CastOn` step, judged again at its turn by
  `Sim::may_cast_on`, its cooldown included, and dropped with `SimEvent::OrderDropped` when refused then, nothing
  started) are its def's; `Ruleset::check` refuses a time of 0, no leash, and a leash not longer than its range (or with
  no range), and, for every type, two casts of one effect (`SpellDef::key`). The cast (`Sim::disable`) sets the state's
  tether (`Tether { caster, until }`, the cast's tick and the time), shuts the vehicle down (`Sim::shut_down`), pushes
  `SimEvent::Disabled`, and starts the caster's cooldown. The economy phase's `Sim::step_disables`, right after
  `Sim::step_transports` (so after 5d's moves and the Transports' arrivals), ends the tether at the end of its last
  tick, or once its caster is farther from it than its caster's Disable's leash, from its centre to the target's shape
  (`disable::end`, `disable::past_leash`; the caster walking away, the target Transported away). It also ends when its
  caster leaves the map (`Sim::forget_references` sends the event, `TetherCapability`'s `forget` clears it) and when the
  target is put in stasis (`Sim::stasis`); the caster's stasis changes nothing. Each end pushes `SimEvent::DisableEnded
  { unit, why }` once (`DisableEnd::{Time, Leash, CasterGone, Stasis}`, via `Sim::end_disable` but at a removal) and
  ends the tether only: a timed source still running holds the vehicle on. The client's query: `Sim::tether_of` (the
  tether's line).
- **Casts on itself** (`sim/cast_self.rs`; `systems/mechanics/energy_and_effects.md > Cast archetypes > Instant cast`;
  `factions/colonists/units/psion.md > Preservation`): **`SpellDef::OnSelf(OnSelfDef { effect, cost, time, cooldown
  })`**, named by its effect (`OnSelfEffect`, one of each a type; `SpellKey::OnSelf`, hash sub-tag 1), its first effect
  `Stasis`, a second source of the Stasis above. **`Ability::CastSelf { spell }`**: no target; the gate's
  `Sim::check_ability` takes the units with the cast that can act (`Reject::InStasis` while only units in stasis would),
  then `Sim::check_cast_self` keeps each that may now: no illusion (`Reject::IllusionsCantCast`), its cooldown ready
  (`Reject::CoolingDown`), `stasis::takes` itself, and its energy for a cost (`CastCost::Free`: no pool needed; a
  `PerCapacity` cost by its own BeaconCapacityCost). Each such unit casts at once in the commands phase
  (`Sim::use_ability`, `Sim::cast_self`): it pays, starts its cooldown and is put in stasis for `OnSelfDef::time`
  (`Sim::stasis`; no early release). Its cooldown pauses in that stasis as in any, so it is ready again `time +
  cooldown` after the cast. Its stasis drops its orders as any stasis does (`Sim::stasis`), the press's its current
  order and queue. **Shift-queued**, it is the step `OrderKind::CastSelf { spell }` (tag 53, `orders/cast_self.rs`): the
  gate takes the units with the cast, no illusion (without Shift, `check_cast_self` too); phase 5a starts it standing,
  and `Sim::step_casts` casts it, its cooldown and energy judged then, else drops it (`SimEvent::OrderDropped`); a
  Stasis that goes off drops every order behind it, each with its `OrderDropped` (`Sim::stasis`). `Ruleset::check`
  refuses a Stasis `time` of 0 and a free cast's `cooldown` of 0 (`SpellDef::is_free`). X1 bounds a stasis by the
  longest of every source (`SpellDef::stasis_time`). No event: the stasis is the client's to show (`Sim::stasis_of`).
  Tests: `sim/cast_self/tests.rs`.
- **Refract** (`refract.rs`; `systems/mechanics/refract.md`; the Assault Bike's, the Shadebringer's, the Phantom's and the
  Specter's): a cast on
  itself, `OnSelfEffect::Refract` (hash sub-tag 1 of `OnSelfEffect`), free, on its cooldown, gated by a technology
  (`OnSelfDef::gate: Option<Tech>`, `Sim::has_gate`; `Sim::check_cast_self_gate` for a queued cast:
  `Reject::RequiresTech`). **The state**: `Object::refract: Option<Tick>`, the ticks left (`RefractCapability`, tag
  49); `refract::start` sets it to `OnSelfDef::time` and switches the unit's toggles off (`SimEvent::Refracted`), its
  orders kept. **Hidden** by `Hiding::own` while it holds (the vision doc's Hidden objects): untargetable, passed by
  auto-targeting, revealed by detectors, still hit by area damage. **Its time**: `refract::step` in the economy phase,
  beside the cooldowns, the cast's tick included, so a cast in tick `t` of time `n` ends in tick `t + n - 1`
  (`RefractEnd::Time`); paused in stasis, running on while disabled. **Ended early** (`refract::end`, each with
  `SimEvent::RefractEnded { why }`): its attack stepping from Aiming to Firing (`Volley::fired`, `combat::phases`;
  `combat::step` ends it before the hits land: `RefractEnd::Fired`); another ability (`Ability::ends_refract`:
  any press but Refract itself or a toggle switched off, `Sim::use_ability`; a queued cast, `Sim::step_casts`:
  `RefractEnd::Ability`); going off the map (`Sim::take_off_map`: into the Tunnel Network among others,
  `RefractEnd::Entered`), so it comes out visible. **The aircraft**: the Phantom's laser and the Specter's bomb drop
  end it at their Firing, as any attack's (so the bomb falls from a visible Specter); both are refused it while they
  descend into an air entry door or rise out of an air exit door
  (`factions/syndicate/units/phantom.md > Refract (ability)`, `factions/syndicate/units/specter.md > Refract (ability)`):
  `OnSelfDef::flying_only` (optional in files, false by default), judged by `network::door_lift` in
  `sim/cast_self.rs`'s gate, `Reject::AtAirDoor`.
  `Ruleset::check` refuses a Refract of time 0. Tests: `refract/tests.rs`, and `tests/refract/` (in `sim_syndicate`;
  the aircraft in `aircraft.rs`).
- **Anchored Teleport** (`anchor.rs`, `sim/anchor.rs`; `systems/mechanics/anchored_teleport.md`): its two stages, the
  launch and the teleport. **`SpellDef::Anchor(AnchorDef { speed, max_distance, cost, cooldown })`** (speed SU a tick, MaxDistance grid
  units; one a type, `SpellKey::Anchor`, hash sub-tag 2). **`Ability::PhaseAnchor { at }`**: the gate clamps `at` onto
  the map (`Reject::OffMap` if not finite), takes the units with the spell that can act (`crate::acts::can_act`), then
  `Sim::check_anchor` keeps each that may now: no illusion, its cooldown ready (`Reject::CoolingDown`, checked first),
  no anchor in flight (`Reject::AnchorInFlight`, only met with a Cooldown shorter than the flight), its energy for a
  cost. Each launches at once in the commands phase (`Sim::use_ability`, `Sim::launch_anchor`), its orders kept (a
  CastArc of a full turn), its cooldown started, `SimEvent::AnchorLaunched { unit, from, to, lands_at }`. Shift-queued,
  it is the step `OrderKind::PhaseAnchor { at }` (tag 54, `orders/anchor.rs`): launched by `Sim::step_casts` from where
  the unit stands at its turn if `may_launch` passes then, else dropped (`SimEvent::OrderDropped`). The anchor is its caster's state, **`Object::anchor: Option<Anchor { from, to, launched,
  lands_at }>`** (capability tag 46, saved and hashed only while set): `to` is `at`, or the point at MaxDistance along
  the line; the flight is `ceil(reach / speed)` ticks, from the reach, not `to`'s distance (512 SU at 256 SU a second: 2
  s, 64 ticks at 32 a second). Its position is derived, `Anchor::at(tick)`, a lerp by the ticks elapsed, so a caster
  Transported or moved leaves it flying on unchanged, and so does its stasis. It is in flight through the commands phase
  of `lands_at`, where it is at `to`, and fizzles in that tick's economy phase (`Sim::step_anchors`, after the Disables'
  ends: `SimEvent::AnchorFizzled { unit, at }`), the cooldown staying spent; its caster removed, it goes with it, with
  no event. The client's query: `Sim::anchor_of` (where it is now, and the anchor). `Ruleset::check` refuses a speed or
  MaxDistance not above 0, and a free one's Cooldown of 0. **`Ability::PhaseShift`** (no target): the gate takes the
  units with the spell that can act (else `Reject::InStasis`, `Reject::Disabled`, or `Reject::LacksAbility` in a
  Transport's delay), then `Sim::check_shift` keeps those with an anchor in flight (`Reject::NoAnchor`): so through the
  commands phase of `lands_at`, not a tick later. Each shifts at once in the commands phase (`Sim::phase_shift`), no
  cost or cooldown of its own (Shift-queued, the step `OrderKind::PhaseShift`, tag 55, given only while the anchor
  flies, `check_shift`; at its turn it shifts if the anchor still flies, else is dropped): to `Anchor::at(tick)`, else
  the nearest spot where it fits (`Sim::arrival_near` in `sim/transport.rs`, the Transport's arrival's search, no vision
  needed); its position and previous position set, its momentum zeroed, its path redone toward the goal it had
  (`Mover::repath`), its orders kept; the anchor cleared, `SimEvent::PhaseShifted { unit, from, to }`. A Disable its
  caster cast ends in that tick's `Sim::step_disables` if the shift took it past the leash. The invariants count a
  shifted unit as teleported. Tests: `anchor/tests.rs`, `anchor/tests/shift.rs`.
- **HeadDisjointed and Target Lock** (`combat/projectiles/homing.rs`; `combat/target_lock.rs`; `orders/target_lock.rs`;
  `systems/combat.md > HeadDisjointed`; `factions/gdo/units/rocketman.md > Target Lock`): a HeadDisjointed attack
  launches a projectile of the store with a flight of its own (`Projectile::homing`: where it is and was), which in each
  later phase 5e flies its ProjectileSpeed at its target's centre and lands on its target as it reaches it, within a
  step; it can't miss, and vision plays no part. Placeholder: one whose target leaves the game flies on to the target's
  last spot and hits nothing (the Rocketman's, area damage, bursts there in its target's domain, harmlessly or on what
  of that domain stands there). The Rocketman's Target Lock is an order, **`OrderKind::TargetLock`** (Shroud), which
  begins **`AttackState::target_lock`**: in 5e the lock counts LockOnDuration (3 s) while the unit stands, never
  yields and fires at nothing, then fires the unit's weapon at its target homing, from anywhere within LockRange (7 GU,
  from the unit's centre to the target's shape) and inside its MinRange (`target_lock::attrs`). It breaks when its
  target leaves LockRange or its owner's sight, at the start of an order given without Shift, or with its target, and
  the order completes in the next 5a; a Shift-queued order runs after the lock ends. Placeholders: no walk into range (a
  target beyond LockRange or unseen breaks it at once); a locked missile whose Firing began is launched homing, whatever
  became of the lock. The gate takes it for a unit whose type has one, on an enemy object the player sees
  (`Reject::NotAnEnemy` otherwise). `TargetLock` and `Projectile::homing` are serialized and hashed only while set, so
  the goldens before them are unchanged. Reading: the Rocketman's SightRange of 7 equals its LockRange of 7, so
  without other eyes its lock breaks as the target leaves its range or sight; a strafing Sparrow's loop leaves the sight
  of a lone group of Rocketmen on every pass, and none of their locks completes (`tests/rocketman/anti_air.rs`).
- **Surge attacks** (and its mechanic, `factions/syndicate/units/laser_battery.md > Attack: constant beam
  with surges`, `factions/syndicate/units/laser_battery.md > Battery`): an attack with `AttackAttrs::surge` (`SurgeDef { draw, constant }`) spends from its
  object's energy pool (`energy.rs`; the Laser Battery's 100, charging 5 a second in every mode) each time it hits. It
  is FullyConnected and single-target (`defs_are_consistent` checks that, the pool, and `0 < draw <= max`). A surge uses
  its `draw` of the charge, what is left if that is less, or the whole pool once Amplify marked it, and deals
  `constant × used^(2/3)` (`surge::damage`: 18.6 for a normal surge, 11.7 for the 5 an empty battery has, 86 amplified from
  full). **Base damage** (`factions/syndicate/units/laser_battery.md > Attack: constant beam with surges`): a normal
  surge's, the attack's `damage` (a def test checks it equals `surge::damage` at the draw). It follows the Laser
  Weapons line like any weapon's Damage (`AttackAttrs::upgrade`, +2 a level; `factions/syndicate/structures/optics_lab.md
  > Research > Laser Weapons`), and every surge is `base × (used ÷ draw)^(2/3)`: `surge::next` takes the weapon's
  raised Damage from `combat::weapons` and scales `surge::damage`'s result by its ratio to the type's Damage, only when
  they differ, so an unresearched surge keeps its bits. The relay reads each Battery's the same way (`relay::step`
  takes the `Research`). Each surge runs the normal attack cycle, Aim + Firing + Cooldown + Reload (1 s), aiming again
  each time, its aim interruptible as every weapon's (`combat/phases.rs`); the surge's hit lands in `end()` and its
  charge is spent in `combat/step.rs` (`surge::spend`). The client draws a constant thin beam while it fires
  (`combat_effects/beams.rs`), the surges the shots' tracers along it. `tests/laser_battery/surges.rs` has the numbers;
  `surge/tests.rs`, `tests/syndicate_research/amounts.rs` and `tests/relay/main.rs` the research.
- **The Relay** (`relay.rs`, `orders/relay.rs`; `factions/syndicate/units/laser_battery.md > Relay (ability, deployed
  only)`): `OrderKind::Relay { prism }` goes to the units with `UnitDef::relaying` (the deployed Battery) if the target
  Prism is reachable from each: a Prism within its reach, its deployed weapon's Range with its owner's research,
  measured from the Battery's centre as that weapon's is (`relay::Reach`, `combat::targeting::within_range`;
  `systems/combat.md > Range Measurement`), then Prism to Prism within `RelayDef::link_range` with its owner's research
  (`Effect::Link`, `tech_effects::link`: Precision Collimators, `factions/syndicate/structures/optics_lab.md >
  Research`), centre to centre; a Prism in stasis is none of these. `relay::step`, right before 5e, locks each relaying
  unit to the nearest Prism, by that same measure, with a route to the target (`Relay::Lock`), arms the target
  (`Relay::Armed`, an attack state from `RelayDef::attack`, the Battery's cycle) and returns each armed Prism's `Feed`:
  its surge deals the sum of its units' own, each at its owner's research, and spends each one's share
  (`Volley::surges`). A lock is kept while it holds (`relay::holds`: each Prism still there, linked and not in stasis,
  the last the target); a broken one re-locks the same way, the search run only for a group with a broken lock. No chain
  left, the target gone or in stasis among them, ends the unit's order. Tests: `tests/relay/`, `relay/tests.rs`.
