//! The Relay order's behaviour (`OrderKind::Relay`, `crate::relay`):
//! `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`: the Batteries are **locked in** and
//! do nothing else. The unit stands and engages nothing, its weapon held (`orders::run::update`), until another
//! order replaces this one or its chain breaks, which the relay step right before phase 5e sees to, ending the order
//! (`crate::relay::step`).

use super::state::Behaviour;
use super::steps::{OrderGate, Run, Steps};
use super::world::Unit;
use super::{Order, kinds};
use crate::ids::ObjectId;
use crate::sim::Reject;

/// One tick of a relaying unit: it engages nothing, and the order never completes by itself.
pub(super) fn run(unit: &mut Unit) -> bool {
    unit.engage(None);
    false
}

/// `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)` (`crate::relay`): the units that relay
/// take it, the others ignore it, if the Prism is reachable from every one of them. It stands, locked in, in the plain
/// state, until its chain breaks or another order replaces it.
impl Steps for kinds::Relay {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, prism: ObjectId) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_relay(gate.player, units, prism)
    }

    fn run(&self, _order: &mut Order, _prism: ObjectId, _state: &mut Behaviour, cx: &mut Run) -> bool {
        run(cx.unit)
    }
}
