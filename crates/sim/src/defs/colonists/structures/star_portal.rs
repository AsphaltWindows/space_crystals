//! The Star Portal — `factions/colonists/structures/star_portal.md`.

use crate::defs::structures::{ExitRule, ProductionDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::sides::SideLetter;

/// `factions/colonists/structures/star_portal.md > Placeholder stats`: the air units' producer, reached only by
/// upgrading a Heavy Portal in place (it has no Warp In recipe). Its list holds the air units in the game: the Talon and the Carrier.
pub(crate) const STAR_PORTAL: ObjectDef = ObjectDef {
    kind: ObjectKind::StarPortal,
    name: "Star Portal",
    faction: Some(Faction::Colonists),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 3.0,
    max_hp: Some(450.0),
    max_shields: Some(35.0),
    armor: Armor { point: 1.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AABB,
        build_radius_extension: 0,
        power: 0,
        production: Some(ProductionDef {
            // `> Placeholder stats`: the portals' energy doorway, through its two open sides.
            exits: ExitRule::Centre(&[SideLetter::A]),
            recipes: &[
                crate::defs::colonists::units::talon::RECIPE,
                crate::defs::colonists::units::carrier::RECIPE,
            ],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: true,
        }),
        requires: &[],
        // `> Placeholder stats`, `factions/colonists/structures/README.md > Portal Upgrade Line`: the last stage, no
        // further upgrade.
        upgrade: None,
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// `> Placeholder stats`: 3x3 AABB, 450 HP, 35 Shields, armor 1 and 9, sight 3, groupable; no Warp In and no upgrade;
    /// the Talon and the Carrier its recipes.
    #[test]
    fn the_star_portal_follows_the_design() {
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::StarPortal,
            (3, 3),
            SymmetryType::AABB,
            450.0,
            35.0,
            1.0,
            3.0,
            true,
        );
        assert!(structure.warp_in.is_empty());
        assert!(structure.upgrade.is_none());
        assert_eq!(
            structure.production.unwrap().recipes,
            &[
                crate::defs::colonists::units::talon::RECIPE,
                crate::defs::colonists::units::carrier::RECIPE
            ][..]
        );
    }
}
