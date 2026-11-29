//! The Forge — `factions/syndicate/structures/forge.md`: a Tier 2 Tunnel builds it.

use crate::defs::structures::{ExpansionDef, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

/// `factions/syndicate/structures/forge.md`: a prerequisite only, of the Subterranean Transport and the Aerospace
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
        production: None,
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
    frames: 480,
    // `factions/syndicate/tunnel_menus.md > Expansions under construction`: the ConstructionHP Rule applies to every
    // expansion.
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
            frames: 480,
            start_hp: 0.1,
        };
        assert_expansion(ObjectKind::Forge, "Forge", 2, 400.0, &[ObjectKind::VehicleAssembly]);
        assert_eq!(FORGE_EXPANSION, expansion);
        let structure = ObjectKind::Forge.def().structure.as_ref().unwrap();
        assert_eq!(
            (structure.expansion, structure.production.as_ref()),
            (Some(expansion), None)
        );
    }
}
