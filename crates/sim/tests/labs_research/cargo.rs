//! The Supply Chopper's hold following Expanded Cargo Bay (`factions/gdo/structures/propulsion_labs.md > Research >
//! Expanded Cargo Bay`, `factions/gdo/units/supply_chopper.md > Cargo`): eight infantry instead of four, at once for
//! every chopper, a vehicle still filling it alone.

use super::*;
use sc_sim::OrderKind;

const CHOPPER: ObjectKind = ObjectKind::SupplyChopper;
const PEACEKEEPER: ObjectKind = ObjectKind::Peacekeeper;
/// Where the Chopper hovers at the start.
const HOVER: Vec2 = Vec2::new(600.0, 600.0);

fn point(x: f32, y: f32) -> SpawnAt {
    SpawnAt::Point(Vec2::new(x, y))
}

/// Player 1, the GDO, on a flat 40 × 24 map, auto-targeting off, tick 1 run: its Chopper (1) hovering at [`HOVER`], and
/// `units` of its own in a column west of it, the k-th (from 0) at (400, 520 + 60 k), ids 2 on.
fn chopper_and(units: &[ObjectKind]) -> TestSim {
    let mut scenario = ScenarioBuilder::new(&flat(40, 24))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Gdo)
        .spawn(CHOPPER, Some(P1), point(HOVER.x, HOVER.y));
    for (k, &kind) in units.iter().enumerate() {
        scenario = scenario.spawn(kind, Some(P1), point(400.0, 520.0 + 60.0 * k as f32));
    }
    let mut t = scenario.start();
    t.without_auto_targeting();
    run_checked(&mut t, 1);
    t
}

fn enter(units: &[ObjectId], carrier: ObjectId) -> Command {
    Command::Order {
        units: units.to_vec(),
        kind: OrderKind::Enter(carrier),
        queue: false,
    }
}

fn aboard(t: &TestSim, carrier: ObjectId) -> Vec<ObjectId> {
    t.sim().passengers(carrier).iter().map(|held| held.object.id).collect()
}

fn is_idle(t: &TestSim, id: ObjectId) -> bool {
    let o = t.sim().object(id).unwrap_or_else(|| panic!("{id:?} is on the map"));
    o.orders.as_ref().is_some_and(|orders| orders.is_idle())
}

/// Whether carrier `id` is in the air, risen from its spot.
fn flying(t: &TestSim, id: ObjectId) -> bool {
    let o = t.sim().object(id).expect("the carrier");
    o.landing.is_none() && o.mover.as_ref().is_some_and(|mover| mover.rise.is_none())
}

fn step_until(t: &mut TestSim, ticks: Tick, what: &str, done: impl Fn(&TestSim) -> bool) {
    let end = t.sim().tick() + ticks;
    while !done(t) {
        assert!(t.sim().tick() < end, "{what}: not by tick {end}\n{}", t.ascii(None));
        step_checked(t);
    }
}

/// `units` sent onto `carrier` in the next tick, run until all are aboard and it has taken off again.
fn board(t: &mut TestSim, units: &[ObjectId], carrier: ObjectId) {
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, enter(units, carrier));
    step_until(t, 800, "they board", |t| {
        units.iter().all(|unit| aboard(t, carrier).contains(unit))
    });
    step_until(t, 200, "it takes off", |t| flying(t, carrier));
}

/// With Expanded Cargo Bay, nine Peacekeepers sent onto the Chopper: eight board, the ninth's Enter ends, full, and it
/// idles outside; the Chopper takes off with the eight.
#[test]
fn eight_peacekeepers_board_and_a_ninth_stays_out() {
    let mut t = chopper_and(&[PEACEKEEPER; 9]);
    let chopper = ObjectId(1);
    let pks: Vec<ObjectId> = (2..11).map(ObjectId).collect();
    assert_eq!(t.sim().room(chopper), 4);
    grant(&mut t, Tech::ExpandedCargoBay);
    assert_eq!(t.sim().room(chopper), 8, "at once, for a chopper already on the map");
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, enter(&pks, chopper));
    step_until(&mut t, 800, "eight aboard", |t| aboard(t, chopper).len() == 8);
    step_until(&mut t, 200, "it takes off", |t| flying(t, chopper));
    let outside: Vec<ObjectId> = pks.iter().copied().filter(|&pk| t.sim().object(pk).is_some()).collect();
    assert_eq!(outside.len(), 1, "a ninth outside");
    step_until(&mut t, 200, "the ninth idles", |t| is_idle(t, outside[0]));
    let full = (t.events().iter()).any(|(_, e)| {
        matches!(*e, SimEvent::EnterFailed { unit, target, full: true } if unit == outside[0] && target == chopper)
    });
    assert!(full, "its Enter ended for want of room");
    assert_eq!(aboard(&t, chopper).len(), 8);
}

/// A Chopper carrying four when Expanded Cargo Bay completes takes four more.
#[test]
fn a_chopper_carrying_four_takes_four_more() {
    let mut t = chopper_and(&[PEACEKEEPER; 8]);
    let chopper = ObjectId(1);
    let pks: Vec<ObjectId> = (2..10).map(ObjectId).collect();
    board(&mut t, &pks[..4], chopper);
    assert_eq!(t.sim().room(chopper), 0, "full");
    grant(&mut t, Tech::ExpandedCargoBay);
    assert_eq!(t.sim().room(chopper), 4);
    board(&mut t, &pks[4..], chopper);
    let mut all = aboard(&t, chopper);
    all.sort();
    assert_eq!(all, pks, "all eight aboard");
}

/// With Expanded Cargo Bay, a Raptor still fills the Chopper alone: a Peacekeeper's Enter after it ends, and the
/// Raptor stays the only one aboard.
#[test]
fn a_vehicle_still_fills_it_alone() {
    let mut t = chopper_and(&[ObjectKind::Raptor, PEACEKEEPER]);
    let (chopper, raptor, pk) = (ObjectId(1), ObjectId(2), ObjectId(3));
    grant(&mut t, Tech::ExpandedCargoBay);
    board(&mut t, &[raptor], chopper);
    assert_eq!(t.sim().room(chopper), 0, "full");
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, enter(&[pk], chopper));
    step_until(&mut t, 400, "the Peacekeeper's Enter ends", |t| is_idle(t, pk));
    assert_eq!(aboard(&t, chopper), [raptor], "the vehicle alone");
}
