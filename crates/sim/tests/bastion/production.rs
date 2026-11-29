//! `factions/cults/units/bastion.md > Produced at`, `> TechPrerequisite`: the Chop Shop makes it of 4 Recruits for
//! 250 Space Crystals in 480 frames, once its player owns a Machine Shop.

use sc_sim::{BuildingOrientation, DebugCommand, ProductionCommand, RecruitKind, TilePos};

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

/// Player 1's Chop Shop (1) and Armory (2), with `recruits` Recruits inside the Chop Shop and 1000 Space Crystals.
fn scene(recruits: u32) -> TestSim {
    let mut b = cults(40, 22)
        .spawn(ObjectKind::ChopShop, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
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
    step_to(&mut t, 400, "they go in", |t| {
        t.sim().held_in(CS).len() as u32 == recruits
    });
    t
}

/// A Machine Shop of player 1's, spawned next tick; its id.
fn machine_shop(t: &mut TestSim) -> ObjectId {
    let shop = id(next_id(t));
    let tick = t.sim().tick() + 1;
    t.debug_at(
        tick,
        DebugCommand::Spawn {
            kind: ObjectKind::MachineShop,
            owner: Some(P1),
            at: SpawnAt::Tile(TilePos::new(2, 12)),
            orientation: BuildingOrientation::default(),
        },
    );
    t.run_until(tick);
    assert_eq!(t.sim().object(shop).map(|o| o.kind), Some(ObjectKind::MachineShop));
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

/// R is refused without a Machine Shop, and with one the 4 Recruits become a Bastion 480 ticks later.
#[test]
fn r_needs_a_machine_shop_and_four_recruits_become_a_bastion_480_ticks_later() {
    let mut t = scene(4);
    assert_eq!(
        validate(&t, P1, train()),
        Err(Reject::Requires(ObjectKind::MachineShop))
    );
    machine_shop(&mut t);
    assert_eq!(validate(&t, P1, train()), Ok(()));
    let start = t.sim().tick() + 1;
    t.at(start, P1, train());
    t.run_until(start);
    assert_eq!(t.sim().player(P1).map(|p| p.crystals), Some(1000 - 250), "paid");
    t.run_until(start + 478);
    assert_eq!(produced(&t), []);
    t.run_until(start + 479);
    let [(tick, unit)] = produced(&t)[..] else {
        panic!("{:?}", produced(&t))
    };
    assert_eq!(tick, start + 479);
    let o = t.sim().object(unit).expect("out");
    assert_eq!((o.kind, o.hp), (BASTION, Some(600.0)));
    assert_eq!(t.sim().held_in(CS).len(), 0, "all four Recruits went into it");
}

/// With 3 Recruits it can't start, Machine Shop or no.
#[test]
fn three_recruits_cant_start_one() {
    let mut t = scene(3);
    machine_shop(&mut t);
    assert_eq!(validate(&t, P1, train()), Err(Reject::NoRecruit(RecruitKind::Plain)));
}

/// Units already queued finish if the Machine Shop is lost (`core/tech_and_research.md > Unit Prerequisites`).
#[test]
fn a_queued_bastion_finishes_without_the_machine_shop() {
    let mut t = scene(4);
    let shop = machine_shop(&mut t);
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, train());
    t.debug_at(tick + 1, DebugCommand::Remove { id: shop });
    t.run_until(tick + 600);
    assert_eq!(produced(&t).len(), 1);
}
