//! The Vehicle Assembly — `factions/syndicate/structures/vehicle_assembly.md`: a Tier 2 Tunnel builds it, and it
//! produces the Assault Bike, the Shadebringer and the Subterranean Transport.

use crate::defs::structures::{ExitRule, ExpansionDef, ProductionDef, Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::units::secs;

/// `factions/syndicate/structures/vehicle_assembly.md`: a Tier 2 Tunnel builds it ([`VEHICLE_ASSEMBLY_EXPANSION`], its
/// ExpandMenu entry its kind), and its production is the Hideout's (`ExitRule::Network`): the Assault Bike its first
/// recipe, the Shadebringer its second and the Subterranean Transport its third; the Laser Battery's is in its panel
/// slot. It is the Forge's prerequisite.
pub(crate) const VEHICLE_ASSEMBLY: ObjectDef = ObjectDef {
    kind: ObjectKind::VehicleAssembly,
    name: "Vehicle Assembly",
    faction: Some(Faction::Syndicate),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not listed: every expansion's, `factions/syndicate/tunnel_menus.md > Expansions under construction`: no sight
    // (underground), Groupable.
    groupable: true,
    sight_range: 0.0,
    max_hp: Some(600.0),
    armor: Armor { point: 6.0 },
    needs_flat_ground: false,
    structure: Some(StructureDef {
        // Not given: AAAA, since none of its sides has a function.
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        // `> Placeholder stats`: the panel as the Hideout's: the Hideout's production, into the Tunnel Network
        // (`factions/syndicate/structures/README.md > Tunnel Expansions > Rally Point Behavior`), its recipes the
        // consts below, in the panel's order.
        production: Some(ProductionDef {
            exits: ExitRule::Network,
            recipes: &[
                ASSAULT_BIKE_RECIPE,
                SHADEBRINGER_RECIPE,
                LASER_BATTERY_RECIPE,
                SUBTERRANEAN_TRANSPORT_RECIPE,
            ],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        }),
        underground: true,
        expansion: Some(VEHICLE_ASSEMBLY_EXPANSION),
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Vehicle Assembly's construction by a Tunnel (`StructureDef::expansion`): a Tier 2 Tunnel's.
pub(crate) const VEHICLE_ASSEMBLY_EXPANSION: ExpansionDef = ExpansionDef {
    tier: 2,
    cost: 250,
    frames: secs(30.0),
    // `factions/syndicate/tunnel_menus.md > Expansions under construction`.
    start_hp: 0.1,
};

// `> Placeholder stats`: each recipe is behind its unit's TechPrerequisite: the Shadebringer a Vault, the Laser Battery
// an Optics Lab, the Subterranean Transport a Forge; the TunnelSpaceCosts are the units' own
// (`UnitDef::tunnel_space_cost`). The panel is the Hideout's: Assault Bike, Shadebringer, Laser Battery and
// Subterranean Transport on Q, W, E and R.

/// Q: the Assault Bike.
pub(crate) const ASSAULT_BIKE_RECIPE: Recipe = Recipe {
    kind: ObjectKind::AssaultBike,
    cost: 150,
    frames: secs(15.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

/// W: the Shadebringer, behind a Vault.
pub(crate) const SHADEBRINGER_RECIPE: Recipe = Recipe {
    kind: ObjectKind::Shadebringer,
    cost: 175,
    frames: secs(20.0),
    requires: &[ObjectKind::Vault],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

/// E: the Laser Battery, behind an Optics Lab.
pub(crate) const LASER_BATTERY_RECIPE: Recipe = Recipe {
    kind: ObjectKind::LaserBattery,
    cost: 250,
    frames: secs(25.0),
    requires: &[ObjectKind::OpticsLab],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

/// R: the Subterranean Transport, behind a Forge.
pub(crate) const SUBTERRANEAN_TRANSPORT_RECIPE: Recipe = Recipe {
    kind: ObjectKind::SubterraneanTransport,
    cost: 200,
    frames: secs(25.0),
    requires: &[ObjectKind::Forge],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::syndicate::tests::assert_expansion;

    /// The stat block: an underground structure, 3×3, MaxHP 600, the expansions' 6 / 54, with no
    /// prerequisite structure; a Tier 2 Tunnel's for 250 Space Crystals in 480 frames, from 10% of its MaxHP. Its four
    /// recipes,
    /// in its panel's order, each with its unit's TechPrerequisite; live, its production the Hideout's
    /// into the Tunnel Network, with the Assault Bike's, the Shadebringer's and the Subterranean
    /// Transport's, the Laser Battery's.
    #[test]
    fn the_vehicle_assembly_follows_the_design() {
        let expansion = ExpansionDef {
            tier: 2,
            cost: 250,
            frames: 960,
            start_hp: 0.1,
        };
        let kind = ObjectKind::VehicleAssembly;
        assert_expansion(kind, "Vehicle Assembly", 3, 600.0, &[]);
        assert_eq!(VEHICLE_ASSEMBLY_EXPANSION, expansion);
        let structure = kind.def().structure.as_ref().unwrap();
        assert_eq!(structure.expansion, Some(expansion), "a Tier 2 Tunnel builds it");
        let production = ProductionDef {
            exits: ExitRule::Network,
            recipes: &[
                ASSAULT_BIKE_RECIPE,
                SHADEBRINGER_RECIPE,
                LASER_BATTERY_RECIPE,
                SUBTERRANEAN_TRANSPORT_RECIPE,
            ],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        };
        assert_eq!(
            structure.production,
            Some(production),
            "the Hideout's production, into the network; the four recipes"
        );
        let recipes = [
            ASSAULT_BIKE_RECIPE,
            SHADEBRINGER_RECIPE,
            LASER_BATTERY_RECIPE,
            SUBTERRANEAN_TRANSPORT_RECIPE,
        ];
        let rows: Vec<(ObjectKind, u32, u32, &[ObjectKind])> =
            recipes.iter().map(|r| (r.kind, r.cost, r.frames, r.requires)).collect();
        assert_eq!(
            rows,
            [
                (ObjectKind::AssaultBike, 150, 480, &[][..]),
                (ObjectKind::Shadebringer, 175, 640, &[ObjectKind::Vault][..]),
                (ObjectKind::LaserBattery, 250, 800, &[ObjectKind::OpticsLab][..]),
                (ObjectKind::SubterraneanTransport, 200, 800, &[ObjectKind::Forge][..]),
            ]
        );
        let tunnel_space = recipes.map(|r| r.kind.def().unit.as_ref().and_then(|unit| unit.tunnel_space_cost));
        assert_eq!(tunnel_space, [Some(2), Some(2), Some(3), Some(3)]);
    }
}
