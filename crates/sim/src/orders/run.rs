//! Phase 5a (`docs/movement.md > 4`), the orders' part of the tick ([`update`]): each unit's current order completes
//! once its behaviour is done, its queued orders start until one is still running, and the behaviour of that one, or
//! the idle one, runs for the tick (`crate::orders`, module docs).

use std::collections::BTreeMap;

use glam::Vec2;

use super::reach::Reach;
use super::shroud as channel;
use super::state::{Approach, AttackGround, AttackOrder, Auto, Behaviour, Leg, Patrol};
use super::world::{Unit, World};
use super::{
    ActiveOrder, Order, OrderGroup, OrderKind, Orders, Target, air_base, assist, attack_ground, build, engage, enter,
    gather, launch, relay, repair, supply_run, target_lock, travel, turret, unload, vehicle_deploy,
};
use crate::deploy;
use crate::ids::ObjectId;
use crate::mover::{MoveGoal, MoveStatus};
use crate::nav::PathGroup;
use crate::object::Object;
use crate::shroud::{self, Member};
use crate::units::Tick;
use crate::{aircraft, combat, conversion, riot_shield, tether};

/// Phase 5a (`docs/movement.md > 4`): for every unit before `first_new`, in id order, complete the current order
/// if its behaviour is done, start queued orders until one is still running, and run that behaviour, or the idle
/// one, for the tick; then (M5-U1) its turret's behaviour, if it has a turret (`turret`). The behaviours write the
/// unit's goal (`Mover::goal`), the target its attack engages (`AttackState::target`) and its turret's LockedTarget,
/// and read `Mover::status`, which phase 5d set last tick. Everything they read of other objects comes from one
/// snapshot, `world`, taken from `objects` just before: the positions the last tick left and the vision of its phase
/// 5f. (M5-N4b) Returns the units that channel Shroud as the phase leaves them, in id order, for their clouds
/// (`crate::shroud::Clouds::update`).
///
/// (M6-CM) An illusion mirrors its parent's channel (`crate::mirage`: "when the parent Disciple **starts channelling
/// Shroud**, its illusions **play the same channelling animation**"), the parent, made before it, having had its turn:
/// a channel that started in this phase gives the illusion a Shroud order of its own, in place of its orders ("An
/// illusion that is moving or busy when the parent starts channelling stops and plays the animation too"), which ends
/// when its parent channels no more (`super::shroud`). Placeholder (not in the design): an illusion made in the tick its
/// parent starts channelling, which has no turn in it, doesn't mirror that channel.
pub(crate) fn update(
    objects: &mut BTreeMap<ObjectId, Object>,
    first_new: ObjectId,
    world: &World,
    reach: &mut Reach,
) -> Vec<Member> {
    reach.begin_tick();
    let mut channelling = Vec::new();
    // `factions/colonists/units/drone.md > Patch Occupancy (one Drone per patch)`: in id order within the tick.
    let mut claims = gather::Claims::default();
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        // The record of the enemy that hit it while idle lasts to its next turn here, idle or not
        // (`systems/controls/behaviors.md > BaseAutoTargeting > Responding to attack while idle`).
        let attacked_by = o.attacked_by.take();
        // (M6-GH1) Not an aircraft out of ammo (`crate::aircraft::armed`): it picks no target and lets go of the one it
        // engaged, as a unit behind its shield. (M6-GH2) One on an Airfield's slot holds fire too (`Unit::attrs`),
        // until an order lifts it off, in this tick for an order that starts in it (`Unit::take_off`).
        // Nor a unit locked in its relay, which attacks nothing of its own (`crate::relay`).
        let may_attack = riot_shield::allows_attack(o) && aircraft::armed(o) && !crate::relay::locked_in(o);
        let picks_own = crate::relay::armed(o);
        // (M5-N1a) Its weapon and its top speed, at its owner's levels, with (M5-N11) its Inspire's.
        let mut augmented = None;
        let weapon = combat::weapon_ref(o, world.research, &mut augmented);
        let max_speed = o.max_speed(world.research);
        let converting = conversion::is_converting(o);
        let tethered = tether::holds(o);
        // (M5-H1) Where it counts as being, as the snapshot has the others (`World::new`): a Glider past the map's edge
        // at the nearest edge tile. Its flight reads its true position (`movement::glider`).
        let pos = o.map_pos(world.map);
        // A falling unit holds its orders until it lands (`crate::paradrop`), as a launching one does (below).
        let falling = crate::paradrop::falling(o);
        // (M6-CM) Its parent's channel, for an illusion: the parent's turn came first.
        let parent_channel = o
            .illusion_of
            .map(|parent| (channelling.iter()).find(|m: &&Member| m.id == parent).map(|m| m.since));
        let (Some(orders), Some(mover)) = (&mut o.orders, &mut o.mover) else {
            continue;
        };
        if parent_channel.flatten() == Some(world.tick) {
            let mirror = Order {
                kind: OrderKind::Shroud,
                group: OrderGroup(0),
                slot: None,
            };
            orders.give(mirror, false);
        }
        // A launching unit holds its orders until it has unfolded (`Mover::launching`;
        // `factions/syndicate/units/prism.md > Placeholder stats`): its queue holds them, an order without Shift
        // replacing what it holds (`Orders::give`), and the first starts in the tick after the unfold's last.
        if mover.launching() || falling {
            continue;
        }
        let mut unit = Unit {
            id: o.id,
            owner: o.owner,
            kind: o.kind,
            pos,
            facing: o.facing,
            mover,
            weapon,
            max_speed,
            attack: o.attack.as_mut(),
            may_attack,
            converting,
            attacked_by,
            tethered,
            aircraft: o.aircraft.as_mut(),
            chopper: o.chopper.as_mut(),
            landing: o.landing,
            thrust: o.thrust.as_mut(),
            worker: o.worker.as_mut(),
            energy: o.energy.as_mut(),
            mirrors: parent_channel.map(|channel| channel.is_some()),
            picks_own,
        };
        reach.begin_unit();
        update_unit(orders, &mut unit, world, &mut claims, reach);
        turret::run(&mut unit, world);
        o.landing = unit.landing;
        channelling.extend(shroud::member(o));
    }
    channelling
}

pub(super) fn update_unit(
    orders: &mut Orders,
    unit: &mut Unit,
    world: &World,
    claims: &mut gather::Claims,
    reach: &mut Reach,
) {
    // Each pass completes an order or starts one from the queue, which is bounded, so this ends.
    loop {
        if let Some(active) = &mut orders.current {
            if !run(active, &mut orders.auto, unit, world, claims, reach) {
                return;
            }
            orders.current = None;
        }
        let Some(order) = orders.queue.pop_front() else {
            // No order left: the unit keeps its last move's outcome, and looks after itself. (M5-K) A Target Lock left
            // without its order ends (`target_lock`).
            unit.end_target_lock();
            // An armed Prism picks its own targets in phase 5e, as a structure does (`crate::relay`).
            if !unit.picks_own {
                engage::idle(unit, &mut orders.auto, world);
            }
            return;
        };
        orders.auto = Auto::default();
        let state = start(&order, unit, world);
        orders.current = Some(ActiveOrder {
            order,
            since: world.tick,
            state,
        });
    }
}

/// The path group of `order`: its order group, anchored on the clicked point `click`, which the group's
/// destinations surround (`docs/movement.md > 5.5`).
fn path_group(order: &Order, click: Vec2) -> PathGroup {
    PathGroup {
        id: order.group.0,
        anchor: click,
    }
}

/// A behaviour begins (`systems/controls/behaviors.md`): its state as it starts. [`run`] follows in the same tick.
pub(super) fn start(order: &Order, unit: &mut Unit, world: &World) -> Behaviour {
    let tick: Tick = world.tick;
    // (M6-GH2) An aircraft on an Airfield's slot takes off for any order but its flight home to that Airfield (plan
    // §GH2: "Any order lifts it off, in 16 frames"; `crate::landing::take_off`): it is an air target from here on, and
    // the order runs from here too, its rise holding it still meanwhile (`Mover::rise`).
    unit.take_off(order.kind);
    // `systems/controls/command_behaviors.md > AttackingObject`: the attack engages the order's target; every other
    // order disengages it (interrupting an attack being aimed, `systems/combat.md > Aiming`) and whatever the unit had
    // acquired by itself.
    // (M4-O) An Attack Ground engages its location instead (`systems/controls/command_behaviors.md >
    // AttackingLocation`).
    // (M5-U1) A Stop also clears the turret's LockedTarget (`systems/controls/command_behaviors.md >
    // StoppingBehavior` 2: "Clear TurretCommandState.LockedTarget (turret falls back to autonomous scanning)";
    // `systems/controls/commands.md > TurretCommandState > When a lock ends`, design change 0376, answering Q0137:
    // "**Stop clears the lock** [...]. The turret then scans, and may pick the same enemy again", in this very tick,
    // the unit idle by then: `update`'s `turret::run`); every other order leaves it as it is
    // (`systems/controls/commands.md > TurretCommandState`: "When the base behavior does not specify a target, the
    // turret retains its previous TurretCommandState"; 0376: "**Commands that set no target leave the lock alone**").
    match order.kind {
        OrderKind::AttackGround(at) => unit.engage_ground(at),
        OrderKind::Attack(id) => unit.engage(Some(id)),
        OrderKind::Stop => {
            unit.engage(None);
            unit.lock(None);
        }
        _ => unit.engage(None),
    }
    // (M5-K) `factions/gdo/units/rocketman.md > Target Lock`: "The lock (or the locking in progress) breaks when [...]
    // the Rocketman is given **any** order": every order's start ends a Target Lock under way, and a Target Lock's
    // begins its own (`target_lock`).
    match order.kind {
        OrderKind::TargetLock(target) => target_lock::start(unit, target),
        _ => unit.end_target_lock(),
    }
    match order.kind {
        // `systems/controls/command_behaviors.md > MovingToLocation`: the unit goes to its own destination (the magic
        // box); the group's path field is anchored on the clicked point.
        OrderKind::Move(Target::Point(click)) => {
            let goal = MoveGoal::Point(order.slot.unwrap_or(click));
            unit.mover.go_to(goal, Some(path_group(order, click)), tick);
            return Behaviour::Plain;
        }
        // (M5-V2) `systems/controls/command_behaviors.md > ReversingToLocation`: "Same as MovingToLocation, except: Plan
        // uses Reversing(path) instead of Moving(path)": the same move, its leg driven backwards (`Mover::reverses`).
        OrderKind::Reverse(click) => {
            let goal = MoveGoal::Point(order.slot.unwrap_or(click));
            unit.mover.go_to(goal, Some(path_group(order, click)), tick);
            unit.mover.reverse();
            return Behaviour::Plain;
        }
        // `systems/controls/command_behaviors.md > StoppingBehavior`, `systems/controls/command_behaviors.md >
        // HoldingPosition`: no goal. Infinite deceleration stops the unit at once.
        OrderKind::Stop | OrderKind::Hold => {}
        // The others set off in their first tick ([`run`]), from a standstill.
        OrderKind::Attack(_) | OrderKind::Move(Target::Object(_)) | OrderKind::AttackMove(_) | OrderKind::Patrol(_) => {
        }
        OrderKind::Gather(_) | OrderKind::DropOff(_) | OrderKind::Deploy { .. } | OrderKind::Enter(_) => {}
        OrderKind::AttackGround(_) => {}
        OrderKind::Build { .. } | OrderKind::Assist(_) | OrderKind::Repair(_) => {}
        // (M5-N4b) A channel holds the unit where it stands (`super::shroud`); (M5-K) so does a lock, and (M6-GD) a
        // launch (`super::launch`).
        OrderKind::Shroud | OrderKind::TargetLock(_) | OrderKind::Launch => {}
        // (M6-GH1) An aircraft flies to the centre of its Airfield (`super::air_base`); one without a base stands, and
        // (M6-GH2) so does one on a slot of it already.
        // The landing step flies it to the runway and lands it (`sim/landing/runway.rs`).
        OrderKind::Land(_) => {}
        OrderKind::Rebase(_) | OrderKind::ReturnToBase => {
            if let Some(at) = air_base::destination(unit, world) {
                unit.mover.go_to(MoveGoal::Point(at), Some(path_group(order, at)), tick);
                return Behaviour::Plain;
            }
        }
        // (M6-GA) A vehicle deploys where it stands (`super::vehicle_deploy`), and (M6-ST1) a carrier unloads round
        // where it comes to rest (`super::unload`).
        OrderKind::VehicleDeploy { .. } | OrderKind::UnloadAll => {}
        // (M6-R2) A Landing carrier's flight to land, which its behaviour asks for tick by tick (`super::unload`).
        OrderKind::UnloadAllAt(_) | OrderKind::Load(_) | OrderKind::Drop(_) => {}
        // A chopper flies to its target's spot (`super::supply_run`); one on that spot already stays there.
        OrderKind::PickUpSupplies(_) | OrderKind::DropOffSupplies(_) | OrderKind::AttachToTower(_) => {
            if let Some(at) = supply_run::destination(order.kind, unit, world) {
                unit.mover.go_to(MoveGoal::Point(at), Some(path_group(order, at)), tick);
                return Behaviour::Plain;
            }
        }
        // A thrust's burst is on top of the unit's drift, its own move none (`crate::thrust`).
        OrderKind::Thrust(_) => {}
        // A relaying unit stands, locked in (`super::relay`).
        OrderKind::Relay { .. } => {}
    }
    unit.mover.stop();
    match order.kind {
        OrderKind::Move(Target::Point(_)) | OrderKind::Reverse(_) | OrderKind::Stop => Behaviour::Plain,
        OrderKind::Hold => Behaviour::Hold { target: None },
        OrderKind::Attack(_) => Behaviour::Attack(AttackOrder::default()),
        OrderKind::Move(Target::Object(_)) => Behaviour::Approach(Approach::default()),
        // `systems/controls/command_behaviors.md > AttackMovingToLocation`: to this unit's own destination.
        OrderKind::AttackMove(click) => Behaviour::AttackMove(Leg::new(unit.pos, order.slot.unwrap_or(click))),
        // `systems/controls/command_behaviors.md > Patrolling` 1 (design change 0036): the origin is where the unit is
        // now, as the Patrol starts executing; for a queued Patrol, where the order before it ended.
        OrderKind::Patrol(click) => {
            let destination = order.slot.unwrap_or(click);
            Behaviour::Patrol(Patrol {
                origin: unit.pos,
                destination,
                outbound: true,
                failed_legs: 0,
                leg: Leg::new(unit.pos, destination),
            })
        }
        // `factions/colonists/units/drone.md > Gathering`: the worker's job.
        OrderKind::Gather(_) | OrderKind::DropOff(_) => Behaviour::Gather(gather::begin(order.kind, unit, world)),
        // `factions/colonists/economy.md > Beacon Deployment > Deploy Command`: to the footprint's centre.
        OrderKind::Deploy { origin } => Behaviour::Deploy(build::begin(&deploy::site(origin), unit, tick)),
        // `core/entities.md > Worker-Built Structures`: to the footprint's centre too (plan decision T51). A kind
        // without a footprint (only a save edited by hand has one) has no walk: the order ends in its first tick.
        OrderKind::Build { .. } => match build::build_site(order.kind) {
            Some((_, site)) => Behaviour::Build(build::begin(&site, unit, tick)),
            None => Behaviour::Plain,
        },
        // `systems/controls/commands.md > Enter`: to the entry path of the structure being entered.
        OrderKind::Enter(target) => Behaviour::Enter(enter::begin(target, unit, world)),
        // `systems/controls/command_behaviors.md > AttackingLocation`: from a standstill, as an Attack.
        OrderKind::AttackGround(_) => Behaviour::AttackGround(AttackGround::default()),
        // (M5-E) `factions/cults/economy.md > Assist Construction Command`: to its own spot beside the site, which the
        // spots' step gives it (`crate::spot_work`).
        OrderKind::Assist(_) => Behaviour::Assist(assist::begin()),
        // (M5-N8) `factions/cults/units/recruit.md > Repair`: to its own spot beside a building, or after a vehicle.
        OrderKind::Repair(target) => Behaviour::Repair(repair::begin(target, world)),
        // (M5-N4b) `factions/cults/units/disciple.md > Spells > Shroud`: nothing to keep from tick to tick but the
        // order's start (`ActiveOrder::since`). (M5-K) A Target Lock's state is the attack's
        // (`crate::combat::AttackState::target_lock`). (M6-GD) A Launch lasts its first tick (`super::launch`).
        OrderKind::Shroud | OrderKind::TargetLock(_) | OrderKind::Launch => Behaviour::Plain,
        // (M6-GH1) An aircraft with no base to fly to ends at once (`super::air_base`); (M6-GH2) one on a slot of its
        // base ends once it is down.
        OrderKind::Rebase(_) | OrderKind::ReturnToBase | OrderKind::Land(_) => Behaviour::Plain,
        // (M6-GA) Its frames, none done (`super::vehicle_deploy`).
        OrderKind::VehicleDeploy { .. } => vehicle_deploy::begin(unit),
        // (M6-ST1) Nothing to keep: the step right after this phase unloads the carrier at rest (`super::unload`).
        OrderKind::UnloadAll | OrderKind::UnloadAllAt(_) => Behaviour::Plain,
        // Its flight not sent, not there yet, no one skipped (`super::unload`).
        OrderKind::Drop(_) => Behaviour::Drop {
            sent: false,
            next: None,
            skipped: 0,
        },
        // (M6-R2) Its unit not sent yet (`super::unload`).
        OrderKind::Load(_) => Behaviour::Load { called: false },
        // A chopper on its target's spot already (`super::supply_run`).
        OrderKind::PickUpSupplies(_) | OrderKind::DropOffSupplies(_) | OrderKind::AttachToTower(_) => Behaviour::Plain,
        // Its charge not yet spent: it spends it in its first tick (`crate::thrust::run`).
        OrderKind::Thrust(_) => Behaviour::Thrust { fired: false },
        // Nothing to keep: the relay step follows its chain (`super::relay`).
        OrderKind::Relay { .. } => Behaviour::Plain,
    }
}

/// One tick of the current order's behaviour. Returns whether it is complete, so that the next order may start.
/// `auto` is what the unit does on its own once it has no order: an order that ends may leave it something
/// (`engage::attack`: the target it gave up).
fn run(
    active: &mut ActiveOrder,
    auto: &mut Auto,
    unit: &mut Unit,
    world: &World,
    claims: &mut gather::Claims,
    reach: &mut Reach,
) -> bool {
    let first = active.since == world.tick;
    let order = &mut active.order;
    match (order.kind, &mut active.state) {
        // `systems/controls/command_behaviors.md > MovingToLocation`: complete when stopped at the target, or after
        // failing to make progress (`systems/controls/command_behaviors.md > Failure`). (M5-H2) A Glider's completes
        // as it arrives, within the idle circle's radius of the point, where it circles the point from then on
        // (`movement::glider`): GliderMovement exception, design change 0404: "**The behavior completes when the
        // glider first reaches TargetLocation** [...]: the next queued order then starts; with nothing queued it keeps
        // circling there, as when idle". (It never completed before 0404, so the orders queued behind it waited.)
        // (M5-V2) `systems/controls/command_behaviors.md > ReversingToLocation`: "Same as MovingToLocation".
        (OrderKind::Move(Target::Point(_)) | OrderKind::Reverse(_), _) => unit.mover.status != MoveStatus::Moving,
        // `systems/controls/command_behaviors.md > StoppingBehavior`: complete when stopped, at once with infinite
        // deceleration.
        (OrderKind::Stop, _) => true,
        // `systems/controls/command_behaviors.md > HoldingPosition`: never completes; only a new command ends it.
        (OrderKind::Hold, Behaviour::Hold { target }) => {
            engage::hold(unit, target, world);
            false
        }
        (OrderKind::Attack(id), Behaviour::Attack(state)) => engage::attack(unit, id, state, auto, world),
        (OrderKind::Move(Target::Object(id)), Behaviour::Approach(state)) => travel::approach(unit, id, state, world),
        (OrderKind::AttackMove(click), Behaviour::AttackMove(leg)) => {
            travel::march(unit, leg, Some(path_group(order, click)), world, reach) != travel::LegStatus::Running
        }
        (OrderKind::Patrol(click), Behaviour::Patrol(state)) => {
            travel::patrol(unit, state, path_group(order, click), world, reach)
        }
        // A worker's job; the behaviour moves the order on to another patch as it must. Orders queued behind a
        // Gather wait until it ends on its own (design change 0123, `gather`).
        (OrderKind::Gather(_) | OrderKind::DropOff(_), Behaviour::Gather(state)) => {
            gather::run(&mut order.kind, state, unit, world, claims)
        }
        // The walk to the site; the step right after this phase ends the order (`Sim::step_deployments`).
        (OrderKind::Deploy { origin }, Behaviour::Deploy(state)) => build::run(&deploy::site(origin), state, unit),
        (OrderKind::Build { .. }, Behaviour::Build(state)) => match build::build_site(order.kind) {
            Some((_, site)) => build::run(&site, state, unit),
            None => true,
        },
        // The walk into the entry path, or (M6-SD) an air unit's flight to the air entry door; the step right after
        // this phase takes the unit into the network or ends the order (`Sim::step_entries`).
        (OrderKind::Enter(target), Behaviour::Enter(state)) => enter::run(target, state, unit, world),
        // (M4-O) The walk into range and the shots, until another order (design change 0293).
        (OrderKind::AttackGround(at), Behaviour::AttackGround(state)) => attack_ground::run(unit, at, state, world),
        // (M5-E) Building from its spot; the site's completion or removal ends the order (`assist`).
        (OrderKind::Assist(_), Behaviour::Assist(state)) => assist::run(state),
        // (M5-N8) Repairing from its spot, or following its vehicle; the repairs' step ends the order (`repair`).
        (OrderKind::Repair(target), Behaviour::Repair(state)) => repair::run(unit, target, state, world),
        // (M5-N4b) Channelling where it stands, its energy drained, until another order or its energy can't pay a
        // tick's drain (`super::shroud`). Its state, the plain one, is any.
        (OrderKind::Shroud, _) => channel::run(unit, first),
        // (M5-K) Standing, locking and firing, until the lock breaks (`target_lock`). Its state, the plain one, is any.
        (OrderKind::TargetLock(_), _) => target_lock::run(unit),
        // (M6-GD) Standing for the launch, which the step right after this phase makes, ending the order
        // (`super::launch`). Its state, the plain one, is any.
        (OrderKind::Launch, _) => launch::run(first),
        // (M6-GH1) The flight to its Airfield, until (M6-GH2) it is down on its slot, or at once without a base
        // (`super::air_base`). Its state, the plain one, is any.
        (OrderKind::Rebase(_) | OrderKind::ReturnToBase, _) => air_base::run(unit),
        // Its flight to the runway, until it is down on it (`sim/landing/runway.rs`). Its state, the plain one, is any.
        (OrderKind::Land(_), _) => unit.landing().is_some_and(|landing| landing.descent.done()),
        // (M6-GA) Standing while it deploys, which the step right before this phase completes, ending the order
        // (`super::vehicle_deploy`).
        (OrderKind::VehicleDeploy { .. }, Behaviour::VehicleDeploy(_)) => vehicle_deploy::run(unit),
        // (M6-ST1) Standing for the unload, which the step right after this phase makes once the carrier is at rest,
        // ending the order (`super::unload`). Its state, the plain one, is any.
        (OrderKind::UnloadAll, _) => unload::run(),
        // (M6-R2) A Landing carrier's flight to land, at the point or beside the unit; the economy phase's step ends
        // the order (`super::unload`). Its state is any.
        (OrderKind::UnloadAllAt(at), _) => unload::run_at(at, unit),
        // The flight to its point; there, the economy phase's step lets its passengers out and ends it
        // (`super::unload`, `crate::paradrop`).
        (OrderKind::Drop(at), Behaviour::Drop { sent, next, .. }) => unload::run_drop(at, sent, next, unit, world),
        (OrderKind::Load(target), _) => unload::run_load(target, unit, world),
        // The flight to its target's spot, and its wait there; the step right after this phase lands it, and
        // the economy phase ends a pick-up or a drop-off (`super::supply_run`). Its state, the plain one, is any.
        (OrderKind::PickUpSupplies(_) | OrderKind::DropOffSupplies(_) | OrderKind::AttachToTower(_), _) => {
            supply_run::run(order.kind, unit, world)
        }
        // `factions/syndicate/units/prism.md > Movement`: its charge spent as it starts, and its burst waited out, or
        // at once at a point it stands on (`crate::thrust::run`).
        (OrderKind::Thrust(at), Behaviour::Thrust { fired }) => {
            crate::thrust::run(unit.thrust.as_deref_mut(), unit.kind, unit.pos, unit.facing, at, fired)
        }
        // `factions/syndicate/units/laser_battery.md > Relay (ability, deployed only)`: locked in until its chain
        // breaks
        // or another order replaces it (`super::relay`). Its state, the plain one, is any.
        (OrderKind::Relay { .. }, _) => relay::run(unit),
        // A state that isn't its order's (a save edited by hand): the order ends.
        (OrderKind::Hold | OrderKind::Attack(_) | OrderKind::AttackMove(_) | OrderKind::Patrol(_), _)
        | (OrderKind::Move(Target::Object(_)) | OrderKind::Gather(_) | OrderKind::DropOff(_), _)
        | (OrderKind::Deploy { .. } | OrderKind::Enter(_) | OrderKind::AttackGround(_), _)
        | (OrderKind::Build { .. } | OrderKind::Assist(_) | OrderKind::Repair(_), _)
        | (OrderKind::VehicleDeploy { .. } | OrderKind::Thrust(_) | OrderKind::Drop(_), _) => true,
    }
}
