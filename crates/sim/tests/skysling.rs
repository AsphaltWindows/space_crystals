//! The Skysling (`factions/colonists/structures/skysling.md`): a Beacon warps it in for 150 Space Crystals over 400
//! frames once an Exophysics Engine stands (`factions/colonists/economy.md > Warp In > Constructs List`), its HP and
//! Shields rising from the Beacon's to its own; it fires a salvo of five homing missiles, 2 frames apart, every 32
//! frames, at the nearest aircraft in range, 8 before armour each, and ignores ground units.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    BuildingOrientation, Command, ConstructionCommand, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand,
    PlayerId, SimEvent, SpawnAt, Tick, TilePos,
};

use ObjectKind::{Beacon, Dragonfly, ExophysicsEngine, Peacekeeper, Skysling};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn flat() -> ScenarioBuilder {
    ScenarioBuilder::new(&vec![".".repeat(30); 20].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Gdo)
}

fn warp() -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Construction {
            objects: vec![id(1)],
            command: ConstructionCommand::WarpIn {
                kind: Skysling,
                orientation: BuildingOrientation::default(),
            },
        },
    }
}

/// Beacon 1 on tiles (8, 6) to (9, 7) with 500 Space Crystals, and an Exophysics Engine if `engine`.
fn beacon(engine: bool) -> TestSim {
    let mut b = flat().spawn(Beacon, Some(P1), SpawnAt::Tile(TilePos::new(8, 6)));
    if engine {
        b = b.spawn(ExophysicsEngine, Some(P1), SpawnAt::Tile(TilePos::new(20, 12)));
    }
    let mut t = b.start();
    t.debug_at(
        1,
        DebugCommand::SetResources {
            player: P1,
            crystals: 500,
            supplies: 0,
            alloys: 0,
            essence: 0,
            flux: 0,
        },
    );
    t
}

/// Without an Exophysics Engine the Warp In is refused; with one it takes 150 Space Crystals, and the building rises
/// from the Beacon's HP and Shields to its own over 400 frames, with the stats of its file.
#[test]
fn the_warp_in_needs_an_exophysics_engine_and_takes_400_frames() {
    let mut t = beacon(false);
    t.step().step();
    assert!(t.sim().validate(&warp()).is_err(), "no Exophysics Engine");

    let mut t = beacon(true);
    t.at(1, P1, warp().command);
    t.step();
    assert_eq!(t.sim().player(P1).unwrap().crystals, 500 - 150);
    assert!(t.sim().object(id(1)).unwrap().is_transforming());
    t.run_until(200);
    let o = t.sim().object(id(1)).unwrap();
    assert!(o.is_transforming());
    assert_eq!(
        (o.hp, o.max_shields()),
        (Some(160.0), Some(30.0)),
        "halfway from 120 and 10"
    );
    t.run_until(400);
    let o = t.sim().object(id(1)).unwrap();
    assert!(!o.is_transforming(), "done at its WarpInTime");
    assert_eq!(o.kind, Skysling);
    assert_eq!(
        (o.hp, o.max_hp(), o.max_shields()),
        (Some(200.0), Some(200.0), Some(50.0))
    );
    let p = o.placement.unwrap();
    assert_eq!((p.origin, p.w, p.h), (TilePos::new(8, 6), 2, 2));
}

/// A finished Skysling 1 at tiles (8, 6) to (9, 7).
fn skysling() -> ScenarioBuilder {
    flat().spawn(Skysling, Some(P1), SpawnAt::Tile(TilePos::new(8, 6)))
}

fn at(tile_x: i32, tile_y: i32) -> SpawnAt {
    SpawnAt::Point(TilePos::new(tile_x, tile_y).center())
}

fn launches(t: &TestSim) -> Vec<(Tick, Option<ObjectId>)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match e {
            SimEvent::ProjectileLaunched {
                shooter,
                target,
                homing: true,
                ..
            } if *shooter == id(1) => Some((*tick, *target)),
            _ => None,
        })
        .collect()
}

/// Two aircraft in range, 3 and 5 tiles off the Skysling's edge, and a third beyond 7: it fires five homing missiles
/// 2 frames apart every 32 frames at the nearest, each 8 before armour, and keeps it while it lives.
#[test]
fn a_salvo_is_five_missiles_two_frames_apart_every_32_frames_at_the_nearest_aircraft() {
    let mut t = skysling()
        .spawn(Dragonfly, Some(P2), at(14, 6))
        .spawn(Dragonfly, Some(P2), at(16, 6))
        .spawn(Dragonfly, Some(P2), at(25, 6))
        .start();
    t.run(100);
    let l = launches(&t);
    assert!(l.len() >= 10, "{l:?}");
    let ticks: Vec<Tick> = l.iter().map(|&(tick, _)| tick).collect();
    assert_eq!(
        [
            ticks[1] - ticks[0],
            ticks[2] - ticks[1],
            ticks[3] - ticks[2],
            ticks[4] - ticks[3]
        ],
        [2, 2, 2, 2],
        "{ticks:?}"
    );
    assert_eq!(ticks[5] - ticks[0], 32, "{ticks:?}");
    assert!(l.iter().all(|&(_, target)| target == Some(id(2))), "{l:?}");
    let hits: Vec<f32> = (t.events().iter())
        .filter_map(|(_, e)| match e {
            SimEvent::Hit {
                attacker,
                target,
                damage,
                ..
            } if *attacker == id(1) && *target == id(2) => Some(*damage),
            _ => None,
        })
        .collect();
    assert!(hits.len() >= 5, "{hits:?}");
    assert!(
        hits.iter().all(|&d| d == 7.0),
        "8 less a Dragonfly's PointArmor 1: {hits:?}"
    );
}

/// A ground unit in range, and an aircraft beyond 7 grid units: the Skysling fires at neither.
#[test]
fn it_ignores_ground_units_and_aircraft_out_of_range() {
    let mut t = skysling()
        .spawn(Peacekeeper, Some(P2), at(12, 6))
        .spawn(Dragonfly, Some(P2), at(22, 6))
        .start();
    t.run(120);
    assert!(launches(&t).is_empty());
    assert!(
        t.events()
            .iter()
            .all(|(_, e)| !matches!(e, SimEvent::Hit { attacker, .. } if *attacker == id(1)))
    );
}
