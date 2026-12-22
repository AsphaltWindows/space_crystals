//! What `Scenario::validate` says of an Arena part (`core/arena.md > Setup`): one test per problem, each naming its
//! side and the object's index (`ScenarioProblem::arena_object`).

use super::*;
use sc_sim::augmentation::Augmentation;
use sc_sim::{ArenaOccupant, ArenaProblem, CornerPos, ScenarioProblem, SpawnProblem, Tech, Tile, TilePresetId};

/// The problems of the objects, as (side, index, occupant, problem).
fn object_problems(scenario: &Scenario) -> Vec<(PlayerId, usize, Option<usize>, ArenaProblem)> {
    scenario
        .validate()
        .into_iter()
        .map(|p| match p {
            ScenarioProblem::ArenaObject {
                side,
                index,
                occupant,
                problem,
                ..
            } => {
                assert_eq!(p.arena_object(), Some((side, index)));
                (side, index, occupant, problem)
            }
            other => panic!("another problem: {other:?}"),
        })
        .collect()
}

fn gdo(objects: Vec<ArenaObject>) -> Scenario {
    fight(side(Faction::Gdo, objects), side(Faction::Gdo, vec![]))
}

#[test]
fn a_fight_that_is_right_has_no_problems() {
    let s = gdo(vec![
        unit(ObjectKind::Rocketman, 1000.0, 1000.0),
        structure(ObjectKind::MissileTurret, 20, 20),
    ]);
    assert_eq!(s.validate(), []);
}

#[test]
fn two_sides_one_for_each_player() {
    let mut s = gdo(vec![]);
    s.arena.as_mut().unwrap().sides.pop();
    assert_eq!(s.validate(), [ScenarioProblem::ArenaSides { sides: 1, players: 2 }]);
}

#[test]
fn a_side_of_another_faction_than_its_player() {
    let mut s = gdo(vec![]);
    s.setup.players[1].faction = Faction::Cults;
    assert_eq!(
        s.validate(),
        [ScenarioProblem::ArenaFaction {
            side: P2,
            faction: Faction::Gdo,
            player: Faction::Cults
        }]
    );
}

#[test]
fn a_tech_of_another_factions_research() {
    let mut s = gdo(vec![]);
    s.arena.as_mut().unwrap().sides[0]
        .techs
        .insert(Tech::EnhancedConstitutionL1);
    assert_eq!(
        s.validate(),
        [ScenarioProblem::ArenaForeignTech {
            side: P1,
            tech: Tech::EnhancedConstitutionL1
        }]
    );
}

#[test]
fn a_tech_without_its_requirement() {
    let mut s = fight(side(Faction::Cults, vec![]), side(Faction::Cults, vec![]));
    s.arena.as_mut().unwrap().sides[1]
        .techs
        .insert(Tech::EnhancedConstitutionL2);
    assert_eq!(
        s.validate(),
        [ScenarioProblem::ArenaTechMissing {
            side: P2,
            tech: Tech::EnhancedConstitutionL2,
            requires: Tech::EnhancedConstitutionL1
        }]
    );
}

#[test]
fn a_unit_on_blocked_ground() {
    let mut s = gdo(vec![
        unit(ObjectKind::Rocketman, 1000.0, 1000.0),
        unit(ObjectKind::Rocketman, 20.5 * 64.0, 20.5 * 64.0),
    ]);
    s.map
        .terrain
        .set_tile(TilePos::new(20, 20), Tile::new(TilePresetId::WATER));
    assert_eq!(
        object_problems(&s),
        [(P1, 1, None, ArenaProblem::Spawn(SpawnProblem::Blocked))]
    );
}

#[test]
fn a_unit_overlapping_another_unit() {
    let s = gdo(vec![
        unit(ObjectKind::Rocketman, 1000.0, 1000.0),
        unit(ObjectKind::Rocketman, 1005.0, 1000.0),
    ]);
    assert_eq!(
        object_problems(&s),
        [(P1, 1, None, ArenaProblem::Spawn(SpawnProblem::OverlapsUnit))]
    );
}

#[test]
fn a_unit_under_a_footprint() {
    let s = gdo(vec![
        unit(ObjectKind::Rocketman, 20.5 * 64.0, 20.5 * 64.0),
        structure(ObjectKind::MissileTurret, 20, 20),
    ]);
    assert_eq!(
        object_problems(&s),
        [(P1, 1, None, ArenaProblem::Spawn(SpawnProblem::CoversUnit))]
    );
}

#[test]
fn a_structure_off_the_map() {
    let s = gdo(vec![structure(ObjectKind::MissileTurret, 64, 10)]);
    assert_eq!(
        object_problems(&s),
        [(P1, 0, None, ArenaProblem::Spawn(SpawnProblem::FootprintOffMap))]
    );
}

#[test]
fn a_structure_off_flat_ground() {
    let mut s = gdo(vec![structure(ObjectKind::MissileTurret, 20, 10)]);
    s.map.terrain.set_corner_heights(&[(CornerPos::new(20, 10), 1)].into());
    assert_eq!(
        object_problems(&s),
        [(
            P1,
            0,
            None,
            ArenaProblem::Spawn(SpawnProblem::NotFlat(TilePos::new(20, 10)))
        )]
    );
}

#[test]
fn a_structure_overlapping_another() {
    let s = gdo(vec![
        structure(ObjectKind::MissileTurret, 20, 10),
        structure(ObjectKind::MissileTurret, 20, 10),
    ]);
    assert_eq!(
        object_problems(&s),
        [(P1, 1, None, ArenaProblem::Overlap(TilePos::new(20, 10)))]
    );
}

#[test]
fn a_kind_of_another_faction() {
    let s = gdo(vec![unit(ObjectKind::Gunner, 1000.0, 1000.0)]);
    assert_eq!(
        object_problems(&s),
        [(P1, 0, None, ArenaProblem::Faction(Some(Faction::Cults)))]
    );
}

#[test]
fn a_structure_that_is_not_a_defensive_one() {
    let s = gdo(vec![structure(ObjectKind::Barracks, 20, 10)]);
    assert_eq!(object_problems(&s), [(P1, 0, None, ArenaProblem::NotPlaceable)]);
}

/// An operator's drone comes only with its operator: placed alone it is refused as not placeable.
#[test]
fn an_operators_drone_placed_alone() {
    let s = gdo(vec![unit(ObjectKind::OperatorDrone, 1000.0, 1000.0)]);
    assert_eq!(object_problems(&s), [(P1, 0, None, ArenaProblem::NotPlaceable)]);
}

#[test]
fn an_occupant_the_structure_does_not_admit() {
    let mut bunker = structure(ObjectKind::Bunker, 20, 10);
    bunker.occupants = vec![ArenaOccupant::new(ObjectKind::Hornet)];
    assert_eq!(
        object_problems(&gdo(vec![bunker])),
        [(P1, 0, Some(0), ArenaProblem::NotAdmitted)]
    );
}

#[test]
fn more_occupants_than_there_is_room_for() {
    let capacity = ObjectKind::Bunker.def().doors().unwrap().capacity;
    let mut bunker = structure(ObjectKind::Bunker, 20, 10);
    bunker.occupants = (0..=capacity)
        .map(|_| ArenaOccupant::new(ObjectKind::Peacekeeper))
        .collect();
    assert_eq!(
        object_problems(&gdo(vec![bunker])),
        [(P1, 0, Some(capacity as usize), ArenaProblem::NoRoom { capacity })]
    );
}

#[test]
fn energy_for_a_kind_without_a_pool() {
    let mut rocketman = unit(ObjectKind::Rocketman, 1000.0, 1000.0);
    rocketman.energy = Some(5);
    assert_eq!(
        object_problems(&gdo(vec![rocketman])),
        [(P1, 0, None, ArenaProblem::NoEnergyPool)]
    );
}

#[test]
fn energy_above_the_maximum_after_the_sides_research() {
    let mut disciple = unit(ObjectKind::Disciple, 1000.0, 1000.0);
    disciple.energy = Some(1_000_000);
    let s = fight(side(Faction::Cults, vec![disciple]), side(Faction::Cults, vec![]));
    let problems = object_problems(&s);
    assert!(
        matches!(problems[..], [(P1, 0, None, ArenaProblem::TooMuchEnergy { max })] if max < 1_000_000),
        "{problems:?}"
    );
}

#[test]
fn augmentations_on_a_kind_that_cannot_take_them() {
    let mut rocketman = unit(ObjectKind::Rocketman, 1000.0, 1000.0);
    rocketman.augmentation = Augmentation {
        constitution: true,
        metabolism: false,
    };
    assert_eq!(
        object_problems(&gdo(vec![rocketman])),
        [(P1, 0, None, ArenaProblem::NotAugmentable)]
    );
}

#[test]
fn the_second_sides_problems_name_it() {
    let s = fight(
        side(Faction::Gdo, vec![unit(ObjectKind::Rocketman, 1000.0, 1000.0)]),
        side(
            Faction::Gdo,
            vec![
                unit(ObjectKind::Rocketman, 3000.0, 3000.0),
                structure(ObjectKind::Barracks, 20, 10),
            ],
        ),
    );
    assert_eq!(object_problems(&s), [(P2, 1, None, ArenaProblem::NotPlaceable)]);
}
