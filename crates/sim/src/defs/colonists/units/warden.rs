//! The Warden — `factions/colonists/units/warden.md`: the Heavy Portal's hover vehicle with one antimatter weapon
//! ([`RECIPE`]): a slow, non-homing torpedo with an area blast, fired at aircraft and ground units alike (Attack
//! Ground included) from a 360° turret. The blast keeps the domain of what it was fired at. It slides on DragMovement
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

/// `factions/colonists/units/warden.md > Antimatter torpedoes` and `factions/colonists/units/warden.md > Placeholder
/// stats`.
pub(crate) const TORPEDOES: AttackAttrs = AttackAttrs {
    attack_type: AttackType::DoublyDisjointed,
    target_domain: TargetDomain::Universal,
    target_type: TargetType::AoE {
        radius: 48.0 / SU_PER_GU,
        blast: BlastDomain::Target,
    },
    damage: 100.0,
    range: 6.0,
    min_range: 2.0,
    projectile_speed: Some(per_sec(728.0)),
    aim_ticks: secs(0.25),
    firing_ticks: secs(0.125),
    cooldown_ticks: secs(0.5625),
    reload_ticks: secs(0.5625),
    // `factions/colonists/units/warden.md`: Antimatter Generators
    // (`factions/colonists/structures/exophysics_engine.md > Research`).
    upgrade: Some(WeaponUpgrade {
        line: ResearchLine::AntimatterGenerators,
        per_level: 15.0,
    }),
    ..AttackAttrs::BASE
};

/// `factions/colonists/units/warden.md > Placeholder stats`.
pub(crate) const WARDEN: ObjectDef = ObjectDef {
    kind: ObjectKind::Warden,
    name: "Warden",
    faction: Some(Faction::Colonists),
    category: Category::Unit,
    // Silhouette: `factions/colonists/units/warden.md > Placeholder stats`.
    footprint: Footprint::rounded_trapezoid(112.0, 68.0, 84.0, 16.0),
    selectable: true,
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(115.0),
    max_shields: Some(20.0),
    armor: Armor { point: 0.0 },
    // `factions/colonists/units/warden.md`: Adaptive Plating (`factions/colonists/structures/structural_analyzer.md >
    // Research`).
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AdaptivePlating,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HoverVehicle,
        // UnitBaseAttributes[HoverVehicle], the Warden's: much slower turning, more thrust and drag than the Lancer.
        movement: MovementAttrs::Drag {
            forward_acceleration: per_sec2(512.0),
            omni_directional_acceleration: per_sec2(128.0),
            drag_ratio: per_sec(4.0),
            turn_rate: per_sec(90.0 * PI / 180.0),
        },
        rugged_terrain_defense_bonus: None,
        // `factions/colonists/units/warden.md > TurretAttributes`.
        turret: Some(TurretAttrs {
            turn_angle: 2.0 * PI,
            turn_rate: per_sec(180.0 * PI / 180.0),
        }),
        attack: Some(TORPEDOES),
        beacon_capacity_cost: Some(3),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/colonists/units/warden.md > Placeholder stats`: the Heavy Portal's E, once an Exophysics Engine stands.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Warden,
    cost: 175,
    frames: secs(20.0),
    requires: &[ObjectKind::ExophysicsEngine],
    supplies: 0,
    flux: 0,
    alloys: 50,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;

    /// The placeholder stats: a HoverVehicle, a trapezoid with rounded corners in a 112x84 box, 115 HP and 20 Shields,
    /// no armour, sight 7, 3 Beacon Capacity; a top speed of 160 su/s; a 360° turret at 180° a second; torpedoes at air
    /// and ground; the Heavy Portal's recipe.
    #[test]
    fn the_warden_follows_the_design() {
        let def = ObjectKind::Warden.def();
        assert_eq!((def.category, def.faction), (Category::Unit, Some(Faction::Colonists)));
        assert_eq!(def.silhouette(), Some(Vec2::new(112.0, 84.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(115.0), Some(20.0), Armor { point: 0.0 }, 7.0)
        );
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(
            (unit.base, unit.beacon_capacity_cost),
            (UnitBase::HoverVehicle, Some(3))
        );
        assert!((unit.movement.max_speed() - 5.0).abs() < 1e-4);
        let turret = unit.turret.expect("its turret");
        assert!((turret.turn_angle - 2.0 * PI).abs() < 1e-6, "360°");
        assert!((turret.turn_rate.to_degrees() - 5.625).abs() < 1e-4);
        assert!(unit.second_attack.is_none(), "one weapon");
        let torpedoes = unit.attack.expect("its torpedoes");
        assert_eq!(torpedoes.target_domain, TargetDomain::Universal);
        assert!(matches!(
            torpedoes.target_type,
            TargetType::AoE {
                blast: BlastDomain::Target,
                ..
            }
        ));
        assert_eq!(
            (torpedoes.damage, torpedoes.range, torpedoes.min_range),
            (100.0, 6.0, 2.0)
        );
        assert_eq!(
            (RECIPE.cost, RECIPE.alloys, RECIPE.supplies, RECIPE.flux),
            (175, 50, 0, 0)
        );
        let heavy = ObjectKind::HeavyPortal.def().structure.as_ref().unwrap();
        assert_eq!(
            heavy.production.and_then(|p| p.recipe(ObjectKind::Warden)),
            Some(&RECIPE)
        );
    }
}
