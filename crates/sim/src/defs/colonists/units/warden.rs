//! The Warden — `factions/colonists/units/warden.md`: the Heavy Portal's hover vehicle with two antimatter weapons
//! ([`RECIPE`]), the first unit with Multiple Weapons (`systems/mechanics/multiple_weapons.md`): a homing missile
//! salvo at aircraft (`systems/mechanics/multi_hit_attacks.md`) and a slow, non-homing torpedo with an area blast at
//! the ground, Attack Ground included, both from one 360° turret. It slides on DragMovement
//! (`crate::movement::drag`) with a high thrust and a high drag: it starts and stops at once and turns slowly.
//!
//! Not built: the Exophysics Engine's antimatter upgrades (their research is not in the game).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, BlastDomain, MovementAttrs, TargetDomain, TargetType, TurretAttrs, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, per_sec2, secs};

/// `factions/colonists/units/warden.md > Antimatter missiles (against air)` and `factions/colonists/units/warden.md > Placeholder stats`.
pub(crate) const MISSILES: AttackAttrs = AttackAttrs {
    attack_type: AttackType::HeadDisjointed,
    target_domain: TargetDomain::Air,
    target_type: TargetType::SingleTarget,
    damage: 8.0,
    range: 6.0,
    projectile_speed: Some(per_sec(288.0)),
    aim_ticks: secs(0.125),
    firing_ticks: secs(0.5),
    cooldown_ticks: secs(0.125),
    reload_ticks: secs(1.25),
    hit_count: 4,
    hit_interval: secs(0.125) as u8,
    // `factions/colonists/units/warden.md`: Antimatter Generators
    // (`factions/colonists/structures/exophysics_engine.md > Research`).
    upgrade: Some(WeaponUpgrade {
        line: ResearchLine::AntimatterGenerators,
        per_level: 1.0,
    }),
    ..AttackAttrs::BASE
};

/// `factions/colonists/units/warden.md > Antimatter torpedoes (against ground)` and `factions/colonists/units/warden.md > Placeholder stats`.
pub(crate) const TORPEDOES: AttackAttrs = AttackAttrs {
    attack_type: AttackType::DoublyDisjointed,
    target_domain: TargetDomain::Ground,
    target_type: TargetType::AoE {
        radius: 48.0 / SU_PER_GU,
        blast: BlastDomain::Attack,
    },
    damage: 100.0,
    range: 6.0,
    min_range: 1.0,
    projectile_speed: Some(per_sec(96.0)),
    aim_ticks: secs(0.25),
    firing_ticks: secs(0.125),
    cooldown_ticks: secs(0.25),
    reload_ticks: secs(1.875),
    // `factions/colonists/units/warden.md`: Antimatter Generators
    // (`factions/colonists/structures/exophysics_engine.md > Research`).
    upgrade: Some(WeaponUpgrade {
        line: ResearchLine::AntimatterGenerators,
        per_level: 10.0,
    }),
    ..AttackAttrs::BASE
};

/// `factions/colonists/units/warden.md > Placeholder stats`.
pub(crate) const WARDEN: ObjectDef = ObjectDef {
    kind: ObjectKind::Warden,
    name: "Warden",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 64.0, h: 48.0 },
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 8.0,
    max_hp: Some(180.0),
    max_shields: Some(120.0),
    armor: Armor { point: 1.0, full: 1.0 },
    // `factions/colonists/units/warden.md`: Adaptive Plating (`factions/colonists/structures/structural_analyzer.md >
    // Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptivePlating,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverVehicle,
        // UnitBaseAttributes[HoverVehicle], the Warden's: much slower turning, more thrust and drag than the Lancer.
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(512.0),
            omni_directional_acceleration: per_sec2(204.8),
            drag_ratio: per_sec(6.4),
            turn_rate: per_sec(128.0 * PI / 180.0),
        },
        rugged_terrain_defense_bonus: None,
        // `factions/colonists/units/warden.md > TurretAttributes`.
        turret: Some(TurretAttrs {
            turn_angle: 2.0 * PI,
            turn_rate: per_sec(128.0 * PI / 180.0),
        }),
        attack: Some(MISSILES),
        second_attack: Some(TORPEDOES),
        beacon_capacity_cost: Some(3),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/units/warden.md > Placeholder stats`: the Heavy Portal's E, once an Exophysics Engine stands.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Warden,
    cost: 175,
    frames: secs(25.0),
    requires: &[ObjectKind::ExophysicsEngine],
    supplies: 0,
    flux: 0,
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// The placeholder stats: a HoverVehicle, 64x48, 180 HP and 120 Shields, armour 1/1, sight 8, 3 Beacon Capacity;
    /// a 360° turret at 8° a frame; missiles at air and torpedoes at ground; the Heavy Portal's recipe.
    #[test]
    fn the_warden_follows_the_design() {
        let def = ObjectKind::Warden.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        assert_eq!(def.silhouette(), Some(Vec2::new(64.0, 48.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(180.0), Some(120.0), Armor { point: 1.0, full: 1.0 }, 8.0)
        );
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(
            (unit.base, unit.beacon_capacity_cost),
            (UnitBase::HoverVehicle, Some(3))
        );
        assert!((unit.movement.max_speed() - 7.0).abs() < 1e-4);
        let turret = unit.turret.expect("its turret");
        assert!((turret.turn_angle - 2.0 * PI).abs() < 1e-6, "360°");
        assert!((turret.turn_rate.to_degrees() - 8.0).abs() < 1e-4);
        let missiles = unit.attack.expect("its missiles");
        assert_eq!(missiles.target_domain, TargetDomain::Air);
        assert_eq!(
            (missiles.damage, missiles.hit_count, missiles.hit_interval),
            (8.0, 4, 2)
        );
        let torpedoes = unit.second_attack.expect("its torpedoes");
        assert_eq!(torpedoes.target_domain, TargetDomain::Ground);
        assert_eq!(
            (torpedoes.damage, torpedoes.range, torpedoes.min_range),
            (100.0, 6.0, 1.0)
        );
        let heavy = ObjectKind::HeavyPortal.def().structure.as_ref().unwrap();
        assert_eq!(
            heavy.production.and_then(|p| p.recipe(ObjectKind::Warden)),
            Some(&RECIPE)
        );
    }
}
