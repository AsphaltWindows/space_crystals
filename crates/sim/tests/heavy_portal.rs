//! The Heavy Portal (`factions/colonists/structures/heavy_portal.md`), the Bio Portal's upgrade
//! (`factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal`): V needs an empty queue and
//! pays 150 Space Crystals when ordered; the portal is a Bio Portal, producing nothing, for 480 frames; X refunds in
//! full; the finished Heavy Portal keeps the portal's damage, rally point and place. It can't be warped in and trains
//! only vehicles.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    BuildingOrientation, Command, ConstructionCommand, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind,
    PlayerCommand, PlayerId, ProductionCommand, Reject, SpawnAt, Target, TilePos, UpgradeCommand, Vec2,
};

use ObjectKind::{Beacon, BioPortal, HeavyPortal, Rocketman, SabreLegionnaire};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

/// `portals` Bio Portals, the player's, from tile (2, 2) in a row, with `crystals` in the bank from tick 1.
fn game(portals: i32, crystals: u32) -> TestSim {
    let mut b = ScenarioBuilder::new(&vec![".".repeat(40); 20].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Gdo);
    for i in 0..portals {
        b = b.spawn(BioPortal, Some(P1), SpawnAt::Tile(TilePos::new(2 + 6 * i, 2)));
    }
    let mut t = b.start();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t.step().step();
    t
}

fn upgrade(objects: &[ObjectId], command: UpgradeCommand) -> Command {
    Command::Upgrade {
        objects: objects.to_vec(),
        command,
    }
}

fn production(portal: u32, command: ProductionCommand) -> Command {
    Command::Production {
        objects: vec![id(portal)],
        command,
    }
}

fn train() -> ProductionCommand {
    ProductionCommand::Train(SabreLegionnaire)
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

fn crystals(t: &TestSim) -> u32 {
    t.sim().player(P1).unwrap().crystals
}

fn kind(t: &TestSim, n: u32) -> ObjectKind {
    t.sim().object(id(n)).unwrap().kind
}

/// V is refused while a unit is queued; with an empty queue it takes 150 Space Crystals at once.
#[test]
fn v_needs_an_empty_queue_and_costs_150() {
    let mut t = game(1, 1000);
    t.at(t.sim().tick() + 1, P1, production(1, train()));
    t.step();
    assert!(matches!(
        validate(&t, upgrade(&[id(1)], UpgradeCommand::Start)),
        Err(Reject::QueueNotEmpty(_))
    ));

    let mut t = game(1, 1000);
    t.at(t.sim().tick() + 1, P1, upgrade(&[id(1)], UpgradeCommand::Start));
    t.step();
    assert_eq!(crystals(&t), 850);
    assert!(t.sim().object(id(1)).unwrap().stage_upgrade.is_some());
}

/// During the upgrade a Train is refused and the portal is still a Bio Portal, with its HP and Shields; X gives the
/// 150 back and the portal trains again.
#[test]
fn during_the_upgrade_it_trains_nothing_and_x_refunds() {
    let mut t = game(1, 1000);
    t.at(t.sim().tick() + 1, P1, upgrade(&[id(1)], UpgradeCommand::Start));
    t.run(240);
    assert!(matches!(
        validate(&t, production(1, train())),
        Err(Reject::Upgrading(_))
    ));
    let o = t.sim().object(id(1)).unwrap();
    assert_eq!(o.kind, BioPortal);
    assert_eq!((o.max_hp(), o.max_shields()), (Some(250.0), Some(15.0)));

    t.at(t.sim().tick() + 1, P1, upgrade(&[id(1)], UpgradeCommand::Cancel));
    t.step();
    assert_eq!(crystals(&t), 1000, "refunded in full");
    assert_eq!(kind(&t, 1), BioPortal);
    assert_eq!(validate(&t, production(1, train())), Ok(()));
}

/// A Bio Portal hurt by a Rocketman, with a rally point, is a Heavy Portal after 480 frames, with the damage it had,
/// its rally point and its place.
#[test]
fn the_upgrade_keeps_the_damage_the_rally_point_and_the_place() {
    let mut t = game(1, 1000);
    let rally = Vec2::new(900.0, 700.0);
    t.at(
        t.sim().tick() + 1,
        P1,
        production(1, ProductionCommand::SetRally(Target::Point(rally))),
    );
    let before = t.sim().object(id(1)).unwrap().placement.unwrap();
    let tick = t.sim().tick() + 1;
    t.spawn_unit_at(tick, Rocketman, P2, TilePos::new(2, 8).center());
    t.step();
    t.order_at(t.sim().tick() + 1, P2, &[id(2)], OrderKind::Attack(id(1)), false);
    for _ in 0..600 {
        t.step();
        let o = t.sim().object(id(1)).unwrap();
        if o.hp.unwrap() < 250.0 {
            break;
        }
    }
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::Remove { id: id(2) });
    t.step();
    let o = t.sim().object(id(1)).unwrap();
    let (hurt, shields) = (250.0 - o.hp.unwrap(), o.shields.unwrap());
    assert!(hurt > 0.0, "the portal is hurt");
    let rally_before = o.production.as_ref().unwrap().rally;

    t.at(t.sim().tick() + 1, P1, upgrade(&[id(1)], UpgradeCommand::Start));
    t.run(479);
    assert_eq!(kind(&t, 1), BioPortal, "still a Bio Portal a frame before the end");
    t.run(3);
    let o = t.sim().object(id(1)).unwrap();
    assert_eq!(o.kind, HeavyPortal);
    assert_eq!((o.max_hp(), o.max_shields()), (Some(350.0), Some(25.0)));
    assert_eq!(o.hp, Some(350.0 - hurt), "the damage stays");
    assert!(o.shields.unwrap() >= shields.min(25.0));
    assert_eq!(o.production.as_ref().unwrap().rally, rally_before);
    assert!(rally_before.is_some());
    let after = o.placement.unwrap();
    assert_eq!((after.origin, after.w, after.h), (before.origin, before.w, before.h));
}

/// Two portals selected and the bank paying for one: one upgrades.
#[test]
fn the_bank_pays_for_one_of_two() {
    let mut t = game(2, 200);
    t.at(t.sim().tick() + 1, P1, upgrade(&[id(1), id(2)], UpgradeCommand::Start));
    t.step();
    assert_eq!(crystals(&t), 50);
    let upgrading = |n| t.sim().object(id(n)).unwrap().stage_upgrade.is_some();
    assert_eq!((upgrading(1), upgrading(2)), (true, false));
}

/// A finished Heavy Portal has the stats of its file, a Beacon can't warp one in, and it trains no infantry.
#[test]
fn a_heavy_portal_is_not_warped_in_and_trains_no_infantry() {
    let mut t = ScenarioBuilder::new(&vec![".".repeat(30); 20].join("\n"))
        .faction(P1, Faction::Colonists)
        .spawn(Beacon, Some(P1), SpawnAt::Tile(TilePos::new(12, 8)))
        .spawn(HeavyPortal, Some(P1), SpawnAt::Tile(TilePos::new(2, 2)))
        .start();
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
    t.step().step();
    let o = t.sim().object(id(2)).unwrap();
    assert_eq!((o.hp, o.shields), (Some(350.0), Some(25.0)));
    let warp = Command::Construction {
        objects: vec![id(1)],
        command: ConstructionCommand::WarpIn {
            kind: HeavyPortal,
            orientation: BuildingOrientation::default(),
        },
    };
    assert!(validate(&t, warp).is_err(), "it is only an upgrade");
    assert!(
        validate(&t, production(2, train())).is_err(),
        "no Legionnaire in its list"
    );
    assert!(
        validate(&t, upgrade(&[id(2)], UpgradeCommand::Start)).is_err(),
        "no stage after it yet"
    );
}
