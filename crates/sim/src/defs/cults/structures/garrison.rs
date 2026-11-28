//! The Garrison — `factions/cults/structures/garrison.md`.

use crate::defs::structures::{
    BuilderGoes, ExitRule, HoldsDef, OccupantFire, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::sides::SideLetter;

/// `factions/cults/structures/garrison.md`: the Cults' defensive structure. Infantry enter the Garrison and fire from
/// inside it; without units inside, it does not attack. Who may enter, through its one door (`StructureDef::holds`),
/// and how they fire from it (`StructureDef::occupants_fire`, `combat::occupants`). Disciples and illusions don't fire
/// from inside: they are only sheltered. Its numbers are the design's "Placeholder stats".
pub(crate) const GARRISON: ObjectDef = ObjectDef {
    kind: ObjectKind::Garrison,
    name: "Garrison",
    faction: Some(Faction::Cults), // Faction - TheCults
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 }, // Size 2x2
    selectable: true,                           // `core/entities.md > Object Type > Selectable - true`
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`), and when the Garrison
    // is
    // destroyed, everyone inside comes out alive (`> Garrisoning`).
    destructible: true,
    groupable: true,     // Groupable true
    sight_range: 6.0,    // SightRange 6 grid units
    max_hp: Some(400.0), // MaxHP 400
    armor: Armor {
        point: 2.0, // PointArmor 2
        full: 8.0,  // FullArmor 8 (building armor rule, n = 2: sturdier as a defense)
    },
    needs_flat_ground: true, // `core/map.md > Elevation > Structures only on flat terrain`
    structure: Some(StructureDef {
        // SymmetryType AAAB, the door on side B (one door, entrance and exit; side placeholder): A on top, right and
        // bottom,
        // B on the left in the default orientation.
        symmetry: SymmetryType::AAAB,
        // The Cults have neither Power nor a build area (`factions/cults/economy.md > Cults Building Mechanics`).
        build_radius_extension: 0,
        power: 0,
        site: Some(GARRISON_SITE),
        requires: &[ObjectKind::Armory], // TechPrerequisite - player owns at least one Armory
        // Its occupants fire, not the building (`> Garrisoning`).
        attack: None,
        holds: Some(HoldsDef {
            // The door on side B (one door, entrance and exit): units walk in at its middle, as at every entrance
            // (`core/entities.md > Entrance and exit (production and research buildings)`, `holding::entry_path`).
            entrance: SideLetter::B,
            // Units leave through the door; on Eject All they all come out at once, ignoring collision with each other
            // until
            // they are clear of the footprint.
            exit: ExitRule::AtOnce(SideLetter::B),
            capacity: 4, // GarrisonCapacity - 4 units
            // `> Garrisoning > Who can enter`: Recruits, Militants, Gunners, Disciples, and Disciples' illusions, which
            // are
            // Disciples (`crate::mirage`).
            accepts: &[
                ObjectKind::Recruit,
                ObjectKind::Militant,
                ObjectKind::Gunner,
                ObjectKind::Disciple,
            ],
        }),
        occupants_fire: Some(OccupantFire {
            // `> Garrisoning > Weapons`: a Recruit inside attacks with the Militant's AttackAttributes; a Disciple or
            // illusion
            // inside doesn't attack; Militants and Gunners use their own AttackAttributes: the Disciple, which has no
            // weapon of
            // its own, has no stand-in either.
            stand_in: &[(ObjectKind::Recruit, ObjectKind::Militant)],
            // `> Garrisoning > Range bonus`: Militants and Gunners inside get a range bonus on their attack.
            range_bonus_gu: 1.0,
            bonus_for: &[ObjectKind::Militant, ObjectKind::Gunner],
        }),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// The Garrison's construction by Recruits (`StructureDef::site`).
pub(crate) const GARRISON_SITE: SiteDef = SiteDef {
    // `factions/cults/units/recruit.md > Constructs`: paid once as the order is given (`factions/cults/economy.md >
    // Build Command`).
    price: SitePrice::Crystals(150),
    frames: 400,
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

    /// 2×2, AAAB, MaxHP 400, PointArmor 2, FullArmor 8 (the building armour rule's n = 2), SightRange 6, Groupable,
    /// behind an Armory, with no attack of its own. Recruits build it from outside for 150 Space Crystals in 400 frames
    /// with one of them, from 10% HP. It holds 4 Recruits, Militants, Gunners and Disciples, in and out at its one
    /// door, B, everyone out at once; Recruits inside fire the Militant's attack, Militants and Gunners their own with
    /// +1 grid unit of Range, and Disciples nothing: their own attack, none.
    #[test]
    fn the_garrison_follows_the_design() {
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
        let holds = structure.holds.expect("Infantry enter the Garrison");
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
        let fire = structure.occupants_fire.expect("its occupants fire");
        let weapons = infantry.map(|kind| (fire.weapon_kind(kind), fire.range_bonus(kind)));
        assert_eq!(
            weapons,
            [
                (ObjectKind::Militant, 0.0),
                (ObjectKind::Militant, 1.0),
                (ObjectKind::Gunner, 1.0),
                (ObjectKind::Disciple, 0.0)
            ],
            "Recruits fire as Militants, without the bonus; Disciples with their own attack (0450)"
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
