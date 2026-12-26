//! The Colonists' costs on the built-in rules, through the gate: each Alloys, Essence and Flux amount of a cost charged
//! as as many Space Crystals until the refineries exist (`ColonistsRules::refined_as_crystals`;
//! `factions/colonists/overview.md > ColonistResources`), so a Space Crystals bank alone pays for everything, and the
//! refunds follow what was paid; the Demolisher's time, the Transporter's two prerequisites and the defences' price
//! in Space Crystals alone. The designed costs, each resource as itself, are `rules/refined_costs.rs`'s.
//!
//! Player 1 is the Colonists, player 2 the GDO. Structures are spawned finished; auto-targeting is off.

use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    BuildingOrientation, Command, ConstructionCommand, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand,
    PlayerId, ProductionCommand, Reject, SimEvent, SpawnAt, Tech, Tick, TilePos, UpgradeCommand,
};

use ObjectKind::{
    Beacon, BioPortal, Demolisher, ExophysicsEngine, FusionCore, HeavyPortal, NavigationSpire, Observer, PlasmaTurret,
    Psion, PsionicAmplifier, RelayArray, RoboPortal, Skysling, StarPortal, StructuralAnalyzer, Transporter,
};

/// Space Crystals alone, `n` of them.
fn crystals(n: u32) -> Banks {
    (n, 0, 0, 0)
}

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

/// A player's banks as these tests count them: Space Crystals, Alloys, Essence, Flux.
type Banks = (u32, u32, u32, u32);

fn id(n: u32) -> ObjectId {
    ObjectId(n)
}

fn set(banks: Banks) -> DebugCommand {
    let (crystals, alloys, essence, flux) = banks;
    DebugCommand::SetResources {
        player: P1,
        crystals,
        supplies: 0,
        alloys,
        essence,
        flux,
    }
}

/// Player 1's `kinds`, ids 1, 2, … in order, in a row from tile (3, 3), 8 tiles apart, with `banks` from tick 1; tick
/// 2 has run.
fn game(kinds: &[ObjectKind], banks: Banks) -> TestSim {
    let mut b = ScenarioBuilder::new(&vec![".".repeat(70); 24].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Gdo);
    for (i, &kind) in (0..).zip(kinds) {
        b = b.spawn(kind, Some(P1), SpawnAt::Tile(TilePos::new(3 + 8 * i, 3)));
    }
    let mut t = b.start();
    t.without_auto_targeting();
    t.debug_at(1, set(banks));
    t.run_until(2);
    t
}

fn banks(t: &TestSim) -> Banks {
    let p = t.sim().player(P1).expect("in the game");
    (p.crystals, p.alloys, p.essence, p.flux)
}

fn validate(t: &TestSim, command: Command) -> Result<(), Reject> {
    t.sim().validate(&PlayerCommand { player: P1, command })
}

/// Schedules player 1's `command` for the next tick and runs it, after checking that the gate takes it.
fn next(t: &mut TestSim, command: Command) {
    assert_eq!(validate(t, command.clone()), Ok(()), "{command:?}");
    let tick = t.sim().tick() + 1;
    t.at(tick, P1, command);
    t.run_until(tick);
}

fn train(producer: u32, kind: ObjectKind) -> Command {
    Command::Production {
        objects: vec![id(producer)],
        command: ProductionCommand::Train(kind),
    }
}

fn research(building: u32, tech: Tech) -> Command {
    Command::Production {
        objects: vec![id(building)],
        command: ProductionCommand::Research(tech),
    }
}

fn upgrade(portal: u32, command: UpgradeCommand) -> Command {
    Command::Upgrade {
        objects: vec![id(portal)],
        command,
    }
}

fn warp(beacon: u32, kind: ObjectKind) -> Command {
    Command::Construction {
        objects: vec![id(beacon)],
        command: ConstructionCommand::WarpIn {
            kind,
            orientation: BuildingOrientation::default(),
        },
    }
}

fn cancel_warp(beacon: u32) -> Command {
    Command::Construction {
        objects: vec![id(beacon)],
        command: ConstructionCommand::CancelTransform,
    }
}

/// Player 1 has completed each of `techs` from the next tick on.
fn give(t: &mut TestSim, techs: &[Tech]) {
    let tick = t.sim().tick() + 1;
    for &tech in techs {
        t.debug_at(tick, DebugCommand::CompleteResearch { player: P1, tech });
    }
    t.run_until(tick);
}

/// The ticks the unit `producer` makes takes, from the tick it is queued to the one it comes out, both counted: runs
/// at most `limit` ticks.
fn ticks_to_produce(t: &mut TestSim, producer: u32, limit: Tick) -> Tick {
    let start = t.sim().tick();
    let produced = |t: &TestSim| {
        (t.events().iter()).find_map(|(tick, e)| match e {
            SimEvent::UnitProduced { producer: by, .. } if *by == id(producer) && *tick >= start => Some(*tick),
            _ => None,
        })
    };
    loop {
        if let Some(tick) = produced(t) {
            return tick - start + 1;
        }
        assert!(
            t.sim().tick() < start + limit,
            "no unit out of {producer} in {limit} ticks"
        );
        t.step();
    }
}

/// Verification: a Colonists player with Space Crystals alone upgrades a Bio Portal to a Heavy Portal for 100 of
/// them (its 100 Alloys), refused at 99; its cancel gives the 100 back; the Heavy Portal's upgrade costs 100 too.
#[test]
fn the_bio_portal_upgrades_for_100_crystals() {
    let t = game(&[BioPortal], crystals(99));
    assert_eq!(
        validate(&t, upgrade(1, UpgradeCommand::Start)),
        Err(Reject::InsufficientCrystals)
    );
    let mut t = game(&[BioPortal], crystals(100));
    next(&mut t, upgrade(1, UpgradeCommand::Start));
    assert_eq!(banks(&t), crystals(0));
    next(&mut t, upgrade(1, UpgradeCommand::Cancel));
    assert_eq!(banks(&t), crystals(100), "refunded in full, as paid");
    let mut t = game(&[HeavyPortal], crystals(100));
    next(&mut t, upgrade(1, UpgradeCommand::Start));
    assert_eq!(banks(&t), crystals(0));
    assert_eq!(t.sim().stage_upgrade(id(1)).map(|u| u.to), Some(StarPortal));
}

/// Verification: a Psion costs 200 Space Crystals (its 50 Essence and 150 Flux), refused at 199.
#[test]
fn a_psion_costs_200_crystals() {
    let t = game(&[BioPortal, PsionicAmplifier], crystals(199));
    assert_eq!(validate(&t, train(1, Psion)), Err(Reject::InsufficientCrystals));
    let mut t = game(&[BioPortal, PsionicAmplifier], crystals(200));
    next(&mut t, train(1, Psion));
    assert_eq!(banks(&t), crystals(0));
}

/// Verification: a Fusion Core warps in for 150 Space Crystals (100 and its 50 Essence), refused at 149; a cancel
/// refunds 75% of the 150 paid, 112.
#[test]
fn a_fusion_core_warps_in_for_150_crystals() {
    let t = game(&[Beacon], crystals(149));
    assert_eq!(validate(&t, warp(1, FusionCore)), Err(Reject::InsufficientCrystals));
    let mut t = game(&[Beacon], crystals(150));
    next(&mut t, warp(1, FusionCore));
    assert_eq!(banks(&t), crystals(0));
    next(&mut t, cancel_warp(1));
    assert_eq!(banks(&t), crystals(112));
}

/// The research levels and one-offs in Space Crystals alone: Adaptive Plating Level 3 300, Stasis Shield 300 and
/// Hangar Fabricators 200 (`factions/colonists/structures/README.md > Upgrade Layout`).
#[test]
fn research_costs_its_refined_amounts_in_crystals() {
    let mut t = game(&[StructuralAnalyzer, FusionCore, NavigationSpire], crystals(1_000));
    give(&mut t, &[Tech::AdaptivePlatingL1, Tech::AdaptivePlatingL2]);
    next(&mut t, research(1, Tech::AdaptivePlatingL3));
    assert_eq!(banks(&t), crystals(700));
    next(&mut t, research(2, Tech::StasisShield));
    assert_eq!(banks(&t), crystals(400));
    next(&mut t, research(3, Tech::HangarFabricators));
    assert_eq!(banks(&t), crystals(200));
}

/// (d) A Demolisher takes 25 s, 800 frames, and costs 250 Space Crystals (100 and its 150 Alloys)
/// (`factions/colonists/units/demolisher.md`).
#[test]
fn a_demolisher_takes_25_seconds() {
    let portal = [HeavyPortal, StructuralAnalyzer];
    let t = game(&portal, crystals(249));
    assert_eq!(validate(&t, train(1, Demolisher)), Err(Reject::InsufficientCrystals));
    let mut t = game(&portal, crystals(250));
    next(&mut t, train(1, Demolisher));
    assert_eq!(banks(&t), crystals(0));
    assert_eq!(ticks_to_produce(&mut t, 1, 900), 800);
}

/// (g) The Transporter's E is refused with a Relay Array alone, for want of a Fusion Core, and taken once both stand,
/// for 150 Space Crystals (50 and its 100 Essence); the Observer's needs the Relay Array alone
/// (`factions/colonists/units/transporter.md`).
#[test]
fn the_transporter_needs_a_relay_array_and_a_fusion_core() {
    let t = game(&[RoboPortal, RelayArray], crystals(10_000));
    assert_eq!(validate(&t, train(1, Transporter)), Err(Reject::Requires(FusionCore)));
    assert_eq!(validate(&t, train(1, Observer)), Ok(()));
    let t = game(&[RoboPortal, FusionCore], crystals(10_000));
    assert_eq!(validate(&t, train(1, Transporter)), Err(Reject::Requires(RelayArray)));
    let mut t = game(&[RoboPortal, RelayArray, FusionCore], crystals(10_000));
    next(&mut t, train(1, Transporter));
    assert_eq!(banks(&t), crystals(9_850));
}

/// The defences cost Space Crystals alone: the Plasma Turret and the Skysling warp in for 150 Space Crystals, refused
/// at 149 whatever else the banks hold (`factions/colonists/economy.md > Warp In > Constructs List`).
#[test]
fn the_defences_warp_in_with_crystals_alone() {
    for (defence, prerequisite) in [(PlasmaTurret, FusionCore), (Skysling, ExophysicsEngine)] {
        let mut t = game(&[Beacon, prerequisite], crystals(150));
        next(&mut t, warp(1, defence));
        assert_eq!(banks(&t), crystals(0), "{defence:?}");
        let t = game(&[Beacon, prerequisite], (149, 10_000, 10_000, 10_000));
        assert_eq!(
            validate(&t, warp(1, defence)),
            Err(Reject::InsufficientCrystals),
            "{defence:?}"
        );
    }
}
