//! The Healing area (`systems/mechanics/hp_restoration.md > Archetype: Healing area`): a structure whose
//! `StructureDef::heals` isn't docked heals the eligible units near it, every tick, a flat amount a second
//! (`super::regeneration`). Its docked variant is `super::docked`'s.
//!
//! - **Who**: the units its `HealDef::who` takes in, by the structure's owner (`HealWho`).
//! - **Where**: a unit whose centre is within its radius of the structure's centre, on its edge too.
//! - **Several sources don't stack**: a unit within reach of several gains the highest rate of them.
//! - **Only units on the map**: a unit inside a building, the Tunnel Network or a carrier is held off the map
//!   (`network::Place`), and isn't among the objects this steps.
//! - **Only once complete**: a site (`Object::is_site`) heals nobody, nor a structure of no player's.
//!
//! It runs in the buffs phase right after the buffs (`docs/architecture/tick-pipeline.md > Tick pipeline`), so that
//! the dead never heal, over the objects before the tick's new ones, in id order.

use std::collections::BTreeMap;

use glam::Vec2;

use super::regeneration::{Rate, regenerate};
use crate::augmentation::Research;
use crate::defs::{HealDef, HealRate, HealWho};
use crate::economy::defeat::allied;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Object;
use crate::units::gu;

/// A Healing area in the tick: its owner, its centre, its reach (space units, squared), its HP a second and who it
/// heals.
struct Source {
    owner: PlayerId,
    at: Vec2,
    reach_squared: f32,
    per_second: f32,
    who: HealWho,
}

/// `o`'s Healing area, if it is a complete structure of a player's with one (module docs).
fn source(o: &Object) -> Option<Source> {
    let heals: &HealDef = o.kind.def().structure.as_ref()?.heals.as_ref()?;
    let HealRate::PerSecond(per_second) = heals.rate else {
        return None;
    };
    if heals.docked || o.is_site() {
        return None;
    }
    let reach = gu(heals.radius);
    Some(Source {
        owner: o.owner?,
        at: o.pos,
        reach_squared: reach * reach,
        per_second,
        who: heals.who,
    })
}

/// Whether a unit of `who`'s takes in `o` ([`HealDef::who`]), for a source of `owner`'s.
pub(crate) fn takes_in(who: HealWho, owner: PlayerId, o: &Object) -> bool {
    match who {
        HealWho::OwnAndAlliedInfantry => {
            o.owner.is_some_and(|unit_owner| allied(owner, unit_owner))
                && (o.kind.def().unit.as_ref()).is_some_and(|unit| unit.base.is_infantry())
        }
        HealWho::AttachedAircraft => false,
    }
}

/// The highest rate a second among `sources` that heal `o` (module docs), if any does.
fn rate_for(sources: &[Source], o: &Object) -> Option<f32> {
    let reaching = sources
        .iter()
        .filter(|s| s.at.distance_squared(o.pos) <= s.reach_squared);
    (reaching.filter(|s| takes_in(s.who, s.owner, o)).map(|s| s.per_second)).reduce(f32::max)
}

/// The Healing areas' tick (module docs): every object before `first_new` within reach of one gains the highest rate
/// of those that heal it, up to its MaxHP at its owner's levels in `research`.
pub(crate) fn step(objects: &mut BTreeMap<ObjectId, Object>, research: Research, first_new: ObjectId) {
    let sources: Vec<Source> = (objects.range(..first_new)).filter_map(|(_, o)| source(o)).collect();
    if sources.is_empty() {
        return;
    }
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        if crate::stasis::holds(o) {
            continue;
        }
        if let Some(per_second) = rate_for(&sources, o) {
            regenerate(o, Rate::Flat(per_second), research);
        }
    }
}
