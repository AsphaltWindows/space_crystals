//! The Grease Pit — `factions/cults/structures/grease_pit.md`.

use crate::defs::structures::{
    BuilderGoes, ExitRule, HoldsDef, ProductionDef, ResearchDef, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, HoldDef, ObjectDef, ObjectKind, OnDestroyed, Tech};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/cults/structures/grease_pit.md`: Recruits build it from outside ([`GREASE_PIT_SITE`]), once their
/// player owns a Junkyard. It researches as the Temple does (`defs::cults::structures::temple`): its research (`>
/// Research`, `StructureDef::research`) runs on its queue (`production`), staffed by the Recruits it holds (`holds`;
/// `sim/producers/research.rs`).
pub(crate) const GREASE_PIT: ObjectDef = ObjectDef {
    kind: ObjectKind::GreasePit,
    name: "Grease Pit",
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
        site: Some(GREASE_PIT_SITE),
        requires: &[ObjectKind::Junkyard],
        // `> Research`: Welded Armor's levels, then Aircraft Plating's, then the one-offs, as its panel has them (`>
        // Panel`).
        research: Some(ResearchDef {
            techs: &[
                Tech::WeldedArmorL1,
                Tech::WeldedArmorL2,
                Tech::WeldedArmorL3,
                Tech::AircraftPlatingL1,
                Tech::AircraftPlatingL2,
                Tech::AircraftPlatingL3,
                Tech::BlightPayload,
                Tech::LastResort,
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

/// The Grease Pit's construction by Recruits (`StructureDef::site`).
pub(crate) const GREASE_PIT_SITE: SiteDef = SiteDef {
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
    /// behind a Junkyard; it holds no one, trains nothing and drops nothing off. Recruits build it from outside for 150
    /// Space Crystals in 480 frames with one of them, from 10% HP.
    #[test]
    fn the_grease_pit_follows_the_design() {
        let structure = assert_structure(
            ObjectKind::GreasePit,
            (2, 2),
            SymmetryType::ABAC,
            300.0,
            (1.0, 4.0),
            4.0,
            true,
        );
        assert_eq!(ObjectKind::GreasePit.def().name, "Grease Pit");
        assert_eq!(
            structure.requires,
            [ObjectKind::Junkyard],
            "TechPrerequisite: a Junkyard"
        );
        assert_eq!(structure.drop_off, None);
        let holds = GREASE_PIT.doors().expect("Recruits staff it");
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
            GREASE_PIT.hold.map(|hold| hold.on_destroyed),
            Some(OnDestroyed::EvacuateFootprint)
        );
        let research = structure.research.expect("it researches");
        assert_eq!(
            (research.techs, research.queue),
            (
                &[
                    Tech::WeldedArmorL1,
                    Tech::WeldedArmorL2,
                    Tech::WeldedArmorL3,
                    Tech::AircraftPlatingL1,
                    Tech::AircraftPlatingL2,
                    Tech::AircraftPlatingL3,
                    Tech::BlightPayload,
                    Tech::LastResort,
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
