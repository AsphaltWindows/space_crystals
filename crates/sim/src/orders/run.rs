//! Phase 5a (`docs/movement.md > 4`), the orders' part of the tick ([`update`]): each unit's current order completes
//! once its behaviour is done, its queued orders start until one is still running, and the behaviour of that one, or
//! the idle one, runs for the tick (`crate::orders`, module docs).

use std::collections::BTreeMap;

use super::reach::Reach;
use super::state::{Auto, Behaviour};
use super::steps::Run;
use super::world::{Unit, World};
use super::{ActiveOrder, Order, OrderGroup, OrderKind, Orders, engage, gather, target_lock, turret};
use crate::ids::ObjectId;
use crate::jitter::{self, Jitter, Wait};
use crate::mover::Mover;
use crate::object::Object;
use crate::shroud::{self, Member};
use crate::{aircraft, combat, tether, toggle};

/// Phase 5a (`docs/movement.md > 4`): for every unit before `first_new`, in id order, complete the current order if its
/// behaviour is done, start queued orders until one is still running, and run that behaviour, or the idle one, for the
/// tick; then its turret's behaviour, if it has a turret (`turret`). The behaviours write the unit's goal
/// (`Mover::goal`), the target its attack engages (`AttackState::target`) and its turret's LockedTarget, and read
/// `Mover::status`, which phase 5d set last tick. Everything they read of other objects comes from one snapshot,
/// `world`, taken from `objects` just before: the positions the last tick left and the vision of its phase 5f. Returns
/// the units that channel Shroud as the phase leaves them, in id order, for their clouds
/// (`crate::shroud::Clouds::update`), and the orders the phase dropped at their turn, refused then, in id order
/// (`Unit::dropped`), for their `SimEvent::OrderDropped`.
///
/// An illusion mirrors its parent's channel (`crate::mirage`): a channel that started in this phase gives the illusion
/// a Shroud order of its own, in place of its orders, which ends when its parent channels no more (`super::shroud`),
/// the parent, made before it, having had its turn. Placeholder (not in the design): an illusion made in the tick its
/// parent starts channelling, which has no turn in it, doesn't mirror that channel.
pub(crate) fn update(
    objects: &mut BTreeMap<ObjectId, Object>,
    first_new: ObjectId,
    world: &World,
    reach: &mut Reach,
) -> (Vec<Member>, Vec<(ObjectId, OrderKind)>) {
    reach.begin_tick();
    let mut channelling = Vec::new();
    let mut dropped = Vec::new();
    // `factions/colonists/units/drone.md > Patch Occupancy (one Drone per patch)`: in id order within the tick.
    let mut claims = gather::Claims::default();
    for o in objects.range_mut(..first_new).map(|(_, o)| o) {
        // The record of the enemy that hit it while idle lasts to its next turn here, idle or not
        // (`systems/controls/behaviors.md > BaseAutoTargeting > Responding to attack while idle`).
        let attacked_by = o.attacked_by.take();
        // Not an aircraft out of ammo (`crate::aircraft::armed`): it picks no target and lets go of the one it
        // engaged, as a unit behind its shield. One on an Airfield's slot holds fire too (`Unit::weapons`),
        // until an order lifts it off, in this tick for an order that starts in it (`Unit::take_off`).
        // Nor a unit locked in its relay, which attacks nothing of its own (`crate::relay`).
        let may_attack = toggle::allows_attack(o) && aircraft::armed(o) && !crate::relay::locked_in(o);
        let picks_own = crate::relay::armed(o);
        let suppressed = crate::suppress::may_cast(o).is_err();
        // Its weapon and its top speed, at its owner's levels, with its Inspire's.
        let mut slots = combat::WeaponSlots::default();
        let weapons = combat::weapons(o, world.research, &mut slots);
        let movement = o.movement_ref(world.research, &mut None).copied();
        let converting = toggle::holds_still(o);
        let tethered = tether::holds(o);
        // Where it counts as being, as the snapshot has the others (`World::new`): a Glider past the map's edge
        // at the nearest edge tile. Its flight reads its true position (`movement::glider`).
        let pos = o.map_pos(world.map);
        // A falling unit holds its orders until it lands (`crate::paradrop`), as a launching one does (below).
        // So does one in a Transport's delay, until it arrives (`crate::transport`).
        // And one in stasis, whose orders are kept for afterwards (`crate::stasis`), and one disabled
        // (`crate::disable`): none of them can act (`crate::acts::can_act`).
        let falling = !crate::acts::can_act(o);
        // Its parent's channel, for an illusion: the parent's turn came first.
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
        // The start jitter (`crate::jitter`): the walk a marked unit carries on with if it sets off in this turn, a new
        // order to start or the one it began while marked still to set off on.
        mover.jitter.went = false;
        let walk =
            (mover.jitter.marked && (mover.jitter.fresh || !orders.queue.is_empty())).then(|| Jitter::snapshot(mover));
        let mut unit = Unit {
            id: o.id,
            owner: o.owner,
            kind: o.kind,
            pos,
            facing: o.facing,
            mover,
            weapons,
            moves_by: movement,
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
            suppressed,
            mirrors: parent_channel.map(|channel| channel.is_some()),
            picks_own,
            dropped: Vec::new(),
        };
        reach.begin_unit();
        update_unit(orders, &mut unit, world, &mut claims, reach);
        set_off(unit.mover, unit.id, walk, world);
        let backs_off = orders.current.as_ref().and_then(engage::backing_off_from);
        turret::run(&mut unit, backs_off, world);
        dropped.extend(unit.dropped.drain(..).map(|kind| (unit.id, kind)));
        o.landing = unit.landing;
        channelling.extend(shroud::member(o));
    }
    (channelling, dropped)
}

/// The start jitter at the end of a unit's turn (`crate::jitter`): a unit that set off on an order in it
/// (`Mover::go_to` while `Jitter::fresh`) loses its mark and draws its wait; it carries on with `walk`, its movement as
/// the turn found it, until the wait ends.
fn set_off(mover: &mut Mover, id: ObjectId, walk: Option<Mover>, world: &World) {
    let state = &mut mover.jitter;
    if !std::mem::take(&mut state.went) {
        return;
    }
    state.marked = false;
    state.fresh = false;
    let wait = world.jitter_seed.map_or(0, |seed| jitter::draw(seed, world.tick, id));
    state.wait = walk.filter(|_| wait > 0).map(|walk| {
        Box::new(Wait {
            until: world.tick + wait,
            walk,
        })
    });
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
            // No order left: the unit keeps its last move's outcome, and looks after itself. A Target Lock left
            // without its order ends (`target_lock`).
            unit.end_target_lock();
            // Its moves of its own are no set-off on an order (`crate::jitter`).
            unit.mover.jitter.fresh = false;
            // An armed Prism picks its own targets in phase 5e, as a structure does (`crate::relay`).
            if !unit.picks_own {
                engage::idle(unit, &mut orders.auto, world);
            }
            return;
        };
        orders.auto = Auto::default();
        // An order begun while marked: its first leg is the unit's set-off (`crate::jitter`).
        unit.mover.jitter.fresh = unit.mover.jitter.marked;
        let state = start(&order, unit, world);
        orders.current = Some(ActiveOrder {
            order,
            since: world.tick,
            state,
        });
    }
}

/// A behaviour begins (`systems/controls/behaviors.md`): its state as it starts. [`run`] follows in the same tick.
pub(super) fn start(order: &Order, unit: &mut Unit, world: &World) -> Behaviour {
    // An aircraft on an Airfield's slot takes off for any order but its flight home to that Airfield (
    // any order lifts it off, in 1 s: `crate::landing::take_off`): it is an air target from here on, and
    // the order runs from here too, its rise holding it still meanwhile (`Mover::rise`).
    unit.take_off(order.kind);
    // `systems/controls/command_behaviors.md > AttackingObject`, `> AttackingLocation`, `> StoppingBehavior` 2;
    // `systems/controls/commands.md > TurretCommandState`, `> When a lock ends`. The attack engages the order's target
    // and an Attack Ground its location; every other order disengages it, and whatever the unit had acquired by itself.
    // A Stop also clears the turret's LockedTarget, and the turret then scans in this very tick (`update`'s
    // `turret::run`), the unit idle by then; every other order leaves it as it is.
    match order.kind {
        OrderKind::AttackGround(at) => unit.engage_ground(at),
        OrderKind::Attack(id) => unit.engage(Some(id)),
        OrderKind::Stop => {
            unit.engage(None);
            unit.lock(None);
        }
        _ => unit.engage(None),
    }
    // `factions/gdo/units/rocketman.md > Target Lock`: every order's start ends a Target Lock under way, and a Target
    // Lock's begins its own (`target_lock`).
    match order.kind {
        OrderKind::TargetLock(target) => target_lock::start(unit, target),
        _ => unit.end_target_lock(),
    }
    order.start_kind(unit, world)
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
    let mut cx = Run {
        auto,
        unit,
        world,
        claims,
        reach,
        first: active.since == world.tick,
    };
    active.order.run_kind(&mut active.state, &mut cx)
}
