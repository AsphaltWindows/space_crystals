//! The combat AI's Attack-move (`core/arena.md > The fight`): each unit's target, the enemy object nearest the
//! centroid of its army that it can hit, ties broken by the lower id, kept while it is there; and when a unit is sent.

use sc_sim::ObjectKind::{Hornet, Peacekeeper, Twister};
use sc_sim::defs::Domain;
use sc_sim::scenario::arena;
use sc_sim::{
    ArenaObject, ArenaSide, ArenaStart, Command, Faction, Object, ObjectId, ObjectKind, OrderKind, PlayerCommand,
    PlayerId, Scenario, Sim, SpawnAt, Vec2,
};

use super::{CombatAi, CombatMode, Enemy, aim, centroid};

fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// The centroid of an army at (0, 0) and (100, 0).
const CENTRE: Vec2 = Vec2::new(50.0, 0.0);

fn enemy(id: u32, x: f32, y: f32, domain: Domain) -> Enemy {
    Enemy {
        id: ObjectId(id),
        at: at(x, y),
        domain,
    }
}

fn ground(id: u32, x: f32, y: f32) -> Enemy {
    enemy(id, x, y, Domain::Ground)
}

/// A unit that can hit anything.
fn any(_: Domain) -> bool {
    true
}

#[test]
fn the_target_is_the_enemy_nearest_the_centroid_of_the_army() {
    let enemies = [ground(3, -60.0, 0.0), ground(5, 160.0, 0.0), ground(9, 50.0, 100.0)];
    // 110, 110 and 100 from the centroid: the nearest to either unit of the army is one of the first two.
    assert_eq!(aim(None, CENTRE, &enemies, any), Some(enemies[2]));
}

#[test]
fn of_enemies_as_near_the_lower_id_is_the_target() {
    let enemies = [ground(4, 50.0, 100.0), ground(6, -50.0, 0.0), ground(7, 150.0, 0.0)];
    assert_eq!(aim(None, CENTRE, &enemies, any), Some(enemies[0]));
    let reversed: Vec<_> = enemies.iter().rev().copied().collect();
    assert_eq!(aim(None, CENTRE, &reversed, any), Some(enemies[0]));
}

/// The target is kept while it is there, a nearer enemy notwithstanding, wherever it has gone, and while the unit can
/// hit it; once it is gone, or out of the unit's reach (an aircraft that has taken off, for a unit that hits the
/// ground), the nearest is the target.
#[test]
fn the_target_is_kept_while_it_is_there_and_the_unit_can_hit_it() {
    let enemies = [ground(2, 60.0, 10.0), ground(8, 900.0, 0.0)];
    assert_eq!(aim(Some(ObjectId(8)), CENTRE, &enemies, any), Some(enemies[1]));
    let gone = [ground(2, 60.0, 10.0), ground(11, 55.0, 0.0)];
    assert_eq!(aim(Some(ObjectId(8)), CENTRE, &gone, any), Some(gone[1]));
    let took_off = [ground(2, 60.0, 10.0), enemy(8, 900.0, 0.0, Domain::Air)];
    let ground_only = |d| d == Domain::Ground;
    assert_eq!(
        aim(Some(ObjectId(8)), CENTRE, &took_off, ground_only),
        Some(took_off[0])
    );
}

#[test]
fn without_an_enemy_there_is_no_target() {
    assert_eq!(aim(Some(ObjectId(2)), CENTRE, &[], any), None);
}

#[test]
fn the_centroid_is_the_mean_of_the_points() {
    assert_eq!(centroid(std::iter::empty()), None);
    assert_eq!(
        centroid([at(0.0, 0.0), at(30.0, 60.0), at(60.0, 0.0)].into_iter()),
        Some(at(30.0, 20.0))
    );
}

/// The combat AI's player in the games below; player 2 is its enemy.
const AI: PlayerId = PlayerId(1);

/// A game of two GDO sides on the Arena's standard ground: player 1's (the combat AI's) with `ours` placed, player 2's
/// with `theirs`, each object a kind and where it stands. Nothing has moved yet: every unit is at rest.
fn fight(ours: &[(ObjectKind, Vec2)], theirs: &[(ObjectKind, Vec2)]) -> Sim {
    let side = |objects: &[(ObjectKind, Vec2)]| ArenaSide {
        objects: (objects.iter())
            .map(|&(kind, at)| ArenaObject::new(kind, SpawnAt::Point(at)))
            .collect(),
        ..ArenaSide::new(Faction::Gdo)
    };
    Sim::new(&Scenario::arena(
        arena::ground(),
        ArenaStart {
            sides: vec![side(ours), side(theirs)],
        },
    ))
}

/// The object nearest `point`.
fn near(sim: &Sim, point: Vec2) -> ObjectId {
    let distance = |o: &&Object| o.pos.distance_squared(point);
    (sim.objects())
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .expect("an object")
        .id
}

fn pos(sim: &Sim, id: ObjectId) -> Vec2 {
    sim.object(id).expect("the object").pos
}

/// Each command of `commands`, an Attack Move: where it sends which units.
fn sent(commands: &[PlayerCommand]) -> Vec<(Vec2, Vec<ObjectId>)> {
    (commands.iter())
        .map(|c| match &c.command {
            Command::Order {
                units,
                kind: OrderKind::AttackMove(to),
                queue: false,
            } if c.player == AI => (*to, units.clone()),
            other => panic!("not an Attack Move of the AI's: {other:?}"),
        })
        .collect()
}

/// A Peacekeeper, whose weapon hits the ground only, aims at the nearest ground enemy, not at a Hornet (an aircraft)
/// nearer the centroid; a Twister, whose weapon hits aircraft only, aims at the Hornet. Each is sent to its own.
#[test]
fn each_unit_aims_at_the_nearest_enemy_it_can_hit() {
    let ours = [(Peacekeeper, at(2600.0, 1760.0)), (Twister, at(2600.0, 1840.0))];
    // 200 and 800 from the centroid, (2600, 1800).
    let theirs = [(Hornet, at(2400.0, 1800.0)), (Peacekeeper, at(1800.0, 1800.0))];
    let sim = fight(&ours, &theirs);
    let [peacekeeper, twister] = ours.map(|(_, at)| near(&sim, at));
    let [hornet, ground] = theirs.map(|(_, at)| near(&sim, at));
    let mut ai = CombatAi::new(AI, CombatMode::AttackMove);
    let orders = sent(&ai.think(&sim));
    assert_eq!(
        (ai.target(peacekeeper), ai.target(twister)),
        (Some(ground), Some(hornet))
    );
    assert_eq!(orders.len(), 2, "{orders:?}");
    assert!(orders.contains(&(pos(&sim, ground), vec![peacekeeper])), "{orders:?}");
    assert!(orders.contains(&(pos(&sim, hornet), vec![twister])), "{orders:?}");
}

/// A Twister among ground enemies only can hit none of them: it aims at the one nearest the centroid.
#[test]
fn a_unit_that_can_hit_none_aims_at_the_nearest_of_all() {
    let sim = fight(
        &[(Twister, at(2600.0, 1800.0))],
        &[(Peacekeeper, at(2000.0, 1800.0)), (Peacekeeper, at(2300.0, 1800.0))],
    );
    let (twister, nearest) = (near(&sim, at(2600.0, 1800.0)), near(&sim, at(2300.0, 1800.0)));
    let mut ai = CombatAi::new(AI, CombatMode::AttackMove);
    assert_eq!(sent(&ai.think(&sim)), [(pos(&sim, nearest), vec![twister])]);
    assert_eq!(ai.target(twister), Some(nearest));
}

/// A unit at rest is sent once: thinking again on the same game, its target where it was sent, sends nothing.
#[test]
fn two_thinks_in_a_row_send_a_unit_at_rest_once() {
    let sim = fight(
        &[(Peacekeeper, at(2600.0, 1800.0))],
        &[(Peacekeeper, at(1800.0, 1800.0))],
    );
    let (unit, target) = (near(&sim, at(2600.0, 1800.0)), near(&sim, at(1800.0, 1800.0)));
    let mut ai = CombatAi::new(AI, CombatMode::AttackMove);
    assert_eq!(sent(&ai.think(&sim)), [(pos(&sim, target), vec![unit])]);
    assert_eq!(sent(&ai.think(&sim)), Vec::new());
}

/// A unit whose target is destroyed is sent to its next one: two games alike but for its target, gone in the second.
#[test]
fn a_unit_is_sent_again_when_its_target_dies() {
    let ours = [(Peacekeeper, at(2600.0, 1800.0))];
    let (next, target) = ((Peacekeeper, at(1400.0, 1800.0)), (Peacekeeper, at(2200.0, 1800.0)));
    // Its target is placed last, so that the others keep their ids in the game without it.
    let (before, after) = (fight(&ours, &[next, target]), fight(&ours, &[next]));
    let [unit, next] = [ours[0].1, next.1].map(|at| near(&before, at));
    assert_eq!(
        [ours[0].1, pos(&before, next)].map(|at| near(&after, at)),
        [unit, next],
        "the same ids in both"
    );
    let mut ai = CombatAi::new(AI, CombatMode::AttackMove);
    ai.think(&before);
    assert_eq!(ai.target(unit), Some(near(&before, target.1)));
    assert_eq!(sent(&ai.think(&after)), [(pos(&after, next), vec![unit])]);
    assert_eq!(ai.target(unit), Some(next));
}

/// A unit at rest whose target is more than a grid unit (64) from where it was sent is sent again, to where the target
/// is now: three games alike but for where its target stands, 60 and then 70 from where it was first.
#[test]
fn a_unit_at_rest_is_sent_again_when_its_target_is_a_grid_unit_from_where_it_was_sent() {
    let game = |y: f32| fight(&[(Peacekeeper, at(2600.0, 1800.0))], &[(Peacekeeper, at(1800.0, y))]);
    let (first, within, beyond) = (game(1800.0), game(1860.0), game(1870.0));
    let (unit, target) = (near(&first, at(2600.0, 1800.0)), near(&first, at(1800.0, 1800.0)));
    let mut ai = CombatAi::new(AI, CombatMode::AttackMove);
    assert_eq!(sent(&ai.think(&first)), [(pos(&first, target), vec![unit])]);
    assert_eq!(sent(&ai.think(&within)), Vec::new(), "60 from where it was sent");
    assert_eq!(
        sent(&ai.think(&beyond)),
        [(pos(&beyond, target), vec![unit])],
        "70 from where it was sent"
    );
    assert_eq!(sent(&ai.think(&beyond)), Vec::new(), "sent there");
}
