//! The Hideout — `factions/syndicate/structures/hideout.md`.

use crate::defs::structures::{ExitRule, ExpansionDef, ProductionDef, Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/syndicate/structures/hideout.md`: an underground expansion: hidden from the other players while owned, it
/// is walked over, and can be destroyed. It produces into its owner's Tunnel Network (`crate::network`): Agents, Guards
/// and Grenadiers. A Tunnel builds it in its Tunnel Area ([`HIDEOUT_EXPANSION`]).
pub(crate) const HIDEOUT: ObjectDef = ObjectDef {
    kind: ObjectKind::Hideout,
    name: "Hideout",
    faction: Some(Faction::Syndicate),          // `factions/syndicate/`
    category: Category::Structure,              // Entity Type - Structure Type (Underground)
    footprint: Footprint::Tiles { w: 2, h: 2 }, // Size - 2x2
    selectable: true,                           // `core/entities.md > Object Type > Selectable - true`
    // Not listed for the Hideout; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState > Expansions under construction`: no sight
    // (underground), Groupable.
    groupable: true,
    sight_range: 0.0,
    max_hp: Some(400.0), // HP - 400
    // `factions/syndicate/structures/README.md > Tunnel Expansions > High armor underground`: PointArmor 6, FullArmor 6
    // ×
    // size in grid squares (a 2x2 expansion: 6 / 24), a placeholder for every expansion.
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
        // `> Produces`, into the Tunnel Network (`factions/syndicate/structures/README.md > Tunnel Expansions > Rally
        // Point
        // Behavior`), in the order of `> ObjectInterfaceState[Hideout]`'s Q, W and E: the Agent, the Guard behind its
        // prerequisite, the Optics Lab, and the Grenadier behind the Chemical Plant.
        production: Some(ProductionDef {
            exits: ExitRule::Network,
            recipes: &[
                Recipe {
                    kind: ObjectKind::Agent,
                    cost: 100,   // "Agent: 100 Space Crystals"
                    frames: 240, // "240 frames (15 seconds)"
                    requires: &[],
                    supplies: 0,
                },
                Recipe {
                    kind: ObjectKind::Guard,
                    cost: 125,   // "Guard: 125 Space Crystals"
                    frames: 120, // "120 frames (7.5 seconds)"
                    // Unit Prerequisite: the player owns at least one Optics Lab.
                    requires: &[ObjectKind::OpticsLab],
                    supplies: 0,
                },
                Recipe {
                    kind: ObjectKind::Grenadier,
                    // The Grenadier's cost and time are placeholders (`factions/syndicate/units/grenadier.md`).
                    cost: 150,
                    frames: 160,
                    // Unit Prerequisite: the player owns at least one Chemical Plant.
                    requires: &[ObjectKind::ChemicalPlant],
                    supplies: 0,
                },
            ],
            recruitment: None,
            augment: &[],
            default_rally: None,
        }),
        underground: true, // Entity Type - Structure Type (Underground)
        expansion: Some(HIDEOUT_EXPANSION),
        requires: &[], // TechPrerequisite - None
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Hideout's construction by a Tunnel (`StructureDef::expansion`): additional Hideouts can be constructed in any
/// Tier 1+ Tunnel.
pub(crate) const HIDEOUT_EXPANSION: ExpansionDef = ExpansionDef {
    tier: 1,     // Tier Requirement - 1
    cost: 200,   // Cost - 200 Space Crystals
    frames: 400, // Build Time - 400 frames (25 seconds)
    // `factions/syndicate/tunnel_menus.md > Expansions under construction`: the ConstructionHP Rule applies to every
    // expansion.
    start_hp: 0.1,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// An underground structure, 2×2, HP 400, which may stand on slopes and has no tiers; an expansion's high armor,
    /// PointArmor 6 and FullArmor 24 (`factions/syndicate/structures/README.md > Tunnel Expansions > High armor
    /// underground`); no sight and Groupable (`factions/syndicate/tunnel_menus.md > Expansions under construction`).
    /// Not
    /// given, so a placeholder: SymmetryType AAAA.
    #[test]
    fn the_hideout_follows_the_design() {
        let def = ObjectKind::Hideout.def();
        let structure = def.structure.as_ref().unwrap();
        assert_eq!(
            (def.category, def.faction, def.tile_size(), structure.symmetry),
            (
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
            (structure.underground, structure.tunnel, structure.drop_off.is_some()),
            (true, None, false)
        );
        // `> Produces`, into the Tunnel Network: the Agent, the Guard (behind an Optics Lab) and the Grenadier (behind
        // a
        // Chemical Plant), in the panel's order, Q, W and E. No TechPrerequisite of its own.
        let production = structure.production.expect("the Hideout produces");
        assert_eq!(production.exits, ExitRule::Network);
        let recipes: Vec<(ObjectKind, u32, u32, &[ObjectKind])> = (production.recipes.iter())
            .map(|recipe| (recipe.kind, recipe.cost, recipe.frames, recipe.requires))
            .collect();
        let optics_lab: &[ObjectKind] = &[ObjectKind::OpticsLab];
        let chemical_plant: &[ObjectKind] = &[ObjectKind::ChemicalPlant];
        assert_eq!(
            recipes,
            [
                (ObjectKind::Agent, 100, 240, &[][..]),
                (ObjectKind::Guard, 125, 120, optics_lab),
                (ObjectKind::Grenadier, 150, 160, chemical_plant),
            ]
        );
        assert_eq!(structure.requires, []);
    }

    /// Tier Requirement 1, built by a Tunnel from 10% of its HP (`factions/syndicate/tunnel_menus.md > Expansions under
    /// construction`).
    #[test]
    fn a_tunnel_builds_it_for_200_crystals_in_400_frames() {
        let structure = ObjectKind::Hideout.def().structure.as_ref().unwrap();
        let expected = ExpansionDef {
            tier: 1,
            cost: 200,
            frames: 400,
            start_hp: 0.1,
        };
        assert_eq!((structure.expansion, structure.site), (Some(expected), None));
    }
}
