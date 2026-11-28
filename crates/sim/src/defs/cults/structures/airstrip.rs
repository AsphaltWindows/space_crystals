//! The Airstrip — `factions/cults/structures/airstrip.md`.

use crate::defs::structures::{
    BuilderGoes, ExitRule, HoldsDef, ProductionDef, Recipe, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::sides::SideLetter;

/// `factions/cults/structures/airstrip.md`: a Tier 3 major building of the Tech/Weaponry branch, a makeshift runway
/// where Recruits are turned into aircraft. Its numbers, its site and its pool, and its production: the Sparrow,
/// trained of a pooled Recruit as at the Armory, which takes off from the Airstrip along its runway
/// (`ExitRule::Runway`). Its numbers are the design's "Placeholder stats". The Pilgrim, an Advanced aircraft
/// (`factions/cults/structures/airstrip.md > Production`), is the second recipe; the airship/zeppelin is not here.
pub(crate) const AIRSTRIP: ObjectDef = ObjectDef {
    kind: ObjectKind::Airstrip,
    name: "Airstrip",
    faction: Some(Faction::Cults), // Faction - TheCults
    category: Category::Structure,
    // Size 2x4 (a runway): 2 tall and 4 wide in the default orientation, so that its short sides, B and C, are the left
    // and right ones, as the Armory's 2x3 has them.
    footprint: Footprint::Tiles { w: 4, h: 2 },
    selectable: true, // `core/entities.md > Object Type > Selectable - true`
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    // Not groupable: Cults production buildings aren't.
    groupable: false,
    sight_range: 4.0,    // SightRange 4 grid units
    max_hp: Some(400.0), // MaxHP 400
    armor: Armor {
        point: 1.0, // PointArmor 1
        full: 8.0,  // FullArmor 8
    },
    needs_flat_ground: true, // `core/map.md > Elevation > Structures only on flat terrain`
    structure: Some(StructureDef {
        // SymmetryType ABAC with the short sides B and C: A on top and bottom, B on the right, C on the left.
        symmetry: SymmetryType::ABAC,
        // The Cults have neither Power nor a build area (`factions/cults/economy.md > Cults Building Mechanics`).
        build_radius_extension: 0,
        power: 0,
        // `> Production`: it works like the Armory: Recruits enter an internal pool, orders are serial and queueable
        // and
        // reserve the aircraft's number of Recruits, which are consumed on completion. A finished aircraft is placed
        // directly
        // on the runway and takes off along it toward C (the exception to exit-opposite-entrance): over its B end, the
        // end
        // the Recruits walk in at, toward C (`ExitRule::Runway`). Of the Recruits inside (`sim/producers/pool.rs`), so
        // it
        // recruits nothing; its queue is bounded by its capacity.
        production: Some(ProductionDef {
            // `> Production`: one Pilgrim on a runway at a time (`systems/mechanics/aircraft_landing.md > Runway`).
            exits: ExitRule::Runway {
                from: SideLetter::B,
                toward: SideLetter::C,
                occupancy: 1,
            },
            recipes: &[
                // The Sparrow, the one aircraft it builds without a Scrap Hangar: 1 Recruit, the Sparrow's Unit Control
                // cost
                // (`QueueEntry::units_reserved`). It has no TechPrerequisite of its own
                // (`factions/cults/units/sparrow.md`).
                Recipe {
                    kind: ObjectKind::Sparrow,
                    cost: 75,
                    frames: 320,
                    requires: &[],
                    supplies: 0,
                },
                // `factions/cults/units/pilgrim.md > Produced at`, `> Placeholder stats`: behind a Scrap Hangar. The
                // pool's count is
                // its Unit Control cost, 2, one per Recruit (`QueueEntry::units_reserved`).
                Recipe {
                    kind: ObjectKind::Pilgrim,
                    cost: 300,
                    frames: 960,
                    requires: &[ObjectKind::ScrapHangar],
                    supplies: 0,
                },
            ],
            recruitment: None,
            augment: &[],
            default_rally: None,
        }),
        site: Some(AIRSTRIP_SITE),
        requires: &[ObjectKind::ChopShop], // TechPrerequisite - player owns at least one Chop Shop
        // EntranceSide B (Recruits walk in); InternalRecruitCapacity counts reserved Recruits, so it bounds the orders
        // queued: the pool buildings' rule; and `systems/controls/commands.md > Enter`: Recruits only. Its aircraft
        // take off
        // along the runway toward C (`production`). **Placeholder (not in the design: where its ejected and released
        // Recruits
        // come out)**: the exit doorway of side C, the end its aircraft take off toward, opposite its entrance as every
        // pool
        // building's exit is (`factions/cults/structures/README.md > Choosing Recruits, Release and Eject All`).
        holds: Some(HoldsDef {
            entrance: SideLetter::B,
            exit: ExitRule::Side(SideLetter::C),
            capacity: 10,
            accepts: &[ObjectKind::Recruit],
        }),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Airstrip's construction by Recruits (`StructureDef::site`).
pub(crate) const AIRSTRIP_SITE: SiteDef = SiteDef {
    // `factions/cults/units/recruit.md > Constructs`: paid once as the order is given (`factions/cults/economy.md >
    // Build Command`).
    price: SitePrice::Crystals(250),
    frames: 640,
    // `factions/cults/economy.md > Cults Building Mechanics`: a Cults building under construction is vulnerable to
    // attack, same as the structure itself; its sites start at 10% of their maximum HP (`core/entities.md >
    // ConstructionHP Rule`).
    start_hp: 0.1,
    builder_goes: BuilderGoes::Outside,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::cults::tests::assert_structure;

    /// 2 tall and 4 wide (a runway), ABAC, MaxHP 400, PointArmor 1, FullArmor 8 (the building armour rule's n = 1),
    /// SightRange 4, not Groupable, behind a Chop Shop. Its pool: Recruits walk in at side B, 10
    /// of
    /// them, reserved ones counted, and come out of side C (placeholder). It trains the Sparrow of one Recruit for 75
    /// Space Crystals in 320 frames, which takes off along its runway from B toward C. Recruits build it from outside
    /// for 250 Space Crystals in 640 frames with one of them, from 10% HP.
    #[test]
    fn the_airstrip_follows_the_design() {
        let structure = assert_structure(
            ObjectKind::Airstrip,
            (4, 2),
            SymmetryType::ABAC,
            400.0,
            (1.0, 8.0),
            4.0,
            false,
        );
        assert_eq!(ObjectKind::Airstrip.def().name, "Airstrip");
        assert_eq!(
            structure.requires,
            [ObjectKind::ChopShop],
            "TechPrerequisite: a Chop Shop"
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
                    frames: 320,
                    requires: &[],
                    supplies: 0,
                },
                Recipe {
                    kind: ObjectKind::Pilgrim,
                    cost: 300,
                    frames: 960,
                    requires: &[ObjectKind::ScrapHangar],
                    supplies: 0,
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
        let holds = structure.holds.expect("its pool");
        assert_eq!(
            (holds.entrance, holds.exit),
            (SideLetter::B, ExitRule::Side(SideLetter::C))
        );
        assert_eq!((holds.capacity, holds.accepts), (10, &[ObjectKind::Recruit][..]));
        let site = structure.site.expect("Recruits build it");
        assert_eq!(
            (site.price, site.frames, site.start_hp, site.builder_goes),
            (SitePrice::Crystals(250), 640, 0.1, BuilderGoes::Outside)
        );
    }
}
