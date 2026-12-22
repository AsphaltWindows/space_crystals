//! The Assault Bike — `factions/syndicate/units/assault_bike.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, BlastDomain, MovementAttrs, TargetDomain, TargetType, TurretAttrs, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ArmorUpgrade, ResearchLine, WeaponUpgrade};
use crate::defs::{CastCost, OnSelfDef, OnSelfEffect, SpellDef, Tech};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{SU_PER_GU, per_sec, per_sec2, secs};

/// `factions/syndicate/units/assault_bike.md`: it drives by its FixedTurnRadiusMovement and fires from its turret as
/// any wheeled unit does; the Vehicle Assembly trains it (`defs::syndicate::structures::vehicle_assembly`).
pub(crate) const ASSAULT_BIKE: ObjectDef = ObjectDef {
    kind: ObjectKind::AssaultBike,
    name: "Assault Bike",
    faction: Some(Faction::Syndicate),
    category: Category::Unit,
    // Silhouette 56x32 space units: its length along its facing, turned with the facing, as every vehicle's
    // (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: 56.0, h: 32.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(100.0),
    armor: Armor { point: 1.0, full: 1.0 },
    // `factions/syndicate/structures/forge.md > Research`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::ArmoredChassis,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::WheeledVehicle,
        movement: MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 128.0,
            forward_acceleration: Some(per_sec2(256.0)),
            forward_max_speed: per_sec(192.0),
            reverse_acceleration: Some(per_sec2(128.0)),
            reverse_max_speed: per_sec(48.0),
            deceleration: Some(per_sec2(256.0)),
        },
        rugged_terrain_defense_bonus: None,
        turret: Some(TurretAttrs {
            turn_angle: 40.0 * PI / 180.0,
            turn_rate: per_sec(128.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            // CanTargetGround is derived (`crate::combat::can_target_ground`).
            attack_type: AttackType::DoublyDisjointed,
            target_domain: TargetDomain::Universal,
            // `systems/combat.md > AoEDamage`. The blast keeps the domain of what the rocket was fired at, as the
            // Rocketman's.
            target_type: TargetType::AoE {
                radius: 40.0 / SU_PER_GU,
                blast: BlastDomain::Target,
            },
            damage: 120.0,
            range: 6.0,
            // A stationary Bike clear of its blast (`factions/syndicate/units/assault_bike.md > Placeholder stats`).
            min_range: 1.5,
            projectile_speed: Some(per_sec(896.0)),
            aim_ticks: secs(0.5),
            firing_ticks: secs(0.125),
            cooldown_ticks: secs(0.25),
            reload_ticks: secs(2.125),
            // `factions/syndicate/structures/chemical_plant.md > Research > Explosive Weapons`.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::ExplosiveWeapons,
                per_level: 12.0,
            }),
            ..AttackAttrs::BASE
        }),
        // Refract (`factions/syndicate/units/assault_bike.md > Refract (ability)`; `crate::refract`), its numbers
        // placeholders (`factions/syndicate/units/assault_bike.md > Placeholder stats`).
        spells: &[SpellDef::OnSelf(OnSelfDef {
            effect: OnSelfEffect::Refract,
            cost: CastCost::Free,
            time: secs(5.0),
            cooldown: secs(30.0),
            gate: Some(Tech::Refract),
            flying_only: false,
        })],
        tunnel_space_cost: Some(2),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::combat::can_target_ground;
    use crate::defs::syndicate::tests::timings;

    #[test]
    fn the_assault_bike_follows_the_design() {
        let def = ObjectKind::AssaultBike.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Assault Bike", Category::Unit, Some(Faction::Syndicate))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(56.0, 32.0)));
        let one = Armor { point: 1.0, full: 1.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(100.0), None, one, 7.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::WheeledVehicle);
        let movement = MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 128.0,
            forward_acceleration: Some(0.25),
            forward_max_speed: 6.0,
            reverse_acceleration: Some(0.125),
            reverse_max_speed: 1.5,
            deceleration: Some(0.25),
        };
        assert_eq!(unit.movement, movement);
        let fastest = (ObjectKind::ALL.iter())
            .filter_map(|kind| kind.def().unit.as_ref())
            .filter(|unit| unit.base == UnitBase::WheeledVehicle)
            .map(|unit| unit.movement.max_speed())
            .fold(0.0, f32::max);
        assert_eq!(fastest, 6.0, "the fastest wheeled vehicle in the game");
        let turret = unit.turret.expect("a turret");
        assert!((turret.turn_angle.to_degrees() - 40.0).abs() < 1e-4, "a 40° cone");
        assert!((turret.turn_rate.to_degrees() - 4.0).abs() < 1e-4, "8° a tick");
        let attack = unit.attack.expect("its rockets");
        assert_eq!(
            (attack.attack_type, attack.target_domain),
            (AttackType::DoublyDisjointed, TargetDomain::Universal)
        );
        let blast = TargetType::AoE {
            radius: 0.625,
            blast: BlastDomain::Target,
        };
        assert_eq!((attack.target_type, attack.damage), (blast, 120.0));
        assert_eq!(0.625 * SU_PER_GU, 40.0, "40 space units");
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (6.0, 1.5, Some(28.0))
        );
        assert_eq!(timings(&attack), ((16, 4, 8, 68), 96), "one round per 48 frames");
        assert!(can_target_ground(attack.attack_type));
        assert_eq!(
            (
                unit.tunnel_space_cost,
                unit.unit_control_cost,
                unit.beacon_capacity_cost
            ),
            (Some(2), None, None)
        );
        assert_eq!((unit.worker, unit.deploy, unit.separation_radius), (None, None, None));
    }
}
