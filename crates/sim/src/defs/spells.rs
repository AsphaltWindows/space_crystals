//! The spells a unit casts on its energy (`UnitDef::spells`, `crate::energy`): the Disciple's Shroud
//! (`factions/cults/units/disciple.md > Spells`), and the Prayer-mobile's Inspire and Suppress
//! (`factions/cults/units/prayer_mobile.md > Abilities`), each a [`SpellDef`] with its numbers. Every spell needs some
//! energy to start ([`SpellDef::needs`]), which one check asks (`energy::has`; the gate's `Reject::NotEnoughEnergy`).
//!
//! - **A channel** ([`SpellDef::Shroud`]) is an order, which the unit carries out over time and which drains its energy
//!   as it goes (`OrderKind::Shroud`, `crate::shroud`).
//! - **A cast** ([`SpellDef::Cast`]) is a command, applied at once in the commands phase, which spends its cost then
//!   and gives its buff to the units its area takes in (`Command::Cast`, `crate::buffs`): the Prayer-mobile's
//!   Inspire and Suppress, area abilities as the Shrine's are (`AreaAbility`), round the vehicle and ahead of it.
//! - **Mirage** ([`SpellDef::Mirage`]) is an ability, applied at once in the commands phase, with no target
//!   (`Ability::Mirage`, `crate::mirage`): it spends its cost then and makes the Disciple's illusions round it.
//! - **A targeted unit cast** ([`SpellDef::OnUnit`]; `systems/mechanics/energy_and_effects.md > Cast archetypes >
//!   Targeted unit cast`) acts on one unit the player picks (`Ability::CastOn`, `OrderKind::CastOn`, `sim/cast_on.rs`):
//!   the Colonists Transporter's Transport (`factions/colonists/units/transporter.md > Transport`) and the Shield
//!   Battery's Overcharge and Stasis Shield (`factions/colonists/units/shield_battery.md`). Its cost may depend on the
//!   target ([`CastCost`]), paid at the cast.
//! - **A drain toggle on the energy** ([`SpellDef::Field`]; `systems/mechanics/energy_and_effects.md > Drain toggle`)
//!   is switched on and off (`Ability::Field`) and drains the energy while on: the Shield Battery's Regeneration Field
//!   (`crate::regeneration_field`).
//! - **A cast on itself** ([`SpellDef::OnSelf`]; `systems/mechanics/energy_and_effects.md > Cast archetypes > Instant
//!   cast`) has no target and acts on its caster, at once in the commands phase (`Ability::CastSelf`,
//!   `sim/cast_self.rs`): a self-cast stasis (`factions/colonists/units/psion.md > Preserve`). It isn't queueable: no
//!   order carries it.
//! - **An anchor's launch** ([`SpellDef::Anchor`]; `systems/mechanics/anchored_teleport.md > Stage 1: launch`) is a
//!   targeted point cast, at once in the commands phase (`Ability::PhaseAnchor`, `crate::anchor`): it sends an anchor
//!   flying from its caster toward the point. It isn't queueable either.

use serde::{Deserialize, Serialize};

use crate::defs::{AreaAbility, UnitBase};

/// A spell of a unit's type, with its numbers (module docs).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SpellDef {
    /// `factions/cults/units/disciple.md > Spells > Shroud`: a channeling spell that drains the Disciple's energy and
    /// creates a cloud (`crate::shroud`; its order, `OrderKind::Shroud`).
    Shroud(ShroudDef),
    /// An area ability the unit casts at once, with no target (`factions/cults/units/prayer_mobile.md > Placeholder
    /// stats`), whose numbers are the ability's (`AreaAbility::def`): a `Command::Cast` (module docs).
    Cast(AreaAbility),
    /// `factions/cults/units/disciple.md > Spells > Mirage`: an instant spell that creates illusions of the Disciple
    /// (`crate::mirage`; its command, `Ability::Mirage`).
    Mirage(MirageDef),
    /// `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`: a cast on one unit
    /// (module docs; `sim/cast_on.rs`).
    OnUnit(OnUnitDef),
    /// `factions/colonists/units/shield_battery.md > Regeneration Field`: a drain toggle on the caster's energy, an
    /// aura that speeds its owner's Shields' regeneration round it (`crate::regeneration_field`).
    Field(RegenFieldDef),
    /// `systems/mechanics/energy_and_effects.md > Cast archetypes > Instant cast`, on itself: a cast with no target,
    /// at once, whose effect is on its caster (module docs; `sim/cast_self.rs`).
    OnSelf(OnSelfDef),
    /// `systems/mechanics/anchored_teleport.md > Stage 1: launch`: a targeted point cast that launches an anchor
    /// toward the point (module docs; `crate::anchor`).
    Anchor(AnchorDef),
}

impl SpellDef {
    /// The energy it needs to start, points: Shroud's threshold; a cast's, its cost, and Mirage's, all of which it
    /// spends.
    pub fn needs(&self) -> f32 {
        match self {
            SpellDef::Shroud(shroud) => shroud.needs,
            SpellDef::Cast(ability) => ability.def().cost,
            SpellDef::Mirage(mirage) => mirage.cost,
            SpellDef::OnUnit(on_unit) => on_unit.cost.least(),
            SpellDef::Field(field) => field.needs,
            SpellDef::OnSelf(on_self) => on_self.cost.least(),
            SpellDef::Anchor(anchor) => anchor.cost.least(),
        }
    }

    /// Its numbers, if it is Shroud.
    pub fn shroud(&self) -> Option<&ShroudDef> {
        match self {
            SpellDef::Shroud(shroud) => Some(shroud),
            SpellDef::Cast(_)
            | SpellDef::Mirage(_)
            | SpellDef::OnUnit(_)
            | SpellDef::Field(_)
            | SpellDef::OnSelf(_)
            | SpellDef::Anchor(_) => None,
        }
    }

    /// The ability it casts, if it is a cast.
    pub fn cast(&self) -> Option<AreaAbility> {
        match self {
            SpellDef::Cast(ability) => Some(*ability),
            SpellDef::Shroud(_)
            | SpellDef::Mirage(_)
            | SpellDef::OnUnit(_)
            | SpellDef::Field(_)
            | SpellDef::OnSelf(_)
            | SpellDef::Anchor(_) => None,
        }
    }

    /// Its numbers, if it is a cast on a unit whose effect is `effect`.
    pub fn on_unit(&self, effect: OnUnitEffect) -> Option<&OnUnitDef> {
        match self {
            SpellDef::OnUnit(on_unit) if on_unit.effect == effect => Some(on_unit),
            SpellDef::Shroud(_)
            | SpellDef::Cast(_)
            | SpellDef::Mirage(_)
            | SpellDef::OnUnit(_)
            | SpellDef::Field(_)
            | SpellDef::OnSelf(_)
            | SpellDef::Anchor(_) => None,
        }
    }

    /// What names it among its type's spells for its cooldown (`crate::ability_cooldown`), if it may have one.
    pub fn key(&self) -> Option<SpellKey> {
        match self {
            SpellDef::OnUnit(on_unit) => Some(SpellKey::OnUnit(on_unit.effect)),
            SpellDef::OnSelf(on_self) => Some(SpellKey::OnSelf(on_self.effect)),
            SpellDef::Anchor(_) => Some(SpellKey::Anchor),
            SpellDef::Shroud(_) | SpellDef::Cast(_) | SpellDef::Mirage(_) | SpellDef::Field(_) => None,
        }
    }

    /// Its Cooldown, ticks (`crate::ability_cooldown`): 0 for a spell without one.
    pub fn cooldown(&self) -> u32 {
        match self {
            SpellDef::OnUnit(on_unit) => on_unit.cooldown,
            SpellDef::OnSelf(on_self) => on_self.cooldown,
            SpellDef::Anchor(anchor) => anchor.cooldown,
            SpellDef::Shroud(_) | SpellDef::Cast(_) | SpellDef::Mirage(_) | SpellDef::Field(_) => 0,
        }
    }

    /// Whether a unit may start it on its energy: one that costs none ([`CastCost::Free`]) always, with no energy pool
    /// too; else one with the energy it needs ([`Self::needs`], `energy::has`).
    pub fn affordable(&self, o: &crate::object::Object) -> bool {
        self.is_free() || crate::energy::has(o, self.needs())
    }

    /// Whether it costs no energy ([`CastCost::Free`]): a cast on a unit or on itself may.
    pub fn is_free(&self) -> bool {
        match self {
            SpellDef::OnUnit(on_unit) => on_unit.cost.is_free(),
            SpellDef::OnSelf(on_self) => on_self.cost.is_free(),
            SpellDef::Anchor(anchor) => anchor.cost.is_free(),
            SpellDef::Shroud(_) | SpellDef::Cast(_) | SpellDef::Mirage(_) | SpellDef::Field(_) => false,
        }
    }

    /// Its numbers, if it is a cast on itself whose effect is `effect`.
    pub fn on_self(&self, effect: OnSelfEffect) -> Option<&OnSelfDef> {
        match self {
            SpellDef::OnSelf(on_self) if on_self.effect == effect => Some(on_self),
            SpellDef::Shroud(_)
            | SpellDef::Cast(_)
            | SpellDef::Mirage(_)
            | SpellDef::OnUnit(_)
            | SpellDef::Field(_)
            | SpellDef::OnSelf(_)
            | SpellDef::Anchor(_) => None,
        }
    }

    /// How long it puts a unit in stasis, ticks, if it does (`crate::stasis`): a Stasis cast on a unit, or on itself.
    pub fn stasis_time(&self) -> Option<u32> {
        if let Some(cast) = self.on_unit(OnUnitEffect::Stasis) {
            return Some(cast.time);
        }
        self.on_self(OnSelfEffect::Stasis).map(|cast| cast.time)
    }

    /// Its numbers, if it is a Regeneration Field.
    pub fn field(&self) -> Option<&RegenFieldDef> {
        match self {
            SpellDef::Field(field) => Some(field),
            SpellDef::Shroud(_)
            | SpellDef::Cast(_)
            | SpellDef::Mirage(_)
            | SpellDef::OnUnit(_)
            | SpellDef::OnSelf(_)
            | SpellDef::Anchor(_) => None,
        }
    }

    /// Its numbers, if it is Mirage.
    pub fn mirage(&self) -> Option<&MirageDef> {
        match self {
            SpellDef::Mirage(mirage) => Some(mirage),
            SpellDef::Shroud(_)
            | SpellDef::Cast(_)
            | SpellDef::OnUnit(_)
            | SpellDef::Field(_)
            | SpellDef::OnSelf(_)
            | SpellDef::Anchor(_) => None,
        }
    }

    /// Its numbers, if it is an anchor's launch.
    pub fn anchor(&self) -> Option<&AnchorDef> {
        match self {
            SpellDef::Anchor(anchor) => Some(anchor),
            SpellDef::Shroud(_)
            | SpellDef::Cast(_)
            | SpellDef::Mirage(_)
            | SpellDef::OnUnit(_)
            | SpellDef::Field(_)
            | SpellDef::OnSelf(_) => None,
        }
    }
}

/// `factions/cults/units/disciple.md > Placeholder stats > Shroud numbers`: the channel's. The cloud's, its radius and
/// its linger, are its field's (`FieldKind::Cloud`, `Ruleset::fields`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShroudDef {
    /// The energy drained, points a second, which the Disciple's own regeneration while channelling offsets
    /// (`energy::step`).
    pub drain: f32,
    /// The energy needed to start, points.
    pub needs: f32,
}

/// `factions/cults/units/disciple.md > Placeholder stats > Mirage numbers`, and the illusions' own number
/// (`factions/cults/units/disciple.md > Spells > Mirage`; `crate::mirage`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MirageDef {
    /// "**50 energy**", points, spent at the cast.
    pub cost: f32,
    /// How many illusions: one on each side of the Disciple, evenly round it clockwise from the north
    /// (`mirage::compass`).
    pub illusions: u32,
    /// How far from the Disciple's centre the illusions appear, centre to centre, grid units.
    pub offset: f32,
    /// What the HP an illusion loses to a hit is multiplied by, after every step of `systems/combat.md >
    /// DamageModifierOrder` (`combat::damage::apply`).
    pub damage_taken: f32,
}

/// A Regeneration Field's numbers (`factions/colonists/units/shield_battery.md > Placeholder stats`;
/// `crate::regeneration_field`).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegenFieldDef {
    /// The energy it drains while on, points a second.
    pub drain: f32,
    /// The least energy it switches on with, points.
    pub needs: f32,
    /// How far from the caster's centre an object's centre may be for the field to take it in, grid units.
    pub radius: f32,
    /// What the Shields' regeneration of an object it takes in is multiplied by.
    pub factor: f32,
}

/// A targeted unit cast's numbers (`systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`;
/// `sim/cast_on.rs`). A unit's cast is named by its effect: a type has at most one cast of each effect.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OnUnitDef {
    /// What it does to its target, at the cast.
    pub effect: OnUnitEffect,
    /// The energy it costs, paid at the cast.
    pub cost: CastCost,
    /// How near the target the caster must be to cast, edge to edge as a weapon's Range, grid units; `None`: anywhere
    /// on the map. A caster out of range moves until it is in range (`orders::cast_on`).
    pub range: Option<f32>,
    /// The units it may target.
    pub targets: CastTargets,
    /// Its effect's time, ticks from the cast to the effect's end: a Transport's delay (`crate::transport`), an
    /// Overcharge's duration (`crate::overcharge`), a Stasis Shield's duration; 0 for an effect that is all at the cast.
    pub time: u32,
    /// How much its effect gives: an Overcharge's MaxShields and Shields (`crate::overcharge`); 0 for an effect
    /// without an amount.
    pub amount: f32,
    /// Its Cooldown, ticks from the cast until its caster may cast it again (`crate::ability_cooldown`); 0 for a cast
    /// without one.
    pub cooldown: u32,
    /// The unit bases it may target, beside [`OnUnitDef::targets`]: a Disable's ground vehicles (`crate::disable`);
    /// empty for a cast on a unit of any base.
    #[serde(deserialize_with = "super::leak::slice")]
    pub bases: &'static [UnitBase],
    /// How far apart its caster and its target may get, edge to edge as [`OnUnitDef::range`], before its effect ends
    /// early, grid units: a Disable's leash (`crate::disable`); `None` for a cast without one.
    pub leash: Option<f32>,
    /// Whether it may be Shift-queued as an order (`systems/mechanics/energy_and_effects.md > Queueing`): a queued
    /// `OrderKind::CastOn` of a cast that may not is refused (`Reject::NotQueueable`).
    pub queueable: bool,
}

/// A cast on itself's numbers (`systems/mechanics/energy_and_effects.md > Cast archetypes > Instant cast`;
/// `sim/cast_self.rs`): no target and no range, cast at once. A unit's cast is named by its effect: a type has at most
/// one cast on itself of each effect.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OnSelfDef {
    /// What it does to its caster, at the cast.
    pub effect: OnSelfEffect,
    /// The energy it costs, paid at the cast; a cost by BeaconCapacityCost is by its caster's.
    pub cost: CastCost,
    /// Its effect's time, ticks from the cast to the effect's end: a stasis's duration.
    pub time: u32,
    /// Its Cooldown, ticks from the cast until its caster may cast it again (`crate::ability_cooldown`); 0 for a cast
    /// without one.
    pub cooldown: u32,
}

/// An anchor's launch's numbers (`systems/mechanics/anchored_teleport.md > Stage 1: launch`; `crate::anchor`): cast at
/// once toward a point, with no range. A type has at most one ([`SpellKey::Anchor`]).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnchorDef {
    /// The anchor's speed, SU a tick.
    pub speed: f32,
    /// The farthest it flies, from its caster along the line to the point, grid units: its MaxDistance.
    pub max_distance: f32,
    /// The energy it costs, paid at the launch; a cost by BeaconCapacityCost is by its caster's.
    pub cost: CastCost,
    /// Its Cooldown, ticks from the launch until its caster may launch again (`crate::ability_cooldown`); 0 for one
    /// without one.
    pub cooldown: u32,
}

/// What a cast on itself does to its caster ([`OnSelfDef::effect`]), which also names the cast among its type's spells
/// (`Ability::CastSelf`). Each user's effect is its own variant.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum OnSelfEffect {
    /// The Stasis (`crate::stasis`): its caster held still and untouchable for [`OnSelfDef::time`]
    /// (`factions/colonists/units/psion.md > Preserve`).
    Stasis,
}

/// What a targeted unit cast costs ([`OnUnitDef::cost`]), energy points.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CastCost {
    /// The same for every target.
    Fixed(f32),
    /// This much for each point of the target's BeaconCapacityCost (`UnitDef::beacon_capacity_cost`): a unit without
    /// one isn't a target. Placeholder (not in the design: a unit without a BeaconCapacityCost).
    PerCapacity(f32),
    /// No energy (`systems/mechanics/ability_cooldowns.md`): a caster without an energy pool casts it, and no energy
    /// is checked or spent.
    Free,
}

impl CastCost {
    /// What it costs on a unit whose BeaconCapacityCost is `capacity`, if it can be cast on it.
    pub fn on(self, capacity: Option<u32>) -> Option<f32> {
        match self {
            CastCost::Fixed(cost) => Some(cost),
            CastCost::PerCapacity(each) => capacity.map(|capacity| each * capacity as f32),
            CastCost::Free => Some(0.0),
        }
    }

    /// Whether it costs no energy ([`CastCost::Free`]).
    pub fn is_free(self) -> bool {
        self == CastCost::Free
    }

    /// The least it costs on any target: what the panel greys its command by ([`SpellDef::needs`]).
    pub fn least(self) -> f32 {
        match self {
            CastCost::Fixed(cost) | CastCost::PerCapacity(cost) => cost,
            CastCost::Free => 0.0,
        }
    }
}

/// The units a targeted unit cast may take ([`OnUnitDef::targets`]): never a building, and an enemy only while its
/// caster's owner sees it, detected if it is hidden (`sim/cast_on.rs`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastTargets {
    /// Its caster's owner's units only.
    Own,
    /// Any unit, its caster's owner's or another player's.
    Any,
    /// Another player's units only (`crate::disable`).
    Enemy,
}

/// What a targeted unit cast does to its target ([`OnUnitDef::effect`]), which also names the cast among its type's
/// spells (`Ability::CastOn`). Each user's effect is its own variant.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum OnUnitEffect {
    /// Placeholder (not in the design: no user's effect yet): the cast's event (`SimEvent::CastOn`) is all it does.
    Mark,
    /// The Transport (`crate::transport`): its target is frozen for [`OnUnitDef::time`], then brought to its caster.
    Transport,
    /// The Overcharge (`crate::overcharge`): its own target's MaxShields and Shields raised by [`OnUnitDef::amount`]
    /// for [`OnUnitDef::time`].
    Overcharge,
    /// The Stasis (`crate::stasis`): its target held still and untouchable for [`OnUnitDef::time`].
    Stasis,
    /// The Disable (`crate::disable`): its target shut down and held in place for [`OnUnitDef::time`], while its
    /// caster stays within [`OnUnitDef::leash`].
    Disable,
}

/// A spell's name among its type's spells for its cooldown (`SpellDef::key`, `crate::ability_cooldown`): from what the
/// spell is, never from where it is in the list, so a caster's timers stay its spells' when the rules change.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SpellKey {
    /// A targeted unit cast, by its effect: a type has at most one of each ([`OnUnitDef`]).
    OnUnit(OnUnitEffect),
    /// A cast on itself, by its effect: a type has at most one of each ([`OnSelfDef`]).
    OnSelf(OnSelfEffect),
    /// The anchor's launch: a type has at most one ([`AnchorDef`]).
    Anchor,
}

impl crate::hash::StateHash for SpellKey {
    fn hash(&self, h: &mut crate::hash::StateHasher) {
        match self {
            SpellKey::OnUnit(effect) => {
                h.tag(0);
                effect.hash(h);
            }
            SpellKey::OnSelf(effect) => {
                h.tag(1);
                effect.hash(h);
            }
            SpellKey::Anchor => h.tag(2),
        }
    }
}

impl crate::hash::StateHash for OnUnitEffect {
    fn hash(&self, h: &mut crate::hash::StateHasher) {
        match self {
            OnUnitEffect::Mark => h.tag(0),
            OnUnitEffect::Transport => h.tag(1),
            OnUnitEffect::Overcharge => h.tag(2),
            OnUnitEffect::Stasis => h.tag(3),
            OnUnitEffect::Disable => h.tag(4),
        }
    }
}

impl crate::hash::StateHash for OnSelfEffect {
    fn hash(&self, h: &mut crate::hash::StateHasher) {
        match self {
            OnSelfEffect::Stasis => h.tag(0),
        }
    }
}
