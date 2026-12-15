//! The Garrison — `factions/cults/structures/garrison.md`.

use crate::defs::structures::{
    BuilderGoes, ExitRule, HoldsDef, OccupantFire, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, HoldDef, ObjectDef, ObjectKind, OnDestroyed};
use crate::player::Faction;
use crate::sides::SideLetter;
use crate::units::secs;

/// `factions/cults/structures/garrison.md`: infantry enter it and fire from inside (`StructureDef::holds`,
/// `StructureDef::occupants_fire`, `combat::occupants`). Disciples and illusions are only sheltered.
pub(crate) const GARRISON: ObjectDef = ObjectDef {
    kind: ObjectKind::Garrison,
    name: "Garrison",
    faction: Some(Faction::Cults),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`), and when the Garrison
    // is destroyed, everyone inside comes out alive (`> Garrisoning`).
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(400.0),
    armor: Armor { point: 2.0, full: 8.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAB,
        // The Cults have neither Power nor a build area (`factions/cults/economy.md > Cults Building Mechanics`).
        build_radius_extension: 0,
        power: 0,
        site: Some(GARRISON_SITE),
        requires: &[ObjectKind::Armory],
        // Its occupants fire, not the building (`> Garrisoning`).
        attack: None,
        ..StructureDef::NONE
    }),
    hold: Some(HoldDef {
        doors: Some(HoldsDef {
            // `core/entities.md > Entrance and exit (production and research buildings)`, `holding::entry_path`.
            entrance: SideLetter::B,
            exit: ExitRule::AtOnce(SideLetter::B),
            capacity: 4,
            // `> Garrisoning > Who can enter`: Recruits, Militants, Gunners, Disciples, and Disciples' illusions, which
            // are Disciples (`crate::mirage`).
            accepts: &[
                ObjectKind::Recruit,
                ObjectKind::Militant,
                ObjectKind::Gunner,
                ObjectKind::Disciple,
            ],
        }),
        fire: Some(OccupantFire {
            // `> Garrisoning > Weapons`: a Recruit inside attacks with the Militant's AttackAttributes; a Disciple or
            // illusion inside doesn't attack; Militants and Gunners use their own AttackAttributes: the Disciple, which
            // has no weapon of its own, has no stand-in either.
            stand_in: &[(ObjectKind::Recruit, ObjectKind::Militant)],
            // `> Range bonus`: Militants and Gunners inside get a larger one than Recruits (which fire with the
            // Militant's attack); a Disciple has no attack to raise.
            bonuses: &[
                (ObjectKind::Militant, 2.0),
                (ObjectKind::Gunner, 2.0),
                (ObjectKind::Recruit, 1.0),
            ],
            other_bonus_gu: 0.0,
        }),
        on_destroyed: OnDestroyed::EvacuateFootprint,
    }),
    detection_radius: 5.0,
    ..ObjectDef::NONE
};

/// The Garrison's construction by Recruits (`StructureDef::site`).
pub(crate) const GARRISON_SITE: SiteDef = SiteDef {
    // `factions/cults/units/recruit.md > Constructs`: paid once as the order is given (`factions/cults/economy.md >
    // Build Command`).
    price: SitePrice::Crystals(150),
    frames: secs(25.0),
    // `factions/cults/economy.md > Cults Building Mechanics`: a Cults building under construction can be attacked like
    // the finished structure, and its sites start at 10% of their maximum HP (`core/entities.md > ConstructionHP
    // Rule`).
    // Its panel has a cancel while it is being built.
    start_hp: 0.1,
    builder_goes: BuilderGoes::Outside,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::cults::tests::assert_structure;

    #[test]
    fn the_garrison_follows_the_design() {
        assert_eq!(ObjectKind::Garrison.def().detection_radius, 5.0);
        let structure = assert_structure(
            ObjectKind::Garrison,
            (2, 2),
            SymmetryType::AAAB,
            400.0,
            (2.0, 8.0),
            6.0,
            true,
        );
        assert_eq!(ObjectKind::Garrison.def().name, "Garrison");
        assert_eq!(structure.requires, [ObjectKind::Armory], "TechPrerequisite: an Armory");
        assert_eq!(
            (structure.production, structure.drop_off, structure.attack),
            (None, None, None)
        );
        let holds = GARRISON.doors().expect("Infantry enter the Garrison");
        assert_eq!(
            (holds.entrance, holds.exit, holds.capacity),
            (SideLetter::B, ExitRule::AtOnce(SideLetter::B), 4),
            "one door, entrance and exit, on side B; GarrisonCapacity - 4 units"
        );
        let infantry = [
            ObjectKind::Recruit,
            ObjectKind::Militant,
            ObjectKind::Gunner,
            ObjectKind::Disciple,
        ];
        assert_eq!(holds.accepts, infantry);
        let fire = GARRISON.occupants_fire().expect("its occupants fire");
        let weapons = infantry.map(|kind| (fire.weapon_kind(kind), fire.range_bonus(kind)));
        assert_eq!(
            weapons,
            [
                (ObjectKind::Militant, 1.0),
                (ObjectKind::Militant, 2.0),
                (ObjectKind::Gunner, 2.0),
                (ObjectKind::Disciple, 0.0)
            ],
            "Recruits fire as Militants with +1, Militants and Gunners +2; Disciples don't fire"
        );
        assert_eq!(
            ObjectKind::Disciple.def().unit.as_ref().and_then(|unit| unit.attack),
            None,
            "a Disciple's own attack: none, so it doesn't fire from inside"
        );
        let site = structure.site.expect("Recruits build it");
        assert_eq!(
            (site.price, site.frames, site.start_hp, site.builder_goes),
            (SitePrice::Crystals(150), 400, 0.1, BuilderGoes::Outside)
        );
    }
}
