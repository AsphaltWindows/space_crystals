//! The Plasma Turret (`factions/colonists/structures/plasma_turret.md`): a Beacon warps it in for 150 Space Crystals
//! over 400 frames once a Fusion Core stands (`factions/colonists/economy.md > Warp In > Constructs List`), its HP and
//! Shields rising from the Beacon's to its own; it hits the nearest ground unit in range for 20 at the end of each
//! Firing, every 20 frames, never missing, and ignores aircraft.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    BuildingOrientation, Command, ConstructionCommand, DebugCommand, Faction, ObjectId, ObjectKind, OrderKind,
    PlayerCommand, PlayerId, SimEvent, SpawnAt, Target, Tick, TilePos,
};

use ObjectKind::{Beacon, Dragonfly, FusionCore, Peacekeeper, PlasmaTurret, Prospector};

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
                kind: PlasmaTurret,
                orientation: BuildingOrientation::default(),
            },
        },
    }
}

/// Beacon 1 on tiles (8, 6) to (9, 7) with 500 Space Crystals, and a Fusion Core if `core`.
fn beacon(core: bool) -> TestSim {
    let mut b = flat().spawn(Beacon, Some(P1), SpawnAt::Tile(TilePos::new(8, 6)));
    if core {
        b = b.spawn(FusionCore, Some(P1), SpawnAt::Tile(TilePos::new(20, 12)));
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

/// Without a Fusion Core the Warp In is refused; with one it takes 150 Space Crystals, and the building rises from
/// the Beacon's HP and Shields to its own over 400 frames, with the stats of its file.
#[test]
fn the_warp_in_needs_a_fusion_core_and_takes_400_frames() {
    let mut t = beacon(false);
    t.step().step();
    assert!(t.sim().validate(&warp()).is_err(), "no Fusion Core");

    let mut t = beacon(true);
    t.at(1, P1, warp().command);
    t.step();
    assert_eq!(t.sim().player(P1).unwrap().crystals, 500 - 150);
    assert!(t.sim().object(id(1)).unwrap().is_transforming());
    t.run_until(800);
    let o = t.sim().object(id(1)).unwrap();
    assert!(!o.is_transforming(), "done at its WarpInTime");
    assert_eq!(o.kind, PlasmaTurret);
    assert_eq!(
        (o.hp, o.max_hp(), o.max_shields()),
        (Some(250.0), Some(250.0), Some(50.0))
    );
    let p = o.placement.unwrap();
    assert_eq!((p.origin, p.w, p.h), (TilePos::new(8, 6), 2, 2));
}

/// A finished Plasma Turret 1 at tiles (8, 6) to (9, 7).
fn turret() -> ScenarioBuilder {
    flat().spawn(PlasmaTurret, Some(P1), SpawnAt::Tile(TilePos::new(8, 6)))
}

fn at(tile_x: i32, tile_y: i32) -> SpawnAt {
    SpawnAt::Point(TilePos::new(tile_x, tile_y).center())
}

/// The turret's hits as (tick, target, HP and Shields lost).
fn hits(t: &TestSim) -> Vec<(Tick, ObjectId, f32)> {
    (t.events().iter())
        .filter_map(|(tick, e)| match e {
            SimEvent::Hit {
                attacker,
                target,
                damage,
                shield_damage,
            } if *attacker == id(1) => Some((*tick, *target, damage + shield_damage)),
            _ => None,
        })
        .collect()
}

/// Two ground units in range (6 grid units from the turret's centre, `systems/combat.md > Range Measurement`) and a
/// third beyond: a hit lands every 20 frames, the first at the end of the first Firing (Aim 4, Firing 2), on the
/// nearest, each for 20 less its PointArmor; when the nearest is dead it takes the next, and never the one out of
/// range.
#[test]
fn it_hits_the_nearest_ground_unit_every_20_frames() {
    let mut t = turret()
        .spawn(Peacekeeper, Some(P2), at(12, 6))
        .spawn(Peacekeeper, Some(P2), at(14, 6))
        .spawn(Peacekeeper, Some(P2), at(27, 6))
        .start();
    t.run(220);
    let h = hits(&t);
    assert_eq!(h.len(), 6, "{h:?}");
    assert_eq!(h[0].0, 12, "{h:?}");
    assert!(h.windows(2).all(|w| w[1].0 - w[0].0 == 40), "{h:?}");
    let armour = Peacekeeper.def().armor.point;
    assert!(h.iter().all(|&(_, _, lost)| lost == 20.0 - armour), "{h:?}");
    let targets: Vec<ObjectId> = h.iter().map(|&(_, target, _)| target).collect();
    assert_eq!(&targets[..4], [id(2); 4], "the nearest first: {h:?}");
    assert_eq!(&targets[4..], [id(3); 2], "then the next: {h:?}");
}

/// A unit that is nearer comes into range after the turret has chosen: it goes on with its first target.
#[test]
fn it_keeps_its_target_while_a_nearer_one_comes() {
    let mut t = turret()
        .spawn(Prospector, Some(P2), at(14, 6))
        .spawn(Prospector, Some(P2), at(16, 6))
        .start();
    t.order_at(
        2,
        P2,
        &[id(3)],
        OrderKind::Move(Target::Point(TilePos::new(11, 7).center())),
        false,
    );
    let mut nearer = None;
    for tick in 1..=400 {
        t.run_until(tick);
        if nearer.is_none() && t.pos(3).distance(t.pos(1)) < t.pos(2).distance(t.pos(1)) {
            nearer = Some(tick);
        }
    }
    let nearer = nearer.expect("the second unit came nearer than the first");
    let h = hits(&t);
    let after: Vec<_> = h.iter().filter(|&&(tick, ..)| tick > nearer).collect();
    assert!(after.len() >= 2, "{nearer} {h:?}");
    assert!(h.iter().all(|&(_, target, _)| target == id(2)), "{nearer} {h:?}");
}

/// An aircraft in range, and a ground unit beyond it: the Plasma Turret fires at neither.
#[test]
fn it_ignores_aircraft_and_ground_units_out_of_range() {
    let mut t = turret()
        .spawn(Dragonfly, Some(P2), at(12, 6))
        .spawn(Peacekeeper, Some(P2), at(26, 6))
        .start();
    t.run(240);
    assert!(hits(&t).is_empty());
}
