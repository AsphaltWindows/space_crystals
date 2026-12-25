//! The Missile Turret — `factions/gdo/structures/missile_turret.md`: the GDO's defensive structure, which attacks both
//! air and ground targets. Its numbers are the design's "Placeholder stats". It has a homing missile
//! ([`MISSILE_TURRET_ATTACK`], `StructureDef::attack`), which it fires with the Laser Turret's targeting
//! (`crate::combat::structures`), and a Defense System entry ([`RECIPE`]). A consumer of Power, its whole attack cycle
//! slows with its owner's Power ratio (`crate::combat::power`).

use crate::defs::structures::{Recipe, StructureDef, SymmetryType};
use crate::defs::units::{AttackAttrs, AttackType, TargetDomain, TargetType};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ResearchLine, WeaponUpgrade};
use crate::player::Faction;
use crate::units::{per_sec, secs};

/// `factions/gdo/structures/missile_turret.md`: its placeholder stats.
pub(crate) const MISSILE_TURRET: ObjectDef = ObjectDef {
    kind: ObjectKind::MissileTurret,
    name: "Missile Turret",
    faction: Some(Faction::Gdo),
    category: Category::Structure,
    footprint: Footprint::Tiles { w: 1, h: 1 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(250.0),
    armor: Armor { point: 2.0 },
    armor_upgrade: super::reinforced(),
    needs_flat_ground: true,
    structure: Some(StructureDef {
        symmetry: SymmetryType::AAAA,
        build_radius_extension: 0,
        power: -10,
        requires: &[],
        // The targeting is a structure's own pick (`crate::combat::structures`), as the Laser Turret's. No pop-up: it
        // fires from its first tick.
        attack: Some(MISSILE_TURRET_ATTACK),
        ..StructureDef::NONE
    }),
    detection_radius: 6.0,
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/defense_system.md > Constructs`: the Missile Turret, in the Defense System's `constructs`.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::MissileTurret,
    cost: 100,
    frames: secs(15.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

/// `> Placeholder stats`: HeadDisjointed (homing missiles, cannot miss; `systems/combat.md > HeadDisjointed`),
/// TargetDomain Universal, SingleTarget.
pub(crate) const MISSILE_TURRET_ATTACK: AttackAttrs = AttackAttrs {
    attack_type: AttackType::HeadDisjointed,
    target_domain: TargetDomain::Universal,
    target_type: TargetType::SingleTarget,
    damage: 18.0,
    range: 6.0,
    projectile_speed: Some(per_sec(256.0)),
    aim_ticks: secs(0.25),
    firing_ticks: secs(0.125),
    cooldown_ticks: secs(0.25),
    reload_ticks: secs(0.875),
    // `factions/gdo/structures/arsenal.md > Research`: Missile Weapons.
    upgrade: Some(WeaponUpgrade {
        line: ResearchLine::MissileWeapons,
        per_level: 2e+00,
    }),
    ..AttackAttrs::BASE
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder stat block, with no TechPrerequisite; its homing missile, one per 24 frames, and no
    /// pop-up; its Defense System entry, 100 Space Crystals and 240 frames, is live.
    #[test]
    fn the_missile_turret_follows_the_design() {
        assert_eq!(ObjectKind::MissileTurret.def().detection_radius, 6.0);
        let structure = super::super::assert_stat_block(
            ObjectKind::MissileTurret,
            (1, 1),
            SymmetryType::AAAA,
            250.0,
            2.0,
            7.0,
            true,
            0,
            -10,
        );
        assert_eq!(structure.requires, [] as [ObjectKind; 0]);
        assert_eq!((structure.attack, structure.popup), (Some(MISSILE_TURRET_ATTACK), None));
        let a = MISSILE_TURRET_ATTACK;
        assert_eq!(
            (a.attack_type, a.target_domain),
            (AttackType::HeadDisjointed, TargetDomain::Universal)
        );
        assert_eq!(
            (a.damage, a.range, a.min_range, a.projectile_speed),
            (18.0, 6.0, 0.0, Some(8.0))
        );
        let cycle = (a.aim_ticks, a.firing_ticks, a.cooldown_ticks, a.reload_ticks);
        assert_eq!(cycle, (8, 4, 8, 28));
        assert_eq!(cycle.0 + cycle.1 + cycle.2 + cycle.3, 48, "one missile per 48 ticks");
        assert_eq!(RECIPE, super::super::held(ObjectKind::MissileTurret, 100, 480));
        let ds = ObjectKind::DefenseSystem.def().structure.as_ref().unwrap();
        assert_eq!(ds.constructs, [RECIPE]);
    }
}
