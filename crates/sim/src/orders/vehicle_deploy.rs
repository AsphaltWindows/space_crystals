//! The vehicle deploy order's behaviour (`OrderKind::VehicleDeploy`; `factions/gdo/units/artillery_rig.md > Modes`).
//! The model is `crate::vehicle_deploy`'s.
//!
//! - **It stops**: the order's start stops the unit, as every order's but a Move to a point does (`super::run::start`),
//!   and disengages what it attacked. Its state counts the frames of its type's deploy ([`begin`]), which the step
//!   right before phase 5a takes one on each tick and completes (`Sim::step_vehicle_deploys`): behaviours change no
//!   kind, so the order never completes by itself ([`run`]).
//! - **It stands, and attacks nothing**, for every tick of its deploy: nothing gives it a goal, and it can't attack now
//!   (`super::world::Unit::may_attack`), so its turret drops what it locked and picks nothing (`super::turret`), and
//!   phase 5e starts no attack sequence for it. It never yields.
//! - **The targeted form** (`OrderKind::VehicleDeployAt`): first the walk to its site, a worker build's
//!   (`super::build`), whose end the arrivals' step right after phase 5a takes (`Sim::step_deployments`): the deploy
//!   starts there, its state then a deploy's, or the order fails. From there on it runs as the deploy in place, its
//!   step turning the unit to the site's facing before its first frame (`crate::vehicle_deploy::step`).

use super::state::Behaviour;
use super::steps::{OrderGate, Run, Steps};
use super::world::Unit;
use super::world::World;
use super::{Order, kinds};
use crate::defs::ObjectKind;
use crate::ids::ObjectId;
use crate::scenario::BuildingOrientation;
use crate::sim::Reject;
use crate::units::TilePos;

/// A deploy begins (module docs): none of its type's frames done yet (`crate::vehicle_deploy::begin`). The unit can't
/// attack from its first tick on.
pub(super) fn begin(unit: &mut Unit) -> Behaviour {
    unit.may_attack = false;
    Behaviour::VehicleDeploy(crate::vehicle_deploy::begin(unit.kind))
}

/// One tick of a deploy (module docs): the unit stands, unable to attack; never complete, since its step completes it.
pub(super) fn run(unit: &mut Unit) -> bool {
    unit.may_attack = false;
    false
}

/// `factions/gdo/units/artillery_rig.md > Modes`: the units whose type deploys into the type it names take it, the
/// others ignore it (`Sim::takers`). It stands while it deploys, its frames none done; the step right before phase 5a
/// completes it, ending the order.
impl Steps for kinds::VehicleDeploy {
    /// A Burrow or a Surface is checked where it leaves the unit (`crate::underground`, Burrow's and Surface's checks):
    /// at the gate when given without Shift.
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, into: ObjectKind) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_digs(units, into, gate.queue)
    }

    fn start(&self, _order: &Order, _into: ObjectKind, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        begin(unit)
    }

    fn run(&self, _order: &mut Order, _into: ObjectKind, state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::VehicleDeploy(_) = state else {
            return true;
        };
        run(cx.unit)
    }
}

/// `systems/mechanics/modes.md > Archetype: Deploy (an order)`, the targeted form: one unit whose type deploys into
/// the structure at a site takes it, if the site is allowed as far as its owner knows (`Sim::check_deploy_at`). It
/// walks to the site's centre (`super::build`); once the arrivals' step has started its deploy, it stands as the
/// deploy in place does.
impl Steps for kinds::VehicleDeployAt {
    fn check(
        &self,
        gate: &OrderGate,
        units: Vec<ObjectId>,
        site: (ObjectKind, TilePos, BuildingOrientation),
    ) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_deploy_at(units, site, gate.queue)
    }

    fn start(
        &self,
        _order: &Order,
        (into, origin, orientation): (ObjectKind, TilePos, BuildingOrientation),
        unit: &mut Unit,
        world: &World,
    ) -> Behaviour {
        unit.mover.stop();
        let site = crate::vehicle_deploy::site(into, origin, orientation);
        Behaviour::Deploy(super::build::begin(&site, unit, world.tick))
    }

    fn run(
        &self,
        _order: &mut Order,
        (into, origin, orientation): (ObjectKind, TilePos, BuildingOrientation),
        state: &mut Behaviour,
        cx: &mut Run,
    ) -> bool {
        match state {
            Behaviour::Deploy(walk) => {
                let site = crate::vehicle_deploy::site(into, origin, orientation);
                super::build::run(&site, walk, cx.unit)
            }
            Behaviour::VehicleDeploy(_) => run(cx.unit),
            _ => true,
        }
    }
}
