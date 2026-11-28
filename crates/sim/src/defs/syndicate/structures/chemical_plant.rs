//! The Chemical Plant — `factions/syndicate/structures/chemical_plant.md`.

use crate::defs::structures::{ExpansionDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/syndicate/structures/chemical_plant.md`: the Syndicate tech building enabling the Syndicate's explosives
/// and propulsion technologies, an underground expansion that is only a prerequisite (it has no commands): the
/// prerequisite of the Grenadier and the Vehicle Assembly, each naming it in its `requires`. Hidden from the other
/// players while owned, walked over, and destroyed as any structure. A Tunnel builds it in its Tunnel Area
/// ([`CHEMICAL_PLANT_EXPANSION`]); it counts as a prerequisite once complete (`crate::tech`).
pub(crate) const CHEMICAL_PLANT: ObjectDef = ObjectDef {
    kind: ObjectKind::ChemicalPlant,
    name: "Chemical Plant",
    faction: Some(Faction::Syndicate),          // `factions/syndicate/`
    category: Category::Structure,              // Entity Type - Structure Type (Underground)
    footprint: Footprint::Tiles { w: 2, h: 2 }, // Size - 2x2
    selectable: true,                           // `core/entities.md > Object Type > Selectable - true`
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true, // Groupable - true
    // Not listed: an expansion's, `factions/syndicate/tunnel_menus.md > Expansions under construction`: no sight
    // (underground).
    sight_range: 0.0,
    max_hp: Some(400.0), // HP - 400
    // PointArmor 6, FullArmor 24: underground expansion armour (`factions/syndicate/structures/README.md > Tunnel
    // Expansions > High armor underground`).
    armor: Armor { point: 6.0, full: 24.0 },
    // `core/map.md > Elevation`: Syndicate underground expansions (inside a Tunnel Area) may be placed on sloped tiles;
    // the
    // flatness rule doesn't apply to them.
    needs_flat_ground: false,
    structure: Some(StructureDef {
        // Not given: AAAA, since none of its sides has a function.
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        production: None,  // Commands - none for now
        underground: true, // Entity Type - Structure Type (Underground)
        expansion: Some(CHEMICAL_PLANT_EXPANSION),
        requires: &[], // TechPrerequisite - None
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Chemical Plant's construction by a Tunnel (`StructureDef::expansion`).
pub(crate) const CHEMICAL_PLANT_EXPANSION: ExpansionDef = ExpansionDef {
    tier: 1,     // Tier Requirement - 1
    cost: 150,   // Cost - 150 Space Crystals (no Supplies)
    frames: 400, // Build Time - 400 frames (25 seconds)
    // `factions/syndicate/tunnel_menus.md > Expansions under construction`: the ConstructionHP Rule applies to every
    // expansion.
    start_hp: 0.1,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The stat block: the Optics Lab's placeholders, an underground structure, 2×2, HP 400, Groupable, no commands and
    /// no
    /// TechPrerequisite; built by a Tier 1 Tunnel for 150 Space Crystals in 400 frames, from 10% of its HP. An
    /// expansion's
    /// high armor, 6 / 24, no sight, and slopes allowed. Not given, so a placeholder: SymmetryType AAAA.
    #[test]
    fn the_chemical_plant_follows_the_design() {
        let def = ObjectKind::ChemicalPlant.def();
        let structure = def.structure.as_ref().unwrap();
        assert_eq!(
            (def.name, def.category, def.faction, def.tile_size(), structure.symmetry),
            (
                "Chemical Plant",
                Category::Structure,
                Some(Faction::Syndicate),
                Some((2, 2)),
                SymmetryType::AAAA
            )
        );
        let armor = Armor { point: 6.0, full: 24.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(400.0), None, armor, 0.0)
        );
        assert_eq!(
            (def.selectable, def.destructible, def.groupable, def.needs_flat_ground),
            (true, true, true, false)
        );
        assert_eq!(
            (structure.underground, structure.production, structure.requires),
            (true, None, &[][..])
        );
        let expected = ExpansionDef {
            tier: 1,
            cost: 150,
            frames: 400,
            start_hp: 0.1,
        };
        assert_eq!((structure.expansion, structure.site), (Some(expected), None));
    }
}
