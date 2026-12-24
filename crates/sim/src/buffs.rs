//! Buffs: an area ability's effect on the units it reached as it was cast, for its
//! duration (`factions/cults/structures/shrine.md > Abilities`). The Prayer-mobile's Inspire and Suppress are buffs too
//! (`factions/cults/units/prayer_mobile.md > Abilities`). Suppress's status lives in `crate::suppress`.
//!
//! - **The state**: `Object::buffs`, at most one [`Buff`] of each ability (of each [`BuffKind`]), with the tick
//!   it ends at. Hashed and saved only while a unit has one.
//! - **The cast** ([`give`]; `Command::Cast`, applied in the commands phase): every unit), whose centre is in its area,
//!   gets its buff for the ability's duration from the tick of the cast; one that has it already has it restarted
//!   (effects of the same ability don't stack). Units inside a building or a Tunnel Network aren't in the area, and the
//!   caster isn't in its own. The area ([`in_area`], `AbilityDef::area`): the Shrine's a circle round the point it is
//!   cast at ( on its edge too: **Placeholder (not in the design)**); Inspire's a circle round its caster (within 4
//!   grid units of the vehicle), on its edge too, as the Shrine's; Suppress's an arc ahead of its caster's facing
//!   (`crate::suppress::in_arc`). Both are where the last tick left the caster.
//! - **The effects** ([`step`]): every tick the buff lasts, its own included, right after the energy pools
//!   (`docs/architecture/tick-pipeline.md > Tick pipeline`), so that the dead never heal: Perseverance adds its
//!   HP a tick, 0.0625 (exact in an `f32`, as the Shields' 0.125), up to the unit's MaxHP with its Augmentations
//!   (`Object::max_hp_with`), 30 HP over its 480 ticks; Empowerment adds its energy to the unit's own
//!   regeneration, 2048 a tick (`crate::energy::step`, [`energy_bonus`]), up to its MaxEnergy. Then each buff whose
//!   last tick this was ends. Wherever the unit is: one inside a building keeps its buff, which goes on working there.
//!   **Placeholder (not in the design: keeping the buff after leaving the area names no exception)**, as the energy's
//!   regeneration. An object that a command brought into the game in the tick has its effects from the next one
//!   (`docs/architecture/tick-pipeline.md > Tick pipeline`). Inspire's and Suppress's work through what reads them, in
//!   each tick of the buff: the unit's top speed (`Object::movement`, [`movement_speed`]) and its weapon
//!   (`combat::weapons`, [`attack_speed`]), and whether it may start an attack (`crate::suppress::holds_fire`).
//! - **A change of kind** keeps the buffs whose ability affects the new kind (`Sim::change_kind`): a Recruit's Health
//!   regeneration goes on in the Militant it is trained into, and is lost in a Seeker; a unit's Suppress goes
//!   on in any unit kind (a Peacekeeper raising its Riot Shield keeps it).
//! - **Not only abilities** ([`BuffKind`]): the Null Chamber exit buff is one too, which a
//!   unit leaves the Tunnel Network with (`network::services`); it ends as an ability's does, and its effects work
//!   through what reads them (the unit's eye, `vision/sight.rs`, and the hits on it, `combat::pre_armor_multiplier`).
//!   So is the sludge's slow, which a unit in a Shadebringer's trail holds while it is in it and for 2 s after
//!   (`crate::patches`), and which lowers its top speeds (`Object::movement`, `patches::speed_factor`).

use crate::sim::capabilities as cap;
use std::collections::BTreeMap;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::augmentation::Research;
use crate::combat::attack_speed::SpeedFactor;
use crate::defs::{AbilityArea, AreaAbility, BuffEffect, ObjectKind};
use crate::energy;
use crate::hash::{StateHash, StateHasher};
use crate::hp_restoration::regeneration::{Rate, regenerate};
use crate::ids::{ObjectId, PlayerId};
use crate::network::{Held, services};
use crate::object::Object;
use crate::overcharge;
use crate::patches;
use crate::suppress;
use crate::units::{Tick, gu};

/// A buff a unit holds (`Object::buffs`): its ability's effect, or the Null Chamber's, until `until`.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Buff {
    /// What it is of: the ability whose effect it is, or the Null Chamber exit buff ([`BuffKind`]). It is `ability` in
    /// files.
    pub ability: BuffKind,
    /// The first tick it no longer works in: the tick of its cast and the ability's duration in ticks
    /// (`AreaAbility::duration`); the Null Chamber's, the tick its unit left the network and the buff's
    /// duration ([`BuffKind::duration`]). It works in every tick before it.
    pub until: Tick,
    /// What it adds to its unit's MaxShields while it works (`Object::max_shields`): an Overcharge's amount
    /// (`crate::overcharge`), 0 for every other buff. Hashed, and in files, only for an Overcharge's.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub max_shields: f32,
}

/// Whether `amount` is 0: a [`Buff::max_shields`] a file leaves out.
fn is_zero(amount: &f32) -> bool {
    *amount == 0.0
}

impl Buff {
    /// A buff of `ability` until `until`, which raises no maximum.
    pub fn new(ability: BuffKind, until: Tick) -> Buff {
        Buff {
            ability,
            until,
            max_shields: 0.0,
        }
    }
}

impl StateHash for Buff {
    fn hash(&self, h: &mut StateHasher) {
        let Buff {
            ability,
            until,
            max_shields,
        } = self;
        ability.hash(h);
        until.hash(h);
        if *ability == BuffKind::Overcharge {
            max_shields.hash(h);
        }
    }
}

/// What a buff is of ([`Buff::ability`]): an area ability's effect, the Null Chamber
/// exit buff (`factions/syndicate/structures/null_chamber.md > Insight (the Null Chamber exit buff)`,
/// `network::services`), or the sludge's slow (`crate::patches`), or an Overcharge (`crate::overcharge`). Ordered as
/// the abilities are, the others after them: a unit's buffs keep that order. In files by its name: an ability's
/// (`"Perseverance"`), `"NullChamber"`, `"Sludge"` and `"Overcharge"`, which no ability is called. Hashed as its
/// ability, and the others as numbers past every ability's place.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(from = "SavedKind", into = "SavedKind")]
pub enum BuffKind {
    /// An area ability's effect, for the ability's duration (`AreaAbility::duration`).
    Area(AreaAbility),
    /// The exit buff, for the Null Chamber's duration (`ChamberDef::duration`).
    NullChamber,
    /// The sludge slow (`factions/syndicate/units/shadebringer.md > Sludge (toggle)`): held while in a sludge patch and
    /// for the slow's time after (`SlowDef::after`, `patches::slow`).
    Sludge,
    /// An Overcharge (`crate::overcharge`), for its cast's duration (`OnUnitDef::time`): it raises its unit's
    /// MaxShields by its [`Buff::max_shields`].
    Overcharge,
}

impl BuffKind {
    /// The area ability whose effect it is; `None` for the Null Chamber's and the sludge's.
    pub fn ability(self) -> Option<AreaAbility> {
        match self {
            BuffKind::Area(ability) => Some(ability),
            BuffKind::NullChamber | BuffKind::Sludge | BuffKind::Overcharge => None,
        }
    }

    /// What an ability's buff does every tick it lasts (`AbilityDef::effect`); `None` for the Null Chamber's, whose two
    /// effects their readers ask for by its kind (`network::services`), and the sludge's, whose the top speed
    /// asks for (`patches::speed_factor`).
    #[inline]
    pub fn effect(self) -> Option<&'static BuffEffect> {
        self.ability().map(|ability| &ability.def().effect)
    }

    /// Whether an object of `kind` holds it, whoever's it is: an ability's of the types the ability affects
    /// (`AreaAbility::affects`), the Null Chamber's a manned unit's (`network::services::manned`), the sludge's
    /// one that sludge slows (`patches::slows`).
    pub fn affects(self, kind: ObjectKind) -> bool {
        match self {
            BuffKind::Area(ability) => ability.affects(kind),
            BuffKind::NullChamber => services::manned(kind),
            BuffKind::Sludge => patches::slows(kind),
            BuffKind::Overcharge => overcharge::holds(kind),
        }
    }

    /// How long it lasts, ticks: an ability's duration (`AreaAbility::duration`), the Null Chamber's
    /// (`ChamberDef::duration`), the sludge's from the last tick in a patch (`patches::slow_duration`).
    pub fn duration(self) -> Tick {
        match self {
            BuffKind::Area(ability) => ability.duration(),
            BuffKind::NullChamber => services::duration(),
            BuffKind::Sludge => patches::slow_duration(),
            BuffKind::Overcharge => overcharge::longest(),
        }
    }
}

impl From<AreaAbility> for BuffKind {
    fn from(ability: AreaAbility) -> Self {
        BuffKind::Area(ability)
    }
}

impl StateHash for BuffKind {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            // The bytes `Buff::ability` had when it was an ability (`AreaAbility`'s hash: its place in the list).
            BuffKind::Area(ability) => ability.hash(h),
            // Past every ability's place.
            BuffKind::NullChamber => (1u32 << 16).hash(h),
            // The next number past it.
            BuffKind::Sludge => (2u32 << 16).hash(h),
            BuffKind::Overcharge => (3u32 << 16).hash(h),
        }
    }
}

/// A [`BuffKind`] as a file has it (its docs): an ability's name, or another buff's.
#[derive(Copy, Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum SavedKind {
    Area(AreaAbility),
    Other(OtherBuff),
}

/// The buffs that aren't an ability's, by name.
#[derive(Copy, Clone, Serialize, Deserialize)]
enum OtherBuff {
    NullChamber,
    Sludge,
    Overcharge,
}

impl From<SavedKind> for BuffKind {
    fn from(saved: SavedKind) -> Self {
        match saved {
            SavedKind::Area(ability) => BuffKind::Area(ability),
            SavedKind::Other(OtherBuff::NullChamber) => BuffKind::NullChamber,
            SavedKind::Other(OtherBuff::Sludge) => BuffKind::Sludge,
            SavedKind::Other(OtherBuff::Overcharge) => BuffKind::Overcharge,
        }
    }
}

impl From<BuffKind> for SavedKind {
    fn from(kind: BuffKind) -> Self {
        match kind {
            BuffKind::Area(ability) => SavedKind::Area(ability),
            BuffKind::NullChamber => SavedKind::Other(OtherBuff::NullChamber),
            BuffKind::Sludge => SavedKind::Other(OtherBuff::Sludge),
            BuffKind::Overcharge => SavedKind::Other(OtherBuff::Overcharge),
        }
    }
}

/// `o` holds a buff of `ability` until `until`: one it holds already is restarted (recasting restarts the duration;
/// so does exiting the Tunnel Network again, for the Null Chamber's), else it is added, its buffs keeping their kinds'
/// order.
pub(crate) fn hold(o: &mut Object, ability: BuffKind, until: Tick) {
    keep(o, Buff::new(ability, until));
}

/// `o` holds `buff`: one of its kind it holds already is restarted, and raises its maximum by `buff`'s now (an
/// Overcharge recast); else it is added, as [`hold`] adds one.
pub(crate) fn keep(o: &mut Object, buff: Buff) {
    match o.buffs.iter_mut().find(|held| held.ability == buff.ability) {
        Some(held) => *held = buff,
        None => {
            o.buffs.push(buff);
            o.buffs.sort_by_key(|buff| buff.ability);
        }
    }
}

/// Whether `o`'s type casts `ability`: a structure's (`StructureDef::abilities`: the Shrine's), or a unit's
/// among its spells (`UnitDef::spells`, `SpellDef::Cast`: the Prayer-mobile's).
pub fn casts(o: &Object, ability: AreaAbility) -> bool {
    let def = o.def();
    let structure = def.structure.as_ref().and_then(|s| s.abilities);
    let unit = def.unit.as_ref().map(|unit| unit.spells);
    structure.is_some_and(|abilities| abilities.contains(&ability))
        || unit.is_some_and(|spells| spells.iter().any(|spell| spell.cast() == Some(ability)))
}

/// Whether a unit at `pos` is in the circle of `ability` round `at`: its centre at most the ability's radius from
/// `at` (module docs).
pub fn in_circle(ability: AreaAbility, at: Vec2, pos: Vec2) -> bool {
    in_wider_circle(ability, 0.0, at, pos)
}

/// Whether a unit at `pos` is in the circle of `ability` round `at`, `wider` grid units wider than its def's
/// (`Effect::Radius`, `crate::tech_effects::radius`), as [`in_circle`].
pub fn in_wider_circle(ability: AreaAbility, wider: f32, at: Vec2, pos: Vec2) -> bool {
    let radius = gu(ability.def().radius + wider);
    pos.distance_squared(at) <= radius * radius
}

/// Whether a unit at `pos` is in the area of `ability` cast from `at`, its caster facing `facing` where it
/// casts round or ahead of itself (module docs): in the circle of the Shrine's round its point, and of Inspire round
/// its caster ([`in_circle`]); in Suppress's arc ahead of its caster ([`suppress::in_arc`]). In Scan's circle,
/// which buffs no one (`BuffEffect::Sight`).
pub fn in_area(ability: AreaAbility, at: Vec2, facing: f32, pos: Vec2) -> bool {
    in_wider_area(ability, 0.0, at, facing, pos)
}

/// [`in_area`], its radius `wider` grid units wider than its def's (`Effect::Radius`).
fn in_wider_area(ability: AreaAbility, wider: f32, at: Vec2, facing: f32, pos: Vec2) -> bool {
    let def = ability.def();
    match def.area {
        AbilityArea::AtPoint | AbilityArea::AroundCaster | AbilityArea::AnyPoint | AbilityArea::Thrown => {
            in_wider_circle(ability, wider, at, pos)
        }
        AbilityArea::Toward { arc } => suppress::in_arc(at, facing, arc, gu(def.radius + wider), pos),
    }
}

/// Whether `ability`, cast by `caster` of `owner`'s, takes in `o` (module docs): another unit than the caster, of a
/// type it affects, and its owner's if it affects only its own (`Affects::own_only`). A thrown grenade's burst
/// (`AbilityArea::Thrown`) takes in its thrower too, as an area attack's blast would (`systems/combat.md > AoEDamage`).
fn reaches(ability: AreaAbility, caster: ObjectId, owner: PlayerId, o: &Object) -> bool {
    let def = ability.def();
    let affects = def.affects;
    let thrown = matches!(def.area, AbilityArea::Thrown);
    (o.id != caster || thrown) && affects.kinds(o.kind) && (!affects.own_only() || o.owner == Some(owner))
}

/// `owner`'s `caster` casts `ability` from `at`, facing `facing`, in tick `tick` (module docs): its buff, until `tick`
/// and its duration, to every unit in `objects` it takes in whose centre is in its area ([`in_area`]), its radius
/// `wider` grid units wider than its def's (`Effect::Radius`), and that is not in stasis (`crate::stasis`), restarted
/// for one that has it; a Suppress ends the channel of each (`crate::suppress::lands`). How many units it reached.
pub(crate) fn give(
    objects: &mut BTreeMap<ObjectId, Object>,
    caster: ObjectId,
    owner: PlayerId,
    ability: AreaAbility,
    (at, facing, wider): (Vec2, f32, f32),
    tick: Tick,
) -> usize {
    let until = tick.saturating_add(ability.duration());
    // A unit in stasis takes no new effect (`systems/mechanics/stasis.md > Rules`).
    let reached = (objects.values_mut()).filter(|o| {
        reaches(ability, caster, owner, o)
            && in_wider_area(ability, wider, at, facing, o.pos)
            && !crate::stasis::holds(o)
    });
    let ends_channels = matches!(ability.def().effect, BuffEffect::HoldFire);
    let mut count = 0;
    for o in reached {
        hold(o, BuffKind::Area(ability), until);
        if ends_channels {
            suppress::lands(o);
        }
        count += 1;
    }
    count
}

/// What `o`'s buffs add to its energy's regeneration in a tick, in `Object::energy`'s units: an Empowerment's
/// rate (`crate::energy::step`). 0 for a unit without one.
pub(crate) fn energy_bonus(o: &Object) -> u32 {
    (o.buffs.iter())
        .map(|buff| match buff.ability.effect() {
            Some(&BuffEffect::Energy { per_second }) => energy::per_tick(per_second),
            Some(
                BuffEffect::Health { .. }
                | BuffEffect::Inspire { .. }
                | BuffEffect::HoldFire
                | BuffEffect::Sight
                | BuffEffect::Slow { .. }
                | BuffEffect::Disable,
            )
            | None => 0,
        })
        .fold(0, u32::saturating_add)
}

/// `o`'s buffs' movement-speed factor (`systems/combat.md > AttackSpeed`): an Inspire's, a Sonic Grenade's slow and
/// the Null Chamber exit buff's at `research` (`network::services::speed_factor`), each multiplying after its
/// Augmentations' (`Object::movement`). 1 for a unit without one.
pub(crate) fn movement_speed(o: &Object, research: Research) -> SpeedFactor {
    (o.buffs.iter())
        .filter_map(|buff| match buff.ability.effect() {
            Some(&BuffEffect::Inspire { speed_percent, .. }) => Some(SpeedFactor::percent(speed_percent.into())),
            Some(&BuffEffect::Slow { movement_percent, .. }) => Some(SpeedFactor::percent(movement_percent.into())),
            Some(
                BuffEffect::Health { .. }
                | BuffEffect::Energy { .. }
                | BuffEffect::HoldFire
                | BuffEffect::Sight
                | BuffEffect::Disable,
            )
            | None => None,
        })
        .fold(crate::network::services::speed_factor(o, research), SpeedFactor::times)
}

/// `o`'s buffs' attack-speed factor (`systems/combat.md > AttackSpeed`): an Inspire's and a Sonic Grenade's slow
/// (`BuffEffect::Slow`), multiplied, for an infantry unit (its
/// type's unit base, `UnitBase::is_infantry`; `factions/cults/units/prayer_mobile.md > Placeholder stats`), on
/// whatever attack it fires: its own, after its Augmentations' (`combat::weapons`), and one borrowed inside a
/// building, which no Augmentation changes (`combat::occupants`). 1 for every other unit.
pub(crate) fn attack_speed(o: &Object) -> SpeedFactor {
    if !o.def().unit.as_ref().is_some_and(|unit| unit.base.is_infantry()) {
        return SpeedFactor::ONE;
    }
    (o.buffs.iter())
        .filter_map(|buff| match buff.ability.effect() {
            Some(&BuffEffect::Inspire { speed_percent }) => Some(SpeedFactor::percent(speed_percent.into())),
            Some(&BuffEffect::Slow {
                attack_cycle_percent, ..
            }) => Some(SpeedFactor::cycle_percent(attack_cycle_percent.into())),
            _ => None,
        })
        .fold(SpeedFactor::ONE, SpeedFactor::times)
}

/// One tick of `o`'s buffs, tick `tick`: their HP (module docs), then those whose last tick it is end.
fn step_object(o: &mut Object, research: Research, tick: Tick) {
    for i in 0..o.buffs.len() {
        if let Some(&BuffEffect::Health { per_second }) = o.buffs[i].ability.effect() {
            regenerate(o, Rate::Flat(per_second), research);
        }
    }
    let raised = o.buffs.iter().any(|buff| buff.max_shields != 0.0);
    o.buffs.retain(|buff| buff.until > tick.saturating_add(1));
    // An Overcharge that wore off takes its unit's Shields down to its maximum (`crate::overcharge`).
    if raised {
        overcharge::cut(o);
    }
}

/// The buffs' tick `tick` (module docs): every object before `first_new` with a buff, in id order, then every held
/// unit's, at their owners' research (`research`, for their MaxHP). An object in stasis has its clocks paused instead
/// (`crate::stasis::pause`).
pub(crate) fn step(
    objects: &mut BTreeMap<ObjectId, Object>,
    held: &mut BTreeMap<ObjectId, Held>,
    research: Research,
    first_new: ObjectId,
    tick: Tick,
) {
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        if crate::stasis::holds(o) {
            crate::stasis::pause(o);
        } else if !o.buffs.is_empty() {
            step_object(o, research, tick);
        }
    }
    for h in held.range_mut(..first_new).map(|(_, h)| h) {
        if !h.object.buffs.is_empty() {
            step_object(&mut h.object, research, tick);
        }
    }
}

/// `Object::buffs` as a capability (`crate::sim::capabilities`): none on a new object.
pub(crate) struct BuffsCapability;

impl cap::Capability for BuffsCapability {
    fn tags(&self) -> &'static [u8] {
        &[9]
    }

    /// Only while it has one.
    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        if !o.buffs.is_empty() {
            h.tag(9);
            cap::StateHash::hash(&o.buffs, h);
        }
    }

    /// Kept while their ability affects the new kind: a Recruit's Perseverance in the Militant it is trained
    /// into, not in a Seeker.
    fn on_change_kind(&self, o: &mut cap::Object, _fresh: &mut cap::Object, change: &cap::KindChange) {
        o.buffs.retain(|buff| buff.ability.affects(change.to));
    }

    fn invariant(&self, sim: &cap::Sim, _checks: &cap::Checks) -> Result<(), cap::Violation> {
        crate::testing::invariants::buffs::buffs(sim)
    }
}

#[cfg(test)]
mod tests;
