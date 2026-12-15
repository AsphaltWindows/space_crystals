//! The Chemical Plant — `factions/syndicate/structures/chemical_plant.md`.

use crate::defs::structures::{ExitRule, ExpansionDef, ProductionDef, ResearchDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, Tech};
use crate::player::Faction;
use crate::units::secs;

/// `factions/syndicate/structures/chemical_plant.md`: it researches (`> Research`) and is a prerequisite, of the Grenadier and the Vehicle Assembly,
/// each naming it in its `requires`. A Tunnel builds it in its Tunnel Area ([`CHEMICAL_PLANT_EXPANSION`]); it counts as
/// a prerequisite once complete (`crate::tech`).
pub(crate) const CHEMICAL_PLANT: ObjectDef = ObjectDef {
    kind: ObjectKind::ChemicalPlant,
    name: "Chemical Plant",
    faction: Some(Faction::Syndicate),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    // Not listed: an expansion's, `factions/syndicate/tunnel_menus.md > Expansions under construction`: no sight
    // (underground).
    sight_range: 0.0,
    max_hp: Some(400.0),
    // PointArmor 6, FullArmor 24: underground expansion armour (`factions/syndicate/structures/README.md > Tunnel
    // Expansions > High armor underground`).
    armor: Armor { point: 6.0, full: 24.0 },
    needs_flat_ground: false,
    structure: Some(StructureDef {
        // Not given: AAAA, since none of its sides has a function.
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        // Its research queue (one queue engine), which produces no unit: `research` says what it takes, in its panel's
        // key order (`factions/syndicate/structures/chemical_plant.md > Research > Panel`; the queue's length, its `> Costs` or
        // placeholder). No unit leaves it.
        production: Some(ProductionDef {
            exits: ExitRule::Network,
            recipes: &[],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        }),
        research: Some(ResearchDef {
            techs: &[
                Tech::ExplosiveWeaponsL1,
                Tech::ExplosiveWeaponsL2,
                Tech::ExplosiveWeaponsL3,
                Tech::PressurizedTanks,
                Tech::ConcussiveCharges,
            ],
            queue: 5,
        }),
        underground: true,
        expansion: Some(CHEMICAL_PLANT_EXPANSION),
        requires: &[],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Chemical Plant's construction by a Tunnel (`StructureDef::expansion`).
pub(crate) const CHEMICAL_PLANT_EXPANSION: ExpansionDef = ExpansionDef {
    tier: 1,
    cost: 150,
    frames: secs(25.0),
    // `factions/syndicate/tunnel_menus.md > Expansions under construction`.
    start_hp: 0.1,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The stat block: the Optics Lab's placeholders, an underground structure, 2×2, HP 400, Groupable, no commands and
    /// no TechPrerequisite; built by a Tier 1 Tunnel for 150 Space Crystals in 400 frames, from 10% of its HP. An
    /// expansion's high armor, 6 / 24, no sight, and slopes allowed. Not given, so a placeholder: SymmetryType AAAA.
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
        assert_eq!((structure.underground, structure.requires), (true, &[][..]));
        // `> Research`: its technologies, in its panel's key order, a queue of 5, and no unit to produce.
        let research = structure.research.as_ref().unwrap();
        assert_eq!(
            (
                research.techs,
                research.queue,
                structure.production.as_ref().unwrap().recipes
            ),
            (
                &[
                    Tech::ExplosiveWeaponsL1,
                    Tech::ExplosiveWeaponsL2,
                    Tech::ExplosiveWeaponsL3,
                    Tech::PressurizedTanks,
                    Tech::ConcussiveCharges,
                ][..],
                5,
                &[][..]
            )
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
