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
    // A trapezoid: its length along its facing, its narrow front's width, its rear's (`Footprint::trapezoid`), turned
    // with the facing as every vehicle's (`ObjectDef::silhouette_turns`).
    footprint: Footprint::trapezoid(72.0, 24.0, 36.0),
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 8.0,
    max_hp: Some(85.0),
    armor: Armor { point: 0.0 },
    // `factions/syndicate/structures/forge.md > Research`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::ArmoredChassis,
        per_level: Armor { point: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::WheeledVehicle,
        movement: MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 160.0,
            forward_acceleration: Some(per_sec2(960.0)),
            forward_max_speed: per_sec(384.0),
            reverse_acceleration: Some(per_sec2(2560.0)),
            reverse_max_speed: per_sec(160.0),
            deceleration: Some(per_sec2(1920.0)),
        },
        rugged_terrain_defense_bonus: None,
        turret: Some(TurretAttrs {
            turn_angle: 40.0 * PI / 180.0,
            turn_rate: per_sec(480.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            // CanTargetGround is derived (`crate::combat::can_target_ground`).
            attack_type: AttackType::DoublyDisjointed,
            target_domain: TargetDomain::Ground,
            // TargetType AoE, its blast its TargetDomain's (`systems/combat.md > AoEDamage`), as the Grenadier's.
            target_type: TargetType::AoE {
                radius: 48.0 / SU_PER_GU,
                blast: BlastDomain::Attack,
            },
            damage: 80.0,
            range: 6.0,
            // A stationary Bike clear of its blast (`factions/syndicate/units/assault_bike.md > Placeholder stats`).
            min_range: 1.5,
            projectile_speed: Some(per_sec(640.0)),
            aim_ticks: secs(0.125),
            firing_ticks: secs(0.125),
            cooldown_ticks: secs(0.25),
            reload_ticks: secs(1.5),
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
        assert_eq!(
            def.footprint,
            Footprint::trapezoid(72.0, 24.0, 36.0),
            "length, front, rear"
        );
        // Its box, 72 long by its rear's 36, centred on its unit's position.
        assert_eq!(def.silhouette(), Some(Vec2::new(72.0, 36.0)));
        let outline = def.outline().expect("a trapezoid");
        assert_eq!(
            outline,
            [(-36.0, -18.0), (36.0, -12.0), (36.0, 12.0), (-36.0, 18.0)].map(Vec2::from)
        );
        let none = Armor { point: 0.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(85.0), None, none, 8.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::WheeledVehicle);
        let movement = MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 160.0,
            forward_acceleration: Some(0.9375),
            forward_max_speed: 12.0,
            reverse_acceleration: Some(2.5),
            reverse_max_speed: 5.0,
            deceleration: Some(1.875),
        };
        assert_eq!(unit.movement, movement);
        let fastest = (ObjectKind::ALL.iter())
            .filter_map(|kind| kind.def().unit.as_ref())
            .filter(|unit| unit.base == UnitBase::WheeledVehicle)
            .map(|unit| unit.movement.max_speed())
            .fold(0.0, f32::max);
        assert_eq!(fastest, 12.0, "the fastest wheeled vehicle in the game");
        let turret = unit.turret.expect("a turret");
        assert!((turret.turn_angle.to_degrees() - 40.0).abs() < 1e-4, "a 40° cone");
        assert!((turret.turn_rate.to_degrees() - 15.0).abs() < 1e-4, "15° a tick");
        let attack = unit.attack.expect("its mortar");
        assert_eq!(
            (attack.attack_type, attack.target_domain),
            (AttackType::DoublyDisjointed, TargetDomain::Ground)
        );
        let blast = TargetType::AoE {
            radius: 0.75,
            blast: BlastDomain::Attack,
        };
        assert_eq!((attack.target_type, attack.damage), (blast, 80.0));
        assert_eq!(0.75 * SU_PER_GU, 48.0, "48 space units");
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (6.0, 1.5, Some(20.0))
        );
        assert_eq!(timings(&attack), ((4, 4, 8, 48), 64), "one round per 64 ticks");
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
