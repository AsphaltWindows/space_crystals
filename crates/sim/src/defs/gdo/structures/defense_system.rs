//! The Defense System — `factions/gdo/structures/defense_system.md`: the GDO's main defense-related structure, which
//! constructs defensive structure(s). Its numbers are the design's "Placeholder stats". Its Deployment Center entry
//! ([`RECIPE`]) is live, and its Missile Turret: it constructs one at a time, as a constructor does
//! (`crate::construction`), with one slot, Q, no build menu (`super::missile_turret::RECIPE`), each placed in the GDO
//! build area.

use super::missile_turret;
use crate::defs::structures::{Recipe, StructureDef, SymmetryType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::player::Faction;
use crate::units::secs;

/// `factions/gdo/structures/defense_system.md`: its placeholder stats.
pub(crate) const DEFENSE_SYSTEM: ObjectDef = ObjectDef {
    kind: ObjectKind::DefenseSystem,
    name: "Defense System",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 4.0,
    max_hp: Some(350.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::reinforced(),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 2,
        power: -20,
        // Counted by `crate::tech`, wherever the buildings are constructed.
        requires: &[ObjectKind::RadarStation, ObjectKind::Arsenal],
        // `## Constructs`.
        constructs: &[missile_turret::RECIPE],
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/deployment_center.md > Constructs`: the Defense System, behind a Radar Station and an
/// Arsenal (its own TechPrerequisite). In the Deployment Center's `constructs`.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::DefenseSystem,
    cost: 150,
    frames: secs(20.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, and its TechPrerequisite: a Radar Station and an Arsenal. It constructs the
    /// Missile Turret, and nothing else, as a constructor (no producer); its Deployment Center entry, 150 Space
    /// Crystals and 320 frames, is live.
    #[test]
    fn the_defense_system_follows_the_design() {
        let structure = super::super::assert_stat_block(
            ObjectKind::DefenseSystem,
            (2, 2),
            SymmetryType::AAAA,
            350.0,
            1.0,
            4.0,
            true,
            2,
            -20,
        );
        assert_eq!(structure.requires, [ObjectKind::RadarStation, ObjectKind::Arsenal]);
        assert_eq!(structure.constructs, [missile_turret::RECIPE]);
        assert!(structure.production.is_none());
        assert_eq!(RECIPE, super::super::held(ObjectKind::DefenseSystem, 150, 640));
        let dc = ObjectKind::DeploymentCenter.def().structure.as_ref().unwrap();
        assert!(dc.constructs.contains(&RECIPE));
    }
}
