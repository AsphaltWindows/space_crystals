//! The GDO's research at Advanced Mechanics (`factions/gdo/structures/advanced_mechanics.md > Research`): the numbers
//! of its six technologies, three levels of each of its two armour lines, data only, which the shared table holds
//! (`defs/research.rs`, `Ruleset::techs`). Advanced Mechanics offers them (`StructureDef::research`); the vehicles and
//! buildings whose armour follows a line say so themselves (`ObjectDef::armor_upgrade`).

use super::research::{L1, L2, L3, TOWER, level};
use crate::defs::{ObjectKind, ResearchLine, Tech, TechDef};

/// Level 3's building beside Advanced Mechanics (`> Level requirements`); level 2's is the Arsenal's ([`TOWER`]).
const POWERPLANT: &[ObjectKind] = &[ObjectKind::IndustrialPowerplant];

// The prices and times are the Arsenal's lines' (`> Costs and values`).
pub(crate) const VEHICLE_PLATING_L1: TechDef = level(
    "Vehicle Plating Level 1",
    ResearchLine::VehiclePlating,
    1,
    L1,
    None,
    &[],
);
pub(crate) const VEHICLE_PLATING_L2: TechDef = level(
    "Vehicle Plating Level 2",
    ResearchLine::VehiclePlating,
    2,
    L2,
    Some(Tech::VehiclePlatingL1),
    TOWER,
);
pub(crate) const VEHICLE_PLATING_L3: TechDef = level(
    "Vehicle Plating Level 3",
    ResearchLine::VehiclePlating,
    3,
    L3,
    Some(Tech::VehiclePlatingL2),
    POWERPLANT,
);
pub(crate) const REINFORCED_STRUCTURES_L1: TechDef = level(
    "Reinforced Structures Level 1",
    ResearchLine::ReinforcedStructures,
    1,
    L1,
    None,
    &[],
);
pub(crate) const REINFORCED_STRUCTURES_L2: TechDef = level(
    "Reinforced Structures Level 2",
    ResearchLine::ReinforcedStructures,
    2,
    L2,
    Some(Tech::ReinforcedStructuresL1),
    TOWER,
);
pub(crate) const REINFORCED_STRUCTURES_L3: TechDef = level(
    "Reinforced Structures Level 3",
    ResearchLine::ReinforcedStructures,
    3,
    L3,
    Some(Tech::ReinforcedStructuresL2),
    POWERPLANT,
);

#[cfg(test)]
mod tests {
    use super::*;

    /// `factions/gdo/structures/advanced_mechanics.md > Research > Costs and values` and `> Level requirements`: the
    /// six technologies at the Arsenal's prices and times, each level behind the previous one, level 2 behind a Supply
    /// Tower and level 3 behind an Industrial Powerplant.
    #[test]
    fn advanced_mechanics_technologies_follow_the_design() {
        for line in [ResearchLine::VehiclePlating, ResearchLine::ReinforcedStructures] {
            let &[l1, l2, l3] = line.techs() else {
                panic!("{line:?}: three levels");
            };
            let prices = [l1, l2, l3].map(|tech| {
                let def = tech.def();
                assert!(def.name.starts_with(line.name()), "{tech:?}");
                (def.cost, def.supplies, def.frames)
            });
            assert_eq!(prices, [(100, 0, 960), (175, 4, 1200), (250, 8, 1440)], "{line:?}");
            assert_eq!(
                [l1, l2, l3].map(|tech| tech.def().requires_structures),
                [&[][..], &[ObjectKind::SupplyTower], &[ObjectKind::IndustrialPowerplant]],
                "{line:?}"
            );
            assert_eq!([l1, l2, l3].map(|tech| tech.def().requires), [None, Some(l1), Some(l2)]);
        }
    }
}
