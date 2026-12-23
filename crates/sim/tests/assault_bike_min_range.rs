//! The Assault Bike's turret and its MinRange (`factions/syndicate/units/assault_bike.md`; the tests read its Range
//! and MinRange as 6 and 1 grid units, from the Bike's centre, and its turret's arc as 40°): the scan never locks an
//! enemy inside MinRange, and drops the lock of one that comes inside it (`systems/controls/behaviors.md >
//! TurretAutonomousScanning`; `systems/controls/commands.md > TurretCommandState > When a lock ends`); backing off from
//! an Attack's target inside MinRange, the Bike keeps its lock on it (`systems/controls/command_behaviors.md >
//! AttackingObject > Target inside MinRange`).

use sc_sim::math::{vector_angle, wrap_angle};
use sc_sim::orders::Behaviour;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{ObjectId, ObjectKind, OrderKind, PlayerId, Shape, SimEvent, Target, Tick, Vec2, gu};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const BIKE: ObjectId = ObjectId(1);
/// An enemy Drone beside the Bike's start, inside its MinRange.
const NEAR: ObjectId = ObjectId(2);
/// An enemy Drone ahead, 400 su east and 0 off the road.
const AHEAD: ObjectId = ObjectId(3);
/// An enemy Drone 70 su south of the road, the first the Bike locks.
const BESIDE: ObjectId = ObjectId(4);

/// From the Bike's centre to `target`'s shape, as a Range is measured (`Shape::range_to`).
fn distance(t: &TestSim, target: ObjectId) -> f32 {
    let shape = |id| Shape::of(t.sim().object(id).expect("exists"));
    shape(BIKE).range_to(&shape(target))
}

fn locked(t: &TestSim) -> Option<ObjectId> {
    t.sim()
        .object(BIKE)
        .unwrap()
        .attack
        .as_ref()
        .unwrap()
        .turret
        .unwrap_or_default()
        .locked
}

fn shots_at(t: &TestSim, target: ObjectId) -> Vec<Tick> {
    (t.events().iter())
        .filter_map(|&(tick, ref e)| match *e {
            SimEvent::ProjectileLaunched {
                shooter, target: hit, ..
            } if shooter == BIKE && hit == Some(target) => Some(tick),
            _ => None,
        })
        .collect()
}

/// An Assault Bike (player 1, id 1) drives east along y = 400 from x = 200 on a Move ordered at 0.125 s (tick 4), at 32
/// frames a second (`core/scale.md > SimulationFrame`). It accelerates to its top speed (12 su a tick) and veers round
/// the Drone beside its start. Three unarmed enemy Drones of player 2: [`NEAR`] at (260, 420), 41 su from the Bike's
/// centre to its shape at tick 4 and ahead of it, so inside its MinRange (96 su) with part of it in the turret's arc;
/// [`AHEAD`] at (800, 400); [`BESIDE`] at (700, 470), 70 su off the road.
///
/// By the distances this test reads (the gap from the Bike's centre to the Drone's shape; a tick's scan sees the
/// positions the tick before ended with):
/// - NEAR is inside MinRange at the start, and the Bike never locks it, at any tick.
/// - At every tick the Drone the turret holds locked was beyond MinRange in the scan, and a lock whose Drone came
///   inside MinRange is dropped in that tick, whichever Drone the turret took.
/// - The Bike drives past both, so it locks one of them first and fires a mortar shell at it.
#[test]
fn an_assault_bike_never_locks_an_enemy_inside_its_min_range_and_drops_one_that_comes_inside() {
    let open = "................................\n".repeat(24);
    let v = Vec2::new;
    let mut t = ScenarioBuilder::new(&open).start();
    t.spawn_unit_at(1, ObjectKind::AssaultBike, P1, v(200.0, 400.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, v(260.0, 420.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, v(800.0, 400.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, v(700.0, 470.0))
        .order_at(4, P1, &[BIKE], OrderKind::Move(Target::Point(v(1800.0, 400.0))), false)
        .run_until(1);
    let (min, range) = (gu(1.5), gu(6.0));
    assert!(distance(&t, NEAR) < min, "NEAR starts inside MinRange");
    let ids = [NEAR, AHEAD, BESIDE];
    let gaps = |t: &TestSim| ids.map(|id| distance(t, id));
    let (mut prev, mut was, mut dropped) = (gaps(&t), None, false);
    for _ in 0..200 {
        t.step();
        let tick = t.sim().tick();
        let now = locked(&t);
        assert_ne!(now, Some(NEAR), "tick {tick}: it never locks NEAR");
        if let Some(id) = now {
            let k = ids.iter().position(|&other| other == id).expect("one of the Drones");
            assert!(
                prev[k] >= min,
                "tick {tick}: {id:?} locked from {} su, inside MinRange",
                prev[k]
            );
            assert!(
                prev[k] < range,
                "tick {tick}: {id:?} locked from {} su, beyond Range",
                prev[k]
            );
        }
        if let Some(id) = was.filter(|&id| now != Some(id)) {
            let k = ids.iter().position(|&other| other == id).expect("one of the Drones");
            dropped |= prev[k] < min;
        }
        was = now;
        prev = gaps(&t);
    }
    assert!(dropped, "a lock was dropped as its Drone came inside MinRange");
    assert!(
        !shots_at(&t, AHEAD).is_empty() || !shots_at(&t, BESIDE).is_empty(),
        "it fires at the one it locked"
    );
    assert!(shots_at(&t, NEAR).is_empty(), "it never fires at NEAR");
}

/// Whether the Bike's Attack backs off from its target (`AttackOrder::backing_off`).
fn backing_off(t: &TestSim) -> bool {
    let orders = t.sim().object(BIKE).unwrap().orders.as_ref().unwrap();
    let state = orders.current.as_ref().map(|active| &active.state);
    matches!(state, Some(Behaviour::Attack(s)) if s.backing_off.is_some())
}

/// The Bike at (400, 400), facing east, ordered at tick 2 to attack A (id 2), an enemy Drone standing behind it at
/// (340, 400), 6 su clear of its rear, inside its MinRange: it backs off from A
/// (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`), and as it can't turn on the
/// spot it drives straight on, east, in ticks 2 to 20, its turret locked on A throughout
/// (`systems/controls/commands.md > TurretCommandState > When a lock ends`). Its 40° arc allows it no shot as it backs
/// off: A stays behind it, and the turret, turning towards A, is held at the arc's edge (20°) from tick 3, so it fires
/// nothing, though A is clear of MinRange from tick 12 (96 su off). C (id 3), an enemy Drone walking south from
/// (700, 330) from tick 2, is in the arc (its centre within 20° of the Bike's heading), in reach and beyond MinRange
/// for most of the back-off to its end, and is never locked.
#[test]
fn an_assault_bike_backing_off_from_its_attack_s_target_keeps_its_lock_on_it_and_its_arc_allows_it_no_shot() {
    let open = "................................\n".repeat(24);
    let v = Vec2::new;
    let (a, c) = (ObjectId(2), ObjectId(3));
    let mut t = ScenarioBuilder::new(&open).start();
    t.spawn_unit_at(1, ObjectKind::AssaultBike, P1, v(400.0, 400.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, v(340.0, 400.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, v(700.0, 330.0))
        .order_at(2, P1, &[BIKE], OrderKind::Attack(a), false)
        .order_at(2, P2, &[c], OrderKind::Move(Target::Point(v(700.0, 1400.0))), false)
        .run_until(1);
    let (min, range, edge) = (gu(1.5), gu(6.0), 20f32.to_radians());
    assert!(distance(&t, a) < min, "A starts inside MinRange: {}", distance(&t, a));
    assert_eq!(t.sim().object(BIKE).unwrap().facing, 0.0, "the Bike faces east");
    let (mut backing, mut crossing, mut clear) = (vec![], vec![], None);
    while t.sim().tick() < 47 {
        t.step();
        let tick = t.sim().tick();
        let bike = t.sim().object(BIKE).unwrap();
        let turret = bike.attack.as_ref().unwrap().turret.unwrap_or_default();
        let bearing = wrap_angle(vector_angle(t.pos(3) - t.pos(1)) - bike.facing);
        let (to_a, to_c) = (distance(&t, a), distance(&t, c));

        assert_ne!(turret.locked, Some(c), "tick {tick}: C is never locked");
        if bearing.abs() <= edge && (min..=range).contains(&to_c) {
            crossing.push(tick);
        }
        if backing_off(&t) {
            backing.push(tick);
            assert_eq!(
                turret.locked,
                Some(a),
                "tick {tick}: the turret keeps A through the back-off"
            );
            assert!(bike.facing.abs() < 1e-4, "tick {tick}: it drives straight on, east");
            if tick >= 3 {
                let held = turret.facing.abs();
                assert!(
                    (held - edge).abs() < 1e-4,
                    "tick {tick}: the turret at {}°",
                    held.to_degrees()
                );
            }
            if to_a >= min {
                clear.get_or_insert(tick);
            }
        }
    }
    assert_eq!(
        backing,
        (2..=20).collect::<Vec<Tick>>(),
        "it backs off in ticks 2 to 20"
    );
    assert_eq!(clear, Some(12), "A is clear of MinRange from tick 12");
    let crossed: Vec<Tick> = crossing.into_iter().filter(|tick| backing.contains(tick)).collect();
    assert!(
        crossed.len() >= 5 && crossed.contains(&20),
        "C in the arc, in reach and beyond MinRange in the back-off: {crossed:?}"
    );
    let fired = [shots_at(&t, a), shots_at(&t, c)].concat();
    assert!(
        fired.iter().all(|tick| !backing.contains(tick)),
        "nothing fired in the back-off: {fired:?}"
    );
}
