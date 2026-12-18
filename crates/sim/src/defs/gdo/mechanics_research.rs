//! The GDO's research at Advanced Mechanics (`factions/gdo/structures/advanced_mechanics.md > Research`): the numbers
//! of its eight technologies, three levels of each of its two armour lines and two one-offs, data only, which the
//! shared table holds (`defs/research.rs`, `Ruleset::techs`). Advanced Mechanics offers them
//! (`StructureDef::research`); the vehicles and buildings whose armour follows a line say so themselves
//! (`ObjectDef::armor_upgrade`), and the one-offs' effects are read through `crate::tech_effects`.

use super::research::{L1, L2, L3, TOWER, level};
use crate::defs::{Armor, Effect, Job, ObjectKind, Ratio, ResearchLine, Tech, TechDef};
use crate::units::secs;

/// Level 3's building beside Advanced Mechanics (`> Level requirements`); level 2's is the Arsenal's ([`TOWER`]).
pub(super) const POWERPLANT: &[ObjectKind] = &[ObjectKind::IndustrialPowerplant];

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

/// A one-off technology with `effects`, at its price, behind no other technology or structure
/// (`> Reinforced Barrels`, `> Advanced Minelaying`: their placeholders).
const fn one_off(name: &'static str, effects: &'static [Effect]) -> TechDef {
    TechDef {
        name,
        line: None,
        level: 0,
        cost: 150,
        supplies: 4,
        frames: secs(60.0),
        requires: None,
        requires_structures: &[],
        requires_tunnel_tier: 0,
        effects,
    }
}

/// `> Reinforced Barrels`: the Peacekeeper's Shielded form has no weapon, so its other form carries the effect for
/// both.
pub(crate) const REINFORCED_BARRELS: TechDef = one_off(
    "Reinforced Barrels",
    &[
        Effect::Range {
            kinds: &[ObjectKind::ArtilleryRigDeployed, ObjectKind::Twister],
            gu: 2.0,
        },
        Effect::Range {
            kinds: &[ObjectKind::Peacekeeper],
            gu: 1.0,
        },
    ],
);

/// `> Advanced Minelaying`'s placeholders (also `factions/gdo/units/twister.md > Research upgrades`).
pub(crate) const ADVANCED_MINELAYING: TechDef = one_off(
    "Advanced Minelaying",
    &[
        Effect::Armor {
            kinds: &[ObjectKind::Mine],
            armor: Armor { point: 4.0, full: 4.0 },
        },
        Effect::Work {
            kinds: &[ObjectKind::Twister],
            job: Job::LayMine,
            time: Ratio::new(1, 2),
        },
    ],
);

#[cfg(test)]
mod tests {
    use super::*;

    /// `> Reinforced Barrels` and `> Advanced Minelaying`: two one-offs at 150 Space Crystals, 4 Supplies and 960
    /// frames, behind nothing but Advanced Mechanics, which offers them; the Ranges they add, and the mine's armour and
    /// laying stop.
    #[test]
    fn the_one_offs_follow_the_design() {
        let offered = ObjectKind::AdvancedMechanics
            .def()
            .structure
            .as_ref()
            .unwrap()
            .research
            .as_ref()
            .unwrap();
        for tech in [Tech::ReinforcedBarrels, Tech::AdvancedMinelaying] {
            let def = tech.def();
            assert_eq!((def.line, def.level, def.requires), (None, 0, None), "{tech:?}");
            assert_eq!((def.cost, def.supplies, def.frames), (150, 4, 1920), "{tech:?}");
            assert!(def.requires_structures.is_empty(), "{tech:?}");
            assert!(offered.offers(tech), "{tech:?}");
        }
        let range = |kind| {
            (Tech::ReinforcedBarrels.def().effects.iter())
                .filter_map(|effect| match *effect {
                    Effect::Range { kinds, gu } if kinds.contains(&kind) => Some(gu),
                    _ => None,
                })
                .sum::<f32>()
        };
        let base = |kind: ObjectKind| kind.def().unit.as_ref().unwrap().attack.unwrap().range;
        assert_eq!(
            base(ObjectKind::ArtilleryRigDeployed) + range(ObjectKind::ArtilleryRigDeployed),
            14.0
        );
        assert_eq!(base(ObjectKind::Twister) + range(ObjectKind::Twister), 8.0);
        assert_eq!(base(ObjectKind::Peacekeeper) + range(ObjectKind::Peacekeeper), 4.0);
        let mine = ObjectKind::Mine.def();
        let &[Effect::Armor { armor, .. }, Effect::Work { time, .. }] = Tech::AdvancedMinelaying.def().effects else {
            panic!("an armour and a laying time");
        };
        assert_eq!(
            (mine.armor.point + armor.point, mine.armor.full + armor.full),
            (16.0, 16.0)
        );
        assert_eq!(time.frames(mine.mine.unwrap().lay_frames), 16);
    }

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
            assert_eq!(prices, [(100, 0, 1920), (175, 4, 2400), (250, 8, 2880)], "{line:?}");
            assert_eq!(
                [l1, l2, l3].map(|tech| tech.def().requires_structures),
                [&[][..], &[ObjectKind::SupplyTower], &[ObjectKind::IndustrialPowerplant]],
                "{line:?}"
            );
            assert_eq!([l1, l2, l3].map(|tech| tech.def().requires), [None, Some(l1), Some(l2)]);
        }
    }
}
