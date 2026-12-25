//! The Airstrip — `factions/cults/structures/airstrip.md`.

use crate::defs::structures::{
    BuilderGoes, ExitRule, HoldsDef, ProductionDef, Recipe, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, HoldDef, ObjectDef, ObjectKind, OnDestroyed};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/cults/structures/airstrip.md`: its numbers, site and pool, and its production, the Sparrow and the
/// Pilgrim, which take off along its runway (`ExitRule::Runway`).
pub(crate) const AIRSTRIP: ObjectDef = ObjectDef {
    kind: ObjectKind::Airstrip,
    name: "Airstrip",
    faction: Some(Faction::Cults),
    category: Category::Structure,
    // Size 2x4 (a runway): 2 tall and 4 wide in the default orientation, so that its short sides, B and C, are the left
    // and right ones, as the Armory's 2x3 has them.
    footprint: Footprint::Tiles { w: 4, h: 2 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not groupable: Cults production buildings aren't.
    groupable: false,
    sight_range: 4.0,
    max_hp: Some(400.0),
    armor: Armor { point: 1.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::ABAC,
        // The Cults have neither Power nor a build area (`factions/cults/economy.md > Cults Building Mechanics`).
        build_radius_extension: 0,
        power: 0,
        // `> Production`: works like the Armory, of the Recruits inside (`sim/producers/pool.rs`). The aircraft takes
        // off along the runway (`ExitRule::Runway`) instead of out of the opposite side.
        production: Some(ProductionDef {
            // `systems/mechanics/aircraft_landing.md > Runway`.
            exits: ExitRule::Runway {
                from: SideLetter::B,
                toward: SideLetter::C,
                occupancy: 1,
            },
            recipes: &[
                // The Sparrow, the one aircraft it builds without a Scrap Hangar: 1 Recruit, the Sparrow's Unit Control
                // cost (`QueueEntry::units_reserved`). It has no TechPrerequisite of its own
                // (`factions/cults/units/sparrow.md`).
                Recipe {
                    kind: ObjectKind::Sparrow,
                    cost: 75,
                    frames: secs(20.0),
                    requires: &[],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                // `factions/cults/units/pilgrim.md > Produced at`, `> Placeholder stats`: behind a Scrap Hangar. The
                // pool's count is its Unit Control cost, 2, one per Recruit (`QueueEntry::units_reserved`).
                Recipe {
                    kind: ObjectKind::Pilgrim,
                    cost: 300,
                    frames: secs(60.0),
                    requires: &[ObjectKind::ScrapHangar],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
            ],
            recruitment: None,
            augment: &[],
            default_rally: None,
            rally_aboard: false,
        }),
        site: Some(AIRSTRIP_SITE),
        requires: &[ObjectKind::Junkyard],
        ..StructureDef::NONE
    }),
    hold: Some(HoldDef {
        // EntranceSide B (Recruits walk in); InternalRecruitCapacity counts reserved Recruits, so it bounds the
        // orders queued: the pool buildings' rule; and `systems/controls/commands.md > Enter`: Recruits only. Its
        // aircraft take off along the runway toward C (`production`). **Placeholder (not in the design: where its
        // ejected and released Recruits come out)**: the exit doorway of side C, the end its aircraft take off
        // toward, opposite its entrance as every pool building's exit is (`factions/cults/structures/README.md >
        // Choosing Recruits, Release and Eject All`).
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

/// The Airstrip's construction by Recruits (`StructureDef::site`).
pub(crate) const AIRSTRIP_SITE: SiteDef = SiteDef {
    // `factions/cults/units/recruit.md > Constructs`: paid once as the order is given (`factions/cults/economy.md >
    // Build Command`).
    price: SitePrice::Crystals(250),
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

    /// 2 tall and 4 wide (a runway), ABAC, MaxHP 400, PointArmor 1,
    /// SightRange 4, not Groupable, behind a Junkyard. Its pool: Recruits walk in at side B, 10
    /// of
    /// them, reserved ones counted, and come out of side C (placeholder). It trains the Sparrow of one Recruit for 75
    /// Space Crystals in 320 frames, which takes off along its runway from B toward C. Recruits build it from outside
    /// for 250 Space Crystals in 640 frames with one of them, from 10% HP.
    #[test]
    fn the_airstrip_follows_the_design() {
        let structure = assert_structure(ObjectKind::Airstrip, (4, 2), SymmetryType::ABAC, 400.0, 1.0, 4.0, false);
        assert_eq!(ObjectKind::Airstrip.def().name, "Airstrip");
        assert_eq!(
            structure.requires,
            [ObjectKind::Junkyard],
            "TechPrerequisite: a Junkyard"
        );
        assert_eq!(structure.drop_off, None);
        let production = structure.production.expect("it trains aircraft");
        assert_eq!(
            production.exits,
            ExitRule::Runway {
                from: SideLetter::B,
                toward: SideLetter::C,
                occupancy: 1,
            }
        );
        assert_eq!(
            production.recipes,
            [
                Recipe {
                    kind: ObjectKind::Sparrow,
                    cost: 75,
                    frames: 640,
                    requires: &[],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
                Recipe {
                    kind: ObjectKind::Pilgrim,
                    cost: 300,
                    frames: 1920,
                    requires: &[ObjectKind::ScrapHangar],
                    supplies: 0,
                    flux: 0,
                    alloys: 0,
                    essence: 0,
                },
            ]
        );
        assert_eq!((production.recruitment, production.augment), (None, &[][..]));
        assert_eq!(
            ObjectKind::Sparrow
                .def()
                .unit
                .as_ref()
                .and_then(|u| u.unit_control_cost),
            Some(1),
            "1 Recruit"
        );
        assert_eq!(
            ObjectKind::Pilgrim
                .def()
                .unit
                .as_ref()
                .and_then(|u| u.unit_control_cost),
            Some(2),
            "2 Recruits"
        );
        let holds = AIRSTRIP.doors().expect("its pool");
        assert_eq!(
            (holds.entrance, holds.exit),
            (SideLetter::B, ExitRule::Side(SideLetter::C))
        );
        assert_eq!((holds.capacity, holds.accepts), (10, &[ObjectKind::Recruit][..]));
        let site = structure.site.expect("Recruits build it");
        assert_eq!(
            (site.price, site.frames, site.start_hp, site.builder_goes),
            (SitePrice::Crystals(250), 1280, 0.1, BuilderGoes::Outside)
        );
    }
}
