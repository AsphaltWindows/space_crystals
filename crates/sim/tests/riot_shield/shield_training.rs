//! The Riot Shield's Tech gate on the built-in rules (`factions/gdo/units/peacekeeper.md > Riot Shield`): Shield
//! Training, researched at the Career Campus (`factions/gdo/structures/career_campus.md > Research > Shield
//! Training`).

use sc_sim::testing::ScenarioBuilder;
use sc_sim::{DebugCommand, Faction, ProductionCommand, SpawnAt, TilePos};

use super::*;

const CAMPUS: ObjectId = ObjectId(4);
const DOWN: ObjectId = ObjectId(5);
const UP: ObjectId = ObjectId(6);

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// A new GDO game, powered, with a Career Campus (id [`CAMPUS`]), a Peacekeeper (id [`DOWN`]) and one with its shield
/// up (id [`UP`]), and the price of Shield Training in the bank; player 1 has no technology. Two ticks in.
fn game() -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 16].join("\n"))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 5))
        .spawn(ObjectKind::CareerCampus, Some(P1), tile(12, 2))
        .spawn(PK, Some(P1), SpawnAt::Point(Vec2::new(150.0, 420.0)))
        .spawn(SHIELDED, Some(P1), SpawnAt::Point(Vec2::new(250.0, 420.0)))
        .spawn(ObjectKind::Storage, Some(P2), tile(20, 13))
        .start();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 1000,
            supplies: 10,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.run_until(2);
    assert!(t.sim().player(P1).expect("in the game").techs.is_empty());
    t
}

fn press(units: &[ObjectId], ability: Ability) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: units.to_vec(),
            ability,
        },
    }
}

/// `command` given in the next tick, and that tick run.
fn give(t: &mut TestSim, command: PlayerCommand) {
    let next = t.sim().tick() + 1;
    t.at(next, command.player, command.command);
    t.run_until(next);
}

fn kind_of(t: &TestSim, id: ObjectId) -> ObjectKind {
    t.sim().object(id).expect("in the game").kind
}

/// In a new game a Peacekeeper's raise is refused, naming Shield Training, and given anyway it changes nothing: the
/// game goes on as the same game without it does, hash for hash, the shield down.
#[test]
fn in_a_new_game_a_raise_is_refused_for_want_of_shield_training() {
    let mut pressed = game();
    let mut not = game();
    let raise = press(&[DOWN], RAISE);
    assert_eq!(
        pressed.sim().validate(&raise),
        Err(Reject::RequiresTech(Tech::ShieldTraining))
    );
    give(&mut pressed, raise);
    not.step();
    for _ in 0..10 {
        assert_eq!(pressed.step().sim().state_hash(), not.step().sim().state_hash());
    }
    assert_eq!(
        (kind_of(&pressed, DOWN), shield(&pressed, DOWN.0)),
        (PK, ShieldMode::Lowered)
    );
}

/// Researched at the Career Campus, Shield Training opens the shield to every Peacekeeper, the one made before it and
/// one made after it (`core/tech_and_research.md > Research > Shared Rules` 1).
#[test]
fn once_shield_training_is_researched_every_peacekeeper_raises_its_shield() {
    let mut t = game();
    let research = Command::Production {
        objects: vec![CAMPUS],
        command: ProductionCommand::Research(Tech::ShieldTraining),
    };
    give(
        &mut t,
        PlayerCommand {
            player: P1,
            command: research,
        },
    );
    let completed = SimEvent::ResearchCompleted {
        producer: CAMPUS,
        tech: Tech::ShieldTraining,
    };
    let limit = 2 * Tech::ShieldTraining.def().frames;
    let mut done = false;
    for _ in 0..limit {
        t.step();
        if t.events().iter().any(|(_, e)| *e == completed) {
            done = true;
            break;
        }
    }
    assert!(done, "Shield Training not researched in {limit} ticks");
    assert!(t.sim().player(P1).expect("in the game").has(Tech::ShieldTraining));

    let next = t.sim().tick() + 1;
    t.spawn_unit_at(next, PK, P1, Vec2::new(350.0, 420.0)).run_until(next);
    let after = t.sim().objects().last().expect("spawned");
    let after = (after.kind == PK && after.owner == Some(P1))
        .then_some(after.id)
        .expect("the Peacekeeper made after the research");
    let raise = press(&[DOWN, after], RAISE);
    assert_eq!(t.sim().validate(&raise), Ok(()));
    give(&mut t, raise);
    t.run(T);
    for id in [DOWN, after] {
        assert_eq!(
            (kind_of(&t, id), shield(&t, id.0)),
            (SHIELDED, ShieldMode::Raised),
            "{id:?}"
        );
    }
}

/// A Peacekeeper made with its shield up lowers it without Shield Training: the press back is never gated
/// (`core/tech_and_research.md > Tech Gates`).
#[test]
fn a_shielded_peacekeeper_lowers_its_shield_without_shield_training() {
    let mut t = game();
    let lower = press(&[UP], LOWER);
    assert_eq!(t.sim().validate(&lower), Ok(()));
    give(&mut t, lower);
    t.run(T);
    assert_eq!((kind_of(&t, UP), shield(&t, UP.0)), (PK, ShieldMode::Lowered));
}
