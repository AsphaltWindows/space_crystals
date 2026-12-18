//! The Scrap Hangar — `factions/cults/structures/scrap_hangar.md`.

use crate::defs::structures::{
    BuilderGoes, ExitRule, HoldsDef, ProductionDef, ResearchDef, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, HoldDef, ObjectDef, ObjectKind, OnDestroyed, Tech};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/cults/structures/scrap_hangar.md`: Recruits build it from outside ([`SCRAP_HANGAR_SITE`]), once their
/// player owns an Airstrip. It researches as the Temple does (`defs::cults::structures::temple`): its research (`>
/// Research`, `StructureDef::research`) runs on its queue (`production`), staffed by the Recruits it holds (`holds`;
/// `sim/producers/research.rs`).
pub(crate) const SCRAP_HANGAR: ObjectDef = ObjectDef {
    kind: ObjectKind::ScrapHangar,
    name: "Scrap Hangar",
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
        site: Some(SCRAP_HANGAR_SITE),
        requires: &[ObjectKind::Airstrip],
        // `> Research`: Second Chance, then Reliable Frames, as its panel has them (`> Panel`).
        research: Some(ResearchDef {
            techs: &[Tech::SecondChance, Tech::ReliableFrames],
            queue: 5,
        }),
        ..StructureDef::NONE
    }),
    hold: Some(HoldDef {
        // `> Placeholder stats`: Recruit staffing.
        doors: Some(HoldsDef {
            entrance: SideLetter::B,
            exit: ExitRule::Side(SideLetter::C),
            capacity: 4,
            accepts: &[ObjectKind::Recruit],
        }),
        fire: None,
        on_destroyed: OnDestroyed::EvacuateFootprint,
    }),
    ..ObjectDef::NONE
};

/// The Scrap Hangar's construction by Recruits (`StructureDef::site`).
pub(crate) const SCRAP_HANGAR_SITE: SiteDef = SiteDef {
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
    /// behind an Airstrip; 4 Recruits enter it by B and leave by C, it researches Second Chance and Reliable Frames on
    /// a queue of 5, evacuates its footprint when destroyed, and drops nothing off. Recruits build it from outside for
    /// 200 Space Crystals in 640 frames with one of them, from 10% HP.
    #[test]
    fn the_scrap_hangar_follows_the_design() {
        let structure = assert_structure(
            ObjectKind::ScrapHangar,
            (3, 3),
            SymmetryType::ABAC,
            450.0,
            (1.0, 9.0),
            4.0,
            true,
        );
        assert_eq!(ObjectKind::ScrapHangar.def().name, "Scrap Hangar");
        assert_eq!(
            structure.requires,
            [ObjectKind::Airstrip],
            "TechPrerequisite: an Airstrip"
        );
        assert_eq!(structure.drop_off, None);
        let holds = SCRAP_HANGAR.doors().expect("Recruits staff it");
        assert_eq!(
            (holds.entrance, holds.exit, holds.capacity, holds.accepts),
            (
                SideLetter::B,
                ExitRule::Side(SideLetter::C),
                4,
                &[ObjectKind::Recruit][..]
            )
        );
        assert_eq!(
            SCRAP_HANGAR.hold.map(|hold| hold.on_destroyed),
            Some(OnDestroyed::EvacuateFootprint)
        );
        let research = structure.research.expect("it researches");
        assert_eq!(
            (research.techs, research.queue),
            (&[Tech::SecondChance, Tech::ReliableFrames][..], 5)
        );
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
