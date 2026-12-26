//! The Syndicate's research at its expansions (`factions/syndicate/overview.md > Research`): the numbers of its
//! twenty-four technologies, data only, which the shared table holds (`defs/research.rs`, `Ruleset::techs`). The
//! Optics Lab (`factions/syndicate/structures/optics_lab.md > Research`), the Chemical Plant
//! (`factions/syndicate/structures/chemical_plant.md > Research`), the Forge
//! (`factions/syndicate/structures/forge.md > Research`), the Null Chamber
//! (`factions/syndicate/structures/null_chamber.md > Research`) and the Orbital Command
//! (`factions/syndicate/structures/orbital_command.md > Research`) offer them (`StructureDef::research`). A line's
//! level 2 needs a Tier 2 Tunnel and its level 3 a Tier 3 one (`TechDef::requires_tunnel_tier`); a one-off needs the
//! buildings its building's `factions/syndicate/structures/optics_lab.md > Research > Level requirements` or its own section names.

use crate::defs::{AreaAbility, Effect, InsightGain, ObjectKind, PoolUse, ResearchLine, Tech, TechDef};
use crate::units::secs;

/// A level's price in Space Crystals, Supplies and its time in frames: the same for the five lines
/// (`factions/syndicate/structures/optics_lab.md > Research > Costs`, `factions/syndicate/structures/forge.md >
/// Research > Costs`).
const L1: (u32, u32, u32) = (100, 0, secs(60.0));
const L2: (u32, u32, u32) = (175, 2, secs(75.0));
const L3: (u32, u32, u32) = (250, 4, secs(90.0));

/// A one-off's price: every one-off's (`factions/syndicate/structures/optics_lab.md > Research > Costs`; each other
/// building's Costs or placeholder).
const ONE_OFF: (u32, u32, u32) = (150, 2, secs(60.0));

/// The Tunnel tier each level of a line needs, by level from 1 (`factions/syndicate/overview.md > Research`).
const TIERS: [u8; 3] = [0, 2, 3];

/// Level `level` of `line`, requiring `requires`, the previous level, and its level's Tunnel tier ([`TIERS`]).
const fn level(name: &'static str, line: ResearchLine, level: u8, requires: Option<Tech>) -> TechDef {
    let price = [L1, L2, L3][level as usize - 1];
    TechDef {
        name,
        line: Some(line),
        level,
        cost: price.0,
        supplies: price.1,
        flux: 0,
        alloys: 0,
        essence: 0,
        frames: price.2,
        requires,
        requires_structures: &[],
        requires_tunnel_tier: TIERS[level as usize - 1],
        effects: &[],
    }
}

/// A one-off technology at [`ONE_OFF`]'s price, requiring the structures `structures` and a Tunnel of tier `tier`
/// (0 for none).
const fn one_off(name: &'static str, structures: &'static [ObjectKind], tier: u8) -> TechDef {
    TechDef {
        name,
        line: None,
        level: 0,
        cost: ONE_OFF.0,
        supplies: ONE_OFF.1,
        flux: 0,
        alloys: 0,
        essence: 0,
        frames: ONE_OFF.2,
        requires: None,
        requires_structures: structures,
        requires_tunnel_tier: tier,
        effects: &[],
    }
}

// The Optics Lab (`factions/syndicate/structures/optics_lab.md > Research > Level requirements`).
pub(crate) const LASER_WEAPONS_L1: TechDef = level("Laser Weapons Level 1", ResearchLine::LaserWeapons, 1, None);
pub(crate) const LASER_WEAPONS_L2: TechDef = level(
    "Laser Weapons Level 2",
    ResearchLine::LaserWeapons,
    2,
    Some(Tech::LaserWeaponsL1),
);
pub(crate) const LASER_WEAPONS_L3: TechDef = level(
    "Laser Weapons Level 3",
    ResearchLine::LaserWeapons,
    3,
    Some(Tech::LaserWeaponsL2),
);
pub(crate) const REFRACT: TechDef = one_off("Refract", &[ObjectKind::VehicleAssembly], 0);
/// High-Density Batteries: the Laser Battery's energy pool, both forms, holds more (`crate::energy`).
pub(crate) const HIGH_DENSITY_BATTERIES: TechDef = TechDef {
    effects: &[Effect::Capacity {
        kinds: &[ObjectKind::LaserBattery, ObjectKind::LaserBatteryDeployed],
        pool: PoolUse::Energy,
        points: 20.0, // `factions/syndicate/units/laser_battery.md > Placeholder stats`
    }],
    ..one_off("High-Density Batteries", &[ObjectKind::VehicleAssembly], 0)
};
/// Precision Collimators: the Prism-to-Prism link range only, not a Battery's reach (`crate::relay`).
pub(crate) const PRECISION_COLLIMATORS: TechDef = TechDef {
    effects: &[Effect::Link {
        kinds: &[ObjectKind::Prism],
        gu: 1.0, // `factions/syndicate/units/laser_battery.md > Placeholder stats`
    }],
    ..one_off(
        "Precision Collimators",
        &[ObjectKind::AerospaceAssembly, ObjectKind::OrbitalCommand],
        0,
    )
};

// The Chemical Plant (`factions/syndicate/structures/chemical_plant.md > Research`).
pub(crate) const EXPLOSIVE_WEAPONS_L1: TechDef =
    level("Explosive Weapons Level 1", ResearchLine::ExplosiveWeapons, 1, None);
pub(crate) const EXPLOSIVE_WEAPONS_L2: TechDef = level(
    "Explosive Weapons Level 2",
    ResearchLine::ExplosiveWeapons,
    2,
    Some(Tech::ExplosiveWeaponsL1),
);
pub(crate) const EXPLOSIVE_WEAPONS_L3: TechDef = level(
    "Explosive Weapons Level 3",
    ResearchLine::ExplosiveWeapons,
    3,
    Some(Tech::ExplosiveWeaponsL2),
);
pub(crate) const PRESSURIZED_TANKS: TechDef = TechDef {
    effects: &[Effect::Capacity {
        kinds: &[ObjectKind::Shadebringer],
        pool: PoolUse::Tank,
        points: 50.0, // Placeholder (factions/syndicate/structures/chemical_plant.md > Pressurized Tanks)
    }],
    ..one_off(
        "Pressurized Tanks",
        &[ObjectKind::VehicleAssembly, ObjectKind::Vault],
        0,
    )
};
pub(crate) const CONCUSSIVE_CHARGES: TechDef = TechDef {
    effects: &[Effect::Radius {
        abilities: &[AreaAbility::SonicGrenade, AreaAbility::EmpGrenade],
        gu: 0.5, // Placeholder (factions/syndicate/structures/chemical_plant.md > Concussive Charges)
    }],
    ..one_off("Concussive Charges", &[ObjectKind::Vault], 0)
};

// The Forge (`factions/syndicate/structures/forge.md > Research > Level requirements`).
pub(crate) const COMBAT_SUITS_L1: TechDef = level("Combat Suits Level 1", ResearchLine::CombatSuits, 1, None);
pub(crate) const COMBAT_SUITS_L2: TechDef = level(
    "Combat Suits Level 2",
    ResearchLine::CombatSuits,
    2,
    Some(Tech::CombatSuitsL1),
);
pub(crate) const COMBAT_SUITS_L3: TechDef = level(
    "Combat Suits Level 3",
    ResearchLine::CombatSuits,
    3,
    Some(Tech::CombatSuitsL2),
);
pub(crate) const ARMORED_CHASSIS_L1: TechDef = level("Armored Chassis Level 1", ResearchLine::ArmoredChassis, 1, None);
pub(crate) const ARMORED_CHASSIS_L2: TechDef = level(
    "Armored Chassis Level 2",
    ResearchLine::ArmoredChassis,
    2,
    Some(Tech::ArmoredChassisL1),
);
pub(crate) const ARMORED_CHASSIS_L3: TechDef = level(
    "Armored Chassis Level 3",
    ResearchLine::ArmoredChassis,
    3,
    Some(Tech::ArmoredChassisL2),
);
pub(crate) const HARDENED_FUSELAGES_L1: TechDef =
    level("Hardened Fuselages Level 1", ResearchLine::HardenedFuselages, 1, None);
pub(crate) const HARDENED_FUSELAGES_L2: TechDef = level(
    "Hardened Fuselages Level 2",
    ResearchLine::HardenedFuselages,
    2,
    Some(Tech::HardenedFuselagesL1),
);
pub(crate) const HARDENED_FUSELAGES_L3: TechDef = level(
    "Hardened Fuselages Level 3",
    ResearchLine::HardenedFuselages,
    3,
    Some(Tech::HardenedFuselagesL2),
);

// The Null Chamber (`factions/syndicate/structures/null_chamber.md > Research`).
/// Premonition: Insight takes damage off the hits before armour (`crate::network::services::damage_factor`).
pub(crate) const PREMONITION: TechDef = TechDef {
    effects: &[Effect::Insight {
        gain: InsightGain::Reduction,
    }],
    ..one_off("Premonition", &[], 3)
};
/// Urgency: Insight speeds infantry up (`crate::network::services::speed_factor`).
pub(crate) const URGENCY: TechDef = TechDef {
    effects: &[Effect::Insight {
        gain: InsightGain::Speed,
    }],
    ..one_off("Urgency", &[], 0)
};

// The Orbital Command (`factions/syndicate/structures/orbital_command.md > Research`).
/// `factions/syndicate/structures/orbital_command.md > Research`, Reserve Boosters: Prisms made after it have more
/// thrust charges (`crate::thrust`), those already made keep theirs.
pub(crate) const RESERVE_BOOSTERS: TechDef = TechDef {
    effects: &[Effect::Thrusts {
        kinds: &[ObjectKind::Prism],
        charges: 2, // Reserve Boosters' placeholder.
    }],
    ..one_off("Reserve Boosters", &[], 0)
};
/// Wide-Field Optics: every Prism sees farther, and so detects farther (`factions/syndicate/units/prism.md >
/// Detector`); vision only.
pub(crate) const WIDE_FIELD_OPTICS: TechDef = TechDef {
    effects: &[Effect::Sight {
        kinds: &[ObjectKind::Prism],
        gu: 2.0, // Wide-Field Optics' placeholder.
    }],
    ..one_off("Wide-Field Optics", &[], 0)
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The five lines' levels: each the previous level's successor, at its level's price and Tunnel tier
    /// (`factions/syndicate/overview.md > Research`), behind no structure.
    #[test]
    fn the_lines_follow_the_design() {
        let lines = [
            ResearchLine::LaserWeapons,
            ResearchLine::ExplosiveWeapons,
            ResearchLine::CombatSuits,
            ResearchLine::ArmoredChassis,
            ResearchLine::HardenedFuselages,
        ];
        for line in lines {
            let techs = line.techs();
            assert_eq!(techs.len(), 3, "{line:?}");
            for (i, &tech) in techs.iter().enumerate() {
                let def = tech.def();
                assert_eq!((def.line, def.level as usize), (Some(line), i + 1), "{tech:?}");
                assert_eq!(def.requires, i.checked_sub(1).map(|p| techs[p]), "{tech:?}");
                assert_eq!((def.cost, def.supplies, def.frames), [L1, L2, L3][i], "{tech:?}");
                assert_eq!(def.requires_tunnel_tier, [0, 2, 3][i], "{tech:?}");
                assert!(def.requires_structures.is_empty() && def.effects.is_empty(), "{tech:?}");
            }
        }
    }

    /// The nine one-offs: 150 Space Crystals, 2 Supplies, 960 frames, and the buildings and Tunnel tier each needs.
    #[test]
    fn the_one_offs_follow_the_design() {
        use ObjectKind::*;
        let table: [(Tech, &[ObjectKind], u8); 9] = [
            (Tech::Refract, &[VehicleAssembly], 0),
            (Tech::HighDensityBatteries, &[VehicleAssembly], 0),
            (Tech::PrecisionCollimators, &[AerospaceAssembly, OrbitalCommand], 0),
            (Tech::PressurizedTanks, &[VehicleAssembly, Vault], 0),
            (Tech::ConcussiveCharges, &[Vault], 0),
            (Tech::Premonition, &[], 3),
            (Tech::Urgency, &[], 0),
            (Tech::ReserveBoosters, &[], 0),
            (Tech::WideFieldOptics, &[], 0),
        ];
        for (tech, structures, tier) in table {
            let def = tech.def();
            assert_eq!((def.line, def.level, def.requires), (None, 0, None), "{tech:?}");
            assert_eq!((def.cost, def.supplies, def.frames), (150, 2, 1920), "{tech:?}");
            assert_eq!(
                (def.requires_structures, def.requires_tunnel_tier),
                (structures, tier),
                "{tech:?}"
            );
            let effects = match tech {
                Tech::Premonition => &[Effect::Insight {
                    gain: InsightGain::Reduction,
                }][..],
                Tech::Urgency => &[Effect::Insight {
                    gain: InsightGain::Speed,
                }][..],
                Tech::ReserveBoosters => &[Effect::Thrusts {
                    kinds: &[Prism],
                    charges: 2,
                }][..],
                Tech::WideFieldOptics => &[Effect::Sight {
                    kinds: &[Prism],
                    gu: 2.0,
                }][..],
                Tech::PressurizedTanks => &[Effect::Capacity {
                    kinds: &[ObjectKind::Shadebringer],
                    pool: PoolUse::Tank,
                    points: 50.0,
                }][..],
                Tech::HighDensityBatteries => &[Effect::Capacity {
                    kinds: &[LaserBattery, LaserBatteryDeployed],
                    pool: PoolUse::Energy,
                    points: 20.0,
                }][..],
                Tech::PrecisionCollimators => &[Effect::Link {
                    kinds: &[Prism],
                    gu: 1.0,
                }][..],
                Tech::ConcussiveCharges => &[Effect::Radius {
                    abilities: &[AreaAbility::SonicGrenade, AreaAbility::EmpGrenade],
                    gu: 0.5,
                }][..],
                _ => &[][..],
            };
            assert_eq!(def.effects, effects, "{tech:?}");
        }
    }
}
