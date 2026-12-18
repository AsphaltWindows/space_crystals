//! Air units keep apart softly — `systems/units.md > Air Collision`.
//!
//! After every unit has moved (`super::step`), each pair of air units closer than the larger of their two
//! SeparationRadii (`UnitDef::separation_radius`), centre to centre, is pushed apart along the line between them, each
//! unit by half of what the pair lacks, at most `Air::separation_push_su`; a unit's pushes from all its pairs together
//! are capped at that too. A unit takes its base's share of each push and of the cap
//! (`UnitBaseDef::separation_strength`): a HoverCraft all of it, a Glider a third. That share is a frame's at the
//! design's 16 frames a second (`core/scale.md > Units in the design docs`): a tick takes of each push the share with
//! which a pair closes as much of its gap a second (`share_a_tick`), and of the cap the share itself, the cap being a
//! speed already (`Air::separation_push_su`). The pushes are summed from where the
//! moves left the units, pair by pair in id order, and applied together, so that no unit's push depends on another's.
//! Nothing blocks: a push moves the unit whatever is there (air units collide with nothing). Two units on the very same
//! point part along the x axis, the lower id to the west. A Glider may be pushed past the map's edge, as it may fly
//! there (`super::glider`); any other air unit (a HoverCraft) stays on the map, its box held inside the edge
//! (`Map::clamp_box`), as its own move is (`super::step`). A push is no part of the unit's own move: its velocity and
//! momentum stay what its movement gave it, and a unit without a goal stays at rest, pushed.
//!
//! The pairs come from a spatial index: the movement's own grid ([`Layer`]), each air unit listed in the cell of its
//! centre, so that a unit looks only at the cells within the largest radius of it. Units spawned in this tick are
//! pushed against but not pushed, as they don't move in their spawn tick (`docs/movement.md > 4`).
//! So are the units that may not move: one in stasis (`crate::stasis`) and one in a Transport's delay
//! (`crate::transport`).
//!
//! An aircraft on an Airfield's slot, landing or down (`crate::landing::at`), is out of the separation: it is neither
//! pushed nor pushes, its slot holding it, so that one flying in to land beside it, or passing over the Airfield,
//! leaves it where it landed. One taking off is an air unit again, separated as any.

use std::collections::BTreeMap;

use glam::Vec2;

use super::space::Layer;
use crate::defs::{Domain, UnitDef};
use crate::ids::ObjectId;
use crate::map::Map;
use crate::math;
use crate::object::Object;
use crate::ruleset::rules;
use crate::units::TICKS_PER_SECOND;

/// An air unit with a SeparationRadius, as the moves left it.
#[derive(Copy, Clone, Debug)]
struct Flyer {
    id: ObjectId,
    pos: Vec2,
    /// Its SeparationRadius, space units.
    radius: f32,
    /// Its base's share of the cap on its pushes (`UnitBaseDef::separation_strength`).
    strength: f32,
    /// Its share of each push in a tick (`share_a_tick`).
    share: f32,
    /// It moves in this tick: it wasn't spawned in it.
    moves: bool,
}

/// The separation's scratch: rebuilt every tick, kept only for its allocations.
#[derive(Debug, Default)]
pub(crate) struct Scratch {
    flyers: Vec<Flyer>,
    layer: Layer,
    pushes: Vec<Vec2>,
    near: Vec<u32>,
}

/// The separation of phase 5d, after the moves (module docs). Units before `first_new` are pushed.
pub(super) fn separate(
    objects: &mut BTreeMap<ObjectId, Object>,
    first_new: ObjectId,
    map: &Map,
    scratch: &mut Scratch,
) {
    let tuning = &rules().tuning.air;
    let Scratch {
        flyers,
        layer,
        pushes,
        near,
    } = scratch;
    flyers.clear();
    for o in objects.values() {
        let Some(unit) = o.def().unit.as_ref().filter(|_| o.mover.is_some()) else {
            continue;
        };
        if crate::landing::of(o).is_some() {
            continue;
        }
        let base = unit.base_def();
        if let (Domain::Air, Some(radius), Some(strength)) =
            (unit.domain(), unit.separation_radius, base.separation_strength)
        {
            flyers.push(Flyer {
                id: o.id,
                pos: o.pos,
                radius,
                strength,
                share: share_a_tick(strength),
                // One that can't act, in stasis or in a Transport's delay, pushes the others, but isn't pushed
                // (module docs; `crate::acts::can_act`).
                moves: o.id < first_new && crate::acts::can_act(o),
            });
        }
    }
    if flyers.len() < 2 {
        return;
    }
    layer.reset(map.width(), map.height());
    let mut widest: f32 = 0.0;
    for (index, flyer) in flyers.iter().enumerate() {
        layer.insert(index as u32, flyer.pos, Vec2::ZERO, 0);
        widest = widest.max(flyer.radius);
    }
    pushes.clear();
    pushes.resize(flyers.len(), Vec2::ZERO);
    let reach = Vec2::splat(widest);
    for (i, a) in flyers.iter().enumerate() {
        // Each unit is listed in one cell: the later ones near it, once each, in id order.
        near.clear();
        layer.near(a.pos - reach, a.pos + reach, |j| {
            if j as usize > i {
                near.push(j);
            }
        });
        near.sort_unstable();
        for &j in near.iter() {
            let b = flyers[j as usize];
            let apart = a.radius.max(b.radius);
            let off = a.pos - b.pos;
            let distance_squared = off.length_squared();
            if distance_squared >= apart * apart {
                continue;
            }
            let distance = distance_squared.sqrt();
            let away = if distance > 0.0 { off / distance } else { Vec2::NEG_X };
            let lacks = (apart - distance) / 2.0;
            pushes[i] += away * (lacks * a.share).min(tuning.separation_push_su * a.strength);
            pushes[j as usize] -= away * (lacks * b.share).min(tuning.separation_push_su * b.strength);
        }
    }
    for (flyer, push) in flyers.iter().zip(pushes.iter()) {
        if !flyer.moves || *push == Vec2::ZERO {
            continue;
        }
        let Some(o) = objects.get_mut(&flyer.id) else {
            continue;
        };
        let push = push.clamp_length_max(tuning.separation_push_su * flyer.strength);
        let mut to = o.pos + push;
        if !(o.def().unit.as_ref()).is_some_and(UnitDef::glides) {
            to = map.clamp_box(to, o.def().half_extents().unwrap_or(Vec2::ZERO));
        }
        o.pos = to;
    }
}

/// A unit's share of each push in a tick, for its base's share `strength` of it in a frame at the design's 16 frames a
/// second (`core/scale.md > Units in the design docs`): `1 − (1 − strength)^(16 ÷ TICKS_PER_SECOND)`, so that a pair
/// of such units closes as much of its gap a second at any rate of ticks; a HoverCraft's whole push stays whole.
fn share_a_tick(strength: f32) -> f32 {
    1.0 - math::pow(1.0 - strength, 16.0 / TICKS_PER_SECOND as f32)
}

#[cfg(test)]
mod tests;
