//! The energy's integers and its regeneration where a test needs the sim's inside: a pool that regenerates by the units
//! inside it (the Shrine's rule, before the Shrine has its pool:), on an Armory a test def gives one.

use std::collections::BTreeSet;

use glam::Vec2;

use super::*;
use crate::command::{Command, PlayerCommand, TickInputs};
use crate::defs::test_defs::TestDef;
use crate::defs::{Effect, ObjectDef, ObjectKind, PoolDef, PoolStart, PoolUse, Ratio, Refill, Tech};
use crate::ids::PlayerId;
use crate::orders::OrderKind;
use crate::player::Faction;
use crate::scenario::SpawnAt;
use crate::sim::Sim;
use crate::testing::ScenarioBuilder;
use crate::testing::invariants::Invariants;
use crate::units::TICKS_PER_SECOND;
use crate::units::TilePos;

const P1: PlayerId = PlayerId(1);

/// Every rate is exact: 0.25/s → 1024 a tick, 0.5/s → 2048, 1/s → 4096, 5/s → 20480, and the thresholds (10, 50, 75)
/// compare exactly; a point is `RATIO_ONE`.
#[test]
fn the_design_s_rates_and_amounts_are_exact() {
    assert_eq!(ONE, 65_536);
    assert_eq!([0.25, 0.5, 1.0, 5.0].map(per_tick), [1024, 2048, 4096, 20_480]);
    assert_eq!(
        [10.0, 50.0, 75.0, 200.0].map(units),
        [655_360, 3_276_800, 4_915_200, 13_107_200]
    );
    assert_eq!(points(units(50.0)), 50.0);
    assert_eq!(points(3_276_800 + 2048), 50.031_25, "a tick at 0.5 a second");
    assert_eq!(units(-1.0), 0, "none below 0");
}

/// Every type's pool converts to the integers exactly, its start within its maximum and its rate a whole number of
/// units a tick, so that no rounding builds up.
#[test]
fn every_energy_pool_converts_exactly() {
    let pools: Vec<_> = (ObjectKind::ALL.iter())
        .filter_map(|&kind| Some((kind, kind.def().energy?)))
        .collect();
    assert!(pools.iter().any(|&(kind, _)| kind == ObjectKind::Disciple), "{pools:?}");
    for (
        kind,
        PoolDef {
            max,
            start,
            refill,
            min,
        },
    ) in pools
    {
        let start = match start {
            PoolStart::At(start) => start,
            PoolStart::Full => max,
            PoolStart::Empty => 0.0,
        };
        assert_eq!(min, 0.0, "{kind:?}: an energy pool has no least to switch on with");
        assert!(max > 0.0 && (0.0..=max).contains(&start), "{kind:?}: {start} of {max}");
        assert_eq!((points(units(max)), points(units(start))), (max, start), "{kind:?}");
        let (Refill::PerSecond(rate) | Refill::PerUnitInside(rate)) = refill else {
            panic!("{kind:?}: an energy pool refills by itself, {refill:?}");
        };
        assert!(rate > 0.0, "{kind:?}: {rate}");
        assert_eq!(
            per_tick(rate) * TICKS_PER_SECOND,
            units(rate),
            "{kind:?}: {rate} a second, exact a tick"
        );
    }
}

/// The rule's reach over the ruleset ([`rate_factor`], `systems/mechanics/energy_and_effects.md > Energy pools`): of
/// every research's raises of an energy pool, those of a quarter of its type's maximum, whose rate they raise by 5/4,
/// are exactly Fervor's, Power Cells' and Psionic Resonance's, on their six pools; the others (High-Density
/// Batteries') leave the rate as it is, as does a pool with no room from research.
#[test]
fn the_raises_by_a_quarter_are_fervor_s_power_cells_and_psionic_resonance_s() {
    assert_eq!(rate_factor(units(200.0), 0), Ratio::ONE);
    let (mut quarters, mut others) = (BTreeSet::new(), BTreeSet::new());
    for tech in Tech::ALL {
        for effect in tech.def().effects {
            let Effect::Capacity {
                kinds,
                pool: PoolUse::Energy,
                points,
            } = *effect
            else {
                continue;
            };
            for &kind in kinds {
                let max = max(kind).expect("a type with an energy pool");
                match rate_factor(max, units(points)) {
                    factor if factor == Ratio::new(5, 4) => quarters.insert((tech, kind)),
                    factor => {
                        assert_eq!(factor, Ratio::ONE, "{tech:?}, {kind:?}");
                        others.insert((tech, kind))
                    }
                };
            }
        }
    }
    use ObjectKind as K;
    let expected = [
        (Tech::Fervor, K::Disciple),
        (Tech::Fervor, K::PrayerMobile),
        (Tech::Fervor, K::Shrine),
        (Tech::PowerCells, K::Transporter),
        (Tech::PowerCells, K::ShieldBattery),
        (Tech::PsionicResonance, K::Psion),
    ];
    assert_eq!(quarters, BTreeSet::from(expected));
    let batteries = [K::LaserBattery, K::LaserBatteryDeployed].map(|kind| (Tech::HighDensityBatteries, kind));
    assert_eq!(others, BTreeSet::from(batteries));
}

/// Up to the maximum, never above it, and a maximum that fell takes the energy down to it.
#[test]
fn energy_regenerates_up_to_the_maximum() {
    let max = units(200.0);
    assert_eq!(regenerate(units(50.0), 2048, max), units(50.0) + 2048);
    assert_eq!(regenerate(max - 1000, 2048, max), max);
    assert_eq!(regenerate(max, 2048, max), max);
    assert_eq!(regenerate(max + 5, 0, max), max);
    assert_eq!(regenerate(u32::MAX - 1, 2048, u32::MAX), u32::MAX, "no overflow");
}

/// A spell spends all of a cost or nothing, never below 0, and needs what it needs exactly: 10 points is
/// 655,360 units, and one unit less isn't enough.
#[test]
fn spending_is_all_or_nothing_and_the_need_compares_exactly() {
    let mut energy = units(10.0);
    assert!(spend(&mut energy, per_tick(5.0)));
    assert_eq!(energy, units(10.0) - 20_480);
    let mut short = 20_479;
    assert!(!spend(&mut short, 20_480), "a tick's drain it can't pay");
    assert_eq!(short, 20_479, "nothing spent");
    let mut exact = 20_480;
    assert!(spend(&mut exact, 20_480) && exact == 0);
    let builder = ScenarioBuilder::new(&"..........\n".repeat(4)).spawn(
        ObjectKind::Disciple,
        Some(P1),
        SpawnAt::Point(Vec2::new(100.0, 100.0)),
    );
    let mut disciple = Sim::new(&builder.build()).objects().next().unwrap().clone();
    for (energy, has_ten) in [(units(10.0), true), (units(10.0) - 1, false), (units(200.0), true)] {
        disciple.energy = Some(energy);
        assert_eq!(has(&disciple, 10.0), has_ten, "{energy}");
    }
    disciple.energy = None;
    assert!(!has(&disciple, 0.0), "no pool, no energy");
}

/// A change of kind (`Sim::change_kind`): into a type with a pool, the energy kept at most its maximum, or its start;
/// into a type without one, none.
#[test]
fn a_change_of_kind_keeps_the_energy_within_the_new_pool() {
    let disciple = ObjectKind::Disciple;
    assert_eq!(
        after_change(None, disciple, 0),
        Some(units(50.0)),
        "a Recruit trained: the start"
    );
    assert_eq!(after_change(Some(units(120.0)), disciple, 0), Some(units(120.0)));
    assert_eq!(after_change(Some(units(250.0)), disciple, 0), Some(units(200.0)));
    assert_eq!(after_change(Some(units(120.0)), ObjectKind::Recruit, 0), None);
    assert_eq!(after_change(None, ObjectKind::Recruit, 0), None);
    let deployed = ObjectKind::LaserBatteryDeployed;
    assert_eq!(
        after_change(Some(units(120.0)), deployed, units(20.0)),
        Some(units(120.0)),
        "room from research kept"
    );
    assert_eq!(after_change(None, deployed, units(20.0)), Some(units(120.0)));
    assert_eq!(start(disciple), Some(units(50.0)));
    assert_eq!((max(disciple), max(ObjectKind::Recruit)), (Some(units(200.0)), None));
}

/// An Armory a test def gives a pool that regenerates by the units inside it (`Refill::PerUnitInside`, the
/// Shrine's rate per Recruit inside, `factions/cults/structures/shrine.md > Placeholder stats`), starting at 0: nothing
/// while its Recruits walk to it, 1024 a tick for each of them once inside, 2048 with both, and nothing again once they
/// are out (Eject All).
#[test]
fn a_pool_that_regenerates_by_the_units_inside_counts_them_each_tick() {
    let _armory = TestDef::set(ObjectDef {
        energy: Some(PoolDef {
            max: 200.0,
            start: PoolStart::At(0.0),
            refill: Refill::PerUnitInside(0.25),
            min: 0.0,
        }),
        ..ObjectKind::Armory.def().clone()
    });
    let armory = ObjectId(1);
    let builder = ScenarioBuilder::new(&"..............................\n".repeat(22))
        .faction(P1, Faction::Cults)
        .spawn(ObjectKind::Armory, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
        .spawn(ObjectKind::Recruit, Some(P1), SpawnAt::Point(Vec2::new(1050.0, 704.0)))
        .spawn(ObjectKind::Recruit, Some(P1), SpawnAt::Point(Vec2::new(1250.0, 704.0)));
    let mut sim = Sim::new(&builder.build());
    let mut invariants = Invariants::new(&sim);
    let energy = |sim: &Sim| sim.object(armory).and_then(|o| o.energy);
    assert_eq!(energy(&sim), Some(0), "its start");
    let mut step = |sim: &mut Sim, commands: Vec<PlayerCommand>| {
        let inputs = TickInputs { commands };
        sim.step(&inputs);
        invariants.check(sim, &inputs).unwrap();
    };
    let enter = Command::Order {
        units: vec![ObjectId(2), ObjectId(3)],
        kind: OrderKind::Enter(armory),
        queue: false,
    };
    step(
        &mut sim,
        vec![PlayerCommand {
            player: P1,
            command: enter,
        }],
    );
    let mut gains = Vec::new();
    for _ in 0..80 {
        let before = energy(&sim).unwrap();
        step(&mut sim, Vec::new());
        let inside = sim.held_in(armory).len() as u32;
        gains.push((inside, energy(&sim).unwrap() - before));
    }
    assert!(gains.iter().all(|&(inside, gain)| gain == 1024 * inside), "{gains:?}");
    assert_eq!(gains.first(), Some(&(0, 0)), "none inside yet");
    assert_eq!(gains.last(), Some(&(2, 2048)), "both inside");
    assert!(gains.iter().any(|&(inside, _)| inside == 1), "one in before the other");
    let eject = Command::Holding {
        objects: vec![armory],
        command: crate::command::HoldCommand::EjectAll,
    };
    step(
        &mut sim,
        vec![PlayerCommand {
            player: P1,
            command: eject,
        }],
    );
    for _ in 0..40 {
        step(&mut sim, Vec::new());
    }
    assert!(sim.held_in(armory).is_empty(), "both out");
    let before = energy(&sim);
    step(&mut sim, Vec::new());
    assert_eq!(energy(&sim), before, "none inside: no regeneration");
}
