//! The Plasma Turret — `factions/colonists/structures/plasma_turret.md`: the Colonists' anti-ground defence. Its numbers
//! are the design's "Placeholder stats". Its plasma streak ([`PLASMA_TURRET_ATTACK`], `StructureDef::attack`) is a
//! FullyConnected attack, fired with the Laser Turret's targeting (`crate::combat::structures`); its Warp In entry is
//! [`RECIPE`], held in the Beacon's list.

use crate::defs::structures::{Recipe, StructureDef, SymmetryType};
use crate::defs::units::{AttackAttrs, AttackType, FullyConnectedSubtype, TargetDomain, TargetType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ResearchLine, WeaponUpgrade};
use crate::player::Faction;
use crate::units::secs;

/// `factions/colonists/structures/plasma_turret.md > Placeholder stats`.
pub(crate) const PLASMA_TURRET: ObjectDef = ObjectDef {
    kind: ObjectKind::PlasmaTurret,
    name: "Plasma Turret",
    faction: Some(Faction::Colonists),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 2, h: 2 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(250.0),
    max_shields: Some(50.0),
    armor: Armor { point: 2.0 },
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: 0,
        // `factions/colonists/structures/plasma_turret.md > TechPrerequisite`: held by the Beacon's recipe
        // (`Recipe::requires`), as the Slinger's is by the Bio Portal's.
        requires: &[],
        attack: Some(PLASMA_TURRET_ATTACK),
        ..StructureDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/economy.md > Warp In > Constructs List`, and `factions/colonists/structures/plasma_turret.md >
/// TechPrerequisite`: a Fusion Core must stand.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::PlasmaTurret,
    cost: 150,
    frames: secs(25.0),
    requires: &[ObjectKind::FusionCore],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

/// `factions/colonists/structures/plasma_turret.md > AttackAttributes`: an instant plasma streak at one ground target.
pub(crate) const PLASMA_TURRET_ATTACK: AttackAttrs = AttackAttrs {
    attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
    target_domain: TargetDomain::Ground,
    target_type: TargetType::SingleTarget,
    damage: 20.0,
    range: 6.0,
    aim_ticks: secs(0.25),
    firing_ticks: secs(0.125),
    cooldown_ticks: secs(0.25),
    reload_ticks: secs(0.625),
    // `factions/colonists/structures/plasma_turret.md`: Energy Weapons (`factions/colonists/structures/fusion_core.md >
    // Research`).
    upgrade: Some(WeaponUpgrade {
        line: ResearchLine::EnergyWeapons,
        per_level: 2.0,
    }),
    ..AttackAttrs::BASE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// `factions/colonists/structures/plasma_turret.md > Placeholder stats`.
    #[test]
    fn the_plasma_turret_follows_the_design() {
        let structure = crate::defs::colonists::tests::assert_structure(
            ObjectKind::PlasmaTurret,
            (2, 2),
            SymmetryType::AAAA,
            250.0,
            50.0,
            2.0,
            7.0,
            true,
        );
        assert_eq!((structure.attack, structure.popup), (Some(PLASMA_TURRET_ATTACK), None));
        let a = PLASMA_TURRET_ATTACK;
        assert_eq!(
            (a.attack_type, a.target_domain, a.target_type),
            (
                AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
                TargetDomain::Ground,
                TargetType::SingleTarget
            )
        );
        assert_eq!((a.damage, a.range, a.min_range), (20.0, 6.0, 0.0));
        assert_eq!(a.aim_ticks + a.firing_ticks + a.cooldown_ticks + a.reload_ticks, 40);
        assert_eq!(
            (RECIPE.cost, RECIPE.frames, RECIPE.requires),
            (150, 800, &[ObjectKind::FusionCore][..])
        );
    }
}
