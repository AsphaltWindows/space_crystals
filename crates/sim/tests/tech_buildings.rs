//! The Colonists' six tech buildings (`factions/colonists/economy.md > Warp In > Constructs List`): each is warped in
//! from an established Beacon for its cost over its WarpInTime, its HP and Shields rising from the Beacon's to its
//! own, on the footprint the Warp In derives, and stands with the stats of its file in
//! `factions/colonists/structures/`.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    BuildingOrientation, Command, ConstructionCommand, DebugCommand, Faction, ObjectId, ObjectKind, PlayerId, SpawnAt,
    TilePos,
};

use ObjectKind::{
    Beacon, ExophysicsEngine, FusionCore, Generator, NavigationSpire, PsionicAmplifier, RelayArray, StructuralAnalyzer,
};

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);
const BEACON: ObjectId = ObjectId(1);

/// A building with its cost, its WarpInTime and its stats, as the design's table gives them (the "Placeholder
/// stats" block of each building's file under `factions/colonists/structures/`; the Warp In cost and time:
/// `factions/colonists/economy.md > Warp In > Constructs List`).
struct Tech {
    kind: ObjectKind,
    cost: u32,
    frames: u32,
    size: u32,
    hp: f32,
    shields: f32,
    sight: f32,
}

#[rustfmt::skip]
const TECH: [Tech; 6] = [
    Tech { kind: ExophysicsEngine, cost: 150, frames: 1280, size: 3, hp: 450.0, shields: 50.0, sight: 4.0 },
    Tech { kind: FusionCore, cost: 150, frames: 1280, size: 3, hp: 500.0, shields: 100.0, sight: 4.0 },
    Tech { kind: RelayArray, cost: 125, frames: 960, size: 2, hp: 300.0, shields: 50.0, sight: 6.0 },
    Tech { kind: NavigationSpire, cost: 150, frames: 1280, size: 2, hp: 300.0, shields: 50.0, sight: 6.0 },
    Tech { kind: PsionicAmplifier, cost: 200, frames: 1600, size: 3, hp: 450.0, shields: 50.0, sight: 4.0 },
    Tech { kind: StructuralAnalyzer, cost: 150, frames: 1280, size: 3, hp: 450.0, shields: 50.0, sight: 4.0 },
];

/// Player 1's established Beacon 1 on tiles (8, 6) to (9, 7), and player 2's, on a flat map.
fn base() -> TestSim {
    let flat = vec![".".repeat(24); 16].join("\n");
    ScenarioBuilder::new(&flat)
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Colonists)
        .spawn(Beacon, Some(P1), SpawnAt::Tile(TilePos::new(8, 6)))
        .spawn(Generator, Some(P1), SpawnAt::Tile(TilePos::new(2, 2)))
        .spawn(Beacon, Some(P2), SpawnAt::Tile(TilePos::new(16, 12)))
        .start()
}

fn warp(kind: ObjectKind) -> Command {
    Command::Construction {
        objects: vec![BEACON],
        command: ConstructionCommand::WarpIn {
            kind,
            orientation: BuildingOrientation::default(),
        },
    }
}

fn fund(crystals: u32) -> DebugCommand {
    DebugCommand::SetResources {
        player: P1,
        crystals,
        supplies: 0,
        alloys: 0,
        essence: 0,
        flux: 0,
    }
}

/// Each warps in for its cost over its WarpInTime: the cost leaves the bank as the command applies, the HP and Shields
/// are the interpolation's at half the time (the Beacon's 120 and 10 towards the building's), and the building is
/// finished, with its stats, at the end.
#[test]
fn each_tech_building_warps_in_for_its_cost_over_its_time() {
    for tech in &TECH {
        let kind = tech.kind;
        let mut t = base();
        t.debug_at(1, fund(1000)).at(1, P1, warp(kind));
        t.step();
        assert_eq!(t.sim().player(P1).unwrap().crystals, 1000 - tech.cost, "{kind:?}: cost");
        assert!(t.sim().object(BEACON).unwrap().is_transforming(), "{kind:?}");
        t.run_until(tech.frames / 2);
        let o = t.sim().object(BEACON).unwrap();
        let half = |from: f32, to: f32| from + (to - from) / 2.0;
        assert_eq!(
            (o.hp, o.max_shields()),
            (Some(half(120.0, tech.hp)), Some(half(10.0, tech.shields))),
            "{kind:?}: halfway"
        );
        assert!(o.is_transforming(), "{kind:?}: still warping in");
        t.run_until(tech.frames);
        let o = t.sim().object(BEACON).unwrap();
        assert!(!o.is_transforming(), "{kind:?}: done at its WarpInTime");
        assert_eq!(o.kind, kind);
        assert_eq!(
            (o.hp, o.max_hp(), o.max_shields()),
            (Some(tech.hp), Some(tech.hp), Some(tech.shields))
        );
        let def = kind.def();
        assert_eq!(
            (def.sight_range, def.groupable, def.armor.point),
            (tech.sight, true, 1.0),
            "{kind:?}"
        );
        let full = (tech.size * tech.size) as f32;
        assert_eq!(def.armor.full, full, "{kind:?}: the Building armor rule, n = 1");
        let p = o.placement.unwrap();
        // Centred on the Beacon, an odd-sized one with its extra row and column at the bottom-right.
        assert_eq!(
            (p.origin, p.w, p.h),
            (TilePos::new(8, 6), tech.size, tech.size),
            "{kind:?}"
        );
    }
}

/// A Beacon whose player can't afford the building doesn't warp it in, and nothing is paid.
#[test]
fn a_tech_building_needs_its_cost() {
    let mut t = base();
    t.debug_at(1, fund(124)).at(2, P1, warp(RelayArray));
    t.step();
    t.step();
    assert!(!t.sim().object(BEACON).unwrap().is_transforming());
    assert_eq!(t.sim().player(P1).unwrap().crystals, 124);
}
