//! The Forge — `factions/syndicate/structures/forge.md`: a Tier 2 Tunnel builds it.

use crate::defs::structures::{ExitRule, ExpansionDef, ProductionDef, ResearchDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, Tech};
use crate::player::Faction;
use crate::units::secs;

/// `factions/syndicate/structures/forge.md`: it researches (`> Research`) and is a prerequisite, of the Subterranean Transport and the Aerospace
/// Assembly. A Tier 2 Tunnel builds it ([`FORGE_EXPANSION`], its ExpandMenu entry its kind).
pub(crate) const FORGE: ObjectDef = ObjectDef {
    kind: ObjectKind::Forge,
    name: "Forge",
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
        // key order (`factions/syndicate/structures/forge.md > Research > Panel`; the queue's length, its `> Costs` or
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
                Tech::CombatSuitsL1,
                Tech::CombatSuitsL2,
                Tech::CombatSuitsL3,
                Tech::ArmoredChassisL1,
                Tech::ArmoredChassisL2,
                Tech::ArmoredChassisL3,
                Tech::HardenedFuselagesL1,
                Tech::HardenedFuselagesL2,
                Tech::HardenedFuselagesL3,
            ],
            queue: 5,
        }),
        underground: true,
        expansion: Some(FORGE_EXPANSION),
        requires: &[ObjectKind::VehicleAssembly],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Forge's construction by a Tunnel (`StructureDef::expansion`): a Tier 2 Tunnel's.
pub(crate) const FORGE_EXPANSION: ExpansionDef = ExpansionDef {
    tier: 2,
    cost: 200,
    frames: secs(30.0),
    // `factions/syndicate/tunnel_menus.md > Expansions under construction`.
    start_hp: 0.1,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::syndicate::tests::assert_expansion;

    /// The stat block: an underground structure, 2×2, MaxHP 400, the expansions' 6 / 24, behind a Vehicle Assembly,
    /// with no commands; a Tier 2 Tunnel's for 200 Space Crystals in 480 frames.
    #[test]
    fn the_forge_follows_the_design() {
        let expansion = ExpansionDef {
            tier: 2,
            cost: 200,
            frames: 960,
            start_hp: 0.1,
        };
        assert_expansion(ObjectKind::Forge, "Forge", 2, 400.0, &[ObjectKind::VehicleAssembly]);
        assert_eq!(FORGE_EXPANSION, expansion);
        let structure = ObjectKind::Forge.def().structure.as_ref().unwrap();
        assert_eq!(structure.expansion, Some(expansion));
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
                    Tech::CombatSuitsL1,
                    Tech::CombatSuitsL2,
                    Tech::CombatSuitsL3,
                    Tech::ArmoredChassisL1,
                    Tech::ArmoredChassisL2,
                    Tech::ArmoredChassisL3,
                    Tech::HardenedFuselagesL1,
                    Tech::HardenedFuselagesL2,
                    Tech::HardenedFuselagesL3,
                ][..],
                5,
                &[][..]
            )
        );
    }
}
