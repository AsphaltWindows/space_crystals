//! The Robo Portal — `factions/colonists/structures/robo_portal.md`.

use crate::defs::structures::{ExitRule, ProductionDef, Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/colonists/structures/robo_portal.md`: the Drones' and the Observers' producer.
pub(crate) const ROBO_PORTAL: ObjectDef = ObjectDef {
    kind: ObjectKind::RoboPortal,
    name: "Robo Portal",
    faction: Some(Faction::Colonists),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 4, h: 4 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(600.0),
    max_shields: Some(20.0),
    armor: Armor { point: 1.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        production: Some(ProductionDef {
            // The energy doorway at the centre (`factions/colonists/structures/README.md > Portals > Portal Exits
            // (energy doorway)`): the Robo Portal is fully symmetric (AAAA), so units may leave in any direction: its
            // four A sides are open, 360°.
            exits: ExitRule::Centre(&[SideLetter::A]),
            recipes: &[
                Recipe {
                    kind: ObjectKind::Drone,
                    cost: 50,
                    frames: secs(10.0),
                    requires: &[],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                crate::defs::colonists::units::observer::RECIPE,
                crate::defs::colonists::units::transporter::RECIPE,
            ],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        }),
        // `factions/colonists/structures/README.md > Tech Model`: the buildings have no TechPrerequisites.
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// It produces Drones and Observers, which leave its energy doorway in any direction, out through its four sides (all A, all
    /// open).
    #[test]
    fn the_robo_portal_follows_the_design() {
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::RoboPortal,
            (4, 4),
            SymmetryType::AAAA,
            600.0,
            20.0,
            1.0,
            4.0,
            true,
        );
        assert!(structure.warp_in.is_empty());
        let production = structure.production.unwrap();
        assert_eq!(
            (production.exits, production.recipes),
            (
                ExitRule::Centre(&[SideLetter::A]),
                &[
                    Recipe {
                        kind: ObjectKind::Drone,
                        cost: 50,
                        frames: 320,
                        requires: &[],
                        supplies: 0,
                        flux: 0,
                        alloys: 0,
                        essence: 0,
                    },
                    crate::defs::colonists::units::observer::RECIPE,
                    crate::defs::colonists::units::transporter::RECIPE
                ][..]
            )
        );
    }
}
