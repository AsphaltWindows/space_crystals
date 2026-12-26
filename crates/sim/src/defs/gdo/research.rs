//! The GDO's research at the Arsenal (`factions/gdo/structures/arsenal.md > Research`): the numbers of its nine
//! technologies, three levels of each of its three lines, data only, which the shared table holds (`defs/research.rs`,
//! `Ruleset::techs`). The Arsenal offers them (`StructureDef::research`); the weapons that follow a line say so
//! themselves (`AttackAttrs::upgrade`), and the infantry that follow Field Armor theirs (`ObjectDef::armor_upgrade`).
//! Advanced Mechanics' two lines are in `super::mechanics_research`.

use crate::defs::{ObjectKind, ResearchLine, Tech, TechDef};
use crate::units::secs;

/// A level's price in Space Crystals, Supplies and its time in frames: the same for the three lines
/// (`factions/gdo/structures/arsenal.md > Research > Costs`).
pub(super) const L1: (u32, u32, u32) = (100, 0, secs(60.0));
pub(super) const L2: (u32, u32, u32) = (175, 4, secs(75.0));
pub(super) const L3: (u32, u32, u32) = (250, 8, secs(90.0));

/// A level of `line`: `price` is its row of the costs table, `requires` the previous level and `structure` the
/// building its level needs beside the Arsenal (`> Level requirements`).
pub(super) const fn level(
    name: &'static str,
    line: ResearchLine,
    level: u8,
    price: (u32, u32, u32),
    requires: Option<Tech>,
    structure: &'static [ObjectKind],
) -> TechDef {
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
        requires_structures: structure,
        requires_tunnel_tier: 0,
        effects: &[],
    }
}

pub(super) const TOWER: &[ObjectKind] = &[ObjectKind::SupplyTower];

pub(crate) const MISSILE_WEAPONS_L1: TechDef = level(
    "Missile Weapons Level 1",
    ResearchLine::MissileWeapons,
    1,
    L1,
    None,
    &[],
);
pub(crate) const MISSILE_WEAPONS_L2: TechDef = level(
    "Missile Weapons Level 2",
    ResearchLine::MissileWeapons,
    2,
    L2,
    Some(Tech::MissileWeaponsL1),
    TOWER,
);
pub(crate) const MISSILE_WEAPONS_L3: TechDef = level(
    "Missile Weapons Level 3",
    ResearchLine::MissileWeapons,
    3,
    L3,
    Some(Tech::MissileWeaponsL2),
    &[ObjectKind::PropulsionLabs],
);
pub(crate) const BARREL_WEAPONS_L1: TechDef =
    level("Barrel Weapons Level 1", ResearchLine::BarrelWeapons, 1, L1, None, &[]);
pub(crate) const BARREL_WEAPONS_L2: TechDef = level(
    "Barrel Weapons Level 2",
    ResearchLine::BarrelWeapons,
    2,
    L2,
    Some(Tech::BarrelWeaponsL1),
    TOWER,
);
pub(crate) const BARREL_WEAPONS_L3: TechDef = level(
    "Barrel Weapons Level 3",
    ResearchLine::BarrelWeapons,
    3,
    L3,
    Some(Tech::BarrelWeaponsL2),
    &[ObjectKind::AdvancedMechanics],
);
pub(crate) const FIELD_ARMOR_L1: TechDef = level("Field Armor Level 1", ResearchLine::FieldArmor, 1, L1, None, &[]);
pub(crate) const FIELD_ARMOR_L2: TechDef = level(
    "Field Armor Level 2",
    ResearchLine::FieldArmor,
    2,
    L2,
    Some(Tech::FieldArmorL1),
    TOWER,
);
pub(crate) const FIELD_ARMOR_L3: TechDef = level(
    "Field Armor Level 3",
    ResearchLine::FieldArmor,
    3,
    L3,
    Some(Tech::FieldArmorL2),
    &[ObjectKind::CareerCampus],
);

#[cfg(test)]
mod tests {
    use super::*;

    /// `factions/gdo/structures/arsenal.md > Research > Costs` and `> Level requirements`: the nine technologies, the
    /// same prices and times for every line, Supplies from level 2, each level behind the previous one and the
    /// building its row names.
    #[test]
    fn the_arsenals_technologies_follow_the_design() {
        let lines = [
            (ResearchLine::MissileWeapons, ObjectKind::PropulsionLabs),
            (ResearchLine::BarrelWeapons, ObjectKind::AdvancedMechanics),
            (ResearchLine::FieldArmor, ObjectKind::CareerCampus),
        ];
        for (line, third) in lines {
            let &[l1, l2, l3] = line.techs() else {
                panic!("{line:?}: three levels");
            };
            let prices = [l1, l2, l3].map(|tech| {
                let def = tech.def();
                assert!(def.name.starts_with(line.name()), "{tech:?}");
                (def.cost, def.supplies, def.frames)
            });
            assert_eq!(prices, [L1, L2, L3], "{line:?}");
            assert_eq!(
                [l1, l2, l3].map(|tech| tech.def().requires_structures),
                [&[][..], &[ObjectKind::SupplyTower], &[third]],
                "{line:?}"
            );
            assert_eq!([l1, l2, l3].map(|tech| tech.def().requires), [None, Some(l1), Some(l2)]);
        }
    }
}
