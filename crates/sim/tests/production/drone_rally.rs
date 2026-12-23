//! A rally on an enemy unit (`systems/controls/interface.md > What a rally point makes a new unit do`): a Robo Portal
//! rallied on a visible enemy unit has new Drones follow it, and if it leaves sight, the rally point is reset. A Drone
//! following the enemy as it leaves sight stops where it is, and the next Drone comes out with no command. (On a patch: `gathering/games.rs`; on an enemy structure:
//! `portals.rs`.)

use sc_sim::testing::{ScenarioBuilder, TestSim, dangling_references};
use sc_sim::{DebugCommand, Faction, MoveStatus, ObjectId, ObjectKind, OrderKind, ProductionCommand, Target, Vec2};

use super::queue::{crystals, produced, rally_of};
use super::{P1, P2, PK, at, flat, production, tile};

const FOG_DELAY_TICKS: sc_sim::Tick = sc_sim::tuning::vision::BUILTIN.fog_delay_ticks;

/// The Drone rallied on the enemy follows it (it is unarmed: `factions/colonists/units/drone.md > Right-Click
/// Resolution`), and waits by it, out of the portal. The enemy is set far off, out of sight: it stays seen for the fog
/// delay after its edge left every eye (`core/vision.md > Visible > Objects seen by their edge`), the Drone following
/// on; then it leaves sight, the Drone's Follow ends in the next tick, and it stays where it brakes to rest. The rally
/// point is reset by then, so the next Drone, trained once the enemy is lost, comes out with no command.
#[test]
fn drones_rallied_on_an_enemy_unit_follow_it_then_the_next_has_no_command() {
    // Player 1, Colonists: a Robo Portal (1) on tiles (12, 6) to (15, 9), an Egress Node (2); player 2's
    // Peacekeeper (3) east of the portal, in its sight (4 grid units from its centre, (896, 512)).
    let mut t = ScenarioBuilder::new(&flat(30, 20))
        .faction(P1, Faction::Colonists)
        .spawn(ObjectKind::RoboPortal, Some(P1), tile(12, 6))
        .spawn(ObjectKind::EgressNode, Some(P1), tile(1, 1))
        .spawn(PK, Some(P2), at(1100.0, 512.0))
        .start();
    t.without_auto_targeting();
    let (portal, enemy) = (ObjectId(1), ObjectId(3));
    let to_portal = |command| production(&[portal], command);
    t.debug_at(1, crystals(P1, 100));
    t.at(2, P1, to_portal(ProductionCommand::SetRally(Target::Object(enemy))));
    t.at(2, P1, to_portal(ProductionCommand::Train(ObjectKind::Drone)));
    let next_drone = |t: &mut TestSim, n: usize| loop {
        t.step();
        if let Some(&(_, _, unit)) = produced(t).get(n) {
            break ObjectId(unit);
        }
        assert!(t.sim().tick() < 1000, "Drone {n} should be out by now");
    };
    let current = |t: &TestSim, drone: ObjectId| {
        let orders = t.sim().object(drone).unwrap().orders.as_ref().unwrap();
        orders.current.as_ref().map(|active| active.order.kind)
    };
    let drone = next_drone(&mut t, 0);
    t.step();
    assert_eq!(
        current(&t, drone),
        Some(OrderKind::Move(Target::Object(enemy))),
        "it follows"
    );
    // Out through the portal's east side (x 1024), it waits by the enemy, at rest (a Drone brakes off its momentum when
    // it stops).
    let waits = |t: &TestSim| {
        let mover = t.mover(drone.0);
        mover.status != MoveStatus::Moving && mover.momentum == Vec2::ZERO && t.pos(drone.0).x > 1024.0 + 18.0
    };
    while !waits(&t) {
        assert!(t.sim().tick() < 600, "the Drone never caught up");
        t.step();
    }

    let tick = t.sim().tick() + 1;
    t.debug_at(
        tick,
        DebugCommand::SetPosition {
            id: enemy,
            pos: Vec2::new(1850.0, 1200.0),
        },
    );
    t.run(FOG_DELAY_TICKS);
    assert!(
        t.sim().is_visible(P1, t.sim().object(enemy).unwrap()),
        "seen for the fog delay"
    );
    assert_eq!(
        current(&t, drone),
        Some(OrderKind::Move(Target::Object(enemy))),
        "it follows on"
    );
    t.run(2);
    assert_eq!(rally_of(t.sim(), portal), None, "the rally point is reset");
    assert_eq!(current(&t, drone), None, "its Follow ended");
    // Walking after the enemy through the fog delay, it brakes off its momentum, and stays where it stopped.
    while t.mover(drone.0).momentum != Vec2::ZERO {
        assert!(t.sim().tick() < tick + 200, "the Drone never came to rest");
        t.step();
    }
    let stopped = t.pos(drone.0);
    t.run(20);
    assert_eq!(t.pos(drone.0), stopped, "it stays where it stopped");

    let train_at = t.sim().tick() + 1;
    t.at(train_at, P1, to_portal(ProductionCommand::Train(ObjectKind::Drone)));
    let next = next_drone(&mut t, 1);
    t.step();
    assert_eq!(current(&t, next), None, "it comes out with no command");
    assert_eq!(current(&t, drone), None, "the first has no order since");
    assert_eq!(dangling_references(t.sim()), []);
}
