//! The Colonists' designed costs in their refined resources, which the built-in rules charge as Space Crystals until
//! the refineries exist (`ColonistsRules::refined_as_crystals`; `factions/colonists/overview.md > ColonistResources`):
//! here the rules charge them as themselves. Every resource of a cost is deducted, the command refused without enough
//! of each one (`factions/colonists/economy.md > Warp In > Constructs List`; `factions/colonists/structures/README.md >
//! Portal Upgrade Line`, `factions/colonists/structures/README.md > Upgrade Layout`; the units' cost lines), a
//! cancelled Warp In refunds 75% of each rounded down, and a cancelled portal upgrade in full, in its own resource.
//!
//! Player 1 is the Colonists, player 2 the GDO. Structures are spawned finished; auto-targeting is off.

use sc_sim::economy::Price;
use sc_sim::testing::{ScenarioBuilder, TestSim};
use sc_sim::{
    BuildingOrientation, Command, ConstructionCommand, DebugCommand, Faction, ObjectId, ObjectKind, PlayerCommand,
    ProductionCommand, Reject, Ruleset, SimEvent, SpawnAt, Tech, TilePos, UpgradeCommand,
};

use super::{P1, P2, one_at_a_time, set_rules};

use ObjectKind::{
    Beacon, BioPortal, Demolisher, ExophysicsEngine, FusionCore, HeavyPortal, NavigationSpire, Psion, PsionicAmplifier,
    ShieldBattery, StarPortal, StructuralAnalyzer, Warden,
};

/// A player's banks as these tests count them: Space Crystals, Alloys, Essence, Flux.
type Banks = (u32, u32, u32, u32);

/// The built-in rules charging the refined resources as themselves.
fn designed() -> Ruleset {
    let mut rules = Ruleset::builtin();
    rules.factions.colonists.refined_as_crystals = false;
    rules
}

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

/// Player 1's `kinds`, ids 1, 2, … in order, in a row from tile (3, 3), 8 tiles apart, on [`designed`] rules set in
/// tick 1, with `banks` from tick 1; run to tick 3, the rules in force.
fn game(kinds: &[ObjectKind], banks: Banks) -> TestSim {
    let mut b = ScenarioBuilder::new(&vec![".".repeat(70); 24].join("\n"))
        .faction(P1, Faction::Colonists)
        .faction(P2, Faction::Gdo);
    for (i, &kind) in (0..).zip(kinds) {
        b = b.spawn(kind, Some(P1), SpawnAt::Tile(TilePos::new(3 + 8 * i, 3)));
    }
    let mut t = b.start();
    t.without_auto_targeting();
    t.debug_at(1, set_rules(&designed()));
    t.debug_at(1, set(banks));
    t.run_until(3);
    assert!(
        !t.sim().rules().factions.colonists.refined_as_crystals,
        "the designed costs in force"
    );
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

/// Player 1 has completed each of `techs` from the next tick on.
fn give(t: &mut TestSim, techs: &[Tech]) {
    let tick = t.sim().tick() + 1;
    for &tech in techs {
        t.debug_at(tick, DebugCommand::CompleteResearch { player: P1, tech });
    }
    t.run_until(tick);
}

/// Sets player 1's banks to `to` in the next tick.
fn refill(t: &mut TestSim, to: Banks) {
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, set(to));
    t.run_until(tick);
}

/// (a) Energy Weapons Level 2, Level 1 done, is refused without 100 Essence however many Space Crystals the bank
/// holds, and taken with them.
#[test]
fn energy_weapons_2_needs_100_essence_beside_the_crystals() {
    let _one = one_at_a_time();
    let mut t = game(&[FusionCore], (10_000, 10_000, 99, 10_000));
    give(&mut t, &[Tech::EnergyWeaponsL1]);
    let level_2 = || research(1, Tech::EnergyWeaponsL2);
    assert_eq!(validate(&t, level_2()), Err(Reject::InsufficientEssence));
    refill(&mut t, (10_000, 0, 100, 0));
    next(&mut t, level_2());
    assert_eq!(banks(&t), (9_900, 0, 0, 0));
}

/// (b) Adaptive Plating Level 3, Levels 1 and 2 done, deducts 100 Space Crystals, 100 Alloys and 100 Flux as it is
/// queued.
#[test]
fn adaptive_plating_3_deducts_crystals_alloys_and_flux() {
    let _one = one_at_a_time();
    let mut t = game(&[StructuralAnalyzer], (1_000, 1_000, 1_000, 1_000));
    give(&mut t, &[Tech::AdaptivePlatingL1, Tech::AdaptivePlatingL2]);
    next(&mut t, research(1, Tech::AdaptivePlatingL3));
    assert_eq!(banks(&t), (900, 900, 1_000, 900));
}

/// Stasis Shield, a one-off of the Fusion Core's, deducts 150 Space Crystals and 150 Essence.
#[test]
fn stasis_shield_deducts_150_crystals_and_150_essence() {
    let _one = one_at_a_time();
    let mut t = game(&[FusionCore], (1_000, 1_000, 1_000, 1_000));
    next(&mut t, research(1, Tech::StasisShield));
    assert_eq!(banks(&t), (850, 1_000, 850, 1_000));
}

/// Hangar Fabricators costs no Space Crystals: researched with none, from 100 Alloys and 100 Flux, which it takes;
/// refused a Flux short.
#[test]
fn hangar_fabricators_is_researched_without_crystals() {
    let _one = one_at_a_time();
    let mut t = game(&[NavigationSpire], (0, 100, 0, 100));
    next(&mut t, research(1, Tech::HangarFabricators));
    assert_eq!(banks(&t), (0, 0, 0, 0));
    let t = game(&[NavigationSpire], (1_000, 100, 0, 99));
    assert_eq!(
        validate(&t, research(1, Tech::HangarFabricators)),
        Err(Reject::InsufficientFlux)
    );
}

/// (c) The Bio Portal's V costs 100 Alloys and no Space Crystals, and its X gives the 100 Alloys back; the Heavy
/// Portal's costs 100 Essence alone.
#[test]
fn the_bio_portals_v_costs_100_alloys_and_its_cancel_gives_them_back() {
    let _one = one_at_a_time();
    let t = game(&[BioPortal], (10_000, 99, 10_000, 10_000));
    assert_eq!(
        validate(&t, upgrade(1, UpgradeCommand::Start)),
        Err(Reject::InsufficientAlloys)
    );
    let mut t = game(&[BioPortal], (0, 100, 0, 0));
    next(&mut t, upgrade(1, UpgradeCommand::Start));
    assert_eq!(banks(&t), (0, 0, 0, 0));
    assert!(t.sim().stage_upgrade(id(1)).is_some(), "upgrading");
    next(&mut t, upgrade(1, UpgradeCommand::Cancel));
    assert_eq!(banks(&t), (0, 100, 0, 0), "the Alloys back, in full");
    let alloys = Price {
        alloys: 100,
        ..Price::default()
    };
    assert!(t.sim().events().contains(&SimEvent::StageUpgradeCancelled {
        id: id(1),
        to: HeavyPortal,
        refund: alloys,
    }));
    let t = game(&[HeavyPortal], (10_000, 10_000, 99, 10_000));
    assert_eq!(
        validate(&t, upgrade(1, UpgradeCommand::Start)),
        Err(Reject::InsufficientEssence)
    );
    let mut t = game(&[HeavyPortal], (0, 0, 100, 0));
    next(&mut t, upgrade(1, UpgradeCommand::Start));
    assert_eq!(banks(&t), (0, 0, 0, 0));
    assert_eq!(t.sim().stage_upgrade(id(1)).map(|u| u.to), Some(StarPortal));
}

/// (d) A Demolisher costs 100 Space Crystals and 150 Alloys, refused short of either.
#[test]
fn a_demolisher_costs_100_and_150_alloys() {
    let _one = one_at_a_time();
    let portal = [HeavyPortal, StructuralAnalyzer];
    let t = game(&portal, (99, 150, 0, 0));
    assert_eq!(validate(&t, train(1, Demolisher)), Err(Reject::InsufficientCrystals));
    let t = game(&portal, (100, 149, 0, 0));
    assert_eq!(validate(&t, train(1, Demolisher)), Err(Reject::InsufficientAlloys));
    let mut t = game(&portal, (100, 150, 0, 0));
    next(&mut t, train(1, Demolisher));
    assert_eq!(banks(&t), (0, 0, 0, 0));
}

/// (e) A Psion costs no Space Crystals: 50 Essence and 150 Flux, from a bank of nothing else, refused short of
/// either; its cancel gives both back in full.
#[test]
fn a_psion_costs_no_crystals() {
    let _one = one_at_a_time();
    let mut t = game(&[BioPortal, PsionicAmplifier], (0, 0, 50, 150));
    next(&mut t, train(1, Psion));
    assert_eq!(banks(&t), (0, 0, 0, 0));
    let cancel = Command::Production {
        objects: vec![id(1)],
        command: ProductionCommand::CancelProduction,
    };
    next(&mut t, cancel);
    assert_eq!(banks(&t), (0, 0, 50, 150));
    let t = game(&[BioPortal, PsionicAmplifier], (10_000, 0, 49, 150));
    assert_eq!(validate(&t, train(1, Psion)), Err(Reject::InsufficientEssence));
    let t = game(&[BioPortal, PsionicAmplifier], (10_000, 0, 50, 149));
    assert_eq!(validate(&t, train(1, Psion)), Err(Reject::InsufficientFlux));
}

/// A Shield Battery takes 100 Space Crystals and 100 Essence, refused 1 Essence short; its Heavy Portal destroyed
/// gives both back. A debug removal stands for the destruction.
#[test]
fn a_shield_battery_takes_its_essence_and_its_portal_destroyed_gives_it_back() {
    let _one = one_at_a_time();
    let kinds = [HeavyPortal, FusionCore, StructuralAnalyzer];
    let t = game(&kinds, (10_000, 10_000, 99, 10_000));
    assert_eq!(validate(&t, train(1, ShieldBattery)), Err(Reject::InsufficientEssence));
    let mut t = game(&kinds, (100, 0, 100, 0));
    next(&mut t, train(1, ShieldBattery));
    assert_eq!(banks(&t), (0, 0, 0, 0));
    let tick = t.sim().tick() + 1;
    t.debug_at(tick, DebugCommand::Remove { id: id(1) });
    t.run_until(tick);
    assert_eq!(banks(&t), (100, 0, 100, 0));
}

/// A Warden takes 175 Space Crystals and 50 Alloys, refused 1 Alloy short; its cancel gives both back.
#[test]
fn a_warden_takes_its_alloys_and_its_cancel_gives_them_back() {
    let _one = one_at_a_time();
    let kinds = [HeavyPortal, ExophysicsEngine];
    let t = game(&kinds, (10_000, 49, 10_000, 10_000));
    assert_eq!(validate(&t, train(1, Warden)), Err(Reject::InsufficientAlloys));
    let mut t = game(&kinds, (175, 50, 0, 0));
    next(&mut t, train(1, Warden));
    assert_eq!(banks(&t), (0, 0, 0, 0));
    let cancel = Command::Production {
        objects: vec![id(1)],
        command: ProductionCommand::CancelProduction,
    };
    next(&mut t, cancel);
    assert_eq!(banks(&t), (175, 50, 0, 0));
}

/// (f) A Psionic Amplifier's Warp In takes 100 Space Crystals, 50 Essence and 75 Flux, refused short of any, and its
/// cancel refunds 75% of each, rounded down each: 75, 37 and 56.
#[test]
fn a_cancelled_warp_in_refunds_75_percent_of_each_resource() {
    let _one = one_at_a_time();
    let t = game(&[Beacon], (10_000, 10_000, 10_000, 74));
    assert_eq!(validate(&t, warp(1, PsionicAmplifier)), Err(Reject::InsufficientFlux));
    let mut t = game(&[Beacon], (100, 0, 50, 75));
    next(&mut t, warp(1, PsionicAmplifier));
    assert_eq!(banks(&t), (0, 0, 0, 0));
    let cancel = Command::Construction {
        objects: vec![id(1)],
        command: ConstructionCommand::CancelTransform,
    };
    next(&mut t, cancel);
    assert_eq!(banks(&t), (75, 0, 37, 56));
    let refund = Price {
        crystals: 75,
        essence: 37,
        flux: 56,
        ..Price::default()
    };
    assert!(t.sim().events().contains(&SimEvent::TransformCancelled {
        id: id(1),
        kind: PsionicAmplifier,
        refund,
    }));
}
