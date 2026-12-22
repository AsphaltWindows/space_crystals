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
/// frames a second (`core/scale.md > SimulationFrame`). It accelerates to its top speed (6 su a tick) and veers round the
/// Drone beside its start: its step aside starts a tick's travel ahead of the Drone, so it meets NEAR early in the
/// veer, and its pressed creep (`systems/units.md > UnitCollision`: contact and a graze, no lookahead) scrapes it round
/// NEAR until it has turned to about -17°, free about 2.1 s after it meets it. Three unarmed enemy Drones of player 2:
/// [`NEAR`] at (260, 420), 41 su from the Bike's centre to its shape at tick 4 and ahead of it, so inside its MinRange
/// (96 su) with part of it in the turret's arc; [`AHEAD`] at (800, 400); [`BESIDE`] at (700, 470), ordered at 3.5 s
/// (tick 112) to walk to (750, 372), across the road ahead of the Bike.
///
/// By hand, from the distances this test reads (the gap from the Bike's centre to the Drone's shape; a tick's scan sees
/// the positions the tick before ended with):
/// - NEAR is inside MinRange from tick 4 to tick 116 (99 su at tick 117), and the Bike never locks it, at any tick.
/// - BESIDE's gap is 385.7 su at tick 106's end and 379.9 at tick 107's, so within Range (384 su) from tick 108's
///   scan: the Bike locks it in tick 108, with nothing locked before, and keeps it, and launches a mortar shell at it
///   before it is dropped.
/// - BESIDE's gap is 96.5 su at tick 161's end and 90.5 at tick 162's, inside MinRange: in tick 163 the lock is
///   dropped, and the turret locks AHEAD, 135 su off (beyond MinRange, within Range, in the arc).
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
        .order_at(
            112,
            P2,
            &[BESIDE],
            OrderKind::Move(Target::Point(v(750.0, 372.0))),
            false,
        )
        .run_until(1);
    let (min, range) = (gu(1.5), gu(6.0));
    assert!(distance(&t, NEAR) < min, "NEAR starts inside MinRange");
    while t.sim().tick() < 163 {
        t.step();
        let tick = t.sim().tick();
        assert_ne!(locked(&t), Some(NEAR), "tick {tick}: it never locks NEAR");
        if tick < 117 {
            assert!(distance(&t, NEAR) < min, "tick {tick}: NEAR is inside MinRange");
        }
        match tick {
            ..108 => assert_eq!(locked(&t), None, "tick {tick}"),
            108..163 => {
                assert_eq!(locked(&t), Some(BESIDE), "tick {tick}: BESIDE, in reach");
                assert!(distance(&t, BESIDE) < range, "tick {tick}");
            }
            _ => {}
        }
        if tick == 107 {
            assert!(
                (379.0..381.0).contains(&distance(&t, BESIDE)),
                "{}",
                distance(&t, BESIDE)
            );
        }
        if tick == 161 {
            assert!(distance(&t, BESIDE) > min, "{}", distance(&t, BESIDE));
        }
    }
    assert!(distance(&t, BESIDE) < min, "tick 163's end: {}", distance(&t, BESIDE));
    let ahead = distance(&t, AHEAD);
    assert!(ahead > min && ahead < range, "AHEAD is a valid target: {ahead}");
    assert_eq!(
        locked(&t),
        Some(AHEAD),
        "tick 163: BESIDE dropped, AHEAD locked in the same tick"
    );
    let fired = shots_at(&t, BESIDE);
    assert!(
        !fired.is_empty() && fired.iter().all(|&tick| (108..163).contains(&tick)),
        "{fired:?}"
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
/// (350, 400), inside its MinRange: it backs off from A (`systems/controls/command_behaviors.md > AttackingObject >
/// Target inside MinRange`), and as it can't turn on the spot it drives straight on, east, in ticks 2 to 46, its turret
/// locked on A throughout (`systems/controls/commands.md > TurretCommandState > When a lock ends`). Its 40° arc allows
/// it no shot as it backs off: A stays behind it, and the turret, turning towards A, is held at the arc's edge (20°)
/// from tick 6, so it fires nothing, though A is clear of MinRange from tick 24 (100 su off). C (id 3), an enemy Drone
/// walking south from (680, 270) from tick 2, is in the arc (its centre within 20° of the Bike's heading), in reach and
/// beyond MinRange from tick 27 to the back-off's end, and is never locked.
#[test]
fn an_assault_bike_backing_off_from_its_attack_s_target_keeps_its_lock_on_it_and_its_arc_allows_it_no_shot() {
    let open = "................................\n".repeat(24);
    let v = Vec2::new;
    let (a, c) = (ObjectId(2), ObjectId(3));
    let mut t = ScenarioBuilder::new(&open).start();
    t.spawn_unit_at(1, ObjectKind::AssaultBike, P1, v(400.0, 400.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, v(350.0, 400.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, v(680.0, 270.0))
        .order_at(2, P1, &[BIKE], OrderKind::Attack(a), false)
        .order_at(2, P2, &[c], OrderKind::Move(Target::Point(v(680.0, 1400.0))), false)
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
            if tick >= 6 {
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
        (2..=46).collect::<Vec<Tick>>(),
        "it backs off in ticks 2 to 46"
    );
    assert_eq!(clear, Some(24), "A is clear of MinRange from tick 24");
    let crossed: Vec<Tick> = crossing.into_iter().filter(|tick| backing.contains(tick)).collect();
    assert_eq!(
        crossed,
        (27..=46).collect::<Vec<Tick>>(),
        "C in the arc, in reach and beyond MinRange in the back-off"
    );
    let fired = [shots_at(&t, a), shots_at(&t, c)].concat();
    assert!(
        fired.iter().all(|tick| !backing.contains(tick)),
        "nothing fired in the back-off: {fired:?}"
    );
}
