//! Combat — `systems/combat.md`. Phase 5e (`docs/movement.md > 4`): attack phases, the list of hits, damage and
//! deaths, shooting from the positions phase 5d committed.
//!
//! - **State**: a unit that can attack (`UnitDef::attack`) has an [`AttackState`] (`Object::attack`): the target
//!   its behaviour engages, and the phase of its attack sequence with the ticks spent in it (the design's
//!   BaseAttackChannel, `systems/controls/behaviors.md`). It is hashed and serialized like all state.
//! - **Phases** (`systems/combat.md > AttackPhase`; `phases`): Aiming, Firing, Cooldown and Reloading, each lasting
//!   exactly its duration in ticks. A sequence starts when no sequence runs and the engaged target is valid and in
//!   range (`targeting`); Aiming also lasts until the unit faces the target
//!   (`tuning::combat::Combat::facing_tolerance`). It turns the unit by what phase 5d left of its TurnRate: one turn
//!   budget per tick (`movement::Turns`).
//! - **Hits** (`damage`): an attack's effect lands at the end of its Firing phase, as a [`Hit`] on this tick's
//!   list. The list is applied in one place once every unit has acted, so two hits in one tick both count, whatever
//!   the order of their attackers (`docs/architecture/tick-pipeline.md > Tick pipeline`).
//! - **Shields** (`systems/combat.md > Shields`, `crate::shields`): a hit on a Colonists object
//!   takes its Shields first, at full value, and only the overflow goes on to the HP ([`resolve`]), as the list is
//!   applied: the second hit of a tick meets the Shields the first one left.
//! - **Deaths**: an object at 0 HP or less dies (`SimEvent::Died`). `step` returns the dead, and `Sim::step`
//!   removes them through the one removal path (`Sim::remove_objects`), which clears every reference to them.
//! - **Queries**: [`may_move`] and [`may_turn`] say whether a unit's attack sequence lets it move or turn this tick.
//!   The movement step holds a unit that may not (phase 5d), and the behaviours start a chase only when it may
//!   (`orders::engage`).
//! - **Vision** (`systems/combat.md > ValidTarget` 2): a sequence starts, and Aiming goes on, only while the unit's
//!   owner sees the target, by the vision phase 5f left at the end of the last tick (`vision`), an attacker revealed
//!   to the owner included. What a unit does about a target out of range or out of sight is its behaviour's
//!   (`orders::engage`: it closes in, or its Attack completes and it stops where it is).
//! - **Attacks from outside vision** (`core/vision.md`): each hit reveals its attacker to the
//!   owner of the object hit, if that player didn't see it (`vision::reveal`), once the tick's hits are applied.
//! - **Range** (`systems/combat.md > Range Measurement`): from the attacker's centre to the target's shape, a melee
//!   attack's edge to edge ([`range_distance`]); [`reaches`] is the one check.
//!
//! - **Riot Shield** (`factions/gdo/units/peacekeeper.md > Riot Shield`, `riot_shield`): only a Peacekeeper whose
//!   shield is all the way down attacks (`toggle::allows_attack`): one whose shield is up or on its way, or
//!   whose raise waits for its shot, doesn't. Its behaviours engage nothing
//!   then; whatever is still engaged is dropped here, which cancels an aim, while Firing and Cooldown run on, and a
//!   reload keeps counting. Its shield all the way up halves the hits against it before armour
//!   ([`pre_armor_multiplier`]).
//!
//! - **Weapon Conversion** (`factions/colonists/units/weapon_conversion.md`, `crate::conversion`): a unit fights
//!   with the weapon of the form it has ([`weapons`]), which isn't its type while a conversion is pending (the type
//!   switches at the press, the weapon when the conversion ends). A unit converting its weapon neither
//!   moves nor turns ([`may_move`], [`may_turn`]) and attacks nothing: this phase skips it, and its attack sequence,
//!   interrupted when the conversion started, begins again with the new weapon.
//!
//! - **Projectiles and location targets** (`systems/combat.md > DoublyDisjointed`): a DoublyDisjointed attack locks
//!   where its target is at the end of Aiming, launches a projectile there at
//!   the end of Firing ([`projectiles`]), and goes on into Cooldown and Reloading, its base free. The projectile lands
//!   after its flight, in this phase, ahead of the tick's new hits.
//!   The attack may target a location as well as an object ([`AttackState::location`]: an Attack Ground's):
//!   aimed at, locked and fired at the same way, again and again while the location stays engaged.
//! - **TailDisjointed attacks** (`systems/combat.md > TailDisjointed`, the Cults' Gunner's): aimed at an object or a
//!   location and locked as a DoublyDisjointed attack is, with no projectile. At the end
//!   of Firing the effect strikes the locked spot (`phases`): whatever stands there then, whoever owns it, so a target
//!   that has left it is missed (`SimEvent::Missed`). The base stays held through Firing and Cooldown, as for a
//!   FullyConnected attack.
//! - **Area damage** (`systems/combat.md > AoEDamage`): a landing projectile's blast hits whatever stands in its
//!   circle, whoever owns it, by the exact overlap of each object's shape ([`area`]), the one path of every area
//!   attack. Each object hit takes its share as a [`Hit`] on the tick's list; each one damaged reveals the shooter, if
//!   it is still alive, to its owner: at the landing, so a dodged projectile reveals nothing (`core/vision.md > Attacks
//!   from outside vision`).
//!
//! - **Structures that attack** ([`structures`]): the Laser Turret
//!   (`factions/syndicate/structures/laser_turret.md`), whose attack is its def's (`StructureDef::attack`). It runs the
//!   same phases and deals the same damage as a unit, from its footprint, with no turn rate (it fires in any
//!   direction) and no orders: it picks its own target in this phase, once it is complete (`Object::is_operational`).
//! - **Units' turrets** ([`turret`]): a unit with TurretAttributes attacks from its
//!   turret, which has a facing of its own on the base's and engages its LockedTarget ([`AttackState::turret`]). In
//!   this phase it turns toward it first, at its own TurnRate and within its arc, and its sequence runs as a base's,
//!   at a target within the arc and once the turret faces it; its base is free to move and turn all the while.
//! - **Occupants that fire** (`occupants`): the units inside a Garrison
//!   (`StructureDef::occupants_fire`, `factions/cults/structures/garrison.md`) fire from it, held off the map, right
//!   after every object's own attack: each its own sequence, from the footprint, with its target picked as a
//!   structure's and its weapon or its stand-in's, its Range bonus added.
//! - **Homing projectiles** ([`projectiles::Homing`]): a HeadDisjointed attack (`systems/combat.md >
//!   HeadDisjointed`) launches at the end of its Firing a projectile that tracks its target and lands on it, wherever
//!   it is: it can't miss.
//! - **Target Lock** ([`target_lock`], `factions/gdo/units/rocketman.md > Target Lock`): the Rocketman's
//!   order locks onto one target ([`AttackState::target_lock`]). In this phase the lock aims at it for LockOnDuration,
//!   breaks when the target leaves LockRange or its owner's vision, and once locked fires homing missiles at it,
//!   from anywhere within LockRange.
//! - **Power** ([`power`]): a structure of negative Power that attacks, the Missile
//!   Turret, runs its sequence at its owner's Power ratio, its share of each tick banked
//!   ([`AttackState::power_carry`]) until it makes a whole tick of its phase.

mod answer;
mod area;
pub mod attack_speed;
mod damage;
mod hash;
pub mod mines;
mod occupants;
mod phases;
mod power;
pub mod projectiles;
pub mod ramp;
mod step;
mod structures;
pub mod target_lock;
pub(crate) mod targeting;
#[cfg(test)]
pub(crate) mod testing;
pub(crate) mod turret;
pub(crate) mod upgrades;
mod weapons;

use crate::sim::capabilities as cap;
use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::augmentation::{self, Research};
use crate::buffs;
use crate::defs::{AttackAttrs, AttackType, ObjectKind};
use crate::ids::ObjectId;
use crate::object::Object;
use crate::tether;
use crate::toggle;

pub use area::{LIGHT_INFANTRY_AREA, full_armor, hits_domain, overlap};
pub use damage::{Hit, Taken, directional_multiplier, falloff_damage, hit_damage, pre_armor_multiplier, resolve};
pub(crate) use occupants::{Threats, weapon as occupant_weapon};
pub use projectiles::{Projectile, flight_of, flight_ticks};
pub use ramp::Ramp;
pub(crate) use step::step;
pub use target_lock::TargetLock;
pub use targeting::{
    can_attack_now, can_hit, can_target_ground, domain_allows, inside_min_range, kind_domain, max_range, object_box,
    object_domain, range_distance, reaches, reaches_point, takes_attack_orders, within_range,
};
pub use turret::{TurretState, turret_facing};
pub use weapons::{Threat, WeaponSlots, Weapons};

/// `systems/combat.md > AttackPhase`, one value of the design's BaseAttackChannel
/// (`systems/controls/action_channels.md > BaseAttackChannel`). The phases run in this order; after Reloading the
/// sequence is over. A disjointed attack's Aiming at a location and its Firing at the location it locked have values of
/// their own, tagged after the others in the hash, so that the states of attacks without them hash as they
/// did.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AttackPhase {
    /// `systems/combat.md > Aiming` (`systems/controls/action_channels.md > BaseAiming`): the unit turns to face
    /// `target`, at most its TurnRate per tick. Interruptible: a different command, or a target that is no longer valid
    /// (gone, or out of range), cancels the sequence before anything is fired.
    Aiming { target: ObjectId },
    /// `systems/combat.md > Firing` (`systems/controls/action_channels.md > BaseFiring`): not interruptible. The
    /// attack's effect lands on `target` at the end of the phase. `None`: the target was destroyed meanwhile, and the
    /// attack hits nothing (a placeholder reading: the design doesn't say).
    Firing { target: Option<ObjectId> },
    /// `systems/combat.md > Cooldown`: not interruptible; the unit is still unresponsive.
    Cooldown,
    /// `systems/combat.md > Reloading`: interruptible: the unit is free to do other things, but its next attack waits
    /// for the reload to end, which keeps counting (a placeholder reading: interrupting it doesn't reset it).
    Reloading,
    /// `systems/combat.md > Aiming` at the ground location `at` (`systems/combat.md > LocationTarget`; an Attack Ground's,
    /// [`AttackState::location`]): the unit turns to face it. Interruptible, as Aiming at an object: a different command
    /// cancels it, and so does the location leaving the unit's range.
    AimingAt { at: Vec2 },
    /// `systems/combat.md > Firing` of a disjointed attack: not interruptible. `at` is the location locked at the end
    /// of Aiming: where the target was then, or the location aimed at. At the end of the phase a DoublyDisjointed
    /// attack's projectile launches there (`systems/combat.md > DoublyDisjointed`, `projectiles`), and a TailDisjointed
    /// attack strikes whatever stands there (`systems/combat.md > TailDisjointed`). `target`: the object
    /// aimed at, while it is in the game; none for a location.
    FiringAt { at: Vec2, target: Option<ObjectId> },
}

impl AttackPhase {
    /// `systems/combat.md > AttackPhase > Interruptible`.
    pub fn interruptible(self) -> bool {
        match self {
            AttackPhase::Aiming { .. } | AttackPhase::AimingAt { .. } | AttackPhase::Reloading => true,
            AttackPhase::Firing { .. } | AttackPhase::FiringAt { .. } | AttackPhase::Cooldown => false,
        }
    }
}

/// Whether an attack phase that can't be interrupted is under way on `o`: Firing or Cooldown (`systems/combat.md >
/// AttackPhase > Interruptible`). A mode toggled now waits for it: a Weapon Conversion and a raise of the Riot Shield
/// (`sim/modes.rs`). Idle, moving, Aiming and Reloading are all fine.
pub fn mid_attack(o: &Object) -> bool {
    (o.attack.as_ref())
        .and_then(|attack| attack.phase)
        .is_some_and(|phase| !phase.interruptible())
}

/// The weapons `o` fights with now ([`Weapons`], `systems/combat.md > AttackAttributes`): its form's
/// (`toggle::form`), which is its type's but while a Legionnaire's change of form is pending (its type is the
/// form it works toward, its form the one whose weapon it has; `docs/architecture/object-model-state.md > Object
/// model > Type and form`), with its Augmentations' effects at its owner's levels in `research`
/// (`augmentation::augmented`: an unarmed unit's Damage; `augmentation::attack_speed`: its attack speed), and the
/// Damage of a weapon that follows a research line at its owner's level there (`upgrades`), and the Range its owner's
/// one-off technologies add (`crate::tech_effects::range`; MinRange as it was). The one
/// source of a unit's attack attributes for what it does in the world: phase 5e and the behaviours
/// (`orders::world::Unit::weapons`), which ask its accessors by what they need. Each weapon is by reference: its
/// def's without an Augmentation, a buff or a research bonus, else a copy made in `slots`, so nothing is copied for a unit without
/// one (inlined into the loops over every unit, as the other accessors are: `augmentation/stats.rs`). An Inspire's
/// faster attack comes after the Augmentations' effects (`buffs::attack_speed`), and both make one factor for the
/// frames (`attack_speed::frames`, `systems/combat.md > AttackSpeed`). Empty for an object without an attack.
#[inline]
pub fn weapons<'a>(o: &Object, research: Research, slots: &'a mut WeaponSlots) -> Weapons<'a> {
    let held = weapons_in_hand(o);
    if !held.armed() {
        return held;
    }
    // Research on Damage (`upgrades`): the owner's line levels, looked up only for a weapon that follows a line.
    let lines = (upgrades::follows_a_line(held))
        .then(|| research.lines_of(o))
        .filter(|&lines| upgrades::raises(held, lines));
    // Research on Range (`crate::tech_effects::range`): the owner's one-off technologies'.
    let farther = crate::tech_effects::range(o, research);
    if lines.is_none() && farther == 0.0 && o.augmentation.is_none() && o.buffs.is_empty() {
        return held;
    }
    // Each weapon takes the effects on its own, from its own attributes.
    let apply = |attrs: &AttackAttrs| {
        let factor = augmentation::attack_speed(o, attrs, research).times(buffs::attack_speed(o));
        let augmented = augmentation::augmented(o, attrs, research);
        let mut raised = lines.map_or(augmented, |lines| upgrades::raised(augmented, lines));
        raised.range += farther;
        attack_speed::frames(&raised, factor)
    };
    let (first, second) = slots.both();
    let first = held.slot(0).map(|attrs| &*first.insert(apply(attrs)));
    let second = held.slot(1).map(|attrs| &*second.insert(apply(attrs)));
    Weapons::two(first, second).in_hand(held.hand())
}

/// A copy of the weapon whose attack cycle runs on `o` ([`weapons`], [`Weapons::cycling`]), with research applied.
#[inline]
pub fn cycling_weapon(o: &Object, research: Research) -> Option<AttackAttrs> {
    weapons(o, research, &mut WeaponSlots::default()).cycling().copied()
}

/// The weapons `o` holds as its form's type has them, before its Augmentations ([`weapons`]): for what they leave as
/// they are, their TargetDomains and their ranges (the threat it is to the others' scans, [`can_attack_now`]). The
/// one in hand is its sequence's (`AttackState::weapon`). A Prism's relayed weapon when its type has none
/// (`crate::relay::armed_weapon`).
#[inline]
pub fn weapons_in_hand(o: &Object) -> Weapons<'static> {
    let held = weapons_of(toggle::form(o));
    if !held.armed() {
        return Weapons::one(crate::relay::armed_weapon(o));
    }
    held.in_hand(o.attack.as_ref().map_or(0, |attack| attack.weapon))
}

/// The weapons of a unit of form `form` as its type has them ([`weapons`]): `UnitDef::attack` and
/// `UnitDef::second_attack`; or of a structure of type `form` that attacks (`StructureDef::attack`).
#[inline]
pub fn weapons_of(form: ObjectKind) -> Weapons<'static> {
    let def = form.def();
    match &def.unit {
        Some(unit) => Weapons::two(unit.attack.as_ref(), unit.second_attack.as_ref()),
        None => Weapons::one(def.structure.as_ref().and_then(|structure| structure.attack.as_ref())),
    }
}

/// The first weapon of [`weapons_of`]: `UnitDef::attack`, or `StructureDef::attack`.
pub(crate) fn weapon_of(form: ObjectKind) -> Option<&'static AttackAttrs> {
    weapons_of(form).slot(0)
}

/// `o`'s weapon in hand becomes the one in `slot`, the slot its sequence's target asks for
/// (`systems/mechanics/multiple_weapons.md > Rules`): the one function that changes `AttackState::weapon`. Only where
/// the sequence may be interrupted (`AttackPhase::interruptible`, or none runs): a Firing or a Cooldown ends first,
/// and the caller asks again. The weapon that leaves keeps its reload running (`kept_reloads::stash`); the new one's
/// sequence starts afresh, with its own Aim (and turret turn), or in what is left of its own reload
/// (`kept_reloads::resume`). Whether it switched.
pub(crate) fn take_weapon(o: &mut Object, slot: u8, clock: crate::kept_reloads::Clock) -> bool {
    let Some(attack) = &o.attack else {
        return false;
    };
    if attack.weapon == slot || attack.phase.is_some_and(|phase| !phase.interruptible()) {
        return false;
    }
    let form = toggle::form(o);
    let weapon = |slot| crate::kept_reloads::Weapon { form, slot };
    crate::kept_reloads::stash(o, weapon(attack.weapon), clock);
    if let Some(attack) = &mut o.attack {
        attack.cancel();
        attack.weapon = slot;
    }
    crate::kept_reloads::resume(o, weapon(slot), clock);
    true
}

/// The domains `o`'s own attack threatens: its weapons' together ([`Weapons::threat`]), if it has an attack it can use: a
/// unit that attacks, a structure that attacks once complete (`Object::is_operational`: a site does nothing but
/// cancel). What the auto-targeting scans rank first, threatening targets first (`systems/controls/behaviors.md >
/// BaseAutoTargeting > Target Selection Priority`): the behaviours' (`orders::world`), and a structure's own pick
/// ([`structures`]), whose snapshots add what a building's units inside threaten ([`Threats`]). Not an aircraft out of
/// ammo (`crate::aircraft::armed`), which attacks nothing, nor one on an Airfield's slot, which holds fire there
/// (`crate::aircraft::may_fire`).
pub(crate) fn threat(o: &Object) -> Threat {
    match o.attack.is_some() && o.is_operational() && crate::aircraft::may_fire(o) {
        true => weapons_in_hand(o).threat(),
        false => Threat::NONE,
    }
}

/// A unit's attack capability (`systems/combat.md > AttackAttributes`: only units that can attack have one).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AttackState {
    /// The object the unit's behaviour engages (`systems/combat.md > AttackTarget > UnitTarget`), set by its order
    /// (`orders::update`); `None`: it engages nothing.
    pub target: Option<ObjectId>,
    /// The phase of the running attack sequence; `None` while none runs and the weapon is ready.
    pub phase: Option<AttackPhase>,
    /// Ticks spent in `phase` so far.
    pub elapsed: u32,
    /// The ground location the unit's behaviour engages (`systems/combat.md > AttackTarget > LocationTarget`):
    /// an Attack Ground's (`orders::attack_ground`), for as long as the order runs: it keeps
    /// firing at the location until another order. At most one of it and
    /// [`AttackState::target`] is set. Left out of files while unset, and out of the hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Vec2>,
    /// A unit's turret, its facing and its LockedTarget ([`turret`]): for a unit with TurretAttributes, from the first
    /// time its turret locks or turns. Its attack sequence runs at the LockedTarget, not at [`AttackState::target`],
    /// which stays what its base's behaviour engages. Left out of files while unset, and out of the hash, as the
    /// location.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turret: Option<TurretState>,
    /// The Target Lock under way, locking or locked ([`target_lock`], `factions/gdo/units/rocketman.md > Target
    /// Lock`): set as its order starts (`orders::target_lock`), until it breaks. Left out of files while unset, and
    /// out of the hash, as the location.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_lock: Option<TargetLock>,
    /// A consumer structure's sequence at low Power ([`power`]): the share of a tick it has
    /// banked toward its phase's next tick, in `RATIO_ONE`s. 0 at full speed, and whenever no sequence runs, so for
    /// every unit. Left out of files while 0, and out of the hash, as the location.
    #[serde(default, skip_serializing_if = "power_carry_is_none")]
    pub power_carry: u32,
    /// The damage ramp under way ([`ramp`]), for an attack with one (`AttackAttrs::ramp`): the target it holds and
    /// its hits on it, until it leaves that target. Left out of files while unset, and out of the hash, as the
    /// location.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ramp: Option<Ramp>,
    /// The slot of the weapon whose sequence runs (`Weapons::cycling`, `systems/mechanics/multiple_weapons.md`), 0
    /// for the first: a unit with two weapons ([`take_weapon`]). Left out of files while 0, and out of the hash, as
    /// the location.
    #[serde(default, skip_serializing_if = "weapon_is_first")]
    pub weapon: u8,
}

/// Whether the first weapon is in hand ([`AttackState::weapon`]): left out of files.
fn weapon_is_first(slot: &u8) -> bool {
    *slot == 0
}

/// Whether a sequence has no share of a tick banked ([`AttackState::power_carry`]): left out of files.
fn power_carry_is_none(carry: &u32) -> bool {
    *carry == 0
}

impl AttackState {
    /// The unit's behaviour engages `target`, or nothing, and no location. `systems/combat.md > Aiming`: a different
    /// command interrupts an attack being aimed at another target, or at a location; once Firing has begun, the
    /// sequence runs on (`systems/combat.md > Firing`, `systems/combat.md > Cooldown`), and a reload keeps counting
    /// (`systems/combat.md > Reloading`).
    pub fn engage(&mut self, target: Option<ObjectId>) {
        let interrupted = match self.phase {
            // A turret aims at its LockedTarget, which the base's target leaves as it is (`AttackState::lock`).
            Some(AttackPhase::Aiming { target: aimed }) => self.turret.is_none() && Some(aimed) != target,
            Some(AttackPhase::AimingAt { .. }) => true,
            _ => false,
        };
        if interrupted {
            self.cancel();
        }
        // An order that engages another target, or nothing, ends the attack on the ramp's target
        // (`systems/mechanics/damage_ramp.md > Rules`); one that engages the same target again keeps it.
        if target != self.target && self.ramp.is_some_and(|ramp| Some(ramp.target) != target) {
            self.end_ramp();
        }
        self.target = target;
        self.location = None;
    }

    /// The unit's behaviour engages the ground location `at` (`systems/controls/command_behaviors.md >
    /// AttackingLocation`), and no object: as [`AttackState::engage`], an aim at anything else is interrupted.
    pub fn engage_ground(&mut self, at: Vec2) {
        let interrupted = match self.phase {
            Some(AttackPhase::AimingAt { at: aimed }) => aimed != at,
            Some(AttackPhase::Aiming { .. }) => true,
            _ => false,
        };
        if interrupted {
            self.cancel();
        }
        self.end_ramp();
        self.target = None;
        self.location = Some(at);
    }

    /// The removal path (`Sim::remove_objects`): the objects `gone` (sorted by id) left the game. The unit no longer
    /// engages them, nor does its turret lock them, nor its Target Lock; an attack aimed at one is cancelled,
    /// and one being fired at one hits nothing.
    pub fn forget(&mut self, gone: &[ObjectId]) {
        let is_gone = |id: ObjectId| gone.binary_search(&id).is_ok();
        if self.target.is_some_and(is_gone) {
            self.target = None;
        }
        if let Some(turret) = &mut self.turret
            && turret.locked.is_some_and(is_gone)
        {
            turret.locked = None;
        }
        if self.ramp.is_some_and(|ramp| is_gone(ramp.target)) {
            self.end_ramp();
        }
        // The target's death breaks the lock.
        if self.target_lock.is_some_and(|lock| is_gone(lock.target)) {
            self.target_lock = None;
        }
        match self.phase {
            Some(AttackPhase::Aiming { target }) if is_gone(target) => self.cancel(),
            Some(AttackPhase::Firing { target: Some(target) }) if is_gone(target) => {
                self.phase = Some(AttackPhase::Firing { target: None });
            }
            // The shot still goes to the location locked, a projectile or a TailDisjointed strike
            // (`systems/combat.md > DoublyDisjointed`, `systems/combat.md > TailDisjointed`).
            Some(AttackPhase::FiringAt {
                at,
                target: Some(target),
            }) if is_gone(target) => {
                self.phase = Some(AttackPhase::FiringAt { at, target: None });
            }
            _ => {}
        }
    }

    /// The sequence ends without an attack.
    pub(crate) fn cancel(&mut self) {
        self.phase = None;
        self.elapsed = 0;
        self.power_carry = 0;
    }
}

/// `systems/combat.md > AttackPhase`, `systems/combat.md > UnitBaseSource`: whether `o`'s attack sequence lets its base
/// move this tick. A unit that attacks from its base can't move while Aiming, Firing or in Cooldown; it may while
/// Reloading and when no sequence runs. A turret unit's base always may (`systems/combat.md > TurretSource`,
/// `TurretSourceBaseActions`), and so may every object without an attack. The movement step (5d) holds a unit that may
/// not, keeping its goal; the behaviours (5a) don't start a chase then. Before 5e it reads the phase the last tick
/// left, which is the one this tick runs in; a Stop or a new target in 5a has already cancelled an aim. A unit that
/// converts its weapon holds still whatever its attack (`conversion`), and so
/// does an operator with its drone out (`crate::tether`).
pub fn may_move(o: &Object) -> bool {
    base_is_free(o.kind, o.attack.as_ref()) && !toggle::holds_still(o) && !tether::holds(o)
}

/// `systems/combat.md > AttackPhase > UnitBaseSourceActions`: whether anything but the attack may turn `o`'s base
/// this tick. Not while Aiming, when the attack turns the base to face its target
/// (`systems/controls/action_channels.md > BaseAiming`: the orientation is overridden), nor in Firing and Cooldown,
/// when the orientation is locked (`systems/controls/action_channels.md > BaseFiring`,
/// `systems/controls/action_channels.md > BaseCooldown`). Turret units' bases are always free (`systems/combat.md >
/// TurretSource`). Nor while it converts its weapon (`conversion`).
pub fn may_turn(o: &Object) -> bool {
    base_is_free(o.kind, o.attack.as_ref()) && !toggle::holds_still(o)
}

/// Both rules come to the same in the design's phase table: the base is either free or held by the attack. For a
/// unit of `kind` whose attack is in `state` (the behaviours hold a unit's parts, not the object).
///
/// A DoublyDisjointed attack frees the base once its projectile is away (`systems/combat.md > DoublyDisjointed`):
/// the unit goes on into Cooldown and Reload free to move. Its Cooldown still can't be interrupted.
pub(crate) fn base_is_free(kind: ObjectKind, state: Option<&AttackState>) -> bool {
    let Some(state) = state else {
        return true;
    };
    let unit = kind.def().unit.as_ref();
    // The turret if the unit has one, else the base.
    let turret = unit.is_some_and(|unit| unit.has_turret());
    let launched = state.phase == Some(AttackPhase::Cooldown)
        && unit.is_some()
        && (weapons_of(kind).slot(state.weapon))
            .is_some_and(|attack| matches!(attack.attack_type, AttackType::DoublyDisjointed));
    turret || launched || matches!(state.phase, None | Some(AttackPhase::Reloading))
}

/// `Object::attack` as a capability (`crate::sim::capabilities`): `systems/combat.md > AttackAttributes`, units that
/// can attack and structures that do (the Laser Turret's `StructureDef::attack`); their weapon starts ready.
pub(crate) struct AttackCapability;

impl cap::Capability for AttackCapability {
    fn tags(&self) -> &'static [u8] {
        &[]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::StateHash::hash(&o.attack, h);
    }

    fn fresh(&self, o: &mut cap::Object, _at: &cap::Fresh) {
        o.attack = weapon_of(o.kind).map(|_| AttackState::default());
    }

    /// A unit that keeps an attack keeps what it engages; with another weapon in hand, its attack sequence starts
    /// again, and with the same one it goes on as it was. The weapon in hand is the form's (`toggle::form_of`),
    /// which a pending conversion holds whatever the type.
    fn on_change_kind(&self, o: &mut cap::Object, fresh: &mut cap::Object, change: &cap::KindChange) {
        let held = o.mode_toggle;
        let keeps_weapon = weapons_of(crate::toggle::form_of(change.from, held.as_ref()))
            == weapons_of(crate::toggle::form_of(change.to, held.as_ref()));
        o.attack = match (o.attack.take(), fresh.attack.take()) {
            // A turret goes with its type (`combat::turret`): a type without one has none; with a new weapon,
            // the new type's starts centred with nothing locked.
            // A mode change ends a damage ramp all the same (`systems/mechanics/damage_ramp.md > Rules`).
            (Some(old), Some(_)) if keeps_weapon => Some(AttackState {
                turret: old.turret.filter(|_| turret::attrs_of(change.to).is_some()),
                ramp: None,
                ..old
            }),
            (Some(old), Some(fresh)) => Some(AttackState {
                target: old.target,
                location: old.location,
                ..fresh
            }),
            (_, fresh) => fresh,
        };
    }

    fn forget(&self, o: &mut cap::Object, gone: &cap::Gone) {
        if let Some(attack) = &mut o.attack {
            attack.forget(gone.ids);
        }
    }
}

/// `Object::attacked_by` as a capability (`crate::sim::capabilities`): the attacker an idle unit answers next
/// (`orders::engage::idle`), whatever its kind.
pub(crate) struct AttackedByCapability;

impl cap::Capability for AttackedByCapability {
    fn tags(&self) -> &'static [u8] {
        &[37]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 37, &o.attacked_by);
    }

    /// An attacker that is gone, which an idle unit no longer answers.
    fn forget(&self, o: &mut cap::Object, gone: &cap::Gone) {
        if o.attacked_by.is_some_and(|id| gone.is(id)) {
            o.attacked_by = None;
        }
    }
}

#[cfg(test)]
mod tests;
