//! The Colonists' research (`factions/colonists/structures/README.md > Upgrade Layout`): the numbers of its
//! twenty-nine technologies, data only, which the shared table holds (`defs/research.rs`, `Ruleset::techs`). Six
//! buildings offer them (`StructureDef::research`): the Fusion Core (`factions/colonists/structures/fusion_core.md >
//! Research`), the Exophysics Engine (`factions/colonists/structures/exophysics_engine.md > Research`), the Structural
//! Analyzer (`factions/colonists/structures/structural_analyzer.md > Research`), the Navigation Spire
//! (`factions/colonists/structures/navigation_spire.md > Research`), the Relay Array
//! (`factions/colonists/structures/relay_array.md > Research`) and the Psionic Amplifier
//! (`factions/colonists/structures/psionic_amplifier.md > Research`). A line has three levels, each needing only the
//! one before it, and no building requirement (`core/tech_and_research.md > Research`).
//!
//! The weapon and armour lines act through `AttackAttrs::upgrade` and `ObjectDef::armor_upgrade`. Shield Generators and
//! the eleven one-offs are technologies without effects yet: each one's doc says where its design is and which phase
//! gives it its effect.

use crate::defs::{Effect, Job, ObjectKind, PoolUse, Ratio, ResearchLine, Tech, TechDef};
use crate::economy::Price;
use crate::units::secs;

/// Every level's Space Crystals, and the amount of its building's refined resource from Level 2 and of Flux at Level 3
/// (`factions/colonists/structures/README.md > Upgrade Layout`). The Colonists pay no Supplies.
const LEVEL_CRYSTALS: u32 = 100;
const LEVEL_REFINED: u32 = 100;

/// The levels' times in frames, Level 1 to 3 (`factions/colonists/structures/README.md > Upgrade Layout`).
const LEVEL_FRAMES: [u32; 3] = [secs(60.0), secs(75.0), secs(90.0)];

/// Whether `line`'s building costs Essence, the Fusion Core's two lines, rather than Alloys, the Exophysics Engine's
/// and the Structural Analyzer's (`factions/colonists/structures/README.md > Upgrade Layout`): the refined resource
/// its Levels 2 and 3 cost.
const fn costs_essence(line: ResearchLine) -> bool {
    matches!(line, ResearchLine::ShieldGenerators | ResearchLine::EnergyWeapons)
}

/// A one-off's time in frames (`factions/colonists/structures/README.md > Upgrade Layout`).
const ONE_OFF_FRAMES: u32 = secs(60.0);

/// A one-off's price in the order Space Crystals, Alloys, Essence, Flux (`factions/colonists/structures/README.md >
/// Upgrade Layout`, its One-off costs).
const fn price(crystals: u32, alloys: u32, essence: u32, flux: u32) -> Price {
    Price {
        crystals,
        supplies: 0,
        flux,
        alloys,
        essence,
        recruits: 0,
    }
}

/// Level `level` of `line`, requiring `requires`, the previous level.
const fn level(name: &'static str, line: ResearchLine, level: u8, requires: Option<Tech>) -> TechDef {
    let refined = if level >= 2 { LEVEL_REFINED } else { 0 };
    let (alloys, essence) = if costs_essence(line) {
        (0, refined)
    } else {
        (refined, 0)
    };
    TechDef {
        name,
        line: Some(line),
        level,
        cost: LEVEL_CRYSTALS,
        supplies: 0,
        flux: if level >= 3 { LEVEL_REFINED } else { 0 },
        alloys,
        essence,
        frames: LEVEL_FRAMES[level as usize - 1],
        requires,
        requires_structures: &[],
        requires_tunnel_tier: 0,
        effects: &[],
    }
}

/// A one-off technology at `price` (its Supplies and Recruits unused), needing nothing beyond its building.
const fn one_off(name: &'static str, price: Price) -> TechDef {
    TechDef {
        name,
        line: None,
        level: 0,
        cost: price.crystals,
        supplies: 0,
        flux: price.flux,
        alloys: price.alloys,
        essence: price.essence,
        frames: ONE_OFF_FRAMES,
        requires: None,
        requires_structures: &[],
        requires_tunnel_tier: 0,
        effects: &[],
    }
}

/// Shield Generators (the Fusion Core's; `factions/colonists/structures/fusion_core.md > Research`): its levels'
/// effect, the shield regeneration every Colonists object shares, comes in a later phase.
pub(crate) const SHIELD_GENERATORS_L1: TechDef =
    level("Shield Generators Level 1", ResearchLine::ShieldGenerators, 1, None);
pub(crate) const SHIELD_GENERATORS_L2: TechDef = level(
    "Shield Generators Level 2",
    ResearchLine::ShieldGenerators,
    2,
    Some(Tech::ShieldGeneratorsL1),
);
pub(crate) const SHIELD_GENERATORS_L3: TechDef = level(
    "Shield Generators Level 3",
    ResearchLine::ShieldGenerators,
    3,
    Some(Tech::ShieldGeneratorsL2),
);

/// Energy Weapons (the Fusion Core's): the Colonists' plasma weapons' Damage (`WeaponUpgrade`).
pub(crate) const ENERGY_WEAPONS_L1: TechDef = level("Energy Weapons Level 1", ResearchLine::EnergyWeapons, 1, None);
pub(crate) const ENERGY_WEAPONS_L2: TechDef = level(
    "Energy Weapons Level 2",
    ResearchLine::EnergyWeapons,
    2,
    Some(Tech::EnergyWeaponsL1),
);
pub(crate) const ENERGY_WEAPONS_L3: TechDef = level(
    "Energy Weapons Level 3",
    ResearchLine::EnergyWeapons,
    3,
    Some(Tech::EnergyWeaponsL2),
);

/// Antimatter Generators (the Exophysics Engine's): the Colonists' antimatter weapons' Damage (`WeaponUpgrade`).
pub(crate) const ANTIMATTER_GENERATORS_L1: TechDef = level(
    "Antimatter Generators Level 1",
    ResearchLine::AntimatterGenerators,
    1,
    None,
);
pub(crate) const ANTIMATTER_GENERATORS_L2: TechDef = level(
    "Antimatter Generators Level 2",
    ResearchLine::AntimatterGenerators,
    2,
    Some(Tech::AntimatterGeneratorsL1),
);
pub(crate) const ANTIMATTER_GENERATORS_L3: TechDef = level(
    "Antimatter Generators Level 3",
    ResearchLine::AntimatterGenerators,
    3,
    Some(Tech::AntimatterGeneratorsL2),
);

/// Adaptive Suits (the Structural Analyzer's): the infantry's armour (`ArmorUpgrade`).
pub(crate) const ADAPTIVE_SUITS_L1: TechDef = level("Adaptive Suits Level 1", ResearchLine::AdaptiveSuits, 1, None);
pub(crate) const ADAPTIVE_SUITS_L2: TechDef = level(
    "Adaptive Suits Level 2",
    ResearchLine::AdaptiveSuits,
    2,
    Some(Tech::AdaptiveSuitsL1),
);
pub(crate) const ADAPTIVE_SUITS_L3: TechDef = level(
    "Adaptive Suits Level 3",
    ResearchLine::AdaptiveSuits,
    3,
    Some(Tech::AdaptiveSuitsL2),
);

/// Adaptive Plating (the Structural Analyzer's): the vehicles' and the Drone's armour (`ArmorUpgrade`).
pub(crate) const ADAPTIVE_PLATING_L1: TechDef =
    level("Adaptive Plating Level 1", ResearchLine::AdaptivePlating, 1, None);
pub(crate) const ADAPTIVE_PLATING_L2: TechDef = level(
    "Adaptive Plating Level 2",
    ResearchLine::AdaptivePlating,
    2,
    Some(Tech::AdaptivePlatingL1),
);
pub(crate) const ADAPTIVE_PLATING_L3: TechDef = level(
    "Adaptive Plating Level 3",
    ResearchLine::AdaptivePlating,
    3,
    Some(Tech::AdaptivePlatingL2),
);

/// Adaptive Spaceframes (the Structural Analyzer's): the flying units' armour (`ArmorUpgrade`).
pub(crate) const ADAPTIVE_SPACEFRAMES_L1: TechDef = level(
    "Adaptive Spaceframes Level 1",
    ResearchLine::AdaptiveSpaceframes,
    1,
    None,
);
pub(crate) const ADAPTIVE_SPACEFRAMES_L2: TechDef = level(
    "Adaptive Spaceframes Level 2",
    ResearchLine::AdaptiveSpaceframes,
    2,
    Some(Tech::AdaptiveSpaceframesL1),
);
pub(crate) const ADAPTIVE_SPACEFRAMES_L3: TechDef = level(
    "Adaptive Spaceframes Level 3",
    ResearchLine::AdaptiveSpaceframes,
    3,
    Some(Tech::AdaptiveSpaceframesL2),
);

/// Plasma Drills: `factions/colonists/structures/fusion_core.md > Plasma Drills`, an economic one-off: the Drone's
/// mining time per resource shortened (`Job::Mine`, `factions/colonists/units/drone.md > Gathering`), from its next
/// load.
pub(crate) const PLASMA_DRILLS: TechDef = TechDef {
    effects: &[Effect::Work {
        kinds: &[ObjectKind::Drone],
        job: Job::Mine,
        time: Ratio::new(25, 32), // `factions/colonists/units/drone.md > Gathering`
    }],
    ..one_off("Plasma Drills", price(100, 0, 100, 0))
};
/// Compact Storage: `factions/colonists/structures/structural_analyzer.md > Compact Storage`, an economic one-off: the
/// Drone's CarryCapacity raised (`Effect::Carry`, `factions/colonists/units/drone.md > Gathering`), from its next load.
pub(crate) const COMPACT_STORAGE: TechDef = TechDef {
    effects: &[Effect::Carry {
        kinds: &[ObjectKind::Drone],
        extra: 2, // `factions/colonists/units/drone.md > Gathering`
    }],
    ..one_off("Compact Storage", price(100, 100, 0, 0))
};
/// Field Catalysts: `factions/colonists/structures/exophysics_engine.md > Field Catalysts`, an economic one-off. No
/// effect yet (a later phase).
pub(crate) const FIELD_CATALYSTS: TechDef = one_off("Field Catalysts", price(100, 100, 0, 0));
/// Charge Accelerators: `factions/colonists/structures/navigation_spire.md > Charge Accelerators`, the Carrier charges
/// a passenger aboard faster (`Job::Charge`, `crate::service_aboard`), a charge under way at the new rate.
pub(crate) const CHARGE_ACCELERATORS: TechDef = TechDef {
    effects: &[Effect::Work {
        kinds: &[ObjectKind::Carrier],
        job: Job::Charge,
        time: Ratio::new(5, 8), // `factions/colonists/structures/navigation_spire.md > Charge Accelerators`
    }],
    ..one_off("Charge Accelerators", price(0, 0, 100, 100))
};
/// Hangar Fabricators: `factions/colonists/structures/navigation_spire.md > Hangar Fabricators`, the Carrier repairs a
/// passenger aboard faster (`Job::Repair` read as a speed, `crate::service_aboard`).
pub(crate) const HANGAR_FABRICATORS: TechDef = TechDef {
    effects: &[Effect::Work {
        kinds: &[ObjectKind::Carrier],
        job: Job::Repair,
        time: Ratio::new(2, 3), // `factions/colonists/structures/navigation_spire.md > Hangar Fabricators`
    }],
    ..one_off("Hangar Fabricators", price(0, 100, 0, 100))
};
/// Low-Latency Control: `factions/colonists/structures/relay_array.md > Low-Latency Control`, the Observer's,
/// Transporter's and Drone's accelerations, and with them their top speeds (`Effect::Acceleration`,
/// `Object::movement_ref`).
pub(crate) const LOW_LATENCY_CONTROL: TechDef = TechDef {
    effects: &[Effect::Acceleration {
        kinds: &[ObjectKind::Observer, ObjectKind::Transporter, ObjectKind::Drone],
        factor: Ratio::new(6, 5), // `factions/colonists/structures/relay_array.md > Low-Latency Control`
    }],
    ..one_off("Low-Latency Control", price(150, 0, 150, 0))
};
/// Psionic Resonance: `factions/colonists/structures/psionic_amplifier.md > Psionic Resonance`, the Psion's energy pool
/// holds more (`crate::energy`).
pub(crate) const PSIONIC_RESONANCE: TechDef = TechDef {
    effects: &[Effect::Capacity {
        kinds: &[ObjectKind::Psion],
        pool: PoolUse::Energy,
        points: 50.0, // `factions/colonists/units/psion.md > Placeholder stats`
    }],
    ..one_off("Psionic Resonance", price(0, 0, 100, 100))
};
/// Preservation: `factions/colonists/structures/psionic_amplifier.md > Preservation`, the Psion's ability: its gate
/// (`OnSelfDef::gate`).
pub(crate) const PRESERVATION: TechDef = one_off("Preservation", price(150, 0, 150, 0));
/// Power Cells: `factions/colonists/structures/fusion_core.md > Power Cells`, the Transporter's and the Shield
/// Battery's energy pools hold more (`crate::energy`); the Psion's is Psionic Resonance's.
pub(crate) const POWER_CELLS: TechDef = TechDef {
    effects: &[Effect::Capacity {
        kinds: &[ObjectKind::Transporter, ObjectKind::ShieldBattery],
        pool: PoolUse::Energy,
        // `factions/colonists/units/transporter.md`, `factions/colonists/units/shield_battery.md > Placeholder stats`
        points: 50.0,
    }],
    ..one_off("Power Cells", price(100, 0, 100, 0))
};
/// Stasis Shield: `factions/colonists/structures/fusion_core.md > Research` (Stasis Shield), the Shield Battery's
/// Stasis Shield spell's tech gate (`OnUnitDef::gate`). No effect of its own.
pub(crate) const STASIS_SHIELD: TechDef = one_off("Stasis Shield", price(150, 0, 150, 0));
/// Wideband Sensors: `factions/colonists/structures/relay_array.md > Research` (Wideband Sensors), the Observer's
/// sight, and with it its detection (`ObjectDef::detects_to_sight`).
pub(crate) const WIDEBAND_SENSORS: TechDef = TechDef {
    effects: &[Effect::Sight {
        kinds: &[ObjectKind::Observer],
        gu: 3.0, // `factions/colonists/units/observer.md > Placeholder stats`
    }],
    ..one_off("Wideband Sensors", price(100, 0, 100, 0))
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line's three levels: named by level, each needing only the one before it (no building), at the level
    /// prices: 100 Space Crystals each, the building's resource from Level 2, Flux at Level 3.
    #[test]
    fn the_lines_follow_the_design() {
        let lines = [
            (ResearchLine::ShieldGenerators, "Shield Generators"),
            (ResearchLine::EnergyWeapons, "Energy Weapons"),
            (ResearchLine::AntimatterGenerators, "Antimatter Generators"),
            (ResearchLine::AdaptiveSuits, "Adaptive Suits"),
            (ResearchLine::AdaptivePlating, "Adaptive Plating"),
            (ResearchLine::AdaptiveSpaceframes, "Adaptive Spaceframes"),
        ];
        for (line, name) in lines {
            assert_eq!(line.name(), name);
            let mut previous = None;
            for (i, &tech) in line.techs().iter().enumerate() {
                let def = tech.def();
                let frames = [1920, 2400, 2880][i];
                // The building's resource from Level 2, and Flux at Level 3.
                let refined = [0, 100, 100][i];
                let essence_line = matches!(line, ResearchLine::ShieldGenerators | ResearchLine::EnergyWeapons);
                let (alloys, essence) = if essence_line { (0, refined) } else { (refined, 0) };
                let flux = [0, 0, 100][i];
                assert_eq!(
                    (def.name, def.line, def.level, def.requires, def.requires_structures),
                    (
                        &*format!("{name} Level {}", i + 1),
                        Some(line),
                        i as u8 + 1,
                        previous,
                        &[][..]
                    ),
                    "{tech:?}"
                );
                assert_eq!(
                    (def.cost, def.supplies, def.frames, def.requires_tunnel_tier),
                    (100, 0, frames, 0)
                );
                assert_eq!((def.alloys, def.essence, def.flux), (alloys, essence, flux), "{tech:?}");
                previous = Some(tech);
            }
            assert_eq!(line.techs().len(), 3);
        }
    }

    /// The eleven one-offs: no line, nothing required, 1920 frames, each at its price in Space Crystals, Alloys,
    /// Essence and Flux.
    #[test]
    fn the_one_offs_follow_the_design() {
        let one_offs = [
            (Tech::PlasmaDrills, "Plasma Drills", (100, 0, 100, 0)),
            (Tech::CompactStorage, "Compact Storage", (100, 100, 0, 0)),
            (Tech::FieldCatalysts, "Field Catalysts", (100, 100, 0, 0)),
            (Tech::ChargeAccelerators, "Charge Accelerators", (0, 0, 100, 100)),
            (Tech::HangarFabricators, "Hangar Fabricators", (0, 100, 0, 100)),
            (Tech::LowLatencyControl, "Low-Latency Control", (150, 0, 150, 0)),
            (Tech::PsionicResonance, "Psionic Resonance", (0, 0, 100, 100)),
            (Tech::Preservation, "Preservation", (150, 0, 150, 0)),
            (Tech::PowerCells, "Power Cells", (100, 0, 100, 0)),
            (Tech::StasisShield, "Stasis Shield", (150, 0, 150, 0)),
            (Tech::WidebandSensors, "Wideband Sensors", (100, 0, 100, 0)),
        ];
        for (tech, name, price) in one_offs {
            let def = tech.def();
            assert_eq!(
                (
                    def.name,
                    def.line,
                    def.level,
                    def.requires,
                    def.requires_structures,
                    def.requires_tunnel_tier
                ),
                (name, None, 0, None, &[][..], 0),
                "{tech:?}"
            );
            assert_eq!((def.supplies, def.frames), (0, 1920), "{tech:?}");
            assert_eq!((def.cost, def.alloys, def.essence, def.flux), price, "{tech:?}");
        }
    }

    /// Every Colonists kind's weapon and armour lines and their amounts a level, as one table
    /// (`factions/colonists/structures/README.md > Upgrade Layout`; the units' `Upgrades per level`): the kinds that
    /// follow none are absent.
    #[test]
    fn every_kinds_lines_and_amounts() {
        use crate::ObjectKind::*;
        use ResearchLine::{AdaptivePlating, AdaptiveSpaceframes, AdaptiveSuits, AntimatterGenerators, EnergyWeapons};
        let mut actual = Vec::new();
        for &kind in crate::ObjectKind::ALL {
            let def = kind.def();
            if def.faction != Some(crate::player::Faction::Colonists) {
                continue;
            }
            let unit = def.unit.as_ref();
            let relay = unit.and_then(|unit| unit.relay.as_ref()).map(|relay| &relay.attack);
            let weapons = unit
                .and_then(|unit| unit.attack.as_ref())
                .into_iter()
                .chain(unit.and_then(|unit| unit.second_attack.as_ref()))
                .chain(relay)
                .chain(def.structure.as_ref().and_then(|structure| structure.attack.as_ref()));
            let weapons: Vec<_> = weapons
                .filter_map(|attack| attack.upgrade.map(|upgrade| (upgrade.line, upgrade.per_level)))
                .collect();
            let armour = def.armor_upgrade.map(|u| (u.line, u.per_level.point));
            if !weapons.is_empty() || armour.is_some() {
                actual.push((kind, weapons, armour));
            }
        }
        let expected = vec![
            (Drone, vec![], Some((AdaptivePlating, 1.0))),
            (SabreLegionnaire, vec![(EnergyWeapons, 2.0)], Some((AdaptiveSuits, 1.0))),
            (RifleLegionnaire, vec![(EnergyWeapons, 1.0)], Some((AdaptiveSuits, 1.0))),
            (
                SlingerMissile,
                vec![(AntimatterGenerators, 1.0)],
                Some((AdaptiveSuits, 1.0)),
            ),
            (SlingerRifle, vec![(EnergyWeapons, 1.0)], Some((AdaptiveSuits, 1.0))),
            (Skysling, vec![(AntimatterGenerators, 1.0)], None),
            (Observer, vec![], Some((AdaptiveSpaceframes, 1.0))),
            (Lancer, vec![(EnergyWeapons, 1.0)], Some((AdaptivePlating, 1.0))),
            (Transporter, vec![], Some((AdaptiveSpaceframes, 1.0))),
            (PlasmaTurret, vec![(EnergyWeapons, 2.0)], None),
            (Talon, vec![(EnergyWeapons, 1.0)], Some((AdaptiveSpaceframes, 1.0))),
            (Demolisher, vec![(EnergyWeapons, 2.0)], Some((AdaptivePlating, 1.0))),
            // The torpedoes' +15 is the area total a level (`factions/colonists/units/warden.md`).
            (Warden, vec![(AntimatterGenerators, 15.0)], Some((AdaptivePlating, 1.0))),
            (ShieldBattery, vec![], Some((AdaptivePlating, 1.0))),
            (Psion, vec![(EnergyWeapons, 4.0)], Some((AdaptiveSuits, 1.0))),
            (Carrier, vec![], Some((AdaptiveSpaceframes, 1.0))),
        ];
        assert_eq!(actual, expected);
    }
}
