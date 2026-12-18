//! The Sparrow — `factions/cults/units/sparrow.md`.

use crate::defs::units::{
    AttackAttrs, AttackType, FullyConnectedSubtype, MovementAttrs, SuicideChargeDef, TargetDomain, TargetType,
    TurretAttrs, UnitBase, UnitDef, WeaponUpgrade,
};
use crate::defs::{Armor, ArmorUpgrade, Category, Footprint, ObjectDef, ObjectKind, ResearchLine, Tech};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/cults/units/sparrow.md`: it flies by its numbers (`movement::glider`, its flight rules in `orders`), keeps
/// apart from other air units by its SeparationRadius (`movement::air`), and fires from its turret. It takes off along
/// the runway (`production::Runway`) and never lands again.
pub(crate) const SPARROW: ObjectDef = ObjectDef {
    kind: ObjectKind::Sparrow,
    name: "Sparrow",
    faction: Some(Faction::Cults),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 40.0, h: 40.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    // Sized so a lone Sparrow keeps its target in sight through every strafing pass.
    sight_range: 8.0,
    max_hp: Some(50.0),
    armor: Armor { point: 0.0, full: 0.0 },
    // `factions/cults/structures/grease_pit.md > Aircraft Plating`.
    armor_upgrade: Some(ArmorUpgrade {
        line: ResearchLine::AircraftPlating,
        per_level: Armor { point: 1.0, full: 1.0 },
    }),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::Glider,
        movement: MovementAttrs::Glider {
            idle_speed: per_sec(64.0),
            max_speed: per_sec(160.0),
            acceleration: Some(per_sec2(128.0)),
            deceleration: Some(per_sec2(128.0)),
            max_centripetal_acceleration: per_sec2(128.0),
            idle_circle_gu: None,
        },
        rugged_terrain_defense_bonus: None,
        turret: Some(TurretAttrs {
            turn_angle: PI / 4.0,
            turn_rate: per_sec(128.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            attack_type: AttackType::FullyConnected(FullyConnectedSubtype::Ranged),
            target_domain: TargetDomain::Universal,
            target_type: TargetType::SingleTarget,
            damage: 3.0,
            range: 3.0,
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
        // `> Produced at - Airstrip`: its 1 Recruit is its Unit Control cost.
        unit_control_cost: Some(1),
        // It must exceed the 40 su Silhouette. How slowly gliders push apart is their base's
        // (`UnitBaseDef::separation_strength`, `systems/units.md > Air Collision`).
        separation_radius: Some(48.0),
        // `factions/cults/units/sparrow.md > Last Resort (ability)`, its numbers in `> Placeholder stats`.
        suicide_charge: Some(SuicideChargeDef {
            gate: Tech::LastResort,
            targets: TargetDomain::Air,
            damage: 300.0,
            radius: 48.0,
            blast: TargetDomain::Air,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::defs::Domain;
    use crate::defs::cults::tests::timings;

    /// A 40×40 Glider, in the air, MaxHP 50, no armour, SightRange 8, Groupable; GliderMovement from an idle 4 su a
    /// frame to 10, with a MaxCentripetalAcceleration of 0.5; a turret of a 45° cone turning 8° a frame; a machine gun
    /// that can't miss, at air and ground, 3 damage up to 3 grid units, a shot every 4 frames; Unit Control 1, the
    /// Recruit it is made of; a SeparationRadius of 48 su, more than its Silhouette.
    #[test]
    fn the_sparrow_follows_the_design() {
        let def = ObjectKind::Sparrow.def();
        assert_eq!(
            (def.name, def.category, def.faction),
            ("Sparrow", Category::Unit, Some(Faction::Cults))
        );
        assert_eq!(def.silhouette(), Some(Vec2::new(40.0, 40.0)));
        assert_eq!(
            (def.max_hp, def.max_shields, def.armor, def.sight_range),
            (Some(50.0), None, Armor::NONE, 8.0),
            "SightRange 8 (`factions/cults/units/sparrow.md > Placeholder stats`)"
        );
        assert_eq!((def.selectable, def.destructible, def.groupable), (true, true, true));
        let unit = def.unit.as_ref().unwrap();
        assert_eq!((unit.base, unit.base_def().domain), (UnitBase::Glider, Domain::Air));
        let glider = MovementAttrs::Glider {
            idle_speed: 2.0,
            max_speed: 5.0,
            acceleration: Some(0.125),
            deceleration: Some(0.125),
            max_centripetal_acceleration: 0.125,
            idle_circle_gu: None,
        };
        assert_eq!(
            unit.movement, glider,
            "MaxCentripetalAcceleration 0.125 (`factions/cults/units/sparrow.md > Placeholder stats`)"
        );
        let turret = unit.turret.expect("a turret");
        assert!((turret.turn_angle.to_degrees() - 45.0).abs() < 1e-4, "a 45° cone");
        assert!((turret.turn_rate.to_degrees() - 4.0).abs() < 1e-4, "8° a tick");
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
            (3.0, 0.0, None)
        );
        assert_eq!(timings(&attack), ((2, 2, 2, 2), 8), "12 damage a second");
        assert_eq!((unit.rugged_terrain_defense_bonus, unit.worker), (None, None));
        // SeparationRadius 48 su: it must exceed the 40 su Silhouette.
        assert_eq!(
            unit.separation_radius,
            Some(48.0),
            "SeparationRadius 48 (`systems/units.md > Air Collision`)"
        );
        assert!(48.0 > def.silhouette().unwrap().max_element());
        assert_eq!(
            (
                unit.unit_control_cost,
                unit.tunnel_space_cost,
                unit.beacon_capacity_cost
            ),
            (Some(1), None, None)
        );
    }
}
