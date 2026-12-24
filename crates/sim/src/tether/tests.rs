use glam::Vec2;

use super::*;
use crate::defs::Effect;
use crate::ids::PlayerId;
use crate::scenario::SpawnAt;
use crate::sim::Sim;
use crate::tech_effects::TechEffects;
use crate::testing::ScenarioBuilder;
use crate::units::SU_PER_GU;

/// An operator (1) at (100, 100) and its drone (2), tethered to it, the drone's near edge `distance` space units from
/// the operator's centre along x, as the leash is measured ([`past_leash`]), launched in tick 10.
fn pair(distance: f32) -> BTreeMap<ObjectId, Object> {
    // The drone is round, 27 su across: its centre is its radius beyond its near edge.
    let builder = ScenarioBuilder::new(&"................\n".repeat(16))
        .spawn(
            ObjectKind::DroneOperator,
            Some(PlayerId(1)),
            SpawnAt::Point(Vec2::new(100.0, 100.0)),
        )
        .spawn(
            ObjectKind::OperatorDrone,
            Some(PlayerId(1)),
            SpawnAt::Point(Vec2::new(113.5 + distance, 100.0)),
        );
    let sim = Sim::new(&builder.build());
    let mut objects: BTreeMap<ObjectId, Object> = sim.objects().map(|o| (o.id, o.clone())).collect();
    objects.get_mut(&ObjectId(1)).unwrap().drone = Some(ObjectId(2));
    objects.get_mut(&ObjectId(2)).unwrap().tether = Some(Tether {
        operator: ObjectId(1),
        battery_until: 10 + 320,
    });
    objects
}

/// The leash is measured from the operator's centre to the drone's shape: its near edge 8 grid units from the
/// operator's centre, the drone is on it, a little more and it falls, and explodes; nothing ends before then.
#[test]
fn the_leash_is_measured_from_the_operators_centre() {
    let leash = 8.0 * SU_PER_GU;
    assert_eq!(def_of(ObjectKind::OperatorDrone).map(|def| def.leash), Some(8.0));
    assert_eq!(ends(&pair(leash), ObjectId(9), 11, &TechEffects::NONE), []);
    let past = ends(&pair(leash + 0.5), ObjectId(9), 11, &TechEffects::NONE);
    assert_eq!(past, [(ObjectId(2), ObjectId(1), Fall::Leash)]);
    assert!(Fall::Leash.explodes() && !Fall::Battery.explodes() && !Fall::Operator.explodes());
}

/// A test effect: player 1's Operator Drones on a leash 2 grid units longer.
fn longer_leash() -> TechEffects {
    let leash = Effect::Leash {
        kinds: &[ObjectKind::OperatorDrone],
        gu: 2.0,
    };
    TechEffects::from_effects([(PlayerId(1), leash)])
}

/// With the effect the leash is 8 + 2 grid units, still from the operator's centre: on it at 10, a little more and it
/// falls; without it, past 8 (`the_leash_is_measured_from_the_operators_centre`).
#[test]
fn a_researched_leash_is_longer_by_its_grid_units() {
    let leash = 10.0 * SU_PER_GU;
    let effects = longer_leash();
    let objects = pair(leash);
    assert_eq!(super::leash(&objects[&ObjectId(2)], &effects), Some(10.0));
    assert_eq!(ends(&objects, ObjectId(9), 11, &effects), []);
    let past = ends(&pair(leash + 0.5), ObjectId(9), 11, &effects);
    assert_eq!(past, [(ObjectId(2), ObjectId(1), Fall::Leash)]);
    let mut neutral = pair(leash);
    neutral.get_mut(&ObjectId(2)).unwrap().owner = None;
    assert_eq!(
        super::leash(&neutral[&ObjectId(2)], &effects),
        Some(8.0),
        "no owner, no research"
    );
}

/// A drone in flight 9 grid units out, past its old leash of 8, keeps flying from the step the effect completes in:
/// the step reads the leash each tick, nothing kept on the drone.
#[test]
fn a_drone_beyond_its_old_leash_keeps_flying_when_the_effect_completes() {
    let objects = pair(9.0 * SU_PER_GU);
    let fell = [(ObjectId(2), ObjectId(1), Fall::Leash)];
    assert_eq!(ends(&objects, ObjectId(9), 11, &TechEffects::NONE), fell, "without it");
    for tick in 11..20 {
        assert_eq!(ends(&objects, ObjectId(9), tick, &longer_leash()), [], "tick {tick}");
    }
}

/// The battery runs out in its tick, 320 after the launch; an operator gone (or not naming the drone) drops it first;
/// a drone past its leash in its battery's tick explodes (the leash before the battery); the tick's new objects wait.
#[test]
fn a_drone_ends_with_its_battery_or_its_operator() {
    assert_eq!(ends(&pair(10.0), ObjectId(9), 10 + 319, &TechEffects::NONE), []);
    assert_eq!(
        ends(&pair(10.0), ObjectId(9), 10 + 320, &TechEffects::NONE),
        [(ObjectId(2), ObjectId(1), Fall::Battery)]
    );
    assert_eq!(
        ends(&pair(9.0 * SU_PER_GU), ObjectId(9), 10 + 320, &TechEffects::NONE),
        [(ObjectId(2), ObjectId(1), Fall::Leash)]
    );
    let mut orphan = pair(10.0);
    orphan.remove(&ObjectId(1));
    assert_eq!(
        ends(&orphan, ObjectId(9), 11, &TechEffects::NONE),
        [(ObjectId(2), ObjectId(1), Fall::Operator)]
    );
    let mut other = pair(10.0);
    other.get_mut(&ObjectId(1)).unwrap().drone = None;
    assert_eq!(
        ends(&other, ObjectId(9), 11, &TechEffects::NONE),
        [(ObjectId(2), ObjectId(1), Fall::Operator)]
    );
    assert_eq!(
        ends(&pair(10.0), ObjectId(2), 10 + 320, &TechEffects::NONE),
        [],
        "a drone of the tick's new objects"
    );
}

/// The Drone Operator can't move while its drone is out: it takes only the orders that leave it where it
/// stands.
#[test]
fn an_operator_with_its_drone_out_takes_only_orders_that_dont_move_it() {
    let point = Vec2::new(10.0, 10.0);
    assert!(allows(OrderKind::Stop) && allows(OrderKind::Hold) && allows(OrderKind::Launch));
    for kind in [
        OrderKind::Move(crate::orders::Target::Point(point)),
        OrderKind::AttackMove(point),
        OrderKind::Patrol(point),
        OrderKind::Reverse(point),
        OrderKind::Enter(ObjectId(3)),
    ] {
        assert!(!allows(kind), "{kind:?}");
    }
    let objects = pair(10.0);
    assert!(holds(&objects[&ObjectId(1)]) && !holds(&objects[&ObjectId(2)]));
}
