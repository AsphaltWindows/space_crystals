//! A worker's job (`factions/colonists/units/drone.md > Gathering`, `factions/colonists/units/drone.md > Patch
//! Occupancy (one Drone per patch)`, `factions/colonists/units/drone.md > Assigned Drop-off`,
//! `systems/mechanics/gathering.md`). The commands and behaviours docs define no Gather or Drop Off, so the Drone's own
//! sections are the spec.
//!
//! **One job for every worker type** (`factions/syndicate/units/agent.md > Gathering > Gathering rules`). The
//! differences are data: the worker's `WorkerDef` (its loads, `shares_patches`, `drop_off`, `pass_through`) and its
//! drop-off's rule (`defs::DropOff`: anywhere at an Egress Node, at the crystal hatch of a Tunnel,
//! `economy::drop_off`). The text below says "Drone" where the Drone's sections apply; it holds for the Agent but for:
//! - **patches are shared**: an Agent neither occupies a patch nor takes one for occupied (`search::taken`), so it
//!   mines on arrival, and waits only short of a patch it can't get to;
//! - **which Tunnel**: chosen at every return; a Gather begins without an AssignedDropOff ([`begin`]) and each return
//!   takes the nearest as it starts (`DropOffChoice::EachReturn(Nearest::StraightLine)`, `deliver::nearest_drop_off`),
//!   by its crystal hatch whatever the load;
//! - **the hatch** (`deliver::at_hatch`, phase AtHatch): DropOffReach is measured to the 1-square hatch, which takes
//!   one Agent at a time; those within reach wait in the order they came. One that isn't within reach doesn't wait: its
//!   leg presses on (`legs::return_leg`).
//!
//! **Recruits** (`factions/cults/units/recruit.md > Gathering`, `factions/cults/structures/storage.md`) are data on the
//! same job: they share patches as Agents do, deliver anywhere at a Storage, and keep normal collision. Which Storage:
//! `deliver::nearest_to_worker`; with none, the Recruit idles holding its load.
//!
//! One behaviour runs both orders: `OrderKind::Gather(patch)` and `OrderKind::DropOff(node)`. Its phases
//! (`state::GatherPhase`):
//! - **ToPatch**: a leg to the order's patch. On arrival the worker claims the patch if it is free and starts Mining.
//!   At a patch it can't mine, occupied or out of reach, it looks round (below) and goes to another, or waits. A worker
//!   that carries a load goes to the patch all the same, and on arrival goes to deliver it.
//! - **Waiting**: at the patch it tried to mine, or as close as it got to a patch it can't reach. It looks round again
//!   every `Gathering::recheck_ticks`, all waiting workers in the same ticks: it goes to a patch that has freed up
//!   meanwhile, and one that couldn't get to its patch tries again. It never gives up for good.
//! - **Mining** and **DroppingOff**: the timed work, which the economy phase counts (`economy::gathering::step`).
//!   Mining that stops before its 32 frames are done collects nothing, and the patch frees at once: the frames are the
//!   order's state, and go with it.
//! - **ToDropOff**: a leg to its AssignedDropOff, read again every tick, so that Set Drop-off Location redirects a trip
//!   already in progress; for a Drop Off order, to the order's own drop-off. Without a drop-off as the return starts,
//!   the worker assigns the nearest of its owner's, and with none it idles holding its load.
//! - **Delivered**: the load is in the bank. A Gather goes back to its patch, the one where it last mined; the order
//!   follows the worker from patch to patch. A Drop Off order is complete; the gate never gives one to a worker without
//!   a load.
//!
//! **Occupancy**: a patch is taken while a worker of any player mines it (as phase 5a began, `World::patch_mined`),
//! once a worker with a lower id has claimed it in this tick ([`Claims`]), and, for every other worker, while a worker
//! waits at it within MiningReach (`World::waited_at`). The behaviours run in id order, so the first to see a patch
//! free claims it. Among the workers waiting at a patch, the one whose wait there began first takes it as it frees,
//! ties by id (`World::waited_before`); a worker that left the patch and came back waits afresh.
//! A worker on its way doesn't occupy anything, but one that sets off for a free patch it found claims
//! it for that tick, so that no other worker's look in the same tick sends it there too.
//!
//! **Looking round** (`search::search`): within the worker's search radius (`WorkerDef::search_radius`) around itself,
//! among the patches its owner knows that no plate covers, the nearest free one it can reach.
//!
//! **What the worker goes by**: its patch as its owner knows it, as every order on an object does (`site`).
//!
//! **A patch that is gone** (depleted, or under a plate) is treated like an occupied one. A worker that was there,
//! waiting or mining it, or carrying away the load that emptied it, looks round at once. One on its way keeps going to
//! where it was (`state::Gather::spot`), and one carrying a load back goes there after its drop-off, and looks round
//! there, the search radius centred on the field.
//!
//! **When a Gather ends** (`state::Gather::ending`): the worker delivers any load it carries first, then the order is
//! complete. Orders Shift-queued behind a Gather wait for that, a Deploy as much as any.
//!
//! **Arriving.** MiningReach and DropOffReach are gaps between the worker's Silhouette and the target's edge. The
//! behaviour measures them itself, each tick, on the snapshot's positions, and stops the worker when it is within
//! reach.
//!
//! **Legs** (`legs`): see its module docs.
//!
//! **Collision** (`factions/colonists/units/drone.md > Gathering Drones pass through each other`): Drones on a Gather
//! job don't collide with each other, whoever owns them ([`on_gather_job`]; the exception itself is
//! `movement::space::blocks`). They collide with everything else, and having an order they never yield
//! (`systems/units.md > UnitCollision > Ground Collision > Who yields`). A Drone whose job ends while it is inside
//! another follows `systems/units.md > Units that already overlap`.

mod claims;
mod deliver;
mod legs;
mod patch;
mod search;
mod site;
mod station;

use crate::defs::{DropOffChoice, Resource};
use crate::object::Object;

use super::OrderKind;
use super::state::{Behaviour, Gather, GatherPhase};
use super::steps::{OrderGate, Run, Steps};
use super::world::{Unit, World};
use super::{Order, kinds};
use crate::ids::ObjectId;
use crate::sim::Reject;
pub(crate) use claims::Claims;
use deliver::{delivered, nearest_drop_off, to_drop_off};
use patch::{mine, to_patch, wait};
use site::note_spot;

/// Whether `o` is a Drone on a Gather job (`factions/colonists/units/drone.md > Gathering Drones pass through each
/// other`): a worker of a type that passes through its like (`WorkerDef::pass_through`, Drones only) whose current
/// order is a Gather or a Drop Off. An order still queued doesn't count, and neither does a load carried without an
/// order.
pub(crate) fn on_gather_job(o: &Object) -> bool {
    let passes = || {
        let worker = o.kind.def().unit.as_ref().and_then(|unit| unit.worker);
        worker.is_some_and(|worker| worker.pass_through)
    };
    let current = o.orders.as_ref().and_then(|orders| orders.current.as_ref());
    o.worker.is_some() && current.is_some_and(|active| matches!(active.state, Behaviour::Gather(_))) && passes()
}

/// The state a Gather or a Drop Off order starts with, for `unit`, a worker (`orders::start`).
/// - `factions/colonists/units/drone.md > Assigned Drop-off > Auto-assignment`.
/// - `systems/mechanics/gathering.md > Gather while carrying a load`, `systems/mechanics/gathering.md > Drop Off
///   order`.
/// - For a worker that chooses at every return (`DropOffChoice::EachReturn`), the Agent and the Recruit
///   (`factions/syndicate/units/agent.md > Gathering rules`): the Gather begins without a drop-off, and each return
///   takes the nearest as it starts (`deliver::to_drop_off`).
pub(super) fn begin(kind: OrderKind, unit: &mut Unit, world: &World) -> Gather {
    let (pos, owner) = (unit.pos, unit.owner);
    let keeps =
        (unit.unit_def().and_then(|unit| unit.worker)).is_none_or(|def| def.drop_off == DropOffChoice::Assigned);
    let Some(worker) = unit.worker.as_deref_mut() else {
        return Gather::new(GatherPhase::ToPatch);
    };
    match kind {
        OrderKind::Gather(_) => {
            if !keeps {
                worker.drop_off = None;
            } else if worker.drop_off.is_none() {
                worker.drop_off = nearest_drop_off(world, pos, owner).map(|node| node.id);
            }
            Gather::new(GatherPhase::ToPatch)
        }
        _ => Gather::new(GatherPhase::ToDropOff),
    }
}

/// What a phase's tick leaves.
enum Flow {
    /// The order goes on in the next tick.
    Stay,
    /// The phase changed: the new one runs in this tick too.
    Next,
    /// The order is complete.
    Done,
}

/// One tick of a Gather or a Drop Off order (module docs). Returns whether it is complete.
pub(super) fn run(
    kind: &mut OrderKind,
    state: &mut Gather,
    unit: &mut Unit,
    world: &World,
    claims: &mut Claims,
) -> bool {
    let Some(def) = unit
        .unit_def()
        .and_then(|unit| unit.worker)
        .filter(|_| unit.worker.is_some())
    else {
        return true;
    };
    note_spot(*kind, state, unit, world);
    // A phase that ends starts the next one in the same tick. A worker goes through a few at most: it looks round,
    // finds a patch beside it and claims it, say. None of the paths comes back to where it began.
    for _ in 0..6 {
        let flow = match state.phase {
            GatherPhase::ToPatch => to_patch(kind, state, unit, &def, world, claims),
            GatherPhase::Waiting { since } => wait(kind, state, unit, &def, since, world, claims),
            GatherPhase::Mining { .. } => mine(kind, state, unit, &def, world, claims),
            GatherPhase::ToDropOff => to_drop_off(kind, state, unit, &def, None, world, claims),
            GatherPhase::AtHatch { since } => to_drop_off(kind, state, unit, &def, Some(since), world, claims),
            GatherPhase::Delivered => delivered(*kind, state),
            // The economy phase counts the frames and moves the job on.
            GatherPhase::DroppingOff { .. } => Flow::Stay,
        };
        match flow {
            Flow::Stay => return false,
            Flow::Next => {}
            Flow::Done => {
                unit.halt();
                return true;
            }
        }
    }
    false
}

/// Whether the worker carries anything.
fn loaded(unit: &Unit) -> bool {
    unit.worker.as_ref().is_some_and(|worker| worker.load > 0)
}

/// Whether the worker carries a load of `resource` (`economy::gathering::Worker::resource`).
fn carrying(unit: &Unit, resource: Resource) -> bool {
    unit.worker
        .as_ref()
        .is_some_and(|worker| worker.load > 0 && worker.resource == resource)
}

/// Whether the job is on its way back: from the patch with its load, at the drop-off, or just done there.
fn returning(state: &Gather) -> bool {
    matches!(
        state.phase,
        GatherPhase::ToDropOff | GatherPhase::AtHatch { .. } | GatherPhase::DroppingOff { .. } | GatherPhase::Delivered
    )
}

/// `factions/colonists/units/drone.md > Gathering`: the worker's job. The workers among the units take it, the others
/// ignore it; on a Supply Delivery Station, those that gather Supplies (`sim/workers.rs`).
impl Steps for kinds::Gather {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, patch: ObjectId) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_gather(gate.player, patch)?;
        gate.sim.gatherers_among(gate.player, units, patch)
    }

    fn start(&self, order: &Order, _patch: ObjectId, unit: &mut Unit, world: &World) -> Behaviour {
        start_job(order, unit, world)
    }

    fn run(&self, order: &mut Order, _patch: ObjectId, state: &mut Behaviour, cx: &mut Run) -> bool {
        run_job(order, state, cx)
    }
}

/// `factions/colonists/units/drone.md > Unit Commands > Drop Off Resources`: only the workers that carry something take
/// it.
impl Steps for kinds::DropOff {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, node: ObjectId) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_drop_off(gate.player, node)?;
        gate.sim.carrying_among(gate.sim.workers_among(units)?)
    }

    fn start(&self, order: &Order, _node: ObjectId, unit: &mut Unit, world: &World) -> Behaviour {
        start_job(order, unit, world)
    }

    fn run(&self, order: &mut Order, _node: ObjectId, state: &mut Behaviour, cx: &mut Run) -> bool {
        run_job(order, state, cx)
    }
}

/// A Gather's or a Drop Off's start: from a standstill.
fn start_job(order: &Order, unit: &mut Unit, world: &World) -> Behaviour {
    unit.mover.stop();
    Behaviour::Gather(begin(order.kind, unit, world))
}

/// A Gather's or a Drop Off's run, which moves the order on to another patch as it must. Orders queued behind a
/// Gather wait until it ends on its own.
fn run_job(order: &mut Order, state: &mut Behaviour, cx: &mut Run) -> bool {
    let Behaviour::Gather(state) = state else {
        return true;
    };
    run(&mut order.kind, state, cx.unit, cx.world, cx.claims)
}

#[cfg(test)]
mod tests;
