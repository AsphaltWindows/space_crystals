//! The Seeker — `factions/cults/units/seeker.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MovementAttrs, SuicideChargeDef, TargetDomain, TargetType,
    TurretAttrs, UnitBase, UnitDef, WeaponUpgrade,
};
use crate::defs::{Armor, ArmorUpgrade, Category, Footprint, ObjectDef, ObjectKind, ResearchLine, Tech};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/cults/units/seeker.md`: its Silhouette turns with its facing, it drives by its FixedTurnRadiusMovement and
/// backs up on a Reverse (`movement::wheeled`), and it fires from its turret. It leaves the Junkyard at full HP, the
/// Recruits' augmentations lost (`factions/cults/augmentation.md > Persistence`).
pub(crate) const SEEKER: ObjectDef = ObjectDef {
    kind: ObjectKind::Seeker,
    name: "Seeker",
    faction: Some(Faction::Cults),
    category: Category::Unit,
    // Silhouette 56x40 space units (length x width): its length along its facing (`systems/units.md > Silhouette
    // Rotation`), turned with the facing (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: 56.0, h: 40.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 6.0,
    max_hp: Some(120.0),
    armor: Armor { point: 1.0, full: 1.0 },
    // `factions/cults/structures/grease_pit.md > Welded Armor`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::WeldedArmor,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::WheeledVehicle,
        movement: MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 64.0,
            forward_acceleration: Some(per_sec2(256.0)),
            forward_max_speed: per_sec(128.0),
            reverse_acceleration: Some(per_sec2(128.0)),
            reverse_max_speed: per_sec(48.0),
            deceleration: Some(per_sec2(256.0)),
        },
        rugged_terrain_defense_bonus: None,
        turret: Some(TurretAttrs {
            turn_angle: 2.0 * PI,
            turn_rate: per_sec(192.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            target_domain: TargetDomain::Universal,
            target_type: TargetType::SingleTarget,
            damage: 3.0,
            range: 4.0,
            aim_ticks: secs(0.0625),
            firing_ticks: secs(0.0625),
            cooldown_ticks: secs(0.0625),
            reload_ticks: secs(0.0625),
            // `factions/cults/structures/gunworks.md > Gun Tuning`.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::GunTuning,
                per_level: 1e+00,
            }),
            ..AttackAttrs::BASE
        }),
        // `> Produced at - Junkyard`, and `factions/cults/structures/README.md > Cults Vehicles`: a vehicle's Unit
        // Control cost is the Recruits it consumes.
        unit_control_cost: Some(2),
        // `factions/cults/units/seeker.md > Last Resort (ability)`, its numbers in `> Placeholder stats`.
        suicide_charge: Some(SuicideChargeDef {
            gate: Tech::LastResort,
            targets: TargetDomain::Ground,
            damage: 300.0,
            radius: 64.0,
            blast: TargetDomain::Ground,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::defs::cults::tests::timings;

    #[test]
    fn the_seeker_follows_the_design() {
        let def = ObjectKind::Seeker.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Seeker", Category::Unit, Some(Faction::Cults))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(56.0, 40.0)), "length x width");
        let one = Armor { point: 1.0, full: 1.0 };
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(120.0), None, one, 6.0)
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!(unit.base, UnitBase::WheeledVehicle);
        let MovementAttrs::FixedTurnRadius {
            minimum_turn_radius,
            forward_acceleration,
            forward_max_speed,
            reverse_acceleration,
            reverse_max_speed,
            deceleration,
        } = unit.movement
        else {
            panic!("{:?} is not FixedTurnRadiusMovement", unit.movement);
        };
        assert_eq!(
            (minimum_turn_radius, forward_max_speed, reverse_max_speed),
            (64.0, 4.0, 1.5)
        );
        assert_eq!(
            (forward_acceleration, reverse_acceleration, deceleration),
            (Some(0.25), Some(0.125), Some(0.25))
        );
        let turret = unit.turret.expect("a turret");
        assert!((turret.turn_angle - 2.0 * PI).abs() < 1e-6, "360°");
        assert!((turret.turn_rate.to_degrees() - 6.0).abs() < 1e-4, "6° a tick");
        let attack = unit.attack.expect("its machine gun");
        assert_eq!(
            attack.attack_type,
            AttackType::FullyConnected(FullyConnectedSubtype::Ranged)
        );
        assert_eq!(
            (attack.target_domain, attack.target_type, attack.damage),
            (TargetDomain::Universal, TargetType::SingleTarget, 3.0)
        );
        assert_eq!(
            (attack.range, attack.min_range, attack.projectile_speed),
            (4.0, 0.0, None)
        );
        assert_eq!(timings(&attack), ((2, 2, 2, 2), 8), "one shot every 4 frames");
        assert_eq!((unit.rugged_terrain_defense_bonus, unit.worker), (None, None));
        assert_eq!(
            (
                unit.unit_control_cost,
                unit.tunnel_space_cost,
                unit.beacon_capacity_cost
            ),
            (Some(2), None, None)
        );
    }
}
