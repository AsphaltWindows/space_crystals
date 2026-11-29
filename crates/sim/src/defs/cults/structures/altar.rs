//! The Altar — `factions/cults/augmentation.md > Altar`.

use crate::augmentation::AugmentOrder;
use crate::defs::structures::{
    AugmentRecipe, BuilderGoes, ExitRule, HoldsDef, ProductionDef, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::sides::SideLetter;

/// `factions/cults/augmentation.md > Altar`. It works like the Armory: its pool (`holds`, `crate::holding`) and queue
/// (`production`), the queue's entries being augmentation orders (`ProductionDef::augment`, `QueueEntry::Augment`) and
/// Releases, of the units inside (`sim/producers/pool.rs`). Recruits build it from outside ([`ALTAR_SITE`]).
pub(crate) const ALTAR: ObjectDef = ObjectDef {
    kind: ObjectKind::Altar,
    name: "Altar",
    faction: Some(Faction::Cults), // Faction - TheCults
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 2 },
    selectable: true,   // `core/entities.md > Object Type > Selectable - true`
    destructible: true, // Destructible - true
    // Not groupable: Cults production buildings aren't.
    groupable: false,
    sight_range: 4.0,    // SightRange - 4 grid units (placeholder)
    max_hp: Some(300.0), // MaxHP - 300 (placeholder)
    armor: Armor {
        point: 1.0, // PointArmor - 1 (placeholder)
        full: 6.0,  // FullArmor - 6 (placeholder)
    },
    needs_flat_ground: true, // `core/map.md > Elevation > Structures only on flat terrain`
    structure: Some(StructureDef {
        // SymmetryType - ABAC (placeholder): A on top and bottom, B on the right, C on the left, its short sides.
        symmetry: SymmetryType::ABAC,
        // The Cults have neither Power nor a build area (`factions/cults/economy.md > Cults Building Mechanics`).
        build_radius_extension: 0,
        power: 0,
        // `> Altar > Augmentation Orders`: it trains no unit and recruits none, its entries are its orders (and
        // Releases), each of one unit inside.
        production: Some(ProductionDef {
            exits: ExitRule::Side(SideLetter::C),
            recipes: &[],
            recruitment: None,
            // Cost and time per order type (placeholders), in the order of `> Augmentation Orders`' order types:
            // Enhanced Constitution and Improved Metabolism, then Both, the sum of the two.
            augment: &[
                AugmentRecipe {
                    order: AugmentOrder::EnhancedConstitution,
                    cost: 25,
                    frames: 48,
                },
                AugmentRecipe {
                    order: AugmentOrder::ImprovedMetabolism,
                    cost: 25,
                    frames: 48,
                },
                AugmentRecipe {
                    order: AugmentOrder::Both,
                    cost: 50,
                    frames: 96,
                },
            ],
            default_rally: None,
        }),
        site: Some(ALTAR_SITE),
        requires: &[ObjectKind::Storage], // TechPrerequisite - player owns at least one Storage
        // `> Altar > EntranceSide / ExitSide - B / C`, `> Altar > InternalUnitCapacity`, `> Altar > Entry`.
        holds: Some(HoldsDef {
            entrance: SideLetter::B,
            exit: ExitRule::Side(SideLetter::C),
            capacity: 10,
            accepts: &[
                ObjectKind::Recruit,
                ObjectKind::Militant,
                ObjectKind::Gunner,
                ObjectKind::Disciple,
            ],
        }),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Altar's construction by Recruits (`StructureDef::site`).
pub(crate) const ALTAR_SITE: SiteDef = SiteDef {
    // `factions/cults/units/recruit.md > Constructs`: paid once as the order is given (`factions/cults/economy.md >
    // Build Command`).
    price: SitePrice::Crystals(150),
    frames: 480,
    start_hp: 0.1, // `> Altar > ConstructionHP Rule - applies`
    builder_goes: BuilderGoes::Outside,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::cults::tests::assert_structure;

    #[test]
    fn the_altar_follows_the_design() {
        let structure = assert_structure(
            ObjectKind::Altar,
            (3, 2),
            SymmetryType::ABAC,
            300.0,
            (1.0, 6.0),
            4.0,
            false,
        );
        assert_eq!(ObjectKind::Altar.def().name, "Altar");
        assert_eq!(structure.requires, [ObjectKind::Storage], "TechPrerequisite: a Storage");
        assert_eq!(structure.drop_off, None);
        let production = structure.production.expect("it augments");
        assert_eq!(production.exits, ExitRule::Side(SideLetter::C));
        assert_eq!((production.recipes, production.recruitment), (&[][..], None));
        let recipe = |order| production.augment_recipe(order).map(|r| (r.cost, r.frames));
        assert_eq!(recipe(AugmentOrder::EnhancedConstitution), Some((25, 48)), "3 s");
        assert_eq!(recipe(AugmentOrder::ImprovedMetabolism), Some((25, 48)), "3 s");
        assert_eq!(recipe(AugmentOrder::Both), Some((50, 96)), "the sum, 6 s");
        let orders: Vec<AugmentOrder> = production.augment.iter().map(|r| r.order).collect();
        assert_eq!(orders, AugmentOrder::ALL);
        let holds = structure.holds.expect("the Altar holds Cults infantry");
        assert_eq!(
            (holds.entrance, holds.exit, holds.capacity),
            (SideLetter::B, ExitRule::Side(SideLetter::C), 10)
        );
        assert_eq!(
            holds.accepts,
            [
                ObjectKind::Recruit,
                ObjectKind::Militant,
                ObjectKind::Gunner,
                ObjectKind::Disciple
            ],
            "Q, W, E and R"
        );
        let site = structure.site.expect("Recruits build it");
        assert_eq!(
            (site.price, site.frames, site.start_hp, site.builder_goes),
            (SitePrice::Crystals(150), 480, 0.1, BuilderGoes::Outside)
        );
    }
}
