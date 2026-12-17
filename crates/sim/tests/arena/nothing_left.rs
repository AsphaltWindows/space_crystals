//! When a fight ends (`core/arena.md > After a fight`): a player is defeated when they own no unit and no structure,
//! on the map or held; illusions, launched drones and mines don't count.

use super::*;
use sc_sim::{DebugCommand, SimEvent, Tick};

fn defeated_at(t: &TestSim, player: PlayerId) -> Option<Tick> {
    t.sim().player(player).unwrap().defeated_at
}

fn game_overs(t: &TestSim) -> Vec<(Tick, Vec<PlayerId>)> {
    t.events()
        .iter()
        .filter_map(|(tick, e)| match e {
            SimEvent::GameOver { winners } => Some((*tick, winners.clone())),
            _ => None,
        })
        .collect()
}

fn remove(id: ObjectId) -> DebugCommand {
    DebugCommand::Remove { id }
}

fn peacekeepers(n: usize, x: f32) -> Vec<ArenaObject> {
    (0..n)
        .map(|i| unit(ObjectKind::Peacekeeper, x, 500.0 + 200.0 * i as f32))
        .collect()
}

fn two_sides(a: Vec<ArenaObject>, b: Vec<ArenaObject>) -> Scenario {
    fight(side(Faction::Gdo, a), side(Faction::Gdo, b))
}

fn owned_by(sim: &Sim, p: PlayerId) -> Vec<ObjectId> {
    sim.objects().filter(|o| o.owner == Some(p)).map(|o| o.id).collect()
}

/// A side with only units loses when its last unit dies.
#[test]
fn a_side_with_only_units_loses_when_its_last_unit_dies() {
    let mut t = started(two_sides(peacekeepers(2, 500.0), peacekeepers(1, 3500.0)));
    t.without_auto_targeting();
    let ids = owned_by(t.sim(), P1);
    t.debug_at(3, remove(ids[0])).run_until(5);
    assert_eq!(defeated_at(&t, P1), None, "one unit is left");
    t.debug_at(6, remove(ids[1])).run_until(8);
    assert_eq!(defeated_at(&t, P1), Some(6));
    assert_eq!(defeated_at(&t, P2), None);
    assert_eq!(game_overs(&t), [(6, vec![P2])]);
}

/// Without the flag the rule of the last structure stands: a side with only units is never defeated.
#[test]
fn without_the_flag_a_side_with_no_structure_is_never_defeated() {
    let mut t = started_without(two_sides(peacekeepers(1, 500.0), peacekeepers(1, 3500.0)), |c| {
        c.defeat_when_nothing_left = false
    });
    t.without_auto_targeting();
    let ids = owned_by(t.sim(), P1);
    t.debug_at(3, remove(ids[0])).run_until(8);
    assert_eq!(defeated_at(&t, P1), None);
    assert_eq!(game_overs(&t), []);
}

/// Both sides' last objects lost in the same tick: a draw.
#[test]
fn both_sides_losing_their_last_objects_together_is_a_draw() {
    let mut t = started(two_sides(peacekeepers(1, 500.0), peacekeepers(1, 3500.0)));
    t.without_auto_targeting();
    let (a, b) = (owned_by(t.sim(), P1)[0], owned_by(t.sim(), P2)[0]);
    t.debug_at(4, remove(a)).debug_at(4, remove(b)).run_until(6);
    assert_eq!((defeated_at(&t, P1), defeated_at(&t, P2)), (Some(4), Some(4)));
    assert_eq!(game_overs(&t), [(4, vec![])]);
    assert!(t.sim().outcome().unwrap().is_draw());
}

/// A side with only mines left has lost (the design's check): the mine doesn't count.
#[test]
fn a_side_with_only_a_mine_left_has_lost() {
    let mut t = started(two_sides(peacekeepers(1, 500.0), peacekeepers(1, 3500.0)));
    t.without_auto_targeting();
    t.debug_at(
        2,
        DebugCommand::Spawn {
            kind: ObjectKind::Mine,
            owner: Some(P1),
            at: SpawnAt::Point(Vec2::new(900.0, 900.0)),
            orientation: Default::default(),
        },
    );
    let unit = owned_by(t.sim(), P1)[0];
    t.run_until(3);
    assert!(
        t.sim()
            .objects()
            .any(|o| o.kind == ObjectKind::Mine && o.owner == Some(P1)),
        "the mine is there while the unit lives"
    );
    t.debug_at(4, remove(unit)).run_until(6);
    assert_eq!(defeated_at(&t, P1), Some(4));
    assert_eq!(game_overs(&t), [(4, vec![P2])]);
}

/// The last units inside a Bunker keep their side in while they live: the Bunker falls, its occupants come out
/// alive (`Place::Building`), and the side is still in the game; it loses when they die.
#[test]
fn a_side_whose_last_units_are_in_a_bunker_stays_in_while_they_live() {
    let mut bunker = structure(ObjectKind::Bunker, 28, 32);
    bunker.occupants = vec![
        sc_sim::ArenaOccupant::new(ObjectKind::Rocketman),
        sc_sim::ArenaOccupant::new(ObjectKind::Rocketman),
    ];
    let mut t = started(two_sides(vec![bunker], peacekeepers(1, 3500.0)));
    t.without_auto_targeting();
    let bunker = id_of(t.sim(), ObjectKind::Bunker);
    t.debug_at(3, remove(bunker)).run_until(8);
    assert_eq!(defeated_at(&t, P1), None, "the occupants came out alive");
    let out: Vec<_> = t
        .sim()
        .objects()
        .filter(|o| o.kind == ObjectKind::Rocketman)
        .map(|o| o.id)
        .collect();
    assert_eq!(out.len(), 2);
    t.debug_at(9, remove(out[0])).debug_at(10, remove(out[1])).run_until(12);
    assert_eq!(defeated_at(&t, P1), Some(10));
}
