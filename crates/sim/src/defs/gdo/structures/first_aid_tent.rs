//! The First Aid Tent (`factions/gdo/structures/first_aid_tent.md`): a Field Engineer sets it up from inside its site
//! ([`FIRST_AID_TENT_SITE`]), and once complete it heals the infantry round it (`crate::hp_restoration`).

use crate::defs::structures::{
    BuilderGoes, HealDef, HealRate, HealWho, SiteDef, SitePrice, StructureDef, SymmetryType,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::units::secs;

/// `factions/gdo/structures/first_aid_tent.md`: its placeholder stats.
pub(crate) const FIRST_AID_TENT: ObjectDef = ObjectDef {
    kind: ObjectKind::FirstAidTent,
    name: "First Aid Tent",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(200.0),
    armor: Armor { point: 1.0, full: 4.0 },
    armor_upgrade: super::reinforced(2, 2),
    // Any Buildable terrain, like the Bunker: a building's, on flat ground (`core/map.md > Elevation > Structures only
    // on flat terrain`).
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        requires: &[],
        // `> Healing`, `> Placeholder stats`.
        heals: Some(HealDef {
            who: HealWho::OwnAndAlliedInfantry,
            radius: 3.0,
            rate: HealRate::PerSecond(2.0),
            docked: false,
        }),
        site: Some(FIRST_AID_TENT_SITE),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `> Placeholder stats`: the Tent's construction by a Field Engineer inside its site (`StructureDef::site`;
/// `factions/gdo/units/field_engineer.md > Building`).
pub(crate) const FIRST_AID_TENT_SITE: SiteDef = SiteDef {
    // Paid as the order is given (`factions/gdo/units/field_engineer.md > Building`).
    price: SitePrice::Crystals(75),
    frames: secs(15.0),
    // `core/entities.md > ConstructionHP Rule`.
    start_hp: 0.1,
    builder_goes: BuilderGoes::AtEdge,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block; it extends no build area. Its site: 75 Space Crystals, 240 frames, from 10% HP, its
    /// Engineer out at the edge.
    #[test]
    fn the_first_aid_tent_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::FirstAidTent,
            (2, 2),
            SymmetryType::AAAA,
            200.0,
            (1.0, 4.0),
            4.0,
            true,
            0,
            0,
        );
        assert!(structure.abilities.is_none());
        let site = structure.site.unwrap();
        assert_eq!(
            (site.price, site.frames, site.start_hp, site.builder_goes),
            (SitePrice::Crystals(75), 240, 0.1, BuilderGoes::AtEdge)
        );
    }

    fn heals(structure: &mut StructureDef) -> &mut HealDef {
        structure.heals.as_mut().unwrap()
    }

    /// The ruleset's checklist (`Ruleset::structural_diff`): the Healing area's radius and rate a second apply live;
    /// who it heals, whether it is docked, the kind of its rate and whether it has one are structure.
    #[test]
    fn the_healing_area_s_numbers_apply_live_and_the_rest_is_structure() {
        use crate::ruleset::Ruleset;
        let builtin = Ruleset::builtin();
        let changed = |change: &dyn Fn(&mut StructureDef)| {
            let mut rules = Ruleset::builtin();
            change(rules.defs.get_mut(ObjectKind::FirstAidTent).structure.as_mut().unwrap());
            builtin.structural_diff(&rules).is_some()
        };
        assert!(!changed(&|s| heals(s).radius = 4.0));
        assert!(!changed(&|s| heals(s).rate = HealRate::PerSecond(3.0)));
        assert!(changed(&|s| heals(s).who = HealWho::AttachedAircraft));
        assert!(changed(&|s| heals(s).docked = true));
        assert!(changed(&|s| heals(s).rate = HealRate::Repairers));
        assert!(changed(&|s| s.heals = None));
    }
}
