//! The Factory — `factions/gdo/structures/factory.md`: the GDO's vehicle production structure. Its numbers are the
//! design's "Placeholder stats". The Deployment Center constructs it ([`RECIPE`], in its `constructs`), behind a
//! Barracks, and it produces as the Barracks does (queue, refunds, rally): its vehicles out of the doorway of its exit
//! side, B, their boxes turned to face out of it (`ExitRule::Side`), and it starts with the default RallyPoint of a
//! building that releases vehicles through an exit side (`core/entities.md > Entrance and exit > Exit Doorway` point 7,
//! `ProductionDef::default_rally`). It trains the Raptor and the Twister, and the Artillery Rig behind Advanced
//! Mechanics; the Prospector, the design's other one, has its entry held (`crate::defs::PLANNED_RECIPES`).

use crate::defs::gdo::units::{artillery_rig, raptor, twister};
use crate::defs::structures::{ExitRule, ProductionDef, Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::sides::SideLetter;

/// `factions/gdo/structures/factory.md`: its placeholder stats.
pub(crate) const FACTORY: ObjectDef = ObjectDef {
    kind: ObjectKind::Factory,
    name: "Factory",
    faction: Some(Faction::Gdo), // Faction - GlobalDefenseOrganization
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 }, // Size 3x3
    selectable: true,                           // `core/entities.md > Object Type > Selectable - true`
    destructible: true,
    groupable: true,     // Groupable true
    sight_range: 4.0,    // SightRange 4 grid units
    max_hp: Some(500.0), // MaxHP 500
    armor: Armor {
        point: 1.0, // PointArmor 1
        full: 9.0,  // FullArmor 9
    },
    needs_flat_ground: true, // `core/map.md > Elevation > Structures only on flat terrain`
    structure: Some(StructureDef {
        symmetry: SymmetryType::ABAC, // SymmetryType ABAC (exit side B, like the Barracks)
        build_radius_extension: 2,    // BuildRadiusExtension 2 grid units
        power: -30,                   // Power -30
        // Production as the Barracks: the Barracks' queue, refunds and rally point (`crate::production`), out of the
        // doorway in
        // the middle of side B, a vehicle's box turned to face out of it (`sim/producers/release.rs`'s `exit_half`).
        production: Some(ProductionDef {
            exits: ExitRule::Side(SideLetter::B), // "exit side B, like the Barracks"
            // `factions/gdo/structures/factory.md > Produces`, in its order: the Raptor and the Twister, each with its
            // Supply, each
            // its def module's; the Artillery Rig, behind Advanced Mechanics, with its Supplies. The Prospector's,
            // behind Advanced
            // Mechanics too, is held (`crate::defs::PLANNED_RECIPES`).
            recipes: &[raptor::RECIPE, twister::RECIPE, artillery_rig::RECIPE],
            recruitment: None,
            augment: &[],
            // `core/entities.md > Entrance and exit > Exit Doorway` point 7: a building that releases wheeled or
            // tracked vehicles
            // through an exit side starts with a RallyPoint straight out from the middle of its exit side (placeholder
            // distance).
            default_rally: Some(3),
        }),
        // TechPrerequisite - player owns at least one Barracks, wherever it is constructed (`crate::tech`).
        requires: &[ObjectKind::Barracks],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/deployment_center.md > Constructs`: the Factory, behind a Barracks (its own
/// TechPrerequisite). In the Deployment Center's `constructs`.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Factory,
    cost: 250,
    frames: 480,
    requires: &[],
    supplies: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, ABAC, and its TechPrerequisite: a Barracks. Its Deployment Center entry, 250 Space
    /// Crystals and 480 frames, is live. It constructs nothing, and produces as the Barracks does, out of side
    /// B: the Raptor for 100 Space Crystals in 240 frames, then the Twister for 125 and 1 Supply in 320, each with no
    /// prerequisite of its own, then the Artillery Rig for 250 and 5 Supplies in 480, behind Advanced Mechanics;
    /// with a default rally point 3 grid units out.
    #[test]
    fn the_factory_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::Factory,
            (3, 3),
            SymmetryType::ABAC,
            500.0,
            (1.0, 9.0),
            4.0,
            true,
            2,
            -30,
        );
        assert_eq!(structure.requires, [ObjectKind::Barracks]);
        assert!(structure.constructs.is_empty() && structure.holds.is_none() && structure.research.is_none());
        let recipe = |kind, cost, frames, supplies| Recipe {
            kind,
            cost,
            frames,
            requires: &[],
            supplies,
        };
        let rig = Recipe {
            requires: &[ObjectKind::AdvancedMechanics],
            ..recipe(ObjectKind::ArtilleryRig, 250, 480, 5)
        };
        assert_eq!(RECIPE, recipe(ObjectKind::Factory, 250, 480, 0));
        let dc = ObjectKind::DeploymentCenter.def().structure.as_ref().unwrap();
        assert!(dc.constructs.contains(&RECIPE), "the Deployment Center constructs it");
        let production = structure.production.expect("a producer");
        let barracks = ObjectKind::Barracks
            .def()
            .structure
            .as_ref()
            .unwrap()
            .production
            .unwrap();
        assert_eq!(production.exits, barracks.exits, "exit side B, like the Barracks");
        assert_eq!(
            production.recipes,
            [
                recipe(ObjectKind::Raptor, 100, 240, 0),
                recipe(ObjectKind::Twister, 125, 320, 1),
                rig
            ]
        );
        assert_eq!(
            (production.recruitment, production.augment, production.default_rally),
            (None, &[][..], Some(3))
        );
    }
}
