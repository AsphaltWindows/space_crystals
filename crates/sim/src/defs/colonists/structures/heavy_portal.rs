//! The Heavy Portal — `factions/colonists/structures/heavy_portal.md`.

use crate::defs::structures::{ExitRule, ProductionDef, Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/colonists/structures/heavy_portal.md > Placeholder stats`: the vehicles' producer, reached only by
/// upgrading a Bio Portal in place (it has no Warp In recipe). Its list holds its vehicles: the Lancer, the Demolisher,
/// the Warden and the Shield Battery.
pub(crate) const HEAVY_PORTAL: ObjectDef = ObjectDef {
    kind: ObjectKind::HeavyPortal,
    name: "Heavy Portal",
    faction: Some(Faction::Colonists),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 3.0,
    max_hp: Some(350.0),
    max_shields: Some(25.0),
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
                crate::defs::colonists::units::lancer::RECIPE,
                crate::defs::colonists::units::demolisher::RECIPE,
                crate::defs::colonists::units::warden::RECIPE,
                crate::defs::colonists::units::shield_battery::RECIPE,
            ],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        }),
        requires: &[],
        // `factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal`: V upgrades it in place
        // to the Star Portal.
        upgrade: Some(Recipe {
            kind: ObjectKind::StarPortal,
            cost: 0,
            frames: secs(40.0),
            requires: &[],
            supplies: 0,
            flux: 0,
            alloys: 0,
            essence: 100,
        }),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// `> Placeholder stats`: 3x3 AABB, 350 HP, 25 Shields, armor 1 and 9, sight 3, groupable; no Warp In; the Lancer and
    /// the Demolisher and the Warden its recipes.
    #[test]
    fn the_heavy_portal_follows_the_design() {
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::HeavyPortal,
            (3, 3),
            SymmetryType::AABB,
            350.0,
            25.0,
            1.0,
            3.0,
            true,
        );
        assert!(structure.warp_in.is_empty());
        // 100 Essence alone (`factions/colonists/structures/star_portal.md`).
        assert_eq!(
            structure
                .upgrade
                .map(|upgrade| (upgrade.kind, upgrade.price(), upgrade.frames)),
            Some((
                ObjectKind::StarPortal,
                crate::economy::Price {
                    essence: 100,
                    ..crate::economy::Price::default()
                },
                1280
            ))
        );
        assert_eq!(
            structure.production.unwrap().recipes,
            &[
                crate::defs::colonists::units::lancer::RECIPE,
                crate::defs::colonists::units::demolisher::RECIPE,
                crate::defs::colonists::units::warden::RECIPE,
                crate::defs::colonists::units::shield_battery::RECIPE
            ][..]
        );
    }
}
