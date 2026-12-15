//! The Gunworks — `factions/cults/structures/gunworks.md`.

use crate::defs::structures::{
    BuilderGoes, ExitRule, HoldsDef, ProductionDef, ResearchDef, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, HoldDef, ObjectDef, ObjectKind, OnDestroyed, Tech};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/cults/structures/gunworks.md`: the Armory's Gunner recipe requires one
/// (`defs::cults::structures::armory`), as `crate::tech` counts it. Recruits build it from outside ([`GUNWORKS_SITE`]).
/// It researches as the Temple does (`defs::cults::structures::temple`): its research (`> Research`,
/// `StructureDef::research`) runs on its queue (`production`), staffed by the Recruits it holds (`holds`;
/// `sim/producers/research.rs`).
pub(crate) const GUNWORKS: ObjectDef = ObjectDef {
    kind: ObjectKind::Gunworks,
    name: "Gunworks",
    faction: Some(Faction::Cults),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(300.0),
    armor: Armor { point: 1.0, full: 4.0 },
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
        site: Some(GUNWORKS_SITE),
        requires: &[ObjectKind::Armory],
        // `> Research`: Gun Tuning's levels, then Long Barrels, as its panel has them (`> Panel`).
        research: Some(ResearchDef {
            techs: &[
                Tech::GunTuningL1,
                Tech::GunTuningL2,
                Tech::GunTuningL3,
                Tech::LongBarrels,
            ],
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

/// The Gunworks' construction by Recruits (`StructureDef::site`).
pub(crate) const GUNWORKS_SITE: SiteDef = SiteDef {
    // `factions/cults/units/recruit.md > Constructs`: paid once as the order is given (`factions/cults/economy.md >
    // Build Command`).
    price: SitePrice::Crystals(150),
    frames: secs(30.0),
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

    /// 2×2, ABAC, MaxHP 300, PointArmor 1, FullArmor 4 (the building armour rule's n = 1), SightRange 4, Groupable,
    /// behind an Armory. Four Recruits staff it, walking in at B and out of C; it researches Gun Tuning's three levels
    /// and Long Barrels, five of them queued at most, trains no unit and drops nothing off. Recruits build it from
    /// outside for 150 Space Crystals in 480 frames with one of them, from 10% HP.
    #[test]
    fn the_gunworks_follows_the_design() {
        let structure = assert_structure(
            ObjectKind::Gunworks,
            (2, 2),
            SymmetryType::ABAC,
            300.0,
            (1.0, 4.0),
            4.0,
            true,
        );
        assert_eq!(ObjectKind::Gunworks.def().name, "Gunworks");
        assert_eq!(structure.requires, [ObjectKind::Armory], "TechPrerequisite: an Armory");
        assert_eq!(structure.drop_off, None);
        let holds = GUNWORKS.doors().expect("Recruits staff it");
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
            GUNWORKS.hold.map(|hold| hold.on_destroyed),
            Some(OnDestroyed::EvacuateFootprint)
        );
        let research = structure.research.expect("it researches");
        assert_eq!(
            (research.techs, research.queue),
            (
                &[
                    Tech::GunTuningL1,
                    Tech::GunTuningL2,
                    Tech::GunTuningL3,
                    Tech::LongBarrels
                ][..],
                5
            )
        );
        let production = structure.production.expect("on its queue");
        assert!(production.recipes.is_empty() && production.augment.is_empty() && production.recruitment.is_none());
        assert_eq!(production.exits, ExitRule::Side(SideLetter::C));
        let site = structure.site.expect("Recruits build it");
        assert_eq!(
            (site.price, site.frames, site.start_hp, site.builder_goes),
            (SitePrice::Crystals(150), 480, 0.1, BuilderGoes::Outside)
        );
    }
}
