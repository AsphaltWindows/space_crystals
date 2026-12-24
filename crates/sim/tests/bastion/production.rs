//! `factions/cults/units/bastion.md > Produced at`, `> TechPrerequisite`: the Junkyard makes it of 1 Recruit for
//! 400 Space Crystals in 15 seconds, once its player owns a Grease Pit.

use sc_sim::{BuildingOrientation, DebugCommand, ProductionCommand, RecruitKind, TilePos, secs};

use super::*;

const CS: ObjectId = ObjectId(1);

fn train() -> Command {
    Command::Production {
        objects: vec![CS],
        command: ProductionCommand::TrainFrom {
            kind: BASTION,
            from: RecruitKind::Plain,
        },
    }
}

/// `factions/cults/units/bastion.md > Produced at`: 15 seconds.
const BUILD: Tick = secs(15.0);

/// Player 1's Junkyard (1) and Armory (2), with `recruits` Recruits inside the Junkyard and 1000 Space Crystals.
fn scene(recruits: u32) -> TestSim {
    let mut b = cults(40, 22)
        .spawn(ObjectKind::Junkyard, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .spawn(ObjectKind::Armory, Some(P1), SpawnAt::Tile(TilePos::new(2, 2)));
    for i in 0..recruits {
        b = b.spawn(
            RECRUIT,
            Some(P1),
            SpawnAt::Point(Vec2::new(1150.0, 704.0 + 64.0 * i as f32)),
        );
    }
    let mut t = b.start();
    t.without_auto_targeting();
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
    let walk_in: Vec<ObjectId> = (0..recruits).map(|i| id(3 + i)).collect();
    t.order_at(2, P1, &walk_in, OrderKind::Enter(CS), false);
    step_to(&mut t, 800, "they go in", |t| {
        t.sim().held_in(CS).len() as u32 == recruits
    });
    t
}

/// A Grease Pit of player 1's, spawned next tick; its id.
fn grease_pit(t: &mut TestSim) -> ObjectId {
    let shop = id(next_id(t));
    let tick = t.sim().tick() + 1;
    t.debug_at(
        tick,
        DebugCommand::Spawn {
            kind: ObjectKind::GreasePit,
            owner: Some(P1),
            at: SpawnAt::Tile(TilePos::new(2, 12)),
            orientation: BuildingOrientation::default(),
        },
    );
    t.run_until(tick);
    assert_eq!(t.sim().object(shop).map(|o| o.kind), Some(ObjectKind::GreasePit));
    shop
}

fn produced(t: &TestSim) -> Vec<(Tick, ObjectId)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match *e {
            SimEvent::UnitProduced { unit, .. } => Some((*tick, unit)),
            _ => None,
        })
        .collect()
}

/// R is refused without a Grease Pit, and with one a Recruit becomes a Bastion 15 seconds later.
#[test]
fn r_needs_a_grease_pit_and_one_recruit_becomes_a_bastion_15_seconds_later() {
    let mut t = scene(1);
    assert_eq!(validate(&t, P1, train()), Err(Reject::Requires(ObjectKind::GreasePit)));
    grease_pit(&mut t);
    assert_eq!(validate(&t, P1, train()), Ok(()));
    let start = t.sim().tick() + 1;
    t.at(start, P1, train());
    t.run_until(start);
    assert_eq!(t.sim().player(P1).map(|p| p.crystals), Some(1000 - 400), "paid");
    t.run_until(start + BUILD - 2);
    assert_eq!(produced(&t), []);
    t.run_until(start + BUILD - 1);
    let [(tick, unit)] = produced(&t)[..] else {
        panic!("{:?}", produced(&t))
    };
    assert_eq!(tick, start + BUILD - 1);
    let o = t.sim().object(unit).expect("out");
    assert_eq!((o.kind, o.hp), (BASTION, Some(750.0)));
    assert_eq!(t.sim().held_in(CS).len(), 0, "its Recruit went into it");
}

/// With no Recruit it can't start, Grease Pit or no.
#[test]
fn no_recruit_cant_start_one() {
    let mut t = scene(0);
    grease_pit(&mut t);
    assert_eq!(validate(&t, P1, train()), Err(Reject::NoRecruit(RecruitKind::Plain)));
}

/// Units already queued finish if the Grease Pit is lost (`core/tech_and_research.md > Unit Prerequisites`).
#[test]
fn a_queued_bastion_finishes_without_the_grease_pit() {
    let mut t = scene(1);
    let shop = grease_pit(&mut t);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, train());
    t.debug_at(tick + 1, DebugCommand::Remove { id: shop });
    t.run_until(tick + 600);
    assert_eq!(produced(&t).len(), 1);
}

/// The Cults' Unit Control display rises by 1 for a Bastion (`factions/cults/overview.md > Unit Control`); the Recruit
/// that drives one was counted already, so training it changes the total by nothing.
#[test]
fn it_costs_one_unit_control() {
    let used = |t: &TestSim| t.sim().army_cap(P1).map(|cap| cap.used);
    let mut t = scene(0);
    let before = used(&t);
    let tick = t.sim().tick() + 1;
    t.debug_at(
        tick,
        DebugCommand::Spawn {
            kind: BASTION,
            owner: Some(P1),
            at: SpawnAt::Point(Vec2::new(1000.0, 1200.0)),
            orientation: BuildingOrientation::default(),
        },
    );
    t.run_until(tick);
    assert_eq!(used(&t).zip(before).map(|(a, b)| a - b), Some(1));
}

/// Training a Bastion leaves the Cults' Unit Control total as it was (`factions/cults/overview.md > Unit Control`): the
/// Recruit it consumes stops counting, and the Bastion counts 1 in its place.
#[test]
fn training_one_leaves_the_unit_control_total_unchanged() {
    let used = |t: &TestSim| t.sim().army_cap(P1).map(|cap| cap.used);
    let mut t = scene(1);
    grease_pit(&mut t);
    let before = used(&t);
    assert!(before.is_some(), "the Cults count it");
    let start = t.sim().tick() + 1;
    t.at(start, P1, train());
    t.run_until(start + BUILD);
    assert_eq!(produced(&t).len(), 1, "the Bastion is out");
    assert_eq!(used(&t), before);
}
