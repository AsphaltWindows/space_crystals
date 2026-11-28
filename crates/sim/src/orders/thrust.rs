//! The Thrust's steps (`factions/syndicate/units/prism.md > Movement`): its burst is on top of the unit's drift, its
//! own move none (`crate::thrust`).

use super::state::Behaviour;
use super::steps::{OrderGate, Run, Steps};
use super::world::{Unit, World};
use super::{Order, kinds};
use crate::ids::ObjectId;
use crate::sim::Reject;
use glam::Vec2;

/// The units that thrust, with a charge left unclaimed, take it if they don't stand on its point; the others ignore it.
/// Its charge not yet spent: it spends it in its first tick, and the order ends with the burst, or at once at a point
/// it stands on (`crate::thrust::run`).
impl Steps for kinds::Thrust {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, at: Vec2) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_thrust(units, at)
    }

    fn start(&self, _order: &Order, _at: Vec2, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Thrust { fired: false }
    }

    fn run(&self, _order: &mut Order, at: Vec2, state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::Thrust { fired } = state else {
            return true;
        };
        crate::thrust::run(
            cx.unit.thrust.as_deref_mut(),
            cx.unit.kind,
            cx.unit.pos,
            cx.unit.facing,
            at,
            fired,
        )
    }
}
