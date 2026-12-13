//! A toggle's Tech gate (`core/tech_and_research.md > Tech Gates`; `ModeToggleDef::gate`), which no built-in def has:
//! here the rules gate the Peacekeeper's Riot Shield behind Missile Weapons Level 1, which the Arsenal offers, its
//! research shortened to [`FRAMES`] ticks. A gate is free to change (`ruleset::structure`'s `FREE`): it is read at each
//! press.
//!
//! Player 1, the GDO, on a flat 24 × 16 map, by id: its Deployment Center (Power +30), two Generators (+20 each), an
//! Arsenal (−20), a Peacekeeper with its shield down and one with its shield up (an object built in a form holds it,
//! as one of a hand-edited save or one changing hands would without its owner's technology); then player 2, the Cults,
//! with a Storage, which keeps them in the game.

use sc_sim::defs::StructureDef;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    Ability, Command, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand, ProductionCommand, Reject, Ruleset,
    SimEvent, SpawnAt, Tech, Tick, TilePos, Vec2,
};

use super::{P1, P2, check, one_at_a_time, set_rules};

const GATE: Tech = Tech::MissileWeaponsL1;
const ARSENAL: ObjectId = ObjectId(4);
const DOWN: ObjectId = ObjectId(5);
const UP: ObjectId = ObjectId(6);
/// The gate's research time on these rules.
const FRAMES: u32 = 8;

const RAISE: Ability = Ability::RiotShield { raise: true };
const LOWER: Ability = Ability::RiotShield { raise: false };

/// The built-in rules with the Riot Shield gated behind [`GATE`] (module docs), on both of the Peacekeeper's types.
fn gated() -> Ruleset {
    let mut rules = Ruleset::builtin();
    for kind in [ObjectKind::Peacekeeper, ObjectKind::PeacekeeperShielded] {
        let unit = rules.defs.get_mut(kind).unit.as_mut().expect("a unit");
        unit.mode_toggle.as_mut().expect("a toggle").gate = Some(GATE);
    }
    rules.techs.get_mut(GATE).frames = FRAMES;
    rules
}

fn tile(x: i32, y: i32) -> SpawnAt {
    SpawnAt::Tile(TilePos::new(x, y))
}

/// The game (module docs), on `rules` set in tick 1 if given, with 1000 Space Crystals for player 1; run to tick 3,
/// the rules in force.
fn game(rules: Option<&Ruleset>) -> TestSim {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(24); 16].join("\n"))
        .faction(P1, Faction::Gdo)
        .faction(P2, Faction::Cults)
        .spawn(ObjectKind::DeploymentCenter, Some(P1), tile(2, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 2))
        .spawn(ObjectKind::Generator, Some(P1), tile(8, 5))
        .spawn(ObjectKind::Arsenal, Some(P1), tile(12, 2))
        .spawn(
            ObjectKind::Peacekeeper,
            Some(P1),
            SpawnAt::Point(Vec2::new(150.0, 420.0)),
        )
        .spawn(
            ObjectKind::PeacekeeperShielded,
            Some(P1),
            SpawnAt::Point(Vec2::new(250.0, 420.0)),
        )
        .spawn(ObjectKind::Storage, Some(P2), tile(20, 13))
        .start();
    if let Some(rules) = rules {
        t.debug_at(1, set_rules(rules));
    }
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 1000,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.run_until(3);
    t
}

fn press(units: &[ObjectId], ability: Ability) -> Command {
    Command::Ability {
        units: units.to_vec(),
        ability,
    }
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn kind(t: &TestSim, id: ObjectId) -> ObjectKind {
    t.sim().object(id).expect("in the game").kind
}

/// `command` given in the next tick, and that tick run.
fn give(t: &mut TestSim, command: Command) {
    let next = t.sim().tick() + 1;
    t.at(next, P1, command);
    t.run_until(next);
}

/// Missile Weapons Level 1 queued at the Arsenal in the next tick, and run until it completes: the tick it does.
fn research(t: &mut TestSim) -> Tick {
    let research = Command::Production {
        objects: vec![ARSENAL],
        command: ProductionCommand::Research(GATE),
    };
    give(t, research);
    let completed = SimEvent::ResearchCompleted {
        producer: ARSENAL,
        tech: GATE,
    };
    for _ in 0..4 * FRAMES {
        t.step();
        if let Some(&(tick, _)) = t.events().iter().find(|(_, e)| *e == completed) {
            return tick;
        }
    }
    panic!("{GATE:?} not researched in {} ticks", 4 * FRAMES);
}

/// Without the technology, a raise is refused, naming it (`Reject::RequiresTech`), and given anyway it changes
/// nothing: the game goes on as the same game without it does, hash for hash, the Peacekeeper's shield down.
#[test]
fn a_gated_press_is_refused_and_changes_nothing() {
    let _one = one_at_a_time();
    let rules = gated();
    let mut pressed = game(Some(&rules));
    let mut not = game(Some(&rules));
    assert_eq!(
        validate(&pressed, press(&[DOWN], RAISE)),
        Err(Reject::RequiresTech(GATE))
    );
    assert_eq!(
        validate(&pressed, press(&[DOWN, UP], RAISE)),
        Err(Reject::RequiresTech(GATE))
    );
    give(&mut pressed, press(&[DOWN], RAISE));
    not.step();
    for _ in 0..10 {
        assert_eq!(pressed.step().sim().state_hash(), not.step().sim().state_hash());
    }
    assert_eq!(kind(&pressed, DOWN), ObjectKind::Peacekeeper);
}

/// Research is permanent and the gate holds no state (`core/tech_and_research.md > Research > Shared Rules` 1): once
/// the technology completes, the next raise of the Peacekeeper made before it goes through.
#[test]
fn a_gated_press_goes_through_once_the_owner_has_the_technology() {
    let _one = one_at_a_time();
    let mut t = game(Some(&gated()));
    assert_eq!(validate(&t, press(&[DOWN], RAISE)), Err(Reject::RequiresTech(GATE)));
    research(&mut t);
    assert_eq!(validate(&t, press(&[DOWN], RAISE)), Ok(()));
    give(&mut t, press(&[DOWN], RAISE));
    assert_eq!(kind(&t, DOWN), ObjectKind::PeacekeeperShielded);
}

/// The press back to the first form is never gated: a Peacekeeper holding its shield up without its owner's technology
/// lowers it.
#[test]
fn the_press_back_is_free_without_the_technology() {
    let _one = one_at_a_time();
    let mut t = game(Some(&gated()));
    assert_eq!(validate(&t, press(&[UP], LOWER)), Ok(()));
    give(&mut t, press(&[UP], LOWER));
    assert_eq!(kind(&t, UP), ObjectKind::Peacekeeper);
}

/// A toggle without a gate (the built-in rules with the Riot Shield's taken off): a raise goes through without any
/// technology.
#[test]
fn an_ungated_toggle_needs_no_technology() {
    let _one = one_at_a_time();
    let mut ungated = Ruleset::builtin();
    for kind in [ObjectKind::Peacekeeper, ObjectKind::PeacekeeperShielded] {
        let unit = ungated.defs.get_mut(kind).unit.as_mut().expect("a unit");
        unit.mode_toggle.as_mut().expect("a toggle").gate = None;
    }
    let mut t = game(Some(&ungated));
    assert!(t.sim().player(P1).expect("in the game").techs.is_empty());
    assert_eq!(validate(&t, press(&[DOWN], RAISE)), Ok(()));
    give(&mut t, press(&[DOWN], RAISE));
    assert_eq!(kind(&t, DOWN), ObjectKind::PeacekeeperShielded);
}

/// A gate naming a technology that no structure type offers is refused (`Ruleset::check`), as the gated press would be
/// out of reach; one the Arsenal offers is taken.
#[test]
fn a_gate_no_structure_offers_is_refused() {
    let _one = one_at_a_time();
    let t = game(None);
    assert_eq!(check(t.sim(), &gated()), Ok(()));
    let mut unoffered = gated();
    structure(&mut unoffered, ObjectKind::Arsenal).research = None;
    let invalid = unoffered.check().expect("refused");
    assert_eq!((invalid.field.entry, invalid.field.field), ("Peacekeeper", "gate"));
}

fn structure(rules: &mut Ruleset, kind: ObjectKind) -> &mut StructureDef {
    rules.defs.get_mut(kind).structure.as_mut().expect("a structure")
}
