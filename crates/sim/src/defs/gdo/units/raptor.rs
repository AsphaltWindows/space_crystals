//! The Raptor (`factions/gdo/units/raptor.md`). The Factory trains it ([`RECIPE`], the first of the Factory's
//! `production`): it drives on FixedTurnRadiusMovement (`crate::movement::wheeled`), fires from its turret
//! (`crate::combat::turret`), whose 60° arc makes it stop in range by the turret rule (`orders::engage`'s
//! `rests_in_arc`), and its missile is a HeadDisjointed homing one (`crate::combat::projectiles`).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AttackAttrs, AttackType, MovementAttrs, TargetDomain, TargetType, TurretAttrs, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ResearchLine, WeaponUpgrade};
use crate::math::PI;
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/gdo/units/raptor.md`: its placeholder stats.
pub(crate) const RAPTOR: ObjectDef = ObjectDef {
    kind: ObjectKind::Raptor,
    name: "Raptor",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    // Silhouette 48x32 space units: its length along its facing (`systems/units.md > Silhouette Rotation`), turned with
    // the facing (`ObjectDef::silhouette_turns`).
    footprint: Footprint::Silhouette { w: 48.0, h: 32.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 7.0,
    max_hp: Some(110.0),
    armor: Armor { point: 1.0, full: 1.0 },
    armor_upgrade: super::plating(1.0, 1.0),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::WheeledVehicle,
        movement: MovementAttrs::FixedTurnRadius {
            minimum_turn_radius: 80.0,
            forward_acceleration: Some(per_sec2(256.0)),
            forward_max_speed: per_sec(160.0),
            reverse_acceleration: Some(per_sec2(128.0)),
            reverse_max_speed: per_sec(48.0),
            deceleration: Some(per_sec2(256.0)),
        },
        // A placeholder, deliberately narrow.
        turret: Some(TurretAttrs {
            turn_angle: PI / 3.0,
            turn_rate: per_sec(160.0 * PI / 180.0),
        }),
        attack: Some(AttackAttrs {
            attack_type: AttackType::HeadDisjointed,
            target_domain: TargetDomain::Ground,
            // `factions/gdo/units/raptor.md > AttackAttributes`: homing missiles at the ground only, one target each.
            target_type: TargetType::SingleTarget,
            damage: 14.0,
            range: 6.0,
            projectile_speed: Some(per_sec(224.0)),
            aim_ticks: secs(0.25),
            firing_ticks: secs(0.125),
            cooldown_ticks: secs(0.25),
            reload_ticks: secs(1.375),
            // `factions/gdo/structures/arsenal.md > Research`: Missile Weapons.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::MissileWeapons,
                per_level: 2e+00,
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
    cost: 100,
    frames: secs(15.0),
    requires: &[],
    supplies: 0,
    flux: 0,
};

#[cfg(test)]
mod tests {
    use super::super::cycle;
    use super::*;

    /// The placeholder stats: a WheeledVehicle, 48×32, MaxHP 110, armour 1/1, SightRange 7, Unit Control 2; up to 10 su
    /// a frame on an 80 su turn radius; a 60° turret turning 10° a frame; a homing missile at ground only, 14 damage
    /// up to 6 grid units at 14 su a frame, one every 32 frames. Its Factory entry, 100 Space Crystals and 240 frames, is
    /// live.
    #[test]
    fn the_raptor_follows_the_design() {
        let unit = super::super::assert_stat_block(
            ObjectKind::Raptor,
            "Raptor",
            (48.0, 32.0),
            UnitBase::WheeledVehicle,
            110.0,
            (1.0, 1.0),
            7.0,
            2,
        );
        assert_eq!((unit.movement.max_speed(), unit.can_reverse()), (5.0, true));
        let turret = unit.turret.expect("its launcher");
        assert!(
            (turret.turn_angle.to_degrees() - 60.0).abs() < 1e-4 && (turret.turn_rate.to_degrees() - 5.0).abs() < 1e-4
        );
        let attack = unit.attack.expect("its missile");
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.target_type),
            (
                AttackType::HeadDisjointed,
                TargetDomain::Ground,
                TargetType::SingleTarget
            )
        );
        assert_eq!(
            (attack.damage, attack.range, attack.projectile_speed),
            (14.0, 6.0, Some(7.0))
        );
        assert_eq!(cycle(&attack), ((8, 4, 8, 44), 64));
        let recipe = Recipe {
            kind: ObjectKind::Raptor,
            cost: 100,
            frames: 480,
            requires: &[],
            supplies: 0,
            flux: 0,
        };
        assert_eq!(RECIPE, recipe);
        let factory = ObjectKind::Factory.def().structure.as_ref().unwrap();
        assert_eq!(
            factory.production.and_then(|p| p.recipe(ObjectKind::Raptor)),
            Some(&RECIPE)
        );
    }
}
