//! The Raptor (`factions/gdo/units/raptor.md`). The Factory trains it ([`RECIPE`], the first of the Factory's
//! `production`): it drives on FixedTurnRadiusMovement (`crate::movement::wheeled`), fires from its turret
//! (`crate::combat::turret`), whose 60° arc makes it stop in range by the turret rule (`orders::engage`'s
//! `rests_in_arc`), and its missile is a HeadDisjointed homing one (`crate::combat::projectiles`).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, BlastDomain, MovementAttrs, TargetDomain, TargetType, TurretAttrs, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ResearchLine, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, per_sec2, secs};

/// `factions/gdo/units/raptor.md`: its placeholder stats.
pub(crate) const RAPTOR: ObjectDef = ObjectDef {
    kind: ObjectKind::Raptor,
    name: "Raptor",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    // Silhouette 96x52 space units: its length along its facing (`systems/units.md > Silhouette Rotation`), turned with
    // the facing (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: 96.0, h: 52.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(125.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::plating(1.0),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::WheeledVehicle,
        movement: MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 112.0,
            forward_acceleration: Some(per_sec2(360.0)),
            forward_max_speed: per_sec(288.0),
            reverse_acceleration: Some(per_sec2(560.0)),
            reverse_max_speed: per_sec(224.0),
            deceleration: Some(per_sec2(720.0)),
        },
        // A placeholder, deliberately narrow.
        turret: Some(TurretAttrs {
            turn_angle: PI / 3.0,
            turn_rate: per_sec(480.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            attack_type: AttackType::HeadDisjointed,
            target_domain: TargetDomain::Universal,
            // `factions/gdo/units/raptor.md > AttackAttributes`: homing missiles, each bursting on its target as area
            // damage in the target's domain.
            target_type: TargetType::AoE {
                radius: 24.0 / SU_PER_GU,
                blast: BlastDomain::Target,
            },
            damage: 30.0,
            range: 5.0,
            projectile_speed: Some(per_sec(728.0)),
            aim_ticks: secs(0.375),
            firing_ticks: secs(0.125),
            cooldown_ticks: secs(0.25),
            reload_ticks: secs(1.0),
            // `factions/gdo/structures/arsenal.md > Research`: Missile Weapons.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::MissileWeapons,
                per_level: 4e+00,
            }),
            ..AttackAttrs::BASE
        }),
        unit_control_cost: Some(2),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/factory.md > Produces`: the Raptor. In the Factory's `production`, its Q.
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Raptor,
    cost: 175,
    frames: secs(15.0),
    requires: &[],
    supplies: 0,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::super::cycle;
    use super::*;

    /// The placeholder stats: a WheeledVehicle, 96×52, MaxHP 125, armour 1/1, SightRange 7, Unit Control 2; up to 9 su
    /// a tick (288 su/s) on a 112 su turn radius; a 60° turret turning 15° a tick (480°/s); a homing missile at
    /// ground and air bursting over 24 su, 30 damage up to 5 grid units at 22.75 su a tick (728 su/s), one every 56
    /// ticks (12 + 4 + 8 + 32). Its Factory entry, 175 Space Crystals and 480 ticks, is live.
    #[test]
    fn the_raptor_follows_the_design() {
        let unit = super::super::assert_stat_block(
            ObjectKind::Raptor,
            "Raptor",
            (96.0, 52.0),
            UnitBase::WheeledVehicle,
            125.0,
            1.0,
            7.0,
            2,
        );
        let length = ObjectKind::Raptor.def().silhouette().expect("a Silhouette").x;
        assert_eq!(length / crate::units::SU_PER_GU, 1.5, "1.5 grid units long");
        assert_eq!((unit.movement.max_speed(), unit.can_reverse()), (9.0, true));
        let turret = unit.turret.expect("its launcher");
        assert!(
            (turret.turn_angle.to_degrees() - 60.0).abs() < 1e-4 && (turret.turn_rate.to_degrees() - 15.0).abs() < 1e-4
        );
        // It swings across its whole 60° arc in 4 ticks, 0.125 s.
        assert!((turret.turn_angle / turret.turn_rate - 4.0).abs() < 1e-3);
        // One level of Vehicle Plating makes its PointArmor 2, and a blast covering all of its 96 × 52 su² takes off 2
        // × 4992 ÷ (π × 13.5²), about 17.44 (`systems/units.md > FullArmor`), against the light infantry circle's area
        // (`combat::LIGHT_INFANTRY_AREA`).
        let plating = ObjectKind::Raptor.def().armor_upgrade.expect("Vehicle Plating");
        assert_eq!(ObjectKind::Raptor.def().armor.point + plating.per_level.point, 2.0);
        let full = crate::combat::full_armor(2.0, ObjectKind::Raptor.def().area());
        assert!(
            (full - 2.0 * 4992.0 / (crate::math::PI * 13.5 * 13.5)).abs() < 1e-4,
            "{full}"
        );
        assert!((full - 17.44).abs() < 5e-3, "{full}");
        let attack = unit.attack.expect("its missile");
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.target_type),
            (
                AttackType::HeadDisjointed,
                TargetDomain::Universal,
                TargetType::AoE {
                    radius: 0.375,
                    blast: BlastDomain::Target
                }
            )
        );
        assert_eq!(0.375 * SU_PER_GU, 24.0, "an AoERadius of 24 su");
        assert_eq!(
            (attack.damage, attack.range, attack.projectile_speed),
            (30.0, 5.0, Some(22.75))
        );
        assert_eq!(cycle(&attack), ((12, 4, 8, 32), 56));
        let recipe = Recipe {
            kind: ObjectKind::Raptor,
            cost: 175,
            frames: 480,
            requires: &[],
            supplies: 0,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(RECIPE, recipe);
        let factory = ObjectKind::Factory.def().structure.as_ref().unwrap();
        assert_eq!(
            factory.production.and_then(|p| p.recipe(ObjectKind::Raptor)),
            Some(&RECIPE)
        );
    }
}
