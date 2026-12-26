//! A unit's turret's behaviour in phase 5a (`super`), and what the base's behaviours set of it, on the test
//! turret units (`combat::turret::testing`): plan U1's acceptance of the scan (`systems/controls/behaviors.md >
//! TurretAutonomousScanning`), its order, MinRange skip and facing; the retention rule
//! (`systems/controls/commands.md > TurretCommandState`), and when a lock ends (answering:
//! `systems/controls/commands.md > TurretCommandState > When a lock ends`); a Move's scan, which never stops the base;
//! an Attack, a Hold and a Stop.

use glam::Vec2;

use crate::combat::inside_min_range;
use crate::combat::turret::testing::{
    GUN, TURRET_UNIT, current, facing_degrees, locked, open, shots, toward, turret, turret_of, turret_unit,
};
use crate::command::DebugCommand;
use crate::defs::{AttackAttrs, ObjectKind, TurretAttrs};
use crate::ids::{ObjectId, PlayerId};
use crate::orders::{Behaviour, OrderKind, Target};
use crate::shape::Shape;
use crate::testing::{ScenarioBuilder, TestSim};
use crate::units::{Tick, gu};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const UNIT: ObjectId = ObjectId(1);

/// An enemy to place: its kind, and where (or its offset from the turret unit).
type Enemy = (ObjectKind, Vec2);

/// From the centre of `a` to the shape of `b`, along the line to its centre, as a Range and a MinRange are measured
/// for a target (`systems/combat.md > Range Measurement`).
fn distance(t: &TestSim, a: ObjectId, b: ObjectId) -> f32 {
    let shape = |id| Shape::of(t.sim().object(id).expect("exists"));
    shape(a).line_range_to(&shape(b))
}

/// What unit `id`'s base engages (`AttackState::target`).
fn engaged(t: &TestSim, id: ObjectId) -> Option<ObjectId> {
    t.sim().object(id).unwrap().attack.as_ref().unwrap().target
}

/// A test turret unit at `at` facing east, and player 2's `enemies` placed around it (ids from 2 on, in order), on a
/// field of `wide` × 10 open tiles; the sim is at tick 1, after the spawns, and nothing is ordered yet.
fn field(wide: usize, at: Vec2, enemies: &[Enemy]) -> TestSim {
    let mut t = ScenarioBuilder::new(&open(wide, 10)).start();
    t.spawn_unit_at(1, TURRET_UNIT, P1, at);
    for &(kind, pos) in enemies {
        t.spawn_unit_at(1, kind, P2, pos);
    }
    t.run_until(1);
    assert_eq!(facing_degrees(&t, UNIT), 0.0, "it starts facing east");
    t
}

/// The enemy that a turret of `attrs` locks in its first tick, holding position (its base engages nothing,
/// `orders::engage::hold`) at the centre of the field with `enemies` around it, each a kind and its centre's offset
/// from the unit's: their ids are 2 on, in order.
fn first_lock(attrs: TurretAttrs, enemies: &[Enemy]) -> Option<u32> {
    let _def = turret_unit(attrs, GUN);
    let at = Vec2::new(500.0, 320.0);
    let placed: Vec<_> = enemies.iter().map(|&(kind, offset)| (kind, at + offset)).collect();
    let mut t = field(16, at, &placed);
    t.order_at(2, P1, &[UNIT], OrderKind::Hold, false).step();
    locked(&t, UNIT).map(|id| id.0)
}

/// Plan U1's acceptance: the scan's order (`systems/controls/behaviors.md > TurretAutonomousScanning > Target Selection
/// Priority`). The adjacent enemy 5° to the side beats one at max range straight ahead. The test gun reaches 192 su.
#[test]
fn a_turret_s_scan_takes_the_threatening_then_the_least_rotation_then_the_closest() {
    let (drone, peacekeeper) = (ObjectKind::Drone, ObjectKind::Peacekeeper);
    let full = turret(360.0, 12.0);
    let ninety = turret(90.0, 10.0);
    let off = |degrees: f32, distance: f32| toward(Vec2::ZERO, degrees, distance);
    let rows: Vec<(&str, TurretAttrs, Vec<Enemy>, Option<u32>)> = vec![
        (
            "the design's example: one step, the closer",
            full,
            vec![(drone, off(0.0, 234.0)), (drone, off(5.0, 47.5))],
            Some(3),
        ),
        (
            "less rotation beats nearer",
            full,
            vec![(drone, off(70.0, 60.0)), (drone, off(10.0, 200.0))],
            Some(3),
        ),
        (
            "45° is the first step's",
            full,
            vec![(drone, Vec2::new(100.0, 100.0)), (drone, Vec2::new(150.0, 0.0))],
            Some(2),
        ),
        (
            "just over 45° is the second step's",
            full,
            vec![(drone, Vec2::new(100.0, 101.0)), (drone, Vec2::new(150.0, 0.0))],
            Some(3),
        ),
        (
            "threatening first",
            full,
            vec![(drone, off(0.0, 60.0)), (peacekeeper, off(150.0, 150.0))],
            Some(3),
        ),
        (
            "ties: the lowest id",
            full,
            vec![(drone, Vec2::new(110.0, 50.0)), (drone, Vec2::new(110.0, -50.0))],
            Some(2),
        ),
        (
            "ties the other way round",
            full,
            vec![(drone, Vec2::new(110.0, -50.0)), (drone, Vec2::new(110.0, 50.0))],
            Some(2),
        ),
        ("out of range: inactive", full, vec![(drone, off(0.0, 243.0))], None),
        (
            "out of the arc, though threatening",
            ninety,
            vec![(peacekeeper, off(60.0, 80.0)), (drone, off(40.0, 150.0))],
            Some(3),
        ),
        (
            "nothing in the arc: inactive",
            ninety,
            vec![(drone, off(90.0, 80.0)), (drone, off(-120.0, 80.0))],
            None,
        ),
    ];
    for (name, attrs, enemies, locks) in rows {
        assert_eq!(first_lock(attrs, &enemies), locks, "{name}");
    }
}

/// `systems/controls/behaviors.md > TurretAutonomousScanning > Target Selection Priority` 2. A 360° turret holding
/// position locks a Drone due south and turns to it; two more come, one straight ahead of the base (nearer) and one 10°
/// from the turret (far). Once the first is gone, the turret takes the one 10° from it: from the base's facing, the
/// other would need less.
#[test]
fn a_turret_s_scan_measures_the_rotation_from_the_turret() {
    let _def = turret_unit(turret(360.0, 12.0), GUN);
    let at = Vec2::new(500.0, 320.0);
    let south = ObjectId(2);
    let (ahead, beside) = (ObjectId(3), ObjectId(4));
    let mut t = field(16, at, &[(ObjectKind::Drone, at + Vec2::new(0.0, 100.0))]);
    t.order_at(2, P1, &[UNIT], OrderKind::Hold, false)
        .spawn_unit_at(10, ObjectKind::Drone, P2, at + Vec2::new(60.0, 0.0))
        .spawn_unit_at(10, ObjectKind::Drone, P2, toward(at, 100.0, 200.0))
        .run_until(14);
    assert_eq!(locked(&t, UNIT), Some(south), "it keeps what it can fire at");
    let facing = turret_of(&t, UNIT).unwrap().facing.to_degrees();
    assert!((facing - 90.0).abs() < 1e-3, "the turret faces south: {facing}°");
    t.debug_at(15, DebugCommand::Remove { id: south }).step();
    assert_eq!(locked(&t, UNIT), Some(beside));
    assert!(distance(&t, UNIT, ahead) < distance(&t, UNIT, beside));
}

/// `systems/controls/behaviors.md > BaseAutoTargeting > Targets inside MinRange` (`combat::inside_min_range`, through
/// `combat::within_range`).
#[test]
fn a_turret_s_scan_skips_the_enemies_inside_its_min_range() {
    let gun = AttackAttrs { min_range: 1.5, ..GUN };
    let _def = turret_unit(turret(360.0, 12.0), gun);
    let at = Vec2::new(500.0, 320.0);
    let (near, far) = (ObjectId(2), ObjectId(3));
    let enemies = [
        (ObjectKind::Drone, at + Vec2::new(80.0, 0.0)),
        (ObjectKind::Drone, toward(at, 120.0, 200.0)),
    ];
    let mut t = field(16, at, &enemies);
    assert!(inside_min_range(&gun, distance(&t, UNIT, near)));
    assert!(!inside_min_range(&gun, distance(&t, UNIT, far)) && distance(&t, UNIT, far) <= gu(gun.range));
    t.order_at(2, P1, &[UNIT], OrderKind::Hold, false).run_until(40);
    assert_eq!(locked(&t, UNIT), Some(far));
    let fired = shots(&t, UNIT);
    assert!(
        fired.len() >= 3 && fired.iter().all(|&(_, target)| target == far),
        "{fired:?}"
    );
    t.debug_at(41, DebugCommand::Remove { id: far }).run_until(80);
    assert_eq!(locked(&t, UNIT), None);
    assert_eq!(shots(&t, UNIT), fired, "nothing it can hit");
    assert_eq!(t.pos(1), at, "it holds");
}

/// The A and B of the retention tests: a test turret unit with a 360° turret, a Drone due south (A, id 2, its near edge
/// 132 su from the unit's centre) and one 10° from it and nearer (B, id 3, about 61 su), on a field 32 tiles wide. A
/// turret that scans from A's direction would take B: one rotation step, and nearer.
fn a_and_b() -> (TestSim, ObjectId, ObjectId) {
    let at = Vec2::new(400.0, 300.0);
    let enemies = [
        (ObjectKind::Drone, at + Vec2::new(0.0, 150.0)),
        (ObjectKind::Drone, toward(at, 80.0, 80.0)),
    ];
    (field(32, at, &enemies), ObjectId(2), ObjectId(3))
}

/// Plan U1's acceptance, the retention rule (`systems/controls/commands.md > TurretCommandState > When a lock ends`;
/// `systems/controls/command_behaviors.md > AttackingObject` 3). The turret, locked on A by an Attack, keeps A through
/// a Move, though its scan would take B (as it does holding position, unlocked), and fires at A while A is within its
/// reach. Once A is out of range, it lets go and its scan takes B. The unit drives on all the while.
#[test]
fn a_turret_keeps_its_target_through_an_order_without_one_and_then_scans() {
    let _def = turret_unit(turret(360.0, 12.0), GUN);
    let (mut control, _, b) = a_and_b();
    control.order_at(2, P1, &[UNIT], OrderKind::Hold, false).step();
    assert_eq!(locked(&control, UNIT), Some(b), "the scan's choice");
    let (mut t, a, b) = a_and_b();
    let order = OrderKind::Move(Target::Point(Vec2::new(1400.0, 300.0)));
    t.order_at(2, P1, &[UNIT], OrderKind::Attack(a), false)
        .order_at(12, P1, &[UNIT], order, false)
        .run_until(11);
    assert_eq!(locked(&t, UNIT), Some(a));
    assert!(!shots(&t, UNIT).is_empty(), "it fires at A");
    let reach = gu(GUN.range);
    let (mut at_a, mut released, mut started) = (0, None, false);
    while released.is_none() || shots(&t, UNIT).last().is_some_and(|&(_, target)| target != b) {
        assert!(t.sim().tick() < 100, "never at B: {:?}", shots(&t, UNIT));
        let (a_in_reach, x) = (distance(&t, UNIT, a) <= reach, t.pos(1).x);
        t.step();
        let tick = t.sim().tick();
        assert_eq!(current(&t, UNIT), Some(order), "tick {tick}");
        assert_eq!(engaged(&t, UNIT), None, "tick {tick}: the Move engages nothing");
        started |= t.pos(1).x > x;
        assert!(!started || t.pos(1).x > x, "tick {tick}: it drives on");
        if a_in_reach {
            assert_eq!(locked(&t, UNIT), Some(a), "tick {tick}: it keeps A");
        } else {
            released.get_or_insert(tick);
            assert_eq!(locked(&t, UNIT), Some(b), "tick {tick}: it scans, and takes B");
        }
        if shots(&t, UNIT).last() == Some(&(tick, a)) {
            at_a += 1;
        }
    }
    assert!(at_a >= 3, "it fired at A on the move {at_a} times");
    let released = released.unwrap();
    assert!(
        shots(&t, UNIT)
            .iter()
            .all(|&(tick, target)| (target == a) == (tick < released)),
        "{:?}",
        shots(&t, UNIT)
    );
}

/// A Move's scan never stops the base. The same Move east, with Drones beside the road that
/// the turret fires at and without them: the unit is where it would have been, every tick, and its base engages
/// nothing (`systems/controls/behaviors.md > BaseAutoTargeting > Not active during`: a Move is pure movement, with no
/// base engagement).
#[test]
fn a_move_s_scan_never_stops_the_base() {
    let _def = turret_unit(turret(360.0, 12.0), GUN);
    let drive = |enemies: &[Enemy]| {
        let mut t = field(32, Vec2::new(200.0, 400.0), enemies);
        let order = OrderKind::Move(Target::Point(Vec2::new(1600.0, 400.0)));
        t.order_at(2, P1, &[UNIT], order, false).run_until(2);
        let mut path = Vec::new();
        while current(&t, UNIT) == Some(order) {
            assert!(t.sim().tick() < 400, "it never arrived");
            assert_eq!(engaged(&t, UNIT), None);
            path.push(t.pos(1));
            t.step();
        }
        (path, shots(&t, UNIT))
    };
    let (alone, none) = drive(&[]);
    let beside = [
        (ObjectKind::Drone, Vec2::new(700.0, 260.0)),
        (ObjectKind::Drone, Vec2::new(1100.0, 540.0)),
    ];
    let (passing, fired) = drive(&beside);
    assert!(none.is_empty());
    assert!(fired.len() >= 20, "{fired:?}");
    assert_eq!(passing, alone);
}

/// `systems/controls/command_behaviors.md > AttackingObject` 3: for turret units, the lock is set to the target
/// object. A turret holding position has locked the enemy straight ahead of it, the nearest, and fires at
/// it; ordered to attack another, due south, it locks that one at once (in range and arc) and fires at it alone from
/// then, once its turn brings its line of fire onto it (`systems/combat.md > Range Measurement`, Firing): in tick 18,
/// its seventh tick of turning at 12°, 84° round, 6° short of the Drone's centre and across its near face.
#[test]
fn an_attack_locks_the_turret_on_its_target() {
    let _def = turret_unit(turret(360.0, 12.0), GUN);
    let at = Vec2::new(400.0, 300.0);
    let (ahead, south) = (ObjectId(2), ObjectId(3));
    let enemies = [
        (ObjectKind::Drone, at + Vec2::new(60.0, 0.0)),
        (ObjectKind::Drone, at + Vec2::new(0.0, 150.0)),
    ];
    let mut t = field(16, at, &enemies);
    t.order_at(2, P1, &[UNIT], OrderKind::Hold, false).run_until(11);
    assert_eq!(locked(&t, UNIT), Some(ahead));
    let before = shots(&t, UNIT);
    assert!(!before.is_empty() && before.iter().all(|&(_, target)| target == ahead));
    t.order_at(12, P1, &[UNIT], OrderKind::Attack(south), false).step();
    assert_eq!((engaged(&t, UNIT), locked(&t, UNIT)), (Some(south), Some(south)));
    t.run_until(40);
    let after = &shots(&t, UNIT)[before.len()..];
    assert!(after.len() >= 3, "{after:?}");
    assert!(
        after.iter().all(|&(_, target)| target == south) && after[0].0 == 18,
        "{after:?}"
    );
    assert_eq!(locked(&t, UNIT), Some(south));
}

/// `systems/controls/command_behaviors.md > HoldingPosition` 2. Holding position, the unit's turret fires at an enemy
/// 60° off, in range, and leaves one beyond its range alone; the base engages nothing and neither moves nor turns.
#[test]
fn a_turret_holding_position_scans_and_fires_while_its_base_stands() {
    let _def = turret_unit(turret(360.0, 12.0), GUN);
    let at = Vec2::new(400.0, 300.0);
    let (near, far) = (ObjectId(2), ObjectId(3));
    let enemies = [
        (ObjectKind::Drone, toward(at, 60.0, 120.0)),
        (ObjectKind::Drone, at + Vec2::new(-280.0, 0.0)),
    ];
    let mut t = field(16, at, &enemies);
    t.order_at(2, P1, &[UNIT], OrderKind::Hold, false);
    for tick in 2..=40 {
        t.step();
        assert_eq!(current(&t, UNIT), Some(OrderKind::Hold), "tick {tick}");
        assert_eq!(engaged(&t, UNIT), None, "tick {tick}");
        assert_eq!((t.pos(1), facing_degrees(&t, UNIT)), (at, 0.0), "tick {tick}");
    }
    let fired = shots(&t, UNIT);
    assert!(
        fired.len() >= 5 && fired.iter().all(|&(_, target)| target == near),
        "{fired:?}"
    );
    assert!(distance(&t, UNIT, far) > gu(GUN.range));
}

/// `systems/controls/command_behaviors.md > StoppingBehavior` 2: the lock is cleared and the turret falls
/// back to autonomous scanning; `systems/controls/commands.md > TurretCommandState > When a lock ends`. The turret, locked by an Attack on one of its owner's own Drones (an Attack's
/// target may be anything destructible), keeps it through a Move a few steps on (the retention rule) and fires at it
/// all the while; a Stop lets it go, and its scan, and its idle base's, take enemies only, of which there are none: it
/// fires no more.
#[test]
fn a_stop_clears_the_turret_s_target() {
    let _def = turret_unit(turret(360.0, 12.0), GUN);
    let at = Vec2::new(400.0, 300.0);
    let own = ObjectId(2);
    let then = |order: OrderKind| {
        let mut t = ScenarioBuilder::new(&open(16, 10)).start();
        t.spawn_unit_at(1, TURRET_UNIT, P1, at)
            .spawn_unit_at(1, ObjectKind::Drone, P1, at + Vec2::new(0.0, 100.0))
            .order_at(2, P1, &[UNIT], OrderKind::Attack(own), false)
            .order_at(12, P1, &[UNIT], order, false)
            .run_until(11);
        assert_eq!(locked(&t, UNIT), Some(own));
        let before = shots(&t, UNIT).len();
        assert!(before > 0, "it fires at its own Drone");
        t.run_until(40);
        (locked(&t, UNIT), shots(&t, UNIT).len() - before)
    };
    let (kept, fired) = then(OrderKind::Move(Target::Point(at + Vec2::new(40.0, 0.0))));
    assert_eq!(kept, Some(own));
    assert!(fired >= 5, "{fired}");
    assert_eq!(then(OrderKind::Stop), (None, 0));
}

/// The checks of a lock's end (`systems/controls/commands.md > TurretCommandState > When a lock ends`),
/// on the test turret unit (no Raptor yet). Locked by an Attack on one of its
/// owner's own Drones, the turret keeps it through a Move east (a command that sets no target leaves the lock
/// alone) and fires at it alone on the move, though an enemy Drone is within its reach all the while; a Stop
/// pressed on the way (Stop clears the lock) lets it go, and in that very tick it is locked on the enemy, which
/// the scan of its base, idle by then, took (`systems/controls/behaviors.md > BaseAutoTargeting`: for turret units
/// the base sets the lock). It fires at the enemy alone from then on, the unit standing. (That
/// base's scan would lock the enemy even over a lock the Stop kept: [`a_stop_clears_the_turret_s_target`], with no
/// enemy about, shows the drop.)
#[test]
fn a_stop_drops_the_lock_a_move_kept_and_the_turret_scans_for_enemies() {
    const MOVE: Tick = 12;
    const STOP: Tick = 30;
    let _def = turret_unit(turret(360.0, 12.0), GUN);
    let at = Vec2::new(400.0, 300.0);
    let (own, enemy) = (ObjectId(2), ObjectId(3));
    let order = OrderKind::Move(Target::Point(at + Vec2::new(300.0, 0.0)));
    let mut t = ScenarioBuilder::new(&open(16, 10)).start();
    t.spawn_unit_at(1, TURRET_UNIT, P1, at)
        .spawn_unit_at(1, ObjectKind::Drone, P1, at + Vec2::new(0.0, 100.0))
        .spawn_unit_at(1, ObjectKind::Drone, P2, at + Vec2::new(100.0, -60.0))
        .order_at(2, P1, &[UNIT], OrderKind::Attack(own), false)
        .order_at(MOVE, P1, &[UNIT], order, false)
        .order_at(STOP, P1, &[UNIT], OrderKind::Stop, false)
        .run_until(MOVE - 1);
    assert_eq!(locked(&t, UNIT), Some(own));
    assert!(!shots(&t, UNIT).is_empty(), "it fires at its own Drone");
    let reach = gu(GUN.range);
    while t.sim().tick() < STOP - 1 {
        t.step();
        let tick = t.sim().tick();
        assert_eq!(current(&t, UNIT), Some(order), "tick {tick}: on the move");
        assert_eq!(locked(&t, UNIT), Some(own), "tick {tick}: it keeps its own Drone");
        assert!(
            distance(&t, UNIT, enemy) <= reach,
            "tick {tick}: the enemy is within reach"
        );
    }
    assert!(t.pos(1).x > at.x + 50.0, "it drove on: {}", t.pos(1));
    let moving: Vec<_> = (shots(&t, UNIT).into_iter())
        .filter(|&(tick, _)| tick >= MOVE)
        .collect();
    assert!(
        moving.len() >= 3 && moving.iter().all(|&(_, target)| target == own),
        "{moving:?}"
    );
    t.step();
    assert_eq!(current(&t, UNIT), None, "stopped");
    assert_eq!(locked(&t, UNIT), Some(enemy), "it dropped its own Drone, and scanned");
    assert_eq!(engaged(&t, UNIT), Some(enemy));
    let stood = t.pos(1);
    t.run_until(STOP + 40);
    let after: Vec<_> = (shots(&t, UNIT).into_iter())
        .filter(|&(tick, _)| tick >= STOP)
        .collect();
    assert!(
        after.len() >= 3 && after.iter().all(|&(_, target)| target == enemy),
        "{after:?}"
    );
    assert_eq!(t.pos(1), stood, "it stands");
}

/// The scene of the MinRange drops: a test turret unit with a 360° turret and a gun of Range 3 (192 su) and MinRange
/// 1.5 (96 su) at (300, 320), A (id 2) a Drone 300 su east that walks west along the unit's road, and, with `with_b`,
/// B (id 3) a Drone standing at (590, 400): out of the gun's reach until the unit has driven east some way. The unit
/// is given `order` at tick 2 and A its walk.
fn min_range_scene(with_b: bool, order: OrderKind) -> (TestSim, AttackAttrs) {
    let gun = AttackAttrs { min_range: 1.5, ..GUN };
    let mut enemies = vec![(ObjectKind::Drone, Vec2::new(600.0, 320.0))];
    if with_b {
        enemies.push((ObjectKind::Drone, Vec2::new(590.0, 400.0)));
    }
    let mut t = field(32, Vec2::new(300.0, 320.0), &enemies);
    t.order_at(2, P1, &[UNIT], order, false).order_at(
        2,
        P2,
        &[ObjectId(2)],
        OrderKind::Move(Target::Point(Vec2::new(100.0, 320.0))),
        false,
    );
    (t, gun)
}

/// A turret's own lock is dropped inside MinRange (`systems/controls/behaviors.md > TurretAutonomousScanning`;
/// `systems/controls/commands.md > TurretCommandState > When a lock ends`). The unit drives east on a Move, its scan
/// locks A as A walks into its reach (a 360° turret, so every enemy is in the arc), and A walks on into its MinRange.
/// A tick's scan sees the positions the previous tick ended with, so the lock goes in the tick after the one that ends
/// with A inside MinRange: tick 31, with B or without (A 93.7 and 92.2 su off at tick 30's end), the first that sees A
/// less than MinRange off, a measure of the walk (A is a Drone, which ramps up to its speed by DragMovement,
/// `factions/colonists/units/drone.md`, and steers round the unit, and round B where there is one); in that tick the
/// turret locks B if there is one (in reach and beyond MinRange), and nothing if not.
#[test]
fn a_move_s_own_lock_is_dropped_the_tick_the_enemy_is_inside_min_range() {
    let order = OrderKind::Move(Target::Point(Vec2::new(1500.0, 320.0)));
    let (a, b) = (ObjectId(2), ObjectId(3));
    for with_b in [true, false] {
        let _def = turret_unit(turret(360.0, 12.0), AttackAttrs { min_range: 1.5, ..GUN });
        let (mut t, gun) = min_range_scene(with_b, order);
        let (reach, mut locked_a, mut dropped) = (gu(gun.range), false, None);
        while t.sim().tick() < 40 {
            let before = distance(&t, UNIT, a);
            t.step();
            let tick = t.sim().tick();
            let lock = locked(&t, UNIT);
            if with_b && lock == Some(b) {
                let d = distance(&t, UNIT, b);
                assert!(d <= reach + 5.0 && d > gu(gun.min_range), "tick {tick}: B at {d}");
            }
            if dropped.is_none() && !inside_min_range(&gun, before) {
                assert_ne!(lock, Some(b), "tick {tick}: B was out of reach");
                locked_a |= lock == Some(a);
                assert_eq!(lock == Some(a), locked_a, "tick {tick}: {lock:?} at {before}");
            } else {
                dropped.get_or_insert(tick);
                assert_eq!(lock, with_b.then_some(b), "tick {tick}: A was {before} off");
            }
        }
        assert!(locked_a);
        assert_eq!(dropped, Some(31), "with_b {with_b}");
        assert_eq!(current(&t, UNIT), Some(order), "the base drives on");
    }
}

/// Whether the unit's Attack backs off from its target (`AttackOrder::backing_off`).
fn backing_off(t: &TestSim) -> bool {
    let orders = t.sim().object(UNIT).unwrap().orders.as_ref().unwrap();
    let state = orders.current.as_ref().map(|active| &active.state);
    matches!(state, Some(Behaviour::Attack(s)) if s.backing_off.is_some())
}

/// The same scene with an Attack on A (and no B), which the base holds, and C (id 3), a Drone spawned at (40, 180) at
/// tick 2 and sent east along y = 180 at tick 9. As A walks inside MinRange the unit backs off from it
/// (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`), and its turret keeps the lock
/// on A through the back-off, ignoring C as C crosses its arc (360°) in reach and beyond MinRange
/// (`systems/controls/commands.md > TurretCommandState > When a lock ends`); every shot is at A, from beyond MinRange,
/// and the first after the back-off starts is from at most MinRange + 1 grid unit. The unit drives east at 5 su a tick
/// from tick 2 to (375, 320), in range of A in tick 16, and A, a Drone ramping up by DragMovement and swerving round
/// the unit, walks in: the back-off starts in tick 46, the first tick that sees A inside MinRange (A 93.4 su off at
/// tick 45's end), a measure of the walk (`factions/colonists/units/drone.md`). The unit turns round at its TurnRate
/// of 5° a tick before it walks off.
#[test]
fn an_attack_s_lock_is_kept_through_the_back_off_from_its_target_and_another_enemy_in_reach_is_ignored() {
    let (a, c) = (ObjectId(2), ObjectId(3));
    let _def = turret_unit(turret(360.0, 12.0), AttackAttrs { min_range: 1.5, ..GUN });
    let (mut t, gun) = min_range_scene(false, OrderKind::Attack(a));
    t.spawn_unit_at(2, ObjectKind::Drone, P2, Vec2::new(40.0, 180.0));
    t.order_at(
        9,
        P2,
        &[c],
        OrderKind::Move(Target::Point(Vec2::new(1500.0, 180.0))),
        false,
    );
    let (reach, min) = (gu(gun.range), gu(gun.min_range));
    let (mut start, mut end, mut first_shot, mut c_in_reach) = (None, None, None, vec![]);
    while t.sim().tick() < 200 {
        let before = distance(&t, UNIT, a);
        t.step();
        let tick = t.sim().tick();
        let lock = locked(&t, UNIT);
        assert_ne!(lock, Some(c), "tick {tick}: C is never locked");
        if (min..=reach).contains(&distance(&t, UNIT, c)) {
            c_in_reach.push(tick);
        }
        if backing_off(&t) {
            let &mut (first, from) = start.get_or_insert((tick, before));
            assert!(
                inside_min_range(&gun, from),
                "tick {first}: the back-off starts with A {from} off"
            );
            assert_eq!(lock, Some(a), "tick {tick}: the turret keeps A through the back-off");
            end = Some(tick);
        } else {
            assert!(
                start.is_some() || !inside_min_range(&gun, before),
                "tick {tick}: A {before} off"
            );
        }
        let gap = distance(&t, UNIT, a);
        if let Some(&(_, target)) = shots(&t, UNIT).iter().find(|&&(at, _)| at == tick) {
            assert_eq!(target, a, "tick {tick}: every shot is at A");
            assert!(!inside_min_range(&gun, gap), "tick {tick}: a shot at A {gap} off");
            if start.is_some() {
                first_shot.get_or_insert((tick, gap));
            }
        }
    }
    let ((first, from), last) = (start.expect("it backs off"), end.expect("it backs off"));
    assert_eq!(first, 46, "the first tick that sees A inside MinRange");
    assert!(
        c_in_reach.first() > Some(&first) && c_in_reach.last() < Some(&last),
        "C is in reach only during the back-off, ticks {first} to {last}: {c_in_reach:?}"
    );
    let (tick, gap) = first_shot.expect("it fires at A once clear");
    assert!(
        gap <= min + gu(1.0),
        "tick {tick}: the first shot after the back-off starts, A {gap} off"
    );
    assert!(distance(&t, UNIT, a) > from, "it ends farther from A than {from}");
}

/// A standing Drone A (id 2) at (377.5, 320), its west corner 52 su from the unit's centre, inside MinRange from the
/// start: on an Attack on A the unit backs off from the order's first tick, tick 2
/// (`systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`), its turret locked on A from
/// then (`systems/controls/commands.md > TurretCommandState > When a lock ends`). By hand: the base turns in place, 5°
/// a tick, from east to west in ticks 2 to 37, and drives west at 5 su a tick from tick 37 on (phase 5d turns it first
/// in the tick, and its last 5° are within that tick's budget), A 52 + 5 × (tick − 36) su off at each tick's end, up to
/// (192, 320), 160 su off (MinRange + 1 grid unit), at tick 58's end; the back-off ends in tick 59. A is clear of
/// MinRange in tick 45 (97 su; 92 at tick 44's end), and the turret fires on it in that tick (phase 5e runs after the
/// tick's movement, and the gun has fired nothing yet), then every 4 ticks (`GUN`).
#[test]
fn a_unit_whose_attack_s_target_is_inside_min_range_from_the_start_backs_off_its_turret_locked_on_it() {
    let a = ObjectId(2);
    let gun = AttackAttrs { min_range: 1.5, ..GUN };
    let _def = turret_unit(turret(360.0, 12.0), gun);
    let mut t = field(
        32,
        Vec2::new(300.0, 320.0),
        &[(
            ObjectKind::Drone,
            Vec2::new(352.0 + crate::defs::Footprint::diamond_half(36.0), 320.0),
        )],
    );
    assert!((distance(&t, UNIT, a) - 52.0).abs() < 1e-3);
    t.order_at(2, P1, &[UNIT], OrderKind::Attack(a), false);
    while t.sim().tick() < 70 {
        t.step();
        let tick = t.sim().tick();
        let driven = (5 * tick.saturating_sub(36)).min(108) as f32;
        let facing = (5 * (tick - 1)).min(180) as f32;
        assert_eq!(locked(&t, UNIT), Some(a), "tick {tick}");
        assert_eq!(backing_off(&t), tick < 59, "tick {tick}");
        let turned = facing_degrees(&t, UNIT);
        assert!((turned - facing).abs() < 1e-3, "tick {tick}: facing {turned}°");
        let at = t.pos(1);
        assert!(
            at.distance(Vec2::new(300.0 - driven, 320.0)) < 1e-3,
            "tick {tick}: at {at}"
        );
        let gap = distance(&t, UNIT, a);
        assert!((gap - (52.0 + driven)).abs() < 1e-3, "tick {tick}: A {gap} off");
        assert_eq!(inside_min_range(&gun, gap), tick < 45, "tick {tick}: A {gap} off");
    }
    let expected: Vec<(Tick, ObjectId)> = (45..=70).step_by(4).map(|tick| (tick, a)).collect();
    assert_eq!(shots(&t, UNIT), expected);
}
