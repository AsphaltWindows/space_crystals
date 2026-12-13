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
//! - **One way out** ([`Sim::leave`]; [`Sim::leave_hangar`] for a carrier on the map): every passenger that leaves a
//!   Hangar carrier, thrown out or launched, comes back onto the map through it, a Charged one Overcharged
//!   (`crate::service_aboard`).

use glam::Vec2;

use crate::carry;
use crate::defs::ObjectKind;
use crate::events::SimEvent;
use crate::ids::ObjectId;
use crate::math;
use crate::network::Place;
use crate::object::Object;
use crate::service_aboard;
use crate::sim::Sim;

/// The passengers of one Hangar carrier that is about to be destroyed ([`Sim::throw_outs`]), and where it was.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::sim) struct ThrowOut {
    carrier: ObjectId,
    /// Its type, which says what its passengers gain as they leave ([`Sim::leave`]).
    kind: ObjectKind,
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
                    kind: o.kind,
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
                if self.leave(unit, throw_out.kind, at, math::facing_vector(throw_out.facing)) {
                    self.events.push(SimEvent::ThrownOut {
                        unit,
                        carrier: throw_out.carrier,
                    });
                }
            }
        }
    }

    /// Passenger `unit` leaves its Hangar carrier (module docs), back on the map at `pos`, facing along `facing`, idle
    /// (`Sim::put_on_map`), with what it gains as it leaves ([`Sim::leave`]). Returns whether there was such a held
    /// unit, its carrier on the map.
    pub(in crate::sim) fn leave_hangar(&mut self, unit: ObjectId, pos: Vec2, facing: Vec2) -> bool {
        let carrier = (self.held.get(&unit)).and_then(|held| match held.place {
            Place::Carrier(carrier) => self.objects.get(&carrier),
            Place::Network | Place::Site(_) | Place::Building(_) => None,
        });
        let Some(kind) = carrier.map(|o| o.kind) else {
            return false;
        };
        self.leave(unit, kind, pos, facing)
    }

    /// Passenger `unit` leaves its Hangar carrier, of type `kind`, which may have gone (module docs): back on the map
    /// at `pos`, facing along `facing`, idle (`Sim::put_on_map`), Overcharged from this tick if it was Charged
    /// (`crate::service_aboard`). What a passenger gains as it leaves belongs here, for every way out. Returns whether
    /// there was such a held unit.
    fn leave(&mut self, unit: ObjectId, kind: ObjectKind, pos: Vec2, facing: Vec2) -> bool {
        let charged = self.held.get(&unit).is_some_and(|held| held.charge.is_charged());
        if !self.put_on_map(unit, pos, facing) {
            return false;
        }
        let overcharge = service_aboard::def_of(kind).and_then(service_aboard::overcharge);
        if let Some((amount, time)) = overcharge.filter(|_| charged) {
            self.overcharge(unit, amount, time);
        }
        true
    }
}
