//! A Hangar carrier's passengers leaving it (`systems/mechanics/carrying.md > Hangar carrier`, `crate::carry`; the
//! Colonists Carrier, `factions/colonists/units/carrier.md`).
//!
//! - **Thrown out** (`factions/colonists/units/carrier.md > Destroyed`): a Hangar carrier whose passengers survive
//!   (`carry::passengers_survive`) doesn't take them along as it is destroyed (`Sim::remove_objects`): they are read
//!   as it is before it goes ([`Sim::throw_outs`]) and put back on the map where it was once it has gone, in the same
//!   call ([`Sim::throw_out`]), longest aboard first, each idle, facing as it did, with a `SimEvent::ThrownOut`. They
//!   come out inside its shape, evenly round a circle half as wide as it, from straight ahead of it ([`spots`]), and
//!   the air layer parts them as it parts any air units that overlap (`movement::air`), so they spread as air units
//!   do. Not all on its centre: the air layer parts units on one point along one axis only, and passengers with the
//!   same facing and speed would then stay together in twos and threes. A carrier held off the map as it leaves the
//!   game (`Sim::remove_held`) has nowhere to throw them, and they go with it.
//! - **One way out** ([`Sim::leave_hangar`]): every passenger that leaves a Hangar carrier, thrown out or launched,
//!   comes back onto the map through it.

use glam::Vec2;

use crate::carry;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::math;
use crate::object::Object;
use crate::sim::Sim;

/// The passengers of one Hangar carrier that is about to be destroyed ([`Sim::throw_outs`]), and where it was.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::sim) struct ThrowOut {
    carrier: ObjectId,
    facing: f32,
    /// Its passengers, longest aboard first (`Sim::passengers`), each with where it comes out ([`spots`]).
    units: Vec<(ObjectId, Vec2)>,
}

impl ThrowOut {
    /// Whether `unit` is among the passengers it throws out.
    pub(in crate::sim) fn holds(&self, unit: ObjectId) -> bool {
        self.units.iter().any(|&(held, _)| held == unit)
    }
}

/// Where `count` passengers thrown out of `carrier` come out (module docs): one on its centre; more evenly round a
/// circle whose radius is a quarter of its shape's smaller extent, the first straight ahead of it.
pub(super) fn spots(carrier: &Object, count: usize) -> Vec<Vec2> {
    if count < 2 {
        return vec![carrier.pos; count];
    }
    let radius = carrier
        .def()
        .half_extents()
        .map_or(0.0, |half| half.min_element() / 2.0);
    (0..count)
        .map(|k| {
            let angle = carrier.facing + std::f32::consts::TAU * k as f32 / count as f32;
            carrier.pos + math::facing_vector(angle) * radius
        })
        .collect()
}

impl Sim {
    /// The passengers of the Hangar carriers among `gone` whose passengers survive (module docs), as the carriers are
    /// before they go, in id order of the carriers.
    pub(in crate::sim) fn throw_outs(&self, gone: &[ObjectId]) -> Vec<ThrowOut> {
        if self.held.is_empty() {
            return Vec::new();
        }
        (gone.iter().filter_map(|id| self.objects.get(id)))
            .filter(|o| carry::def_of(o).is_some_and(carry::passengers_survive))
            .map(|o| {
                let units: Vec<ObjectId> = self.passengers(o.id).into_iter().map(|held| held.object.id).collect();
                let spots = spots(o, units.len());
                ThrowOut {
                    carrier: o.id,
                    facing: o.facing,
                    units: units.into_iter().zip(spots).collect(),
                }
            })
            .filter(|throw_out| !throw_out.units.is_empty())
            .collect()
    }

    /// The passengers of `throw_outs` come back onto the map where their carriers were (module docs), each with a
    /// `SimEvent::ThrownOut`.
    pub(in crate::sim) fn throw_out(&mut self, throw_outs: &[ThrowOut]) {
        for throw_out in throw_outs {
            for &(unit, at) in &throw_out.units {
                if self.leave_hangar(unit, at, math::facing_vector(throw_out.facing)) {
                    self.events.push(SimEvent::ThrownOut {
                        unit,
                        carrier: throw_out.carrier,
                    });
                }
            }
        }
    }

    /// Passenger `unit` leaves its Hangar carrier (module docs), back on the map at `pos`, facing along `facing`, idle
    /// (`Sim::put_on_map`). Returns whether there was such a held unit. What a passenger gains as it leaves the
    /// carrier belongs here, for every way out (`factions/colonists/units/carrier.md > Service aboard`: the
    /// Overcharge of a Charged Talon, not built).
    pub(in crate::sim) fn leave_hangar(&mut self, unit: ObjectId, pos: Vec2, facing: Vec2) -> bool {
        self.put_on_map(unit, pos, facing)
    }
}
