//! The Outpost (`factions/gdo/structures/outpost.md`). No recipe makes it: a Prospector deploys into one.

use crate::defs::structures::{StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/gdo/structures/outpost.md`: its placeholder stats.
pub(crate) const OUTPOST: ObjectDef = ObjectDef {
    kind: ObjectKind::Outpost,
    name: "Outpost",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    destructible: true,
    // `factions/gdo/structures/outpost.md`: a designer placeholder.
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(600.0),
    armor: Armor { point: 2.0 },
    armor_upgrade: super::reinforced(),
    // Placement on any Buildable terrain (where the Prospector deploys): a building's, on flat ground (`core/map.md >
    // Elevation > Structures only on flat terrain`).
    needs_flat_ground: true,
    structure: Some(StructureDef {
        // Its Side B is the one a deploying Prospector faces (`crate::vehicle_deploy::facing`).
        symmetry: SymmetryType::ABAC,
        build_radius_extension: 6,
        power: -10,
        // `factions/gdo/structures/README.md > GDOBuildArea`.
        seeds_build_area: true,
        // It provides only the build radius: it constructs nothing, produces no units and is no drop-off.
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, its FullArmor by the area rule (about 128.7); it seeds the GDO build area, as a
    /// Deployment Center does, and does nothing else: it constructs and produces nothing, takes no drop-off, and no
    /// constructor's list has it.
    #[test]
    fn the_outpost_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::Outpost,
            (3, 3),
            SymmetryType::ABAC,
            600.0,
            2.0,
            6.0,
            true,
            6,
            -10,
        );
        let def = ObjectKind::Outpost.def();
        let full = crate::combat::full_armor(def.armor.point, def.area());
        assert!((full - 128.7).abs() < 0.1, "FullArmor about 128.7: {full}");
        assert!(structure.seeds_build_area);
        assert!(structure.constructs.is_empty() && structure.production.is_none() && structure.drop_off.is_none());
        assert!(
            !crate::defs::PLANNED_RECIPES
                .iter()
                .any(|(_, recipe)| recipe.kind == ObjectKind::Outpost)
        );
    }
}
