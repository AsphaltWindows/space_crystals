//! `Object::holds_orders`: each process that holds a unit's orders, through the one predicate — a vehicle deploy, a
//! launch, a take-off run — and its order given meanwhile, which waits for its end.

use glam::Vec2;

use crate::command::Command;
use crate::defs::ObjectKind;
use crate::ids::{ObjectId, PlayerId};
use crate::mover::Takeoff;
use crate::orders::{OrderKind, Target};
use crate::progress::Progress;
use crate::scenario::SpawnAt;
use crate::testing::{ScenarioBuilder, TestSim};

const P1: PlayerId = PlayerId(1);
const UNIT: ObjectId = ObjectId(1);
const AWAY: Vec2 = Vec2::new(300.0, 900.0);

fn one(kind: ObjectKind) -> TestSim {
    let mut t = ScenarioBuilder::new(&format!("{}\n", ".".repeat(30)).repeat(20))
        .spawn(kind, Some(P1), SpawnAt::Point(Vec2::new(600.0, 600.0)))
        .start();
    t.run_until(1);
    t
}

fn order(t: &mut TestSim, kind: OrderKind) {
    let tick = t.sim().tick() + 1;
    let (units, queue) = (vec![UNIT], false);
    t.at(tick, P1, Command::Order { units, kind, queue });
    t.run_until(tick);
}

fn holds(t: &TestSim) -> bool {
    t.sim().object(UNIT).unwrap().holds_orders()
}

fn current(t: &TestSim) -> Option<OrderKind> {
    let orders = t.sim().object(UNIT)?.orders.as_ref()?;
    orders.current.as_ref().map(|active| active.order.kind)
}

fn queued(t: &TestSim) -> usize {
    t.sim().object(UNIT).unwrap().orders.as_ref().unwrap().queue.len()
}

/// `factions/gdo/units/artillery_rig.md > Modes`: "once deploying has started it always runs to completion"; the
/// last order given is held, behind it.
#[test]
fn a_vehicle_deploy_holds_the_units_orders_until_it_has_deployed() {
    let mut t = one(ObjectKind::ArtilleryRig);
    assert!(!holds(&t));
    order(
        &mut t,
        OrderKind::VehicleDeploy {
            into: ObjectKind::ArtilleryRigDeployed,
        },
    );
    assert!(holds(&t), "deploying");
    order(&mut t, OrderKind::Move(Target::Point(AWAY)));
    assert!(
        matches!(current(&t), Some(OrderKind::VehicleDeploy { .. })),
        "the deploy goes on"
    );
    assert_eq!(queued(&t), 1, "the Move waits behind it");
    for _ in 0..2000 {
        if !holds(&t) {
            break;
        }
        t.step();
    }
    assert!(!holds(&t), "deployed");
    assert_eq!(t.sim().object(UNIT).unwrap().kind, ObjectKind::ArtilleryRigDeployed);
}

/// `factions/syndicate/units/prism.md > Placeholder stats`: orders given during the launch are held; the first starts
/// in the tick after the unfold's last.
#[test]
fn a_launch_holds_the_units_orders_until_it_has_unfolded() {
    let mut t = one(ObjectKind::Prism);
    let mover = t.sim_mut().objects.get_mut(&UNIT).unwrap().mover.as_mut().unwrap();
    mover.unfold = Some(Progress::new(8));
    assert!(holds(&t), "launching");
    order(&mut t, OrderKind::Move(Target::Point(AWAY)));
    assert_eq!((current(&t), queued(&t)), (None, 1), "held in its queue");
    for _ in 0..20 {
        if !holds(&t) {
            break;
        }
        assert_eq!(current(&t), None, "still held");
        t.step();
    }
    assert!(!holds(&t), "unfolded");
    t.step();
    assert!(matches!(current(&t), Some(OrderKind::Move(_))), "the Move carries on");
}

/// `systems/mechanics/aircraft_landing.md > Runway`: "**The run always finishes**: an order given during the run waits
/// for its end and then carries on".
#[test]
fn a_take_off_run_holds_the_units_orders_until_its_end() {
    let mut t = one(ObjectKind::Sparrow);
    let o = t.sim_mut().objects.get_mut(&UNIT).unwrap();
    o.facing = crate::math::vector_angle(Vec2::X);
    let run = Takeoff {
        end: Vec2::new(900.0, 600.0),
        along: Vec2::X,
    };
    o.mover.as_mut().unwrap().takeoff = Some(run);
    assert!(holds(&t), "on its run");
    order(&mut t, OrderKind::Move(Target::Point(AWAY)));
    assert!(matches!(current(&t), Some(OrderKind::Move(_))), "given");
    let facing = t.sim().object(UNIT).unwrap().facing;
    let start = t.sim().tick();
    while holds(&t) {
        assert_eq!(
            t.sim().object(UNIT).unwrap().facing,
            facing,
            "straight on, its Move waiting"
        );
        assert!(t.sim().tick() < start + 200, "the run ends");
        t.step();
    }
    assert!(t.sim().object(UNIT).unwrap().pos.x >= 900.0, "past the runway's end");
    assert_ne!(t.sim().object(UNIT).unwrap().facing, facing, "then the Move carries on");
}
