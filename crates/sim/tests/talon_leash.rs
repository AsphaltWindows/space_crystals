//! A Glider's Attack-move and Patrol leash, measured on its target (`systems/controls/command_behaviors.md >
//! AttackMovingToLocation`, GliderMovement exception; `systems/controls/command_behaviors.md > Patrolling`), with
//! the Talon (`factions/colonists/units/talon.md`): it takes and keeps an enemy it sees within AttackMoveLeashDistance
//! of the PathReference however far its strafing loops take it, and lets it go once the enemy is beyond the leash. A
//! non-glider's leash, measured on the unit, is `attack_move_leash.rs`'s
//! (`after_a_fight_the_leash_still_measures_from_the_route_planned_at_the_start`).
//!
//! Both players are the Colonists; player 2's targets are unarmed (a Heavy Portal, a Drone), so that the Talon lives.

use sc_sim::orders::Behaviour;
use sc_sim::orders::state::Leg;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{DebugCommand, Faction, ObjectId, ObjectKind, OrderKind, PlayerId, SimEvent, SpawnAt, TilePos, Vec2, gu};

use ObjectKind::{Drone, HeavyPortal, Talon};

const ATTACK_MOVE_LEASH_GU: f32 = sc_sim::tuning::orders::BUILTIN.attack_move_leash_gu;
const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

/// The Talon's start and the end of its route, due east along y = 896.
const START: Vec2 = Vec2::new(320.0, 896.0);
const END: Vec2 = Vec2::new(3520.0, 896.0);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

/// Player 1's Talon (1) at [`START`], facing east, and player 2's object (2) of `kind` at `at`.
fn scene(kind: ObjectKind, at: SpawnAt) -> TestSim {
    ScenarioBuilder::new(&vec![".".repeat(60); 28].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .spawn(Talon, Some(P1), SpawnAt::Point(START))
        .spawn(kind, Some(P2), at)
        .start()
}

/// The leg of the Talon's AttackMove or Patrol, if it has one.
fn leg(t: &TestSim) -> Option<&Leg> {
    let orders = t.sim().object(id(1))?.orders.as_ref()?;
    match orders.current.as_ref().map(|active| &active.state) {
        Some(Behaviour::AttackMove(leg)) => Some(leg),
        Some(Behaviour::Patrol(patrol)) => Some(&patrol.leg),
        _ => None,
    }
}

/// The target the Talon's leg is engaged with, if any.
fn engaged(t: &TestSim) -> Option<ObjectId> {
    leg(t)?.engaged.map(|pursuit| pursuit.target)
}

fn pos(t: &TestSim, n: u32) -> Vec2 {
    t.sim().object(id(n)).expect("exists").pos
}

/// The distance from `p` to the nearest point of the polyline `route`.
fn distance_to_route(p: Vec2, route: &[Vec2]) -> f32 {
    match route {
        [] => f32::INFINITY,
        [only] => p.distance(*only),
        _ => (route.windows(2))
            .map(|ab| {
                let (a, b) = (ab[0], ab[1]);
                let s = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                p.distance(a + (b - a) * s)
            })
            .fold(f32::INFINITY, f32::min),
    }
}

/// The Talon's hits on object `target`.
fn hits_on(t: &TestSim, target: u32) -> usize {
    (t.events().iter())
        .filter(
            |(_, e)| matches!(*e, SimEvent::Hit { attacker, target: b, .. } if attacker == id(1) && b == id(target)),
        )
        .count()
}

/// A structure 4.5 GU off its route is within the leash: the Talon keeps strafing it while its loops take it farther
/// than AttackMoveLeashDistance from the PathReference, and hits it on more than one pass.
#[test]
fn it_keeps_its_target_within_the_leash_while_its_loops_take_it_beyond_the_leash() {
    // Tiles 20 to 22 by 17 to 19: its centre at (1376, 1184), 4.5 GU south of the route.
    let mut t = scene(HeavyPortal, SpawnAt::Tile(TilePos::new(20, 17)));
    t.order_at(1, P1, &[id(1)], OrderKind::AttackMove(END), false);
    let mut farthest = 0.0f32;
    for _ in 0..1200 {
        t.step();
        let Some(leg) = leg(&t) else { break };
        if leg.engaged.map(|pursuit| pursuit.target) == Some(id(2)) {
            farthest = farthest.max(distance_to_route(pos(&t, 1), &leg.reference));
        }
    }
    assert!(
        farthest > gu(ATTACK_MOVE_LEASH_GU),
        "engaged at most {farthest} su off the route"
    );
    assert!(hits_on(&t, 2) >= 3, "{} hits", hits_on(&t, 2));
}

/// A Drone within the leash, taken, then put 9 GU off the route (still in the Talon's sight): the Talon lets it go,
/// resumes its route and completes the AttackMove at its point.
#[test]
fn it_lets_go_of_a_target_that_moves_beyond_the_leash_and_resumes_its_route() {
    let drone_at = Vec2::new(1376.0, 896.0 + gu(3.0));
    let mut t = scene(Drone, SpawnAt::Point(drone_at));
    t.order_at(1, P1, &[id(1)], OrderKind::AttackMove(END), false);
    let taken = (0..400).find(|_| {
        t.step();
        engaged(&t) == Some(id(2))
    });
    assert!(taken.is_some(), "the Talon never took the Drone");
    let away = Vec2::new(pos(&t, 1).x, 896.0 + gu(9.0));
    let tick = t.sim().tick();
    t.debug_at(tick + 1, DebugCommand::SetPosition { id: id(2), pos: away });
    t.step();
    t.step();
    assert!(t.sim().object(id(2)).is_some(), "the Drone still lives");
    let drone = t.sim().object(id(2)).unwrap();
    assert!(t.sim().is_visible(P1, drone), "the Drone is still in sight");
    assert_eq!(engaged(&t), None, "let go once beyond the leash");
    let done = (0..1200).find(|_| {
        t.step();
        assert_ne!(engaged(&t), Some(id(2)), "not taken again beyond the leash");
        leg(&t).is_none()
    });
    assert!(done.is_some(), "the AttackMove never completed");
    assert!(pos(&t, 1).distance(END) <= gu(4.0), "completed at {}", pos(&t, 1));
}

/// A patrolling Talon strafes a structure 2.5 GU off its route on more than one pass
/// (`systems/controls/command_behaviors.md > Patrolling`: built on AttackMovingToLocation).
#[test]
fn a_patrolling_talon_strafes_an_enemy_near_its_route_more_than_once() {
    // Tiles 20 to 22 by 15 to 17: its centre at (1376, 1056), 2.5 GU south of the route.
    let mut t = scene(HeavyPortal, SpawnAt::Tile(TilePos::new(20, 15)));
    t.order_at(1, P1, &[id(1)], OrderKind::Patrol(Vec2::new(2400.0, 896.0)), false);
    t.run(1200);
    assert!(hits_on(&t, 2) >= 2, "{} hits", hits_on(&t, 2));
}
