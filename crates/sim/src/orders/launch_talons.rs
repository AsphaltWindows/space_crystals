//! The Launch Talons order's behaviour (`OrderKind::LaunchTalons`; `factions/colonists/units/carrier.md > Launch
//! Talons`, `systems/mechanics/carrying.md > Hangar carrier`).
//!
//! - **It stands**: the order's start stops the carrier, which stays where it is while it launches.
//! - **The stream** is a step of the economy phase beside the Drops (`Sim::step_launch_talons`), since behaviours bring
//!   no object onto the map: so the behaviour itself never completes, and the step ends it.
//! - **Its target** is judged by the step, not by the removal path (`Order::outlives_target`), so that a queued
//!   Launch Talons whose object is gone is dropped with the refusal feedback as it comes up
//!   (`systems/mechanics/energy_and_effects.md > Queueing`), and one aimed at an object that isn't an enemy goes on to
//!   where that object was.

use super::state::{Behaviour, LaunchStream};
use super::steps::{OrderGate, Run, Steps};
use super::world::{Unit, World};
use super::{Order, Target, kinds};
use crate::ids::ObjectId;
use crate::sim::Reject;

/// `factions/colonists/units/carrier.md > Launch Talons`: the Hangar carriers with a passenger aboard take it, the
/// others ignore it (`Sim::check_launch_talons`). It stands, its stream not looked at yet.
impl Steps for kinds::LaunchTalons {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, target: Target) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_launch_talons(gate.player, units, target)
    }

    fn start(&self, _order: &Order, _target: Target, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::LaunchTalons(LaunchStream::default())
    }

    /// Never complete: the economy phase's step ends it (module docs).
    fn run(&self, _order: &mut Order, _target: Target, _state: &mut Behaviour, _cx: &mut Run) -> bool {
        false
    }
}
