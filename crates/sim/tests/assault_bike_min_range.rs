//! The Assault Bike's turret and its MinRange (`factions/syndicate/units/assault_bike.md`; the test reads its Range
//! and MinRange as 5 and 1 grid units, from the Bike's centre): the scan never locks an enemy inside MinRange, and
//! drops the lock of one that comes inside it (`systems/controls/behaviors.md > TurretAutonomousScanning`;
//! `systems/controls/commands.md > TurretCommandState > When a lock ends`).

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

/// An Assault Bike (player 1, id 1) drives east along y = 400 from x = 200 on a Move; four ticks run it up to its top
/// speed (12 su a tick), and it veers (about 17°) round the Drone beside its start. Three unarmed enemy Drones of
/// player 2: [`NEAR`] at (260, 420), 41 su from the Bike's centre to its shape at tick 2 and ahead of it, so inside its
/// MinRange (64 su) with part of it in the turret's arc; [`AHEAD`] at (800, 400); [`BESIDE`] at (700, 470), ordered at
/// tick 56 to walk to (750, 372), across the road ahead of the Bike.
///
/// By hand, from the distances this test reads (the gap from the Bike's centre to the Drone's shape; a tick's scan sees
/// the positions the tick before ended with):
/// - NEAR is inside MinRange from tick 2 to tick 47 (64 su at tick 48), and the Bike never locks it, at any tick.
/// - BESIDE's gap is 323 su at tick 51's end and 312 at tick 52's, so within Range (320 su) from tick 53's scan: the
///   Bike locks it in tick 53, with nothing locked before, and keeps it, and launches a mortar shell at it (at tick 62)
///   before it is dropped.
/// - BESIDE's gap is 72 su at tick 75's end and 61 at tick 76's, inside MinRange: in tick 77 the lock is dropped, and
///   the turret locks AHEAD, 101 su off (beyond MinRange, within Range, in the arc: it swings from -2° to 6°).
#[test]
fn an_assault_bike_never_locks_an_enemy_inside_its_min_range_and_drops_one_that_comes_inside() {
    let open = "................................\n".repeat(24);
    let v = Vec2::new;
    let mut t = ScenarioBuilder::new(&open).start();
    t.spawn_unit_at(1, ObjectKind::AssaultBike, P1, v(200.0, 400.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, v(260.0, 420.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, v(800.0, 400.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, v(700.0, 470.0))
        .order_at(2, P1, &[BIKE], OrderKind::Move(Target::Point(v(1800.0, 400.0))), false)
        .order_at(
            56,
            P2,
            &[BESIDE],
            OrderKind::Move(Target::Point(v(750.0, 372.0))),
            false,
        )
        .run_until(1);
    let (min, range) = (gu(1.0), gu(5.0));
    assert!(distance(&t, NEAR) < min, "NEAR starts inside MinRange");
    while t.sim().tick() < 77 {
        t.step();
        let tick = t.sim().tick();
        assert_ne!(locked(&t), Some(NEAR), "tick {tick}: it never locks NEAR");
        if tick < 48 {
            assert!(distance(&t, NEAR) < min, "tick {tick}: NEAR is inside MinRange");
        }
        match tick {
            ..53 => assert_eq!(locked(&t), None, "tick {tick}"),
            53..77 => {
                assert_eq!(locked(&t), Some(BESIDE), "tick {tick}: BESIDE, in reach");
                assert!(distance(&t, BESIDE) < range, "tick {tick}");
            }
            _ => {}
        }
        if tick == 52 {
            assert!(
                (311.0..313.0).contains(&distance(&t, BESIDE)),
                "{}",
                distance(&t, BESIDE)
            );
        }
        if tick == 75 {
            assert!(distance(&t, BESIDE) > min, "{}", distance(&t, BESIDE));
        }
    }
    assert!(distance(&t, BESIDE) < min, "tick 76's end: {}", distance(&t, BESIDE));
    let ahead = distance(&t, AHEAD);
    assert!(ahead > min && ahead < range, "AHEAD is a valid target: {ahead}");
    assert_eq!(
        locked(&t),
        Some(AHEAD),
        "tick 77: BESIDE dropped, AHEAD locked in the same tick"
    );
    let fired = shots_at(&t, BESIDE);
    assert!(
        !fired.is_empty() && fired.iter().all(|&tick| (53..77).contains(&tick)),
        "{fired:?}"
    );
    assert!(shots_at(&t, NEAR).is_empty(), "it never fires at NEAR");
}
