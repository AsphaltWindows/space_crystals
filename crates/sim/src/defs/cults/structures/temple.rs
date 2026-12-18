//! The Temple — `factions/cults/structures/temple.md`.

use crate::defs::structures::{
    BuilderGoes, ExitRule, HoldsDef, ProductionDef, ResearchDef, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, HoldDef, ObjectDef, ObjectKind, OnDestroyed, Tech};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/cults/structures/temple.md`: researches the Cults' technologies (`core/tech_and_research.md > Research`).
/// Its research (`> Research (first set)`, `StructureDef::research`) runs on its queue (`production`), staffed by the
/// Recruits it holds (`holds`, `> Recruit Staffing`; `sim/producers/research.rs`). Recruits build it from outside
/// ([`TEMPLE_SITE`]).
pub(crate) const TEMPLE: ObjectDef = ObjectDef {
    kind: ObjectKind::Temple,
    name: "Temple",
    faction: Some(Faction::Cults),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(450.0),
    armor: Armor { point: 1.0, full: 9.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::ABAC,
        // The Cults have neither Power nor a build area (`factions/cults/economy.md > Cults Building Mechanics`).
        build_radius_extension: 0,
        power: 0,
        // Its research queue (one queue engine), which produces no unit: `research` says what it takes. Its staff come
        // out of the exit side as the units of a building that holds units do (`holds`).
        production: Some(ProductionDef {
            exits: ExitRule::Side(SideLetter::C),
            recipes: &[],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        }),
        site: Some(TEMPLE_SITE),
        requires: &[ObjectKind::Altar],
        // `> Research (first set)`, the six of its table in its order.
        research: Some(ResearchDef {
            techs: &[
                Tech::EnhancedConstitutionL1,
                Tech::EnhancedConstitutionL2,
                Tech::ImprovedMetabolismL1,
                Tech::ImprovedMetabolismL2,
                Tech::EnhancedConstitutionL3,
                Tech::ImprovedMetabolismL3,
                Tech::Fervor,
                Tech::Empowerment,
            ],
            queue: 5,
        }),
        ..StructureDef::NONE
    }),
    hold: Some(HoldDef {
        // `> Recruit Staffing`.
        doors: Some(HoldsDef {
            entrance: SideLetter::B,
            exit: ExitRule::Side(SideLetter::C),
            capacity: 6,
            accepts: &[ObjectKind::Recruit],
        }),
        fire: None,
        on_destroyed: OnDestroyed::EvacuateFootprint,
    }),
    ..ObjectDef::NONE
};

/// The Temple's construction by Recruits (`StructureDef::site`).
pub(crate) const TEMPLE_SITE: SiteDef = SiteDef {
    // `factions/cults/units/recruit.md > Constructs`: paid once as the order is given (`factions/cults/economy.md >
    // Build Command`).
    price: SitePrice::Crystals(200),
    frames: secs(40.0),
    // `factions/cults/economy.md > Cults Building Mechanics`: a Cults building under construction can be attacked like
    // the finished structure, and its sites start at 10% of their maximum HP (`core/entities.md > ConstructionHP
    // Rule`).
    start_hp: 0.1,
    builder_goes: BuilderGoes::Outside,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::cults::tests::assert_structure;

    /// 3×3, ABAC, MaxHP 450, PointArmor 1, FullArmor 9 (the building armour rule's n = 1), SightRange 4, Groupable,
    /// behind an Altar. Six Recruits staff it, walking in at B and out of C; it researches the six technologies of
    /// its table, five of them queued at most, and trains no unit. Recruits build it from outside for 200
    /// Space Crystals in 640 frames with one of them, from 10% HP.
    #[test]
    fn the_temple_follows_the_design() {
        let structure = assert_structure(
            ObjectKind::Temple,
            (3, 3),
            SymmetryType::ABAC,
            450.0,
            (1.0, 9.0),
            4.0,
            true,
        );
        assert_eq!(ObjectKind::Temple.def().name, "Temple");
        assert_eq!(structure.requires, [ObjectKind::Altar], "TechPrerequisite: an Altar");
        assert_eq!(structure.drop_off, None);
        let holds = TEMPLE.doors().expect("Recruits staff it");
        assert_eq!(
            (holds.entrance, holds.exit, holds.capacity, holds.accepts),
            (
                SideLetter::B,
                ExitRule::Side(SideLetter::C),
                6,
                &[ObjectKind::Recruit][..]
            )
        );
        let research = structure.research.expect("it researches");
        let table = [
            Tech::EnhancedConstitutionL1,
            Tech::EnhancedConstitutionL2,
            Tech::ImprovedMetabolismL1,
            Tech::ImprovedMetabolismL2,
            Tech::EnhancedConstitutionL3,
            Tech::ImprovedMetabolismL3,
            Tech::Fervor,
            Tech::Empowerment,
        ];
        assert_eq!((research.techs, research.queue), (&table[..], 5));
        let production = structure.production.expect("on its queue");
        assert!(production.recipes.is_empty() && production.augment.is_empty() && production.recruitment.is_none());
        assert_eq!(production.exits, ExitRule::Side(SideLetter::C));
        let site = structure.site.expect("Recruits build it");
        assert_eq!(
            (site.price, site.frames, site.start_hp, site.builder_goes),
            (SitePrice::Crystals(200), 1280, 0.1, BuilderGoes::Outside)
        );
    }
}
