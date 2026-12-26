//! The Junkyard — `factions/cults/structures/junkyard.md`.

use crate::defs::structures::{
    BuilderGoes, ExitRule, HoldsDef, ProductionDef, Recipe, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, HoldDef, ObjectDef, ObjectKind, OnDestroyed};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/cults/structures/junkyard.md`: trains Recruits into the Seeker, the Hand of Heaven and the Prayer-mobile,
/// in the panel's order, the Prayer-mobile once its player owns a Temple. Recruits build it
/// (`factions/cults/units/recruit.md > Constructs`) once their player owns an Armory. One pool path serves every such
/// building (`sim/producers/pool.rs`).
pub(crate) const JUNKYARD: ObjectDef = ObjectDef {
    kind: ObjectKind::Junkyard,
    name: "Junkyard",
    faction: Some(Faction::Cults),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 3, h: 3 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not groupable: Cults production buildings aren't.
    groupable: false,
    sight_range: 4.0,
    max_hp: Some(450.0),
    armor: Armor { point: 1.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::ABAC,
        // The Cults have neither Power nor a build area (`factions/cults/economy.md > Cults Building Mechanics`).
        build_radius_extension: 0,
        power: 0,
        // `> Production` (`factions/cults/structures/armory.md > Training`): of the Recruits inside
        // (`sim/producers/pool.rs`), so it recruits nothing.
        production: Some(ProductionDef {
            exits: ExitRule::Side(SideLetter::C),
            recipes: &[
                Recipe {
                    kind: ObjectKind::Seeker,
                    cost: 100,
                    frames: secs(5.0),
                    requires: &[],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                // The Hand of Heaven: its 3 Recruits are its Unit Control cost, as the Seeker's are
                // (`factions/cults/units/hand_of_heaven.md > Produced at`), with no TechPrerequisite of its own.
                Recipe {
                    kind: ObjectKind::HandOfHeaven,
                    cost: 150,
                    frames: secs(10.0),
                    requires: &[],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                // `factions/cults/units/prayer_mobile.md > Placeholder stats`: its 2 Recruits are its Unit Control
                // cost, its TechPrerequisite its own: the player owns at least one Temple (`core/tech_and_research.md >
                // Unit Prerequisites`).
                Recipe {
                    kind: ObjectKind::PrayerMobile,
                    cost: 125,
                    frames: secs(5.0),
                    requires: &[ObjectKind::Temple],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                // `factions/cults/units/bastion.md > Produced at`, `> TechPrerequisite`: its Recruit is its Unit
                // Control cost, its TechPrerequisite a Grease Pit (`core/tech_and_research.md > Unit
                // Prerequisites`).
                Recipe {
                    kind: ObjectKind::Bastion,
                    cost: 400,
                    frames: secs(15.0),
                    requires: &[ObjectKind::GreasePit],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
            ],
            recruitment: None,
            augment: &[],
            // `core/entities.md > Entrance and exit > Exit Doorway` point 7: the RallyPoint straight out from the
            // middle of the exit side keeps an idle vehicle from blocking the next one.
            default_rally: Some(3),
            rally_aboard: false,
        }),
        site: Some(JUNKYARD_SITE),
        requires: &[ObjectKind::Armory],
        ..StructureDef::NONE
    }),
    hold: Some(HoldDef {
        // EntranceSide B, ExitSide C, like the Armory; InternalRecruitCapacity counts reserved Recruits, so it bounds
        // the orders queued: the pool buildings' rule; Recruits enter and join an internal pool (`> Production`).
        doors: Some(HoldsDef {
            entrance: SideLetter::B,
            exit: ExitRule::Side(SideLetter::C),
            capacity: 10,
            accepts: &[ObjectKind::Recruit],
        }),
        fire: None,
        on_destroyed: OnDestroyed::EvacuateFootprint,
    }),
    ..ObjectDef::NONE
};

/// The Junkyard's construction by Recruits (`StructureDef::site`).
pub(crate) const JUNKYARD_SITE: SiteDef = SiteDef {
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

    /// 3×3, ABAC, MaxHP 450, PointArmor 1, SightRange 4, not Groupable,
    /// behind an Armory. Its pool: Recruits walk in at side B and come out of side C, 10 of them,
    /// reserved ones counted. It trains the Seeker of two Recruits for 100 Space Crystals in 160 frames, the
    /// Hand of Heaven of three for 150 in 960 and the Prayer-mobile of two for 125 in 160 once a Temple
    /// stands, and the Bastion of one for 400 in 480 once a Grease Pit stands, in that order, out of side C. Recruits
    /// build it from outside for 200 Space Crystals in 1280 frames with one of them, from 10% HP.
    #[test]
    fn the_junkyard_follows_the_design() {
        let structure = assert_structure(ObjectKind::Junkyard, (3, 3), SymmetryType::ABAC, 450.0, 1.0, 4.0, false);
        assert_eq!(ObjectKind::Junkyard.def().name, "Junkyard");
        assert_eq!(structure.requires, [ObjectKind::Armory], "TechPrerequisite: an Armory");
        assert_eq!(structure.drop_off, None);
        let production = structure.production.expect("it trains vehicles");
        assert_eq!(production.exits, ExitRule::Side(SideLetter::C));
        assert_eq!(
            production.recipes,
            [
                Recipe {
                    kind: ObjectKind::Seeker,
                    cost: 100,
                    frames: 160,
                    requires: &[],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                Recipe {
                    kind: ObjectKind::HandOfHeaven,
                    cost: 150,
                    frames: 320,
                    requires: &[],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                Recipe {
                    kind: ObjectKind::PrayerMobile,
                    cost: 125,
                    frames: 160,
                    requires: &[ObjectKind::Temple],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                Recipe {
                    kind: ObjectKind::Bastion,
                    cost: 400,
                    frames: 480,
                    requires: &[ObjectKind::GreasePit],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                }
            ]
        );
        assert_eq!((production.recruitment, production.augment), (None, &[][..]));
        let recruits = |kind: ObjectKind| kind.def().unit.as_ref().and_then(|u| u.unit_control_cost);
        assert_eq!(recruits(ObjectKind::Seeker), Some(2), "2 Recruits");
        assert_eq!(recruits(ObjectKind::HandOfHeaven), Some(3), "3 Recruits");
        assert_eq!(recruits(ObjectKind::PrayerMobile), Some(2), "2 Recruits");
        assert_eq!(recruits(ObjectKind::Bastion), Some(1), "1 Recruit");
        let holds = JUNKYARD.doors().expect("its pool");
        assert_eq!(
            (holds.entrance, holds.exit),
            (SideLetter::B, ExitRule::Side(SideLetter::C))
        );
        assert_eq!((holds.capacity, holds.accepts), (10, &[ObjectKind::Recruit][..]));
        let site = structure.site.expect("Recruits build it");
        assert_eq!(
            (site.price, site.frames, site.start_hp, site.builder_goes),
            (SitePrice::Crystals(200), 1280, 0.1, BuilderGoes::Outside)
        );
    }
}
