//! The Dragonfly (`factions/gdo/units/dragonfly.md`). Its idle circle's radius is every Glider's
//! (`crate::tuning::air`). It reloads at its assigned Airfield (`> AttackAttributes`, `crate::aircraft`), which trains
//! it behind Propulsion Labs ([`RECIPE`]); it lands on the Airfield's slots and takes off vertically (`crate::landing`,
//! `movement::approach`). With no turret its attack comes from its base (`combat::turret::Source::Base`), which only
//! its flight turns, so its missile leaves once its heading faces the target (`Combat::facing_tolerance`).

use crate::defs::structures::Recipe;
use crate::defs::units::{
    AmmoDef, AttackAttrs, AttackType, MovementAttrs, Rearm, TargetDomain, TargetType, UnitBase, UnitDef,
};
use crate::defs::{Armor, Category, Footprint, ObjectDef, ObjectKind};
use crate::defs::{ResearchLine, WeaponUpgrade};
use crate::player::Faction;
use crate::units::{per_sec, per_sec2, secs};

/// `factions/gdo/units/dragonfly.md`: its placeholder stats.
pub(crate) const DRAGONFLY: ObjectDef = ObjectDef {
    kind: ObjectKind::Dragonfly,
    name: "Dragonfly",
    faction: Some(Faction::Gdo),
    category: Category::Unit,
    footprint: Footprint::Silhouette { w: 40.0, h: 40.0 },
    selectable: true,
    // Not listed; a type with MaxHP is destructible (`core/entities.md > Object Instance > HP`).
    destructible: true,
    groupable: true,
    sight_range: 8.0,
    max_hp: Some(100.0),
    armor: Armor { point: 1.0 },
    armor_upgrade: super::airframes(1.0),
    needs_flat_ground: false,
    unit: Some(UnitDef {
        base: UnitBase::Glider,
        movement: MovementAttrs::Glider {
            idle_speed: per_sec(96.0),
            max_speed: per_sec(224.0),
            acceleration: Some(per_sec2(153.6)),
            deceleration: Some(per_sec2(153.6)),
            max_centripetal_acceleration: per_sec2(153.6),
            idle_circle_gu: None,
        },
        turret: None,
        attack: Some(AttackAttrs {
            attack_type: AttackType::HeadDisjointed,
            target_domain: TargetDomain::Air,
            // SingleTarget, confirmed from the docs (homing missiles and a FullyConnected gun): its Damage a missile's.
            target_type: TargetType::SingleTarget,
            // A short Aim keeps it smooth (the Aim value is a designer placeholder); no MinRange given.
            damage: 90.0,
            range: 6.0,
            projectile_speed: Some(per_sec(320.0)),
            aim_ticks: secs(0.125),
            firing_ticks: secs(0.125),
            cooldown_ticks: secs(0.25),
            reload_ticks: secs(0.0),
            // `factions/gdo/structures/arsenal.md > Research`: Missile Weapons.
            upgrade: Some(WeaponUpgrade {
                line: ResearchLine::MissileWeapons,
                per_level: 9e+00,
            }),
            ..AttackAttrs::BASE
        }),
        unit_control_cost: Some(2),
        // SeparationRadius 48 su: it must exceed the 40 su Silhouette.
        separation_radius: Some(48.0),
        ammo: Some(AmmoDef {
            max: 1,
            rearm_ticks_per_ammo: secs(4.0),
            rearm: Rearm::Assigned,
        }),
        ..UnitDef::NONE
    }),
    ..ObjectDef::NONE
};

/// `factions/gdo/structures/airfield.md > Produces (so far)` and `factions/gdo/units/dragonfly.md > Placeholder stats`:
/// the Dragonfly behind Propulsion Labs, its Unit Prerequisite, with its Supplies. In the Airfield's production.
/// (`super::super::structures::airfield`).
pub(crate) const RECIPE: Recipe = Recipe {
    kind: ObjectKind::Dragonfly,
    cost: 175,
    frames: secs(20.0),
    requires: &[ObjectKind::PropulsionLabs],
    supplies: 4,
    flux: 0,
    alloys: 0,
    essence: 0,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defs::Domain;

    /// The placeholder stats: a Glider, 40×40, MaxHP 100, armour 1/1, SightRange 8, Unit Control 2; GliderMovement from
    /// an idle 6 su a frame to 14; no turret; a homing missile at air only, 90 damage up to 6 grid units at 20 su a
    /// frame, no reload (its one missile); a SeparationRadius of 48 su, more than its Silhouette. 1 missile, 64
    /// frames to rearm. Its Airfield entry, 175 Space Crystals and 4 Supplies in 320 frames behind Propulsion Labs.
    #[test]
    fn the_dragonfly_follows_the_design() {
        let unit = super::super::assert_stat_block(
            ObjectKind::Dragonfly,
            "Dragonfly",
            (40.0, 40.0),
            UnitBase::Glider,
            100.0,
            1.0,
            8.0,
            2,
        );
        assert_eq!(unit.base_def().domain, Domain::Air);
        let glider = MovementAttrs::Glider {
            idle_speed: 3.0,
            max_speed: 7.0,
            acceleration: Some(0.15),
            deceleration: Some(0.15),
            max_centripetal_acceleration: 0.15,
            idle_circle_gu: None,
        };
        assert_eq!((unit.movement, unit.turret), (glider, None));
        let attack = unit.attack.expect("its missile");
        assert_eq!(
            (attack.attack_type, attack.target_domain, attack.target_type),
            (AttackType::HeadDisjointed, TargetDomain::Air, TargetType::SingleTarget)
        );
        assert_eq!(
            (attack.damage, attack.range, attack.projectile_speed),
            (90.0, 6.0, Some(10.0))
        );
        assert_eq!(super::super::cycle(&attack), ((4, 4, 8, 0), 16));
        assert_eq!(unit.separation_radius, Some(48.0));
        assert_eq!(
            unit.ammo,
            Some(AmmoDef {
                max: 1,
                rearm_ticks_per_ammo: 128,
                rearm: Rearm::Assigned
            })
        );
        let recipe = Recipe {
            kind: ObjectKind::Dragonfly,
            cost: 175,
            frames: 640,
            requires: &[ObjectKind::PropulsionLabs],
            supplies: 4,
            flux: 0,
            alloys: 0,
            essence: 0,
        };
        assert_eq!(RECIPE, recipe);
    }
}
