//! The Barracks — `factions/gdo/structures/barracks.md`.

use crate::defs::gdo::units::drone_operator;
use crate::defs::structures::{ExitRule, ProductionDef, Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/gdo/structures/barracks.md`.
pub(crate) const BARRACKS: ObjectDef = ObjectDef {
    kind: ObjectKind::Barracks,
    name: "Barracks",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(300.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::reinforced(),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::ABAC,
        build_radius_extension: 2,
        power: -30,
        production: Some(ProductionDef {
            exits: ExitRule::Side(SideLetter::B),
            recipes: &[
                Recipe {
                    kind: ObjectKind::Peacekeeper,
                    cost: 70,
                    frames: secs(7.0),
                    requires: &[],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                Recipe {
                    kind: ObjectKind::Rocketman,
                    cost: 100,
                    frames: secs(7.0),
                    requires: &[ObjectKind::Arsenal],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                drone_operator::RECIPE,
                Recipe {
                    // `factions/gdo/units/field_engineer.md > Placeholder stats`
                    kind: ObjectKind::FieldEngineer,
                    cost: 75,
                    frames: secs(10.0),
                    requires: &[ObjectKind::CareerCampus],
                    supplies: 1,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
            ],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        }),
        // No TechPrerequisite (`factions/gdo/structures/deployment_center.md > Constructs`: no "Requires")
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_barracks_follows_the_design() {
        super::super::assert_stat_block(
            ObjectKind::Barracks,
            (3, 2),
            SymmetryType::ABAC,
            300.0,
            1.0,
            4.0,
            true,
            2,
            -30,
        );
    }
}
