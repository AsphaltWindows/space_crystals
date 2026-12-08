//! Energy: the pool an object's spells spend (`factions/cults/units/disciple.md > Energy`).
//!
//! - **The def**: `ObjectDef::energy`, a pool's (`crate::pool`; `defs::PoolDef`) in points, as the design gives them:
//!   the maximum, the start and how it regenerates (`defs::Refill`), so many points a second (the Disciple's MaxEnergy
//!   200, start 50 and 0.5 per second, `factions/cults/units/disciple.md > Placeholder stats`) or so many a second for
//!   each unit inside the structure (the Shrine's). One field for units and structures, as
//!   `max_shields`; nothing else in the sim names a type that has one.
//! - **The state**: `Object::energy`, a whole number of [`ONE`]s a point (`economy::RATIO_ONE`s: `ARCHITECTURE.md >
//!   Determinism`), so that every rate of the design adds up exactly and a
//!   threshold compares exactly: 0.5 a second is 2048 a tick ([`per_tick`]), and 50 to 200 takes 4800 ticks, 300 s, to
//!   the tick. An object comes into the game with its type's start ([`start`]; `Sim::new_object`), and so does one
//!   that becomes of the type (`Sim::change_kind`: the Recruit a Cathedral trains into a Disciple, `Sim::train`); one
//!   that changes from a type with a pool into another keeps its energy, at most the new maximum, and into a type
//!   without one has none. Hashed and saved only while set.
//! - **Regeneration** (`step`): every tick, right after the Shields' (`docs/architecture/tick-pipeline.md > Tick
//!   pipeline`): after 5e's dead have left the game, so that they never regenerate, and before the economy, whose new
//!   units start at their start in their first tick. Up to the maximum, whoever owns the object, as the Shields.
//!   Wherever the unit is: a unit inside a building (a Disciple in a Garrison) regenerates too. Placeholder (not in the
//!   design: the natural regeneration names no exception). An object that comes into the game in a tick regenerates
//!   from the next, wherever in the tick it came; one that gets its pool by a change of kind regenerates from the next
//!   energy step: the tick after for a unit the economy trains, that tick for a unit trained as its building is
//!   destroyed (the evacuation, in 5e's deaths or a debug removal), which ends it a tick's regeneration above its
//!   start.
//! - **Spending** is the spells' (Shroud's drain, the Shrine's casts), each from its own
//!   order or command, through [`spend`]: all of a cost or nothing, never below 0. What a spell needs to start, [`has`]
//!   tells (`defs::SpellDef::needs`). A drain toggle on the energy (`crate::regeneration_field`) drains it in this
//!   step instead, right after the object's regeneration, through [`drain`]: as much as there is, down to 0.

use crate::sim::capabilities as cap;
use std::collections::BTreeMap;

use crate::defs::ObjectKind;
use crate::ids::ObjectId;
use crate::network::{Held, Place};
use crate::object::Object;
use crate::pool::{self, Pool, Regen};
use crate::regeneration_field;

pub use crate::pool::{ONE, per_tick, points, units};

/// What an object of `kind` has as it comes into the game, or becomes of the type: its type's start; none for a type
/// without an energy pool.
pub fn start(kind: ObjectKind) -> Option<u32> {
    let def = kind.def().energy?;
    Some(pool::start(&def, units(def.max)))
}

/// The most energy an object of `kind` may have, its type's MaxEnergy; none for a type without an energy pool.
pub fn max(kind: ObjectKind) -> Option<u32> {
    kind.def().energy.map(|def| units(def.max))
}

/// An object's energy and its maximum, in points (`None` without an energy pool): what the client shows.
pub fn of(o: &Object) -> Option<(f32, f32)> {
    Some((points(o.energy?), points(max(o.kind)?)))
}

/// The energy of an object that changes from its kind into `kind`, with `energy` before (`Sim::change_kind`, module
/// docs): its energy kept at most the new maximum, or the new type's start if it had none; none if the new type has no
/// energy pool.
pub(crate) fn after_change(energy: Option<u32>, kind: ObjectKind) -> Option<u32> {
    let max = max(kind)?;
    Some(energy.map_or_else(|| start(kind).unwrap_or(0), |energy| energy.min(max)))
}

/// What energy at `energy` comes to after a tick that adds `gain`, with a maximum of `max`: never above it.
pub fn regenerate(energy: u32, gain: u32, max: u32) -> u32 {
    let mut pool = Pool { level: energy, max };
    pool.fill(gain);
    pool.level
}

/// Whether `o` has at least `points` of energy ([`enough`]): what a spell needs to start
/// (`defs::SpellDef::needs`; the gate's `Reject::NotEnoughEnergy`). An object without an energy pool has none.
pub fn has(o: &Object, points: f32) -> bool {
    o.energy.is_some_and(|energy| enough(energy, points))
}

/// Whether `energy` (`Object::energy`'s units) is at least `points`: the one check of what a spell needs to
/// start ([`has`]; Shroud's start, `orders::shroud`).
pub fn enough(energy: u32, points: f32) -> bool {
    Pool {
        level: energy,
        max: energy,
    }
    .holds(units(points))
}

/// Spends `cost` of `energy` (`Object::energy`'s units), if it has that much, and says whether it did: a
/// spell's spending, all of it or nothing (Shroud's drain, a tick's, `orders::shroud`). The one way energy goes down
/// but a drain toggle's ([`drain`]).
pub fn spend(energy: &mut u32, cost: u32) -> bool {
    let mut pool = Pool {
        level: *energy,
        max: *energy,
    };
    let spent = pool.spend(cost);
    *energy = pool.level;
    spent
}

/// Drains `by` of `energy` (`Object::energy`'s units), down to 0 at most, and says whether it is empty: a drain
/// toggle's tick (`crate::regeneration_field`, module docs).
pub fn drain(energy: &mut u32, by: u32) -> bool {
    let mut pool = Pool {
        level: *energy,
        max: *energy,
    };
    pool.drain(by);
    *energy = pool.level;
    pool.is_empty()
}

/// How many units each building holds (`Place::Building`), whether reserved for an order, on their way out or not.
fn inside(held: &BTreeMap<ObjectId, Held>) -> BTreeMap<ObjectId, u32> {
    let mut counts = BTreeMap::new();
    for h in held.values() {
        if let Place::Building(building) = h.place {
            *counts.entry(building).or_insert(0) += 1;
        }
    }
    counts
}

/// One tick of `o`'s regeneration, if it has energy ([`Pool::regenerate`]): its type's rate, by the units inside it
/// for a pool that regenerates by them (`inside`, asked only then), and its buffs' (`crate::buffs::energy_bonus`: a
/// Disciple's Energy regeneration, +1 per second for 20 seconds, `factions/cults/structures/shrine.md > Placeholder
/// stats`).
fn regenerate_object(o: &mut Object, inside: impl FnOnce(ObjectId) -> u32) {
    let (Some(level), Some(def)) = (o.energy, o.def().energy) else {
        return;
    };
    let mut pool = Pool {
        level,
        max: units(def.max),
    };
    let id = o.id;
    let by = Regen {
        inside: || inside(id),
        serviced: false,
        boost: crate::buffs::energy_bonus(o),
    };
    pool.regenerate(def.refill, by);
    o.energy = Some(pool.level);
}

/// The regeneration of a tick (module docs), each object's followed by its drain toggle's
/// (`regeneration_field::drain`): every object before `first_new` with energy, in id order, then every held unit's,
/// which holds no one (an object created in this tick has its start, and regenerates from the next one,
/// `docs/architecture/tick-pipeline.md > Tick pipeline`).
pub(crate) fn step(objects: &mut BTreeMap<ObjectId, Object>, held: &mut BTreeMap<ObjectId, Held>, first_new: ObjectId) {
    // The units inside each building, counted once, for the first pool that regenerates by them.
    let mut counts = None;
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        if o.energy.is_some() && !crate::stasis::holds(o) {
            regenerate_object(o, |id| {
                let counts = counts.get_or_insert_with(|| inside(held));
                counts.get(&id).copied().unwrap_or(0)
            });
            regeneration_field::drain(o);
        }
    }
    for h in held.range_mut(..first_new).map(|(_, h)| h) {
        if h.object.energy.is_some() {
            regenerate_object(&mut h.object, |_| 0);
            regeneration_field::drain(&mut h.object);
        }
    }
}

/// `Object::energy` as a capability (`crate::sim::capabilities`): its type's start.
pub(crate) struct EnergyCapability;

impl cap::Capability for EnergyCapability {
    fn tags(&self) -> &'static [u8] {
        &[7]
    }

    fn hash(&self, o: &cap::Object, h: &mut cap::StateHasher) {
        cap::tagged(h, 7, &o.energy);
    }

    fn fresh(&self, o: &mut cap::Object, _at: &cap::Fresh) {
        o.energy = start(o.kind);
    }

    /// One saved before it had energy has its type's start; not an illusion, which has none (`crate::mirage`).
    fn load(&self, o: &mut cap::Object) {
        if o.energy.is_none() && !crate::mirage::is_illusion(o) {
            o.energy = start(o.kind);
        }
    }

    /// Kept at most the new maximum, or the new type's start, as Shields.
    fn on_change_kind(&self, o: &mut cap::Object, _fresh: &mut cap::Object, change: &cap::KindChange) {
        o.energy = after_change(o.energy, change.to);
    }

    fn invariant(&self, sim: &cap::Sim, _checks: &cap::Checks) -> Result<(), cap::Violation> {
        crate::testing::invariants::energy::energy(sim)
    }
}

#[cfg(test)]
mod tests;
