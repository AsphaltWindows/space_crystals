//! The Grenadier — `factions/syndicate/units/grenadier.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, BlastDomain, MovementAttrs, TargetDomain, TargetType, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::math::PI;
use crate::player::Faction;
use crate::units::SU_PER_GU;

/// `factions/syndicate/units/grenadier.md`: produced at the Hideout behind a Chemical Plant (its recipe there,
/// `defs::syndicate::structures::hideout`, with its TechPrerequisite). Its grenade is a DoublyDisjointed area attack
/// (`crate::combat::projectiles`, `crate::combat::area`) and it can Attack Ground
/// (`systems/combat.md > AttackType`).
pub(crate) const GRENADIER: ObjectDef = ObjectDef {
    kind: ObjectKind::Grenadier,
    name: "Grenadier",
    faction: Some(Faction::Syndicate),                     // Faction - TheSyndicate
    category: Category::Unit,                              // Entity Type - Unit
    footprint: Footprint::Silhouette { w: 36.0, h: 36.0 }, // Silhouette - 36x36
    selectable: true,                                      // `core/entities.md > Object Type > Selectable - true`
    // Not listed for the Grenadier; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,    // Groupable - true (assumed)
    sight_range: 5.0,   // SightRange - 5
    max_hp: Some(70.0), // MaxHP - 70
    armor: Armor {
        point: 1.0, // PointArmor - 1
        full: 1.0,  // FullArmor - 1
    },
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::HeavyInfantry, // UnitBase - HeavyInfantry (assumed, like all Syndicate infantry)
        // UnitBaseAttributes[HeavyInfantry]
        movement: MovementAttrs::TurnRate {
            turn_rate: PI,      // TurnRate: 180 degrees/frame
            acceleration: None, // Acceleration: infinite
            deceleration: None, // Deceleration: infinite
            max_speed: 5.0,     // MaxSpeed: 5 space units/frame
        },
        rugged_terrain_defense_bonus: None, // only LightInfantry has it
        turret: None,                       // Not listed: it throws from its base, as every infantry attacks
        attack: Some(AttackAttrs {
            attack_type: AttackType::DoublyDisjointed,
            target_domain: TargetDomain::Ground, // TargetDomain: Ground
            // `systems/combat.md > AoEDamage`.
            target_type: TargetType::AoE {
                radius: 40.0 / SU_PER_GU,
                blast: BlastDomain::Attack,
            },
            damage: 100.0,               // Damage: 100 (total over the circle)
            range: 4.0,                  // Range: 4 grid units
            min_range: 0.0,              // MinRange: 0
            projectile_speed: Some(8.0), // ProjectileSpeed: 8 space units/frame
            aim_ticks: 6,                // AimDuration: 6 frames
            firing_ticks: 2,             // FiringDuration: 2 frames
            cooldown_ticks: 4,           // CooldownDuration: 4 frames
            reload_ticks: 28,            // ReloadDuration: 28 frames
            surge: None,
        }),
        tunnel_space_cost: Some(1), // TunnelSpaceCost - 1
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::combat::{can_target_ground, domain_allows, flight_ticks, hits_domain};
    use crate::defs::Domain;
    use crate::defs::syndicate::tests::timings;

    #[test]
    fn the_grenadier_follows_the_design() {
        let def = ObjectKind::Grenadier.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Grenadier", Category::Unit, Some(Faction::Syndicate))
        );
        assert_eq!(def.half_extents(), Some(Vec2::new(18.0, 18.0)), "36x36");
        assert_eq!((def.max_hp, def.max_shields), (Some(70.0), None));
        let one = Armor { point: 1.0, full: 1.0 };
        assert_eq!((def.armor, def.sight_range), (one, 5.0));
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::HeavyInfantry);
        let MovementAttrs::TurnRate {
            turn_rate,
            acceleration,
            deceleration,
            max_speed,
        } = unit.movement
        else {
            panic!("{:?} is not TurnRateMovement", unit.movement);
        };
        assert_eq!((turn_rate, acceleration, deceleration), (PI, None, None));
        assert_eq!(max_speed, 5.0);
        assert_eq!((unit.turret, unit.worker), (None, None));
        assert_eq!(
            (
                unit.tunnel_space_cost,
                unit.unit_control_cost,
                unit.beacon_capacity_cost
            ),
            (Some(1), None, None)
        );
    }

    /// `> AttackAttributes`: a DoublyDisjointed Ground attack of Damage 100 over a circle of 40 space units, 0.625 grid
    /// units, at a Range of 4 grid units and no MinRange; its projectile flies 8 space units a frame, so a 4 GU throw
    /// takes 2 s (32 frames); one grenade per 40 frames (Aim 6, Firing 2, Cooldown 4, Reload 28). It targets ground
    /// units, not air ones, and its blast hits the ground and the underground objects under it (`systems/combat.md >
    /// AoEDamage`), not the air; and it can target the ground.
    #[test]
    fn its_grenade_is_a_slow_area_attack_that_can_target_the_ground() {
        let attack = ObjectKind::Grenadier.def().unit.as_ref().unwrap().attack.unwrap();
        assert_eq!(attack.attack_type, AttackType::DoublyDisjointed);
        assert_eq!(attack.target_domain, TargetDomain::Ground);
        assert_eq!(
            attack.target_type,
            TargetType::AoE {
                radius: 0.625,
                blast: BlastDomain::Attack
            }
        );
        assert_eq!(0.625 * SU_PER_GU, 40.0, "40 space units");
        assert_eq!((attack.damage, attack.range, attack.min_range), (100.0, 4.0, 0.0));
        assert_eq!(attack.projectile_speed, Some(8.0));
        let four_gu = flight_ticks(Vec2::ZERO, Vec2::new(4.0 * SU_PER_GU, 0.0), attack.projectile_speed);
        assert_eq!(four_gu, 32, "2 seconds at 16 frames a second");
        assert_eq!(timings(&attack), ((6, 2, 4, 28), 40), "one grenade per 40 frames");
        assert!(can_target_ground(attack.attack_type));
        let domain = attack.target_domain;
        assert!(domain_allows(domain, Domain::Ground) && !domain_allows(domain, Domain::Air));
        let blast = [Domain::Ground, Domain::Underground, Domain::Air].map(|target| hits_domain(domain, target));
        assert_eq!(blast, [true, true, false]);
    }
}
