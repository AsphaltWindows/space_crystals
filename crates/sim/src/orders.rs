//! The `Orders` capability: a unit's command queue and the behaviour of its current order —
//! `systems/controls/commands.md > Unit Command`, `systems/controls/behaviors.md`, `docs/movement.md > 3`,
//! `docs/movement.md > 4`.
//!
//! A player's `Command::Order` (phase 4) only writes queues ([`Orders::give`]) and decides where each unit of a
//! group goes ([`destinations`], the magic box); it never moves anything. Phase 5a ([`update`]) completes orders,
//! starts the next one and runs the behaviours, which write `Mover::goal` and read `Mover::status`.
//!
//! **Behaviours**, each one tick at a time, on the snapshot of the game that [`world`] takes when the phase
//! begins:
//! - [`engage`]: AttackingObject (the approach, the chase and its ends), idle auto-targeting with its leash, and
//!   Hold Position;
//! - [`travel`]: MovingToObject (Follow for a unit), AttackMovingToLocation and Patrolling;
//! - Move to a point, and Stop, need only the mover's status;
//! - [`gather`]: a worker's job, the Gather and Drop Off orders of `factions/colonists/units/drone.md`;
//! - [`build`]: a worker's walk to the site of what it builds, a Drone's Beacon (`crate::deploy`) or an Agent's Tunnel
//!   (`crate::construction::site`), or a Recruit's walk to its own spot beside a group's site;
//! - [`assist`]: a Recruit building a site from outside, from its own spot beside it (`crate::spot_work`);
//! - [`repair`]: a repairer at a damaged own building, from its own spot beside it, or with a damaged own vehicle,
//!   which it follows (`crate::hp_restoration::repair`);
//! - [`enter`]: a unit's walk into the entry path of the structure being entered, a Tunnel or a building that holds
//!   units (`crate::network`, `crate::holding`), or up to the carrier it boards (`crate::carry`);
//! - [`attack_ground`]: AttackingLocation, an Attack Ground's walk into range and its shots, until another order
//!   replaces it;
//! - [`shroud`]: a Disciple channelling Shroud where it stands, its energy drained each tick; the
//!   phase lists the units that channel as it ends, for their clouds (`crate::shroud`);
//! - [`target_lock`]: a Rocketman locking onto its target and firing at it where it stands, until the lock breaks
//!   (the lock itself is phase 5e's, `crate::combat::target_lock`);
//! - [`launch`]: a Drone Operator stopping to launch its drone, which the step right after the phase does
//!   (`crate::tether`);
//! - [`air_base`]: an aircraft flying to its Airfield, a new one it was reassigned to or the one it returns to
//!   (`crate::aircraft`);
//! - [`vehicle_deploy`]: a vehicle standing while it deploys into its pair's other type, which the step right before
//!   the phase counts and completes (`crate::vehicle_deploy`);
//! - [`unload`]: a carrier stopping to unload its passengers, which a step of the economy phase does once it is at
//!   rest (`crate::carry`);
//! - [`supply_run`]: a Supply Chopper flying to a station's or a tower's spot, which the step right after the phase
//!   lands it on (`crate::supply_run`).
//!
//! What a unit does by default against a target, a right-click's and a rally point's order, is [`resolution`]'s.
//!
//! Their working state ([`state`], the design's BaseBehaviorState) is part of the order, or of the unit while it
//! has none ([`Orders::auto`]).

mod aim;
mod air_base;
pub(crate) mod anchor;
#[expect(dead_code, reason = "no behaviour calls the planner yet")]
mod approach;
mod assist;
mod attack_ground;
pub mod build;
pub(crate) mod cast_on;
pub(crate) mod cast_self;
pub(crate) mod cast_toward;
pub(crate) mod destinations;
mod engage;
mod enter;
pub(crate) mod gather;
mod hash;
pub(crate) mod launch;
mod launch_talons;
pub(crate) mod lay_mine;
pub(crate) mod mirage;
pub(crate) mod reach;
mod registry;
mod relay;
mod repair;
pub mod resolution;
mod run;
pub(crate) mod shroud;
pub mod state;
mod steps;
pub(crate) mod suicide_charge;
mod supply_run;
mod target_lock;
pub(crate) mod throw_grenade;
mod thrust;
mod travel;
mod turret;
pub(crate) mod unload;
pub(crate) mod vehicle_deploy;
pub(crate) mod world;

use std::collections::VecDeque;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::ids::ObjectId;
use crate::units::Tick;

pub use reach::{JUDGE_PATHS_PER_TICK, MAX_REJECTED, ReachCounters};
pub(crate) use registry::kinds;
pub use registry::{EndsAt, OrderKind, OrderSpec, Payload};
pub(crate) use run::update;
pub use state::{Auto, Behaviour, LaunchStream};
pub(crate) use steps::OrderGate;

/// `docs/movement.md > 2`, G13: orders waiting in one unit's queue, besides the current one. A technical cap: an
/// order queued beyond it is dropped for that unit.
pub const MAX_QUEUED_ORDERS: usize = 32;

/// Units one order command may name, duplicates included. Technical: selections have no size limit
/// (`systems/controls/selection.md`), so this only bounds the work of one command.
pub const MAX_ORDER_UNITS: usize = 1024;

/// The units of one order command share it (`docs/movement.md > 3`). Allocated from `Sim::next_group`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct OrderGroup(pub u32);

/// What a move order goes to (`systems/controls/commands.md > Move`: a location or an object).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Target {
    /// A point, space units: where the player clicked.
    Point(Vec2),
    Object(ObjectId),
}

/// One unit's order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Order {
    pub kind: OrderKind,
    pub group: OrderGroup,
    /// For a location order (Move to a point, AttackMove, Patrol, Reverse) given to a group: this unit's own
    /// destination, its place in the group's shape (`systems/controls/commands.md > Group Destinations (Magic Box)`,
    /// [`destinations`]). `None` means the clicked point itself: a single unit, or a click inside the group's box.
    pub slot: Option<Vec2>,
}

impl Order {
    /// The point a location order sends this unit to: its own destination, else the clicked point.
    pub fn destination(&self) -> Option<Vec2> {
        (self.kind.point().filter(|_| self.kind.spec().to_point)).map(|click| self.slot.unwrap_or(click))
    }

    /// The object the order names, if any.
    pub fn target(&self) -> Option<ObjectId> {
        self.kind.target()
    }

    /// The one rule for an order that names an object no longer in the game: whether this order goes on naming its
    /// target ([`Order::target`]) once the target has left the game. `state` is its behaviour's if it is the current
    /// order; `remembered`, whether its holder's owner remembers the target out of its sight
    /// (`PlayerVision::remembered_record`). The removal path (`Sim::remove_objects`), the end of the tick
    /// (`Sim::follow_targets`) and `testing::dangling_references` all go by it; every other reference to an object that
    /// is gone goes with the object.
    /// - **Remembered** (`core/vision.md > Explored > Targeting remembered objects`): an Attack, a Move to an object
    ///   and a Gather go by what their holder's owner knows of the target (`world::World::known`): to its last-known
    ///   position, as if it stood, until the owner sees its place. Then each ends as for a vanished target.
    /// - **A Gather on its way to a spot** (`state::Gather::spot`: where its patch is or was, as its owner last knew
    ///   it): it goes on there and looks round, whatever its owner knows now. That is how a Gather ends for a vanished
    ///   target, a patch that ran out or one seen gone.
    /// - **A targeted unit cast** (`OrderKind::CastOn`; `systems/mechanics/energy_and_effects.md > Queueing`): its target
    ///   is judged when its turn comes, and the step is dropped then with the refusal feedback (`orders::cast_on`).
    /// - **A Launch Talons** (`OrderKind::LaunchTalons`): its step judges its target (`orders::launch_talons`).
    pub fn outlives_target(&self, state: Option<&Behaviour>, remembered: bool) -> bool {
        let to_spot = matches!(state, Some(Behaviour::Gather(gather)) if gather.spot.is_some());
        let by_knowledge = self.kind.spec().by_knowledge && self.target().is_some();
        // A targeted unit cast is judged when its turn comes, and dropped then with its feedback (`orders::cast_on`).
        let cast = matches!(self.kind, OrderKind::CastOn { .. });
        // A Launch Talons's target is judged by its step (`orders::launch_talons`).
        let launch = matches!(self.kind, OrderKind::LaunchTalons(_));
        to_spot || cast || launch || (remembered && by_knowledge)
    }
}

/// The order a unit is carrying out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveOrder {
    pub order: Order,
    /// The tick it started.
    pub since: Tick,
    /// What its behaviour keeps from tick to tick (`systems/controls/behaviors.md > BaseBehaviorState`).
    pub state: Behaviour,
}

/// A unit's orders (`systems/controls/commands.md > Unit Command`): the current one, and the queue of those
/// that start, in order, when it completes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Orders {
    /// At most [`MAX_QUEUED_ORDERS`].
    pub queue: VecDeque<Order>,
    pub current: Option<ActiveOrder>,
    /// `systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle`: what the unit does on its own
    /// while it has no order. Every order that starts resets it.
    pub auto: Auto,
}

impl Orders {
    /// `systems/controls/commands.md > Unit Command`: with Shift (`queue`) the order is appended to the queue;
    /// without, it replaces the whole queue and the current order. Returns `false` if the queue was full and the
    /// order was dropped. The new order starts in phase 5a. But for a vehicle deploy under way
    /// ([`Orders::deploying`]), which it can't replace (`factions/gdo/units/artillery_rig.md > Modes`): the
    /// order goes behind it, and replaces the queue, the order held before it and those queued after that included
    /// (the last order given without Shift is held), or with Shift joins the queue.
    pub fn give(&mut self, order: Order, queue: bool) -> bool {
        if !queue {
            self.queue.clear();
            if !self.deploying() {
                self.current = None;
            }
        }
        if self.queue.len() >= MAX_QUEUED_ORDERS {
            return false;
        }
        self.queue.push_back(order);
        true
    }

    /// Whether its current order is a vehicle deploy under way (`crate::vehicle_deploy`): one that has started,
    /// its frames counted by its behaviour's state. A deploy queued behind other orders hasn't.
    pub fn deploying(&self) -> bool {
        (self.current.as_ref()).is_some_and(|active| {
            matches!(
                (active.order.kind, &active.state),
                (
                    OrderKind::VehicleDeploy { .. } | OrderKind::VehicleDeployAt { .. },
                    Behaviour::VehicleDeploy(_)
                )
            )
        })
    }

    /// Whether the unit has no order at all. It may still be fighting or returning by itself ([`Orders::auto`]).
    pub fn is_idle(&self) -> bool {
        self.current.is_none() && self.queue.is_empty()
    }

    /// The objects the behaviours' state refers to, besides the targets the orders themselves name: the enemies a
    /// unit engaged by itself.
    pub fn behaviour_targets(&self) -> Vec<ObjectId> {
        let mut ids = self.auto.targets();
        if let Some(active) = &self.current {
            ids.extend(active.state.targets());
        }
        ids
    }

    /// The removal path (`Sim::remove_objects`): the behaviours' state drops every reference to an object for which
    /// `is_gone` holds. Orders that name one are the removal path's own business.
    pub(crate) fn forget(&mut self, is_gone: &impl Fn(ObjectId) -> bool) {
        self.auto.forget(is_gone);
        if let Some(active) = &mut self.current {
            active.state.forget(is_gone);
        }
    }
}

#[cfg(test)]
mod tests;

impl crate::object::Object {
    /// Whether a process under way holds the unit's orders: an order given meanwhile waits for the process's end, then
    /// carries on (`systems/mechanics/aircraft_landing.md > Runway`; `factions/gdo/units/artillery_rig.md > Modes`;
    /// `factions/syndicate/units/prism.md > Placeholder stats`). The
    /// processes: a vehicle deploy, its current order ([`Orders::deploying`]: an order given goes behind it,
    /// [`Orders::give`]); a launch out of an air door (`Mover::launching`: its orders don't run, `orders::run`); and a
    /// take-off run along a runway (`Mover::takeoff`: its orders run, but it flies straight on, `movement::glider`).
    /// And a fall (`crate::paradrop`) and a Transport's delay (`crate::transport`): its orders don't run
    /// (`orders::run`) until it lands, or arrives. And a stasis (`crate::stasis`) and a Disable (`crate::disable`):
    /// its orders don't run until it ends. Those four are what keeps a unit from acting (`crate::acts::can_act`).
    pub fn holds_orders(&self) -> bool {
        let deploys = self.orders.as_ref().is_some_and(Orders::deploying);
        let still = !crate::acts::can_act(self);
        deploys || still || self.mover.as_ref().is_some_and(crate::mover::Mover::holds_orders)
    }
}
