//! The Bio Portal — `factions/colonists/structures/bio_portal.md`.

use crate::defs::structures::{ExitRule, ProductionDef, Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/colonists/structures/bio_portal.md`: the infantry's producer.
pub(crate) const BIO_PORTAL: ObjectDef = ObjectDef {
    kind: ObjectKind::BioPortal,
    name: "Bio Portal",
    faction: Some(Faction::Colonists),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 3.0,
    max_hp: Some(250.0),
    max_shields: Some(15.0),
    armor: Armor { point: 1.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AABB,
        build_radius_extension: 0,
        power: 0,
        production: Some(ProductionDef {
            // `> Exit Behavior`: the two open sides are its A sides, and units leave in any direction through them (the
            // energy doorway at the centre): a half-circle of directions.
            exits: ExitRule::Centre(&[SideLetter::A]),
            recipes: &[
                Recipe {
                    kind: ObjectKind::SabreLegionnaire,
                    cost: 100,
                    frames: secs(15.0),
                    requires: &[],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                crate::defs::colonists::units::slinger_missile::RECIPE,
                crate::defs::colonists::units::psion::RECIPE,
            ],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        }),
        // `factions/colonists/structures/README.md > Tech Model`: the buildings have no TechPrerequisites.
        requires: &[],
        // `factions/colonists/structures/bio_portal.md`, `factions/colonists/structures/README.md > Portal Upgrade Line
        // > Upgrading a portal`: V
        // upgrades it in
        // place to the Heavy Portal.
        upgrade: Some(Recipe {
            kind: ObjectKind::HeavyPortal,
            cost: 0,
            frames: secs(30.0),
            requires: &[],
            supplies: 0,
            flux: 0,
            alloys: 100,
            essence: 0,
        }),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// It produces Legionnaires (Sabre), which leave its energy doorway through its two A sides (`> Exit Behavior`),
    /// never Legionnaires (Rifle), and Slingers (Missile) once an Exophysics Engine stands.
    #[test]
    fn the_bio_portal_follows_the_design() {
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::BioPortal,
            (3, 3),
            SymmetryType::AABB,
            250.0,
            15.0,
            1.0,
            3.0,
            true,
        );
        assert!(structure.warp_in.is_empty());
        assert_eq!(
            structure.upgrade,
            Some(Recipe {
                kind: ObjectKind::HeavyPortal,
                cost: 0,
                frames: 960,
                requires: &[],
                supplies: 0,
                flux: 0,
                alloys: 100,
                essence: 0,
            })
        );
        let production = structure.production.unwrap();
        assert_eq!(
            (production.exits, production.recipes),
            (
                ExitRule::Centre(&[SideLetter::A]),
                &[
                    Recipe {
                        kind: ObjectKind::SabreLegionnaire,
                        cost: 100,
                        frames: 480,
                        requires: &[],
                        supplies: 0,
                        flux: 0,
                        alloys: 0,
                        essence: 0,
                    },
                    Recipe {
                        kind: ObjectKind::SlingerMissile,
                        cost: 100,
                        frames: 480,
                        requires: &[ObjectKind::ExophysicsEngine],
                        supplies: 0,
                        flux: 0,
                        alloys: 0,
                        essence: 0,
                    },
                    Recipe {
                        kind: ObjectKind::Psion,
                        cost: 0,
                        frames: 480,
                        requires: &[ObjectKind::PsionicAmplifier],
                        supplies: 0,
                        flux: 150,
                        alloys: 0,
                        essence: 50,
                    },
                ][..]
            )
        );
        for &kind in ObjectKind::ALL {
            let produced = kind.def().structure.as_ref().and_then(|s| s.production.as_ref());
            assert!(
                produced.is_none_or(|p| p.recipe(ObjectKind::RifleLegionnaire).is_none()),
                "{kind:?} produces Rifle Legionnaires"
            );
        }
    }
}
