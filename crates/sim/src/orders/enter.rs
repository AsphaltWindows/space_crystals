//! A unit's walk into a Tunnel or a building that holds units (`systems/controls/commands.md > Enter`,
//! `factions/syndicate/tunnels.md > Tunnel Network > Walking in`, `crate::network`; the same walk into an Armory's
//! entrance doorway, `crate::holding`, `core/entities.md > Entrance and exit (production and research buildings)`).
//!
//! The walk is a plain move to the entry path's spot (`network::EntryPath::stand`), by the movement every unit has:
//! nothing here orders the units of a line, looks for another spot or holds a unit
//! (`systems/controls/behaviors.md > Core principle: predictable, not optimal`).
//!
//! **An air unit** flies to the centre of the Tunnel's air entry door instead (`network::EntryPath::air_door`,
//! `factions/syndicate/tunnels.md > Tunnel > Look by tier`). Once its centre is over the door (`network::over_door`),
//! the door lets it descend in its turn (`Sim::step_entries`). Aircraft collide with nothing, so no Failure rule ends
//! its flight. A Glider flies its landing approach to the door instead (`Mover::approach_to`), and its descent begins
//! once it has stopped over it (`systems/mechanics/aircraft_landing.md > Vertical`). One that comes to rest off the
//! door before its descent (pushed off by the air units' soft separation
//! while it waits its turn, `movement::air`, or given up by the stuck rule while they keep it off) flies back to it.
//! **Placeholder (not in the design: an aircraft waiting its turn at the entry door)**.
//!
//! **A carrier** (`crate::carry`, the Subterranean Transport): the unit walks up to it, from any side, after it as it
//! moves, until it is within Proximity of it (`Orders::proximity_su`; `systems/controls/command_behaviors.md >
//! MovingToObject > Proximity`), where it boards. A walk that arrived as near as it gets goes after the carrier again
//! if the carrier has moved since its path was planned (`Mover::planned_target`), as a chase does (`orders::engage`).
//! **Placeholder (not in the design: boarding within Proximity, from any side)**.
//!
//! **A carrier with a rear hatch** (`carry::rear`; `factions/syndicate/units/subterranean_transport.md > Rear hatch`):
//! the unit walks round to behind it instead ([`hatch_goal`]), and boards on coming within Proximity of its back edge.
//! Its walk goes there again whenever the spot behind it has moved: by more than a tile while the unit is on its way,
//! at all once it has stopped. **Placeholder (not in the design: how far the carrier moves before the walk is
//! planned again)**.
//!
//! **A Hangar carrier** (`carry::hangar`; `systems/mechanics/carrying.md > Hangar carrier`, the Carrier): the
//! aircraft flies to it from any distance and on after it, its flight never over: whenever it isn't on its way
//! (arrived, a Glider circling it), it heads for the carrier again, so that one that can't board yet (the carrier full,
//! or held) follows it, a Glider circling it where it is as a Glider sent to a unit does (`movement::glider`), until it
//! boards (`Sim::board`). The order ends only with the carrier.
//!
//! The behaviour only walks, and never completes the order itself: the step right after phase 5a does
//! (`Sim::step_entries`), by taking the unit off the map once it has walked in, or by ending the order of a unit whose
//! walk ended short of the path or whose target no longer suits it, with the events and the removal a behaviour may not
//! make.

use glam::Vec2;

use crate::ids::ObjectId;
use crate::math;
use crate::mover::{MoveGoal, MoveStatus};
use crate::ruleset::rules;
use crate::shape::Shape;
use crate::{carry, network};

use super::state::Behaviour;
use super::state::Enter;
use super::steps::{OrderGate, Run, Steps};
use super::world::{Unit, World};
use super::{Order, kinds};
use crate::sim::Reject;

/// An Enter order on `target` starts (`orders::start`): `unit` heads for the entry path's spot, where its box stands
/// against the wall, or for the spot of the half on its side on a path that takes it abreast with another
/// (`network::EntryPath::walk_to`). With no such Tunnel or building it stands, and its walk is over at once. Its box
/// is the one it has driving in, facing the wall: a vehicle's Silhouette turned with it (`Shape::silhouette`),
/// so that a Bike's walk ends 28 su from a north- or south-facing side, its length against it, where it can stand; a
/// square Silhouette's is its own. An air unit heads for the centre of a Tunnel's air entry door
/// ([`air_door`]). A unit boarding a carrier heads for the carrier ([`carrier_goal`]).
pub(super) fn begin(target: ObjectId, unit: &mut Unit, world: &World) -> Enter {
    if let Some(goal) = hatch_goal(target, unit, world) {
        unit.mover.go_to(goal, None, world.tick);
    } else if let Some(goal) = carrier_goal(target, world) {
        unit.mover.go_to(goal, None, world.tick);
    } else if let Some(door) = air_door(target, unit, world) {
        fly_to_door(unit, door, world.tick);
    } else if let Some(path) = world.entry_path(target)
        && unit.kind.def().silhouette().is_some()
    {
        let facing = math::vector_angle(-path.outward);
        let half = Shape::silhouette(unit.kind, Vec2::ZERO, facing).bound_half();
        unit.mover.go_to(
            MoveGoal::Point(path.walk_to(unit.kind, unit.pos, half)),
            None,
            world.tick,
        );
    }
    Enter::default()
}

/// One tick of the walk. It is over once the move ended, whatever its outcome (`MoveStatus::Arrived`, `Failed`: the
/// normal Failure rule). An air unit's flight never is: at rest off the air entry door
/// before its descent, it flies back (module docs). A walk to a carrier that arrived goes after it again if
/// the carrier has moved since its path was planned (module docs); a flight to a Hangar carrier never ends, and goes
/// after it again whenever it isn't on its way (module docs). Never complete (module docs).
pub(super) fn run(target: ObjectId, state: &mut Enter, unit: &mut Unit, world: &World) -> bool {
    if let Some(goal) = hatch_goal(target, unit, world) {
        let moving = unit.mover.status == MoveStatus::Moving;
        let MoveGoal::Point(spot) = goal else {
            return false;
        };
        let slack = if moving { crate::units::SU_PER_GU } else { 1.0 };
        match unit.mover.goal {
            MoveGoal::Point(to) if to.distance(spot) <= slack => state.walked |= !moving,
            _ => unit.mover.go_to(goal, None, world.tick),
        }
        return false;
    }
    if unit.mover.status == MoveStatus::Moving {
        return false;
    }
    if let Some(goal) = carrier_goal(target, world) {
        let follows = (world.get(target)).is_some_and(|c| carry::def_of_kind(c.kind).is_some_and(carry::hangar));
        match (unit.mover.status, world.get(target)) {
            _ if follows => unit.mover.go_to(goal, None, world.tick),
            (MoveStatus::Arrived, Some(carrier)) if carrier.pos != unit.mover.planned_target => {
                unit.mover.go_to(goal, None, world.tick);
            }
            _ => state.walked = true,
        }
        return false;
    }
    match air_door(target, unit, world) {
        None => state.walked = true,
        Some(door) => {
            if state.descent.is_none() && !network::at_air_door(unit.kind, unit.pos, Some(unit.mover), door) {
                fly_to_door(unit, door, world.tick);
            }
        }
    }
    false
}

/// `unit`'s flight to the air entry door's centre `door`: a plain move, or a Glider's landing approach
/// (`Mover::approach_to`), which slows to IdleSpeed and stops over the door, as at an Airfield's slot
/// (`systems/mechanics/aircraft_landing.md > Vertical`).
fn fly_to_door(unit: &mut Unit, door: Vec2, tick: crate::units::Tick) {
    if network::glides(unit.kind) {
        unit.mover.approach_to(door, tick);
    } else {
        unit.mover.go_to(MoveGoal::Point(door), None, tick);
    }
}

/// The goal of the walk of an Enter on `target`, if it is a carrier (`carry::def_of_kind`): the carrier
/// itself, until the unit is within Proximity of it (module docs). Whether the carrier takes the unit is the step's to
/// judge (`Sim::board`).
fn carrier_goal(target: ObjectId, world: &World) -> Option<MoveGoal> {
    carry::def_of_kind(world.get(target)?.kind)?;
    Some(MoveGoal::Object {
        id: target,
        reach: rules().tuning.orders.proximity_su,
    })
}

/// The goal of the walk of an Enter on `target`, if it is a carrier with a rear hatch (`carry::rear`): the spot behind
/// it (`carry::hatch_spot`; module docs).
fn hatch_goal(target: ObjectId, unit: &Unit, world: &World) -> Option<MoveGoal> {
    let c = world.get(target).filter(|c| carry::rear(c.kind))?;
    Some(MoveGoal::Point(carry::hatch_spot(c.kind, c.pos, c.facing, unit.kind)))
}

/// Where at the air entry door `unit` flies to for an Enter on `target`: an air unit's, at a Tunnel
/// (`network::uses_air_doors`, `network::EntryPath::air_door`), the door's centre, inside the map
/// (`network::door_spot`); `None` for a ground unit, and at a building that holds units.
fn air_door(target: ObjectId, unit: &Unit, world: &World) -> Option<Vec2> {
    let door = world.entry_path(target)?.air_door?;
    let half = unit.kind.def().half_extents().unwrap_or(Vec2::ZERO);
    network::uses_air_doors(unit.kind).then(|| network::door_spot(world.map, door, half))
}

/// `systems/controls/commands.md > Enter` (`sim/network.rs`): the units the structure lets in take it (a Tunnel's tier,
/// a building's kinds), the others ignore it. The walk into the entry path, or an air unit's flight to the air entry
/// door; the step right after phase 5a takes the unit in or ends the order (`Sim::step_entries`).
impl Steps for kinds::Enter {
    fn check(&self, gate: &OrderGate, units: Vec<ObjectId>, target: ObjectId) -> Result<Vec<ObjectId>, Reject> {
        gate.sim.check_enter(gate.player, units, target)
    }

    fn start(&self, _order: &Order, target: ObjectId, unit: &mut Unit, world: &World) -> Behaviour {
        unit.mover.stop();
        Behaviour::Enter(begin(target, unit, world))
    }

    fn run(&self, _order: &mut Order, target: ObjectId, state: &mut Behaviour, cx: &mut Run) -> bool {
        let Behaviour::Enter(state) = state else {
            return true;
        };
        run(target, state, cx.unit, cx.world)
    }
}
