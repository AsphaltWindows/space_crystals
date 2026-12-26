//! The Beacon — `factions/colonists/economy.md > Beacon`.

use crate::defs::structures::{Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::units::secs;

/// `factions/colonists/economy.md > Beacon`: a deployed Drone (`> Beacon Deployment`), onto which every other
/// Colonists building is warped in (`> Warp In`).
pub(crate) const BEACON: ObjectDef = ObjectDef {
    kind: ObjectKind::Beacon,
    name: "Beacon",
    faction: Some(Faction::Colonists),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: false,
    sight_range: 4.0,
    max_hp: Some(120.0),
    max_shields: Some(10.0),
    armor: Armor { point: 0.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        // `> Warp In > Constructs List`: the buildings with a cost and a WarpInTime. The refineries are not in the game
        // yet.
        warp_in: &[
            Recipe {
                kind: ObjectKind::EgressNode,
                cost: 75,
                frames: secs(20.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 0,
                essence: 0,
            },
            Recipe {
                kind: ObjectKind::RoboPortal,
                cost: 250,
                frames: secs(40.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 0,
                essence: 0,
            },
            Recipe {
                kind: ObjectKind::BioPortal,
                cost: 100,
                frames: secs(30.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 0,
                essence: 0,
            },
            Recipe {
                kind: ObjectKind::ExophysicsEngine,
                cost: 100,
                frames: secs(40.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 50,
                essence: 0,
            },
            Recipe {
                kind: ObjectKind::FusionCore,
                cost: 100,
                frames: secs(40.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 0,
                essence: 50,
            },
            Recipe {
                kind: ObjectKind::RelayArray,
                cost: 75,
                frames: secs(30.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 0,
                essence: 50,
            },
            Recipe {
                kind: ObjectKind::NavigationSpire,
                cost: 100,
                frames: secs(40.0),
                requires: &[],
                supplies: 0,
                flux: 50,
                alloys: 50,
                essence: 0,
            },
            Recipe {
                kind: ObjectKind::PsionicAmplifier,
                cost: 100,
                frames: secs(50.0),
                requires: &[],
                supplies: 0,
                flux: 75,
                alloys: 0,
                essence: 50,
            },
            Recipe {
                kind: ObjectKind::StructuralAnalyzer,
                cost: 100,
                frames: secs(40.0),
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 50,
                essence: 0,
            },
            super::skysling::RECIPE,
            super::plasma_turret::RECIPE,
        ],
        // `factions/colonists/structures/README.md > Tech Model`: the buildings have no TechPrerequisites.
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The stat block, and its Warp In list (`> Warp In > Constructs List`): the buildings with a cost and a
    /// WarpInTime. Ungroupable.
    #[test]
    fn the_beacon_follows_the_design() {
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::Beacon,
            (2, 2),
            SymmetryType::AAAA,
            120.0,
            10.0,
            0.0,
            4.0,
            false,
        );
        assert_eq!(structure.production, None);
        // Its Space Crystals, then its Flux, Alloys and Essence, and its frames.
        let recipe = |kind, cost, (flux, alloys, essence), frames| Recipe {
            kind,
            cost,
            frames,
            requires: &[],
            supplies: 0,
            flux,
            alloys,
            essence,
        };
        let none = (0, 0, 0);
        assert_eq!(
            structure.warp_in,
            [
                recipe(ObjectKind::EgressNode, 75, none, 640),
                recipe(ObjectKind::RoboPortal, 250, none, 1280),
                recipe(ObjectKind::BioPortal, 100, none, 960),
                recipe(ObjectKind::ExophysicsEngine, 100, (0, 50, 0), 1280),
                recipe(ObjectKind::FusionCore, 100, (0, 0, 50), 1280),
                recipe(ObjectKind::RelayArray, 75, (0, 0, 50), 960),
                recipe(ObjectKind::NavigationSpire, 100, (50, 50, 0), 1280),
                recipe(ObjectKind::PsionicAmplifier, 100, (75, 0, 50), 1600),
                recipe(ObjectKind::StructuralAnalyzer, 100, (0, 50, 0), 1280),
                crate::defs::colonists::structures::skysling::RECIPE,
                crate::defs::colonists::structures::plasma_turret::RECIPE,
            ]
        );
        // The Beacon is the one type with a Warp In list.
        for &kind in ObjectKind::ALL {
            let warps_in = kind.def().structure.as_ref().is_some_and(|s| !s.warp_in.is_empty());
            assert_eq!(warps_in, kind == ObjectKind::Beacon, "{kind:?}");
        }
    }
}
