//! An order kind's steps: its check at the gate, its start and its run ([`Steps`]). The registry's macro dispatches
//! each kind to its type's ([`super::kinds`], `docs/architecture/behaviours.md > Adding an order kind`); a step a kind
//! leaves out is the default here.

use glam::Vec2;

use super::reach::Reach;
use super::state::{Auto, Behaviour};
use super::world::{Unit, World};
use super::{Order, OrderKind, gather};
use crate::ids::{ObjectId, PlayerId};
use crate::mover::MoveGoal;
use crate::nav::PathGroup;
use crate::sim::{Reject, Sim};

/// An order kind's type ([`super::kinds`]), with its row's payload: its one field's type, its fields' as a tuple, or
/// `()`. The registry implements it.
pub(crate) trait Kind {
    /// The row's payload.
    type Payload;
}

/// What a kind's check reads at the gate: the order, as `Sim::check_order` has it once its point is on the map.
pub(crate) struct OrderGate<'a> {
    pub sim: &'a Sim,
    pub player: PlayerId,
    pub kind: OrderKind,
    pub queue: bool,
}

/// What a kind's run reads and writes in phase 5a, beside its order and its state (`run::update`).
pub(crate) struct Run<'r, 'u, 'w> {
    pub auto: &'r mut Auto,
    pub unit: &'r mut Unit<'u>,
    pub world: &'r World<'w>,
    pub claims: &'r mut gather::Claims,
    pub reach: &'r mut Reach,
    /// The order started in this tick.
    pub first: bool,
}

/// An order kind's own steps, each with its payload. A kind that leaves one out takes its default.
pub(crate) trait Steps: Kind {
    /// The gate's check of the kind, between the shared filters (`Sim::check_order`): the units of `units` that take
    /// it, or why none does. By default, all of them.
    fn check(&self, _gate: &OrderGate, units: Vec<ObjectId>, _payload: Self::Payload) -> Result<Vec<ObjectId>, Reject> {
        Ok(units)
    }

    /// Its behaviour begins, after the engagement and Target Lock rules every start applies (`run::start`): its goal
    /// and its first state. By default the unit stands, in the plain state.
    fn start(&self, _order: &Order, _payload: Self::Payload, unit: &mut Unit, _world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Plain
    }

    /// One tick of its behaviour: whether it is complete. A state that isn't the kind's (a save edited by hand) ends
    /// it, and so does the default.
    fn run(&self, _order: &mut Order, _payload: Self::Payload, _state: &mut Behaviour, _cx: &mut Run) -> bool {
        true
    }
}

/// The path group of `order`: its order group, anchored on the clicked point `click`, which the group's
/// destinations surround (`docs/movement.md > 5.5`).
pub(super) fn path_group(order: &Order, click: Vec2) -> PathGroup {
    PathGroup {
        id: order.group.0,
        anchor: click,
    }
}

/// A start that heads for `at`, as its own group's point, or stands without it: in the plain state either way.
pub(super) fn head_for(order: &Order, at: Option<Vec2>, unit: &mut Unit, world: &World) -> Behaviour {
    match at {
        Some(at) => unit
            .mover
            .go_to(MoveGoal::Point(at), Some(path_group(order, at)), world.tick),
        None => unit.mover.stop(),
    }
    Behaviour::Plain
}
