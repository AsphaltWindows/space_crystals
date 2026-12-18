//! The Null Chamber — `factions/syndicate/structures/null_chamber.md`: a Tier 2 Tunnel builds it, and it buffs the
//! units leaving the network.

use crate::defs::structures::{
    ChamberDef, ExitRule, ExpansionDef, ProductionDef, ResearchDef, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind, Tech};
use crate::player::Faction;
use crate::units::secs;

/// `factions/syndicate/structures/null_chamber.md`: a Tier 2 Tunnel builds it ([`NULL_CHAMBER_EXPANSION`], its
/// ExpandMenu entry its kind), and the manned units in its owner's network take their turns in it
/// ([`NULL_CHAMBER_SERVICE`], `network::services`). It has no commands.
pub(crate) const NULL_CHAMBER: ObjectDef = ObjectDef {
    kind: ObjectKind::NullChamber,
    name: "Null Chamber",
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
        // key order (`factions/syndicate/structures/null_chamber.md > Research > Panel`; the queue's length, its `> Costs` or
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
            techs: &[Tech::Premonition, Tech::Urgency],
            queue: 5,
        }),
        underground: true,
        expansion: Some(NULL_CHAMBER_EXPANSION),
        requires: &[ObjectKind::Hideout],
        chamber: Some(NULL_CHAMBER_SERVICE),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Null Chamber's construction by a Tunnel (`StructureDef::expansion`): a Tier 2 Tunnel's.
pub(crate) const NULL_CHAMBER_EXPANSION: ExpansionDef = ExpansionDef {
    tier: 2,
    cost: 200,
    frames: secs(30.0),
    // `factions/syndicate/tunnel_menus.md > Expansions under construction`.
    start_hp: 0.1,
};

/// The Null Chamber's service of the network (`StructureDef::chamber`, `network::services`): `> Placeholder stats`, the
/// exit buff and the throughput.
const NULL_CHAMBER_SERVICE: ChamberDef = ChamberDef {
    slots: 4,
    turn: 2.0,
    duration: 20.0,
    sight: 2.0,
    detection: 4.0,
    reduction: 0.2,
    speed: 1.2,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::syndicate::tests::assert_expansion;

    /// The stat block: an underground structure, 2×2, MaxHP 400, the expansions' 6 / 24, behind a Hideout, with no
    /// commands; a Tier 2 Tunnel's for 200 Space Crystals in 480 frames, and its exit buff's placeholders: 4 units at a
    /// time, 2 s each, for 20 s of +2 grid units of SightRange, a DetectionRadius of 4 grid units and 20% less damage.
    #[test]
    fn the_null_chamber_follows_the_design() {
        let expansion = ExpansionDef {
            tier: 2,
            cost: 200,
            frames: 960,
            start_hp: 0.1,
        };
        assert_expansion(
            ObjectKind::NullChamber,
            "Null Chamber",
            2,
            400.0,
            &[ObjectKind::Hideout],
        );
        assert_eq!(NULL_CHAMBER_EXPANSION, expansion);
        let structure = ObjectKind::NullChamber.def().structure.as_ref().unwrap();
        assert_eq!(structure.expansion, Some(expansion));
        // `> Research`: its technologies, in its panel's key order, a queue of 5, and no unit to produce.
        let research = structure.research.as_ref().unwrap();
        assert_eq!(
            (
                research.techs,
                research.queue,
                structure.production.as_ref().unwrap().recipes
            ),
            (&[Tech::Premonition, Tech::Urgency,][..], 5, &[][..])
        );
        let service = ChamberDef {
            slots: 4,
            turn: 2.0,
            duration: 20.0,
            sight: 2.0,
            detection: 4.0,
            reduction: 0.2,
            speed: 1.2,
        };
        assert_eq!(structure.chamber, Some(service));
        let others = ObjectKind::ALL
            .iter()
            .filter(|kind| kind.def().structure.as_ref().is_some_and(|s| s.chamber.is_some()));
        assert_eq!(
            others.copied().collect::<Vec<_>>(),
            [ObjectKind::NullChamber],
            "the one type with a chamber"
        );
    }
}
