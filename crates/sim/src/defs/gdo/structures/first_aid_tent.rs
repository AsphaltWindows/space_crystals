//! The First Aid Tent (`factions/gdo/structures/first_aid_tent.md`). No Field Engineer sets one up, and it heals
//! nobody yet, as no game has one: its site and its Field Engineer entry ([`RECIPE`], held) are still to come.

use crate::defs::structures::{HealDef, HealRate, HealWho, Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;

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
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `> Placeholder stats`: the First Aid Tent, built by a Field Engineer. Held (`crate::defs::PLANNED_RECIPES`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::FirstAidTent,
    cost: 75,
    frames: 240,
    requires: &[],
    supplies: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block; it extends no build area and has no site yet; its Field Engineer entry, 75 Space
    /// Crystals and 240 frames, is held.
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
        assert!(structure.site.is_none() && structure.abilities.is_none());
        assert_eq!(RECIPE, super::super::held(ObjectKind::FirstAidTent, 75, 240));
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
