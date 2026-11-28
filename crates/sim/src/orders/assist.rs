//! An Assist (`OrderKind::Assist`): a worker builds a site from outside, from its own spot beside the
//! footprint — `factions/cults/economy.md > Assist Construction Command` and
//! `factions/cults/economy.md > Cults Building Mechanics`.
//! Every Build of a group's becomes one as its site starts (`sim/builds/shared.rs`).
//!
//! The behaviour holds the worker's spot ([`SpotWork`]) and does nothing else: the order is carried out by the steps
//! around phase 5a, which read and write what a behaviour may not.
//! - **The spot and the walk** are the spots' step's, right after this phase (`crate::spot_work`, `Sim::step_spots`):
//!   it gives the worker its own spot beside the footprint, the first free one of the design's search
//!   (`factions/cults/economy.md > Cults Building Mechanics > Group construction rules`),
//!   on the builders' wall first, within reach; further out, where it waits and doesn't count,
//!   once that wall is full; and it sends the worker there, round the footprint.
//! - **The building** is the sites' step's (`sim/sites.rs`): in each tick the site gains one frame for each worker on
//!   an Assist of it that stands within reach of its footprint's edge, its walk over;
//!   and a worker keeps building when attacked, as a gatherer keeps gathering:
//!   an order holds the unit, and no auto-targeting takes it away.
//! - **The end**: the order completes as its site does (`Sim::complete_site`), and its queued orders go on from the
//!   next tick (a Shift chain's next Build); it ends with its site if the site goes, cancelled or destroyed (the
//!   removal path: the order names it), and the worker idles or takes its queued orders (`factions/cults/economy.md >
//!   Cults Building Mechanics > Group construction refunds`).
//!   Never complete by itself.

use super::state::Behaviour;
use super::state::SpotWork;
use super::steps::{OrderGate, Run, Steps};
use super::world::{Unit, World};
use super::{Order, kinds};
use crate::ids::ObjectId;
use crate::sim::Reject;

/// An Assist starts (`orders::start`): the worker stands until the spots' step sends it to its spot (module docs).
pub(super) fn begin() -> SpotWork {
    SpotWork::default()
}

/// One tick of an Assist: nothing for the behaviour to do (module docs). Never complete.
pub(super) fn run(_state: &mut SpotWork) -> bool {
    false
}

/// `factions/cults/economy.md > Assist Construction Command` (`crate::spot_work`): the workers that assist the site
/// take it, the others ignore it. To its own spot beside the site, which the spots' step gives it; the site's
/// completion or removal ends the order.
impl Steps for kinds::Assist {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, site: ObjectId) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_assist(gate.player, units, site)
    }

    fn start(&self, _order: &Order, _site: ObjectId, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Assist(begin())
    }

    fn run(&self, _order: &mut Order, _site: ObjectId, state: &mut Behaviour, _cx: &mut Run) -> bool {
        let Behaviour::Assist(state) = state else {
            return true;
        };
        run(state)
    }
}
