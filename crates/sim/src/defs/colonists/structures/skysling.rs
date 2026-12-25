//! The Skysling — `factions/colonists/structures/skysling.md`: the Colonists' anti-air defence. Its numbers are the
//! design's "Placeholder stats". Its salvo ([`SKYSLING_ATTACK`], `StructureDef::attack`) is a multi-hit attack
//! (`systems/mechanics/multi_hit_attacks.md`), fired with the Laser Turret's targeting (`crate::combat::structures`);
//! its Warp In entry is [`RECIPE`], held in the Beacon's list.

use crate::defs::structures::{Recipe, StructureDef, SymmetryType};
use crate::defs::units::{AttackAttrs, AttackType, TargetDomain, TargetType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ResearchLine, WeaponUpgrade};
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// `factions/colonists/structures/skysling.md > Placeholder stats`.
pub(crate) const SKYSLING: ObjectDef = ObjectDef {
    kind: ObjectKind::Skysling,
    name: "Skysling",
    faction: Some(Faction::Colonists),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(200.0),
    max_shields: Some(50.0),
    armor: Armor { point: 2.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        // `factions/colonists/structures/skysling.md > TechPrerequisite`: held by the Beacon's recipe
        // (`Recipe::requires`), as the Slinger's is by the Bio Portal's.
        requires: &[],
        attack: Some(SKYSLING_ATTACK),
        ..StructureDef::NONE
    }),
    detection_radius: 6.0,
    ..ObjectDef::NONE
};

/// `factions/colonists/economy.md > Warp In > Constructs List`, and `factions/colonists/structures/skysling.md >
/// TechPrerequisite`: an Exophysics Engine must stand.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Skysling,
    cost: 150,
    frames: secs(25.0),
    requires: &[ObjectKind::ExophysicsEngine],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

/// `factions/colonists/structures/skysling.md > AttackAttributes`: five homing missiles at one aircraft.
pub(crate) const SKYSLING_ATTACK: AttackAttrs = AttackAttrs {
    attack_type: AttackType::HeadDisjointed,
    target_domain: TargetDomain::Air,
    target_type: TargetType::SingleTarget,
    damage: 8.0,
    range: 7.0,
    projectile_speed: Some(per_sec(288.0)),
    aim_ticks: secs(0.125),
    firing_ticks: secs(0.625),
    cooldown_ticks: secs(0.125),
    reload_ticks: secs(1.125),
    hit_count: 5,
    hit_interval: secs(0.125) as u8,
    // `factions/colonists/structures/skysling.md`: Antimatter Generators
    // (`factions/colonists/structures/exophysics_engine.md > Research`).
    upgrade: Some(WeaponUpgrade {
        line: ResearchLine::AntimatterGenerators,
        per_level: 1.0,
    }),
    ..AttackAttrs::BASE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// `factions/colonists/structures/skysling.md > Placeholder stats`.
    #[test]
    fn the_skysling_follows_the_design() {
        assert_eq!(ObjectKind::Skysling.def().detection_radius, 6.0);
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::Skysling,
            (2, 2),
            SymmetryType::AAAA,
            200.0,
            50.0,
            2.0,
            7.0,
            true,
        );
        assert_eq!((structure.attack, structure.popup), (Some(SKYSLING_ATTACK), None));
        let a = SKYSLING_ATTACK;
        assert_eq!(
            (a.attack_type, a.target_domain, a.target_type),
            (AttackType::HeadDisjointed, TargetDomain::Air, TargetType::SingleTarget)
        );
        assert_eq!(
            (a.damage, a.range, a.projectile_speed, a.hit_count, a.hit_interval),
            (8.0, 7.0, Some(9.0), 5, 4)
        );
        assert_eq!(a.aim_ticks + a.firing_ticks + a.cooldown_ticks + a.reload_ticks, 64);
        assert_eq!(
            (RECIPE.cost, RECIPE.frames, RECIPE.requires),
            (150, 800, &[ObjectKind::ExophysicsEngine][..])
        );
    }
}
