//! The Orbital Command — `factions/syndicate/structures/orbital_command.md`.

use crate::defs::structures::{ExitRule, ExpansionDef, ProductionDef, ResearchDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, Tech};
use crate::player::Faction;
use crate::units::secs;

/// `factions/syndicate/structures/orbital_command.md`: it researches (`> Research`) and is the Prism's prerequisite. A Tier 3 Tunnel builds it
/// ([`ORBITAL_COMMAND_EXPANSION`]).
pub(crate) const ORBITAL_COMMAND: ObjectDef = ObjectDef {
    kind: ObjectKind::OrbitalCommand,
    name: "Orbital Command",
    faction: Some(Faction::Syndicate),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not listed: every expansion's, `factions/syndicate/tunnel_menus.md > Expansions under construction`: no sight
    // (underground), Groupable.
    groupable: true,
    sight_range: 0.0,
    max_hp: Some(400.0),
    armor: Armor { point: 6.0, full: 24.0 },
    needs_flat_ground: false,
    structure: Some(StructureDef {
        // Not given: AAAA, since none of its sides has a function.
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        // Its research queue (one queue engine), which produces no unit: `research` says what it takes, in its panel's
        // key order (`factions/syndicate/structures/orbital_command.md > Research > Panel`; the queue's length, its `> Costs` or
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
            techs: &[Tech::ReserveBoosters, Tech::WideFieldOptics],
            queue: 5,
        }),
        underground: true,
        expansion: Some(ORBITAL_COMMAND_EXPANSION),
        requires: &[ObjectKind::AerospaceAssembly],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Orbital Command's construction by a Tunnel (`StructureDef::expansion`).
pub(crate) const ORBITAL_COMMAND_EXPANSION: ExpansionDef = ExpansionDef {
    tier: 3,
    cost: 250,
    frames: secs(40.0),
    // `factions/syndicate/tunnel_menus.md > Expansions under construction`.
    start_hp: 0.1,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::syndicate::tests::assert_expansion;

    /// The stat block: an underground structure, 2×2, MaxHP 400, the expansions' 6 / 24, behind an
    /// Aerospace Assembly, with no commands; a Tier 3 Tunnel's for 250 Space Crystals in 640 frames.
    #[test]
    fn the_orbital_command_follows_the_design() {
        let expansion = ExpansionDef {
            tier: 3,
            cost: 250,
            frames: 1280,
            start_hp: 0.1,
        };
        let requires = [ObjectKind::AerospaceAssembly];
        assert_expansion(ObjectKind::OrbitalCommand, "Orbital Command", 2, 400.0, &requires);
        assert_eq!(ORBITAL_COMMAND_EXPANSION, expansion);
        let structure = ObjectKind::OrbitalCommand.def().structure.as_ref().unwrap();
        assert_eq!(structure.expansion, Some(expansion));
        // `> Research`: its technologies, in its panel's key order, a queue of 5, and no unit to produce.
        let research = structure.research.as_ref().unwrap();
        assert_eq!(
            (
                research.techs,
                research.queue,
                structure.production.as_ref().unwrap().recipes
            ),
            (&[Tech::ReserveBoosters, Tech::WideFieldOptics,][..], 5, &[][..])
        );
    }
}
