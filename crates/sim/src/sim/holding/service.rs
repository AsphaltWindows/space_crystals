//! The Hangar carriers' service aboard in a game (`crate::service_aboard`; `systems/mechanics/carrying.md > Hangar
//! carrier`): its step, in the economy phase after the repairs ([`Sim::step_service_aboard`]); the Overcharge on
//! leaving is `Sim::leave_hangar`'s (`sim/holding/hangar.rs`).

use crate::augmentation::Research;
use crate::hp_restoration::regeneration::{self, Rate};
use crate::ids::ObjectId;
use crate::network::Place;
use crate::service_aboard;
use crate::sim::Sim;

impl Sim {
    /// One tick of every Hangar carrier's service aboard (`crate::service_aboard`): each carrier on the map that gives
    /// one and isn't held (`crate::acts::held`), in id order, repairs one passenger and charges one, both picked on
    /// its passengers as the tick finds them.
    pub(in crate::sim) fn step_service_aboard(&mut self) {
        let mut carriers: Vec<ObjectId> = (self.held.values())
            .filter_map(|held| match held.place {
                Place::Carrier(carrier) => Some(carrier),
                Place::Network | Place::Site(_) | Place::Building(_) => None,
            })
            .collect();
        if carriers.is_empty() {
            return;
        }
        carriers.sort_unstable();
        carriers.dedup();
        let research = Research::new(&self.players);
        for carrier in carriers {
            let Some(def) = (self.objects.get(&carrier))
                .filter(|o| !crate::acts::held(o))
                .and_then(|o| service_aboard::def_of(o.kind))
            else {
                continue;
            };
            let aboard = self.passengers(carrier);
            let (repairs, charges) = (
                service_aboard::repairs(&aboard, research),
                service_aboard::charges(&aboard, research),
            );
            if let Some(held) = repairs.and_then(|id| self.held.get_mut(&id)) {
                regeneration::regenerate(&mut held.object, Rate::Flat(def.repair_per_second), research);
            }
            if let Some(held) = charges.and_then(|id| self.held.get_mut(&id)) {
                held.charge = held.charge.step(def.charge_frames);
            }
        }
    }
}

#[cfg(test)]
mod tests;
