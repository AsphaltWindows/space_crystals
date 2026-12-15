//! The Bunker (`factions/gdo/structures/bunker.md`): a Field Engineer builds it from inside its site ([`BUNKER_SITE`]),
//! and GDO infantry garrison it and fire their own weapons out of it (`ObjectDef::hold`, `combat::occupants`).

use crate::defs::structures::{
    BuilderGoes, ExitRule, HoldsDef, OccupantFire, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, HoldDef, ObjectDef, ObjectKind, OnDestroyed};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/gdo/structures/bunker.md`: its placeholder stats.
pub(crate) const BUNKER: ObjectDef = ObjectDef {
    kind: ObjectKind::Bunker,
    name: "Bunker",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(500.0),
    armor: Armor { point: 2.0, full: 8.0 },
    armor_upgrade: super::reinforced(2, 2),
    // Any Buildable terrain: a building's, on flat ground (`core/map.md > Elevation > Structures only on flat
    // terrain`).
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAB,
        build_radius_extension: 0,
        power: 0,
        requires: &[],
        site: Some(BUNKER_SITE),
        // Its occupants fire, not the building (`> Garrison`).
        attack: None,
        ..StructureDef::NONE
    }),
    // `> Garrison`.
    hold: Some(HoldDef {
        doors: Some(HoldsDef {
            // `core/entities.md > Entrance and exit (production and research buildings)`, `holding::entry_path`.
            entrance: SideLetter::B,
            exit: ExitRule::AtOnce(SideLetter::B),
            capacity: 4,
            // Every GDO infantry type, the Peacekeeper's two among them (`factions/gdo/units/peacekeeper.md > Two unit
            // types`).
            accepts: &[
                ObjectKind::Peacekeeper,
                ObjectKind::PeacekeeperShielded,
                ObjectKind::Rocketman,
                ObjectKind::DroneOperator,
                ObjectKind::FieldEngineer,
            ],
        }),
        fire: Some(OccupantFire {
            stand_in: &[],
            // `> Range bonus`: every occupant gets the same one.
            bonuses: &[],
            other_bonus_gu: 1.0,
        }),
        on_destroyed: OnDestroyed::EvacuateFootprint,
    }),
    ..ObjectDef::NONE
};

/// `> Placeholder stats`: the Bunker's construction by a Field Engineer inside its site (`StructureDef::site`;
/// `factions/gdo/units/field_engineer.md > Building`).
pub(crate) const BUNKER_SITE: SiteDef = SiteDef {
    // Paid as the order is given (`factions/gdo/units/field_engineer.md > Building`).
    price: SitePrice::Crystals(100),
    frames: secs(20.0),
    // `core/entities.md > ConstructionHP Rule`.
    start_hp: 0.1,
    builder_goes: BuilderGoes::ThroughDoor,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, its one door on B; it extends no build area. Its site: 100 Space Crystals, 320
    /// frames, from 10% HP, its Engineer out through the door. Its garrison: 4 GDO infantry, through B and out at
    /// once, firing their own weapons with no bonus, evacuated into the footprint.
    #[test]
    fn the_bunker_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::Bunker,
            (2, 2),
            SymmetryType::AAAB,
            500.0,
            (2.0, 8.0),
            6.0,
            true,
            0,
            0,
        );
        let site = structure.site.unwrap();
        assert_eq!(
            (site.price, site.frames, site.start_hp, site.builder_goes),
            (SitePrice::Crystals(100), 320, 0.1, BuilderGoes::ThroughDoor)
        );
        let hold = BUNKER.hold.unwrap();
        let doors = hold.doors.unwrap();
        assert_eq!(
            (doors.entrance, doors.exit, doors.capacity),
            (SideLetter::B, ExitRule::AtOnce(SideLetter::B), 4)
        );
        let mut gdo_infantry: Vec<ObjectKind> = (crate::defs::ObjectKind::ALL.iter().copied())
            .filter(|kind| kind.def().faction == Some(Faction::Gdo))
            .filter(|kind| kind.def().unit.as_ref().is_some_and(|unit| unit.base.is_infantry()))
            .collect();
        gdo_infantry.sort();
        let mut accepts = doors.accepts.to_vec();
        accepts.sort();
        assert_eq!(accepts, gdo_infantry);
        let fire = hold.fire.unwrap();
        assert!(fire.stand_in.is_empty() && fire.bonuses.is_empty() && fire.other_bonus_gu == 1.0);
        assert_eq!(hold.on_destroyed, OnDestroyed::EvacuateFootprint);
    }
}
